use soroban_sdk::{
    testutils::{AuthorizedFunction, MockAuth, MockAuthInvoke},
    Address, IntoVal, Symbol,
};

use super::{World, EXPIRY, STRIKE, UNIT};
use crate::OptionKind;

fn assert_authorized(w: &World, actor: &Address, function: &str) {
    let auths = w.env.auths();
    assert_eq!(auths.len(), 1, "{function} must need exactly one signer");
    let (signer, invocation) = &auths[0];
    assert_eq!(signer, actor);
    match &invocation.function {
        AuthorizedFunction::Contract((contract, name, _)) => {
            assert_eq!(contract, &w.market.address);
            assert_eq!(name, &Symbol::new(&w.env, function));
        }
        other => panic!("unexpected authorization {other:?}"),
    }
}

#[test]
fn every_action_is_authorized_by_its_actor() {
    let w = World::new();
    let (writer, buyer) = (w.user(), w.user());
    let id = w.series(OptionKind::Call);
    w.market.write(&writer, &id, &(10 * UNIT));
    assert_authorized(&w, &writer, "write");
    w.market.close(&writer, &id, &UNIT);
    assert_authorized(&w, &writer, "close");
    let ask = w.market.post_ask(&writer, &id, &(5 * UNIT), &UNIT);
    assert_authorized(&w, &writer, "post_ask");
    w.market.fill(&buyer, &ask, &UNIT);
    assert_authorized(&w, &buyer, "fill");
    w.market.cancel_ask(&writer, &ask);
    assert_authorized(&w, &writer, "cancel_ask");
    w.settle_at(id, 5_000_000);
    w.market.exercise(&buyer, &id, &UNIT);
    assert_authorized(&w, &buyer, "exercise");
    w.market.reclaim(&writer, &id);
    assert_authorized(&w, &writer, "reclaim");
}

#[test]
fn unsigned_calls_are_rejected() {
    let w = World::new();
    let writer = w.user();
    let id = w.series(OptionKind::Call);
    w.market.write(&writer, &id, &(10 * UNIT));
    let ask = w.market.post_ask(&writer, &id, &UNIT, &UNIT);
    w.env.set_auths(&[]);
    assert!(w.market.try_write(&writer, &id, &UNIT).is_err());
    assert!(w.market.try_close(&writer, &id, &UNIT).is_err());
    assert!(w.market.try_post_ask(&writer, &id, &UNIT, &UNIT).is_err());
    assert!(w.market.try_fill(&writer, &ask, &UNIT).is_err());
    assert!(w.market.try_cancel_ask(&writer, &ask).is_err());
    w.env.mock_all_auths();
    w.settle_at(id, 5_000_000);
    w.env.set_auths(&[]);
    assert!(w.market.try_exercise(&writer, &id, &UNIT).is_err());
    assert!(w.market.try_reclaim(&writer, &id).is_err());
}

#[test]
fn another_signer_cannot_act_for_a_writer() {
    let w = World::new();
    let (writer, attacker) = (w.user(), w.user());
    let id = w.series(OptionKind::Call);
    w.market.write(&writer, &id, &UNIT);
    w.settle_at(id, STRIKE);
    let invoke = MockAuthInvoke {
        contract: &w.market.address,
        fn_name: "reclaim",
        args: (&writer, id).into_val(&w.env),
        sub_invokes: &[],
    };
    let signed_by = |address: &Address| {
        w.market
            .mock_auths(&[MockAuth {
                address,
                invoke: &invoke,
            }])
            .try_reclaim(&writer, &id)
            .is_ok()
    };
    assert!(!signed_by(&attacker));
    assert!(signed_by(&writer));
}

#[test]
fn creating_and_settling_need_no_signature() {
    let w = World::new();
    w.env.set_auths(&[]);
    let id = w.series(OptionKind::Put);
    w.reflector
        .set_price(&EXPIRY, &super::reflector_price(STRIKE));
    w.advance_to(EXPIRY);
    w.market.settle(&id);
    assert!(w.market.get_series(&id).settled);
}
