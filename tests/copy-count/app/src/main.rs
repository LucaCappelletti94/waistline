use shapes::{CoreLarge, WaistlineLarge};

fn main() {
    let label = std::env::args().nth(1).unwrap_or_default();
    let core = CoreLarge::Leaf(label.clone());
    let waistline = WaistlineLarge::Leaf(label);
    println!("{:?}", first::core_calls(&core, &CoreLarge::Empty));
    println!("{:?}", second::core_calls(&CoreLarge::Empty, &core));
    println!("{:?}", first::waistline_calls(&waistline, &WaistlineLarge::Empty));
    println!("{:?}", second::waistline_calls(&WaistlineLarge::Empty, &waistline));
}
