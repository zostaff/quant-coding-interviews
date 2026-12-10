use std::io::{self, Read};
fn main() {
    let mut buf = String::new();
    io::stdin().read_to_string(&mut buf).unwrap();
    let a: Vec<i64> = buf.split_whitespace().skip(1).map(|x| x.parse().unwrap()).collect();
    let mut s = 0i64;
    for i in 1..a.len() {
        if a[i] > a[i-1] { s += 1; }
        else if a[i] < a[i-1] { s -= 1; }
    }
    println!("{s}");
}
