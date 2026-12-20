extern crate std;

use soroban_sdk::{testutils::Events as _, String};

use super::{World, EXPIRY, START, STRIKE};
use crate::{Error, OptionKind};

#[test]
fn creates_call_and_put_with_matching_collateral() {
    let w = World::new();
    let call = w.market.get_series(&w.series(OptionKind::Call));
    let put = w.market.get_series(&w.series(OptionKind::Put));
    assert_eq!((call.id, put.id), (1, 2));
    assert_eq!(call.collateral, w.xlm.address);
    assert_eq!(put.collateral, w.usdc.address);
    assert_ne!(call.token, put.token);
    assert!(!call.settled);
    let name = String::from_str(&w.env, "WRIT XLM C 0.45 20270115");
    assert_eq!(w.option(1).name(), name);
    assert_eq!(w.option(2).symbol(), String::from_str(&w.env, "WP045"));
}

#[test]
fn creation_emits_an_event() {
    let w = World::new();
    w.series(OptionKind::Call);
    let events = w.env.events().all();
    let from_market = events.filter_by_contract(&w.market.address);
    assert_eq!(from_market.events().len(), 1);
}

#[test]
fn rejects_non_positive_strike() {
    let w = World::new();
    for strike in [0, -1] {
        let result = w
            .market
            .try_create_series(&OptionKind::Call, &strike, &EXPIRY);
        assert_eq!(result, Err(Ok(Error::InvalidStrike)));
    }
}

#[test]
fn enforces_minimum_expiry_delay() {
    let w = World::new();
    let too_soon = w
        .market
        .try_create_series(&OptionKind::Call, &STRIKE, &(START + 299));
    assert_eq!(too_soon, Err(Ok(Error::InvalidExpiry)));
    w.market
        .create_series(&OptionKind::Call, &STRIKE, &(START + 300));
}

#[test]
fn rejects_unrepresentable_expiry() {
    let w = World::new();
    let result = w
        .market
        .try_create_series(&OptionKind::Call, &STRIKE, &u64::MAX);
    assert_eq!(result, Err(Ok(Error::InvalidExpiry)));
}

#[test]
fn rejects_duplicates_only() {
    let w = World::new();
    w.series(OptionKind::Call);
    let duplicate = w
        .market
        .try_create_series(&OptionKind::Call, &STRIKE, &EXPIRY);
    assert_eq!(duplicate, Err(Ok(Error::SeriesExists)));
    w.series(OptionKind::Put);
    w.market
        .create_series(&OptionKind::Call, &(STRIKE + 1), &EXPIRY);
    assert_eq!(w.market.series_count(), 3);
}

#[test]
fn lists_series_in_pages() {
    let w = World::new();
    for step in 0..5 {
        w.market
            .create_series(&OptionKind::Call, &(STRIKE + step), &EXPIRY);
    }
    let ids = |offset: u32, limit: u32| -> std::vec::Vec<u32> {
        w.market
            .list_series(&offset, &limit)
            .iter()
            .map(|series| series.id)
            .collect()
    };
    assert_eq!(ids(0, 2), [1, 2]);
    assert_eq!(ids(3, 50), [4, 5]);
    assert!(ids(5, 10).is_empty());
    assert!(ids(u32::MAX, u32::MAX).is_empty());
}

#[test]
fn unknown_series_is_reported() {
    let w = World::new();
    let user = w.user();
    let missing = Err(Ok(Error::SeriesNotFound));
    assert_eq!(w.market.try_get_series(&9), Err(Ok(Error::SeriesNotFound)));
    assert_eq!(w.market.try_write(&user, &9, &1), missing);
    assert_eq!(w.market.try_close(&user, &9, &1), missing);
    assert_eq!(w.market.try_settle(&9), missing);
    assert_eq!(
        w.market.try_post_ask(&user, &9, &1, &1),
        Err(Ok(Error::SeriesNotFound))
    );
    assert_eq!(
        w.market.try_exercise(&user, &9, &1),
        Err(Ok(Error::SeriesNotFound))
    );
    assert_eq!(
        w.market.try_reclaim(&user, &9),
        Err(Ok(Error::SeriesNotFound))
    );
}

#[test]
fn exposes_config() {
    let w = World::new();
    let config = w.market.config();
    assert_eq!(config.usdc, w.usdc.address);
    assert_eq!(config.max_deviation_bps, 300);
}
