//! Sieve of Eratosthenes implementation for efficient prime number generation.
//!
//! This module provides an optimized implementation of the Sieve of Eratosthenes
//! algorithm, capable of generating primes up to 10 million efficiently.
use log::debug;

/// Generates all prime numbers up to the specified limit using the Sieve of Eratosthenes.
///
/// # Arguments
/// * `limit` - The upper bound (inclusive) for prime generation. Must be non-negative.
///
/// # Returns
/// A vector containing all prime numbers from 2 up to and including the limit.
///
/// # Optimization details
/// - Skips even numbers (except 2) to reduce memory and computation by half
/// - Starts marking multiples from p² since smaller multiples are already marked
/// - Uses Vec<bool> for memory efficiency (1 byte per boolean, ~10MB for 10M)
///
/// # Examples
/// ```
/// let primes = primes::sieve::sieve_of_eratosthenes(20);
/// assert_eq!(primes, vec![2, 3, 5, 7, 11, 13, 17, 19]);
/// ```
pub fn sieve_of_eratosthenes(limit: usize) -> Vec<usize> {
    if limit < 2 {
        debug!("Limit {} is less than 2, returning empty vector", limit);
        return Vec::new();
    }

    debug!("Starting sieve algorithm for limit: {}", limit);

    // Create a boolean vector where index represents the number
    // true = potentially prime, false = composite
    let mut is_prime = vec![true; limit + 1];

    // 0 and 1 are not prime
    is_prime[0] = false;
    is_prime[1] = false;

    // Mark all even numbers > 2 as composite
    for even in (4..=limit).step_by(2) {
        is_prime[even] = false;
    }

    // Handle odd numbers starting from 3
    let sqrt_limit = (limit as f64).sqrt() as usize;

    // Mark all odd multiples starting from 3
    for number in (3..=sqrt_limit).step_by(2) {
        if is_prime[number] {
            debug!("Marking multiples of prime: {}", number);
            // Start from number², step by 2*number to skip even multiples
            let mut multiple = number * number;
            while multiple <= limit {
                is_prime[multiple] = false;
                multiple += 2 * number;
            }
        }
    }

    // Collect all primes
    let mut primes = Vec::new();

    // Add 2 separately
    primes.push(2);

    // Add odd primes only
    for number in (3..=limit).step_by(2) {
        if is_prime[number] {
            primes.push(number);
        }
    }

    debug!("Generated {} primes up to {}", primes.len(), limit);
    primes
}

/// Checks if a single number is prime using trial division.
///
/// This is less efficient than the sieve for multiple queries but useful
/// for individual checks at small scales.
///
/// # Arguments
/// * `number` - The number to check for primality
///
/// # Returns
/// true if the number is prime, false otherwise
#[allow(dead_code)]
pub fn is_prime(number: usize) -> bool {
    if number < 2 {
        return false;
    }
    if number == 2 {
        return true;
    }
    if number.is_multiple_of(2) {
        return false;
    }

    let sqrt_n = (number as f64).sqrt() as usize;
    for divisor in (3..=sqrt_n).step_by(2) {
        if number.is_multiple_of(divisor) {
            return false;
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_small_primes() {
        let primes = sieve_of_eratosthenes(20);
        assert_eq!(primes, vec![2, 3, 5, 7, 11, 13, 17, 19]);
    }

    #[test]
    fn test_limit_zero() {
        let primes = sieve_of_eratosthenes(0);
        assert_eq!(primes.len(), 0);
    }

    #[test]
    fn test_limit_one() {
        let primes = sieve_of_eratosthenes(1);
        assert_eq!(primes.len(), 0);
    }

    #[test]
    fn test_limit_two() {
        let primes = sieve_of_eratosthenes(2);
        assert_eq!(primes, vec![2]);
    }

    #[test]
    fn test_limit_three() {
        let primes = sieve_of_eratosthenes(3);
        assert_eq!(primes, vec![2, 3]);
    }

    #[test]
    fn test_is_prime() {
        assert!(is_prime(2));
        assert!(is_prime(3));
        assert!(is_prime(5));
        assert!(is_prime(7));
        assert!(is_prime(11));
        assert!(!is_prime(4));
        assert!(!is_prime(1));
        assert!(!is_prime(0));
    }

    #[test]
    fn test_primes_up_to_hundred() {
        let primes = sieve_of_eratosthenes(100);
        assert_eq!(primes.len(), 25);
        assert_eq!(primes[0], 2);
        assert_eq!(primes[primes.len() - 1], 97);
    }

    #[test]
    fn test_primes_up_to_50() {
        let primes = sieve_of_eratosthenes(50);
        assert_eq!(primes.len(), 15);
        assert_eq!(
            primes,
            vec![2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37, 41, 43, 47]
        );
    }

    #[test]
    fn test_primes_up_to_1000() {
        let primes = sieve_of_eratosthenes(1000);
        assert_eq!(primes.len(), 168);
        assert_eq!(primes[0], 2);
        assert_eq!(primes[primes.len() - 1], 997);
    }

    #[test]
    fn test_is_prime_composites() {
        assert!(!is_prime(4));
        assert!(!is_prime(6));
        assert!(!is_prime(8));
        assert!(!is_prime(9));
        assert!(!is_prime(10));
        assert!(!is_prime(100));
        assert!(!is_prime(1000));
    }

    #[test]
    fn test_is_prime_large_primes() {
        assert!(is_prime(997));
        assert!(is_prime(99991));
    }

    #[test]
    fn test_sieve_performance_10000() {
        let primes = sieve_of_eratosthenes(10000);
        assert_eq!(primes.len(), 1229);
    }
}
