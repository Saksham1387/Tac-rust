use anyhow::Result;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

use crate::DB;

#[derive(Serialize, Deserialize)]
pub struct GameHistoryPlayer {
    #[serde(rename = "userId")]
    pub user_id: String,
    pub username: String,
}

#[derive(Serialize, Deserialize)]
pub struct GameHistoryItem {
    #[serde(rename = "gameId")]
    pub game_id: String,
    #[serde(rename = "gameCode")]
    pub game_code: String,
    pub player1: GameHistoryPlayer,
    pub player2: GameHistoryPlayer,
    pub winner: Option<String>,
    pub result: String,
    pub moves: i32,
    pub duration: i64,
    #[serde(rename = "completedAt")]
    pub completed_at: Option<DateTime<Utc>>,
}

#[derive(Serialize, Deserialize)]
pub struct GameStats {
    #[serde(rename = "totalGames")]
    pub total_games: i64,
    pub wins: i64,
    pub losses: i64,
    pub draws: i64,
}

#[derive(Serialize, Deserialize)]
pub struct Pagination {
    pub page: i64,
    pub limit: i64,
    pub total: i64,
}

#[derive(Serialize, Deserialize)]
pub struct GameHistoryResponse {
    pub games: Vec<GameHistoryItem>,
    pub stats: GameStats,
    pub pagination: Pagination,
}

#[derive(Serialize, Deserialize)]
pub struct GameDetailPlayer {
    #[serde(rename = "userId")]
    pub user_id: String,
    pub username: String,
    pub symbol: String,
}

#[derive(Serialize, Deserialize)]
pub struct GameDetailMove {
    pub position: i32,
    pub symbol: String,
    #[serde(rename = "playerId")]
    pub player_id: String,
    pub timestamp: DateTime<Utc>,
}

#[derive(Serialize, Deserialize)]
pub struct GameDetailResponse {
    #[serde(rename = "gameId")]
    pub game_id: String,
    #[serde(rename = "gameCode")]
    pub game_code: String,
    pub players: Vec<GameDetailPlayer>,
    pub moves: Vec<GameDetailMove>,
    pub winner: Option<String>,
    pub status: String,
    #[serde(rename = "completedAt")]
    pub completed_at: Option<DateTime<Utc>>,
}

#[derive(Serialize, Deserialize)]
pub struct UserStatsDetail {
    #[serde(rename = "totalGames")]
    pub total_games: i32,
    pub wins: i32,
    pub losses: i32,
    pub draws: i32,
    #[serde(rename = "winRate")]
    pub win_rate: f64,
    #[serde(rename = "currentStreak")]
    pub current_streak: i32,
    #[serde(rename = "longestStreak")]
    pub longest_streak: i32,
}

#[derive(Serialize, Deserialize)]
pub struct UserStatsResponse {
    #[serde(rename = "userId")]
    pub user_id: String,
    pub username: String,
    pub stats: UserStatsDetail,
}

#[derive(FromRow)]
struct GameHistoryRow {
    id: Uuid,
    game_code: String,
    player_x_id: Uuid,
    player_o_id: Option<Uuid>,
    winner: Option<String>,
    moves_count: i32,
    started_at: DateTime<Utc>,
    ended_at: Option<DateTime<Utc>>,
    username_x: String,
    username_o: Option<String>,
}

#[derive(FromRow)]
struct StatsRow {
    games_played: i32,
    games_won: i32,
    games_lost: i32,
    games_drawn: i32,
}

#[derive(FromRow)]
struct GameRow {
    id: Uuid,
    game_code: String,
    player_x_id: Uuid,
    player_o_id: Option<Uuid>,
    winner: Option<String>,
    status: String,
    ended_at: Option<DateTime<Utc>>,
    username_x: String,
    username_o: Option<String>,
}

#[derive(FromRow)]
struct MoveRow {
    position: i32,
    symbol: String,
    player_id: Uuid,
    created_at: DateTime<Utc>,
}

