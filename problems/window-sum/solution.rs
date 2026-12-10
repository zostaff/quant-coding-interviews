use std::io::{self, Read};
fn main() {
    let mut s = String::new();
    io::stdin().read_to_string(&mut s).unwrap();
    let mut it = s.split_whitespace();
    let n: usize = it.next().unwrap().parse().unwrap();
    let w: usize = it.next().unwrap().parse().unwrap();
    let a: Vec<i64> = it.map(|x| x.parse().unwrap()).collect();
    let mut cur: i64 = a[..w].iter().sum();
    let mut out = cur.to_string();
    for i in w..n {
        cur += a[i] - a[i - w];
        out.push(' ');
        out.push_str(&cur.to_string());
    }
    println!("{out}");
}
