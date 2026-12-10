use std::io::{self, Read};
fn main() {
    let mut s = String::new();
    io::stdin().read_to_string(&mut s).unwrap();
    let mut it = s.split_whitespace();
    let n: usize = it.next().unwrap().parse().unwrap();
    let mut cheap: i64 = it.next().unwrap().parse().unwrap();
    let mut best: i64 = 0;
    for _ in 1..n {
        let x: i64 = it.next().unwrap().parse().unwrap();
        if x - cheap > best { best = x - cheap; }
        if x < cheap { cheap = x; }
    }
    println!("{best}");
}
