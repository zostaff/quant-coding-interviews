use std::collections::VecDeque;
use std::io::{self, Read};
fn main() {
    let mut buf = String::new();
    io::stdin().read_to_string(&mut buf).unwrap();
    let mut it = buf.split_whitespace();
    let n: usize = it.next().unwrap().parse().unwrap();
    let w: usize = it.next().unwrap().parse().unwrap();
    let a: Vec<i64> = it.map(|x| x.parse().unwrap()).collect();
    let mut dq: VecDeque<usize> = VecDeque::new();
    let mut out = String::new();
    for i in 0..n {
        while dq.back().map(|&j| a[j] <= a[i]).unwrap_or(false) { dq.pop_back(); }
        dq.push_back(i);
        if *dq.front().unwrap() + w <= i { dq.pop_front(); }
        if i + 1 >= w {
            if !out.is_empty() { out.push(' '); }
            out.push_str(&a[*dq.front().unwrap()].to_string());
        }
    }
    println!("{out}");
}
