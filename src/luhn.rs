//! Luhn (modulus 10) primitives used by the command line front end.
//!
//! Parsing and validation are kept apart: [`digits`] turns user input into a
//! byte slice, and the remaining helpers operate on plain digits only. Every
//! failure path returns a [`LuhnError`] variant rather than panicking, which
//! keeps batch runs over large exports predictable.

use std::fmt;

/// Failure modes for parsing and validating a candidate number.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LuhnError {
    /// No digit survived separator stripping.
    EmptyInput,
    /// A character outside `0-9` and the ignored separators was found.
    InvalidCharacter(char),
    /// Fewer than two digits were supplied; a check digit needs a payload.
    TooShort(usize),
    /// The trailing digit disagrees with the recomputed one.
    CheckDigitMismatch { expected: u8, found: u8 },
}

impl fmt::Display for LuhnError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            LuhnError::EmptyInput => write!(f, "input contains no digits"),
            LuhnError::InvalidCharacter(ch) => write!(f, "unexpected character {ch:?}"),
            LuhnError::TooShort(len) => write!(f, "need at least 2 digits, got {len}"),
            LuhnError::CheckDigitMismatch { expected, found } => {
                write!(f, "check digit mismatch: expected {expected}, found {found}")
            }
        }
    }
}

impl std::error::Error for LuhnError {}

/// Strip spaces, hyphens and underscores, then map the rest to digit values.
pub fn digits(input: &str) -> Result<Vec<u8>, LuhnError> {
    let mut out = Vec::with_capacity(input.len());
    for ch in input.chars() {
        match ch {
            '0'..='9' => out.push(ch as u8 - b'0'),
            ' ' | '-' | '_' => continue,
            other => return Err(LuhnError::InvalidCharacter(other)),
        }
    }
    if out.is_empty() {
        return Err(LuhnError::EmptyInput);
    }
    Ok(out)
}

/// Sum used for the check digit: the rightmost payload digit is doubled.
pub fn payload_sum(payload: &[u8]) -> u32 {
    payload
        .iter()
        .rev()
        .enumerate()
        .map(|(index, digit)| {
            let value = u32::from(*digit);
            if index % 2 == 0 {
                let doubled = value * 2;
                if doubled > 9 {
                    doubled - 9
                } else {
                    doubled
                }
            } else {
                value
            }
        })
        .sum()
}

/// Check digit that makes `payload` valid once appended.
pub fn check_digit(payload: &[u8]) -> u8 {
    ((10 - (payload_sum(payload) % 10)) % 10) as u8
}

/// Return the payload with its check digit appended.
pub fn with_check_digit(payload: &[u8]) -> Vec<u8> {
    let mut out = payload.to_vec();
    out.push(check_digit(payload));
    out
}

/// Validate a full number whose final digit is the check digit.
pub fn validate(full: &[u8]) -> Result<(), LuhnError> {
    if full.len() < 2 {
        return Err(LuhnError::TooShort(full.len()));
    }
    let (payload, tail) = full.split_at(full.len() - 1);
    let expected = check_digit(payload);
    if expected == tail[0] {
        Ok(())
    } else {
        Err(LuhnError::CheckDigitMismatch {
            expected,
            found: tail[0],
        })
    }
}

/// Parse and validate in one step, returning the digit vector on success.
pub fn validate_str(input: &str) -> Result<Vec<u8>, LuhnError> {
    let full = digits(input)?;
    validate(&full)?;
    Ok(full)
}

/// Render digits back to a plain string for printing.
pub fn render(digits: &[u8]) -> String {
    digits
        .iter()
        .map(|digit| char::from(b'0' + digit))
        .collect()
}
