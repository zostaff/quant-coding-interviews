use std::io::{self, Read};

fn solve(sides: f64, target: f64) -> f64 {
    (sides - (target - sides - 1.0).abs()) / (sides * sides)
}

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let mut values = input.split_whitespace().map(|x| x.parse::<f64>().unwrap());
    let sides = values.next().unwrap();
    let target = values.next().unwrap();
    println!("{}", solve(sides, target));
}
