use soroban_sdk::{Env, String};

use crate::{
    naming::{token_name, token_symbol},
    Error, OptionKind,
};

#[test]
fn formats_strikes_and_dates() {
    let env = Env::default();
    let cases = [
        (4_500_000, 1_798_329_600, "WRIT XLM C 0.45 20261227"),
        (1_250_000, 951_782_400, "WRIT XLM C 0.125 20000229"),
        (120_000_000, 1_735_689_599, "WRIT XLM C 12.00 20241231"),
        (1, 0, "WRIT XLM C 0.0000001 19700101"),
    ];
    for (strike, expiry, expected) in cases {
        let name = token_name(&env, OptionKind::Call, strike, expiry);
        assert_eq!(name, Ok(String::from_str(&env, expected)));
    }
}

#[test]
fn formats_symbols() {
    let env = Env::default();
    let cases = [
        (OptionKind::Call, 4_500_000, "WC045"),
        (OptionKind::Put, 1_250_000, "WP0125"),
        (OptionKind::Put, 120_000_000, "WP1200"),
    ];
    for (kind, strike, expected) in cases {
        let symbol = token_symbol(&env, kind, strike);
        assert_eq!(symbol, String::from_str(&env, expected));
    }
}

#[test]
fn handles_extreme_inputs() {
    let env = Env::default();
    let last_day = 253_402_300_799;
    assert!(token_name(&env, OptionKind::Call, i128::MAX, last_day).is_ok());
    let beyond = token_name(&env, OptionKind::Call, 1, last_day + 1);
    assert_eq!(beyond, Err(Error::InvalidExpiry));
}
