use std::io::{self, Read};

fn solve(bid: f64) -> f64 {
    (1.0 + bid) / 2.0 - bid
}

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let mut values = input.split_whitespace().map(|x| x.parse::<f64>().unwrap());
    let bid = values.next().unwrap();
    println!("{}", solve(bid));
}
