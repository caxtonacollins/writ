extern crate std;

use soroban_sdk::{
    testutils::{Address as _, MockAuth, MockAuthInvoke},
    Address, Env, IntoVal, String,
};

use crate::{OptionToken, OptionTokenClient};

struct Setup {
    env: Env,
    admin: Address,
    holder: Address,
    token: OptionTokenClient<'static>,
}

fn setup() -> Setup {
    let env = Env::default();
    let admin = Address::generate(&env);
    let holder = Address::generate(&env);
    let id = env.register(
        OptionToken,
        (
            admin.clone(),
            String::from_str(&env, "WRIT XLM C 0.45 20261227"),
            String::from_str(&env, "WC045"),
            7u32,
        ),
    );
    let token = OptionTokenClient::new(&env, &id);
    Setup {
        env,
        admin,
        holder,
        token,
    }
}

fn mint_as(s: &Setup, signer: &Address, amount: i128) -> bool {
    s.token
        .mock_auths(&[MockAuth {
            address: signer,
            invoke: &MockAuthInvoke {
                contract: &s.token.address,
                fn_name: "mint",
                args: (&s.holder, amount).into_val(&s.env),
                sub_invokes: &[],
            },
        }])
        .try_mint(&s.holder, &amount)
        .is_ok()
}

fn burn_as(s: &Setup, signers: &[&Address], amount: i128) -> bool {
    let invoke = MockAuthInvoke {
        contract: &s.token.address,
        fn_name: "burn",
        args: (&s.holder, amount).into_val(&s.env),
        sub_invokes: &[],
    };
    let auths: std::vec::Vec<MockAuth> = signers
        .iter()
        .map(|address| MockAuth {
            address,
            invoke: &invoke,
        })
        .collect();
    s.token
        .mock_auths(&auths)
        .try_burn(&s.holder, &amount)
        .is_ok()
}

#[test]
fn stores_metadata_and_admin() {
    let s = setup();
    assert_eq!(s.token.admin(), s.admin);
    assert_eq!(s.token.decimals(), 7);
    assert_eq!(s.token.symbol(), String::from_str(&s.env, "WC045"));
    assert_eq!(
        s.token.name(),
        String::from_str(&s.env, "WRIT XLM C 0.45 20261227")
    );
}

#[test]
fn only_admin_can_mint() {
    let s = setup();
    assert!(!mint_as(&s, &s.holder, 100));
    assert!(mint_as(&s, &s.admin, 100));
    assert_eq!(s.token.balance(&s.holder), 100);
}

#[test]
fn burn_needs_admin_and_holder() {
    let s = setup();
    mint_as(&s, &s.admin, 100);
    assert!(!burn_as(&s, &[&s.holder], 40));
    assert!(!burn_as(&s, &[&s.admin], 40));
    assert!(burn_as(&s, &[&s.admin, &s.holder], 40));
    assert_eq!(s.token.balance(&s.holder), 60);
}

#[test]
fn burn_from_needs_admin() {
    let s = setup();
    let spender = Address::generate(&s.env);
    s.env.mock_all_auths();
    s.token.mint(&s.holder, &100);
    s.token.approve(&s.holder, &spender, &50, &1_000);
    let invoke = MockAuthInvoke {
        contract: &s.token.address,
        fn_name: "burn_from",
        args: (&spender, &s.holder, 50i128).into_val(&s.env),
        sub_invokes: &[],
    };
    let spender_auth = MockAuth {
        address: &spender,
        invoke: &invoke,
    };
    let admin_auth = MockAuth {
        address: &s.admin,
        invoke: &invoke,
    };
    let spender_only = std::slice::from_ref(&spender_auth);
    assert!(s
        .token
        .mock_auths(spender_only)
        .try_burn_from(&spender, &s.holder, &50)
        .is_err());
    s.token
        .mock_auths(&[spender_auth.clone(), admin_auth])
        .burn_from(&spender, &s.holder, &50);
    assert_eq!(s.token.balance(&s.holder), 50);
}

#[test]
fn holders_transfer_freely() {
    let s = setup();
    let receiver = Address::generate(&s.env);
    s.env.mock_all_auths();
    s.token.mint(&s.holder, &100);
    s.token.transfer(&s.holder, &receiver, &30);
    assert_eq!(s.token.balance(&s.holder), 70);
    assert_eq!(s.token.balance(&receiver), 30);
}
