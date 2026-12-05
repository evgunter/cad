//! Review probe (not for merge): the bodies the PR says newly build are
//! held to inclusion-exclusion on their certified volumes.
#![allow(clippy::expect_used, clippy::panic, clippy::unwrap_used)]

use geom_core::{Band, Point3, Tol, Vec3};
use topo::test_support::{finished, mapped_cube, prism, wedge_on_a_block_top};
use topo::{AtRestBody, BooleanResult};

fn vol(b: &AtRestBody<f64>, tol: Tol) -> f64 {
    topo::test_support::volume_at("v", b, tol, 1e-7).volume
}

fn vol_of(r: Result<BooleanResult<f64>, topo::BooleanError>, tol: Tol, what: &str) -> f64 {
    match r {
        Ok(BooleanResult::Body(bb)) => {
            topo::validate_geometric(&bb.body, tol).unwrap_or_else(|e| panic!("{what}: tier 3 {e:?}"));
            vol(&bb.body, tol)
        }
        Ok(_) => 0.0,
        Err(e) => panic!("{what}: refused {e:?}"),
    }
}

/// Every op of `x` and `y` in both orders, and inclusion-exclusion.
fn check(label: &str, x: &AtRestBody<f64>, y: &AtRestBody<f64>, tol: Tol) {
    let (vx, vy) = (vol(x, tol), vol(y, tol));
    let u1 = vol_of(topo::union(x, y, tol), tol, &format!("{label} x∪y"));
    let u2 = vol_of(topo::union(y, x, tol), tol, &format!("{label} y∪x"));
    let i1 = vol_of(topo::intersect(x, y, tol), tol, &format!("{label} x∩y"));
    let i2 = vol_of(topo::intersect(y, x, tol), tol, &format!("{label} y∩x"));
    let d1 = vol_of(topo::subtract(x, y, tol), tol, &format!("{label} x∖y"));
    let d2 = vol_of(topo::subtract(y, x, tol), tol, &format!("{label} y∖x"));
    println!("VOL {label}: x {vx:.9} y {vy:.9} ∪ {u1:.9}/{u2:.9} ∩ {i1:.9}/{i2:.9} x∖y {d1:.9} y∖x {d2:.9}");
    let e = 1e-6 * (vx + vy);
    assert!((u1 - u2).abs() < e && (i1 - i2).abs() < e, "{label}: order");
    assert!((u1 + i1 - vx - vy).abs() < e, "{label}: ∪ + ∩ = x + y");
    assert!((d1 - (vx - i1)).abs() < e, "{label}: x∖y = x − ∩");
    assert!((d2 - (vy - i1)).abs() < e, "{label}: y∖x = y − ∩");
}

#[test]
fn review_the_newly_built_bodies_hold_inclusion_exclusion() {
    let tol = Tol::witness();
    let band = Band::linear(tol).expect("band");
    // The wedge rows at k = ±0.5.
    for opening in [2.0, 5.0, 20.0, 60.0, 90.0] {
        for k in [0.5, -0.5] {
            for (pose, h, d) in [("standing", 1.0, 0.0), ("sunk", 0.5, 0.5)] {
                let (block, tool) = wedge_on_a_block_top(opening, k * band.zero(), h, d, tol);
                let (block, tool) = (finished("block", block, tol), finished("tool", tool, tol));
                check(&format!("wedge {pose} {opening}° k={k}"), &block, &tool, tol);
            }
        }
    }
    // The hundred-deep slab and tool.
    for k in [0.5, -0.5] {
        let theta = k * band.zero();
        let slab = prism::<f64>(&[(0.0, 0.0), (1.0, 0.01), (2.0, 0.0), (2.0, 100.0), (0.0, 100.0)], 1.0, tol).body;
        let corner = Point3::new(1.0, 0.01, 1.0);
        let rise = move |x: f64, y: f64| Vec3::new(x, y, theta * y);
        let tool = mapped_cube(move |u, v, w| corner + rise(0.5, 0.5) * u + rise(-0.5, 0.5) * v + Vec3::new(0.0, 0.0, 1.0) * w, tol);
        let (slab, tool) = (finished("slab", slab, tol), finished("tool", tool, tol));
        check(&format!("hundred-deep k={k}"), &slab, &tool, tol);
    }
}
