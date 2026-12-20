extern crate std;

mod auth;
mod invariants;
mod lifecycle;
mod math;
mod mocks;
mod naming;
mod order_book;
mod positions;
mod series;
mod settlement;

use soroban_sdk::{
    testutils::{Address as _, Ledger},
    token::{StellarAssetClient, TokenClient},
    Address, Env, String, Symbol,
};

use crate::{math::SCALE, Config, OptionKind, OptionsMarket, OptionsMarketClient};
use mocks::{MockRedStone, MockRedStoneClient, MockReflector, MockReflectorClient};

mod option_token {
    soroban_sdk::contractimport!(file = "../../target/wasm32v1-none/release/option_token.wasm");
}

mod mock_usdc {
    soroban_sdk::contractimport!(file = "../../target/wasm32v1-none/release/mock_usdc.wasm");
}

pub const START: u64 = 1_800_000_000;
pub const EXPIRY: u64 = START + 3_600;
pub const STRIKE: i128 = 4_500_000;
pub const UNIT: i128 = SCALE;
pub const FUNDING: i128 = 10_000 * UNIT;

pub struct World {
    pub env: Env,
    pub market: OptionsMarketClient<'static>,
    pub usdc: TokenClient<'static>,
    pub xlm: TokenClient<'static>,
    pub reflector: MockReflectorClient<'static>,
    pub redstone: MockRedStoneClient<'static>,
}

impl World {
    pub fn new() -> Self {
        let env = Env::default();
        env.mock_all_auths();
        env.ledger().set_timestamp(START);
        let xlm_admin = Address::generate(&env);
        let xlm = env.register_stellar_asset_contract_v2(xlm_admin).address();
        let usdc = env.register(mock_usdc::WASM, ());
        let reflector = env.register(MockReflector, ());
        let redstone = env.register(MockRedStone, ());
        let config = Config {
            usdc: usdc.clone(),
            xlm: xlm.clone(),
            option_token_wasm: env.deployer().upload_contract_wasm(option_token::WASM),
            primary_oracle: reflector.clone(),
            primary_asset: Symbol::new(&env, "XLM"),
            secondary_oracle: redstone.clone(),
            secondary_feed: String::from_str(&env, "XLM"),
            secondary_decimals: 8,
            max_primary_age: 900,
            max_secondary_age: 86_400,
            max_deviation_bps: 300,
            min_expiry_delay: 300,
        };
        let market = env.register(OptionsMarket, (config,));
        Self {
            market: OptionsMarketClient::new(&env, &market),
            usdc: TokenClient::new(&env, &usdc),
            xlm: TokenClient::new(&env, &xlm),
            reflector: MockReflectorClient::new(&env, &reflector),
            redstone: MockRedStoneClient::new(&env, &redstone),
            env,
        }
    }

    pub fn user(&self) -> Address {
        let user = Address::generate(&self.env);
        StellarAssetClient::new(&self.env, &self.xlm.address).mint(&user, &FUNDING);
        mock_usdc::Client::new(&self.env, &self.usdc.address).faucet(&user);
        user
    }

    pub fn series(&self, kind: OptionKind) -> u32 {
        self.market.create_series(&kind, &STRIKE, &EXPIRY)
    }

    pub fn option(&self, series_id: u32) -> TokenClient<'static> {
        TokenClient::new(&self.env, &self.market.get_series(&series_id).token)
    }

    pub fn advance_to(&self, timestamp: u64) {
        self.env.ledger().set_timestamp(timestamp);
    }

    pub fn settle_at(&self, series_id: u32, price: i128) {
        self.advance_to(EXPIRY);
        self.reflector.set_price(&EXPIRY, &reflector_price(price));
        self.market.settle(&series_id);
    }
}

pub fn reflector_price(price: i128) -> i128 {
    price * 10_000_000
}

pub fn redstone_price(price: i128) -> u128 {
    price as u128 * 10
}
