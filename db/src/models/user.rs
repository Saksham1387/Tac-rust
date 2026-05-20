use anyhow::Result;
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use crate::DB;

#[derive(Serialize, Deserialize)]
pub struct CreateUserRequest {
    pub username: String,
    pub password: String,
}

#[derive(Serialize, Deserialize)]
pub struct CreateUserResponse {
    pub user_id: String,
}

#[derive(Serialize, Deserialize, FromRow)]
pub struct User {
    pub id: String,
    pub username: String,
    pub password: Option<String>,
    pub email: Option<String>,
    pub google_id: Option<String>,
    pub auth_provider: String,
    pub avatar_url: Option<String>,
}

#[derive(Serialize, Deserialize)]
pub struct GetUserRequest {
    pub username: String,
    pub password: String,
}

#[derive(Serialize, Deserialize)]
pub struct GetUserResponse {
    pub user: User,
}

impl DB {
    pub async fn create_user(&self, data: CreateUserRequest) -> Result<CreateUserResponse> {
        let row: (String,) = sqlx::query_as(
            "INSERT INTO users (username, password) VALUES ($1, $2) RETURNING id::text",
        )
        .bind(&data.username)
        .bind(&data.password)
        .fetch_one(&self.client)
        .await?;

        Ok(CreateUserResponse { user_id: row.0 })
    }

    pub async fn get_user(&self, data: GetUserRequest) -> Result<GetUserResponse> {
        let user: User = sqlx::query_as(
            "SELECT id::text, username, password, email, google_id, auth_provider, avatar_url FROM users WHERE username = $1",
        )
        .bind(&data.username)
        .fetch_one(&self.client)
        .await?;

        Ok(GetUserResponse { user })
    }

    pub async fn find_or_create_google_user(
        &self,
        google_id: &str,
        email: &str,
        username: &str,
        avatar_url: Option<&str>,
    ) -> Result<User> {
        let user: User = sqlx::query_as(
            r#"
            WITH existing AS (
                UPDATE users
                SET
                    email = $2,
                    google_id = $1,
                    auth_provider = 'google',
                    avatar_url = $4,
                    updated_at = NOW()
                WHERE google_id = $1 OR LOWER(email) = LOWER($2)
                RETURNING id::text, username, password, email, google_id, auth_provider, avatar_url
            ),
            inserted AS (
                INSERT INTO users (username, password, email, google_id, auth_provider, avatar_url)
                SELECT $3, NULL, $2, $1, 'google', $4
                WHERE NOT EXISTS (SELECT 1 FROM existing)
                RETURNING id::text, username, password, email, google_id, auth_provider, avatar_url
            )
            SELECT * FROM existing
            UNION ALL
            SELECT * FROM inserted
            LIMIT 1
            "#,
        )
        .bind(google_id)
        .bind(email)
        .bind(username)
        .bind(avatar_url)
        .fetch_one(&self.client)
        .await?;

        Ok(user)
    }
}
