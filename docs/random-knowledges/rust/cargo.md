# Cargo と Crate

Cargo は Rust のビルド・依存関係・テストを管理する標準ツールです。

## 用語

- **Cargo**: Rust のパッケージマネージャー兼ビルドツール。
- **Package**: `Cargo.toml` を持つプロジェクト単位。
- **Crate**: Rust のコンパイル単位。実行ファイルやライブラリの入口になる。
- **Module**: `mod` で定義する、コードを整理するための単位。
- **Registry**: Crate を公開・取得するためのレジストリ。一般的には crates.io を使う。

## よく使うコマンド

```powershell
# 新しいバイナリプロジェクトを作成
cargo new example

# ビルド
cargo build

# 最適化ビルド
cargo build --release

# 実行
cargo run

# テスト
cargo test

# 依存クレートを追加
cargo add serde --features derive

# 依存関係を更新
cargo update

# フォーマット
cargo fmt

# Clippy による静的解析
cargo clippy
```

## Cargo.toml

依存クレートは `Cargo.toml` の `[dependencies]` に記述します。

```toml
[dependencies]
serde = { version = "1", features = ["derive"] }
serde_json = "1"
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
```

- `version`: 依存するバージョン範囲。
- `features`: 必要な機能だけを有効にする設定。
- `[dev-dependencies]`: テストなど開発時だけ必要な依存関係。
- `[target.'cfg(...)'.dependencies]`: 特定のターゲットだけで必要な依存関係。

## Cargo.lock

`Cargo.lock` は実際に解決された依存関係のバージョンを記録します。

アプリケーションである pox-bot-rs では、再現可能なビルドのために `Cargo.lock` を Git 管理します。依存クレートを追加・更新した場合は、通常このファイルも更新されます。

## 依存クレートを追加するとき

1. そのクレートが本当に必要か確認する。
2. 標準ライブラリや既存の依存で解決できないか確認する。
3. 必要な feature だけを有効にする。
4. ライセンス、メンテナンス状況、MSRV、依存ツリーを確認する。
5. 追加後に `cargo check` とテストを実行する。

依存クレートは少ないほど常に良いわけではありませんが、目的の曖昧な依存を増やさないことが大切です。
