# Cargo and Crates

Cargo is Rust's standard tool for building projects, managing dependencies, and running tests.

## Terminology

- **Cargo**: Rust's package manager and build tool.
- **Package**: A project unit containing a `Cargo.toml`.
- **Crate**: A Rust compilation unit and the root of a binary or library.
- **Module**: A code organization unit declared with `mod`.
- **Registry**: A registry for publishing and downloading crates. crates.io is the usual public registry.

## Common commands

```powershell
# Create a binary package
cargo new example

# Build
cargo build

# Optimized build
cargo build --release

# Run
cargo run

# Run tests
cargo test

# Add a dependency
cargo add serde --features derive

# Update dependencies within the allowed version ranges
cargo update

# Format
cargo fmt

# Run Clippy
cargo clippy
```

## Cargo.toml

Dependencies are declared in the `[dependencies]` section of `Cargo.toml`.

```toml
[dependencies]
serde = { version = "1", features = ["derive"] }
serde_json = "1"
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
```

- `version`: The accepted dependency version range.
- `features`: Optional functionality enabled for a dependency.
- `[dev-dependencies]`: Dependencies needed only during development, such as test tools.
- `[target.'cfg(...)'.dependencies]`: Dependencies used only for specific targets.

## Cargo.lock

`Cargo.lock` records the exact dependency versions selected by Cargo.

Because pox-bot-rs is an application, commit `Cargo.lock` to make builds reproducible. Cargo normally updates this file when dependencies are added or changed.

## Before adding a crate

1. Confirm that the dependency is actually needed.
2. Check whether the standard library or an existing dependency already solves the problem.
3. Enable only the features you need.
4. Review its license, maintenance status, MSRV, and dependency tree.
5. Run `cargo check` and the relevant tests after adding it.

Fewer dependencies are not automatically better, but avoid adding dependencies without a clear purpose.
