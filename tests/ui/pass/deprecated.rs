#![deny(deprecated)]

macro_rules! settings {
    ($($derive:tt)*) => {
        #[derive($($derive)*)]
        pub struct Settings {
            #[deprecated]
            pub timeout: u32,
            pub name: String,
        }
    };
}

settings!(
    waistline::Clone,
    waistline::PartialEq,
    Eq,
    waistline::PartialOrd,
    waistline::Ord,
    waistline::Debug
);

#[deprecated]
#[derive(
    waistline::Clone,
    waistline::PartialEq,
    Eq,
    waistline::PartialOrd,
    waistline::Ord,
    waistline::Debug,
)]
pub struct Legacy(pub String);

#[derive(
    waistline::Clone,
    waistline::PartialEq,
    Eq,
    waistline::PartialOrd,
    waistline::Ord,
    waistline::Debug,
)]
pub enum Versioned {
    Current(String),
    #[deprecated]
    Retired(String),
}

fn main() {}
