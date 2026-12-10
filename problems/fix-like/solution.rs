use std::collections::HashMap;
use std::io::{self, Read};
fn main() {
    let mut buf = String::new();
    io::stdin().read_to_string(&mut buf).unwrap();
    let mut lines = buf.lines();
    let n: usize = lines.next().unwrap().trim().parse().unwrap();
    let want = ["35", "55", "54", "38", "44"];
    let mut out = String::new();
    for _ in 0..n {
        let line = lines.next().unwrap_or("");
        let mut fields: HashMap<&str, &str> = HashMap::new();
        for part in line.split('|') {
            if let Some((k, v)) = part.split_once('=') { fields.insert(k, v); }
        }
        for (i, k) in want.iter().enumerate() {
            if i > 0 { out.push(' '); }
            out.push_str(fields.get(k).copied().unwrap_or("-"));
        }
        out.push('\n');
    }
    print!("{out}");
}