#[derive(FromRow)]
struct UserRow {
    id: Uuid,
    username: String,
}

#[derive(FromRow)]
struct FullStatsRow {
    games_played: i32,
    games_won: i32,
    games_lost: i32,
    games_drawn: i32,
    current_streak: i32,
    longest_streak: i32,
}

pub enum PersistedMoveOutcome {
    InProgress,
    Won,
    Draw,
}

#[derive(FromRow)]
struct PersistedGameMoveRow {
    id: Uuid,
    player_x_id: Uuid,
    player_o_id: Option<Uuid>,
    moves_count: i32,
}

impl DB {
    pub async fn record_game_move(
        &self,
        game_code: &str,
        position: i32,
        outcome: PersistedMoveOutcome,
    ) -> Result<()> {
        let mut tx = self.client.begin().await?;

        let game: PersistedGameMoveRow = sqlx::query_as(
            "SELECT id, player_x_id, player_o_id, moves_count
             FROM games WHERE game_code = $1 FOR UPDATE",
        )
        .bind(game_code)
        .fetch_optional(&mut *tx)
        .await?
        .ok_or_else(|| {
            anyhow::anyhow!("no game found for game_code {game_code} when recording move")
        })?;

        let player_o_id = game
            .player_o_id
            .ok_or_else(|| anyhow::anyhow!("game {game_code} has no player_o yet"))?;

        let move_no = game.moves_count;
        let (player_uuid, symbol) = if move_no % 2 == 0 {
            (game.player_x_id, "X")
        } else {
            (player_o_id, "O")
        };

        sqlx::query(
            "INSERT INTO moves (game_id, player_id, position, symbol, move_no)
             VALUES ($1, $2, $3, $4, $5)",
        )
        .bind(game.id)
        .bind(player_uuid)
        .bind(position)
        .bind(symbol)
        .bind(move_no)
        .execute(&mut *tx)
        .await?;

        sqlx::query("UPDATE games SET moves_count = moves_count + 1 WHERE id = $1")
            .bind(game.id)
            .execute(&mut *tx)
            .await?;

        match outcome {
            PersistedMoveOutcome::Won => {
                let winner_symbol = if move_no % 2 == 0 { "X" } else { "O" };
                sqlx::query(
                    "UPDATE games
                     SET status = 'completed', winner = $1, ended_at = NOW()
                     WHERE id = $2",
                )
                .bind(winner_symbol)
                .bind(game.id)
                .execute(&mut *tx)
                .await?;

                update_user_stats_in_tx(
                    &mut tx,
                    game.player_x_id,
                    player_o_id,
                    Some(winner_symbol),
                )
                .await?;
            }
            PersistedMoveOutcome::Draw => {
                sqlx::query(
                    "UPDATE games SET status = 'completed', ended_at = NOW() WHERE id = $1",
                )
                .bind(game.id)
                .execute(&mut *tx)
                .await?;

                update_user_stats_in_tx(&mut tx, game.player_x_id, player_o_id, None).await?;
            }
            PersistedMoveOutcome::InProgress => {}
        }

        tx.commit().await?;
        Ok(())
    }

