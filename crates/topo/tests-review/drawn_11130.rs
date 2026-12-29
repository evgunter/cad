//! Drawn bricks through `boolean_by_solid`, one line a scene, to compare two
//! heads of PR 11130.
#![allow(clippy::all, clippy::pedantic, clippy::unwrap_used, clippy::expect_used, clippy::panic)]
use std::panic::{AssertUnwindSafe, catch_unwind};
use geom_core::Tol;
use topo::{AtRestBody, BooleanOp, Built, SweepStrategy};
type Brick = [(f64, f64); 3];
struct Lcg(u64);
impl Lcg {
    fn below(&mut self, n: usize) -> usize {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let mut x = self.0;
        x ^= x >> 33;
        x = x.wrapping_mul(0xff51afd7ed558ccd);
        x ^= x >> 33;
        (x % n as u64) as usize
    }
}
fn all(of: &[Brick]) -> AtRestBody<f64> {
    let tol = Tol::witness();
    let mut all = topo::Assembled::<f64>::new();
    for b in of {
        let b = topo::finish(Built::of(topo::test_support::brick::<f64>(b[0], b[1], b[2], tol)), tol).unwrap();
        all.graft_finished(&b, None, tol).unwrap();
    }
    topo::finish_assembled(all, tol).unwrap().body
}
fn drawn(rng: &mut Lcg, pool: &[f64]) -> Brick {
    [(); 3].map(|()| {
        let i = rng.below(pool.len() - 1);
        let j = i + 1 + rng.below((pool.len() - 1 - i).min(3));
        (pool[i], pool[j])
    })
}
#[test]
fn drawn_scenes() {
    std::panic::set_hook(Box::new(|_| {}));
    let count: u64 = std::env::var("R_COUNT").map_or(10, |x| x.parse().unwrap());
    let whole: Vec<f64> = (0..5).map(|k| k as f64).collect();
    let between: Vec<f64> = (0..5).map(|k| k as f64 + 0.37 + 0.011 * k as f64).collect();
    for n in 0..count {
        let mut rng = Lcg(n.wrapping_mul(1_000_003).wrapping_add(77));
        let (m, k) = (1 + rng.below(3), 1 + rng.below(3));
        let lattice = n % 3 != 0;
        let a: Vec<Brick> = (0..m).map(|_| drawn(&mut rng, &whole)).collect();
        let b: Vec<Brick> = (0..k).map(|_| drawn(&mut rng, if lattice { &whole } else { &between })).collect();
        let (x, y) = (all(&a), all(&b));
        for op in [BooleanOp::Subtract, BooleanOp::Intersect, BooleanOp::Union] {
            let said = catch_unwind(AssertUnwindSafe(|| match topo::boolean_by_solid(op, &x, &y, SweepStrategy::Realized, Tol::witness()) {
                Err(e) => format!("refused {:?}", e.kind()),
                Ok(r) => {
                    let records = r.assembled.as_ref().map_or(0, |b| topo::FinishedBody::records(b).rows().len());
                    let shells: Vec<_> = r.assembled.iter().flat_map(|b| b.solids()).map(|(_, s)| s.shells.len()).collect();
                    let faces = r.assembled.as_ref().map_or(0, |b| b.faces().count());
                    format!("built {} runs shells {shells:?} faces {faces} records {records} rows {} unread {}", r.runs.len(), r.rows.len(), r.unread.len())
                }
            })).unwrap_or("PANIC".into());
            println!("F64 [{n} {}] {op:?}: {said} FROM {a:?} {b:?}", if lattice { "lattice" } else { "within" });
        }
    }
}

/// `u` touches the brick `p` along its edge, and a flush `t` extends `p`, so
/// that the edge goes on into `t`'s. What the records of the union cite, from
/// either side: red where one decides again what the operand's records hold.
#[test]
fn a_record_on_an_edge_that_the_union_extends() {
    let p: Brick = [(0.0, 2.0), (0.0, 2.0), (0.0, 1.0)];
    let s: Brick = [(0.0, 1.0), (0.0, 1.0), (0.0, 2.0)];
    let u: Brick = [(0.0, 1.0), (2.0, 3.0), (1.0, 2.0)];
    let t: Brick = [(2.0, 4.0), (0.0, 2.0), (0.0, 1.0)];
    let mut faults = 0;
    for (what, of) in [("p u", vec![p, u]), ("p s u, s over p", vec![p, s, u])] {
        let (a, b) = (all(&of), all(&[t]));
        for (way, x, y) in [("a|b", &a, &b), ("b|a", &b, &a)] {
            let r = topo::boolean_by_solid(BooleanOp::Union, x, y, SweepStrategy::Realized, Tol::witness()).unwrap();
            let body = r.assembled.as_ref().unwrap();
            let cites: Vec<_> = topo::FinishedBody::records(body).cites().map(|c| c.iter().collect::<Vec<_>>()).collect();
            println!("EDGE {what} {way}: {} runs, rows {}, {cites:?}", r.runs.len(), r.rows.len());
            faults += r.rows.len();
        }
    }
    assert_eq!(faults, 0);
}
