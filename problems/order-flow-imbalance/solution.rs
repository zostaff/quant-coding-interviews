use std::io::{self, Read};
fn main() {
    let mut buf = String::new();
    io::stdin().read_to_string(&mut buf).unwrap();
    let xs: Vec<i64> = buf.split_whitespace().map(|x| x.parse().unwrap()).collect();
    let n = xs[0] as usize;
    let mut b = 0i64;
    let mut s = 0i64;
    for i in 0..n {
        let sign = xs[1+2*i];
        let qty = xs[2+2*i];
        if sign > 0 { b += qty; } else { s += qty; }
    }
    let net = b - s;
    let gross = b + s;
    let imb = if gross == 0 { 0 } else { (10000 * net) / gross };
    println!("{net} {imb}");
}
