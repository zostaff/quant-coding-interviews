use std::io::{self, Read};

fn solve(quantity: f64, price_change: f64) -> f64 {
    quantity * price_change
}

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let mut values = input.split_whitespace().map(|x| x.parse::<f64>().unwrap());
    let quantity = values.next().unwrap();
    let price_change = values.next().unwrap();
    println!("{}", solve(quantity, price_change));
}
