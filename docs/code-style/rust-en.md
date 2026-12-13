# Rust Coding Conventions

These conventions apply to Rust code in pox-bot-rs.

## Naming

Follow Rust's standard naming conventions.

| Item | Convention | Example |
| --- | --- | --- |
| Modules | `snake_case` | `global_chat` |
| Functions and methods | `snake_case` | `send_message` |
| Variables | `snake_case` | `guild_id` |
| Types, traits, and enums | `UpperCamelCase` | `BotConfig` |
| Constants and statics | `SCREAMING_SNAKE_CASE` | `DEFAULT_TIMEOUT` |

Prefer readable, expanded names over abbreviations unless an abbreviation is widely established.

## Types and ownership

- Prefer concrete types so semantically different values are not confused as plain `String`s or integers.
- Accept `&T` or `&str` when a value is only read.
- Accept `T` or `String` when ownership is required.
- Use `clone()` only when necessary. Consider moving ownership or borrowing first.
- Restrict `Arc`, `Mutex`, and `RwLock` to places that genuinely need shared state.
- Avoid `unwrap()` and `expect()` in normal application paths. Represent fallible operations with `Result` or `Option`.

## Error handling

- Return meaningful error types at boundaries where callers need to decide how to recover.
- Prefer concrete error types, for example with `thiserror`, in reusable modules.
- At the application boundary, add context with `anyhow::Context` when useful.
- Do not silently discard errors. If an error is intentionally ignored, make the reason clear.
- Keep user-facing messages separate from internal diagnostic details.

## Asynchronous code

- Use the Tokio runtime for asynchronous I/O.
- Do not perform long-running synchronous work or blocking I/O inside async functions.
- Consider concurrency limits and cancellation behavior when running tasks concurrently.
- Make task lifetimes and error handling explicit when using `tokio::spawn`.
- Avoid holding locks across unnecessary `.await` points.

## Logging and secrets

- Use `tracing` and meaningful field names.
- Never log secrets such as tokens, passwords, authorization headers, or sensitive personal data.
- Record enough context to investigate failures, but avoid logging the same error redundantly at multiple layers.

## Module design

- Organize modules by feature or responsibility.
- Do not embed database or external API implementation details directly in Discord event handlers.
- Keep external service access behind dedicated clients or adapters.
- Prefer one-way dependencies. Domain logic should not depend directly on a Discord SDK or HTTP client.
- Avoid abstracting tiny operations prematurely. Introduce abstractions when duplication or a clear change boundary justifies them.

## Comments and documentation

- Explain why something is done or document constraints; do not merely restate what the code does.
- Add rustdoc (`///`) to public APIs when useful.
- Where possible, include the completion condition or related issue in TODO comments.

## Quality checks

Run these commands before submitting changes:

```powershell
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-targets
```

If CI and local results differ, check for differences in the Rust toolchain and enabled features.
