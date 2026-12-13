# Ownership and Borrowing

Rust's ownership system manages how values are stored and when they are dropped at compile time.

## 1. Owners

A value generally has one owner. When that owner goes out of scope, the value is dropped.

```rust
fn main() {
    let message = String::from("hello");
    println!("{message}");
}
```

Here, `message` owns the `String`.

## 2. Move

```rust
let first = String::from("hello");
let second = first;

// first can no longer be used.
// println!("{first}");

println!("{second}");
```

For values such as `String`, assignment can move ownership instead of copying the value. Ownership now belongs to `second`, preventing both variables from freeing the same allocation.

## 3. Clone

Use `clone()` when you need an independent copy.

```rust
let first = String::from("hello");
let second = first.clone();

println!("{first}");
println!("{second}");
```

`String::clone()` duplicates the string data, so use it only when that copy is needed.

## 4. Borrowing

Borrowing lets you access a value without taking ownership.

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

Because the function only borrows the value, the original `message` remains usable after the call. For read-only string parameters, `&str` is usually more flexible.

```rust
fn print_message(message: &str) {
    println!("{message}");
}
```

This accepts both `String` values and string literals.

## 5. Mutable borrowing

Use a mutable reference, `&mut T`, when a function needs to modify a value.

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

You cannot have multiple simultaneous mutable references to the same value. There are also restrictions on using mutable and immutable references at the same time.

## 6. Choosing a form

| Syntax | Meaning |
| --- | --- |
| `T` | Take ownership of a value |
| `&T` | Borrow a value immutably |
| `&mut T` | Borrow a value mutably |
| `T::clone()` | Duplicate a value |

- Read only: `&T`
- Modify the value: `&mut T`
- Store or own the value: `T`
- Need an independent copy: `clone()`

Treat borrow-checker errors as hints to reconsider reference lifetimes and sharing, rather than as arbitrary restrictions.
