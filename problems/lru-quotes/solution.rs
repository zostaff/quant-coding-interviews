use std::collections::HashMap;
use std::io::{self, Read};
fn main() {
    let mut buf = String::new();
    io::stdin().read_to_string(&mut buf).unwrap();
    let mut lines = buf.lines().filter(|l| !l.trim().is_empty());
    let head: Vec<usize> = lines.next().unwrap().split_whitespace().map(|x| x.parse().unwrap()).collect();
    let cap = head[0];
    let n = head[1];
    let mut keys: Vec<i64> = Vec::new();
    let mut vals: HashMap<i64, i64> = HashMap::new();
    let mut out = String::new();
    for _ in 0..n {
        let p: Vec<String> = lines.next().unwrap().split_whitespace().map(|s| s.to_string()).collect();
        if p[0] == "PUT" {
            let k: i64 = p[1].parse().unwrap();
            let v: i64 = p[2].parse().unwrap();
            if let Some(i) = keys.iter().position(|&x| x == k) { keys.remove(i); }
            else if keys.len() == cap { let old = keys.remove(0); vals.remove(&old); }
            keys.push(k);
            vals.insert(k, v);
        } else {
            let k: i64 = p[1].parse().unwrap();
            if let Some(&v) = vals.get(&k) {
                if let Some(i) = keys.iter().position(|&x| x == k) { keys.remove(i); }
                keys.push(k);
                out.push_str(&format!("{v}\n"));
            } else {
                out.push_str("-1\n");
            }
        }
    }
    print!("{out}");
}
