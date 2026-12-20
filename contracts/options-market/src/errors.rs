use soroban_sdk::contracterror;

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum Error {
    InvalidStrike = 1,
    InvalidExpiry = 2,
    SeriesExists = 3,
    SeriesNotFound = 4,
    Expired = 5,
    NotExpired = 6,
    AlreadySettled = 7,
    NotSettled = 8,
    InvalidAmount = 9,
    InsufficientPosition = 10,
    AskNotFound = 11,
    NotAskOwner = 12,
    OracleUnavailable = 13,
    OracleStale = 14,
    OraclePriceBeforeExpiry = 15,
    OracleDeviation = 16,
    MathOverflow = 17,
    NothingToReclaim = 18,
}
