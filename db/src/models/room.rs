use anyhow::Result;
use chrono::{DateTime, Utc};
use rand::RngExt;
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

use crate::DB;

#[derive(Serialize, Deserialize)]
pub struct CreateGameRequest {
    #[serde(rename = "gameName")]
    pub game_name: Option<String>,
}

#[derive(Serialize, Deserialize)]
pub struct CreateGameResponse {
    pub message: String,
    #[serde(rename = "gameId")]
    pub game_id: String,
    #[serde(rename = "gameCode")]
    pub game_code: String,
}

#[derive(Serialize, Deserialize, FromRow)]
pub struct GameListRow {
    pub game_id: String,
    pub game_code: String,
    pub status: String,
    pub creator_username: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Serialize, Deserialize)]
pub struct GameListItem {
    #[serde(rename = "gameId")]
    pub game_id: String,
    #[serde(rename = "gameCode")]
    pub game_code: String,
    pub status: String,
    #[serde(rename = "creatorUsername")]
    pub creator_username: String,
    #[serde(rename = "createdAt")]
    pub created_at: DateTime<Utc>,
}

#[derive(Serialize, Deserialize)]
pub struct Pagination {
    pub page: i64,
    pub limit: i64,
    pub total: i64,
}

#[derive(Serialize, Deserialize)]
pub struct ListGamesResponse {
    pub games: Vec<GameListItem>,
    pub pagination: Pagination,
}

#[derive(Serialize, Deserialize)]
pub struct JoinGameRequest {
    #[serde(rename = "gameCode")]
    pub game_code: String,
}

#[derive(Serialize, Deserialize)]
pub struct JoinGameResponse {
    pub message: String,
    #[serde(rename = "gameId")]
    pub game_id: String,
    #[serde(rename = "gameCode")]
    pub game_code: String,
}

fn generate_game_code() -> String {
    let mut rng = rand::rng();
    let chars: Vec<char> = "ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789".chars().collect();
    (0..6)
        .map(|_| chars[rng.random_range(0..chars.len())])
        .collect()
}

#[derive(FromRow)]
struct GameInsertRow {
    id: Uuid,
    game_code: String,
}

impl DB {
    pub async fn create_game(&self, user_id: &str) -> Result<CreateGameResponse> {
        let game_code = generate_game_code();
        let user_uuid = Uuid::parse_str(user_id)?;

        let row: GameInsertRow = sqlx::query_as(
            "INSERT INTO games (player_x_id, status, board, game_code)
             VALUES ($1, 'pending', '[null,null,null,null,null,null,null,null,null]', $2)
             RETURNING id, game_code",
        )
        .bind(user_uuid)
        .bind(&game_code)
        .fetch_one(&self.client)
        .await?;

        Ok(CreateGameResponse {
            message: "Game created".to_string(),
            game_id: row.id.to_string(),
            game_code: row.game_code,
        })
    }

    pub async fn list_games(
        &self,
        status: Option<&str>,
        page: i64,
        limit: i64,
    ) -> Result<ListGamesResponse> {
        let offset = (page - 1) * limit;
        let filter_status = status.unwrap_or("pending");

        let total: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM games WHERE status::text = $1")
            .bind(filter_status)
            .fetch_one(&self.client)
            .await?;

        let rows: Vec<GameListRow> = sqlx::query_as(
            "SELECT g.id::text as game_id, g.game_code, g.status::text as status,
                    u.username as creator_username, g.started_at as created_at
             FROM games g
             JOIN users u ON u.id = g.player_x_id
             WHERE g.status::text = $1
             ORDER BY g.started_at DESC
             LIMIT $2 OFFSET $3",
        )
        .bind(filter_status)
        .bind(limit)
        .bind(offset)
        .fetch_all(&self.client)
        .await?;

        let items: Vec<GameListItem> = rows
            .into_iter()
            .map(|r| GameListItem {
                game_id: r.game_id,
                game_code: r.game_code,
                status: r.status,
                creator_username: r.creator_username,
                created_at: r.created_at,
            })
            .collect();

        Ok(ListGamesResponse {
            games: items,
            pagination: Pagination {
                page,
                limit,
                total: total.0,
            },
        })
    }

    pub async fn join_game(
        &self,
        user_id: &str,
        data: JoinGameRequest,
    ) -> Result<JoinGameResponse> {
        let user_uuid = Uuid::parse_str(user_id)?;

        #[derive(FromRow)]
        struct GameInfo {
            id: Uuid,
            game_code: String,
            player_x_id: Uuid,
            status: String,
        }

        let game: Option<GameInfo> = sqlx::query_as(
            "SELECT id, game_code, player_x_id, status::text as status
             FROM games WHERE game_code = $1",
        )
        .bind(&data.game_code)
        .fetch_optional(&self.client)
        .await?;

        let game = game.ok_or_else(|| anyhow::anyhow!("Game not found"))?;

        if game.status != "pending" {
            return Err(anyhow::anyhow!("Game is not available to join"));
        }

        if game.player_x_id == user_uuid {
            return Err(anyhow::anyhow!("Cannot join your own game"));
        }

        sqlx::query(
            "UPDATE games SET player_o_id = $1, status = 'in_progress', current_turn = 'X'
             WHERE id = $2 AND status = 'pending'",
        )
        .bind(user_uuid)
        .bind(game.id)
        .execute(&self.client)
        .await?;

        Ok(JoinGameResponse {
            message: "Joined game successfully".to_string(),
            game_id: game.id.to_string(),
            game_code: game.game_code,
        })
    }
}
