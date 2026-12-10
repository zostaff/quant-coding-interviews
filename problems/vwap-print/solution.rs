use std::io::{self, Read};
fn main() {
    let mut s = String::new();
    io::stdin().read_to_string(&mut s).unwrap();
    let mut it = s.split_whitespace();
    let n: usize = it.next().unwrap().parse().unwrap();
    let mut notional: i64 = 0;
    let mut size: i64 = 0;
    for _ in 0..n {
        let px: i64 = it.next().unwrap().parse().unwrap();
        let qty: i64 = it.next().unwrap().parse().unwrap();
        notional += px * qty;
        size += qty;
    }
    println!("{}", notional / size);
}
