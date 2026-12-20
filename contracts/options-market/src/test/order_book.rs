use soroban_sdk::{testutils::storage::Instance as _, Address};

use super::{World, EXPIRY, FUNDING, UNIT};
use crate::{Error, OptionKind};

const PRICE: i128 = 200_000;

fn with_ask(w: &World) -> (Address, u32, u64) {
    let seller = w.user();
    let id = w.series(OptionKind::Call);
    w.market.write(&seller, &id, &(10 * UNIT));
    let ask = w.market.post_ask(&seller, &id, &(10 * UNIT), &PRICE);
    (seller, id, ask)
}

#[test]
fn posting_escrows_tokens() {
    let w = World::new();
    let (seller, id, ask_id) = with_ask(&w);
    assert_eq!(w.option(id).balance(&seller), 0);
    assert_eq!(w.option(id).balance(&w.market.address), 10 * UNIT);
    let ask = w.market.get_ask(&ask_id);
    assert_eq!((ask.amount, ask.price), (10 * UNIT, PRICE));
    assert_eq!(w.market.list_asks(&id, &0, &50).len(), 1);
}

#[test]
fn partial_then_full_fill() {
    let w = World::new();
    let (seller, id, ask_id) = with_ask(&w);
    let buyer = w.user();
    w.market.fill(&buyer, &ask_id, &(4 * UNIT));
    assert_eq!(w.option(id).balance(&buyer), 4 * UNIT);
    assert_eq!(w.usdc.balance(&seller), FUNDING + 4 * PRICE);
    assert_eq!(w.market.get_ask(&ask_id).amount, 6 * UNIT);
    w.market.fill(&buyer, &ask_id, &(6 * UNIT));
    assert_eq!(w.usdc.balance(&buyer), FUNDING - 10 * PRICE);
    assert_eq!(w.market.try_get_ask(&ask_id), Err(Ok(Error::AskNotFound)));
    assert!(w.market.list_asks(&id, &0, &50).is_empty());
}

#[test]
fn smallest_fill_is_never_free() {
    let w = World::new();
    let (seller, _, ask_id) = with_ask(&w);
    w.market.fill(&w.user(), &ask_id, &1);
    assert_eq!(w.usdc.balance(&seller), FUNDING + 1);
}

#[test]
fn cancel_after_partial_fill_returns_the_rest() {
    let w = World::new();
    let (seller, id, ask_id) = with_ask(&w);
    w.market.fill(&w.user(), &ask_id, &(4 * UNIT));
    w.market.cancel_ask(&seller, &ask_id);
    assert_eq!(w.option(id).balance(&seller), 6 * UNIT);
    let again = w.market.try_cancel_ask(&seller, &ask_id);
    assert_eq!(again, Err(Ok(Error::AskNotFound)));
}

#[test]
fn only_the_seller_cancels() {
    let w = World::new();
    let (_, _, ask_id) = with_ask(&w);
    let result = w.market.try_cancel_ask(&w.user(), &ask_id);
    assert_eq!(result, Err(Ok(Error::NotAskOwner)));
}

#[test]
fn trading_stops_at_expiry_but_cancelling_does_not() {
    let w = World::new();
    let (seller, id, ask_id) = with_ask(&w);
    let buyer = w.user();
    w.advance_to(EXPIRY);
    let fill = w.market.try_fill(&buyer, &ask_id, &UNIT);
    assert_eq!(fill, Err(Ok(Error::Expired)));
    let post = w.market.try_post_ask(&seller, &id, &UNIT, &PRICE);
    assert_eq!(post, Err(Ok(Error::Expired)));
    w.market.cancel_ask(&seller, &ask_id);
    assert_eq!(w.option(id).balance(&seller), 10 * UNIT);
}

#[test]
fn rejects_invalid_orders() {
    let w = World::new();
    let (seller, id, ask_id) = with_ask(&w);
    let buyer = w.user();
    for amount in [0, -1, 10 * UNIT + 1] {
        let fill = w.market.try_fill(&buyer, &ask_id, &amount);
        assert_eq!(fill, Err(Ok(Error::InvalidAmount)));
    }
    for (amount, price) in [(0, PRICE), (-1, PRICE), (UNIT, 0), (UNIT, -1)] {
        let post = w.market.try_post_ask(&seller, &id, &amount, &price);
        assert_eq!(post, Err(Ok(Error::InvalidAmount)));
    }
    let missing = w.market.try_fill(&buyer, &99, &UNIT);
    assert_eq!(missing, Err(Ok(Error::AskNotFound)));
}

#[test]
fn cannot_sell_tokens_not_held() {
    let w = World::new();
    let (_, id, _) = with_ask(&w);
    assert!(w
        .market
        .try_post_ask(&w.user(), &id, &UNIT, &PRICE)
        .is_err());
    assert_eq!(w.market.list_asks(&id, &0, &50).len(), 1);
}

#[test]
fn a_buyer_can_resell() {
    let w = World::new();
    let (_, id, ask_id) = with_ask(&w);
    let (first, second) = (w.user(), w.user());
    w.market.fill(&first, &ask_id, &(5 * UNIT));
    let resale = w.market.post_ask(&first, &id, &(5 * UNIT), &(2 * PRICE));
    w.market.fill(&second, &resale, &(5 * UNIT));
    assert_eq!(w.usdc.balance(&first), FUNDING + 5 * PRICE);
    assert_eq!(w.option(id).balance(&second), 5 * UNIT);
}

#[test]
fn lists_asks_in_pages() {
    let w = World::new();
    let (seller, id, _) = with_ask(&w);
    w.market.write(&seller, &id, &(3 * UNIT));
    for step in 1..=3 {
        w.market.post_ask(&seller, &id, &UNIT, &(PRICE + step));
    }
    let page = w.market.list_asks(&id, &1, &2);
    assert_eq!(page.len(), 2);
    assert_eq!(page.get_unchecked(0).price, PRICE + 1);
    assert!(w.market.list_asks(&id, &9, &2).is_empty());
}

#[test]
fn trading_never_adds_instance_keys() {
    let w = World::new();
    let key_count = || {
        w.env
            .as_contract(&w.market.address, || w.env.storage().instance().all().len())
    };
    let initial = key_count();
    let (seller, _, ask_id) = with_ask(&w);
    w.market.cancel_ask(&seller, &ask_id);
    assert_eq!(key_count(), initial);
}
