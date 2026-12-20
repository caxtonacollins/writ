use soroban_sdk::{contracttype, Address, Env, IntoVal, TryFromVal, Val, Vec};

use crate::{
    errors::Error,
    types::{Ask, Config, OptionKind, Series},
};

const DAY_IN_LEDGERS: u32 = 17_280;
const TTL_THRESHOLD: u32 = 30 * DAY_IN_LEDGERS;
const TTL_EXTEND_TO: u32 = 60 * DAY_IN_LEDGERS;

#[contracttype]
#[derive(Clone)]
enum DataKey {
    Config,
    SeriesCount,
    AskCount,
    Series(u32),
    SeriesByTerms(OptionKind, i128, u64),
    Ask(u64),
    Position(Address, u32),
    AsksBySeries(u32),
}

fn read<V: TryFromVal<Env, Val>>(env: &Env, key: &DataKey) -> Option<V> {
    let value = env.storage().persistent().get(key)?;
    extend(env, key);
    Some(value)
}

fn write<V: IntoVal<Env, Val>>(env: &Env, key: &DataKey, value: &V) {
    env.storage().persistent().set(key, value);
    extend(env, key);
}

fn extend(env: &Env, key: &DataKey) {
    env.storage()
        .persistent()
        .extend_ttl(key, TTL_THRESHOLD, TTL_EXTEND_TO);
}

pub fn extend_instance(env: &Env) {
    env.storage()
        .instance()
        .extend_ttl(TTL_THRESHOLD, TTL_EXTEND_TO);
}

/// Writes every instance key up front. Creating counters lazily would grow the
/// instance entry later and break concurrent transactions simulated before that.
pub fn initialize(env: &Env, config: &Config) {
    let instance = env.storage().instance();
    instance.set(&DataKey::Config, config);
    instance.set(&DataKey::SeriesCount, &0u32);
    instance.set(&DataKey::AskCount, &0u64);
}

pub fn config(env: &Env) -> Config {
    env.storage()
        .instance()
        .get(&DataKey::Config)
        .expect("config is set by the constructor")
}

pub fn series_count(env: &Env) -> u32 {
    env.storage()
        .instance()
        .get(&DataKey::SeriesCount)
        .unwrap_or(0)
}

pub fn next_series_id(env: &Env) -> Result<u32, Error> {
    let id = series_count(env)
        .checked_add(1)
        .ok_or(Error::MathOverflow)?;
    env.storage().instance().set(&DataKey::SeriesCount, &id);
    Ok(id)
}

pub fn next_ask_id(env: &Env) -> Result<u64, Error> {
    let count: u64 = env
        .storage()
        .instance()
        .get(&DataKey::AskCount)
        .unwrap_or(0);
    let id = count.checked_add(1).ok_or(Error::MathOverflow)?;
    env.storage().instance().set(&DataKey::AskCount, &id);
    Ok(id)
}

pub fn series(env: &Env, id: u32) -> Result<Series, Error> {
    read(env, &DataKey::Series(id)).ok_or(Error::SeriesNotFound)
}

pub fn set_series(env: &Env, series: &Series) {
    write(env, &DataKey::Series(series.id), series);
}

pub fn series_exists(env: &Env, kind: OptionKind, strike: i128, expiry: u64) -> bool {
    read::<u32>(env, &DataKey::SeriesByTerms(kind, strike, expiry)).is_some()
}

pub fn index_series(env: &Env, series: &Series) {
    let key = DataKey::SeriesByTerms(series.kind, series.strike, series.expiry);
    write(env, &key, &series.id);
}

pub fn ask(env: &Env, id: u64) -> Result<Ask, Error> {
    read(env, &DataKey::Ask(id)).ok_or(Error::AskNotFound)
}

pub fn set_ask(env: &Env, ask: &Ask) {
    write(env, &DataKey::Ask(ask.id), ask);
}

pub fn ask_ids(env: &Env, series_id: u32) -> Vec<u64> {
    read(env, &DataKey::AsksBySeries(series_id)).unwrap_or_else(|| Vec::new(env))
}

pub fn add_ask(env: &Env, ask: &Ask) {
    set_ask(env, ask);
    let mut ids = ask_ids(env, ask.series_id);
    ids.push_back(ask.id);
    write(env, &DataKey::AsksBySeries(ask.series_id), &ids);
}

pub fn remove_ask(env: &Env, ask: &Ask) {
    env.storage().persistent().remove(&DataKey::Ask(ask.id));
    let mut ids = ask_ids(env, ask.series_id);
    if let Some(index) = ids.first_index_of(ask.id) {
        ids.remove(index);
    }
    write(env, &DataKey::AsksBySeries(ask.series_id), &ids);
}

pub fn position(env: &Env, writer: &Address, series_id: u32) -> i128 {
    read(env, &DataKey::Position(writer.clone(), series_id)).unwrap_or(0)
}

pub fn set_position(env: &Env, writer: &Address, series_id: u32, amount: i128) {
    let key = DataKey::Position(writer.clone(), series_id);
    if amount == 0 {
        env.storage().persistent().remove(&key);
    } else {
        write(env, &key, &amount);
    }
}
