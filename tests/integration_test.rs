//! Integration tests for the primes CLI application.
//!
//! These tests verify the complete CLI behavior including argument parsing,
/// validation, output formatting, and exit codes.
use assert_cmd::Command;

/// Test that no arguments returns an error with exit code 2.
#[test]
fn test_no_arguments() {
    let mut cmd = Command::cargo_bin("primes").unwrap();
    let assert = cmd.assert();

    assert.failure().code(2).stderr(predicates::str::contains(
        "Missing required argument: LIMIT",
    ));
}

/// Test valid input with a small limit.
#[test]
fn test_valid_small_limit() {
    let mut cmd = Command::cargo_bin("primes").unwrap();
    let assert = cmd.arg("10").assert();

    assert
        .success()
        .code(0)
        .stdout(predicates::str::diff("2\n3\n5\n7\n"));
}

/// Test valid input with limit 20.
#[test]
fn test_valid_limit_20() {
    let mut cmd = Command::cargo_bin("primes").unwrap();
    let assert = cmd.arg("20").assert();

    assert
        .success()
        .code(0)
        .stdout(predicates::str::diff("2\n3\n5\n7\n11\n13\n17\n19\n"));
}

/// Test that negative numbers are rejected.
#[test]
fn test_negative_number() {
    let mut cmd = Command::cargo_bin("primes").unwrap();
    let assert = cmd.arg("--").arg("-10").assert();

    assert.failure().code(2).stderr(predicates::str::contains(
        "Error: Limit must be a positive integer",
    ));
}

/// Test that zero is rejected.
#[test]
fn test_zero() {
    let mut cmd = Command::cargo_bin("primes").unwrap();
    let assert = cmd.arg("0").assert();

    assert.failure().code(2).stderr(predicates::str::contains(
        "Error: Limit must be a positive integer",
    ));
}

/// Test that non-numeric input is rejected.
#[test]
fn test_non_numeric() {
    let mut cmd = Command::cargo_bin("primes").unwrap();
    let assert = cmd.arg("abc").assert();

    assert.failure().code(2).stderr(predicates::str::contains(
        "Error: Limit must be a positive integer",
    ));
}

/// Test that decimals are rejected.
#[test]
fn test_decimal_input() {
    let mut cmd = Command::cargo_bin("primes").unwrap();
    let assert = cmd.arg("20.5").assert();

    assert.failure().code(2).stderr(predicates::str::contains(
        "Error: Limit must be a positive integer",
    ));
}

/// Test the --count flag with a known limit.
#[test]
fn test_count_flag() {
    let mut cmd = Command::cargo_bin("primes").unwrap();
    let assert = cmd.arg("--count").arg("100").assert();

    // There are exactly 25 primes up to 100
    assert
        .success()
        .code(0)
        .stdout(predicates::str::diff("25\n"));
}

/// Test count flag with limit 20 (8 primes).
#[test]
fn test_count_flag_small() {
    let mut cmd = Command::cargo_bin("primes").unwrap();
    let assert = cmd.arg("--count").arg("20").assert();

    assert
        .success()
        .code(0)
        .stdout(predicates::str::diff("8\n"));
}

/// Test that --count flag comes before LIMIT.
#[test]
fn test_count_before_limit() {
    let mut cmd = Command::cargo_bin("primes").unwrap();
    let assert = cmd.arg("--count").arg("50").assert();

    // There are 15 primes up to 50
    assert
        .success()
        .code(0)
        .stdout(predicates::str::diff("15\n"));
}

/// Test with whitespace around the limit.
#[test]
fn test_whitespace_in_limit() {
    let mut cmd = Command::cargo_bin("primes").unwrap();
    let assert = cmd.arg(" 10 ").assert();

    assert
        .success()
        .code(0)
        .stdout(predicates::str::diff("2\n3\n5\n7\n"));
}

/// Test with large limit (1000) using count to verify performance.
#[test]
fn test_large_limit_count() {
    let mut cmd = Command::cargo_bin("primes").unwrap();
    let assert = cmd.arg("--count").arg("1000").assert();

    // There are 168 primes up to 1000
    assert
        .success()
        .code(0)
        .stdout(predicates::str::diff("168\n"));
}

