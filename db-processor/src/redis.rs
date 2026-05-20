use anyhow::Error;
use redis::aio::{ConnectionManager, ConnectionManagerConfig};

#[derive(Clone)]
pub struct RedisCl {
    pub conn: ConnectionManager,
}

impl RedisCl {
    pub async fn new() -> Result<Self, Error> {
        let client = redis::Client::open("redis://127.0.0.1/")?;
        // Disable the default response timeout so BRPOP can wait its full server-side
        // timeout without the client tripping first.
        let config = ConnectionManagerConfig::new().set_response_timeout(None);
        let con = ConnectionManager::new_with_config(client, config).await?;
        Ok(Self { conn: con })
    }

    /// Blocking pop from any of `queues` with a timeout (seconds).
    /// Returns `Some((queue_name, json_value))` or `None` on timeout.
    pub async fn dequeue(
        &self,
        queues: &[&str],
        timeout_secs: f64,
    ) -> Option<(String, serde_json::Value)> {
        use redis::AsyncCommands;
        let mut conn = self.conn.clone();
        let result: Option<(String, String)> = match conn.brpop(queues, timeout_secs).await {
            Ok(v) => v,
            Err(e) => {
                eprintln!("[dequeue] redis error: {e}");
                None
            }
        };

        result
            .and_then(|(queue, data)| serde_json::from_str(&data).ok().map(|value| (queue, value)))
    }
}
