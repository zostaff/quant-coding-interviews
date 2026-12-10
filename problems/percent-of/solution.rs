use std::io::{self, Read};

fn solve(percent: f64, amount: f64) -> f64 {
    percent * amount / 100.0
}

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let mut values = input.split_whitespace().map(|x| x.parse::<f64>().unwrap());
    let percent = values.next().unwrap();
    let amount = values.next().unwrap();
    println!("{}", solve(percent, amount));
}
