use anyhow::Error;
use redis::AsyncCommands;
use redis::aio::ConnectionManager;

#[derive(Clone)]
pub struct RedisCl {
    pub conn: ConnectionManager,
}

impl RedisCl {
    pub async fn new() -> Result<Self, Error> {
        let client = redis::Client::open("redis://127.0.0.1/")?;
        let con = ConnectionManager::new(client).await?;

        Ok(Self { conn: con })
    }

    pub fn conn(&self) -> ConnectionManager {
        self.conn.clone()
    }

    pub async fn enqueue(&self, queue: &str, payload: &serde_json::Value) -> Result<(), Error> {
        let mut conn = self.conn.clone();
        let data = serde_json::to_string(payload).map_err(|e| anyhow::anyhow!(e))?;

        println!("[Redis] Enqueuing to {queue}: {data}");

        conn.lpush::<_, _, ()>(queue, &data)
            .await
            .map_err(|e| anyhow::anyhow!("failed to enqueue to {queue}: {e}"))?;

        Ok(())
    }

    /// Blocking pop from any of `queues` with a timeout (seconds).
    /// Returns `Some((queue_name, json_value))` or `None` on timeout.
    pub async fn dequeue(
        &self,
        queues: &[&str],
        timeout_secs: f64,
    ) -> Option<(String, serde_json::Value)> {
        let mut conn = self.conn.clone();
        let result: Option<(String, String)> =
            conn.brpop(queues, timeout_secs).await.unwrap_or(None);

        result
            .and_then(|(queue, data)| serde_json::from_str(&data).ok().map(|value| (queue, value)))
    }
}
