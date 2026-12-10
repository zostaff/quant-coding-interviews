use std::io::{self, Read};
fn main() {
    let mut buf = String::new();
    io::stdin().read_to_string(&mut buf).unwrap();
    let xs: Vec<i64> = buf.split_whitespace().map(|x| x.parse().unwrap()).collect();
    let n = xs[0] as usize;
    let sig = &xs[1..1+n];
    let ret = &xs[1+n..];
    let mut pnl = 0i64;
    for i in 0..n-1 { pnl += sig[i] * ret[i+1]; }
    println!("{pnl}");
}