    pub async fn get_game_history(
        &self,
        requesting_user_id: &str,
        target_user_id: Option<&str>,
        page: i64,
        limit: i64,
    ) -> Result<GameHistoryResponse> {
        let user_id_str = target_user_id.unwrap_or(requesting_user_id);
        let user_uuid = Uuid::parse_str(user_id_str)?;
        let offset = (page - 1) * limit;

        let total: (i64,) = sqlx::query_as(
            "SELECT COUNT(*) FROM games
             WHERE (player_x_id = $1 OR player_o_id = $1) AND status::text = 'completed'",
        )
        .bind(user_uuid)
        .fetch_one(&self.client)
        .await?;

        let rows: Vec<GameHistoryRow> = sqlx::query_as(
            "SELECT g.id, g.game_code, g.player_x_id, g.player_o_id, g.winner, g.moves_count,
                    g.started_at, g.ended_at,
                    ux.username as username_x,
                    uo.username as username_o
             FROM games g
             JOIN users ux ON ux.id = g.player_x_id
             LEFT JOIN users uo ON uo.id = g.player_o_id
             WHERE (g.player_x_id = $1 OR g.player_o_id = $1) AND g.status::text = 'completed'
             ORDER BY g.ended_at DESC NULLS LAST
             LIMIT $2 OFFSET $3",
        )
        .bind(user_uuid)
        .bind(limit)
        .bind(offset)
        .fetch_all(&self.client)
        .await?;

        let games: Vec<GameHistoryItem> = rows
            .into_iter()
            .map(|r| {
                let winner_id = r.winner.as_ref().map(|w: &String| {
                    if w.trim() == "X" {
                        r.player_x_id.to_string()
                    } else {
                        r.player_o_id.map(|id| id.to_string()).unwrap_or_default()
                    }
                });

                let result = match &winner_id {
                    Some(wid) if wid == user_id_str => "win".to_string(),
                    Some(_) => "loss".to_string(),
                    None => "draw".to_string(),
                };

                let duration = r
                    .ended_at
                    .map(|end| (end - r.started_at).num_seconds())
                    .unwrap_or(0);

                GameHistoryItem {
                    game_id: r.id.to_string(),
                    game_code: r.game_code,
                    player1: GameHistoryPlayer {
                        user_id: r.player_x_id.to_string(),
                        username: r.username_x,
                    },
                    player2: GameHistoryPlayer {
                        user_id: r.player_o_id.map(|id| id.to_string()).unwrap_or_default(),
                        username: r.username_o.unwrap_or_default(),
                    },
                    winner: winner_id,
                    result,
                    moves: r.moves_count,
                    duration,
                    completed_at: r.ended_at,
                }
            })
            .collect();

        let stats_row: Option<StatsRow> = sqlx::query_as(
            "SELECT games_played, games_won, games_lost, games_drawn
             FROM user_stats WHERE user_id = $1",
        )
        .bind(user_uuid)
        .fetch_optional(&self.client)
        .await?;

        let stats = match stats_row {
            Some(s) => GameStats {
                total_games: s.games_played as i64,
                wins: s.games_won as i64,
                losses: s.games_lost as i64,
                draws: s.games_drawn as i64,
            },
            None => GameStats {
                total_games: 0,
                wins: 0,
                losses: 0,
                draws: 0,
            },
        };

        Ok(GameHistoryResponse {
            games,
            stats,
            pagination: Pagination {
                page,
                limit,
                total: total.0,
            },
        })
    }

    pub async fn get_game_detail(&self, game_id: &str) -> Result<GameDetailResponse> {
        let game_uuid = Uuid::parse_str(game_id)?;

        let game: GameRow = sqlx::query_as(
            "SELECT g.id, g.game_code, g.player_x_id, g.player_o_id, g.winner,
                    g.status::text as status, g.ended_at,
                    ux.username as username_x,
                    uo.username as username_o
             FROM games g
             JOIN users ux ON ux.id = g.player_x_id
             LEFT JOIN users uo ON uo.id = g.player_o_id
             WHERE g.id = $1",
        )
        .bind(game_uuid)
        .fetch_optional(&self.client)
        .await?
        .ok_or_else(|| anyhow::anyhow!("Game not found"))?;

        let moves: Vec<MoveRow> = sqlx::query_as(
            "SELECT position, symbol, player_id, created_at
             FROM moves WHERE game_id = $1 ORDER BY move_no ASC",
        )
        .bind(game_uuid)
        .fetch_all(&self.client)
        .await?;

        let winner_id = game.winner.as_ref().map(|w: &String| {
            if w.trim() == "X" {
                game.player_x_id.to_string()
            } else {
                game.player_o_id
                    .map(|id| id.to_string())
                    .unwrap_or_default()
            }
        });

        let mut players = vec![GameDetailPlayer {
            user_id: game.player_x_id.to_string(),
            username: game.username_x,
            symbol: "X".to_string(),
        }];
        if let Some(o_id) = game.player_o_id {
            players.push(GameDetailPlayer {
                user_id: o_id.to_string(),
                username: game.username_o.unwrap_or_default(),
                symbol: "O".to_string(),
            });
        }

        let move_items: Vec<GameDetailMove> = moves
            .into_iter()
            .map(|m| GameDetailMove {
                position: m.position,
                symbol: m.symbol.trim().to_string(),
                player_id: m.player_id.to_string(),
                timestamp: m.created_at,
            })
            .collect();

        Ok(GameDetailResponse {
            game_id: game.id.to_string(),
            game_code: game.game_code,
            players,
            moves: move_items,
            winner: winner_id,
            status: game.status,
            completed_at: game.ended_at,
        })
    }

