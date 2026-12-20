#![no_std]

use soroban_sdk::{contract, contractimpl, contracttype, Address, Env, MuxedAddress, String};
use stellar_tokens::fungible::{
    burnable::FungibleBurnable, Base, Compose, FungibleToken, INSTANCE_EXTEND_AMOUNT,
    INSTANCE_TTL_THRESHOLD,
};

#[cfg(test)]
mod test;

#[contracttype]
enum DataKey {
    Admin,
}

#[contract]
pub struct OptionToken;

#[contractimpl]
impl OptionToken {
    pub fn __constructor(env: &Env, admin: Address, name: String, symbol: String, decimals: u32) {
        env.storage().instance().set(&DataKey::Admin, &admin);
        Base::set_metadata(env, decimals, name, symbol);
    }

    /// Creates option tokens. Only the market that deployed this series may call it.
    pub fn mint(env: &Env, to: Address, amount: i128) {
        authorize_admin(env);
        Base::mint(env, &to, amount);
    }

    /// Returns the market contract that controls supply.
    pub fn admin(env: &Env) -> Address {
        read_admin(env)
    }
}

#[contractimpl(contracttrait)]
impl FungibleToken for OptionToken {
    type ContractType = Compose<(Base,)>;

    fn transfer(env: &Env, from: Address, to: MuxedAddress, amount: i128) {
        extend_instance(env);
        Base::transfer(env, &from, &to, amount);
    }
}

#[contractimpl(contracttrait)]
impl FungibleBurnable for OptionToken {
    /// Destroys option tokens. Requires both the market and the holder to authorize.
    fn burn(env: &Env, from: Address, amount: i128) {
        authorize_admin(env);
        Base::burn(env, &from, amount);
    }

    /// Destroys option tokens through an allowance. Requires the market to authorize.
    fn burn_from(env: &Env, spender: Address, from: Address, amount: i128) {
        authorize_admin(env);
        Base::burn_from(env, &spender, &from, amount);
    }
}

fn read_admin(env: &Env) -> Address {
    env.storage()
        .instance()
        .get(&DataKey::Admin)
        .expect("admin is set by the constructor")
}

fn authorize_admin(env: &Env) {
    read_admin(env).require_auth();
    extend_instance(env);
}

fn extend_instance(env: &Env) {
    env.storage()
        .instance()
        .extend_ttl(INSTANCE_TTL_THRESHOLD, INSTANCE_EXTEND_AMOUNT);
}
