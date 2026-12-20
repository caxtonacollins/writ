#![no_std]

mod errors;
mod events;
mod math;
mod naming;
mod oracle;
mod storage;
mod types;

#[cfg(test)]
mod test;

use soroban_sdk::{
    contract, contractclient, contractimpl, token::TokenClient, Address, BytesN, Env, Vec,
};

pub use errors::Error;
pub use types::{Ask, Config, OptionKind, Series};

use math::{add, mul_div_ceil, mul_div_floor, sub, SCALE};

const OPTION_DECIMALS: u32 = 7;
const MAX_PAGE_SIZE: u32 = 50;

#[contractclient(name = "OptionTokenClient")]
#[allow(dead_code)]
trait OptionToken {
    fn mint(env: Env, to: Address, amount: i128);
    fn burn(env: Env, from: Address, amount: i128);
}

#[contract]
pub struct OptionsMarket;

#[contractimpl]
impl OptionsMarket {
    pub fn __constructor(env: &Env, config: Config) {
        storage::initialize(env, &config);
    }

    /// Opens a new option series and deploys its token. Anyone may call it.
    pub fn create_series(
        env: &Env,
        kind: OptionKind,
        strike: i128,
        expiry: u64,
    ) -> Result<u32, Error> {
        storage::extend_instance(env);
        let config = storage::config(env);
        if strike <= 0 {
            return Err(Error::InvalidStrike);
        }
        let earliest = env
            .ledger()
            .timestamp()
            .checked_add(config.min_expiry_delay)
            .ok_or(Error::MathOverflow)?;
        if expiry < earliest {
            return Err(Error::InvalidExpiry);
        }
        if storage::series_exists(env, kind, strike, expiry) {
            return Err(Error::SeriesExists);
        }
        let name = naming::token_name(env, kind, strike, expiry)?;
        let symbol = naming::token_symbol(env, kind, strike);
        let id = storage::next_series_id(env)?;
        let token = env
            .deployer()
            .with_current_contract(series_salt(env, id))
            .deploy_contract(
                soroban_sdk::ContractExecutable::Wasm(config.option_token_wasm),
                (
                    env.current_contract_address(),
                    name,
                    symbol,
                    OPTION_DECIMALS,
                ),
            );
        let series = Series {
            id,
            kind,
            strike,
            expiry,
            token: token.clone(),
            collateral: match kind {
                OptionKind::Call => config.xlm,
                OptionKind::Put => config.usdc,
            },
            total_written: 0,
            settled: false,
            settlement_price: 0,
            settlement_time: 0,
            payoff_per_unit: 0,
        };
        storage::set_series(env, &series);
        storage::index_series(env, &series);
        events::SeriesCreated {
            series_id: id,
            kind,
            strike,
            expiry,
            token,
        }
        .publish(env);
        Ok(id)
    }

    /// Locks collateral and mints `amount` option tokens to the writer.
    pub fn write(env: &Env, writer: Address, series_id: u32, amount: i128) -> Result<(), Error> {
        writer.require_auth();
        require_positive(amount)?;
        storage::extend_instance(env);
        let mut series = live_series(env, series_id)?;
        let collateral = mul_div_ceil(amount, collateral_per_unit(&series), SCALE)?;
        let position = storage::position(env, &writer, series_id);
        storage::set_position(env, &writer, series_id, add(position, amount)?);
        series.total_written = add(series.total_written, amount)?;
        storage::set_series(env, &series);
        TokenClient::new(env, &series.collateral).transfer(
            &writer,
            env.current_contract_address(),
            &collateral,
        );
        OptionTokenClient::new(env, &series.token).mint(&writer, &amount);
        events::Written {
            series_id,
            writer,
            amount,
            collateral,
        }
        .publish(env);
        Ok(())
    }

    /// Burns the writer's own option tokens before expiry and returns their collateral.
    pub fn close(env: &Env, writer: Address, series_id: u32, amount: i128) -> Result<(), Error> {
        writer.require_auth();
        require_positive(amount)?;
        storage::extend_instance(env);
        let mut series = live_series(env, series_id)?;
        let position = storage::position(env, &writer, series_id);
        if position < amount {
            return Err(Error::InsufficientPosition);
        }
        let collateral = mul_div_floor(amount, collateral_per_unit(&series), SCALE)?;
        storage::set_position(env, &writer, series_id, sub(position, amount)?);
        series.total_written = sub(series.total_written, amount)?;
        storage::set_series(env, &series);
        OptionTokenClient::new(env, &series.token).burn(&writer, &amount);
        pay(env, &series.collateral, &writer, collateral);
        events::Closed {
            series_id,
            writer,
            amount,
            collateral,
        }
        .publish(env);
        Ok(())
    }

