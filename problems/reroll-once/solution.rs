use std::io::{self, Read};

fn solve(sides: f64) -> f64 {
    (1..=sides as usize).map(|k| (k as f64).max((sides + 1.0) / 2.0) / sides).sum()
}

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let mut values = input.split_whitespace().map(|x| x.parse::<f64>().unwrap());
    let sides = values.next().unwrap();
    println!("{}", solve(sides));
}
