//! Calls every derived method on both enums.

use core::cmp::Ordering;
use shapes::{CoreLarge, WaistlineLarge};

pub type Calls = (bool, Option<Ordering>, Ordering, usize);

pub fn core_calls(value: &CoreLarge, other: &CoreLarge) -> Calls {
    (
        value.clone() != *other,
        value.partial_cmp(other),
        value.cmp(other),
        format!("{value:?}").len(),
    )
}

pub fn waistline_calls(value: &WaistlineLarge, other: &WaistlineLarge) -> Calls {
    (
        value.clone() != *other,
        value.partial_cmp(other),
        value.cmp(other),
        format!("{value:?}").len(),
    )
}
