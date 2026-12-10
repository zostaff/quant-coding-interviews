use std::io::{self, Read};
fn isqrt(n: i64) -> i64 {
    if n <= 0 { return 0; }
    let mut x = (n as f64).sqrt() as i64;
    if x < 0 { x = 0; }
    while x + 1 > 0 && x + 1 <= n / (x + 1) { x += 1; }
    while x > 0 && x > n / x { x -= 1; }
    x
}
fn main() {
    let mut buf = String::new();
    io::stdin().read_to_string(&mut buf).unwrap();
    let a: Vec<i64> = buf.split_whitespace().skip(1).map(|x| x.parse().unwrap()).collect();
    let n = a.len() as i64;
    let s: i64 = a.iter().sum();
    let q: i64 = a.iter().map(|x| x * x).sum();
    let num = n * q - s * s;
    if num <= 0 { println!("0"); }
    else { println!("{}", (1000 * s) / isqrt(num)); }
}
