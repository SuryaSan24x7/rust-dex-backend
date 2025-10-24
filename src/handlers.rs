use actix_web::{web, HttpResponse};
use std::sync::Arc;
use parking_lot::RwLock;
use uuid::Uuid;
use chrono::Utc;
use rust_decimal::Decimal;
use log::info;

use crate::state::AppState;
use crate::models::*;
use crate::errors::DexError;
use crate::utils;

pub async fn health() -> HttpResponse {
    HttpResponse::Ok().json(serde_json::json!({ "status": "ok" }))
}

// Trading Pairs
pub async fn get_pairs(
    state: web::Data<Arc<RwLock<AppState>>>,
) -> HttpResponse {
    let state = state.read();
    let pairs: Vec<_> = state.pairs.values().cloned().collect();
    HttpResponse::Ok().json(pairs)
}

pub async fn create_pair(
    state: web::Data<Arc<RwLock<AppState>>>,
    req: web::Json<CreatePairRequest>,
) -> HttpResponse {
    let mut state = state.write();
    
    let pair = TradingPair {
        id: Uuid::new_v4().to_string(),
        token_a: req.token_a.clone(),
        token_b: req.token_b.clone(),
        created_at: Utc::now(),
    };
    
    let pair_id = pair.id.clone();
    state.pairs.insert(pair_id, pair.clone());
    
    info!("Created trading pair: {} / {}", req.token_a, req.token_b);
    HttpResponse::Created().json(pair)
}

// Liquidity Pools
pub async fn get_pools(
    state: web::Data<Arc<RwLock<AppState>>>,
) -> HttpResponse {
    let state = state.read();
    let pools: Vec<_> = state.pools.values().cloned().collect();
    HttpResponse::Ok().json(pools)
}

pub async fn get_pool(
    state: web::Data<Arc<RwLock<AppState>>>,
    pool_id: web::Path<String>,
) -> Result<HttpResponse, DexError> {
    let state = state.read();
    let pool = state.pools.get(pool_id.as_str()).ok_or(DexError::PoolNotFound)?;
    Ok(HttpResponse::Ok().json(pool))
}

pub async fn create_pool(
    state: web::Data<Arc<RwLock<AppState>>>,
    req: web::Json<CreatePoolRequest>,
) -> Result<HttpResponse, DexError> {
    let mut state = state.write();
    
    // Verify pair exists
    state.pairs.get(&req.pair_id).ok_or(DexError::PairNotFound)?;
    
    let pool = LiquidityPool {
        id: Uuid::new_v4().to_string(),
        pair_id: req.pair_id.clone(),
        reserve_a: req.reserve_a,
        reserve_b: req.reserve_b,
        total_shares: (req.reserve_a * req.reserve_b).sqrt(),
        created_at: Utc::now(),
    };
    
    let pool_id = pool.id.clone();
    state.pools.insert(pool_id, pool.clone());
    
    info!("Created liquidity pool with reserves: {} / {}", req.reserve_a, req.reserve_b);
    Ok(HttpResponse::Created().json(pool))
}

// Swaps
pub async fn get_swap_quote(
    state: web::Data<Arc<RwLock<AppState>>>,
    req: web::Json<SwapRequest>,
) -> Result<HttpResponse, DexError> {
    let state = state.read();
    
    let pool = state.pools.get(&req.pool_id).ok_or(DexError::PoolNotFound)?;
    
    let (reserve_in, reserve_out) = if req.token_in == "A" {
        (pool.reserve_a, pool.reserve_b)
    } else {
        (pool.reserve_b, pool.reserve_a)
    };
    
    let amount_out = utils::calculate_swap_amount(reserve_in, reserve_out, req.amount_in);
    let price_impact = utils::calculate_price_impact(reserve_in, reserve_out, req.amount_in, amount_out);
    let fee = req.amount_in * Decimal::from_parts(3, 0, 0, false, 3);
    
    let quote = SwapQuote {
        amount_out,
        price_impact,
        fee,
    };
    
    Ok(HttpResponse::Ok().json(quote))
}

