extern crate std;

use proptest::prelude::*;
use soroban_sdk::Address;
use std::vec::Vec;

use super::{World, EXPIRY, FUNDING};
use crate::OptionKind;

#[derive(Clone, Debug)]
struct Writer {
    written: i128,
    closed_percent: i128,
    sold_percent: i128,
    exercise_split: i128,
}

fn writer() -> impl Strategy<Value = Writer> {
    (1i128..50_000_000_000, 0i128..=100, 0i128..=100, 1i128..=100).prop_map(
        |(written, closed_percent, sold_percent, exercise_split)| Writer {
            written,
            closed_percent,
            sold_percent,
            exercise_split,
        },
    )
}

fn exercise_in_two_parts(w: &World, holder: &Address, id: u32, split: i128) -> i128 {
    let held = w.option(id).balance(holder);
    let first = held * split / 100;
    [first, held - first]
        .into_iter()
        .filter(|amount| *amount > 0)
        .map(|amount| w.market.exercise(holder, &id, &amount))
        .sum()
}

fn check_solvency(kind: OptionKind, strike: i128, price: i128, plans: &[Writer]) {
    let w = World::new();
    let id = w.market.create_series(&kind, &strike, &EXPIRY);
    let collateral = match kind {
        OptionKind::Call => &w.xlm,
        OptionKind::Put => &w.usdc,
    };
    let buyer = w.user();
    let writers: Vec<Address> = plans.iter().map(|_| w.user()).collect();
    for (address, plan) in writers.iter().zip(plans) {
        w.market.write(address, &id, &plan.written);
        let closed = plan.written * plan.closed_percent / 100;
        if closed > 0 {
            w.market.close(address, &id, &closed);
        }
        let sold = (plan.written - closed) * plan.sold_percent / 100;
        if sold > 0 {
            w.option(id).transfer(address, &buyer, &sold);
        }
    }
    let locked = collateral.balance(&w.market.address);
    w.settle_at(id, price);

    let mut paid = 0;
    for (address, plan) in writers.iter().zip(plans) {
        if w.market.position(address, &id) > 0 {
            paid += w.market.reclaim(address, &id);
        }
        paid += exercise_in_two_parts(&w, address, id, plan.exercise_split);
    }
    paid += exercise_in_two_parts(&w, &buyer, id, 37);

    let left = collateral.balance(&w.market.address);
    assert!(paid <= locked);
    assert_eq!(left, locked - paid);
    let rounding_operations = 4 * plans.len() as i128 + 2;
    let pricing_dust = match kind {
        OptionKind::Call => 0,
        OptionKind::Put => plans.len() as i128,
    };
    assert!(left <= rounding_operations + pricing_dust, "dust {left}");
    for address in writers.iter().chain([&buyer]) {
        assert!(collateral.balance(address) >= 0);
        assert_eq!(w.option(id).balance(address), 0);
    }
    let users = writers.len() as i128 + 1;
    let held: i128 = writers
        .iter()
        .chain([&buyer])
        .map(|address| collateral.balance(address))
        .sum();
    assert_eq!(held + left, users * FUNDING);
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 48, failure_persistence: None, ..ProptestConfig::default() })]

    #[test]
    fn call_series_stay_solvent(
        strike in 1i128..20_000_000,
        price in 1i128..40_000_000,
        plans in prop::collection::vec(writer(), 1..5),
    ) {
        check_solvency(OptionKind::Call, strike, price, &plans);
    }

    #[test]
    fn put_series_stay_solvent(
        strike in 1i128..20_000_000,
        price in 1i128..40_000_000,
        plans in prop::collection::vec(writer(), 1..5),
    ) {
        check_solvency(OptionKind::Put, strike, price, &plans);
    }
}
