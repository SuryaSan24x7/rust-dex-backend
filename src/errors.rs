use actix_web::{error::ResponseError, http::StatusCode, HttpResponse};
use serde::Serialize;
use std::fmt;

#[derive(Debug, Serialize)]
pub struct ErrorResponse {
    pub error: String,
    pub message: String,
}

#[derive(Debug)]
pub enum DexError {
    PoolNotFound,
    PairNotFound,
    InsufficientLiquidity,
    InsufficientBalance,
    InvalidAmount,
    UserNotFound,
    PositionNotFound,
}

impl fmt::Display for DexError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DexError::PoolNotFound => write!(f, "Pool not found"),
            DexError::PairNotFound => write!(f, "Trading pair not found"),
            DexError::InsufficientLiquidity => write!(f, "Insufficient liquidity in pool"),
            DexError::InsufficientBalance => write!(f, "Insufficient user balance"),
            DexError::InvalidAmount => write!(f, "Invalid amount"),
            DexError::UserNotFound => write!(f, "User not found"),
            DexError::PositionNotFound => write!(f, "Liquidity position not found"),
        }
    }
}

impl ResponseError for DexError {
    fn error_response(&self) -> HttpResponse {
        let status = match self {
            DexError::PoolNotFound | DexError::PairNotFound | DexError::UserNotFound | DexError::PositionNotFound => {
                StatusCode::NOT_FOUND
            }
            DexError::InsufficientLiquidity | DexError::InsufficientBalance => StatusCode::BAD_REQUEST,
            DexError::InvalidAmount => StatusCode::BAD_REQUEST,
        };

        HttpResponse::build(status).json(ErrorResponse {
            error: format!("{:?}", self),
            message: self.to_string(),
        })
    }
}
