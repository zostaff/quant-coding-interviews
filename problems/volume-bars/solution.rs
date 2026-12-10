use std::io::{self, Read};
fn main() {
    let mut buf = String::new();
    io::stdin().read_to_string(&mut buf).unwrap();
    let xs: Vec<i64> = buf.split_whitespace().map(|v| v.parse().unwrap()).collect();
    let thr = xs[0];
    let mut acc = 0i64;
    let mut cnt = 0i64;
    let mut out = String::new();
    for &q in xs[2..].iter() {
        acc += q; cnt += 1;
        if acc >= thr {
            if !out.is_empty() { out.push(' '); }
            out.push_str(&cnt.to_string());
            acc = 0; cnt = 0;
        }
    }
    println!("{out}");
}
