use std::io::{self, Read};

fn solve(count: f64) -> f64 {
    (count - 1.0) / count
}

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let mut values = input.split_whitespace().map(|x| x.parse::<f64>().unwrap());
    let count = values.next().unwrap();
    println!("{}", solve(count));
}
