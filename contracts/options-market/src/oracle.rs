use soroban_sdk::{contractclient, contracttype, Address, Env, String, Symbol, Vec, U256};

use crate::{
    errors::Error,
    math::{normalize_price, within_deviation},
    types::Config,
};

const SECONDARY_HISTORY_LIMIT: u32 = 10;
const MILLIS_PER_SECOND: u64 = 1_000;

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Asset {
    Stellar(Address),
    Other(Symbol),
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PriceData {
    pub price: i128,
    pub timestamp: u64,
}

#[contractclient(name = "ReflectorClient")]
#[allow(dead_code)]
trait Reflector {
    fn decimals(env: Env) -> u32;
    fn resolution(env: Env) -> u32;
    fn price(env: Env, asset: Asset, timestamp: u64) -> Option<PriceData>;
    fn lastprice(env: Env, asset: Asset) -> Option<PriceData>;
}

mod redstone {
    use super::*;

    #[contracttype]
    #[derive(Clone, Debug, Eq, PartialEq)]
    pub struct PriceData {
        pub package_timestamp: u64,
        pub price: U256,
        pub write_timestamp: u64,
    }

    #[contractclient(name = "RedStoneClient")]
    #[allow(dead_code)]
    trait RedStone {
        fn read_price_history(env: Env, feed_id: String, limit: u32) -> Vec<PriceData>;
    }
}

pub use redstone::{PriceData as RedStonePrice, RedStoneClient};

pub struct Settlement {
    pub price: i128,
    pub timestamp: u64,
    pub secondary_checked: bool,
}

pub fn settlement_price(env: &Env, config: &Config, expiry: u64) -> Result<Settlement, Error> {
    let primary = primary_price(env, config, expiry)?;
    let secondary_checked = match secondary_price(env, config, primary.timestamp) {
        Some(reference) => {
            if !within_deviation(primary.price, reference, config.max_deviation_bps)? {
                return Err(Error::OracleDeviation);
            }
            true
        }
        None => false,
    };
    Ok(Settlement {
        price: primary.price,
        timestamp: primary.timestamp,
        secondary_checked,
    })
}

/// Reads the first Reflector tick at or after `expiry`, which makes the result
/// independent of who settles and when. Once that tick has left Reflector's
/// history, the latest price is used instead, provided it is fresh.
fn primary_price(env: &Env, config: &Config, expiry: u64) -> Result<PriceData, Error> {
    let oracle = ReflectorClient::new(env, &config.primary_oracle);
    let asset = Asset::Other(config.primary_asset.clone());
    let tick = first_tick_from(expiry, u64::from(oracle.resolution()))?;
    let at_expiry = oracle
        .price(&asset, &tick)
        .filter(|data| data.timestamp >= expiry);
    let data = match at_expiry {
        Some(data) => data,
        None => latest_price(env, config, &oracle, &asset, expiry)?,
    };
    let price = normalize_price(data.price, oracle.decimals())?;
    if price <= 0 {
        return Err(Error::OracleUnavailable);
    }
    Ok(PriceData {
        price,
        timestamp: data.timestamp,
    })
}

fn latest_price(
    env: &Env,
    config: &Config,
    oracle: &ReflectorClient,
    asset: &Asset,
    expiry: u64,
) -> Result<PriceData, Error> {
    let data = oracle.lastprice(asset).ok_or(Error::OracleUnavailable)?;
    if data.timestamp < expiry {
        return Err(Error::OraclePriceBeforeExpiry);
    }
    let age = env.ledger().timestamp().saturating_sub(data.timestamp);
    if age > config.max_primary_age {
        return Err(Error::OracleStale);
    }
    Ok(data)
}

fn first_tick_from(expiry: u64, resolution: u64) -> Result<u64, Error> {
    if resolution == 0 {
        return Err(Error::OracleUnavailable);
    }
    expiry
        .checked_next_multiple_of(resolution)
        .ok_or(Error::MathOverflow)
}

/// Returns the RedStone price in force at `timestamp`, or `None` when RedStone
/// has no usable price close enough in time to serve as a cross-check.
fn secondary_price(env: &Env, config: &Config, timestamp: u64) -> Option<i128> {
    let oracle = RedStoneClient::new(env, &config.secondary_oracle);
    let history = oracle
        .try_read_price_history(&config.secondary_feed, &SECONDARY_HISTORY_LIMIT)
        .ok()?
        .ok()?;
    let sample = closest_sample(&history, timestamp)?;
    if sample_time(&sample).abs_diff(timestamp) > config.max_secondary_age {
        return None;
    }
    let raw = i128::try_from(sample.price.to_u128()?).ok()?;
    normalize_price(raw, config.secondary_decimals)
        .ok()
        .filter(|price| *price > 0)
}

/// Picks the newest sample published at or before `timestamp`, falling back to
/// the oldest available one.
fn closest_sample(history: &Vec<RedStonePrice>, timestamp: u64) -> Option<RedStonePrice> {
    let mut newest_before: Option<RedStonePrice> = None;
    let mut oldest: Option<RedStonePrice> = None;
    for sample in history.iter() {
        let time = sample_time(&sample);
        if time <= timestamp
            && newest_before
                .as_ref()
                .is_none_or(|best| time > sample_time(best))
        {
            newest_before = Some(sample.clone());
        }
        if oldest.as_ref().is_none_or(|best| time < sample_time(best)) {
            oldest = Some(sample);
        }
    }
    newest_before.or(oldest)
}

fn sample_time(sample: &RedStonePrice) -> u64 {
    sample.package_timestamp / MILLIS_PER_SECOND
}
