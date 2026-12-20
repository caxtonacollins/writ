use soroban_sdk::{contractevent, Address};

use crate::types::OptionKind;

#[contractevent]
pub struct SeriesCreated {
    #[topic]
    pub series_id: u32,
    pub kind: OptionKind,
    pub strike: i128,
    pub expiry: u64,
    pub token: Address,
}

#[contractevent]
pub struct Written {
    #[topic]
    pub series_id: u32,
    #[topic]
    pub writer: Address,
    pub amount: i128,
    pub collateral: i128,
}

#[contractevent]
pub struct Closed {
    #[topic]
    pub series_id: u32,
    #[topic]
    pub writer: Address,
    pub amount: i128,
    pub collateral: i128,
}

#[contractevent]
pub struct AskPosted {
    #[topic]
    pub series_id: u32,
    #[topic]
    pub seller: Address,
    pub ask_id: u64,
    pub amount: i128,
    pub price: i128,
}

#[contractevent]
pub struct AskCancelled {
    #[topic]
    pub series_id: u32,
    #[topic]
    pub seller: Address,
    pub ask_id: u64,
    pub amount: i128,
}

#[contractevent]
pub struct AskFilled {
    #[topic]
    pub series_id: u32,
    #[topic]
    pub buyer: Address,
    pub ask_id: u64,
    pub seller: Address,
    pub amount: i128,
    pub premium: i128,
}

#[contractevent]
pub struct Settled {
    #[topic]
    pub series_id: u32,
    pub price: i128,
    pub timestamp: u64,
    pub secondary_checked: bool,
}

#[contractevent]
pub struct Exercised {
    #[topic]
    pub series_id: u32,
    #[topic]
    pub holder: Address,
    pub amount: i128,
    pub payoff: i128,
}

#[contractevent]
pub struct Reclaimed {
    #[topic]
    pub series_id: u32,
    #[topic]
    pub writer: Address,
    pub amount: i128,
}
