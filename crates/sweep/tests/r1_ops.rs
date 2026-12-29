//! Review probe: random operations on seats and parts with arcs, printed so
//! that two binaries can be compared line by line.
use crate::common::arc_seats::prism;
use geom_core::Tol;
use topo::{Assembled, AtRestBody, BooleanOp, BooleanResult, Built, SweepStrategy};
struct Rng(u64);
impl Rng {
    fn n(&mut self) -> u64 { self.0 = self.0.wrapping_add(0x9E3779B97F4A7C15); let mut z = self.0; z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9); z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB); z ^ (z >> 31) }
    fn b(&mut self, k: usize) -> usize { (self.n() % k as u64) as usize }
    fn of<T: Copy>(&mut self, x: &[T]) -> T { x[self.b(x.len())] }
}
type P = Vec<(f64, f64, f64)>;
const Q: f64 = core::f64::consts::SQRT_2 - 1.0;
fn shape(r: &mut Rng) -> P {
    let (w, h) = (r.of(&[1.0, 2.0, 3.0]), r.of(&[1.0, 2.0, 3.0]));
    match r.b(8) {
        0 => vec![(0.0, 0.0, 0.0), (w, 0.0, 0.0), (w, h, 0.0), (0.0, h, 0.0)],
        1 | 2 => { let f = r.of(&[0.25, 0.5]); vec![(0.0, 0.0, 0.0), (w, 0.0, 0.0), (w, h - f, Q), (w - f, h, 0.0), (0.0, h, 0.0)] }
        3 => vec![(0.0, 0.0, 0.0), (w, 0.0, 1.0), (w, 1.0, 0.0), (0.0, 1.0, 0.0)],
        4 => vec![(0.0, 0.5, 1.0), (1.0, 0.5, 1.0)],
        5 => vec![(0.0, 0.0, 0.0), (1.0, 0.0, 1.0)],
        6 => vec![(0.0, 0.0, 0.0), (3.0, 0.0, 0.0), (3.0, 2.0, 0.0), (2.0, 2.0, -0.5), (1.0, 2.0, 0.0), (0.0, 2.0, 0.0)],
        _ => vec![(0.0, 0.0, 0.0), (2.0, 0.0, 0.0), (2.0, 1.0, 0.0), (1.25, 1.0, -Q), (1.0, 1.25, 0.0), (1.0, 2.0, 0.0), (0.0, 2.0, 0.0)],
    }
}
fn put(r: &mut Rng, s: P) -> P {
    let q = r.b(4);
    let (dx, dy) = (0.5 * r.b(7) as f64 - 1.0, 0.5 * r.b(7) as f64 - 1.0);
    s.into_iter().map(|(x, y, b)| { let (x, y) = match q { 0 => (x, y), 1 => (-y, x), 2 => (-x, -y), _ => (y, -x) }; (x + dx, y + dy, b) }).collect()
}
fn tol() -> Tol { Tol::witness() }
fn say(out: Result<BooleanResult<f64>, topo::BooleanError>) -> String {
    match out {
        Ok(BooleanResult::Empty) => "EMPTY".into(),
        Err(e) => if std::env::var("R1_V").is_ok() { format!("ERR {:?}: {e} ## {}", e.kind(), format!("{e:?}").chars().take(3500).collect::<String>()) } else { format!("ERR {:?}", e.kind()) },
        Ok(BooleanResult::Body(o)) => {
            let v = topo::mass_properties(&o.body, tol(), topo::test_support::pinned_resolution(tol())).map(|m| format!("{:.6}", m.enclosure.volume)).unwrap_or("?".into());
            let left = topo::validate_pseudomanifold(&o.body, o.body.records(), tol()).err().unwrap_or_default();
            if std::env::var("R1_V").is_ok() { for e in &left { println!("  left {}", e.to_string().chars().take(260).collect::<String>()); } }
            let stale = left.iter().filter(|e| matches!(e, topo::ValidationError::StaleContactDeclaration { .. })).count();
            format!("OK solids={} vol={v} rows={} left={} stale={stale}", o.body.solids().count(), o.body.records().rows().len(), left.len())
        }
    }
}
#[test]
fn ops() {
    let get = |k: &str, d: u64| std::env::var(k).ok().and_then(|v| v.parse().ok()).unwrap_or(d);
    let (from, n) = (get("R1_FROM", 0), get("R1_N", 200));
    std::panic::set_hook(Box::new(|_| {}));
    for seed in from..from + n {
        let line = std::panic::catch_unwind(|| {
            let mut r = Rng(seed.wrapping_mul(7919)); r.n();
            let s = shape(&mut r); let a = put(&mut r, s); let s = shape(&mut r); let b = put(&mut r, s); let s = shape(&mut r); let c = put(&mut r, s);
            let (mut a, mut b) = (a, b);
            if std::env::var("R1_SQ").is_ok() { for v in a.iter_mut().chain(&mut b) { v.2 = 0.0; } }
            let stacked = r.b(4) > 0;
            let mut both = prism::<f64>(&a, 0.0, 1.0);
            topo::graft_disjoint_all_keyed(&mut both, &prism(&b, if stacked { 1.0 } else { 0.0 }, 1.0)).unwrap();
            let two = topo::finish_assembled(Assembled::of_solids(both), tol()).unwrap();
            let (z, h) = r.of(&[(0.5, 0.5), (1.0, 0.5), (0.25, 1.25), (0.5, 1.0), (-0.5, 3.0), (0.0, 1.0), (1.0, 1.0), (0.25, 0.5)]);
            let tool: AtRestBody<f64> = topo::finish(Built::of(prism::<f64>(&c, z, h)), tol()).unwrap();
            if std::env::var("R1_V").is_ok() { println!("A {a:?}\nB {b:?} stacked={stacked}\nC {c:?} z={z} h={h}"); for f in &two.findings { println!("  finding {}", f.to_string().chars().take(200).collect::<String>()); } }
            let mut l = format!("O {seed} two: rows={} finds={}", two.body.records().rows().len(), two.findings.len());
            for op in [BooleanOp::Union, BooleanOp::Subtract, BooleanOp::Intersect] {
                l += &format!(" | {op:?} {}", say(topo::boolean_op_with(op, &two.body, &tool, SweepStrategy::Realized, tol())));
            }
            l
        }).unwrap_or(format!("O {seed} PANIC"));
        println!("{line}");
    }
}
