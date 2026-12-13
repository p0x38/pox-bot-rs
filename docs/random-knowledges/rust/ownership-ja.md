# 所有権と借用 (Ownership and Borrowing)

Rust の所有権システムは、値のメモリ上の扱いと解放タイミングをコンパイル時に管理します。

## 1. 所有者

値には基本的に所有者が 1 つあります。所有者がスコープを抜けると、その値は破棄されます。

```rust
fn main() {
    let message = String::from("hello");
    println!("{message}");
}
```

この例では `message` が `String` の所有者です。

## 2. Move

```rust
let first = String::from("hello");
let second = first;

// first はもう使用できない。
// println!("{first}");

println!("{second}");
```

`String` のような値では、代入によって所有権が移動 (move) します。これは単純なコピーではありません。所有者が `second` に移るため、二重解放を防げます。

## 3. Clone

独立した値が必要なら `clone()` を使えます。

```rust
let first = String::from("hello");
let second = first.clone();

println!("{first}");
println!("{second}");
```

`String::clone()` は文字列データも複製するため、必要な場合にだけ使います。

## 4. Borrow

所有権を移動せずに値を参照することを借用 (borrow) と呼びます。

```rust
fn print_message(message: &String) {
    println!("{message}");
}

fn main() {
    let message = String::from("hello");
    print_message(&message);
    println!("{message}");
}
```

借用なので、関数呼び出し後も元の `message` を使えます。文字列を読み取るだけなら、より汎用的な `&str` を引数にするのが一般的です。

```rust
fn print_message(message: &str) {
    println!("{message}");
}
```

これなら `String` と文字列リテラルの両方を受け取れます。

## 5. Mutable Borrow

値を書き換える場合は、可変参照 `&mut T` を使います。

```rust
fn append_world(message: &mut String) {
    message.push_str(" world");
}

fn main() {
    let mut message = String::from("hello");
    append_world(&mut message);
    println!("{message}");
}
```

同じ値に対して同時に複数の可変参照を作ることはできません。また、可変参照と不変参照を同時に使うことにも制約があります。

## 6. 使い分け

| 書き方 | 意味 |
| --- | --- |
| `T` | 値の所有権を受け取る |
| `&T` | 読み取り専用で借用する |
| `&mut T` | 書き込み可能な状態で借用する |
| `T::clone()` | 値を複製する |

- 関数内で読むだけ: `&T`
- 関数内で変更する: `&mut T`
- 関数が値を保持・所有する: `T`
- 独立したコピーが必要: `clone()`

借用エラーは、参照の有効期間や共有方法を見直すヒントとして読むと理解しやすくなります。
