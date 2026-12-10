use std::io::{self, Read};
fn main() {
    let mut buf = String::new();
    io::stdin().read_to_string(&mut buf).unwrap();
    let xs: Vec<i64> = buf.split_whitespace().map(|x| x.parse().unwrap()).collect();
    let (s, kstrike, n, u, d, p) = (xs[0], xs[1], xs[2], xs[3], xs[4], xs[5]);
    let mut den = 1i64;
    for _ in 0..n { den *= 10; }
    let mut num = 0i64;
    for k in 0..=n {
        let mut c = 1i64;
        for i in 0..k { c = c * (n - i) / (i + 1); }
        let mut w = c;
        for _ in 0..k { w *= p; }
        for _ in 0..(n - k) { w *= 10 - p; }
        let spot = s + k * u - (n - k) * d;
        let payoff = if spot > kstrike { spot - kstrike } else { 0 };
        num += payoff * w;
    }
    println!("{}", (num + den / 2) / den);
}
