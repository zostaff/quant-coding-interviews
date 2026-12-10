use std::io::{self, Read};
fn main() {
    let mut buf = String::new();
    io::stdin().read_to_string(&mut buf).unwrap();
    let mut it = buf.split_whitespace();
    let n: usize = it.next().unwrap().parse().unwrap();
    let w: i64 = it.next().unwrap().parse().unwrap();
    let a: Vec<i64> = it.map(|x| x.parse().unwrap()).collect();
    let mut s: i64 = 0;
    let mut q: i64 = 0;
    for i in 0..(w as usize) { s += a[i]; q += a[i] * a[i]; }
    let mut out = (w * q - s * s).to_string();
    for i in (w as usize)..n {
        s += a[i] - a[i - w as usize];
        q += a[i] * a[i] - a[i - w as usize] * a[i - w as usize];
        out.push(' ');
        out.push_str(&(w * q - s * s).to_string());
    }
    println!("{out}");
}
