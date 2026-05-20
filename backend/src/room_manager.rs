use crate::game_manager::{Game, GameEvent, GameStatus};
use db::{DB, models::game::PersistedMoveOutcome};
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
    pub db: DB,
}

pub enum JoinOutcome {
    Waiting,
    Started,
    Full,
    Spectator,
}

impl RoomManager {
    pub fn new(db: DB) -> Self {
        Self {
            subscriptions: HashMap::new(),
            users: HashMap::new(),
            games: HashMap::new(),
            db,
        }
    }

    pub async fn make_move(&mut self, game_code: &str, player: ProcessUniqueId, position: usize) {
        let Some((payload, outcome)) =
            self.apply_move_and_build_payload(game_code, player, position)
        else {
            return;
        };

        if let Err(e) = self
            .db
            .record_game_move(game_code, position as i32, outcome)
            .await
        {
            eprintln!("[RoomManager] Failed to persist move for game {game_code}: {e}");
        }

        self.broadcast(game_code.to_string(), payload).await;
    }

    fn apply_move_and_build_payload(
        &mut self,
        game_code: &str,
        player: ProcessUniqueId,
        position: usize,
    ) -> Option<(String, PersistedMoveOutcome)> {
        let game = self.games.get_mut(game_code)?;
        if !game.make_move(player, position) {
            return None;
        }

        let outcome = match game.status {
            GameStatus::Won(_) => PersistedMoveOutcome::Won,
            GameStatus::Draw => PersistedMoveOutcome::Draw,
            _ => PersistedMoveOutcome::InProgress,
        };
        let event = GameEvent::after_move(game);
        let payload = serde_json::to_string(&event).unwrap();

        Some((payload, outcome))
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