    /// Escrows option tokens for sale at `price` USDC per option.
    pub fn post_ask(
        env: &Env,
        seller: Address,
        series_id: u32,
        amount: i128,
        price: i128,
    ) -> Result<u64, Error> {
        seller.require_auth();
        require_positive(amount)?;
        require_positive(price)?;
        storage::extend_instance(env);
        let series = live_series(env, series_id)?;
        let ask_id = storage::next_ask_id(env)?;
        storage::add_ask(
            env,
            &Ask {
                id: ask_id,
                seller: seller.clone(),
                series_id,
                amount,
                price,
            },
        );
        TokenClient::new(env, &series.token).transfer(
            &seller,
            env.current_contract_address(),
            &amount,
        );
        events::AskPosted {
            series_id,
            seller,
            ask_id,
            amount,
            price,
        }
        .publish(env);
        Ok(ask_id)
    }

    /// Returns the unsold part of an ask to its seller, before or after expiry.
    pub fn cancel_ask(env: &Env, seller: Address, ask_id: u64) -> Result<(), Error> {
        seller.require_auth();
        storage::extend_instance(env);
        let ask = storage::ask(env, ask_id)?;
        if ask.seller != seller {
            return Err(Error::NotAskOwner);
        }
        let series = storage::series(env, ask.series_id)?;
        storage::remove_ask(env, &ask);
        pay(env, &series.token, &seller, ask.amount);
        events::AskCancelled {
            series_id: ask.series_id,
            seller,
            ask_id,
            amount: ask.amount,
        }
        .publish(env);
        Ok(())
    }

    /// Buys `amount` options from an ask, paying the seller directly in USDC.
    /// The premium rounds up so that no fill is free.
    pub fn fill(env: &Env, buyer: Address, ask_id: u64, amount: i128) -> Result<(), Error> {
        buyer.require_auth();
        require_positive(amount)?;
        storage::extend_instance(env);
        let mut ask = storage::ask(env, ask_id)?;
        let series = live_series(env, ask.series_id)?;
        if amount > ask.amount {
            return Err(Error::InvalidAmount);
        }
        let premium = mul_div_ceil(amount, ask.price, SCALE)?;
        ask.amount = sub(ask.amount, amount)?;
        if ask.amount == 0 {
            storage::remove_ask(env, &ask);
        } else {
            storage::set_ask(env, &ask);
        }
        TokenClient::new(env, &storage::config(env).usdc).transfer(&buyer, &ask.seller, &premium);
        pay(env, &series.token, &buyer, amount);
        events::AskFilled {
            series_id: ask.series_id,
            buyer,
            ask_id,
            seller: ask.seller,
            amount,
            premium,
        }
        .publish(env);
        Ok(())
    }

    /// Fixes the settlement price of an expired series from the oracles. Anyone may call it.
    pub fn settle(env: &Env, series_id: u32) -> Result<(), Error> {
        storage::extend_instance(env);
        let mut series = storage::series(env, series_id)?;
        if series.settled {
            return Err(Error::AlreadySettled);
        }
        if env.ledger().timestamp() < series.expiry {
            return Err(Error::NotExpired);
        }
        let settlement = oracle::settlement_price(env, &storage::config(env), series.expiry)?;
        series.payoff_per_unit =
            math::payoff_per_unit(series.kind, series.strike, settlement.price)?;
        series.settlement_price = settlement.price;
        series.settlement_time = settlement.timestamp;
        series.settled = true;
        storage::set_series(env, &series);
        events::Settled {
            series_id,
            price: settlement.price,
            timestamp: settlement.timestamp,
            secondary_checked: settlement.secondary_checked,
        }
        .publish(env);
        Ok(())
    }

