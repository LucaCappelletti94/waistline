#[derive(
    waistline::Clone,
    waistline::PartialEq,
    waistline::PartialOrd,
    waistline::Ord,
    waistline::Debug,
)]
#[repr(C, packed(2))]
struct Header {
    tag: u8,
    name: String,
}

fn main() {}
