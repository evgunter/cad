//! `Pairs` against the order in the material, each pair said as its reader
//! says it: two that touch by the material, any two others by directions.
#![allow(dead_code)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NonzeroSign { Positive, Negative }
impl NonzeroSign { pub fn flip(self) -> Self { match self { Self::Positive => Self::Negative, Self::Negative => Self::Positive } } }
mod ray_order;
use NonzeroSign::{Negative, Positive};
use ray_order::{Leave, Pairs};
use std::collections::BTreeMap;

struct Rng(u64);
impl Rng {
    fn f(&mut self) -> f64 { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; (self.0 >> 11) as f64 / (1u64 << 53) as f64 }
    fn of(&mut self, n: usize) -> usize { (self.f() * n as f64) as usize }
    fn pm(&mut self) -> f64 { 2.0 * self.f() - 1.0 }
}
fn wrap(d: f64) -> f64 { (d + 180.0).rem_euclid(360.0) - 180.0 }

/// Rays by cluster: `at` the direction in degrees, `slot` the cyclic place in
/// the material, two at one slot with nothing between them.
struct Pose { at: Vec<f64>, cluster: Vec<usize>, slot: Vec<usize>, slots: usize }

fn pose(rng: &mut Rng, n: usize, spread: f64) -> Option<Pose> {
    let k = 1 + rng.of(n);
    let mut mid = vec![360.0 * rng.f()];
    while mid.len() < k {
        let by = [60.0, 120.0, 180.0, 150.0, 30.0, 360.0 * rng.f()][rng.of(6)];
        let from = mid[rng.of(mid.len())];
        mid.push((from + if rng.f() < 0.5 { by } else { -by } + rng.pm() * spread.max(3.0)).rem_euclid(360.0));
    }
    let cluster: Vec<usize> = (0..n).map(|i| if i < k { i } else { rng.of(k) }).collect();
    let mut perm: Vec<usize> = (0..n).collect();
    for i in (1..n).rev() { perm.swap(i, rng.of(i + 1)); }
    let cluster: Vec<usize> = perm.iter().map(|&i| cluster[i]).collect();
    let at: Vec<f64> = cluster.iter().map(|&c| (mid[c] + 0.5 * spread * rng.pm()).rem_euclid(360.0)).collect();
    // A ray stands outside the directions of every cluster not its own.
    let mut order: Vec<usize> = (0..k).collect();
    order.sort_by(|&a, &b| mid[a].total_cmp(&mid[b]));
    for i in 0..n { for j in 0..n { if cluster[i] != cluster[j] {
        let (d, m) = (wrap(at[j] - at[i]), wrap(mid[cluster[j]] - mid[cluster[i]]));
        if d.abs() < 0.2 || d.signum() != m.signum() && m.abs() < 120.0 { return None }
    } } }
    let mut slot = vec![0; n];
    let mut next = 0;
    for &c in &order {
        let mut mine: Vec<usize> = (0..n).filter(|&i| cluster[i] == c).collect();
        for i in (1..mine.len()).rev() { let j = rng.of(i + 1); mine.swap(i, j); }
        for (nth, &i) in mine.iter().enumerate() {
            if nth > 0 && rng.f() < 0.25 { next -= 1; }
            slot[i] = next;
            next += 1;
        }
    }
    Some(Pose { at, cluster, slot, slots: next })
}

fn claim(p: &Pose, rng: &mut Rng, i: usize, j: usize, boxed: bool) -> Leave {
    let way = |positive: bool| if positive { Positive } else { Negative };
    let unread = boxed && rng.f() < 0.2;
    if p.cluster[i] == p.cluster[j] {
        if unread { return Leave::Unread }
        return match p.slot[j].cmp(&p.slot[i]) {
            core::cmp::Ordering::Equal => Leave::Along,
            by => Leave::Beside(way(by.is_gt())),
        };
    }
    let d = wrap(p.at[j] - p.at[i]);
    let (w, a) = (way(d > 0.0), d.abs());
    if !boxed {
        return if a < 60.0 { Leave::Beside(w) } else if a < 150.0 { Leave::Round(Some(w)) } else { Leave::Round(None) };
    }
    let mut may = Vec::new();
    if a < 60.0 { may.extend([Leave::Beside(w), Leave::Beside(w)]); if unread { may.push(Leave::Unread) } }
    if a > 30.0 && a < 150.0 { may.push(Leave::Wide(w)); }
    if a > 60.0 { may.extend([Leave::Round(Some(w)); 2]); }
    if a > 120.0 { may.extend([Leave::Round(None); 2]); }
    may[rng.of(may.len())]
}

fn main() {
    let arg = |i: usize, or: f64| std::env::args().nth(i).map_or(or, |s| s.parse().unwrap());
    let (n, seed) = (arg(1, 4e6) as usize, arg(2, 1.0) as u64);
    let mut rng = Rng(0x9E37_79B9 ^ (seed * 1_000_003));
    let mut table = BTreeMap::<String, [usize; 3]>::new();
    let mut shown = BTreeMap::<String, usize>::new();
    for _ in 0..n {
        let spread = [0.0, 0.5, 8.0, 20.0, 50.0][rng.of(5)];
        let boxed = rng.f() < 0.5;
        let kind = format!("spread {spread:>4} {}", if boxed { "boxed" } else { "exact" });
        let mut score = |who: &str, got: Option<bool>, truth: bool, say: &dyn Fn() -> String| {
            let key = format!("{who} {kind}");
            let one = table.entry(key.clone()).or_default();
            match got { None => one[2] += 1, Some(g) if g == truth => one[0] += 1, _ => {
                one[1] += 1;
                let s = shown.entry(key).or_default();
                *s += 1;
                if *s < 3 { println!("WRONG {who} {kind} want {truth}\n  {}", say()); }
            } }
        };
        if let Some(p) = pose(&mut rng, 4, spread) {
            let m = p.slots;
            if p.slot[0] != p.slot[1] && p.slot[2] != p.slot[3] {
                let pairs = Pairs::<4>::of(|i, j| claim(&p, &mut rng, i, j, boxed));
                let covers = |a: usize, b: usize, g: usize| (g + m - p.slot[a]) % m < (p.slot[b] + m - p.slot[a]) % m;
                let truth = (0..m).any(|g| covers(0, 1, g) && covers(2, 3, g));
                score("four ", pairs.corners_share(), truth, &|| format!("{:.1?} slots {:?} {pairs:?}", p.at, p.slot));
            }
        }
        if let Some(p) = pose(&mut rng, 3, spread) {
            let m = p.slots;
            if p.slot[0] != p.slot[1] {
                let pairs = Pairs::<3>::of(|i, j| claim(&p, &mut rng, i, j, boxed));
                let past = |i: usize| (p.slot[i] + m - p.slot[0]) % m;
                let truth = past(2) != 0 && past(2) < past(1);
                score("three", pairs.holds(), truth, &|| format!("{:.1?} slots {:?} {pairs:?}", p.at, p.slot));
            }
        }
    }
    println!("{:<32}{:>10}{:>10}{:>10}", "", "right", "WRONG", "unread");
    for (k, [r, w, u]) in table { println!("{k:<32}{r:>10}{w:>10}{u:>10}"); }
}
