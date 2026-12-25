//! Throwaway probe, not for merging: Booleans against two overlapping solids.
//! Run `zz_min` (the row's table) or `zz_overlap` (18 targets, 10 depths) with --nocapture.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
use crate::finish::Assembled;
use crate::test_support_fixtures::prism_z;
use crate::{AtRestBody, BooleanOp, SweepStrategy, boolean_op_with, finish, finish_assembled};
use geom_core::Tol;

fn tol() -> Tol { Tol::witness() }
fn solid(p: &[(f64, f64)], z: (f64, f64)) -> Result<AtRestBody<f64>, String> {
    finish(crate::Built::of(prism_z::<f64>(p, z.0, z.1, tol()).body), tol()).map_err(|e| format!("{e:?}"))
}
fn joined(parts: &[&AtRestBody<f64>]) -> (AtRestBody<f64>, usize) {
    let mut g = Assembled::<f64>::new();
    for p in parts { g.graft_finished(p, None, tol()).unwrap(); }
    let c = finish_assembled(g, tol()).unwrap();
    (c.body, c.findings.len())
}
fn vol(op: BooleanOp, a: &AtRestBody<f64>, b: &AtRestBody<f64>) -> Result<f64, String> {
    let r = std::panic::catch_unwind(core::panic::AssertUnwindSafe(|| boolean_op_with(op, a, b, SweepStrategy::Realized, tol())));
    match r {
        Err(_) => Err("PANIC".into()),
        Ok(Err(e)) => { let mut s = format!("{e:?}"); s.truncate(110); Err(s) }
        Ok(Ok(r)) => Ok(r.body().map_or(0.0, |b| v(&b.body))),
    }
}
#[test]
fn zz_overlap() {
    std::panic::set_hook(Box::new(|i| println!("  panic {}", i.to_string().chars().take(200).collect::<String>())));
    let h = 0.5;
    let e = 1e-9;
    let p1 = solid(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)], (0.0, 1.0)).unwrap();
    let mut bs: Vec<(String, AtRestBody<f64>)> = vec![];
    for z in [(-h, 0.0), (0.0, h)] {
        for (n, p) in [
            ("++", vec![(0.0, 0.0), (h, 0.0), (h, h), (0.0, h)]),
            ("-+", vec![(0.0, 0.0), (0.0, h), (-h, h), (-h, 0.0)]),
            ("--", vec![(0.0, 0.0), (-h, 0.0), (-h, -h), (0.0, -h)]),
            ("+-", vec![(0.0, 0.0), (0.0, -h), (h, -h), (h, 0.0)]),
            ("wedge across", vec![(0.0, 0.0), (0.3, 0.6), (-0.3, 0.6)]),
            ("wedge in 1", vec![(0.0, 0.0), (0.6, 0.2), (0.2, 0.6)]),
            ("wedge in 2", vec![(0.0, 0.0), (-0.2, 0.6), (-0.6, 0.2)]),
            ("wedge out", vec![(0.0, 0.0), (-0.3, -0.6), (0.3, -0.6)]),
            ("wedge half", vec![(0.0, 0.0), (0.6, -0.3), (0.6, 0.3)]),
        ] { bs.push((format!("{n} z{z:?}"), solid(&p, z).unwrap())); }
    }
    for d in [-20.0 * e, 0.0, 0.5 * e, 3.0 * e, 9.0 * e, 12.0 * e, 100.0 * e, 1e-3, 0.1, 0.5] {
        let p2 = match solid(&[(0.0, 0.0), (d, 1.0), (-1.0, 1.0), (-1.0, 0.0)], (0.0, 1.0)) { Ok(p) => p, Err(e) => { println!("d {d:e} p2 {e}"); continue } };
        let (a, findings) = joined(&[&p1, &p2]);
        println!("d {d:e}: finished, {findings} findings");
        for (name, b) in &bs {
            for (op, x, y) in [("A-B", &a, b), ("B-A", b, &a), ("A&B", &a, b), ("A|B", &a, b)] {
                let kind = match op { "A-B" | "B-A" => BooleanOp::Subtract, "A&B" => BooleanOp::Intersect, _ => BooleanOp::Union };
                
                let got = vol(kind, x, y);
                let (asked, dis) = (0, 0);
                let i = |p: &AtRestBody<f64>| vol(BooleanOp::Intersect, p, b);
                // The pieces kept apart, and B less both in turn.
                let want = match op {
                    "A-B" => i(&p1).and_then(|x| Ok(v(&p1) - x + v(&p2) - i(&p2)?)),
                    "A&B" => i(&p1).and_then(|x| Ok(x + i(&p2)?)),
                    "B-A" => match boolean_op_with(BooleanOp::Subtract, b, &p1, SweepStrategy::Realized, tol()) {
                        Err(_) => Err("oracle".into()),
                        Ok(r) => match r.body() { None => Ok(0.0), Some(r) => vol(BooleanOp::Subtract, &r.body, &p2) },
                    },
                    _ => Err("-".into()),
                };
                let mark = match (&got, &want) { (Ok(g), Ok(w)) if (g - w).abs() > 1e-6 => "WRONG", (Ok(_), Ok(_)) => "ok", (Ok(_), _) => "unjudged", _ => "refused" };
                println!("  {mark:8} asked {asked} disagree {dis} {op} B {name}: {got:?} want {want:?}");
            }
        }
    }
}
fn v(p: &AtRestBody<f64>) -> f64 {
    crate::mass_properties(p, tol(), crate::test_support::pinned_resolution(tol())).unwrap().enclosure.volume
}
#[test]
fn zz_min() {
    let p1 = solid(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)], (0.0, 1.0)).unwrap();
    let quad = |d: f64| solid(&[(0.0, 0.0), (d, 1.0), (-1.0, 1.0), (-1.0, 0.0)], (0.0, 1.0)).unwrap();
    let tris = [("in 2", [(0.0, 0.0), (-0.2, 0.6), (-0.6, 0.2)]), ("in 1", [(0.0, 0.0), (0.6, 0.2), (0.2, 0.6)]), ("in both", [(0.0, 0.0), (0.2, 0.6), (0.1, 0.6)])];
    for d in [1e-8, 1.2e-8, 2e-8, 3e-8, 5e-8, 1e-7, 0.5] { for (n, t) in tris { for z in [(0.0, 0.5), (0.0, 1.0)] {
        let b = solid(&t, z).unwrap();
        let p2 = quad(d);
        for (o, ab) in [("12", [&p1, &p2]), ("21", [&p2, &p1])] {
            let (a, f) = joined(&ab);
            let each: Vec<_> = [&p1, &p2].map(|p| vol(BooleanOp::Subtract, &b, p)).into();
            println!("d {d:e} B {n} {z:?} order {o} findings {f}: B-A {:?} A&B {:?} each B-P {each:?} vol B {}", vol(BooleanOp::Subtract, &b, &a), vol(BooleanOp::Intersect, &a, &b), v(&b));
        }
    } } }
}
