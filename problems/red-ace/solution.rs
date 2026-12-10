use std::io::{self, Read};

fn solve(aces: f64, red_cards: f64) -> f64 {
    aces / red_cards
}

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let mut values = input.split_whitespace().map(|x| x.parse::<f64>().unwrap());
    let aces = values.next().unwrap();
    let red_cards = values.next().unwrap();
    println!("{}", solve(aces, red_cards));
}
