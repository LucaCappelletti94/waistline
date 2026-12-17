#![doc = include_str!("../README.md")]

mod bounds;
mod expand;

use expand::Derive;
use proc_macro::TokenStream;
use syn::{parse_macro_input, DeriveInput};

/// Derives `Clone` with core's semantics, without `#[inline]`.
#[proc_macro_derive(Clone)]
pub fn derive_clone(input: TokenStream) -> TokenStream {
    expand(input, Derive::Clone)
}

/// Derives `PartialEq` with core's semantics, without `#[inline]`.
#[proc_macro_derive(PartialEq)]
pub fn derive_partial_eq(input: TokenStream) -> TokenStream {
    expand(input, Derive::PartialEq)
}

/// Derives `PartialOrd` with core's semantics, without `#[inline]`.
#[proc_macro_derive(PartialOrd)]
pub fn derive_partial_ord(input: TokenStream) -> TokenStream {
    expand(input, Derive::PartialOrd)
}

/// Derives `Ord` with core's semantics, without `#[inline]`.
#[proc_macro_derive(Ord)]
pub fn derive_ord(input: TokenStream) -> TokenStream {
    expand(input, Derive::Ord)
}

/// Derives `Debug` with core's output, without `#[inline]`.
#[proc_macro_derive(Debug)]
pub fn derive_debug(input: TokenStream) -> TokenStream {
    expand(input, Derive::Debug)
}

fn expand(input: TokenStream, derive: Derive) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    derive
        .expand(&input)
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}
