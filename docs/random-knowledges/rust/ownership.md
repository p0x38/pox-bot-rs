# 所有権と借用 (Ownership and Borrowing)

Rust の所有権は、値のメモリ上の扱いと解放タイミングをコンパイル時に管理する仕組みです。

## 1. 所有者

Rust の値には、基本的に所有者が 1 つあります。所有者がスコープを抜けると、その値は破棄されます。

```rust
fn main() {
    let message = String::from("hello");
    println!("{message}");
}
```

この例では `message` が `String` の所有者です。

## 2. Move

ヒープ領域を管理する値を別の変数へ代入すると、所有権が移動 (move) する場合があります。

```rust
let first = String::from("hello");
let second = first;

// first はもう使用できない。
// println!("{first}");

println!("{second}");
```

これは単純な値のコピーではありません。二重解放などを防ぐため、所有者が `second` に移っています。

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

    // 借用なので、呼び出し後も message を使える。
    println!("{message}");
}
```

文字列を読み取るだけなら、より汎用的な `&str` を引数にするのが一般的です。

```rust
fn print_message(message: &str) {
    println!("{message}");
}
```

これなら `String` と文字列リテラルの両方を受け取れます。

## 5. Mutable Borrow

値を書き換える必要がある場合は、可変参照 `&mut T` を使います。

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

同じ値に対して、同時に複数の可変参照を作ることはできません。また、可変参照と不変参照を同時に使うことにも制約があります。

## 6. ざっくり使い分け

| 書き方 | 意味 |
| --- | --- |
| `T` | 値の所有権を受け取る |
| `&T` | 読み取り専用で借用する |
| `&mut T` | 書き込み可能な状態で借用する |
| `T::clone()` | 値を複製する |

## 7. よくある判断

- 関数内で読むだけ: `&T`
- 関数内で変更する: `&mut T`
- 関数が値を保持・所有する: `T`
- 独立したコピーが必要: `clone()`

最初はコンパイラの借用エラーを「邪魔な制限」ではなく、「参照の有効期間や共有方法を見直すヒント」として読むと理解しやすくなります。
