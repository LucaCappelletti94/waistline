//! A macro from another crate whose enum names its discriminants through `$crate`.

pub const BASE: u8 = 4;

#[macro_export]
macro_rules! ranked {
    ($name:ident, $($derive:tt)*) => {
        #[derive($($derive)*)]
        #[repr(u8)]
        pub enum $name {
            High(u8) = $crate::BASE + 1,
            Low(u8) = $crate::BASE,
        }
    };
}
