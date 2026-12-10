use std::io::{self, Read};

fn solve(start: f64, cap: f64) -> f64 {
    (cap - start) / cap
}

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let mut values = input.split_whitespace().map(|x| x.parse::<f64>().unwrap());
    let start = values.next().unwrap();
    let cap = values.next().unwrap();
    println!("{}", solve(start, cap));
}
