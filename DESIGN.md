# Primes CLI Application - Design Document

## Overview

A command-line application that prints prime numbers up to a user-specified limit using the Sieve of Eratosthenes algorithm.

## Technology Stack

| Component | Technology | Rationale |
|-----------|------------|-----------|
| **Language** | Rust 2021 Edition | Excellent performance for computational tasks, memory safety, modern tooling |
| **CLI Parsing** | `clap` v4 | Industry-standard CLI argument parser with derivation macros |
| **Testing** | Built-in Rust tests | Cargo-native testing with unit and integration tests |
| **Build Tool** | `cargo` | Dep-fact standard Rust package manager and build system |
| **License** | MIT | Permissive open-source license as specified |

## Project Structure

```
primes/
├── Cargo.toml              # Project manifest and dependencies
├── LICENSE                 # MIT license text
├── README.md               # User documentation and usage examples
├── DESIGN.md               # This design document
├── src/
│   ├── main.rs             # Entry point, argument parsing, CLI coordination
│   ├── lib.rs              # Library root for shared code
│   ├── sieve.rs            # Sieve of Eratosthenes implementation
│   └── validator.rs        # Input validation logic
└── tests/
    └── integration_test.rs # Integration tests for CLI behavior
```

## Components

### 1. `main.rs` - CLI Entry Point

**Responsibilities:**
- Parse command-line arguments using `clap`
- Coordinate validation, computation, and output
- Handle error conditions with appropriate exit codes

**Key Features:**
- Arguments: `<LIMIT>` (positional), `--count` (flag)
- Exit code 2 on invalid input
- Exit code 0 on success

### 2. `sieve.rs` - Core Algorithm

**Responsibilities:**
- Implement Sieve of Eratosthenes algorithm
- Generate primes up to the specified limit
- Optimize for memory and performance (up to 10 million)

**Algorithm Details:**
- Use `Vec<bool>` or bit-packed representation for efficiency
- Optimizations:
  - Skip even numbers (except 2)
  - Start marking from p² (numbers below p² already marked)
  - Memory-efficient sieve for large limits

**Signature:**
```rust
pub fn sieve_of_eratosthenes(limit: usize) -> Vec<usize>
```

### 3. `validator.rs` - Input Validation

**Responsibilities:**
- Validate command-line input
- Reject negative numbers
- Reject non-numeric values
- Return clear error messages

**Validation Rules:**
- Limit must be a positive integer (> 0)
- Clear error message on validation failure
- Exit code 2 on invalid input

**Signature:**
```rust
pub fn validate_limit(input: &str) -> Result<usize, String>
```

### 4. `lib.rs` - Library Root

**Responsibilities:**
- Expose public API for the core logic
- Re-export modules (`sieve`, `validator`)
- Enable use as both CLI tool and library

## Command-Line Interface

### Arguments

| Argument | Type | Required | Description |
|----------|------|----------|-------------|
| `<LIMIT>` | positive integer | Yes | Upper bound for prime generation |
| `--count` | flag | No | Output only the count of primes |

### Examples

```bash
# Print primes up to 20
$ primes 20
2
3
5
7
11
13
17
19

# Get count of primes up to 100
$ primes --count 100
25

# Invalid input
$ primes -5
Error: Limit must be a positive integer
$ primes abc
Error: Limit must be a positive integer
$ primes
Error: Missing required argument: LIMIT
```

## Error Handling

| Condition | Exit Code | Message |
|-----------|-----------|---------|
| Invalid input (negative) | 2 | "Error: Limit must be a positive integer" |
| Invalid input (non-numeric) | 2 | "Error: Limit must be a positive integer" |
| Missing LIMIT argument | 2 | "Error: Missing required argument: LIMIT" |
| Success | 0 | (primes or count on stdout) |

## Performance Requirements

| Limit | Target Time | Memory |
|-------|-------------|--------|
| 10,000 | < 10ms | < 1 MB |
| 1,000,000 | < 100ms | < 10 MB |
| 10,000,000 | < 1s | < 100 MB |

## Testing Strategy

### Unit Tests (in `sieve.rs` and `validator.rs`)
- Small prime generation verification
- Edge cases (0, 1, 2, 3)
- Validation edge cases (negative, zero, non-numeric)

### Integration Tests (in `tests/integration_test.rs`)
- Full CLI execution tests
- Output format verification
- Exit code verification
- `--count` flag verification

## Build & Run Commands

```bash
# Build in development mode
cargo build

# Build release (optimized)
cargo build --release

# Run with default
cargo run -- <LIMIT>

# Run with count flag
cargo run -- --count <LIMIT>

# Run tests
cargo test

# Run all tests (including integration)
cargo test --all
```

## Future Enhancements (Out of Scope)

- Parallel sieve implementation for even larger limits
- Prime factorization mode
- Prime checking (is_prime function)
- Range-based output (primes between A and B)

## Dependencies

```toml
[dependencies]
clap = { version = "4.4", features = ["derive"] }

[dev-dependencies]
assert_cmd = "2.0"  # For integration test assertions
predicates = "3.0"  # For test assertions
```

---

*Generated as part of the application specification process*