    pub async fn get_user_stats(&self, user_id: &str) -> Result<UserStatsResponse> {
        let user_uuid = Uuid::parse_str(user_id)?;

        let user: UserRow = sqlx::query_as("SELECT id, username FROM users WHERE id = $1")
            .bind(user_uuid)
            .fetch_one(&self.client)
            .await?;

        let stats: Option<FullStatsRow> = sqlx::query_as(
            "SELECT games_played, games_won, games_lost, games_drawn, current_streak, longest_streak
             FROM user_stats WHERE user_id = $1",
        )
        .bind(user_uuid)
        .fetch_optional(&self.client)
        .await?;

        let (games_played, wins, losses, draws, current_streak, longest_streak) = match stats {
            Some(s) => (
                s.games_played,
                s.games_won,
                s.games_lost,
                s.games_drawn,
                s.current_streak,
                s.longest_streak,
            ),
            None => (0, 0, 0, 0, 0, 0),
        };

        let win_rate = if games_played > 0 {
            wins as f64 / games_played as f64
        } else {
            0.0
        };

        Ok(UserStatsResponse {
            user_id: user.id.to_string(),
            username: user.username,
            stats: UserStatsDetail {
                total_games: games_played,
                wins,
                losses,
                draws,
                win_rate,
                current_streak,
                longest_streak,
            },
        })
    }
}

async fn update_user_stats_in_tx(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    player_x_id: Uuid,
    player_o_id: Uuid,
    winner_symbol: Option<&str>,
) -> Result<()> {
    let (x_wins, o_wins, x_draws, o_draws) = match winner_symbol {
        Some("X") => (1i32, 0i32, 0i32, 0i32),
        Some("O") => (0i32, 1i32, 0i32, 0i32),
        _ => (0i32, 0i32, 1i32, 1i32),
    };

    let x_losses = if winner_symbol == Some("O") {
        1i32
    } else {
        0i32
    };
    let o_losses = if winner_symbol == Some("X") {
        1i32
    } else {
        0i32
    };

    for (uid, wins, losses, draws) in [
        (player_x_id, x_wins, x_losses, x_draws),
        (player_o_id, o_wins, o_losses, o_draws),
    ] {
        sqlx::query(
            "INSERT INTO user_stats (user_id, games_played, games_won, games_lost, games_drawn)
             VALUES ($1, 1, $2, $3, $4)
             ON CONFLICT (user_id) DO UPDATE SET
               games_played  = user_stats.games_played  + 1,
               games_won     = user_stats.games_won     + EXCLUDED.games_won,
               games_lost    = user_stats.games_lost    + EXCLUDED.games_lost,
               games_drawn   = user_stats.games_drawn   + EXCLUDED.games_drawn",
        )
        .bind(uid)
        .bind(wins)
        .bind(losses)
        .bind(draws)
        .execute(&mut **tx)
        .await?;
    }

    Ok(())
}
