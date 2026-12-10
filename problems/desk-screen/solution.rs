use std::io::{self, Read};

fn main() {
    let mut s = String::new();
    io::stdin().read_to_string(&mut s).unwrap();
    let mut it = s.split_whitespace();
    let op = it.next().unwrap();
    let a: f64 = it.next().unwrap().parse().unwrap();
    let b: f64 = it.next().unwrap().parse().unwrap();
    let result = match op {
        "mul" => a * b,
        "percent" => a * b / 100.0,
        "frac" => 100.0 * a / b,
        "mid" => (a + b) / 2.0,
        "pnl" => a * b,
        "bps" => 10000.0 * b / a,
        "div" => a / b,
        _ => panic!("unknown operation"),
    };
    println!("{result}");
}
