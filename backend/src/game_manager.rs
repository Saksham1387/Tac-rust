use rand::seq::SliceRandom;
use serde::Serialize;
use snowflake::ProcessUniqueId;
use std::collections::HashMap;

#[derive(Serialize, Clone, Copy, PartialEq, Debug)]
pub enum PlayerSymbol {
    X,
    O,
}

impl PlayerSymbol {
    pub fn next(&self) -> Self {
        match self {
            PlayerSymbol::X => PlayerSymbol::O,
            PlayerSymbol::O => PlayerSymbol::X,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum GameStatus {
    Waiting,
    InProgress,
    Won(PlayerSymbol),
    Draw,
}

#[derive(Serialize)]
#[serde(tag = "type")]
pub enum GameEvent {
    Welcome {
        player_id: String,
    },
    GameStarted {
        board: [Option<PlayerSymbol>; 9],
        current_turn: String,
        symbols: HashMap<String, PlayerSymbol>,
    },
    MoveMade {
        board: [Option<PlayerSymbol>; 9],
        current_turn: Option<String>,
    },
    GameWon {
        winner: String,
        board: [Option<PlayerSymbol>; 9],
    },
    GameDraw {
        board: [Option<PlayerSymbol>; 9],
    },
}

impl GameEvent {
    pub fn started(game: &Game) -> Self {
        Self::GameStarted {
            board: game.board,
            current_turn: game.current_turn.unwrap().to_string(),
            symbols: game
                .symbols
                .iter()
                .map(|(k, v)| (k.to_string(), *v))
                .collect(),
        }
    }

    pub fn after_move(game: &Game) -> Self {
        match game.status {
            GameStatus::Won(sym) => {
                let winner = game
                    .symbols
                    .iter()
                    .find(|(_, s)| **s == sym)
                    .map(|(id, _)| id.to_string())
                    .unwrap();
                Self::GameWon {
                    winner,
                    board: game.board,
                }
            }
            GameStatus::Draw => Self::GameDraw { board: game.board },
            _ => Self::MoveMade {
                board: game.board,
                current_turn: game.current_turn.map(|id| id.to_string()),
            },
        }
    }
}

#[derive(Clone, Debug)]
pub struct Game {
    pub board: [Option<PlayerSymbol>; 9],
    pub players: Vec<ProcessUniqueId>,
    pub current_turn: Option<ProcessUniqueId>,
    pub spectators: Vec<ProcessUniqueId>,
    pub status: GameStatus,
    pub symbols: HashMap<ProcessUniqueId, PlayerSymbol>,
}

impl Game {
    pub fn new(players: Vec<ProcessUniqueId>) -> Self {
        let mut symbols = HashMap::new();
        let spectators = Vec::new();
        let mut rng = rand::rng();
        let mut shuffled_players = players.clone();
        shuffled_players.shuffle(&mut rng);

        symbols.insert(shuffled_players[0], PlayerSymbol::X);
        symbols.insert(shuffled_players[1], PlayerSymbol::O);

        Self {
            board: [None; 9],
            players: shuffled_players.clone(),
            current_turn: Some(shuffled_players[0]),
            status: GameStatus::InProgress,
            symbols,
            spectators,
        }
    }

    pub fn make_move(&mut self, player_id: ProcessUniqueId, position: usize) -> bool {
        if self.status != GameStatus::InProgress {
            return false;
        }

        if self.current_turn != Some(player_id) {
            return false;
        }

        if position >= 9 || self.board[position].is_some() {
            return false;
        }

        let symbol = self.symbols.get(&player_id).cloned().unwrap();
        self.board[position] = Some(symbol);

        if let Some(winner_symbol) = self.check_winner() {
            self.status = GameStatus::Won(winner_symbol);
            self.current_turn = None;
        } else if self.board.iter().all(|s| s.is_some()) {
            self.status = GameStatus::Draw;
            self.current_turn = None;
        } else {
            // Switch turn
            self.current_turn = self.players.iter().find(|&&id| id != player_id).cloned();
        }

        true
    }

    fn check_winner(&self) -> Option<PlayerSymbol> {
        let winning_combinations = [
            [0, 1, 2],
            [3, 4, 5],
            [6, 7, 8], // Rows
            [0, 3, 6],
            [1, 4, 7],
            [2, 5, 8], // Columns
            [0, 4, 8],
            [2, 4, 6], // Diagonals
        ];

        for combo in winning_combinations {
            if let (Some(a), Some(b), Some(c)) = (
                self.board[combo[0]],
                self.board[combo[1]],
                self.board[combo[2]],
            ) {
                if a == b && b == c {
                    return Some(a);
                }
            }
        }

        None
    }
}
