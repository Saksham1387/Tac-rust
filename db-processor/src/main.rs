use db::DB;
use serde_json::Value;
use sqlx::FromRow;

use crate::redis::RedisCl;

mod redis;

const QUEUES: &[&str] = &["events:moves", "events:games"];

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenvy::dotenv().ok();
    let db = DB::new().await?;
    let redis = RedisCl::new().await?;

    println!("[db-processor] watching queues: {QUEUES:?}");

    loop {
        match redis.dequeue(QUEUES, 5.0).await {
            Some((queue, payload)) => {
                if let Err(e) = handle_event(&db, &queue, &payload).await {
                    eprintln!("[db-processor] error processing {queue}: {e}");
                }
            }
            None => {}
        }
    }
}

async fn handle_event(db: &DB, queue: &str, payload: &Value) -> anyhow::Result<()> {
    println!("{payload:?}");
    match queue {
        "events:games" => handle_game_started(db, payload).await,
        "events:moves" => handle_move_made(db, payload).await,
        _ => Ok(()),
    }
}

/// Fired when two players join and the in-memory game begins.
/// The DB row already exists (created via create_game + join_game HTTP endpoints).
/// The game status is already 'in_progress' after join_game.
/// This event is informational; we just log it.
async fn handle_game_started(_db: &DB, payload: &Value) -> anyhow::Result<()> {
    let game_code = payload["game_code"]
        .as_str()
        .ok_or_else(|| anyhow::anyhow!("missing game_code"))?;

    println!("[db-processor] game started for code {game_code}");
    Ok(())
}

/// Fired after every move (including game-ending moves).
/// Payload shape (set in room_manager.rs):
/// { "type": "move_made", "game_code": "<code>", "player_id": "<snowflake-str>",
///   "position": <usize>, "event": "<json string>" }
async fn handle_move_made(db: &DB, payload: &Value) -> anyhow::Result<()> {
    let game_code = payload["game_code"]
        .as_str()
        .ok_or_else(|| anyhow::anyhow!("missing game_code"))?;
    let position = payload["position"]
        .as_u64()
        .ok_or_else(|| anyhow::anyhow!("missing position"))? as i32;

    #[derive(FromRow)]
    struct GameRow {
        id: uuid::Uuid,
        player_x_id: uuid::Uuid,
        player_o_id: Option<uuid::Uuid>,
        moves_count: i32,
    }

    let game: Option<GameRow> = sqlx::query_as(
        "SELECT id, player_x_id, player_o_id, moves_count FROM games WHERE game_code = $1",
    )
    .bind(game_code)
    .fetch_optional(&db.client)
    .await?;

    let game = match game {
        Some(g) => g,
        None => {
            return Err(anyhow::anyhow!(
                "no game found for game_code {game_code} when processing move"
            ));
        }
    };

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
    .execute(&db.client)
    .await?;

    sqlx::query("UPDATE games SET moves_count = moves_count + 1 WHERE id = $1")
        .bind(game.id)
        .execute(&db.client)
        .await?;

    let event_str = payload["event"].as_str().unwrap_or("{}");
    let event: Value = serde_json::from_str(event_str).unwrap_or_default();
    let event_type = event["type"].as_str().unwrap_or("");

    match event_type {
        "GameWon" => {
            let winner_symbol = if move_no % 2 == 0 { "X" } else { "O" };
            sqlx::query(
                "UPDATE games SET status = 'completed', winner = $1, ended_at = NOW() WHERE id = $2",
            )
            .bind(winner_symbol)
            .bind(game.id)
            .execute(&db.client)
            .await?;

            update_user_stats(db, game.player_x_id, player_o_id, Some(winner_symbol)).await?;
        }
        "GameDraw" => {
            sqlx::query("UPDATE games SET status = 'completed', ended_at = NOW() WHERE id = $1")
                .bind(game.id)
                .execute(&db.client)
                .await?;

            update_user_stats(db, game.player_x_id, player_o_id, None).await?;
        }
        _ => {}
    }

    Ok(())
}

async fn update_user_stats(
    db: &DB,
    player_x_id: uuid::Uuid,
    player_o_id: uuid::Uuid,
    winner_symbol: Option<&str>,
) -> anyhow::Result<()> {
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
        .execute(&db.client)
        .await?;
    }

    Ok(())
}
