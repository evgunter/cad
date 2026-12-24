//! **Two cylinders end to end, the upper one's axis off the lower's**
//! (`crates/topo/README.md`, `[topo.one-record.boolean]`).
//!
//! A cylinder of radius 1 from `z = 0` to `2`, and one from `z = 2` to
//! `3` whose axis stands `k·ε` off. The two meet on the plane `z = 2`,
//! the lower's top against the upper's bottom, and their walls touch
//! along that circle.

#![allow(clippy::expect_used, clippy::panic)]

use geom_core::{Point2, Tol};
use sweep::test_support::{cylinder_of_arcs_at, finished};
use topo::{AtRestBody, BooleanError, BooleanResult};

fn tol() -> Tol {
    Tol::witness()
}

fn pair(k: f64) -> [AtRestBody<f64>; 2] {
    let e = tol().eps();
    let lower = cylinder_of_arcs_at(4, 1.0, Point2::new(0.0, 0.0), 0.0, 2.0, tol());
    let upper = cylinder_of_arcs_at(4, 1.0, Point2::new(k * e, 0.0), 2.0, 1.0, tol());
    [
        finished("lower", lower, tol()),
        finished("upper", upper, tol()),
    ]
}

type Op = fn(&AtRestBody<f64>, &AtRestBody<f64>, Tol) -> Result<BooleanResult<f64>, BooleanError>;

const OPS: [(&str, Op); 3] = [
    ("∪", |a, b, t| topo::union(a, b, t)),
    ("∖", |a, b, t| topo::subtract(a, b, t)),
    ("∩", |a, b, t| topo::intersect(a, b, t)),
];

/// **Within the band they build; past it the rim refuses.** At `0.3ε`
/// and `0.9ε` every operation in both orders builds at its volume (`∪`
/// 3π, lower ∖ upper 2π, upper ∖ lower π, `∩` empty), tier 3 green: the
/// two walls are read where they stand, each on its own record, and the
/// caps' pair is glued. At `3ε` each refuses at the rim circle's centre
/// (`Coincidence(Rim)`), in band. Red where the upper wall is moved onto
/// the lower's description before the sections are read (it then meets
/// its own rim `0.9ε` off and escalates at the sectors), or where an
/// offset past the band builds.
#[test]
fn coaxial_cylinders_end_to_end_build_within_the_band_and_refuse_past_it() {
    use std::f64::consts::PI;
    for k in [0.3, 0.9] {
        let [lower, upper] = pair(k);
        for (name, op) in OPS {
            for (order, a, b, want) in [
                ("lower·upper", &lower, &upper, [3.0 * PI, 2.0 * PI, 0.0]),
                ("upper·lower", &upper, &lower, [3.0 * PI, PI, 0.0]),
            ] {
                let want = match name {
                    "∪" => want[0],
                    "∖" => want[1],
                    _ => want[2],
                };
                let got = match op(a, b, tol()) {
                    Ok(BooleanResult::Body(bb)) => {
                        topo::validate_geometric(&bb.body, tol())
                            .unwrap_or_else(|e| panic!("k = {k}, {order} {name}: tier 3: {e:?}"));
                        topo::test_support::volume_at(name, &bb.body, tol(), tol().eps()).volume
                    }
                    Ok(_) => 0.0,
                    Err(e) => panic!("k = {k}, {order} {name}: builds: {e:?}"),
                };
                assert!(
                    (got - want).abs() <= 1e-6_f64.max(10.0 * tol().eps()) * 3.0 * PI,
                    "k = {k}, {order} {name}: volume {got}, want {want}"
                );
            }
        }
    }
    let [lower, upper] = pair(3.0);
    for (name, op) in OPS {
        for (order, a, b) in [
            ("lower·upper", &lower, &upper),
            ("upper·lower", &upper, &lower),
        ] {
            let r = op(a, b, tol());
            assert!(
                matches!(
                    r.as_ref().err().and_then(BooleanError::escalated),
                    Some((
                        topo::BooleanDecision::Coincidence(topo::Coincide::Rim, _),
                        _
                    ))
                ),
                "k = 3, {order} {name}: refuses at the rim: {:?}",
                r.map(|_| ())
            );
        }
    }
}
