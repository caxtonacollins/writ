use super::{redstone_price, reflector_price, World, EXPIRY, STRIKE, UNIT};
use crate::{Error, OptionKind};

const SPOT: i128 = 5_000_000;
const DAY: u64 = 86_400;

fn expired_call(w: &World) -> u32 {
    let id = w.series(OptionKind::Call);
    w.market.write(&w.user(), &id, &UNIT);
    w.advance_to(EXPIRY);
    id
}

fn secondary_was_checked(w: &World, id: u32) -> bool {
    let config = w.market.config();
    w.env.as_contract(&w.market.address, || {
        crate::oracle::settlement_price(&w.env, &config, EXPIRY)
            .map(|settlement| settlement.secondary_checked)
            .unwrap_or_else(|_| panic!("series {id} has no settlement price"))
    })
}

#[test]
fn records_price_time_and_payoff() {
    let w = World::new();
    let id = expired_call(&w);
    w.reflector.set_price(&EXPIRY, &reflector_price(SPOT));
    w.market.settle(&id);
    let series = w.market.get_series(&id);
    assert!(series.settled);
    assert_eq!(series.settlement_price, SPOT);
    assert_eq!(series.settlement_time, EXPIRY);
    assert_eq!(series.payoff_per_unit, 1_000_000);
}

#[test]
fn cannot_settle_early_or_twice() {
    let w = World::new();
    let id = w.series(OptionKind::Call);
    w.advance_to(EXPIRY - 1);
    assert_eq!(w.market.try_settle(&id), Err(Ok(Error::NotExpired)));
    w.settle_at(id, SPOT);
    assert_eq!(w.market.try_settle(&id), Err(Ok(Error::AlreadySettled)));
}

#[test]
fn price_does_not_depend_on_when_settle_is_called() {
    let w = World::new();
    let id = expired_call(&w);
    w.reflector.set_price(&EXPIRY, &reflector_price(SPOT));
    w.reflector
        .set_price(&(EXPIRY + 300), &reflector_price(2 * SPOT));
    w.advance_to(EXPIRY + 10 * 3_600);
    w.market.settle(&id);
    let series = w.market.get_series(&id);
    assert_eq!(series.settlement_price, SPOT);
    assert_eq!(series.settlement_time, EXPIRY);
}

#[test]
fn unaligned_expiry_waits_for_the_next_tick() {
    let w = World::new();
    let expiry = EXPIRY + 100;
    let tick = EXPIRY + 300;
    let id = w.market.create_series(&OptionKind::Call, &STRIKE, &expiry);
    w.reflector.set_price(&EXPIRY, &reflector_price(2 * SPOT));
    w.advance_to(expiry);
    assert_eq!(
        w.market.try_settle(&id),
        Err(Ok(Error::OraclePriceBeforeExpiry))
    );
    w.reflector.set_price(&tick, &reflector_price(SPOT));
    w.advance_to(tick);
    w.market.settle(&id);
    assert_eq!(w.market.get_series(&id).settlement_time, tick);
}

#[test]
fn falls_back_to_a_fresh_latest_price_when_history_is_gone() {
    let w = World::new();
    let id = expired_call(&w);
    let later = EXPIRY + 2 * DAY;
    w.reflector.set_price(&EXPIRY, &reflector_price(2 * SPOT));
    w.reflector.forget(&EXPIRY);
    w.reflector.set_price(&later, &reflector_price(SPOT));
    w.advance_to(later + 901);
    assert_eq!(w.market.try_settle(&id), Err(Ok(Error::OracleStale)));
    w.advance_to(later + 900);
    w.market.settle(&id);
    let series = w.market.get_series(&id);
    assert_eq!(series.settlement_price, SPOT);
    assert_eq!(series.settlement_time, later);
}

#[test]
fn rejects_unusable_primary_prices() {
    let w = World::new();
    let id = expired_call(&w);
    let unavailable = Err(Ok(Error::OracleUnavailable));
    assert_eq!(w.market.try_settle(&id), unavailable);
    for price in [0, -1, reflector_price(1) - 1] {
        w.reflector.set_price(&EXPIRY, &price);
        assert_eq!(w.market.try_settle(&id), unavailable);
    }
    w.reflector.set_price(&EXPIRY, &reflector_price(SPOT));
    w.reflector.set_resolution(&0);
    assert_eq!(w.market.try_settle(&id), unavailable);
    assert!(!w.market.get_series(&id).settled);
}

#[test]
fn deviation_limit_is_inclusive() {
    let w = World::new();
    let id = expired_call(&w);
    w.redstone.push(&(EXPIRY - 60), &redstone_price(SPOT));
    let limit = SPOT * 3 / 100;
    for price in [SPOT + limit + 1, SPOT - limit - 1] {
        w.reflector.set_price(&EXPIRY, &reflector_price(price));
        assert_eq!(w.market.try_settle(&id), Err(Ok(Error::OracleDeviation)));
    }
    w.reflector
        .set_price(&EXPIRY, &reflector_price(SPOT + limit));
    assert!(secondary_was_checked(&w, id));
    w.market.settle(&id);
}

#[test]
fn old_secondary_price_is_skipped() {
    let w = World::new();
    let id = expired_call(&w);
    w.redstone
        .push(&(EXPIRY - DAY - 1), &redstone_price(3 * SPOT));
    w.reflector.set_price(&EXPIRY, &reflector_price(SPOT));
    assert!(!secondary_was_checked(&w, id));
    w.market.settle(&id);
}

#[test]
fn missing_or_invalid_secondary_price_is_skipped() {
    let w = World::new();
    let id = expired_call(&w);
    w.reflector.set_price(&EXPIRY, &reflector_price(SPOT));
    assert!(!secondary_was_checked(&w, id));
    w.redstone.push(&(EXPIRY - 60), &0);
    assert!(!secondary_was_checked(&w, id));
    w.redstone.push(&(EXPIRY - 30), &u128::MAX);
    assert!(!secondary_was_checked(&w, id));
    w.market.settle(&id);
}

#[test]
fn cross_check_uses_the_secondary_price_in_force_at_expiry() {
    let w = World::new();
    let id = expired_call(&w);
    w.redstone
        .push(&(EXPIRY - 7_200), &redstone_price(3 * SPOT));
    w.redstone.push(&(EXPIRY - 60), &redstone_price(SPOT));
    w.redstone
        .push(&(EXPIRY + 7_200), &redstone_price(3 * SPOT));
    w.reflector.set_price(&EXPIRY, &reflector_price(SPOT));
    w.advance_to(EXPIRY + 8_000);
    assert!(secondary_was_checked(&w, id));
    w.market.settle(&id);
}

#[test]
fn cross_check_falls_back_to_the_oldest_later_price() {
    let w = World::new();
    let id = expired_call(&w);
    w.redstone.push(&(EXPIRY + 600), &redstone_price(3 * SPOT));
    w.redstone.push(&(EXPIRY + 900), &redstone_price(SPOT));
    w.reflector.set_price(&EXPIRY, &reflector_price(SPOT));
    w.advance_to(EXPIRY + 1_000);
    assert_eq!(w.market.try_settle(&id), Err(Ok(Error::OracleDeviation)));
}
