use super::{World, EXPIRY, FUNDING, STRIKE, UNIT};
use crate::{Error, OptionKind};

#[test]
fn writing_a_call_locks_xlm_one_to_one() {
    let w = World::new();
    let writer = w.user();
    let id = w.series(OptionKind::Call);
    w.market.write(&writer, &id, &(100 * UNIT));
    assert_eq!(w.xlm.balance(&writer), FUNDING - 100 * UNIT);
    assert_eq!(w.xlm.balance(&w.market.address), 100 * UNIT);
    assert_eq!(w.option(id).balance(&writer), 100 * UNIT);
    assert_eq!(w.market.position(&writer, &id), 100 * UNIT);
    assert_eq!(w.market.get_series(&id).total_written, 100 * UNIT);
}

#[test]
fn writing_a_put_locks_strike_in_usdc() {
    let w = World::new();
    let writer = w.user();
    let id = w.series(OptionKind::Put);
    w.market.write(&writer, &id, &(100 * UNIT));
    assert_eq!(w.usdc.balance(&w.market.address), 45 * UNIT);
    assert_eq!(w.option(id).balance(&writer), 100 * UNIT);
}

#[test]
fn put_collateral_rounds_up() {
    let w = World::new();
    let writer = w.user();
    let id = w.series(OptionKind::Put);
    w.market.write(&writer, &id, &1);
    assert_eq!(w.usdc.balance(&w.market.address), 1);
    w.market.close(&writer, &id, &1);
    assert_eq!(w.usdc.balance(&writer), FUNDING - 1);
}

#[test]
fn repeated_writes_accumulate() {
    let w = World::new();
    let (a, b) = (w.user(), w.user());
    let id = w.series(OptionKind::Call);
    w.market.write(&a, &id, &(2 * UNIT));
    w.market.write(&a, &id, &(3 * UNIT));
    w.market.write(&b, &id, &(4 * UNIT));
    assert_eq!(w.market.position(&a, &id), 5 * UNIT);
    assert_eq!(w.market.position(&b, &id), 4 * UNIT);
    assert_eq!(w.market.get_series(&id).total_written, 9 * UNIT);
}

#[test]
fn close_returns_collateral() {
    let w = World::new();
    let writer = w.user();
    let id = w.series(OptionKind::Put);
    w.market.write(&writer, &id, &(10 * UNIT));
    w.market.close(&writer, &id, &(4 * UNIT));
    assert_eq!(w.market.position(&writer, &id), 6 * UNIT);
    assert_eq!(w.usdc.balance(&w.market.address), 6 * STRIKE);
    w.market.close(&writer, &id, &(6 * UNIT));
    assert_eq!(w.usdc.balance(&writer), FUNDING);
    assert_eq!(w.option(id).balance(&writer), 0);
    assert_eq!(w.market.get_series(&id).total_written, 0);
}

#[test]
fn close_is_limited_to_the_written_position() {
    let w = World::new();
    let (writer, holder) = (w.user(), w.user());
    let id = w.series(OptionKind::Call);
    w.market.write(&writer, &id, &(5 * UNIT));
    w.option(id).transfer(&writer, &holder, &(2 * UNIT));
    let not_a_writer = w.market.try_close(&holder, &id, &UNIT);
    assert_eq!(not_a_writer, Err(Ok(Error::InsufficientPosition)));
    let too_much = w.market.try_close(&writer, &id, &(6 * UNIT));
    assert_eq!(too_much, Err(Ok(Error::InsufficientPosition)));
    assert!(w.market.try_close(&writer, &id, &(4 * UNIT)).is_err());
    assert_eq!(w.market.position(&writer, &id), 5 * UNIT);
    w.market.close(&writer, &id, &(3 * UNIT));
}

#[test]
fn rejects_non_positive_amounts() {
    let w = World::new();
    let user = w.user();
    let id = w.series(OptionKind::Call);
    let invalid = Err(Ok(Error::InvalidAmount));
    for amount in [0, -1, i128::MIN] {
        assert_eq!(w.market.try_write(&user, &id, &amount), invalid);
        assert_eq!(w.market.try_close(&user, &id, &amount), invalid);
        assert_eq!(
            w.market.try_exercise(&user, &id, &amount),
            Err(Ok(Error::InvalidAmount))
        );
    }
}

#[test]
fn writing_and_closing_stop_at_expiry() {
    let w = World::new();
    let writer = w.user();
    let id = w.series(OptionKind::Call);
    w.advance_to(EXPIRY - 1);
    w.market.write(&writer, &id, &UNIT);
    w.advance_to(EXPIRY);
    let expired = Err(Ok(Error::Expired));
    assert_eq!(w.market.try_write(&writer, &id, &UNIT), expired);
    assert_eq!(w.market.try_close(&writer, &id, &UNIT), expired);
}

#[test]
fn overflowing_amounts_are_rejected() {
    let w = World::new();
    let writer = w.user();
    let id = w.series(OptionKind::Put);
    let result = w.market.try_write(&writer, &id, &i128::MAX);
    assert_eq!(result, Err(Ok(Error::MathOverflow)));
}

#[test]
fn writing_without_funds_changes_nothing() {
    let w = World::new();
    let writer = w.user();
    let id = w.series(OptionKind::Call);
    assert!(w.market.try_write(&writer, &id, &(FUNDING + 1)).is_err());
    assert_eq!(w.market.position(&writer, &id), 0);
    assert_eq!(w.market.get_series(&id).total_written, 0);
}
