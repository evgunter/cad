//! REVIEW PROBES (PR 8558, reviewer B). Not for merge.
//!
//! Revolved bodies whose sphere or cone faces are seamed and close in the
//! chart, each asked `clearance::embedded` over every face, at f64 and
//! Interval. Run with `TMP_OLD=1` to read the arm as main had it.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Band, Bounds, CertifiedBounds, Decide, Interval, Point2, Tol, Vec2};
use profile::{Profile, SketchPlane};
use sweep::{Revolution, RevolveAxis, revolve};
use topo::clearance::{Budgets, DEFAULT_MAX_CELL_DEPTH, Embedding};

fn tol() -> Tol {
    Tol::witness()
}

trait Scalar:
    Decide
    + Bounds
    + CertifiedBounds
    + topo::CertifiedPolicy
    + topo::AtRestPolicy<Finished = topo::AtRestBody<Self>>
{
}
impl<
    T: Decide
        + Bounds
        + CertifiedBounds
        + topo::CertifiedPolicy
        + topo::AtRestPolicy<Finished = topo::AtRestBody<T>>,
> Scalar for T
{
}

fn revolved<T: Scalar>(chain: &[((f64, f64), f64)], rev: Revolution<T>) -> Option<topo::AtRestBody<T>> {
    let lp = profile::test_support::bulge_loop(
        chain
            .iter()
            .map(|&((x, y), b)| (Point2::new(x, y).map(T::from_f64), T::from_f64(b)))
            .collect(),
    );
    let profile = Profile::new(SketchPlane::<T>::xy(), vec![lp])
        .validate(tol())
        .ok()?;
    let axis = RevolveAxis {
        origin: Point2::new(0.0, 0.0).map(T::from_f64),
        dir: Vec2::new(0.0, 1.0).map(T::from_f64),
    };
    let built = revolve(&profile, axis, rev, tol()).ok()?.body;
    sweep::test_support::taken::<T>(built, tol()).ok()
}

fn ask<T: Scalar>(name: &str, body: &topo::AtRestBody<T>) -> Embedding {
    let faces = body.faces().map(|(k, _)| k).collect();
    let t = std::time::Instant::now();
    let report = topo::clearance::embedded(
        &body.geometric(),
        faces,
        Band::linear(tol()).unwrap(),
        Budgets {
            max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
            max_cell_pairs: 65_536,
        },
    );
    println!(
        "[probe] old={} {} {name}: {:?} discharged {} splits {} ms {}",
        std::env::var_os("TMP_OLD").is_some(),
        std::any::type_name::<T>(),
        report.verdict,
        report.receipt.discharged,
        report.receipt.splits,
        t.elapsed().as_millis()
    );
    report.verdict
}

