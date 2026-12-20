use soroban_sdk::{contracttype, Address, BytesN, String, Symbol};

#[contracttype]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum OptionKind {
    Call,
    Put,
}

/// One option contract: every token of a series shares kind, strike and expiry.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Series {
    pub id: u32,
    pub kind: OptionKind,
    pub strike: i128,
    pub expiry: u64,
    pub token: Address,
    pub collateral: Address,
    pub total_written: i128,
    pub settled: bool,
    pub settlement_price: i128,
    pub settlement_time: u64,
    pub payoff_per_unit: i128,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Ask {
    pub id: u64,
    pub seller: Address,
    pub series_id: u32,
    pub amount: i128,
    pub price: i128,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Config {
    pub usdc: Address,
    pub xlm: Address,
    pub option_token_wasm: BytesN<32>,
    pub primary_oracle: Address,
    pub primary_asset: Symbol,
    pub secondary_oracle: Address,
    pub secondary_feed: String,
    pub secondary_decimals: u32,
    pub max_primary_age: u64,
    pub max_secondary_age: u64,
    pub max_deviation_bps: u32,
    pub min_expiry_delay: u64,
}
