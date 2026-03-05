# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

This is a comprehensive Rust learning project covering 16 core topics with code examples and unit tests.

## Common Commands

```bash
# Build the project
cargo build

# Run the project
cargo run

# Run in release mode
cargo run --release

# Check code without building
cargo check

# Run all tests
cargo test

# Run a specific module's tests
cargo test <module_name>

# Run a specific test
cargo test <test_name>

# Format code
cargo fmt

# Lint code
cargo clippy

# Build documentation
cargo doc
```

## Project Structure

```
src/
├── main.rs           # Entry point, runs all module demos
├── variables.rs      # 1. Variables and Mutability
├── data_types.rs     # 2. Data Types (scalar & compound)
├── functions.rs      # 3. Functions and Scope
├── control_flow.rs   # 4. Control Flow
├── ownership.rs      # 5. Ownership and Borrowing
├── references.rs     # 6. References and Slices
├── structs.rs        # 7. Structs and Methods
├── enums.rs         # 8. Enums and Pattern Matching
├── collections.rs    # 9. Common Collections
├── modules.rs        # 10. Module System
├── error_handling.rs # 11. Error Handling
├── generics.rs       # 12. Generics
├── traits.rs         # 13. Traits and Trait Bounds
├── lifetimes.rs      # 14. Lifetimes
├── stdlib.rs         # 15. Stdlib and Macros
└── async_demo.rs     # 16. Async/Await
```

## Dependencies

- `tokio` - Async runtime with full features
- `thiserror` - Error handling macros
- `anyhow` - Error handling
- `itertools` - Iterator tools

## Architecture

- Each module (`rs` file) is a self-contained learning unit
- Each module has:
  - `run_demo()` function - demonstrates the topic
  - Unit tests in `#[cfg(test)]` module
- Chinese comments throughout the code for learning

## Testing

- Run all tests: `cargo test`
- All 96 tests pass
- Tests cover core functionality in each module

## Notes

- Rust edition: 2024
- The project uses tokio for async examples
- Each module can be run independently in tests
