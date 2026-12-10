use std::io::{self, Read};

fn solve(bid: f64, ask: f64, buy_mark: f64, sell_mark: f64) -> f64 {
    ((buy_mark - bid) + (ask - sell_mark)) / 3.0
}

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let mut values = input.split_whitespace().map(|x| x.parse::<f64>().unwrap());
    let bid = values.next().unwrap();
    let ask = values.next().unwrap();
    let buy_mark = values.next().unwrap();
    let sell_mark = values.next().unwrap();
    println!("{}", solve(bid, ask, buy_mark, sell_mark));
}
