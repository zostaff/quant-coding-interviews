use std::collections::VecDeque;
use std::io::{self, Read};
fn main() {
    let mut buf = String::new();
    io::stdin().read_to_string(&mut buf).unwrap();
    let mut lines = buf.lines().filter(|l| !l.trim().is_empty());
    let n: usize = lines.next().unwrap().trim().parse().unwrap();
    let mut q: VecDeque<(i64, i64)> = VecDeque::new();
    for _ in 0..n {
        let p: Vec<&str> = lines.next().unwrap().split_whitespace().collect();
        if p[0] == "ADD" {
            q.push_back((p[1].parse().unwrap(), p[2].parse().unwrap()));
        } else if p[0] == "CXL" {
            let id: i64 = p[1].parse().unwrap();
            q.retain(|o| o.0 != id);
        } else {
            let mut qty: i64 = p[1].parse().unwrap();
            while qty > 0 && !q.is_empty() {
                let take = qty.min(q[0].1);
                q[0].1 -= take;
                qty -= take;
                if q[0].1 == 0 { q.pop_front(); }
            }
        }
    }
    if q.is_empty() { println!("EMPTY"); }
    else {
        for (id, qty) in q { println!("{id} {qty}"); }
    }
}
