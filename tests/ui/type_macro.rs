macro_rules! item {
    ($family:ident) => { $family::Item };
}

pub trait Family {
    type Item;
}

#[derive(waistline::Clone)]
struct Holder<F: Family> {
    item: item!(F),
}

fn main() {}
