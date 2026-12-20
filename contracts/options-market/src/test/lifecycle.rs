use super::{World, EXPIRY, FUNDING, STRIKE, UNIT};
use crate::{Error, OptionKind};

const SIZE: i128 = 100 * UNIT;
const PREMIUM: i128 = 200_000;

struct Outcome {
    holder_payoff: i128,
    writer_reclaim: i128,
}

fn run(kind: OptionKind, settlement_price: i128) -> Outcome {
    let w = World::new();
    let (writer, buyer) = (w.user(), w.user());
    let id = w.series(kind);
    w.market.write(&writer, &id, &SIZE);
    let ask = w.market.post_ask(&writer, &id, &SIZE, &PREMIUM);
    w.market.fill(&buyer, &ask, &SIZE);
    w.settle_at(id, settlement_price);

    let holder_payoff = w.market.exercise(&buyer, &id, &SIZE);
    let writer_reclaim = w.market.reclaim(&writer, &id);
    let premium = 100 * PREMIUM;
    let (collateral, deposited, usdc_paid, usdc_returned) = match kind {
        OptionKind::Call => (&w.xlm, SIZE, 0, 0),
        OptionKind::Put => (&w.usdc, 100 * STRIKE, premium, premium),
    };
    assert_eq!(
        collateral.balance(&buyer),
        FUNDING + holder_payoff - usdc_paid
    );
    assert_eq!(
        collateral.balance(&writer),
        FUNDING - deposited + writer_reclaim + usdc_returned
    );
    assert_eq!(
        collateral.balance(&w.market.address),
        deposited - holder_payoff - writer_reclaim
    );
    assert_eq!(w.option(id).balance(&buyer), 0);
    assert_eq!(w.market.position(&writer, &id), 0);
    Outcome {
        holder_payoff,
        writer_reclaim,
    }
}

#[test]
fn call_in_the_money() {
    let outcome = run(OptionKind::Call, 5_000_000);
    assert_eq!(outcome.holder_payoff, 10 * UNIT);
    assert_eq!(outcome.writer_reclaim, 90 * UNIT);
}

#[test]
fn call_out_of_the_money() {
    let outcome = run(OptionKind::Call, 4_000_000);
    assert_eq!(outcome.holder_payoff, 0);
    assert_eq!(outcome.writer_reclaim, SIZE);
}

#[test]
fn put_in_the_money() {
    let outcome = run(OptionKind::Put, 4_000_000);
    assert_eq!(outcome.holder_payoff, 5 * UNIT);
    assert_eq!(outcome.writer_reclaim, 40 * UNIT);
}

#[test]
fn put_out_of_the_money() {
    let outcome = run(OptionKind::Put, 5_000_000);
    assert_eq!(outcome.holder_payoff, 0);
    assert_eq!(outcome.writer_reclaim, 45 * UNIT);
}

#[test]
fn strike_equal_to_spot_pays_nothing() {
    for kind in [OptionKind::Call, OptionKind::Put] {
        assert_eq!(run(kind, STRIKE).holder_payoff, 0);
    }
}

#[test]
fn redemption_requires_settlement() {
    let w = World::new();
    let writer = w.user();
    let id = w.series(OptionKind::Call);
    w.market.write(&writer, &id, &UNIT);
    w.advance_to(EXPIRY);
    assert_eq!(
        w.market.try_exercise(&writer, &id, &UNIT),
        Err(Ok(Error::NotSettled))
    );
    assert_eq!(
        w.market.try_reclaim(&writer, &id),
        Err(Ok(Error::NotSettled))
    );
}

#[test]
fn reclaim_pays_once_and_only_writers() {
    let w = World::new();
    let (writer, stranger) = (w.user(), w.user());
    let id = w.series(OptionKind::Call);
    w.market.write(&writer, &id, &UNIT);
    w.settle_at(id, STRIKE);
    let nothing = Err(Ok(Error::NothingToReclaim));
    assert_eq!(w.market.try_reclaim(&stranger, &id), nothing);
    w.market.reclaim(&writer, &id);
    assert_eq!(w.market.try_reclaim(&writer, &id), nothing);
}

#[test]
fn exercise_is_limited_to_held_tokens_and_can_be_split() {
    let w = World::new();
    let writer = w.user();
    let id = w.series(OptionKind::Call);
    w.market.write(&writer, &id, &(3 * UNIT));
    w.settle_at(id, 5_000_000);
    assert!(w
        .market
        .try_exercise(&writer, &id, &(3 * UNIT + 1))
        .is_err());
    assert_eq!(w.market.exercise(&writer, &id, &UNIT), UNIT / 10);
    assert_eq!(w.market.exercise(&writer, &id, &(2 * UNIT)), UNIT / 5);
    assert!(w.market.try_exercise(&writer, &id, &1).is_err());
}

#[test]
fn unsold_tokens_can_be_recovered_and_exercised_after_settlement() {
    let w = World::new();
    let writer = w.user();
    let id = w.series(OptionKind::Call);
    w.market.write(&writer, &id, &UNIT);
    let ask = w.market.post_ask(&writer, &id, &UNIT, &PREMIUM);
    w.settle_at(id, 5_000_000);
    w.market.cancel_ask(&writer, &ask);
    w.market.exercise(&writer, &id, &UNIT);
    w.market.reclaim(&writer, &id);
    assert_eq!(w.xlm.balance(&writer), FUNDING);
}

#[test]
fn series_do_not_share_collateral_accounting() {
    let w = World::new();
    let (a, b) = (w.user(), w.user());
    let low = w.series(OptionKind::Call);
    let high = w
        .market
        .create_series(&OptionKind::Call, &(2 * STRIKE), &EXPIRY);
    w.market.write(&a, &low, &(10 * UNIT));
    w.market.write(&b, &high, &(10 * UNIT));
    w.settle_at(low, 5_000_000);
    w.market.settle(&high);
    w.market.exercise(&a, &low, &(10 * UNIT));
    w.market.reclaim(&a, &low);
    assert_eq!(w.xlm.balance(&w.market.address), 10 * UNIT);
    assert_eq!(w.market.reclaim(&b, &high), 10 * UNIT);
}
