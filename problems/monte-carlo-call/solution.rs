use std::io::{self, Read};
fn main() {
    let mut buf = String::new();
    io::stdin().read_to_string(&mut buf).unwrap();
    let xs: Vec<i64> = buf.split_whitespace().map(|x| x.parse().unwrap()).collect();
    let (seed, n, steps, s, k) = (xs[0], xs[1], xs[2], xs[3], xs[4]);
    let mut state = (seed as u64) & 0x7fffffff;
    let mut total = 0i64;
    for _ in 0..n {
        let mut spot = s;
        for _ in 0..steps {
            state = (1664525u64 * state + 1013904223u64) & 0x7fffffff;
            spot += (state % 3) as i64 - 1;
        }
        if spot > k { total += spot - k; }
    }
    println!("{}", total / n);
}
