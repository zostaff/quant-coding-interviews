use std::io::{self, Read};

fn solve(dividend: f64, divisor: f64) -> f64 {
    dividend / divisor
}

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let mut values = input.split_whitespace().map(|x| x.parse::<f64>().unwrap());
    let dividend = values.next().unwrap();
    let divisor = values.next().unwrap();
    println!("{}", solve(dividend, divisor));
}
