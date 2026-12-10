use std::io::{self, Read};

fn solve(left: f64, right: f64) -> f64 {
    left * right
}

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let mut values = input.split_whitespace().map(|x| x.parse::<f64>().unwrap());
    let left = values.next().unwrap();
    let right = values.next().unwrap();
    println!("{}", solve(left, right));
}
