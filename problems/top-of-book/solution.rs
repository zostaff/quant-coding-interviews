use std::collections::BTreeMap;
use std::io::{self, Read};
fn main() {
    let mut buf = String::new();
    io::stdin().read_to_string(&mut buf).unwrap();
    let mut lines = buf.lines().filter(|l| !l.trim().is_empty());
    let n: usize = lines.next().unwrap().trim().parse().unwrap();
    let mut bids: BTreeMap<i64, i64> = BTreeMap::new();
    let mut asks: BTreeMap<i64, i64> = BTreeMap::new();
    let mut out = String::new();
    for _ in 0..n {
        let p: Vec<&str> = lines.next().unwrap().split_whitespace().collect();
        let px: i64 = p[1].parse().unwrap();
        let qty: i64 = p[2].parse().unwrap();
        let book = if p[0] == "B" { &mut bids } else { &mut asks };
        if qty == 0 { book.remove(&px); } else { book.insert(px, qty); }
        let b = bids.keys().next_back().copied().unwrap_or(0);
        let a = asks.keys().next().copied().unwrap_or(0);
        out.push_str(&format!("{b} {a}\n"));
    }
    print!("{out}");
}
