use std::collections::{BTreeMap, HashMap, VecDeque};
use std::io::{self, Read};
fn rest(book: &mut BTreeMap<i64, VecDeque<(i64, i64)>>, loc: &mut HashMap<i64, (char, i64)>, side: char, id: i64, px: i64, qty: i64) {
    if qty <= 0 { return; }
    book.entry(px).or_insert_with(VecDeque::new).push_back((id, qty));
    loc.insert(id, (side, px));
}
fn main() {
    let mut buf = String::new();
    io::stdin().read_to_string(&mut buf).unwrap();
    let mut lines = buf.lines().filter(|l| !l.trim().is_empty());
    let n: usize = lines.next().unwrap().trim().parse().unwrap();
    let mut bids: BTreeMap<i64, VecDeque<(i64, i64)>> = BTreeMap::new();
    let mut asks: BTreeMap<i64, VecDeque<(i64, i64)>> = BTreeMap::new();
    let mut loc: HashMap<i64, (char, i64)> = HashMap::new();
    let mut trades: Vec<(i64, i64)> = Vec::new();
    for _ in 0..n {
        let line = lines.next().unwrap();
        let p: Vec<&str> = line.split_whitespace().collect();
        if p[0] == "ADD" {
            let id: i64 = p[1].parse().unwrap();
            let side = p[2];
            let px: i64 = p[3].parse().unwrap();
            let mut qty: i64 = p[4].parse().unwrap();
            if side == "B" {
                while qty > 0 {
                    let ap = match asks.keys().next().copied() { Some(v) if v <= px => v, _ => break };
                    let level = asks.get_mut(&ap).unwrap();
                    while qty > 0 && !level.is_empty() {
                        let take = qty.min(level[0].1);
                        level[0].1 -= take;
                        qty -= take;
                        trades.push((take, ap));
                        if level[0].1 == 0 {
                            let gone = level.pop_front().unwrap();
                            loc.remove(&gone.0);
                        }
                    }
                    if level.is_empty() { asks.remove(&ap); }
                }
                rest(&mut bids, &mut loc, 'B', id, px, qty);
            } else {
                while qty > 0 {
                    let bp = match bids.keys().next_back().copied() { Some(v) if v >= px => v, _ => break };
                    let level = bids.get_mut(&bp).unwrap();
                    while qty > 0 && !level.is_empty() {
                        let take = qty.min(level[0].1);
                        level[0].1 -= take;
                        qty -= take;
                        trades.push((take, bp));
                        if level[0].1 == 0 {
                            let gone = level.pop_front().unwrap();
                            loc.remove(&gone.0);
                        }
                    }
                    if level.is_empty() { bids.remove(&bp); }
                }
                rest(&mut asks, &mut loc, 'S', id, px, qty);
            }
        } else {
            let id: i64 = p[1].parse().unwrap();
            if let Some((side, px)) = loc.remove(&id) {
                let book = if side == 'B' { &mut bids } else { &mut asks };
                if let Some(level) = book.get_mut(&px) {
                    level.retain(|o| o.0 != id);
                    if level.is_empty() { book.remove(&px); }
                }
            }
        }
    }
    let mut out = String::new();
    for (q, px) in trades {
        out.push_str(&format!("{q} {px}\n"));
    }
    if let Some((&px, level)) = bids.iter().next_back() {
        let q: i64 = level.iter().map(|o| o.1).sum();
        out.push_str(&format!("BID {px} {q}\n"));
    } else {
        out.push_str("BID 0 0\n");
    }
    if let Some((&px, level)) = asks.iter().next() {
        let q: i64 = level.iter().map(|o| o.1).sum();
        out.push_str(&format!("ASK {px} {q}\n"));
    } else {
        out.push_str("ASK 0 0\n");
    }
    print!("{out}");
}
