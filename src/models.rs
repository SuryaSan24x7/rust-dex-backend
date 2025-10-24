use serde::{Deserialize, Serialize};
use rust_decimal::Decimal;
use chrono::{DateTime, Utc};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TradingPair {
    pub id: String,
    pub token_a: String,
    pub token_b: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LiquidityPool {
    pub id: String,
    pub pair_id: String,
    pub reserve_a: Decimal,
    pub reserve_b: Decimal,
    pub total_shares: Decimal,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserBalance {
    pub user_id: String,
    pub token: String,
    pub balance: Decimal,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Swap {
    pub id: String,
    pub pool_id: String,
    pub user_id: String,
    pub token_in: String,
    pub token_out: String,
    pub amount_in: Decimal,
    pub amount_out: Decimal,
    pub timestamp: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LiquidityPosition {
    pub id: String,
    pub pool_id: String,
    pub user_id: String,
    pub shares: Decimal,
    pub created_at: DateTime<Utc>,
}

// Request/Response DTOs
#[derive(Debug, Deserialize)]
pub struct CreatePairRequest {
    pub token_a: String,
    pub token_b: String,
}

#[derive(Debug, Deserialize)]
pub struct CreatePoolRequest {
    pub pair_id: String,
    pub reserve_a: Decimal,
    pub reserve_b: Decimal,
}

#[derive(Debug, Deserialize)]
pub struct SwapRequest {
    pub pool_id: String,
    pub user_id: String,
    pub token_in: String,
    pub amount_in: Decimal,
}

#[derive(Debug, Serialize)]
pub struct SwapQuote {
    pub amount_out: Decimal,
    pub price_impact: Decimal,
    pub fee: Decimal,
}

#[derive(Debug, Deserialize)]
pub struct AddLiquidityRequest {
    pub pool_id: String,
    pub user_id: String,
    pub amount_a: Decimal,
    pub amount_b: Decimal,
}

#[derive(Debug, Deserialize)]
pub struct RemoveLiquidityRequest {
    pub pool_id: String,
    pub user_id: String,
    pub shares: Decimal,
}

#[derive(Debug, Deserialize)]
pub struct SetBalanceRequest {
    pub token: String,
    pub balance: Decimal,
}
