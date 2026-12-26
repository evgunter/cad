//! Review scenes, by public doors; compiles on the base too.
#![allow(warnings, clippy::all, clippy::pedantic)]
use super::*;
use crate::test_support_fixtures::prism_z;
use crate::{Assembled, AtRestBody, BooleanOp, BooleanResult, Built, SweepStrategy};
use geom_core::Tol;

fn tol() -> Tol {
    Tol::witness()
}
fn show_found(what: &str, bodies: &[&Body<f64>]) -> Option<AtRestBody<f64>> {
    let mut all = bodies[0].clone();
    for b in &bodies[1..] {
        crate::graft_disjoint_all_keyed(&mut all, b).unwrap();
    }
    match crate::finish_assembled(Assembled::of_solids(all), tol()) {
        Ok(stood) => {
            let mut kinds = std::collections::BTreeMap::<String, usize>::new();
            for f in &stood.findings {
                let s = match f {
                    ValidationError::UnrecordedContact { contact, .. } => {
                        let c = format!("{contact:?}");
                        format!("Unrecorded {}", c.split([' ', '(']).next().unwrap())
                    }
                    f => format!("{f:?}").split([' ', '(']).next().unwrap().to_string(),
                };
                *kinds.entry(s).or_default() += 1;
            }
            let mut rows = std::collections::BTreeMap::<String, usize>::new();
            for r in stood.body.records().rows() {
                let s = format!("{r:?}");
                let k = s.split("cells: [").nth(1).unwrap_or("?").split("cites").next().unwrap().replace(|c: char| c.is_ascii_digit(), "");
                *rows.entry(k).or_default() += 1;
            }
            eprintln!("{what}: {kinds:?} records {rows:?}");
            Some(stood.body)
        }
        Err(e) => {
            eprintln!("{what}: refused {}", format!("{e:?}").chars().take(300).collect::<String>());
            None
        }
    }
}

#[test]
fn review_run_middle() {
    let o = (0.0, 0.0);
    let spike = [(-3.0, -3.0), (4.0, -3.0), (4.0, 4.0), (-1.0, 4.0), (-1.0, 3.0), (-0.5, 3.0), o, (0.5, 3.0), (3.0, 3.0), (3.0, 0.0), (-3.0, 0.0)];
    let a = prism_z::<f64>(&spike, 0.0, 1.0, tol()).body;
    show_found("slab alone", &[&a]);
    for s in [0.0, 0.3, 0.5] {
        let sq = [(-1.0 + s, 0.0), (1.0 + s, 0.0), (1.0 + s, 1.0), (-1.0 + s, 1.0)];
        for (what, z) in [("stands", (1.0, 2.0)), ("flush", (0.0, 1.0))] {
            let b = prism_z::<f64>(&sq, z.0, z.1, tol()).body;
            show_found(&format!("run middle off by {s}, {what}"), &[&a, &b]);
        }
    }
}

fn row_ring() -> Vec<(f64, f64)> {
    vec![(-5.0, 6.0), (-5.0, -4.0), (2.5, -4.0), (2.5, -2.0), (0.5, -2.0), (0.0, 0.0), (-0.5, -2.0), (-3.0, -2.0), (-3.0, 1.0), (-2.0, 1.5), (-3.0, 2.0), (-3.0, 3.0), (-2.0, 3.0), (-2.0, 0.0), (2.0, 0.0), (2.0, 3.0), (3.0, 3.0), (3.0, 2.0), (2.0, 1.5), (3.0, 1.0), (3.0, -1.0), (5.0, -1.0), (5.0, 6.0)]
}

