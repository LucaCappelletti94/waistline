# waistline

[![CI](https://github.com/LucaCappelletti94/waistline/actions/workflows/ci.yml/badge.svg)](https://github.com/LucaCappelletti94/waistline/actions/workflows/ci.yml)
[![Codecov](https://codecov.io/gh/LucaCappelletti94/waistline/graph/badge.svg)](https://codecov.io/gh/LucaCappelletti94/waistline)
[![crates.io](https://img.shields.io/crates/v/waistline.svg)](https://crates.io/crates/waistline)
[![docs.rs](https://docs.rs/waistline/badge.svg)](https://docs.rs/waistline)
[![MSRV](https://img.shields.io/badge/rustc-1.71+-blue.svg)](https://blog.rust-lang.org/2023/07/13/Rust-1.71.0.html)

`Clone`, `PartialEq`, `PartialOrd`, `Ord` and `Debug` derives that generate the impls of core's derives without `#[inline]`.

Core marks every derived method `#[inline]`, so each crate calling `clone` or `eq` on a large type compiles and links its own copy of the body. Derived with `waistline`, a non-generic type's body is compiled once, in the crate defining it, while a generic type's body is still compiled in each crate that instantiates it. Switching a type is an edit of its derive list.

```rust
#[derive(
    waistline::Clone,
    waistline::PartialEq,
    Eq,
    waistline::PartialOrd,
    waistline::Ord,
    waistline::Debug,
    Hash,
)]
pub enum Expr {
    Identifier(String),
    Call { function: String, arguments: Vec<Expr> },
}

let call = Expr::Call { function: "f".into(), arguments: vec![Expr::Identifier("x".into())] };
assert_eq!(call.clone(), call);
assert!(Expr::Identifier("x".into()) < call);
assert_eq!(format!("{call:?}"), r#"Call { function: "f", arguments: [Identifier("x")] }"#);
```

Keep core's derives for `Eq`, `Hash` and `Default`, and for `Copy` types and fieldless enums, whose small bodies gain from inlining.

## Differences from core

The output of `{:?}` and `{:#?}`, the ordering of variants and the bounds on generic parameters are those of core.

- Unions and `#[repr(packed)]` types are rejected.
- A field read only by `waistline::Clone` or `waistline::Debug` may escape the `dead_code` lint, which ignores the field reads of core's derives.
- `waistline::PartialEq` does not implement `StructuralPartialEq`, so a constant of the type cannot be a match pattern.

```rust,compile_fail
#[derive(waistline::PartialEq, Eq)]
pub struct Name(&'static str);

const ADMIN: Name = Name("admin");

fn is_admin(name: &Name) -> bool {
    matches!(name, &ADMIN)
}
```
