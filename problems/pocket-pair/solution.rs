use std::io::{self, Read};

fn solve(ranks: f64, suits: f64) -> f64 {
    (suits - 1.0) / (ranks * suits - 1.0)
}

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let mut values = input.split_whitespace().map(|x| x.parse::<f64>().unwrap());
    let ranks = values.next().unwrap();
    let suits = values.next().unwrap();
    println!("{}", solve(ranks, suits));
}
