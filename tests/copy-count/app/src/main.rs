use shapes::{CoreLarge, WaistlineLarge};

fn main() {
    let label = std::env::args().nth(1).unwrap_or_default();
    let core = CoreLarge::Leaf(label.clone());
    let waistline = WaistlineLarge::Leaf(label);
    let copies = [
        first::core_copy_unless_equal(&core, &CoreLarge::Empty).is_some(),
        second::core_copy_unless_equal(&CoreLarge::Empty, &core).is_some(),
        first::waistline_copy_unless_equal(&waistline, &WaistlineLarge::Empty).is_some(),
        second::waistline_copy_unless_equal(&WaistlineLarge::Empty, &waistline).is_some(),
    ];
    println!("{copies:?}");
}
