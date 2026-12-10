use std::io::{self, Read};
fn main() {
    let mut s = String::new();
    io::stdin().read_to_string(&mut s).unwrap();
    let mut it = s.split_whitespace();
    let p: i64 = it.next().unwrap().parse().unwrap();
    let b: i64 = it.next().unwrap().parse().unwrap();
    let mut f = p - (10000 - p) * 10000 / b;
    if f < 0 { f = 0; }
    if f > 10000 { f = 10000; }
    println!("{f}");
}
