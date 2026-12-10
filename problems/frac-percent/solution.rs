use std::io::{self, Read};

fn solve(numerator: f64, denominator: f64) -> f64 {
    100.0 * numerator / denominator
}

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let mut values = input.split_whitespace().map(|x| x.parse::<f64>().unwrap());
    let numerator = values.next().unwrap();
    let denominator = values.next().unwrap();
    println!("{}", solve(numerator, denominator));
}
