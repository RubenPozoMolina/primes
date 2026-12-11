# Primes

A fast command-line application that prints prime numbers up to a specified limit using the Sieve of Eratosthenes algorithm.

## Features

- Efficient prime generation using the Sieve of Eratosthenes algorithm
- Handles limits up to 10 million in under a second
- Clean output with one prime per line
- Optional count mode to get just the number of primes
- Comprehensive input validation with clear error messages
- Built-in logging for debugging
- Extensive test coverage

## Requirements

- Rust 1.70 or later
- Cargo (included with Rust)

## Installation

### From Source

```bash
# Clone the repository
git clone git@github.com:RubenPozoMolina/primes.git
cd primes

# Build in release mode for optimal performance
cargo build --release

# The binary will be at ./target/release/primes
```

### System-wide Installation

```bash
# Install binaries to ~/.cargo/bin
cargo install --path .

# Or directly from git
cargo install --git https://github.com/RubenPozoMolina/primes.git
```

### Verify Installation

```bash
# Check version
primes --version

# Test with small limit
primes 10
# Output:
# 2
# 3
# 5
# 7
```

## Usage

### Basic Usage

Print all prime numbers up to a specified limit:

```bash
primes 20
```

Output:
```
2
3
5
7
11
13
17
19
```

### Count Mode

Get only the count of primes up to a limit:

```bash
# Get the number of primes up to 100
primes --count 100
```

Output:
```
25
```

### Help and Version

```bash
# Show help message
primes --help

# Show version
primes --version
```

### Logging

Enable logging for debugging:

```bash
# Enable debug logging
RUST_LOG=debug primes 20

# Or use the built-in flag
primes --log-level debug 20

# Other log levels: off, error, warn, info, debug
primes --log-level info 1000
```

## Command-Line Arguments

| Argument | Type | Required | Description |
|----------|------|----------|-------------|
| `<LIMIT>` | positive integer | Yes | Upper bound for prime generation |
| `--count` | flag | No | Output only the count of primes |
| `--log-level` | level | No | Set logging level (off, error, warn, info, debug) |
| `--help` | flag | No | Show help message |
| `--version` | flag | No | Show version |

## Examples

### Generate primes up to 50

```bash
$ primes 50
2
3
5
7
11
13
17
19
23
29
31
37
41
43
47
```

### Count primes up to 1000

```bash
$ primes --count 1000
168
```

### Invalid input handling

```bash
# Negative numbers are rejected
$ primes -- -5
Error: Limit must be a positive integer (greater than 0)
$ echo $?
2

# Non-numeric input is rejected
$ primes abc
Error: Limit must be a positive integer
$ echo $?
2

# Zero is rejected
$ primes 0
Error: Limit must be a positive integer (greater than 0)
$ echo $?
2

# Missing argument is rejected
$ primes
Error: Missing required argument: LIMIT
$ echo $?
2
```

### Using special characters in arguments

```bash
# Leading zeros are handled correctly
$ primes 007
2
3
5
7

# Plus sign prefix works
$ primes +20
2
3
5
7
11
13
17
19
```

## Performance

The application is optimized for performance:

| Limit | Approximate Time | Memory Usage | Prime Count |
|-------|-----------------|--------------|-------------|
| 1,000 | < 1ms | ~10 KB | 168 |
| 10,000 | < 5ms | ~100 KB | 1,229 |
| 100,000 | < 20ms | ~1 MB | 9,592 |
| 1,000,000 | < 100ms | ~10 MB | 78,498 |
| 10,000,000 | < 1s | ~100 MB | 664,579 |

## Building and Testing

### Build

```bash
# Development build (includes debug symbols)
cargo build

# Release build (optimized for performance)
cargo build --release

# Build without dependencies (using cached build)
cargo build --locked
```

### Run

```bash
# Run with cargo (uses debug build)
cargo run -- 20

# Run release build
cargo run --release -- --count 100

# Pass arguments to the binary after --
cargo run -- --log-level debug 50
```

### Test

Run all tests (unit, integration, and documentation):

```bash
# Run all tests
cargo test

# Run tests with detailed output
cargo test -- --nocapture

# Run specific tests by name
cargo test test_primes_up_to_hundred
cargo test test_count_flag

# Run only integration tests
cargo test --test integration_test

# Run only unit tests
cargo test --lib

# Run only documentation tests
cargo test --doc

# Run tests and show coverage (requires cargo-tarpaulin)
cargo install cargo-tarpaulin
cargo tarpaulin --out Html
```

### Test Output Example

```
running 23 tests
test sieve::tests::test_is_prime ... ok
test sieve::tests::test_limit_one ... ok
test validator::tests::test_valid_positive_integer ... ok
...

test result: ok. 23 passed; 0 failed
```

## Development

### Project Structure

```
primes/
├── Cargo.toml              # Project manifest and dependencies
├── Cargo.lock              # Locked dependency versions
├── LICENSE                 # MIT license
├── README.md               # This file
├── DESIGN.md               # Design documentation
├── .gitignore              # Git ignore rules
├── src/
│   ├── main.rs             # CLI entry point and coordination
│   ├── lib.rs              # Library root, module exports
│   ├── sieve.rs            # Sieve of Eratosthenes implementation
│   └── validator.rs        # Input validation logic
└── tests/
    └── integration_test.rs # End-to-end CLI tests
```

### Running with Logging

```bash
# Debug output shows algorithm steps
RUST_LOG=debug cargo run -- 20

# Or use the built-in flag
cargo run -- --log-level info 100
```

### Modifying the Code

1. Make your changes in the source files
2. Run tests to verify functionality: `cargo test`
3. Build the release version: `cargo build --release`
4. Test the binary: `./target/release/primes 20`

### Adding New Tests

```rust
// In src/sieve.rs or src/validator.rs
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_feature() {
        // Your test code here
        let result = some_function();
        assert_eq!(result, expected);
    }
}

// Or in tests/integration_test.rs
#[test]
fn test_cli_feature() {
    let mut cmd = Command::cargo_bin("primes").unwrap();
    cmd.arg("100");
    let assert = cmd.assert();
    assert.success().code(0);
}
```

### Contributing

1. Fork the repository
2. Create your feature branch (`git checkout -b feature/AmazingFeature`)
3. Run tests: `cargo test`
4. Commit your changes (`git commit -m 'Add some AmazingFeature'`)
5. Push to the branch (`git push origin feature/AmazingFeature`)
6. Open a Pull Request

### Code Quality

- Ensure all tests pass: `cargo test`
- Check for warnings: `cargo clippy`
- Format code: `cargo fmt`

## Algorithm

The application uses the **Sieve of Eratosthenes**, an ancient algorithm for finding all prime numbers up to a given limit:

1. Create a list of consecutive integers from 2 to the limit
2. Mark 0 and 1 as not prime
3. Mark all even numbers greater than 2 as composite
4. Starting from 3, for each unmarked number p:
   - Mark all multiples of p starting from p² as composite
5. All remaining unmarked numbers are prime

**Optimizations:**
- Skip even numbers after 2 (reduces memory and computation by half)
- Start marking from p² (smaller multiples already marked)
- Use `Vec<bool>` for memory efficiency

## License

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details.

## Acknowledgments

- Sieve of Eratosthenes algorithm, c. 240 BC by Eratosthenes of Cyrene
- Rust programming language
- clap crate for CLI argument parsing
- env_logger crate for logging
