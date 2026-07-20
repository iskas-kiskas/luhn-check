# luhn-check

Luhn (modulus 10) check digit utility for validating and generating card or
account numbers, with a batch mode aimed at CSV exports produced by back
office systems.

## Behaviour

- `--check` recomputes the trailing check digit and reports the first mismatch.
- `--generate` appends the correct check digit to a payload.
- `--csv <path> --column <n>` validates one zero-based column, skipping a header row.
- Spaces, hyphens and underscores are ignored while parsing.
- Exit codes: `0` all rows valid, `1` validation failure, `2` usage or IO error.

## Usage

cargo run --quiet -- 79927398713 --check
cargo run --quiet -- 7992739871 --generate
cargo run --quiet -- --csv exports/accounts.csv --column 1

Sample output for a two row export:

2: 79927398713 valid
3: 79927398712 invalid (expected 3, found 2)
1 valid, 1 invalid, 1 skipped

## Edge cases

- Empty fields and header rows are reported as skipped, never as invalid.
- Numbers shorter than two digits report their digit count.
- A non-digit character surfaces as `unexpected character`, not a panic.
- The column index is zero based and defaults to `1`.

## Tests

cargo test
