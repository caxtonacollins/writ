use soroban_sdk::{contract, contractimpl, contracttype, Env, String, Vec, U256};

use crate::oracle::{Asset, PriceData, RedStonePrice};

const RESOLUTION: u32 = 300;

#[contracttype]
enum MockKey {
    Tick(u64),
    Last,
    Resolution,
    History,
}

#[contract]
pub struct MockReflector;

#[contractimpl]
impl MockReflector {
    pub fn set_price(env: Env, timestamp: u64, price: i128) {
        let data = PriceData { price, timestamp };
        env.storage()
            .persistent()
            .set(&MockKey::Tick(timestamp), &data);
        env.storage().persistent().set(&MockKey::Last, &data);
    }

    pub fn forget(env: Env, timestamp: u64) {
        env.storage().persistent().remove(&MockKey::Tick(timestamp));
    }

    pub fn set_resolution(env: Env, resolution: u32) {
        env.storage()
            .persistent()
            .set(&MockKey::Resolution, &resolution);
    }

    pub fn decimals(_env: Env) -> u32 {
        14
    }

    pub fn resolution(env: Env) -> u32 {
        env.storage()
            .persistent()
            .get(&MockKey::Resolution)
            .unwrap_or(RESOLUTION)
    }

    pub fn price(env: Env, _asset: Asset, timestamp: u64) -> Option<PriceData> {
        let tick = timestamp - timestamp % u64::from(RESOLUTION);
        env.storage().persistent().get(&MockKey::Tick(tick))
    }

    pub fn lastprice(env: Env, _asset: Asset) -> Option<PriceData> {
        env.storage().persistent().get(&MockKey::Last)
    }
}

#[contract]
pub struct MockRedStone;

#[contractimpl]
impl MockRedStone {
    pub fn push(env: Env, seconds: u64, price: u128) {
        let mut history = Self::history(&env);
        history.push_back(RedStonePrice {
            package_timestamp: seconds * 1_000,
            price: U256::from_u128(&env, price),
            write_timestamp: seconds * 1_000 + 11_000,
        });
        env.storage().persistent().set(&MockKey::History, &history);
    }

    pub fn read_price_history(env: Env, _feed_id: String, limit: u32) -> Vec<RedStonePrice> {
        let history = Self::history(&env);
        if history.is_empty() {
            panic!("feed not found");
        }
        history.slice(history.len().saturating_sub(limit)..)
    }

    fn history(env: &Env) -> Vec<RedStonePrice> {
        env.storage()
            .persistent()
            .get(&MockKey::History)
            .unwrap_or_else(|| Vec::new(env))
    }
}