#[test]
fn review_lost_records() {
    let slab = prism_z::<f64>(&row_ring(), 0.0, 1.0, tol()).body;
    let tri = |z: (f64, f64)| prism_z::<f64>(&[(0.0, 0.0), (2.0, 1.5), (-2.0, 1.5)], z.0, z.1, tol()).body;
    show_found("slab alone", &[&slab]);
    let Some(rest) = show_found("triangle on slab", &[&slab, &tri((1.0, 2.0))]) else { return };
    eprintln!("records: {:?}", rest.records().rows().len());
    for c in rest.records().rows() {
        eprintln!("  {}", format!("{c:?}").chars().take(160).collect::<String>());
    }
    let volume = |b: &AtRestBody<f64>| {
        crate::mass_properties(b, tol(), crate::test_support::pinned_resolution(tol())).map(|m| m.enclosure.volume).ok()
    };
    eprintln!("whole {:?}", volume(&rest));
    let sq = |x0: f64, y0: f64, x1: f64, y1: f64, z0: f64, z1: f64| {
        crate::finish(Built::of(prism_z::<f64>(&[(x0, y0), (x1, y0), (x1, y1), (x0, y1)], z0, z1, tol()).body), tol()).unwrap()
    };
    for (what, t) in [
        ("through a tip", sq(-0.7, -0.6, 0.7, 0.6, 0.5, 1.5)),
        ("tip on its corner", sq(0.0, 0.0, 1.0, 0.7, 0.5, 1.5)),
        ("away", sq(4.0, 4.0, 4.5, 4.5, 0.5, 1.5)),
        ("on the triangle", sq(-0.5, 0.8, 0.5, 1.2, 1.5, 2.5)),
        ("side tip", sq(1.5, 1.1, 2.6, 1.9, 0.3, 1.7)),
        ("round the triangle", sq(-2.5, -0.5, 2.5, 2.0, 0.5, 2.5)),
        ("whole", sq(-9.0, -9.0, 9.0, 9.0, 0.5, 1.5)),
    ] {
        for op in [BooleanOp::Union, BooleanOp::Intersect, BooleanOp::Subtract] {
            for swapped in [false, true] {
                let (x, y) = if swapped { (&t, &rest) } else { (&rest, &t) };
                let said = match crate::boolean_op_with(op, x, y, SweepStrategy::Realized, tol()) {
                    Ok(BooleanResult::Body(out)) => {
                        let ok = crate::validate_pseudomanifold(&out.body, out.body.records(), tol());
                        format!("volume {:.9?} records {} rest {}", volume(&out.body), out.body.records().rows().len(), ok.map_or_else(|e| format!("{} findings", e.len()), |_| "ok".into()))
                    }
                    Ok(BooleanResult::Empty) => "empty".into(),
                    Err(e) => format!("refuses {}", format!("{e:?}").chars().take(90).collect::<String>()),
                };
                eprintln!("{what} {op:?} swapped {swapped}: {said}");
            }
        }
    }
}

#[test]
fn review_cost() {
    let gear = |n: usize, r: f64| -> Vec<(f64, f64)> {
        (0..n).map(|i| {
            let t = i as f64 / n as f64 * std::f64::consts::TAU;
            let r = if i % 2 == 0 { r } else { r * 0.97 };
            (r * t.cos(), r * t.sin())
        }).collect()
    };
    for n in [200, 1000] {
        let a = prism_z::<f64>(&gear(n, 10.0), 0.0, 1.0, tol());
        let geo_a = snapshot(&a.body);
        let q = geo_a.vmap[&a.top[0]];
        let at = FaceContainment::OnVertex(a.top[0]);
        let t = std::time::Instant::now();
        for _ in 0..10 {
            assert!(face_cone(&a.body, &geo_a, a.top_face, at, q, Band::new(1e-9, 1e-8).unwrap()).is_ok());
        }
        let cone = t.elapsed() / 10;
        let t = std::time::Instant::now();
        for _ in 0..10 {
            crate::contain::placement_unheld(&a.body, a.top_face, q, Band::new(1e-9, 1e-8).unwrap()).unwrap();
        }
        eprintln!("{n} corners: a cone {cone:?}, a placement {:?}", t.elapsed() / 10);
    }
    for n in [50, 100, 200] {
        let a = prism_z::<f64>(&gear(n, 10.0), 0.0, 1.0, tol()).body;
        let b = prism_z::<f64>(&gear(n, 10.0), 1.0, 2.0, tol()).body;
        let t = std::time::Instant::now();
        show_found(&format!("a gear of {n} on its like"), &[&a, &b]);
        eprintln!("  took {:?}", t.elapsed());
    }
}

