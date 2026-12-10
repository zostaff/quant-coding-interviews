use std::io::{self, Read};

fn solve(p: f64, rolls: f64) -> f64 {
    1.0 - (1.0 - p).powf(rolls)
}

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let mut values = input.split_whitespace().map(|x| x.parse::<f64>().unwrap());
    let p = values.next().unwrap();
    let rolls = values.next().unwrap();
    println!("{}", solve(p, rolls));
}
