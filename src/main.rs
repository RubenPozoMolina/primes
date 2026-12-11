//! Primes CLI Application - Entry point
//!
//! A command-line application that prints prime numbers up to a specified limit.
//! Uses the Sieve of Eratosthenes algorithm for efficient prime generation.

use clap::{Parser, ValueEnum};
use log::info;
use std::process::ExitCode;

mod sieve;
mod validator;

/// Command-line options for the primes application.
#[derive(Parser, Debug)]
#[command(name = "primes")]
#[command(author = "Ruben Pozo Molina")]
#[command(version = "0.1.0")]
#[command(about = "Print prime numbers up to a specified limit", long_about = None)]
struct Cli {
    /// The upper limit for prime number generation (must be a positive integer)
    #[arg(value_name = "LIMIT")]
    limit: Option<String>,

    /// Output only the count of primes instead of the primes themselves
    #[arg(long)]
    count: bool,

    /// Set the logging level (off, error, warn, info, debug)
    #[arg(long, value_name = "LEVEL", default_value = "off", value_enum)]
    log_level: LogLevel,
}

/// Available logging levels for the application.
#[derive(Clone, ValueEnum, Debug)]
enum LogLevel {
    Off,
    Error,
    Warn,
    Info,
    Debug,
}

/// Initialize the logging system based on the provided level.
fn init_logging(level: &LogLevel) {
    let env_var = format!(
        "RUST_LOG={},primes={}",
        match level {
            LogLevel::Off => "off",
            LogLevel::Error => "error",
            LogLevel::Warn => "warn",
            LogLevel::Info => "info",
            LogLevel::Debug => "debug",
        },
        match level {
            LogLevel::Off => "off",
            LogLevel::Error => "error",
            LogLevel::Warn => "warn",
            LogLevel::Info => "info",
            LogLevel::Debug => "debug",
        }
    );

    env_logger::builder().parse_filters(&env_var).init();
}

/// Process and display the primes based on the provided options.
///
/// # Arguments
/// * `primes` - The vector of prime numbers to display
/// * `count_only` - If true, print only the count
fn display_primes(primes: &[usize], count_only: bool) {
    if count_only {
        println!("{}", primes.len());
    } else {
        for prime in primes {
            println!("{}", prime);
        }
    }
}

/// Print an error message to stderr and return the appropriate exit code.
fn error_exit(message: &str) -> ExitCode {
    eprintln!("Error: {}", message);
    ExitCode::from(2)
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    init_logging(&cli.log_level);

    info!("Starting primes application");
    info!("CLI arguments: limit={:?}, count={}", cli.limit, cli.count);

    // Validate that LIMIT was provided
    let limit_str = match cli.limit {
        Some(l) => l,
        None => {
            return error_exit(
                "Missing required argument: LIMIT\n\nUsage: primes [OPTIONS] <LIMIT>",
            );
        }
    };

    // Validate the limit value
    let limit = match validator::validate_limit(&limit_str) {
        Ok(l) => l,
        Err(validation_error) => {
            return error_exit(&validation_error.to_string());
        }
    };

    info!("Validated limit: {}", limit);

    // Generate primes using the Sieve of Eratosthenes
    let primes = sieve::sieve_of_eratosthenes(limit);

    info!("Generated {} primes up to {}", primes.len(), limit);

    // Display the results
    display_primes(&primes, cli.count);

    info!("Application completed successfully");
    ExitCode::SUCCESS
}
