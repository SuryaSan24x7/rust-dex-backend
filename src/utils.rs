use rust_decimal::Decimal;

const FEE_PERCENTAGE: Decimal = Decimal::from_parts(3, 0, 0, false, 3); // 0.003 = 0.3%

/// Constant product formula: x * y = k
/// Returns amount_out for given amount_in
pub fn calculate_swap_amount(
    reserve_in: Decimal,
    reserve_out: Decimal,
    amount_in: Decimal,
) -> Decimal {
    let fee_amount = amount_in * FEE_PERCENTAGE;
    let amount_in_after_fee = amount_in - fee_amount;
    
    let numerator = amount_in_after_fee * reserve_out;
    let denominator = reserve_in + amount_in_after_fee;
    
    numerator / denominator
}

/// Calculate price impact
pub fn calculate_price_impact(
    reserve_in: Decimal,
    reserve_out: Decimal,
    amount_in: Decimal,
    amount_out: Decimal,
) -> Decimal {
    let spot_price = reserve_out / reserve_in;
    let execution_price = amount_out / amount_in;
    
    ((spot_price - execution_price) / spot_price) * Decimal::from(100)
}

/// Calculate LP shares for adding liquidity
pub fn calculate_lp_shares(
    amount_a: Decimal,
    amount_b: Decimal,
    reserve_a: Decimal,
    reserve_b: Decimal,
    total_shares: Decimal,
) -> Decimal {
    if total_shares == Decimal::ZERO {
        // Initial liquidity
        (amount_a * amount_b).sqrt()
    } else {
        let share_a = (amount_a / reserve_a) * total_shares;
        let share_b = (amount_b / reserve_b) * total_shares;
        share_a.min(share_b)
    }
}
