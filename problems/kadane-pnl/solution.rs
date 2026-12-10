use std::io::{self, Read};
fn main() {
    let mut buf = String::new();
    io::stdin().read_to_string(&mut buf).unwrap();
    let a: Vec<i64> = buf.split_whitespace().skip(1).map(|x| x.parse().unwrap()).collect();
    let mut best = a[0];
    let mut cur = a[0];
    for &x in a.iter().skip(1) {
        cur = if cur + x < x { x } else { cur + x };
        if cur > best { best = cur; }
    }
    println!("{best}");
}
