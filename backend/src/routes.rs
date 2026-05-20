use actix_web::{
    HttpResponse, Responder, Result,
    error::{ErrorInternalServerError, ErrorUnauthorized},
    http::header::LOCATION,
    web::{self, Data, Json, Path, Query},
};
use argon2::{
    Argon2,
    password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString, rand_core::OsRng},
};
use chrono::{Duration, Utc};
use db::{
    DB,
    models::{
        game::{GameHistoryResponse, UserStatsResponse},
        room::{JoinGameRequest, ListGamesResponse},
        user::{CreateUserRequest, CreateUserResponse, GetUserRequest},
    },
};
use jsonwebtoken::{EncodingKey, Header, encode};
use reqwest::Url;
use serde::{Deserialize, Serialize};
use std::env;
use std::time::{SystemTime, UNIX_EPOCH};

use crate::{
    google_oauth::{AppState, QueryCode, get_google_user, request_token},
    middleware::JwtClaims,
};

#[derive(Serialize, Deserialize)]
pub enum GameMessageType {
    MakeMove(String),
}

#[derive(Serialize, Deserialize, Clone)]
pub struct Claims {
    pub user_id: String,
    pub exp: usize,
}

#[derive(Serialize, Deserialize)]
pub struct GameMessage {
    pub game_code: String,
    pub message: GameMessageType,
}

#[derive(Serialize, Deserialize)]
pub enum Message {
    JoinGame(String),
    LeaveGame(String),
    SpectateGame(String),
    Message(GameMessage),
}

#[derive(Serialize)]
struct ErrorResponse {
    message: String,
}

#[derive(Serialize)]
pub struct SignInResponse {
    pub token: String,
    pub user_id: String,
    pub username: String,
}

pub async fn google_oauth_handler(
    query: web::Query<QueryCode>,
    db: web::Data<DB>,
    data: web::Data<AppState>,
) -> impl Responder {
    let code = &query.code;
    let state = &query.state;

    if code.is_empty() {
        return HttpResponse::Unauthorized().json(
            serde_json::json!({"status": "fail", "message": "Authorization code not provided!"}),
        );
    }

    let token_response = request_token(code.as_str(), &data).await;
    if token_response.is_err() {
        let message = token_response.err().unwrap().to_string();
        return HttpResponse::BadGateway()
            .json(serde_json::json!({"status": "fail", "message": message}));
    }

    let token_response = token_response.unwrap();
    let google_user = get_google_user(&token_response.access_token, &token_response.id_token).await;

    if google_user.is_err() {
        let message = google_user.err().unwrap().to_string();
        return HttpResponse::BadGateway()
            .json(serde_json::json!({"status": "fail", "message": message}));
    }

    let google_user = google_user.unwrap();

    if !google_user.verified_email {
        return HttpResponse::Unauthorized().json(
            serde_json::json!({"status": "fail", "message": "Google email is not verified"}),
        );
    }

    let email = google_user.email.to_lowercase();
    let username = format!(
        "{}-{}",
        google_user.name.replace(' ', "-").to_lowercase(),
        &google_user.id[..8.min(google_user.id.len())]
    );
    let user = match db
        .find_or_create_google_user(
            &google_user.id,
            &email,
            &username,
            google_user.picture.as_deref(),
        )
        .await
    {
        Ok(user) => user,
        Err(err) => {
            return HttpResponse::InternalServerError()
                .json(serde_json::json!({"status": "fail", "message": err.to_string()}));
        }
    };

    let jwt_secret = data.env.jwt_secret.to_owned();
    let now = Utc::now();
    let exp = (now + Duration::minutes(data.env.jwt_max_age)).timestamp() as usize;
    let claims = Claims {
        user_id: user.id.clone(),
        exp,
    };

    let token = match encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(jwt_secret.as_ref()),
    ) {
        Ok(token) => token,
        Err(err) => {
            return HttpResponse::InternalServerError()
                .json(serde_json::json!({"status": "fail", "message": err.to_string()}));
        }
    };

    let frontend_origin = data.env.client_origin.to_owned();
    let callback_path = if state.starts_with('/') {
        state.as_str()
    } else {
        "/auth/oauth/google"
    };
    let callback_url = format!("{}{}", frontend_origin, callback_path);
    let mut redirect_url = match Url::parse(&callback_url) {
        Ok(url) => url,
        Err(err) => {
            return HttpResponse::InternalServerError()
                .json(serde_json::json!({"status": "fail", "message": err.to_string()}));
        }
    };
    redirect_url
        .query_pairs_mut()
        .append_pair("token", &token)
        .append_pair("user_id", &user.id)
        .append_pair("username", &user.username);

    HttpResponse::Found()
        .append_header((LOCATION, redirect_url.to_string()))
        .finish()
}

fn sign_jwt(user_id: &str) -> anyhow::Result<String> {
    let secret = env::var("SECRET_KEY").map_err(|_| anyhow::anyhow!("SECRET_KEY not set"))?;
    let exp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs() as usize
        + 7 * 24 * 3600;
    let claims = Claims {
        user_id: user_id.to_string(),
        exp,
    };
    let token = encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(secret.as_bytes()),
    )?;
    Ok(token)
}

// --- Auth endpoints (no JWT required) ---

