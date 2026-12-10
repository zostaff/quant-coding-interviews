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
    let xs: Vec<i64> = buf.split_whitespace().map(|v| v.parse().unwrap()).collect();
    let t = xs[0];
    let n = xs[1];
    let q: i64 = xs[2..].iter().map(|x| x * x).sum();
    let rms = isqrt(q / n);
    println!("{}", if rms == 0 { 0 } else { (10000 * t) / rms });
}
