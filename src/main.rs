mod csv;
mod luhn;

#[cfg(test)]
mod tests;

use std::env;
use std::fs;
use std::process::ExitCode;

const USAGE: &str = "usage: luhn <number> [--check|--generate]\n       luhn --csv <path> [--column <n>]";

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    match run(&args) {
        Ok(code) => code,
        Err(message) => {
            eprintln!("{message}");
            ExitCode::from(2)
        }
    }
}

fn run(args: &[String]) -> Result<ExitCode, String> {
    if args.is_empty() {
        return Err(USAGE.to_string());
    }
    if args[0] == "--csv" {
        return csv_mode(args);
    }
    let mut number: Option<String> = None;
    let mut generate = false;
    let mut index = 0;
    while index < args.len() {
        match args[index].as_str() {
            "--check" => generate = false,
            "--generate" => generate = true,
            other if other.starts_with("--") => {
                return Err(format!("unknown flag {other}\n{USAGE}"));
            }
            other => number = Some(other.to_string()),
        }
        index += 1;
    }
    let number = number.ok_or_else(|| USAGE.to_string())?;
    single(&number, generate)
}

fn single(input: &str, generate: bool) -> Result<ExitCode, String> {
    let parsed = luhn::digits(input).map_err(|err| err.to_string())?;
    if generate {
        let full = luhn::with_check_digit(&parsed);
        println!("{}", luhn::render(&full));
        return Ok(ExitCode::SUCCESS);
    }
    match luhn::validate(&parsed) {
        Ok(()) => {
            println!("{} -> valid", luhn::render(&parsed));
            Ok(ExitCode::SUCCESS)
        }
        Err(err) => {
            println!("{} -> {err}", luhn::render(&parsed));
            Ok(ExitCode::from(1))
        }
    }
}

fn csv_mode(args: &[String]) -> Result<ExitCode, String> {
    let mut path: Option<String> = None;
    let mut column = 1usize;
    let mut index = 1;
    while index < args.len() {
        match args[index].as_str() {
            "--column" => {
                index += 1;
                let raw = args
                    .get(index)
                    .ok_or_else(|| "missing value for --column".to_string())?;
                column = raw
                    .parse()
                    .map_err(|_| format!("column must be a number: {raw}"))?;
            }
            other => path = Some(other.to_string()),
        }
        index += 1;
    }
    let path = path.ok_or_else(|| format!("missing csv path\n{USAGE}"))?;
    let text = fs::read_to_string(&path).map_err(|err| format!("cannot read {path}: {err}"))?;
    let rows = csv::parse_export(&text, column);
    let summary = csv::Summary::from_rows(&rows);
    for row in &rows {
        println!("{}: {} {}", row.line, row.value, row.status.label());
    }
    println!(
        "{} valid, {} invalid, {} skipped",
        summary.valid, summary.invalid, summary.skipped
    );
    if summary.invalid == 0 {
        Ok(ExitCode::SUCCESS)
    } else {
        Ok(ExitCode::from(1))
    }
}
