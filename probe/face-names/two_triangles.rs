#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, missing_docs, dead_code)]
use geom_core::Tol; use topo::{AtRestBody, BooleanResult, BooleanOp, test_support as fx};
type B = AtRestBody<f64>;
fn t() -> Tol { Tol::witness() }
// a (y, z) profile over a range of x
fn px(p: &[(f64, f64)], x: (f64, f64)) -> B { { let mut b = topo::Body::<f64>::new(); fx::prism_ops(&mut b, p, x, |y, z, x| geom_core::Point3::new(x, y, z), fx::FaceGeometry::Certified, t()); fx::describe_as_intersections(&mut b, t()); sweep::test_support::finished("b", b, t()) } }
fn op(o: BooleanOp, a: &B, b: &B) -> Result<topo::BooleanBody<f64>, String> { match topo::boolean_op_with(o, a, b, topo::SweepStrategy::Realized, t()) { Ok(BooleanResult::Body(r)) => Ok(r), Ok(_) => Err("empty".into()), Err(e) => Err(format!("{e:?}").chars().take(140).collect()) } }
fn turn(p: &[(f64, f64)], k: usize) -> Vec<(f64, f64)> { let mut p = p.to_vec(); let n = p.len(); p.rotate_left(k % n); p }
fn on(b: &topo::Body<f64>, f: topo::FaceKey) -> Option<(f64, f64)> { let l = b.loop_vertices(b.get_face(f)?.outer)?; let p: Vec<_> = l.iter().map(|&v| *b.get_point(b.get_vertex(v).unwrap().point).unwrap()).collect(); if p.iter().any(|p| (p.z - 1.0).abs() > 1e-9) { return None; } Some(p.iter().fold((f64::MAX, f64::MIN), |a, p| (a.0.min(p.y), a.1.max(p.y)))) }
fn main() {
    let cross = [(2.0, 1.0), (1.5, 1.5), (1.5, 0.5)]; let flush = [(2.0, 1.0), (2.5, 0.5), (2.5, 1.0)];
    let slab = px(&[(-1.0, -0.5), (5.0, -0.5), (5.0, 1.0), (-1.0, 1.0)], (-1.0, 5.0));
    let mut seen = std::collections::BTreeMap::<String, (usize, String)>::new();
    for (xs, xn) in [(((0.0, 1.0), (0.0, 1.0)), "same x"), (((0.25, 0.75), (0.0, 1.0)), "crossing shorter"), (((0.0, 1.0), (0.25, 0.75)), "flush shorter")] {
    for i in 0..3 { for j in 0..3 { for swap in [false, true] {
        let (c, f) = (px(&turn(&cross, i), xs.0), px(&turn(&flush, j), xs.1));
        let l = if swap { op(BooleanOp::Union, &f, &c) } else { op(BooleanOp::Union, &c, &f) };
        let l = match l { Ok(l) => l, Err(e) => { seen.entry(format!("{xn} union {e}")).or_default().0 += 1; continue } };
        for (w, a, b, o) in [("lump∩slab", &l.body, &slab, BooleanOp::Intersect), ("slab∩lump", &slab, &l.body, BooleanOp::Intersect), ("lump-slab", &l.body, &slab, BooleanOp::Subtract), ("slab-lump", &slab, &l.body, BooleanOp::Subtract), ("lump∪slab", &l.body, &slab, BooleanOp::Union)] {
            let how = match op(o, a, b) { Err(e) => e, Ok(r) => {
                let mut rows = vec![];
                for (k, _) in r.body.faces() { let Some(at) = on(&r.body, k) else { continue };
                    let h = match r.holdings.of(k).and_then(|h| h.faces()) { None => "unread".to_string(), Some(h) => h.iter().map(|m| { let b = [a, b][m.0]; let q = on(b, m.1); let share = q.is_some_and(|q| q.1.min(at.1) - q.0.max(at.0) > 1e-6); format!("{}{:?}{}", ["A", "B"][m.0], q, if share { "" } else { " WRONG" }) }).collect::<Vec<_>>().join(" + ") };
                    rows.push(format!("y {:?} holds {h}", at)); }
                rows.sort(); rows.join("; ") } };
            let e = seen.entry(format!("{xn} {w}: {how}")).or_default(); e.0 += 1; if e.1.is_empty() { e.1 = format!("from {i} {j} flush first {swap}"); }
        }
    } } } }
    for (k, v) in seen { println!("{:3} {k}   e.g. {}", v.0, v.1); }
}
