#![deny(dead_code)]

#[derive(waistline::Clone, waistline::Debug)]
struct Config {
    name: String,
}

fn main() {
    println!("{:?}", Config { name: String::new() }.clone());
}
