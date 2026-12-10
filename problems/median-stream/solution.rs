use std::collections::BinaryHeap;
use std::cmp::Reverse;
use std::io::{self, Read};
fn main() {
    let mut buf = String::new();
    io::stdin().read_to_string(&mut buf).unwrap();
    let a: Vec<i64> = buf.split_whitespace().skip(1).map(|x| x.parse().unwrap()).collect();
    let mut lo: BinaryHeap<i64> = BinaryHeap::new();
    let mut hi: BinaryHeap<Reverse<i64>> = BinaryHeap::new();
    let mut out = String::new();
    for &x in &a {
        if lo.is_empty() || x <= *lo.peek().unwrap() { lo.push(x); }
        else { hi.push(Reverse(x)); }
        if lo.len() < hi.len() { lo.push(hi.pop().unwrap().0); }
        else if lo.len() > hi.len() + 1 { hi.push(Reverse(lo.pop().unwrap())); }
        if !out.is_empty() { out.push(' '); }
        out.push_str(&lo.peek().unwrap().to_string());
    }
    println!("{out}");
}
