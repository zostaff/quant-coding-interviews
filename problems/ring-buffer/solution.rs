use std::io::{self, Read};
fn main() {
    let mut text = String::new();
    io::stdin().read_to_string(&mut text).unwrap();
    let mut lines = text.lines().filter(|l| !l.trim().is_empty());
    let headl: Vec<usize> = lines.next().unwrap().split_whitespace().map(|x| x.parse().unwrap()).collect();
    let cap = headl[0];
    let n = headl[1];
    let mut buf = vec![0i64; cap];
    let mut head = 0usize;
    let mut tail = 0usize;
    let mut size = 0usize;
    let mut out = String::new();
    for _ in 0..n {
        let p: Vec<String> = lines.next().unwrap().split_whitespace().map(|s| s.to_string()).collect();
        if p[0] == "PUSH" {
            if size == cap { out.push_str("FULL\n"); }
            else {
                buf[tail] = p[1].parse().unwrap();
                tail = (tail + 1) % cap;
                size += 1;
                out.push_str("OK\n");
            }
        } else if size == 0 { out.push_str("EMPTY\n"); }
        else {
            out.push_str(&format!("{}\n", buf[head]));
            head = (head + 1) % cap;
            size -= 1;
        }
    }
    print!("{out}");
}
