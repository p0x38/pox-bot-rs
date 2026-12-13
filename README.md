# pox-bot-rs

A Rust implementation of [pox-bot] by [p0x38]; a stupid Discord bot made for entertainment purposes.

## Notice

The project partially, and practically **uses** AI, so **do NOT scrape the project to train some model**.

## Installation

Install the Rust toolchain, then clone this repository:

```powershell
git clone https://github.com/p0x38/pox-bot-rs.git
cd pox-bot-rs
```

## Configuration

Copy `.env.example` to `.env` and set your Discord bot token:

```dotenv
DISCORD_TOKEN=your-discord-bot-token
RUST_LOG=info
```

Keep `.env` private. It is ignored by Git.

## Usage

Show available commands:

```powershell
cargo run -- --help
```

Validate the environment configuration:

```powershell
cargo run -- config check
```

Start the bot process:

```powershell
cargo run -- bot
```

The CLI and configuration loader are in place. Discord Gateway integration is not implemented yet, so the `bot` command currently exits with an explanatory error.

## FAQ (no one asked btw)

### Q. Why Rust this time?

A. **Only because I get bored easily.**

I also wanna learn Rust, but the learning cost is so fricking high.

## Copyright

I do not own the images and contents in `src/assets`; their copyrights belong to their original creators or subjects.

You do not have to attribute the copyright for the project.

## Contributing

Not available yet; maybe it will happen.

[pox-bot]: https://github.com/p0x38/pox-bot
[p0x38]: https://github.com/p0x38