pub async fn execute_swap(
    state: web::Data<Arc<RwLock<AppState>>>,
    req: web::Json<SwapRequest>,
) -> Result<HttpResponse, DexError> {
    let mut state = state.write();
    
    let pool = state.pools.get_mut(&req.pool_id).ok_or(DexError::PoolNotFound)?;
    
    // Calculate output amount
    let (reserve_in, reserve_out) = if req.token_in == "A" {
        (pool.reserve_a, pool.reserve_b)
    } else {
        (pool.reserve_b, pool.reserve_a)
    };
    
    let amount_out = utils::calculate_swap_amount(reserve_in, reserve_out, req.amount_in);
    
    if amount_out > reserve_out {
        return Err(DexError::InsufficientLiquidity);
    }
    
    // Update reserves
    if req.token_in == "A" {
        pool.reserve_a += req.amount_in;
        pool.reserve_b -= amount_out;
    } else {
        pool.reserve_b += req.amount_in;
        pool.reserve_a -= amount_out;
    }
    
    // Record swap
    let swap = Swap {
        id: Uuid::new_v4().to_string(),
        pool_id: req.pool_id.clone(),
        user_id: req.user_id.clone(),
        token_in: req.token_in.clone(),
        token_out: if req.token_in == "A" { "B".to_string() } else { "A".to_string() },
        amount_in: req.amount_in,
        amount_out,
        timestamp: Utc::now(),
    };
    
    state.swaps.push(swap.clone());
    
    info!("Executed swap: {} {} -> {}", req.amount_in, req.token_in, amount_out);
    Ok(HttpResponse::Ok().json(swap))
}

// User Balances
pub async fn get_user_balance(
    state: web::Data<Arc<RwLock<AppState>>>,
    path: web::Path<String>,
) -> Result<HttpResponse, DexError> {
    let user_id = path.into_inner();
    let state = state.read();
    
    let balances: Vec<_> = state.balances
        .values()
        .filter(|b| b.user_id == user_id)
        .cloned()
        .collect();
    
    if balances.is_empty() {
        return Err(DexError::UserNotFound);
    }
    
    Ok(HttpResponse::Ok().json(balances))
}

pub async fn set_user_balance(
    state: web::Data<Arc<RwLock<AppState>>>,
    path: web::Path<String>,
    req: web::Json<SetBalanceRequest>,
) -> HttpResponse {
    let user_id = path.into_inner();
    let mut state = state.write();
    
    state.set_user_balance(user_id.clone(), req.token.clone(), req.balance);
    
    info!("Set balance for user {}: {} {}", user_id, req.balance, req.token);
    HttpResponse::Ok().json(serde_json::json!({
        "user_id": user_id,
        "token": req.token,
        "balance": req.balance
    }))
}

// Liquidity Management
pub async fn add_liquidity(
    state: web::Data<Arc<RwLock<AppState>>>,
    req: web::Json<AddLiquidityRequest>,
) -> Result<HttpResponse, DexError> {
    let mut state = state.write();
    
    let pool = state.pools.get_mut(&req.pool_id).ok_or(DexError::PoolNotFound)?;
    
    let shares = utils::calculate_lp_shares(
        req.amount_a,
        req.amount_b,
        pool.reserve_a,
        pool.reserve_b,
        pool.total_shares,
    );
    
    pool.reserve_a += req.amount_a;
    pool.reserve_b += req.amount_b;
    pool.total_shares += shares;
    
    let position = LiquidityPosition {
        id: Uuid::new_v4().to_string(),
        pool_id: req.pool_id.clone(),
        user_id: req.user_id.clone(),
        shares,
        created_at: Utc::now(),
    };
    
    let position_id = position.id.clone();
    state.liquidity_positions.insert(position_id, position.clone());
    
    info!("Added liquidity: {} A + {} B, received {} shares", req.amount_a, req.amount_b, shares);
    Ok(HttpResponse::Ok().json(position))
}

pub async fn remove_liquidity(
    state: web::Data<Arc<RwLock<AppState>>>,
    req: web::Json<RemoveLiquidityRequest>,
) -> Result<HttpResponse, DexError> {
    let mut state = state.write();
    
    let pool = state.pools.get_mut(&req.pool_id).ok_or(DexError::PoolNotFound)?;
    
    let share_ratio = req.shares / pool.total_shares;
    let amount_a = pool.reserve_a * share_ratio;
    let amount_b = pool.reserve_b * share_ratio;
    
    pool.reserve_a -= amount_a;
    pool.reserve_b -= amount_b;
    pool.total_shares -= req.shares;
    
    info!("Removed liquidity: {} shares -> {} A + {} B", req.shares, amount_a, amount_b);
    Ok(HttpResponse::Ok().json(serde_json::json!({
        "amount_a": amount_a,
        "amount_b": amount_b,
        "shares_burned": req.shares
    })))
}
