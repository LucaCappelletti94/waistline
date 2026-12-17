pub struct NoTraits;

#[derive(
    waistline::Clone,
    waistline::PartialEq,
    waistline::PartialOrd,
    waistline::Debug,
)]
pub struct Holder {
    pub name: String,
    pub inner: NoTraits,
}

fn main() {}