    /// Burns option tokens of a settled series and pays their payoff.
    pub fn exercise(
        env: &Env,
        holder: Address,
        series_id: u32,
        amount: i128,
    ) -> Result<i128, Error> {
        holder.require_auth();
        require_positive(amount)?;
        storage::extend_instance(env);
        let series = settled_series(env, series_id)?;
        let payoff = mul_div_floor(amount, series.payoff_per_unit, SCALE)?;
        OptionTokenClient::new(env, &series.token).burn(&holder, &amount);
        pay(env, &series.collateral, &holder, payoff);
        events::Exercised {
            series_id,
            holder,
            amount,
            payoff,
        }
        .publish(env);
        Ok(payoff)
    }

    /// Returns the collateral a settled series did not owe to holders.
    pub fn reclaim(env: &Env, writer: Address, series_id: u32) -> Result<i128, Error> {
        writer.require_auth();
        storage::extend_instance(env);
        let series = settled_series(env, series_id)?;
        let position = storage::position(env, &writer, series_id);
        if position == 0 {
            return Err(Error::NothingToReclaim);
        }
        let per_unit = sub(collateral_per_unit(&series), series.payoff_per_unit)?;
        let amount = mul_div_floor(position, per_unit, SCALE)?;
        storage::set_position(env, &writer, series_id, 0);
        pay(env, &series.collateral, &writer, amount);
        events::Reclaimed {
            series_id,
            writer,
            amount,
        }
        .publish(env);
        Ok(amount)
    }

    pub fn get_series(env: &Env, series_id: u32) -> Result<Series, Error> {
        storage::series(env, series_id)
    }

    pub fn series_count(env: &Env) -> u32 {
        storage::series_count(env)
    }

    /// Lists up to 50 series in creation order, skipping the first `offset`.
    pub fn list_series(env: &Env, offset: u32, limit: u32) -> Result<Vec<Series>, Error> {
        let end = page_end(offset, limit, storage::series_count(env));
        let mut page = Vec::new(env);
        for index in offset..end {
            page.push_back(storage::series(env, index + 1)?);
        }
        Ok(page)
    }

    pub fn get_ask(env: &Env, ask_id: u64) -> Result<Ask, Error> {
        storage::ask(env, ask_id)
    }

    /// Lists up to 50 open asks of a series, skipping the first `offset`.
    pub fn list_asks(
        env: &Env,
        series_id: u32,
        offset: u32,
        limit: u32,
    ) -> Result<Vec<Ask>, Error> {
        let ids = storage::ask_ids(env, series_id);
        let end = page_end(offset, limit, ids.len());
        let mut page = Vec::new(env);
        for id in ids.slice(offset.min(end)..end).iter() {
            page.push_back(storage::ask(env, id)?);
        }
        Ok(page)
    }

    /// Returns how many options `writer` has written and not yet closed or reclaimed.
    pub fn position(env: &Env, writer: Address, series_id: u32) -> i128 {
        storage::position(env, &writer, series_id)
    }

    pub fn config(env: &Env) -> Config {
        storage::config(env)
    }
}

fn require_positive(amount: i128) -> Result<(), Error> {
    if amount > 0 {
        Ok(())
    } else {
        Err(Error::InvalidAmount)
    }
}

fn live_series(env: &Env, series_id: u32) -> Result<Series, Error> {
    let series = storage::series(env, series_id)?;
    if env.ledger().timestamp() >= series.expiry {
        return Err(Error::Expired);
    }
    Ok(series)
}

fn settled_series(env: &Env, series_id: u32) -> Result<Series, Error> {
    let series = storage::series(env, series_id)?;
    if !series.settled {
        return Err(Error::NotSettled);
    }
    Ok(series)
}

fn collateral_per_unit(series: &Series) -> i128 {
    math::collateral_per_unit(series.kind, series.strike)
}

fn pay(env: &Env, token: &Address, to: &Address, amount: i128) {
    if amount > 0 {
        TokenClient::new(env, token).transfer(&env.current_contract_address(), to, &amount);
    }
}

fn page_end(offset: u32, limit: u32, count: u32) -> u32 {
    offset.saturating_add(limit.min(MAX_PAGE_SIZE)).min(count)
}

fn series_salt(env: &Env, id: u32) -> BytesN<32> {
    let mut salt = [0; 32];
    salt[28..].copy_from_slice(&id.to_be_bytes());
    BytesN::from_array(env, &salt)
}
