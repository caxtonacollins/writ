use crate::{
    math::{
        mul_div_ceil, mul_div_floor, normalize_price, payoff_per_unit, within_deviation, SCALE,
    },
    Error, OptionKind,
};

#[test]
fn rounds_in_the_requested_direction() {
    assert_eq!(mul_div_floor(10, 1, 3), Ok(3));
    assert_eq!(mul_div_ceil(10, 1, 3), Ok(4));
    assert_eq!(mul_div_ceil(9, 1, 3), Ok(3));
}

#[test]
fn reports_overflow() {
    let overflow = Err(Error::MathOverflow);
    assert_eq!(mul_div_floor(i128::MAX, 2, 1), overflow);
    assert_eq!(mul_div_ceil(i128::MAX, 1, 2), overflow);
    assert_eq!(normalize_price(i128::MAX, 0), overflow);
    assert_eq!(normalize_price(1, 60), overflow);
}

#[test]
fn normalizes_any_decimals() {
    assert_eq!(normalize_price(11_844_618_652_029, 14), Ok(1_184_461));
    assert_eq!(normalize_price(11_879_985, 8), Ok(1_187_998));
    assert_eq!(normalize_price(45, 2), Ok(4_500_000));
    assert_eq!(normalize_price(7, 7), Ok(7));
}

#[test]
fn deviation_is_symmetric_around_the_reference() {
    assert_eq!(within_deviation(103, 100, 300), Ok(true));
    assert_eq!(within_deviation(97, 100, 300), Ok(true));
    assert_eq!(within_deviation(104, 100, 300), Ok(false));
    assert_eq!(within_deviation(96, 100, 300), Ok(false));
}

#[test]
fn call_payoff_never_exceeds_one_unit() {
    let payoff = payoff_per_unit(OptionKind::Call, 1, i128::MAX / SCALE);
    assert!(payoff.is_ok_and(|value| value < SCALE));
}
