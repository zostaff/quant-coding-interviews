use std::collections::HashMap;
use std::io::{self, Read};
fn main() {
    let mut buf = String::new();
    io::stdin().read_to_string(&mut buf).unwrap();
    let xs: Vec<i64> = buf.split_whitespace().map(|x| x.parse().unwrap()).collect();
    let n = xs[0] as usize;
    let target = xs[1];
    let a = &xs[2..];
    let mut seen: HashMap<i64, usize> = HashMap::new();
    for j in 0..n {
        let need = target - a[j];
        if let Some(&i) = seen.get(&need) {
            println!("{i} {j}");
            return;
        }
        seen.entry(a[j]).or_insert(j);
    }
    println!("-1 -1");
}
