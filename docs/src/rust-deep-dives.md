# Rust Deep Dives

Here we explore the underlying Rust paradigms encountered during our implementation.

---

## 1. String Types: `String` vs `&str`

Rust handles strings differently than JavaScript or PHP because of its strict memory ownership rules.

* **`String` (Owned)**: 
  * A growable, heap-allocated string buffer. 
  * It owns its data. Creating or modifying it requires memory allocation, which is a system call.
  * *Example*: `format!("{}=", key)` returns a `String`.
* **`&str` (String Slice / Borrowed)**:
  * A lightweight pointer with a length pointing to some string data stored elsewhere.
  * It does not own the data—it is read-only.
  * Passing a `&str` to a function is extremely fast because there is no copying or allocation.
  * *Example*: `"Hello World"` is a `&str`.

---

## 2. String Reference and Coercion: `&format!("{}=", key)`

In `env.rs`, we encountered the syntax:
```rust
&format!("{}=", key)
```

1. **`format!`**: This is a compile-time code-generating macro (denoted by the exclamation mark `!`). It joins `key` and `=` and returns an owned **`String`** on the heap.
2. **`starts_with()`**: This string function expects a borrowed view **`&str`** as its argument.
3. **`&` (Ampersand)**: By prefixing the expression with `&`, we borrow the `String` as a reference. Rust automatically converts a reference to a string (`&String`) into a slice reference (`&str`). This is called **Deref Coercion**.
4. **Lifecycle**: As soon as `starts_with()` is done reading, the temporary string created by `format!` goes out of scope, and Rust immediately frees the heap memory. No garbage collector is needed.

---

## 3. Iterators and Closures: `iter().any(|key| ...)`

To check if a line is a duplicate, we used:
```rust
let is_duplicate = keys_to_remove
    .iter()
    .any(|key| trimmed.starts_with(&format!("{}=", key)));
```

* **`.iter()`**: Converts our fixed array into a sequence of items (an Iterator) so we can run functional methods on it.
* **`.any()`**: Iterates through the elements and returns `true` as soon as it finds one that matches the condition. It is lazy/short-circuiting—if it matches the first element, it won't check the rest.
* **`|key| ...`**: This is a closure (an anonymous lambda function). The pipes `| |` contain the parameters passed to the function.
  * *JavaScript equivalent*: `keysToRemove.some(key => ...)`
  * *PHP equivalent*: `array_any($keys_to_remove, fn($key) => ...)`
