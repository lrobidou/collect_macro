# What
Procedural macro that allows you to call const generic functions in a loop.

# How
Say you have a function `f` that takes a const generic `N` and two aguments `k` and `m`.

Instead of writing:
```rust
let arr = [
    f::<1>(k, m),
    f::<2>(k, m),
    f::<3>(k, m),
    f::<4>(k, m),
    f::<5>(k, m),

];
```
Write:
```rust
let arr = collect_macro::collect!((16, f, k, m));
```
