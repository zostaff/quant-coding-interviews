use std::io::{self, Read};
fn main() {
    let mut buf = String::new();
    io::stdin().read_to_string(&mut buf).unwrap();
    let xs: Vec<i64> = buf.split_whitespace().map(|x| x.parse().unwrap()).collect();
    let k = xs[0] as usize;
    let mut s = 0i64;
    for i in 0..k { s += xs[1+i] * xs[1+k+i]; }
    println!("{s}");
}
