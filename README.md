# array-first (Rust)

Get the first element or first n elements of a slice. Rust port of [js-array-first-clone](https://github.com/mattstrick/js-array-first-clone).

## Usage

```rust
use array_first::first;

let v = vec!["a", "b", "c", "d", "e", "f"];

first(&v);
// => Some("a")

first_n(&v, 1);
// => Some(vec!["a"])

first_n(&v, 3);
// => Some(vec!["a", "b", "c"])
```

## API

- **`first<T>(slice: &[T]) -> Option<&T>`** — Returns a reference to the first element.
- **`first_n<T: Clone>(slice: &[T], n: usize) -> Option<Vec<T>>`** — Returns the first n elements (n < 1 treated as 1).

## Running tests

```bash
cargo test
```

## License

MIT
