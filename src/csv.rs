//! Batch validation of CSV exports that store account numbers in one column.

use crate::luhn::{self, LuhnError};

/// Outcome for a single data row of the export.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RowStatus {
    Valid,
    Invalid(String),
    Skipped,
}

impl RowStatus {
    /// Short human readable form used by the report printer.
    pub fn label(&self) -> String {
        match self {
            RowStatus::Valid => "valid".to_string(),
            RowStatus::Invalid(reason) => format!("invalid ({reason})"),
            RowStatus::Skipped => "skipped".to_string(),
        }
    }
}

/// One evaluated line of the export.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RowReport {
    pub line: usize,
    pub value: String,
    pub status: RowStatus,
}

/// Aggregate counters for a finished run.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Summary {
    pub valid: usize,
    pub invalid: usize,
    pub skipped: usize,
}

impl Summary {
    pub fn from_rows(rows: &[RowReport]) -> Self {
        let mut summary = Summary::default();
        for row in rows {
            match row.status {
                RowStatus::Valid => summary.valid += 1,
                RowStatus::Invalid(_) => summary.invalid += 1,
                RowStatus::Skipped => summary.skipped += 1,
            }
        }
        summary
    }
}

/// Parse an export and validate the requested zero-based column.
///
/// A leading header line without any digit is recorded as skipped, as are
/// empty fields and rows too short to expose a column at the given index.
pub fn parse_export(text: &str, column: usize) -> Vec<RowReport> {
    let mut rows = Vec::new();
    for (index, raw) in text.lines().enumerate() {
        let line = index + 1;
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            continue;
        }
        let field = trimmed
            .split(',')
            .nth(column)
            .unwrap_or("")
            .trim()
            .to_string();
        if field.is_empty() || (index == 0 && !field.chars().any(|c| c.is_ascii_digit())) {
            rows.push(RowReport {
                line,
                value: field,
                status: RowStatus::Skipped,
            });
            continue;
        }
        let status = match luhn::validate_str(&field) {
            Ok(_) => RowStatus::Valid,
            Err(err) => RowStatus::Invalid(describe(&err)),
        };
        rows.push(RowReport {
            line,
            value: field,
            status,
        });
    }
    rows
}

fn describe(err: &LuhnError) -> String {
    match err {
        LuhnError::CheckDigitMismatch { expected, found } => {
            format!("expected {expected}, found {found}")
        }
        LuhnError::InvalidCharacter(ch) => format!("unexpected character {ch:?}"),
        LuhnError::EmptyInput => "no digits".to_string(),
        LuhnError::TooShort(len) => format!("only {len} digit(s)"),
    }
}
