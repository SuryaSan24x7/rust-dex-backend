use crate::models::{TradingPair, LiquidityPool, UserBalance, Swap, LiquidityPosition};
use std::collections::HashMap;

pub struct AppState {
    pub pairs: HashMap<String, TradingPair>,
    pub pools: HashMap<String, LiquidityPool>,
    pub balances: HashMap<String, UserBalance>,
    pub swaps: Vec<Swap>,
    pub liquidity_positions: HashMap<String, LiquidityPosition>,
}

impl AppState {
    pub fn new() -> Self {
        Self {
            pairs: HashMap::new(),
            pools: HashMap::new(),
            balances: HashMap::new(),
            swaps: Vec::new(),
            liquidity_positions: HashMap::new(),
        }
    }

    pub fn get_user_balance(&self, user_id: &str, token: &str) -> Option<&UserBalance> {
        let key = format!("{}:{}", user_id, token);
        self.balances.get(&key)
    }

    pub fn set_user_balance(&mut self, user_id: String, token: String, balance: rust_decimal::Decimal) {
        let key = format!("{}:{}", user_id, token);
        self.balances.insert(key, UserBalance { user_id, token, balance });
    }
}