fn fin(ring: &[(f64, f64)], z0: f64, z1: f64) -> AtRestBody<f64> {
    crate::finish(Built::of(prism_z::<f64>(ring, z0, z1, tol()).body), tol()).unwrap()
}
fn rect(x0: f64, y0: f64, x1: f64, y1: f64) -> [(f64, f64); 4] {
    [(x0, y0), (x1, y0), (x1, y1), (x0, y1)]
}
fn go(op: BooleanOp, a: &AtRestBody<f64>, b: &AtRestBody<f64>) -> Result<AtRestBody<f64>, String> {
    match crate::boolean_op_with(op, a, b, SweepStrategy::Realized, tol()) {
        Ok(BooleanResult::Body(out)) => Ok(out.body),
        Ok(BooleanResult::Empty) => Err("empty".into()),
        Err(e) => Err(format!("refuses {}", format!("{e:?}").chars().take(1500).collect::<String>())),
    }
}
fn vol(b: &AtRestBody<f64>) -> Option<f64> {
    crate::mass_properties(b, tol(), crate::test_support::pinned_resolution(tol())).map(|m| m.enclosure.volume).ok()
}
fn slab_by_ops() -> AtRestBody<f64> {
    let mut s = fin(&rect(-5.0, -4.0, 5.0, 6.0), 0.0, 1.0);
    for c in [rect(-3.0, -2.0, -2.0, 3.0), rect(2.0, -2.0, 3.0, 3.0), rect(-3.0, -2.0, 3.0, 0.0), rect(2.5, -5.0, 6.0, -1.0)] {
        s = go(BooleanOp::Subtract, &s, &fin(&c, -1.0, 2.0)).unwrap();
    }
    for sp in [[(0.0, 0.0), (-0.5, -2.0), (0.5, -2.0)], [(2.0, 1.5), (3.0, 1.0), (3.0, 2.0)], [(-2.0, 1.5), (-3.0, 2.0), (-3.0, 1.0)]] {
        s = go(BooleanOp::Union, &s, &fin(&sp, 0.0, 1.0)).unwrap();
    }
    s
}
fn rows(b: &AtRestBody<f64>) -> String {
    let mut n = std::collections::BTreeMap::<String, usize>::new();
    for r in b.records().rows() {
        let s = format!("{r:?}");
        let k: String = s.split("cells: [").nth(1).unwrap_or("?").split("cites").next().unwrap().chars().filter(|c| c.is_ascii_uppercase()).collect();
        *n.entry(k).or_default() += 1;
    }
    format!("{n:?}")
}
fn stand(slab: &AtRestBody<f64>, on: &AtRestBody<f64>) -> AtRestBody<f64> {
    let mut all = Assembled::<f64>::new();
    all.graft_finished(slab, None, tol()).unwrap();
    all.graft_finished(on, None, tol()).unwrap();
    let stood = crate::finish_assembled(all, tol()).unwrap();
    eprintln!("  stood: findings {:?} records {}", stood.findings.iter().map(|f| format!("{f:?}").chars().take(80).collect::<String>()).collect::<Vec<_>>(), rows(&stood.body));
    stood.body
}
fn battery(what: &str, rest: &AtRestBody<f64>, tools: &[(&str, AtRestBody<f64>)]) {
    for (name, t) in tools {
        for op in [BooleanOp::Union, BooleanOp::Intersect, BooleanOp::Subtract] {
            for swapped in [false, true] {
                let (x, y) = if swapped { (t, rest) } else { (rest, t) };
                let said = match go(op, x, y) {
                    Ok(b) => format!("volume {:.6?} records {} rest {}", vol(&b), rows(&b), crate::validate_pseudomanifold(&b, b.records(), tol()).is_ok()),
                    Err(e) => e.chars().take(130).collect(),
                };
                eprintln!("{what} | {name} {op:?} swapped {swapped}: {said}");
            }
        }
    }
}
fn tools() -> Vec<(&'static str, AtRestBody<f64>)> {
    vec![
        ("whole", fin(&rect(-9.0, -9.0, 9.0, 9.0), 0.5, 1.5)),
        ("away", fin(&rect(4.0, 4.0, 4.5, 4.5), 0.5, 1.5)),
        ("on top", fin(&rect(-0.5, 0.8, 0.5, 1.2), 1.5, 2.5)),
        ("through a tip", fin(&rect(-0.7, -0.6, 0.7, 0.6), 0.5, 1.5)),
        ("side tip", fin(&rect(1.5, 1.1, 2.6, 1.9), 0.3, 1.7)),
        ("round", fin(&rect(-2.5, -0.5, 2.5, 2.0), 0.5, 2.5)),
        ("half", fin(&rect(-9.0, -9.0, 0.3, 9.0), -0.5, 3.5)),
        ("far solid", fin(&rect(20.0, 0.0, 21.0, 1.0), 0.0, 1.0)),
    ]
}

/// The slab by ops, its own touches on record, and the triangle on it.
#[test]
fn review_lost_records_by_ops() {
    let slab = slab_by_ops();
    eprintln!("slab {:?} records {}", vol(&slab), rows(&slab));
    let tri = fin(&[(0.0, 0.0), (2.0, 1.5), (-2.0, 1.5)], 1.0, 2.0);
    let rest = stand(&slab, &tri);
    battery("tri", &rest, &tools());
    battery("slab alone", &slab, &tools()[..1]);
}

