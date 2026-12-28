//! Probe, never merged: which operations leave a loss that borders a seam in part.
#![allow(clippy::all, clippy::unwrap_used, clippy::panic)]
use geom_core::Tol;
use sweep::test_support::{finished, prism_z};
use test_utils::fuzz::Rng;
use topo::{BooleanOp, BooleanResult, NaryEnd, NaryMember, NaryOp, SweepStrategy};
type Body = topo::AtRestBody<f64>;
fn shape(rng: &mut Rng) -> Option<(String, Body)> {
    let mut at = || 0.5 * rng.below(6) as f64;
    let mut pts: Vec<(f64, f64)> = vec![(at(), at()), (at(), at()), (at(), at())];
    let area = |p: &[(f64, f64)]| (0..p.len()).map(|i| { let (a, b) = (p[i], p[(i + 1) % p.len()]); a.0 * b.1 - b.0 * a.1 }).sum::<f64>();
    if rng.below(3) == 0 {
        let (x, y, w, h) = (pts[0].0, pts[0].1, 0.5 + 0.5 * rng.below(4) as f64, 0.5 + 0.5 * rng.below(4) as f64);
        pts = vec![(x, y), (x + w, y), (x + w, y + h), (x, y + h)];
    }
    let a = area(&pts);
    if a.abs() < 0.2 { return None; }
    if a < 0.0 { pts.reverse(); }
    let z0 = 0.25 * rng.below(5) as f64;
    let z1 = z0 + 0.25 * (1 + rng.below(4)) as f64;
    let tol = Tol::witness();
    std::panic::catch_unwind(|| finished("a prism", prism_z::<f64>(&pts, z0, z1, tol).body, tol)).ok().map(|b| (format!("{pts:?} z {z0} {z1}"), b))
}
fn partial(n: &topo::BooleanNaming) -> usize {
    n.discards.iter().flat_map(|d| d.bordered.iter().chain(&d.bordered_through)).filter(|s| !s.whole()).count()
}
fn part(seed: u64) {
    let tol = Tol::witness();
    let mut rng = Rng::from_seed(seed);
    let (mut runs, mut steps, mut in_unions) = (0, 0, 0);
    let (mut pairs, mut in_pairs) = ([0usize; 2], [0usize; 2]);
    let start = std::time::Instant::now();
    while start.elapsed().as_secs() < 1200 && runs < 20000 {
        let m = 2 + rng.below(3);
        let Some(shapes) = (0..m).map(|_| shape(&mut rng)).collect::<Option<Vec<_>>>() else { continue };
        let members: Vec<_> = shapes.iter().zip(0..).map(|((_, body), rank)| NaryMember { body, rank }).collect();
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| topo::nary_boolean(NaryOp::Union, &members, SweepStrategy::Realized, tol)));
        let Ok(run) = r else { continue };
        runs += 1;
        for s in &run.steps {
            steps += 1;
            if partial(&s.body.naming) > 0 { in_unions += 1; if in_unions < 6 { println!("@@PART union {:?}", shapes.iter().map(|s| &s.0).collect::<Vec<_>>()); } }
        }
        // The control: the union of all but the last, cut by it and met with it.
        if !matches!(run.end, NaryEnd::Built) || m < 3 { continue; }
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| topo::nary_boolean(NaryOp::Union, &members[..m - 1], SweepStrategy::Realized, tol)));
        let Ok(lump) = r else { continue };
        let Some(last) = lump.steps.last() else { continue };
        for (k, op) in [BooleanOp::Subtract, BooleanOp::Intersect].into_iter().enumerate() {
            let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| topo::boolean_op_with(op, &last.body.body, &shapes[m - 1].1, SweepStrategy::Realized, tol)));
            if let Ok(Ok(BooleanResult::Body(b))) = r {
                pairs[k] += 1;
                if partial(&b.naming) > 0 { in_pairs[k] += 1; }
            }
        }
    }
    println!("@@SUM seed {seed}: unions {runs} steps {steps} with a part {in_unions}; subtract {} with a part {}; intersect {} with a part {}", pairs[0], in_pairs[0], pairs[1], in_pairs[1]);
    panic!("printed");
}
#[test]
fn part_a() { part(1) }
#[test]
fn part_b() { part(2) }
#[test]
fn part_c() { part(3) }
#[test]
fn part_d() { part(4) }
