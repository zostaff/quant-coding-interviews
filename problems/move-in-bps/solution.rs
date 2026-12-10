use std::io::{self, Read};

fn solve(price: f64, change: f64) -> f64 {
    10000.0 * change / price
}

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let mut values = input.split_whitespace().map(|x| x.parse::<f64>().unwrap());
    let price = values.next().unwrap();
    let change = values.next().unwrap();
    println!("{}", solve(price, change));
}
