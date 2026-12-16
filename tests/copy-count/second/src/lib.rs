//! Calls `clone` and `eq` on both enums.

use shapes::{CoreLarge, WaistlineLarge};

pub fn core_copy_unless_equal(value: &CoreLarge, other: &CoreLarge) -> Option<CoreLarge> {
    (value != other).then(|| value.clone())
}

pub fn waistline_copy_unless_equal(
    value: &WaistlineLarge,
    other: &WaistlineLarge,
) -> Option<WaistlineLarge> {
    (value != other).then(|| value.clone())
}
