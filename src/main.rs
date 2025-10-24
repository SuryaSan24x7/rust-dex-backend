mod models;
mod handlers;
mod state;
mod errors;
mod utils;

use actix_web::{web, App, HttpServer, middleware};
use std::sync::Arc;
use parking_lot::RwLock;
use log::info;

use state::AppState;

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    env_logger::init_from_env(env_logger::Env::new().default_filter_or("info"));

    let app_state = Arc::new(RwLock::new(AppState::new()));

    info!("Starting Crypto DEX API server on http://0.0.0.0:8080");

    HttpServer::new(move || {
        App::new()
            .app_data(web::Data::new(app_state.clone()))
            .wrap(middleware::Logger::default())
            .wrap(middleware::NormalizePath::trim())
            // Health check
            .route("/health", web::get().to(handlers::health))
            // Trading pairs
            .route("/api/pairs", web::get().to(handlers::get_pairs))
            .route("/api/pairs", web::post().to(handlers::create_pair))
            // Liquidity pools
            .route("/api/pools", web::get().to(handlers::get_pools))
            .route("/api/pools", web::post().to(handlers::create_pool))
            .route("/api/pools/{pool_id}", web::get().to(handlers::get_pool))
            // Swaps
            .route("/api/swap", web::post().to(handlers::execute_swap))
            .route("/api/swap/quote", web::post().to(handlers::get_swap_quote))
            // User balances
            .route("/api/users/{user_id}/balance", web::get().to(handlers::get_user_balance))
            .route("/api/users/{user_id}/balance", web::post().to(handlers::set_user_balance))
            // Liquidity management
            .route("/api/liquidity/add", web::post().to(handlers::add_liquidity))
            .route("/api/liquidity/remove", web::post().to(handlers::remove_liquidity))
    })
    .bind("0.0.0.0:8080")?
    .run()
    .await
}
