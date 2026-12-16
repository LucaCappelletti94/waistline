#[derive(
    waistline::Clone,
    waistline::PartialEq,
    waistline::PartialOrd,
    waistline::Ord,
    waistline::Debug,
)]
union Bits {
    signed: i32,
    unsigned: u32,
}

fn main() {}
