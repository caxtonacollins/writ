use soroban_sdk::{
    testutils::{Address as _, Ledger},
    Address, Env, String,
};

use crate::{FaucetError, MockUsdc, MockUsdcClient, FAUCET_AMOUNT, FAUCET_COOLDOWN_SECONDS};

const START: u64 = 1_800_000_000;

fn setup() -> (Env, MockUsdcClient<'static>) {
    let env = Env::default();
    env.ledger().set_timestamp(START);
    let id = env.register(MockUsdc, ());
    let client = MockUsdcClient::new(&env, &id);
    (env, client)
}

#[test]
fn has_usdc_like_metadata() {
    let (env, usdc) = setup();
    assert_eq!(usdc.decimals(), 7);
    assert_eq!(usdc.symbol(), String::from_str(&env, "mUSDC"));
}

#[test]
fn faucet_mints_fixed_amount() {
    let (env, usdc) = setup();
    let user = Address::generate(&env);
    usdc.faucet(&user);
    assert_eq!(usdc.balance(&user), FAUCET_AMOUNT);
}

#[test]
fn faucet_enforces_cooldown_per_address() {
    let (env, usdc) = setup();
    let user = Address::generate(&env);
    usdc.faucet(&user);
    env.ledger()
        .set_timestamp(START + FAUCET_COOLDOWN_SECONDS - 1);
    assert_eq!(
        usdc.try_faucet(&user),
        Err(Ok(FaucetError::CooldownActive.into()))
    );
    usdc.faucet(&Address::generate(&env));
    env.ledger().set_timestamp(START + FAUCET_COOLDOWN_SECONDS);
    usdc.faucet(&user);
    assert_eq!(usdc.balance(&user), 2 * FAUCET_AMOUNT);
}