/// `(name, profile chain)`: all valid closed profiles right of the axis.
fn shapes() -> Vec<(String, Vec<((f64, f64), f64)>)> {
    let q = |a: f64| (a / 4.0).tan();
    let mut out: Vec<(String, Vec<((f64, f64), f64)>)> = vec![
        // A ball: one face holding both poles, its seam pole to pole.
        (
            "ball".into(),
            vec![((0.0, -1.0), q(core::f64::consts::PI)), ((0.0, 1.0), 0.0)],
        ),
        // A lemon: one spindle-sheet face, its seam apex to apex.
        (
            "lemon".into(),
            vec![((0.0, -1.0), q(2.0 * (1.0f64).atan2(0.5))), ((0.0, 1.0), 0.0)],
        ),
        // A lemon cut flat: a spindle face reaching one apex.
        (
            "half lemon".into(),
            vec![
                ((0.0, 0.0), 0.0),
                ((1.25f64.sqrt() - 0.5, 0.0), q((1.0f64).atan2(0.5))),
                ((0.0, 1.0), 0.0),
            ],
        ),
        // A cone with its apex: the cone face reaches the apex.
        (
            "apex cone".into(),
            vec![((0.0, 0.0), 0.0), ((1.0, 0.0), 0.0), ((0.0, 1.0), 0.0)],
        ),
        // An inverted cone (apex down, into a plane top).
        (
            "apex down cone".into(),
            vec![((0.0, 0.0), 0.0), ((1.0, 1.0), 0.0), ((0.0, 1.0), 0.0)],
        ),
        // A sphere zone between two planes, no pole on it.
        (
            "zone".into(),
            vec![
                ((0.0, -0.6), 0.0),
                ((0.8, -0.6), q(core::f64::consts::FRAC_PI_2)),
                ((0.6, 0.8), 0.0),
                ((0.0, 0.8), 0.0),
            ],
        ),
        // A cylinder under a hemisphere: tangent.
        (
            "capsule half".into(),
            vec![
                ((0.0, 0.0), 0.0),
                ((0.5, 0.0), 0.0),
                ((0.5, 0.6), q(core::f64::consts::FRAC_PI_2)),
                ((0.0, 1.1), 0.0),
            ],
        ),
        // A dimple: a concave cap reaching its sphere's south pole.
        (
            "dimple".into(),
            vec![
                ((0.0, 0.0), 0.0),
                ((1.0, 0.0), 0.0),
                ((1.0, 1.0), -q(core::f64::consts::FRAC_PI_4)),
                ((0.0, 1.0 - (2.0f64.sqrt() - 1.0)), 0.0),
            ],
        ),
    ];
    // Sphere on sphere at a shallow crease: a unit lower hemisphere, then
    // a cap of a sphere a gap wider through its equator.
    for gap in [1e-9, 1e-6, 1e-4] {
        let rho: f64 = 1.0 + gap;
        let polar = (1.0 / rho).asin();
        let rise = rho * (1.0 - polar.cos());
        out.push((
            format!("bowl under a near dome gap {gap:e}"),
            vec![
                ((0.0, -1.0), q(core::f64::consts::FRAC_PI_2)),
                ((1.0, 0.0), q(polar)),
                ((0.0, rise), 0.0),
            ],
        ));
        // A cylinder under a cone frustum at a shallow crease: the cone
        // face is a seamed zone, no apex on it.
        let th = gap.sqrt();
        out.push((
            format!("cylinder under a steep frustum gap {gap:e}"),
            vec![
                ((0.0, 0.0), 0.0),
                ((0.5, 0.0), 0.0),
                ((0.5, 0.6), 0.0),
                ((0.5 - th, 1.6), 0.0),
                ((0.0, 1.6), 0.0),
            ],
        ));
        // A cone under a near-tangent sphere cap (dome on a cone frustum).
        let r = 0.5;
        let rho2 = r + gap;
        let polar2 = (r / rho2).asin();
        let rise2 = rho2 * (1.0 - polar2.cos());
        out.push((
            format!("dome on a cylinder, upside down gap {gap:e}"),
            vec![
                ((0.0, -rise2), q(polar2)),
                ((r, 0.0), 0.0),
                ((r, 0.6), 0.0),
                ((0.0, 0.6), 0.0),
            ],
        ));
    }
    out
}

fn run<T: Scalar>(scalar: &str) {
    let mut bad = Vec::new();
    for (name, chain) in shapes() {
        for rev in [Revolution::<T>::Full] {
            let Some(body) = revolved::<T>(&chain, rev) else {
                println!("[probe] {scalar} {name}: not built");
                continue;
            };
            let v = ask(&name, &body);
            if v != Embedding::Embedded {
                bad.push(format!("{name}: {v:?}"));
            }
        }
    }
    println!("[probe-summary] {scalar} old={} refused: {bad:#?}", std::env::var_os("TMP_OLD").is_some());
}

#[test]
fn review_b_seamed_faces_at_f64() {
    run::<f64>("f64");
}

#[test]
fn review_b_seamed_faces_at_interval() {
    run::<Interval>("Interval");
}