/// The full findings of the one op that moves.
#[test]
fn review_the_op_that_moves() {
    let slab = prism_z::<f64>(&row_ring(), 0.0, 1.0, tol()).body;
    let tri = prism_z::<f64>(&[(0.0, 0.0), (2.0, 1.5), (-2.0, 1.5)], 1.0, 2.0, tol()).body;
    let rest = show_found("bare", &[&slab, &tri]).unwrap();
    let t = &tools()[0].1;
    match go(BooleanOp::Intersect, &rest, t) {
        Ok(b) => for r in b.records().rows() { eprintln!("  {r:?}") },
        Err(e) => eprintln!("{e}"),
    }
}

/// A solid that touches the tip's upright edge from the other side of the slab's wall.
#[test]
fn review_a_wedge_below_the_tip() {
    let notch = [(-3.0, 0.0), (3.0, 0.0), (3.0, 3.0), (0.5, 3.0), (0.0, 0.0), (-0.5, 3.0), (-3.0, 3.0)];
    let slab = prism_z::<f64>(&notch, 0.0, 1.0, tol()).body;
    for (what, wedge) in [("below", [(0.0, 0.0), (-0.3, -1.0), (0.3, -1.0)]), ("in the notch", [(0.0, 0.0), (0.1, 1.5), (-0.1, 1.5)])] {
        for z in [(0.2, 0.8), (0.0, 1.0), (1.0, 2.0)] {
            show_found(&format!("wedge {what} {z:?}"), &[&slab, &prism_z::<f64>(&wedge, z.0, z.1, tol()).body]);
        }
    }
}

/// A run whose middle is at the slab's own touch, against one beside it.
#[test]
fn review_run_middle_ops() {
    let o = (0.0, 0.0);
    // y in -3..0, and a spike from above with its tip on y = 0.
    let mut slab = fin(&rect(-3.0, -3.0, 4.0, 4.0), 0.0, 1.0);
    slab = go(BooleanOp::Subtract, &slab, &fin(&rect(-4.0, 0.0, 3.0, 3.0), -1.0, 2.0)).unwrap();
    slab = go(BooleanOp::Subtract, &slab, &fin(&rect(-4.0, 2.0, -1.0, 5.0), -1.0, 2.0)).unwrap();
    slab = go(BooleanOp::Union, &slab, &fin(&[o, (0.5, 3.0), (-0.5, 3.0)], 0.0, 1.0)).unwrap();
    eprintln!("slab {:?} {}", vol(&slab), rows(&slab));
    for s in [0.0, 0.01, 0.3] {
        let b = fin(&rect(-1.0 + s, 0.0, 1.0 + s, 1.0), 1.0, 2.0);
        let rest = stand(&slab, &b);
        battery(&format!("run off {s}"), &rest, &tools()[..2]);
        let half = [("half", fin(&rect(-9.0, -9.0, 9.0, -0.0), 0.5, 1.5)), ("cut", fin(&rect(0.5, -9.0, 9.0, 9.0), 0.5, 1.5))];
        battery(&format!("run off {s}"), &rest, &half);
    }
}

/// A wedge in the free space beside a tip, the slab bare and by ops with its touches on record.
#[test]
fn review_wedge_beside_the_tip_by_ops() {
    let bare = Built::of(prism_z::<f64>(&row_ring(), 0.0, 1.0, tol()).body);
    let by_ops = slab_by_ops();
    let out = |d: f64| ((d.to_radians()).cos(), (d.to_radians()).sin());
    for (what, w) in [("free", [(0.0, 0.0), out(300.0), out(340.0)]), ("inside the slab", [(0.0, 0.0), out(60.0), out(120.0)])] {
        for z in [(0.2, 0.8), (0.0, 1.0), (1.0, 2.0)] {
            let kinds = |fs: &[ValidationError]| fs.iter().filter(|f| !matches!(f, ValidationError::UnrecordedContact { .. })).map(|f| format!("{f:?}").chars().take(330).collect::<String>()).collect::<Vec<_>>();
            show_found(&format!("{what} {z:?} bare"), &[&prism_z::<f64>(&row_ring(), 0.0, 1.0, tol()).body, &prism_z::<f64>(&w, z.0, z.1, tol()).body]);
            let mut all = Assembled::<f64>::new();
            all.graft_finished(&by_ops, None, tol()).unwrap();
            all.graft_finished(&fin(&w, z.0, z.1), None, tol()).unwrap();
            let stood = crate::finish_assembled(all, tol()).unwrap();
            eprintln!("{what} {z:?} by ops: {:?} records {}", kinds(&stood.findings), rows(&stood.body));
        }
    }
}
