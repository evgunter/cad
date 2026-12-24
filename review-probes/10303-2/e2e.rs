//! Review probe for PR 10303 (see e2e_common.rs).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::print_stdout, missing_docs)]
#[path = "e2e_common.rs"]
mod common;
use common::*;

fn wanted(name: &str) -> bool {
    std::env::var("PROBE_ONLY").map_or(true, |w| name.contains(&w))
}

/// Every scenario, each op, both operand orders.
#[test]
fn booleans_both_orders() {
    for (name, a, b) in scenarios() {
        if !wanted(name) { continue; }
        let (fa, fb) = (fin("a", a), fin("b", b));
        for (opn, op) in ops() {
            for (ord, x, y) in [("ab", &fa, &fb), ("ba", &fb, &fa)] {
                let t0 = std::time::Instant::now();
                let (line, _) = run(op, x, y);
                println!("RESULT {name} {opn} {ord}: {line} [{:.1}s]", t0.elapsed().as_secs_f64());
            }
        }
    }
}

/// Nested and repeated: (ball ∪ rod) − cross rod, ((ball − rod) − cross rod) ∩ ball2,
/// and a result moved rigidly and finished again.
#[test]
fn nested_and_moved() {
    let ball = fin("ball", common::ball(1.0, (0.0, 0.0, 0.0)));
    let rz = fin("rz", rod(0.1, 0.0, 0.3, -2.0, 4.0, 1));
    let y = geom_core::Vec3::unit_y();
    let o = geom_core::Vec3::new(0.0, 0.0, 0.0);
    let rx = fin("rx", turned(&rod(0.0, 0.0, 0.25, -2.0, 4.0, 1), y, core::f64::consts::FRAC_PI_2, geom_core::Vec3::new(0.0, 0.2, 0.1)));
    let b2 = fin("b2", common::ball(0.8, (0.5, 0.2, 0.3)));
    let all = ops();
    let (u, s, i) = (all[0].1, all[1].1, all[2].1);
    let (l1, u1) = run(u, &ball, &rz);
    println!("NESTED ball∪rz: {l1}");
    if let Some(u1) = u1 {
        let (l, r) = run(s, &u1, &rx);
        println!("NESTED (ball∪rz)−rx: {l}");
        if let Some(r) = r {
            let (l, _) = run(i, &r, &b2);
            println!("NESTED ((ball∪rz)−rx)∩b2: {l}");
            let (l, _) = run(u, &r, &b2);
            println!("NESTED ((ball∪rz)−rx)∪b2: {l}");
        }
        let (l, _) = run(u, &u1, &rz);
        println!("NESTED (ball∪rz)∪rz again: {l}");
        let (l, _) = run(s, &u1, &rz);
        println!("NESTED (ball∪rz)−rz: {l}");
    }
    let (l2, s1) = run(s, &ball, &rz);
    println!("NESTED ball−rz: {l2}");
    if let Some(s1) = s1 {
        let (l, r) = run(s, &s1, &rx);
        println!("NESTED (ball−rz)−rx: {l}");
        if let Some(r) = r {
            let (l, _) = run(i, &r, &b2);
            println!("NESTED ((ball−rz)−rx)∩b2: {l}");
        }
        // moved: every edge's carrier changes content, so every door derives on its own span.
        let moved = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let m = turned(&topo::Body::clone(&s1), geom_core::Vec3::new(0.6, 0.0, 0.8), 0.7, geom_core::Vec3::new(0.3, -0.2, 0.5));
            describe(&fin("moved", m))
        }));
        println!("MOVED (ball−rz) turned and finished: {}", moved.unwrap_or_else(|p| format!("PANIC {}", short(&p.downcast_ref::<String>().cloned().unwrap_or_default()))));
    }
}

/// Every scenario's results, moved rigidly and finished again (each edge then derives at its own door).
#[test]
fn results_survive_a_rigid_move() {
    for (name, a, b) in scenarios() {
        if !wanted(name) { continue; }
        let (fa, fb) = (fin("a", a), fin("b", b));
        for (opn, op) in ops() {
            let (_, body) = run(op, &fa, &fb);
            let Some(body) = body else { continue };
            let moved = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                let m = turned(&topo::Body::clone(&body), geom_core::Vec3::new(0.6, 0.0, 0.8), 0.7, geom_core::Vec3::new(0.3, -0.2, 0.5));
                let f = fin("moved", m);
                let t = tol();
                format!("{:.9}", topo::mass_properties(&f, t, topo::test_support::pinned_resolution(t)).map(|m| m.enclosure.volume).unwrap_or(f64::NAN))
            }));
            let line = match moved {
                Ok(v) => format!("ok vol {v}"),
                Err(p) => format!("PANIC {}", short(&p.downcast_ref::<String>().cloned().unwrap_or_default())),
            };
            println!("MOVED {name} {opn}: {line}");
        }
    }
}
