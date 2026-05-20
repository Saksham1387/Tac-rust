use crate::{
    game_manager::{Game, GameEvent},
    redis::RedisCl,
};
use snowflake::ProcessUniqueId;
use std::collections::{HashMap, HashSet};
use tokio::sync::mpsc::Sender;

pub struct User {
    pub tx: Sender<String>,
}

pub struct RoomManager {
    pub users: HashMap<ProcessUniqueId, User>,
    pub subscriptions: HashMap<String, HashSet<ProcessUniqueId>>,
    pub games: HashMap<String, Game>,
    pub redis: RedisCl,
}

pub enum JoinOutcome {
    Waiting,
    Started,
    Full,
    Spectator,
}

impl RoomManager {
    pub fn new(redis: RedisCl) -> Self {
        Self {
            subscriptions: HashMap::new(),
            users: HashMap::new(),
            games: HashMap::new(),
            redis,
        }
    }

    pub async fn make_move(&mut self, game_code: &str, player: ProcessUniqueId, position: usize) {
        let Some(game) = self.games.get_mut(game_code) else {
            return;
        };
        if !game.make_move(player, position) {
            return;
        }

        let event = GameEvent::after_move(game);
        let payload = serde_json::to_string(&event).unwrap();

        let move_event = serde_json::json!({
            "type": "move_made",
            "game_code": game_code,
            "player_id": player.to_string(),
            "position": position,
            "event": payload,
        });

        if let Err(e) = self.redis.enqueue("events:moves", &move_event).await {
            eprintln!("[RoomManager] Failed to enqueue move event: {e}");
        }

        self.broadcast(game_code.to_string(), payload).await;
    }

    pub async fn join_spectator(
        &mut self,
        person: ProcessUniqueId,
        game_code: String,
    ) -> JoinOutcome {
        let players = self.subscriptions.entry(game_code.clone()).or_default();
        if players.len() >= 2 {
            if let Some(game) = self.games.get_mut(&game_code) {
                game.spectators.push(person);
            }
            return JoinOutcome::Spectator;
        } else {
            return JoinOutcome::Full;
        }
    }

    pub async fn join_game(&mut self, player: ProcessUniqueId, game_code: String) -> JoinOutcome {
        let players = self.subscriptions.entry(game_code.clone()).or_default();
        if players.len() >= 2 {
            return JoinOutcome::Full;
        }
        players.insert(player);

        if players.len() == 2 && !self.games.contains_key(&game_code) {
            let game = Game::new(players.iter().copied().collect());
            let event = GameEvent::started(&game);
            self.games.insert(game_code.clone(), game);
            let payload = serde_json::to_string(&event).unwrap();

            let game_event = serde_json::json!({
                "type": "game_started",
                "game_code": game_code,
                "event": payload,
            });
            if let Err(e) = self.redis.enqueue("events:games", &game_event).await {
                eprintln!("[RoomManager] Failed to enqueue game started event: {e}");
            }

            self.broadcast(game_code, payload).await;
            JoinOutcome::Started
        } else {
            JoinOutcome::Waiting
        }
    }

    pub async fn broadcast(&self, game_code: String, message: String) {
        let Some(subs) = self.subscriptions.get(&game_code) else {
            return;
        };
        let Some(game) = self.games.get(&game_code) else {
            return;
        };
        let specs = game.spectators.clone();

        for client_id in specs {
            if let Some(user) = self.users.get(&client_id) {
                let _ = user.tx.send(message.clone()).await;
            }
        }

        for client_id in subs {
            if let Some(user) = self.users.get(client_id) {
                let _ = user.tx.send(message.clone()).await;
            }
        }
    }
}
