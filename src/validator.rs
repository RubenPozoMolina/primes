//! Input validation utilities for the primes application.
//!
//! This module provides functions to validate user input, ensuring
//! that command-line arguments are valid positive integers.

use log::debug;
use std::fmt;

/// Custom error type for validation failures.
#[derive(Debug, PartialEq, Eq)]
pub enum ValidationError {
    /// The input is not a valid positive integer
    InvalidFormat,
    /// The input is zero
    ZeroNotAllowed,
    /// The input is negative
    NegativeNotAllowed,
}

impl fmt::Display for ValidationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ValidationError::InvalidFormat => {
                write!(f, "Limit must be a positive integer")
            }
            ValidationError::ZeroNotAllowed => {
                write!(f, "Limit must be a positive integer (greater than 0)")
            }
            ValidationError::NegativeNotAllowed => {
                write!(f, "Limit must be a positive integer (greater than 0)")
            }
        }
    }
}

/// Validates the user-provided limit string and returns a parsed positive integer.
///
/// # Arguments
/// * `input` - The raw string input from the command line
///
/// # Returns
/// * `Ok(usize)` - The parsed positive integer if valid
/// * `Err(ValidationError)` - An error describing why validation failed
///
/// # Validation rules
/// - Input must be a valid integer representation
/// - Input must be greater than 0
/// - Leading/trailing whitespace is trimmed before parsing
///
/// # Examples
/// ```
/// assert!(primes::validator::validate_limit("20").is_ok());
/// assert!(primes::validator::validate_limit("-5").is_err());
/// assert!(primes::validator::validate_limit("abc").is_err());
/// ```
pub fn validate_limit(input: &str) -> Result<usize, ValidationError> {
    let trimmed = input.trim();
    debug!("Validating input: '{}'", trimmed);

    // Check for empty input
    if trimmed.is_empty() {
        debug!("Empty input provided");
        return Err(ValidationError::InvalidFormat);
    }

    // Try to parse as i64 first to detect negative numbers
    match trimmed.parse::<i64>() {
        Ok(value) => {
            if value <= 0 {
                if value < 0 {
                    debug!("Negative value provided: {}", value);
                    Err(ValidationError::NegativeNotAllowed)
                } else {
                    debug!("Zero provided");
                    Err(ValidationError::ZeroNotAllowed)
                }
            } else {
                debug!("Valid positive integer: {}", value);
                Ok(value as usize)
            }
        }
        Err(_) => {
            debug!("Cannot parse '{}' as integer", trimmed);
            Err(ValidationError::InvalidFormat)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_valid_positive_integer() {
        assert_eq!(validate_limit("20"), Ok(20));
        assert_eq!(validate_limit("100"), Ok(100));
        assert_eq!(validate_limit("1"), Ok(1));
    }

    #[test]
    fn test_with_whitespace() {
        assert_eq!(validate_limit(" 20 "), Ok(20));
        assert_eq!(validate_limit("  100  "), Ok(100));
    }

    #[test]
    fn test_negative_number() {
        assert_eq!(
            validate_limit("-1"),
            Err(ValidationError::NegativeNotAllowed)
        );
        assert_eq!(
            validate_limit("-100"),
            Err(ValidationError::NegativeNotAllowed)
        );
    }

    #[test]
    fn test_zero() {
        assert_eq!(validate_limit("0"), Err(ValidationError::ZeroNotAllowed));
    }

    #[test]
    fn test_non_numeric() {
        assert_eq!(validate_limit("abc"), Err(ValidationError::InvalidFormat));
        assert_eq!(
            validate_limit("twenty"),
            Err(ValidationError::InvalidFormat)
        );
        assert_eq!(validate_limit("20.5"), Err(ValidationError::InvalidFormat));
    }

    #[test]
    fn test_empty_string() {
        assert_eq!(validate_limit(""), Err(ValidationError::InvalidFormat));
    }

    #[test]
    fn test_whitespace_only() {
        assert_eq!(validate_limit("   "), Err(ValidationError::InvalidFormat));
    }

    #[test]
    fn test_largest_valid_usize() {
        // Test with a large but reasonable number that fits in i64
        let large_str = "999999999".to_string();
        assert_eq!(validate_limit(&large_str), Ok(999999999));
    }

    #[test]
    fn test_special_characters() {
        assert_eq!(validate_limit("!@#$"), Err(ValidationError::InvalidFormat));
        assert_eq!(validate_limit("12@34"), Err(ValidationError::InvalidFormat));
    }

    #[test]
    fn test_leading_zeros() {
        assert_eq!(validate_limit("007"), Ok(7));
        assert_eq!(validate_limit("00001"), Ok(1));
    }

    #[test]
    fn test_plus_sign() {
        assert_eq!(validate_limit("+10"), Ok(10));
    }
}
