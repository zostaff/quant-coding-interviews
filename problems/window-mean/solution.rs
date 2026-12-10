use std::io::{self, Read};
fn main() {
    let mut s = String::new();
    io::stdin().read_to_string(&mut s).unwrap();
    let mut it = s.split_whitespace();
    let n: usize = it.next().unwrap().parse().unwrap();
    let w: i64 = it.next().unwrap().parse().unwrap();
    let a: Vec<i64> = it.map(|x| x.parse().unwrap()).collect();
    let mut cur: i64 = a[..w as usize].iter().sum();
    let mut out = (cur / w).to_string();
    for i in (w as usize)..n {
        cur += a[i] - a[i - w as usize];
        out.push(' ');
        out.push_str(&(cur / w).to_string());
    }
    println!("{out}");
}
