use std::io::{self, Read};
fn main() {
    let mut s = String::new();
    io::stdin().read_to_string(&mut s).unwrap();
    let mut it = s.split_whitespace();
    let n: usize = it.next().unwrap().parse().unwrap();
    let mut peak: i64 = 0;
    let mut best: i64 = 0;
    for i in 0..n {
        let x: i64 = it.next().unwrap().parse().unwrap();
        if i == 0 || x > peak { peak = x; }
        if peak - x > best { best = peak - x; }
    }
    println!("{best}");
}