pub async fn create_user(
    data: Data<DB>,
    request: Json<CreateUserRequest>,
) -> Result<Json<CreateUserResponse>> {
    let db = data.into_inner();
    let mut body = request.into_inner();

    let salt = SaltString::generate(&mut OsRng);
    let hashed = Argon2::default()
        .hash_password(body.password.as_bytes(), &salt)
        .map_err(|e| ErrorInternalServerError(e.to_string()))?
        .to_string();
    body.password = hashed;

    let user = db
        .create_user(body)
        .await
        .map_err(|e| ErrorInternalServerError(e.to_string()))?;
    Ok(Json(user))
}

pub async fn sign_in(
    data: Data<DB>,
    request: Json<GetUserRequest>,
) -> Result<Json<SignInResponse>> {
    let db = data.into_inner();
    let body = request.into_inner();
    let plain_password = body.password.clone();

    let resp = db
        .get_user(body)
        .await
        .map_err(|_| ErrorUnauthorized("Invalid credentials"))?;

    let password_hash = resp
        .user
        .password
        .as_deref()
        .ok_or_else(|| ErrorUnauthorized("Invalid credentials"))?;

    let parsed_hash =
        PasswordHash::new(password_hash).map_err(|_| ErrorUnauthorized("Invalid credentials"))?;
    Argon2::default()
        .verify_password(plain_password.as_bytes(), &parsed_hash)
        .map_err(|_| ErrorUnauthorized("Invalid credentials"))?;

    let token = sign_jwt(&resp.user.id).map_err(|e| ErrorInternalServerError(e.to_string()))?;

    Ok(Json(SignInResponse {
        token,
        user_id: resp.user.id,
        username: resp.user.username,
    }))
}

// --- Game endpoints (JWT required) ---

pub async fn create_game(claims: JwtClaims, data: Data<DB>) -> Result<HttpResponse> {
    let db = data.into_inner();

    let game = db
        .create_game(&claims.0.user_id)
        .await
        .map_err(|e| ErrorInternalServerError(e.to_string()))?;

    Ok(HttpResponse::Created().json(game))
}

#[derive(Deserialize)]
pub struct ListGamesQuery {
    pub status: Option<String>,
    pub page: Option<i64>,
    pub limit: Option<i64>,
}

pub async fn list_games(
    _claims: JwtClaims,
    data: Data<DB>,
    query: Query<ListGamesQuery>,
) -> Result<Json<ListGamesResponse>> {
    let db = data.into_inner();
    let page = query.page.unwrap_or(1).max(1);
    let limit = query.limit.unwrap_or(10).clamp(1, 100);

    let games = db
        .list_games(query.status.as_deref(), page, limit)
        .await
        .map_err(|e| ErrorInternalServerError(e.to_string()))?;

    Ok(Json(games))
}

pub async fn join_game(
    claims: JwtClaims,
    data: Data<DB>,
    request: Json<JoinGameRequest>,
) -> Result<HttpResponse> {
    let db = data.into_inner();
    let body = request.into_inner();

    let result = db.join_game(&claims.0.user_id, body).await;

    match result {
        Ok(resp) => Ok(HttpResponse::Ok().json(resp)),
        Err(e) => {
            let msg = e.to_string();
            if msg.contains("not found") {
                Ok(HttpResponse::NotFound().json(ErrorResponse {
                    message: "Game not found".to_string(),
                }))
            } else if msg.contains("not available") {
                Ok(HttpResponse::Conflict().json(ErrorResponse {
                    message: "Game is not available to join".to_string(),
                }))
            } else if msg.contains("own game") {
                Ok(HttpResponse::BadRequest().json(ErrorResponse {
                    message: "Cannot join your own game".to_string(),
                }))
            } else {
                Err(ErrorInternalServerError(msg))
            }
        }
    }
}

// --- Game History endpoints (JWT required) ---

#[derive(Deserialize)]
pub struct GameHistoryQuery {
    #[serde(rename = "userId")]
    pub user_id: Option<String>,
    pub page: Option<i64>,
    pub limit: Option<i64>,
}

pub async fn get_game_history(
    claims: JwtClaims,
    data: Data<DB>,
    query: Query<GameHistoryQuery>,
) -> Result<Json<GameHistoryResponse>> {
    let db = data.into_inner();
    let page = query.page.unwrap_or(1).max(1);
    let limit = query.limit.unwrap_or(10).clamp(1, 100);

    let history = db
        .get_game_history(&claims.0.user_id, query.user_id.as_deref(), page, limit)
        .await
        .map_err(|e| ErrorInternalServerError(e.to_string()))?;

    Ok(Json(history))
}

pub async fn get_game_detail(
    _claims: JwtClaims,
    data: Data<DB>,
    path: Path<String>,
) -> Result<HttpResponse> {
    let db = data.into_inner();
    let game_id = path.into_inner();

    let result = db.get_game_detail(&game_id).await;

    match result {
        Ok(detail) => Ok(HttpResponse::Ok().json(detail)),
        Err(e) => {
            let msg = e.to_string();
            if msg.contains("not found") {
                Ok(HttpResponse::NotFound().json(ErrorResponse {
                    message: "Game not found".to_string(),
                }))
            } else {
                Err(ErrorInternalServerError(msg))
            }
        }
    }
}

// --- User Stats endpoint (JWT required) ---

pub async fn get_user_stats(claims: JwtClaims, data: Data<DB>) -> Result<Json<UserStatsResponse>> {
    let db = data.into_inner();

    let stats = db
        .get_user_stats(&claims.0.user_id)
        .await
        .map_err(|e| ErrorInternalServerError(e.to_string()))?;

    Ok(Json(stats))
}
