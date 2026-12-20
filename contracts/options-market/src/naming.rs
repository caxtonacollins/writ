use soroban_sdk::{Env, String};

use crate::{errors::Error, math::SCALE, types::OptionKind};

const CAPACITY: usize = 64;
const SECONDS_PER_DAY: u64 = 86_400;
const MAX_YEAR: u64 = 9_999;
const MIN_FRACTION_DIGITS: usize = 2;
const FRACTION_DIGITS: usize = 7;

struct Label {
    bytes: [u8; CAPACITY],
    len: usize,
}

impl Label {
    fn new() -> Self {
        Self {
            bytes: [0; CAPACITY],
            len: 0,
        }
    }

    fn push(&mut self, text: &[u8]) {
        let end = self.len + text.len();
        self.bytes[self.len..end].copy_from_slice(text);
        self.len = end;
    }

    fn push_number(&mut self, value: u128, min_digits: usize) {
        let mut digits = [b'0'; 39];
        let mut start = digits.len();
        let mut rest = value;
        while rest > 0 {
            start -= 1;
            digits[start] = b'0' + (rest % 10) as u8;
            rest /= 10;
        }
        let start = start.min(digits.len() - min_digits);
        self.push(&digits[start..]);
    }

    fn push_strike(&mut self, strike: i128, separator: &[u8]) {
        let strike = strike.unsigned_abs();
        let scale = SCALE.unsigned_abs();
        let mut fraction = strike % scale;
        let mut digits = FRACTION_DIGITS;
        while digits > MIN_FRACTION_DIGITS && fraction.is_multiple_of(10) {
            fraction /= 10;
            digits -= 1;
        }
        self.push_number(strike / scale, 1);
        self.push(separator);
        self.push_number(fraction, digits);
    }

    fn into_string(self, env: &Env) -> String {
        String::from_bytes(env, &self.bytes[..self.len])
    }
}

/// Builds a token name such as `WRIT XLM C 0.45 20261227`.
pub fn token_name(env: &Env, kind: OptionKind, strike: i128, expiry: u64) -> Result<String, Error> {
    let (year, month, day) = civil_date(expiry);
    if year > MAX_YEAR {
        return Err(Error::InvalidExpiry);
    }
    let mut label = Label::new();
    label.push(b"WRIT XLM ");
    label.push(kind_letter(kind));
    label.push(b" ");
    label.push_strike(strike, b".");
    label.push(b" ");
    label.push_number(u128::from(year), 4);
    label.push_number(u128::from(month), 2);
    label.push_number(u128::from(day), 2);
    Ok(label.into_string(env))
}

/// Builds a token symbol such as `WC045`.
pub fn token_symbol(env: &Env, kind: OptionKind, strike: i128) -> String {
    let mut label = Label::new();
    label.push(b"W");
    label.push(kind_letter(kind));
    label.push_strike(strike, b"");
    label.into_string(env)
}

fn kind_letter(kind: OptionKind) -> &'static [u8] {
    match kind {
        OptionKind::Call => b"C",
        OptionKind::Put => b"P",
    }
}

/// Converts a unix timestamp to a Gregorian date, counting years from March so
/// that the leap day falls at the end of each computed year.
fn civil_date(timestamp: u64) -> (u64, u64, u64) {
    let days = timestamp / SECONDS_PER_DAY + 719_468;
    let era = days / 146_097;
    let day_of_era = days % 146_097;
    let year_of_era =
        (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let shifted_month = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * shifted_month + 2) / 5 + 1;
    let month = if shifted_month < 10 {
        shifted_month + 3
    } else {
        shifted_month - 9
    };
    let year = year_of_era + era * 400 + u64::from(month <= 2);
    (year, month, day)
}