/// Test limit of 1 (no primes).
#[test]
fn test_limit_one() {
    let mut cmd = Command::cargo_bin("primes").unwrap();
    let assert = cmd.arg("1").assert();

    assert.success().code(0).stderr("");
}

/// Test limit of 2 (only prime 2).
#[test]
fn test_limit_two() {
    let mut cmd = Command::cargo_bin("primes").unwrap();
    let assert = cmd.arg("2").assert();

    assert
        .success()
        .code(0)
        .stdout(predicates::str::diff("2\n"));
}

/// Test that --help works.
#[test]
fn test_help_flag() {
    let mut cmd = Command::cargo_bin("primes").unwrap();
    let assert = cmd.arg("--help").assert();

    assert.success().code(0).stdout(predicates::str::contains(
        "Print prime numbers up to a specified limit",
    ));
}

/// Test version flag.
#[test]
fn test_version_flag() {
    let mut cmd = Command::cargo_bin("primes").unwrap();
    let assert = cmd.arg("--version").assert();

    assert
        .success()
        .code(0)
        .stdout(predicates::str::contains("primes"));
}

/// Test that the count for 10000 is correct (1229 primes).
#[test]
fn test_count_10000() {
    let mut cmd = Command::cargo_bin("primes").unwrap();
    let assert = cmd.arg("--count").arg("10000").assert();

    assert
        .success()
        .code(0)
        .stdout(predicates::str::diff("1229\n"));
}

/// Test output ends with newline.
#[test]
fn test_output_ends_with_newline() {
    let mut cmd = Command::cargo_bin("primes").unwrap();
    let assert = cmd.arg("10").assert();

    let stdout = assert.get_output().stdout.clone();
    assert!(stdout.ends_with(b"\n"));
}

/// Test that count output only contains the number.
#[test]
fn test_count_only_number() {
    let mut cmd = Command::cargo_bin("primes").unwrap();
    let assert = cmd.arg("--count").arg("50").assert();

    let stdout = String::from_utf8_lossy(&assert.get_output().stdout);
    let trimmed = stdout.trim();
    assert!(trimmed.parse::<usize>().is_ok());
    assert!(trimmed == "15");
}

/// Test leading zeros in input are handled correctly.
#[test]
fn test_leading_zeros() {
    let mut cmd = Command::cargo_bin("primes").unwrap();
    let assert = cmd.arg("007").assert();

    assert
        .success()
        .code(0)
        .stdout(predicates::str::diff("2\n3\n5\n7\n"));
}

/// Test plus sign prefix is handled.
#[test]
fn test_plus_sign() {
    let mut cmd = Command::cargo_bin("primes").unwrap();
    let assert = cmd.arg("+20").assert();

    assert
        .success()
        .code(0)
        .stdout(predicates::str::diff("2\n3\n5\n7\n11\n13\n17\n19\n"));
}

/// Test special characters are rejected.
#[test]
fn test_special_characters() {
    let mut cmd = Command::cargo_bin("primes").unwrap();
    let assert = cmd.arg("12@34").assert();

    assert.failure().code(2).stderr(predicates::str::contains(
        "Error: Limit must be a positive integer",
    ));
}

/// Test that primes are in ascending order.
#[test]
fn test_primes_ascending() {
    let mut cmd = Command::cargo_bin("primes").unwrap();
    let assert = cmd.arg("100").assert();

    let output = String::from_utf8_lossy(&assert.get_output().stdout);
    let numbers: Vec<usize> = output
        .trim()
        .split('\n')
        .map(|s| s.parse::<usize>().unwrap())
        .collect();

    // Check ascending order
    for i in 1..numbers.len() {
        assert!(numbers[i] > numbers[i - 1], "Primes not in ascending order");
    }
}

/// Test empty output for limit 1.
#[test]
fn test_empty_output_limit_1() {
    let mut cmd = Command::cargo_bin("primes").unwrap();
    let assert = cmd.arg("1").assert();

    assert.success().code(0).stdout("");
}
