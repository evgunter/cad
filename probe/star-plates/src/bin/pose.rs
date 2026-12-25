//! Prints one draw of `rings.rs` with every place of each `f64`. No dependency: `rustc -O pose.rs && ./pose 1 43`.
#![allow(warnings)]
struct R(u64);
impl R {
    fn u(&mut self) -> f64 { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; (self.0 >> 11) as f64 / (1u64 << 53) as f64 }
    fn n(&mut self, k: usize) -> usize { ((self.u() * k as f64) as usize).min(k - 1) }
    fn c(&mut self, lo: f64, hi: f64) -> f64 { lo + self.u() * (hi - lo) }
}
#[derive(Clone, Debug)]
struct Draw { loops: Vec<Vec<(f64, f64)>>, o: (f64, f64, f64), n: (f64, f64, f64), half: f64, moves: (usize, usize), tie: bool }
fn draw(r: &mut R) -> Draw {
    let outer = match r.n(3) {
        0 => vec![(-6.0, -4.0), (6.0, -4.0), (6.0, 4.0), (-6.0, 4.0)],
        1 => vec![(-6.0, -4.0), (6.0, -4.0), (6.0, r.c(2.1, 2.6)), (r.c(-2.0, 2.0), 2.4), (r.c(-2.0, 2.0) - 0.5, 7.0), (-6.0, 7.0)],
        _ => { let (a, b) = (r.c(-5.0, -3.0), r.c(-5.0, -3.0)); vec![(-6.0, -4.0), (8.0, -4.0), (8.0, 8.0), (-6.0, 8.0), (a, 5.0), (6.0, 5.0), (6.0, 2.6), (b, 2.6), (-6.0, 3.0)] }
    };
    let mut loops = vec![outer];
    for h in 0..1 + r.n(3) {
        let (cx, cy, k) = (-3.9 + 3.9 * h as f64, r.c(-1.2, 0.2), 3 + r.n(5));
        let turn = r.c(0.0, 6.28);
        let mut l: Vec<(f64, f64)> = (0..2 * k).map(|i| { let a = turn + 3.14159265 * i as f64 / k as f64; let d = if i % 2 == 0 { r.c(1.2, 1.9) } else { r.c(0.2, 0.9) }; (cx + d * a.cos(), cy + d * a.sin()) }).collect();
        l.reverse();
        loops.push(l);
    }
    let n = match r.n(5) { 0 => (2.0, 1.0, r.c(-1.0, 1.0)), 1 => (2.0, 1.0, 0.5), 2 => (r.c(-0.3, 0.3), 1.0, r.c(-0.3, 0.3)), 3 => (r.c(0.6, 1.4), -1.0, 0.0), _ => (0.0, 1.0, r.c(-0.3, 0.3)) };
    let moves = { let l = r.n(loops.len()); (l, r.n(loops[l].len())) };
    Draw { loops, o: (r.c(-4.0, 4.0), r.c(-1.7, 0.7), 0.5), n, half: 10f64.powf(r.c(-6.0, -3.0)), moves, tie: n.0 == 2.0 }
}
fn main() {
    let a: Vec<u64> = std::env::args().skip(1).map(|x| x.parse().unwrap()).collect();
    let mut r = R((a[0] * 1_000_003 + a[1]).wrapping_mul(0x9E3779B97F4A7C15) | 1);
    for _ in 0..20 { r.u(); }
    println!("{:#?}", draw(&mut r));
}
