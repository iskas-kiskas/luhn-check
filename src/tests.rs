use crate::csv::{self, RowStatus};
use crate::luhn::{self, LuhnError};

#[test]
fn rejects_non_digit_input() {
    assert_eq!(luhn::digits("12x4"), Err(LuhnError::InvalidCharacter('x')));
}

#[test]
fn ignores_separators() {
    assert_eq!(luhn::digits("7992-7398 71").unwrap().len(), 10);
}

#[test]
fn computes_known_check_digit() {
    let payload = luhn::digits("7992739871").unwrap();
    assert_eq!(luhn::check_digit(&payload), 3);
    let full = luhn::with_check_digit(&payload);
    assert_eq!(luhn::render(&full), "79927398713");
}

#[test]
fn flags_wrong_check_digit() {
    let full = luhn::digits("79927398712").unwrap();
    assert_eq!(
        luhn::validate(&full),
        Err(LuhnError::CheckDigitMismatch {
            expected: 3,
            found: 2,
        })
    );
}

#[test]
fn rejects_single_digit() {
    assert_eq!(luhn::validate(&[7]), Err(LuhnError::TooShort(1)));
}

#[test]
fn empty_input_is_reported() {
    assert_eq!(luhn::digits("  "), Err(LuhnError::EmptyInput));
}

#[test]
fn csv_export_reports_each_row() {
    let text = "id,number\n1,79927398713\n2,79927398712\n3,\n";
    let rows = csv::parse_export(text, 1);
    assert_eq!(rows.len(), 4);
    assert_eq!(rows[0].status, RowStatus::Skipped);
    assert_eq!(rows[1].status, RowStatus::Valid);
    assert!(matches!(rows[2].status, RowStatus::Invalid(_)));
    assert_eq!(rows[3].status, RowStatus::Skipped);
    let summary = csv::Summary::from_rows(&rows);
    assert_eq!(
        (summary.valid, summary.invalid, summary.skipped),
        (1, 1, 2)
    );
}
