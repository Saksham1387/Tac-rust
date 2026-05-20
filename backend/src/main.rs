use std::sync::Arc;

use actix_cors::Cors;
use actix_web::{
    App, HttpServer, http,
    web::{self, post, resource},
};
use anyhow::Result;
use db::DB;
use futures_util::lock::Mutex;

use crate::{
    redis::RedisCl,
    room_manager::RoomManager,
    routes::{
        create_game, create_user, get_game_detail, get_game_history, get_user_stats,
        google_oauth_handler, join_game, list_games, sign_in,
    },
    ws_handler::ws_handler,
};

pub mod config;
pub mod game_manager;
pub mod google_oauth;
pub mod middleware;
pub mod redis;
pub mod room_manager;
pub mod routes;
pub mod ws_handler;

#[actix_web::main]
async fn main() -> Result<()> {
    dotenvy::dotenv().ok();
    let db_client = DB::new().await?;
    let redis_client = RedisCl::new().await?;
    let room_manager = Arc::new(Mutex::new(RoomManager::new(redis_client.clone())));

    HttpServer::new(move || {
        let cors = Cors::default()
            .allowed_origin("http://localhost:3000")
            .allowed_origin("http://127.0.0.1:3000")
            .allowed_methods(vec!["GET", "POST", "PUT", "DELETE", "OPTIONS"])
            .allowed_headers(vec![
                http::header::AUTHORIZATION,
                http::header::CONTENT_TYPE,
                http::header::ACCEPT,
            ])
            .max_age(3600);

        App::new()
            .wrap(cors)
            .service(resource("/signup").route(post().to(create_user)))
            .service(web::resource("/signin").route(web::post().to(sign_in)))
            .service(web::resource("/ws").route(web::get().to(ws_handler)))
            .service(
                web::scope("/api/v1")
                    .route("/create_game", web::post().to(create_game))
                    .route("/games", web::get().to(list_games))
                    .route("/join_game", web::post().to(join_game))
                    .route("/get_game_history", web::get().to(get_game_history))
                    .route("/game/{gameId}", web::get().to(get_game_detail))
                    .route("/user/stats", web::get().to(get_user_stats))
                    .route(
                        "/sessions/oauth/google",
                        web::get().to(google_oauth_handler),
                    ),
            )
            .app_data(web::Data::new(db_client.clone()))
            .app_data(web::Data::new(crate::google_oauth::AppState::init()))
            .app_data(web::Data::new(room_manager.clone()))
            .app_data(web::Data::new(redis_client.clone()))
    })
    .bind(("127.0.0.1", 8080))?
    .run()
    .await?;

    Ok(())
}
