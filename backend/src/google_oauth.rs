use actix_web::web;
use reqwest::{Client, StatusCode, Url};
use serde::Deserialize;
use std::error::Error;

use crate::config;

#[derive(Deserialize)]
pub struct OAuthResponse {
    pub access_token: String,
    pub id_token: String,
}

fn google_error_message(context: &str, status: StatusCode, body: &str) -> String {
    if body.trim().is_empty() {
        return format!("{context}: Google returned HTTP {status}");
    }

    format!("{context}: Google returned HTTP {status}: {body}")
}

pub struct AppState {
    pub env: config::Config,
}

impl AppState {
    pub fn init() -> AppState {
        AppState {
            env: config::Config::init(),
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct QueryCode {
    pub code: String,
    pub state: String,
}

#[derive(Deserialize)]
pub struct GoogleUserResult {
    pub id: String,
    pub email: String,
    pub verified_email: bool,
    pub name: String,
    pub given_name: Option<String>,
    pub family_name: Option<String>,
    pub picture: Option<String>,
    pub locale: Option<String>,
}

pub async fn request_token(
    authorization_code: &str,
    data: &web::Data<AppState>,
) -> Result<OAuthResponse, Box<dyn Error>> {
    let redirect_url = data.env.google_oauth_redirect_url.to_owned();
    let client_secret = data.env.google_oauth_client_secret.to_owned();
    let client_id = data.env.google_oauth_client_id.to_owned();

    let root_url = "https://oauth2.googleapis.com/token";
    let client = Client::new();

    let params = [
        ("grant_type", "authorization_code"),
        ("redirect_uri", redirect_url.as_str()),
        ("client_id", client_id.as_str()),
        ("code", authorization_code),
        ("client_secret", client_secret.as_str()),
    ];
    let response = client.post(root_url).form(&params).send().await?;

    let status = response.status();

    if status.is_success() {
        let oauth_response = response.json::<OAuthResponse>().await?;
        Ok(oauth_response)
    } else {
        let body = response.text().await.unwrap_or_default();
        Err(From::from(google_error_message(
            "Failed to retrieve Google access token",
            status,
            &body,
        )))
    }
}

pub async fn get_google_user(
    access_token: &str,
    id_token: &str,
) -> Result<GoogleUserResult, Box<dyn Error>> {
    let client = Client::new();
    let mut url = Url::parse("https://www.googleapis.com/oauth2/v1/userinfo").unwrap();
    url.query_pairs_mut().append_pair("alt", "json");
    url.query_pairs_mut()
        .append_pair("access_token", access_token);

    let response = client.get(url).bearer_auth(id_token).send().await?;

    let status = response.status();

    if status.is_success() {
        let user_info = response.json::<GoogleUserResult>().await?;
        Ok(user_info)
    } else {
        let body = response.text().await.unwrap_or_default();
        Err(From::from(google_error_message(
            "Failed to retrieve Google user information",
            status,
            &body,
        )))
    }
}
