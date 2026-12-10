use std::io::{self, Read};
fn isqrt(n: i64) -> i64 {
    if n <= 0 { return 0; }
    let mut x = (n as f64).sqrt() as i64;
    if x < 0 { x = 0; }
    while x + 1 > 0 && x + 1 <= n / (x + 1) { x += 1; }
    while x > 0 && x > n / x { x -= 1; }
    x
}
fn main() {
    let mut buf = String::new();
    io::stdin().read_to_string(&mut buf).unwrap();
    let xs: Vec<i64> = buf.split_whitespace().map(|v| v.parse().unwrap()).collect();
    let n = xs[0] as usize;
    let x = &xs[1..1+n];
    let y = &xs[1+n..];
    let mut sx = 0i64; let mut sy = 0i64; let mut qx = 0i64; let mut qy = 0i64; let mut xy = 0i64;
    for i in 0..n {
        sx += x[i]; sy += y[i];
        qx += x[i]*x[i]; qy += y[i]*y[i];
        xy += x[i]*y[i];
    }
    let nn = n as i64;
    let vx = nn * qx - sx * sx;
    let vy = nn * qy - sy * sy;
    let num = nn * xy - sx * sy;
    if vx <= 0 || vy <= 0 { println!("0"); }
    else { println!("{}", (1000 * num) / isqrt(vx * vy)); }
}
