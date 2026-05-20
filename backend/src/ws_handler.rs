use std::sync::Arc;

use crate::game_manager::GameEvent;
use crate::room_manager::{RoomManager, User};
use crate::routes::Claims;
use actix_web::{
    HttpRequest, HttpResponse,
    error::ErrorUnauthorized,
    rt,
    web::{self, Data, Query},
};
use actix_ws::{Message, handle};
use futures_util::lock::Mutex;
use jsonwebtoken::{DecodingKey, Validation, decode};
use serde::Deserialize;
use snowflake::ProcessUniqueId;
use tokio::sync::mpsc;

#[derive(Deserialize)]
pub struct WsQuery {
    pub token: Option<String>,
}

pub async fn ws_handler(
    req: HttpRequest,
    room_manager: Data<Arc<Mutex<RoomManager>>>,
    query: Query<WsQuery>,
    body: web::Payload,
) -> actix_web::Result<HttpResponse> {
    let _user_id: Option<String> = if let Some(token) = &query.token {
        let secret =
            std::env::var("SECRET_KEY").map_err(|_| ErrorUnauthorized("SECRET_KEY not set"))?;
        let decoding_key = DecodingKey::from_secret(secret.as_bytes());
        match decode::<Claims>(token, &decoding_key, &Validation::default()) {
            Ok(data) => Some(data.claims.user_id),
            Err(_) => return Err(ErrorUnauthorized("Invalid token")),
        }
    } else {
        None
    };

    let (res, mut session, mut stream) = handle(&req, body)
        .map_err(|e| actix_web::error::ErrorInternalServerError(e.to_string()))?;
    let (tx, mut rx) = mpsc::channel(32);
    let id = ProcessUniqueId::new();

    {
        let mut rm = room_manager.lock().await;
        rm.users.insert(id, User { tx: tx.clone() });
    }

    let welcome = serde_json::to_string(&GameEvent::Welcome {
        player_id: id.to_string(),
    })
    .unwrap();
    let _ = tx.send(welcome).await;

    let mut ping_session = session.clone();
    rt::spawn(async move {
        while let Some(Ok(message)) = stream.recv().await {
            match message {
                Message::Text(text) => {
                    let message: crate::routes::Message =
                        match serde_json::from_slice(text.as_bytes()) {
                            Ok(m) => m,
                            Err(_) => continue,
                        };
                    match message {
                        crate::routes::Message::JoinGame(game_code) => {
                            let mut room_manager = room_manager.lock().await;
                            room_manager.join_game(id, game_code).await;
                        }

                        crate::routes::Message::LeaveGame(game_code) => {
                            let mut room_manager = room_manager.lock().await;
                            room_manager
                                .subscriptions
                                .entry(game_code.clone())
                                .or_default()
                                .remove(&id);
                        }

                        crate::routes::Message::SpectateGame(game_code) => {
                            let mut room_manager = room_manager.lock().await;
                            let outcome = room_manager.join_spectator(id, game_code.clone()).await;
                            match outcome {
                                crate::room_manager::JoinOutcome::Spectator => {
                                    if let Some(game) = room_manager.games.get(&game_code) {
                                        let event = GameEvent::GameStarted {
                                            board: game.board,
                                            current_turn: game
                                                .current_turn
                                                .map(|id| id.to_string())
                                                .unwrap_or_default(),
                                            symbols: game
                                                .symbols
                                                .iter()
                                                .map(|(k, v)| (k.to_string(), *v))
                                                .collect(),
                                        };
                                        let payload = serde_json::to_string(&event).unwrap();
                                        if let Some(user) = room_manager.users.get(&id) {
                                            let _ = user.tx.send(payload).await;
                                        }
                                    }
                                }
                                _ => {}
                            }
                        }

                        crate::routes::Message::Message(message) => {
                            match message.message {
                                crate::routes::GameMessageType::MakeMove(position) => {
                                    let position: usize = match position.parse() {
                                        Ok(p) => p,
                                        Err(_) => continue,
                                    };
                                    let mut room_manager = room_manager.lock().await;
                                    room_manager
                                        .make_move(&message.game_code, id, position)
                                        .await;
                                }
                            };
                        }
                    }
                }
                Message::Ping(bytes) => {
                    let _ = ping_session.pong(&bytes).await;
                }
                Message::Close(_) => break,
                _ => {}
            }
        }
    });

    rt::spawn(async move {
        while let Some(message) = rx.recv().await {
            let _ = session.text(message).await;
        }
    });

    Ok(res)
}
