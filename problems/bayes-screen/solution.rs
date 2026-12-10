use std::io::{self, Read};

fn solve(prior: f64, sensitivity: f64, false_positive: f64) -> f64 {
    prior * sensitivity / (prior * sensitivity + (1.0 - prior) * false_positive)
}

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let mut values = input.split_whitespace().map(|x| x.parse::<f64>().unwrap());
    let prior = values.next().unwrap();
    let sensitivity = values.next().unwrap();
    let false_positive = values.next().unwrap();
    println!("{}", solve(prior, sensitivity, false_positive));
}
