#![no_std]

use soroban_sdk::{
    contract, contracterror, contractimpl, contracttype, panic_with_error, Address, Env,
    MuxedAddress, String,
};
use stellar_tokens::fungible::{
    burnable::FungibleBurnable, Base, Compose, FungibleToken, INSTANCE_EXTEND_AMOUNT,
    INSTANCE_TTL_THRESHOLD,
};

#[cfg(test)]
mod test;

const DECIMALS: u32 = 7;
const FAUCET_AMOUNT: i128 = 10_000 * 10_000_000;
const FAUCET_COOLDOWN_SECONDS: u64 = 86_400;
const CLAIM_TTL_LEDGERS: u32 = 2 * 17_280;

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum FaucetError {
    CooldownActive = 1,
}

#[contracttype]
enum DataKey {
    LastClaim(Address),
}

#[contract]
pub struct MockUsdc;

#[contractimpl]
impl MockUsdc {
    pub fn __constructor(env: &Env) {
        Base::set_metadata(
            env,
            DECIMALS,
            String::from_str(env, "Mock USDC"),
            String::from_str(env, "mUSDC"),
        );
    }

    /// Mints 10 000 mUSDC to `to`, at most once per address every 24 hours.
    pub fn faucet(env: &Env, to: Address) {
        let now = env.ledger().timestamp();
        let key = DataKey::LastClaim(to.clone());
        let claims = env.storage().temporary();
        let last_claim: Option<u64> = claims.get(&key);
        if last_claim.is_some_and(|last| now < last.saturating_add(FAUCET_COOLDOWN_SECONDS)) {
            panic_with_error!(env, FaucetError::CooldownActive);
        }
        claims.set(&key, &now);
        claims.extend_ttl(&key, CLAIM_TTL_LEDGERS, CLAIM_TTL_LEDGERS);
        extend_instance(env);
        Base::mint(env, &to, FAUCET_AMOUNT);
    }
}

#[contractimpl(contracttrait)]
impl FungibleToken for MockUsdc {
    type ContractType = Compose<(Base,)>;

    fn transfer(env: &Env, from: Address, to: MuxedAddress, amount: i128) {
        extend_instance(env);
        Base::transfer(env, &from, &to, amount);
    }
}

#[contractimpl(contracttrait)]
impl FungibleBurnable for MockUsdc {}

fn extend_instance(env: &Env) {
    env.storage()
        .instance()
        .extend_ttl(INSTANCE_TTL_THRESHOLD, INSTANCE_EXTEND_AMOUNT);
}
