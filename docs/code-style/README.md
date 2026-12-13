# Code Style

このディレクトリには、pox-bot-rs の実装で守るコーディング規約をまとめます。

## 基本方針

- Rust 2024 Edition の標準的な書き方を優先する。
- Rust の所有権・借用・型システムを活用し、不要な clone や過剰な共有所有権を避ける。
- 型で表現できる制約は、実行時チェックや文字列による暗黙の規約より型で表現する。
- モジュールは責務ごとに分割し、Discord、HTTP API、永続化、ドメインロジックを密結合させない。
- 外部サービスや I/O は境界に寄せ、ドメインロジックをテストしやすくする。
- 依存クレートは必要になった時点で追加し、用途の重複するクレートを増やさない。

## 開発時の確認

変更を提出する前に、次のコマンドを実行します。

```powershell
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-targets
```

フォーマットを適用する場合:

```powershell
cargo fmt --all
```

## ドキュメント

- [Rust コーディング規約](./rust.md)
