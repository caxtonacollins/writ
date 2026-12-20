use crate::{errors::Error, types::OptionKind};

/// Fixed-point scale shared by prices, token amounts and per-unit values.
pub const SCALE: i128 = 10_000_000;
const SCALE_DECIMALS: u32 = 7;
const BPS: i128 = 10_000;

pub fn add(a: i128, b: i128) -> Result<i128, Error> {
    a.checked_add(b).ok_or(Error::MathOverflow)
}

pub fn sub(a: i128, b: i128) -> Result<i128, Error> {
    a.checked_sub(b).ok_or(Error::MathOverflow)
}

/// Computes `a * b / denominator` for non-negative inputs, rounding down.
pub fn mul_div_floor(a: i128, b: i128, denominator: i128) -> Result<i128, Error> {
    a.checked_mul(b)
        .and_then(|product| product.checked_div(denominator))
        .ok_or(Error::MathOverflow)
}

/// Computes `a * b / denominator` for non-negative inputs, rounding up.
pub fn mul_div_ceil(a: i128, b: i128, denominator: i128) -> Result<i128, Error> {
    a.checked_mul(b)
        .and_then(|product| product.checked_add(denominator - 1))
        .and_then(|padded| padded.checked_div(denominator))
        .ok_or(Error::MathOverflow)
}

/// Rescales an oracle price with `decimals` decimals to `SCALE`.
pub fn normalize_price(price: i128, decimals: u32) -> Result<i128, Error> {
    let exponent = decimals.abs_diff(SCALE_DECIMALS);
    let factor = 10i128.checked_pow(exponent).ok_or(Error::MathOverflow)?;
    if decimals >= SCALE_DECIMALS {
        Ok(price / factor)
    } else {
        price.checked_mul(factor).ok_or(Error::MathOverflow)
    }
}

pub fn within_deviation(price: i128, reference: i128, max_bps: u32) -> Result<bool, Error> {
    let gap = sub(price, reference)?.abs();
    let scaled_gap = gap.checked_mul(BPS).ok_or(Error::MathOverflow)?;
    let allowed = reference
        .checked_mul(i128::from(max_bps))
        .ok_or(Error::MathOverflow)?;
    Ok(scaled_gap <= allowed)
}

/// Collateral backing one whole option, in collateral token units.
pub fn collateral_per_unit(kind: OptionKind, strike: i128) -> i128 {
    match kind {
        OptionKind::Call => SCALE,
        OptionKind::Put => strike,
    }
}

/// Payoff of one whole option at `price`, in collateral token units, rounded down.
pub fn payoff_per_unit(kind: OptionKind, strike: i128, price: i128) -> Result<i128, Error> {
    match kind {
        OptionKind::Call if price > strike => mul_div_floor(price - strike, SCALE, price),
        OptionKind::Put if price < strike => Ok(strike - price),
        _ => Ok(0),
    }
}
