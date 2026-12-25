//! VERBS-SHELLFIX PR-2a R2 probe, interval lane: the simultaneous door
//! instantiated at the certified scalar. No shipped row does this — the
//! f64-typed suites never instantiate `offset_planes_together` at
//! `T = Interval`. This row does, on a box and on an oblique
//! hexagonal prism, and reads the volume enclosure.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::common::interval::p2;
use geom::Surface;
use geom_core::test_support::RawEnds as _;
use geom_core::{Band, Interval, Real, Tol};
use profile::{Profile, SketchPlane, test_support::bulge_loop};
use sweep::ExtrudeSide;
use sweep::{Extrusion, extrude};
use topo::{Body, ChartMove};

fn prism(pts: &[(f64, f64)], h: f64) -> Body<Interval> {
    let lp = bulge_loop(
        pts.iter()
            .map(|&(x, y)| (p2(x, y), Interval::from_f64(0.0)))
            .collect(),
    );
    let profile = Profile::new(SketchPlane::<Interval>::xy(), vec![lp])
        .validate(Tol::witness())
        .expect("a polygon is a valid profile");
    extrude(
        &profile,
        Extrusion::Distance {
            depth: Interval::from_f64(h),
            side: ExtrudeSide::Along,
        },
        Tol::witness(),
    )
    .expect("a polygon extrudes")
    .body
    .into_body()
}

/// The door at `T = Interval`, on a box: every corner solve, every
/// concurrence margin and the conditioning meter decided from interval
/// enclosures. The result's volume enclosure must contain the exact
/// inset volume `1.5 · 2.5 · 3.5`.
#[test]
fn interval_offset_planes_together_box() {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let mut body = prism(&[(0.0, 0.0), (2.0, 0.0), (2.0, 3.0), (0.0, 3.0)], 4.0);
    let centroid = (1.0, 1.5, 2.0);
    let mut moves: Vec<ChartMove<Interval>> = Vec::new();
    for (k, _) in body.faces() {
        let Ok(Surface::Plane { frame, .. }) = body.face_surface(k) else {
            panic!("a box is planes");
        };
        let (origin, normal) = (frame.origin(), frame.axis());
        let toward_inside = normal.x.lo() * (centroid.0 - origin.x.lo())
            + normal.y.lo() * (centroid.1 - origin.y.lo())
            + normal.z.lo() * (centroid.2 - origin.z.lo());
        let signed = if toward_inside > 0.0 { 0.25 } else { -0.25 };
        moves.push(ChartMove {
            faces: vec![k],
            distance: Interval::from_f64(signed),
        });
    }
    topo::offset_planes_together(&mut body, &moves, band, tol)
        .expect("the interval box inset builds");
    let props = topo::mass_properties(
        &topo::test_support::finished("the measured body", topo::Body::clone(&body), tol),
        tol,
        topo::test_support::pinned_resolution(tol),
    )
    .expect("interval props");
    let (lo, hi) = (
        props.enclosure.volume_bracket().lo(),
        props.enclosure.volume_bracket().hi(),
    );
    println!("[r2a-interval] box inset volume enclosure [{lo}, {hi}]");
    assert!(
        lo <= 13.125 && 13.125 <= hi,
        "the enclosure contains the exact inset volume"
    );
}

/// The oblique corner at `T = Interval`: the hexagonal prism the class
/// was measured on, through the same door. A corner solved from
/// interval plane data carries its own conditioning honestly — the
/// meter, the concurrence residual and the edge-agreement gap all
/// classify interval margins, and any straddle escalates rather than
/// guesses.
#[test]
fn interval_offset_planes_together_hexagon() {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let r = 0.2;
    let t = 0.02;
    let hex: Vec<(f64, f64)> = (0..6)
        .map(|i| {
            let a = core::f64::consts::TAU * f64::from(i) / 6.0;
            (r * a.cos(), r * a.sin())
        })
        .collect();
    let mut body = prism(&hex, 0.25);
    let mut moves: Vec<ChartMove<Interval>> = Vec::new();
    for (k, _) in body.faces() {
        let Ok(Surface::Plane { frame, .. }) = body.face_surface(k) else {
            panic!("a hexagonal prism is planes");
        };
        let (origin, normal) = (frame.origin(), frame.axis());
        let toward_inside = normal.x.lo() * (0.0 - origin.x.lo())
            + normal.y.lo() * (0.0 - origin.y.lo())
            + normal.z.lo() * (0.125 - origin.z.lo());
        let signed = if toward_inside > 0.0 { t } else { -t };
        moves.push(ChartMove {
            faces: vec![k],
            distance: Interval::from_f64(signed),
        });
    }
    match topo::offset_planes_together(&mut body, &moves, band, tol) {
        Ok(_) => {
            let props = topo::mass_properties(
                &topo::test_support::finished("the measured body", topo::Body::clone(&body), tol),
                tol,
                topo::test_support::pinned_resolution(tol),
            )
            .expect("interval props");
            let (lo, hi) = (
                props.enclosure.volume_bracket().lo(),
                props.enclosure.volume_bracket().hi(),
            );
            println!("[r2a-interval] hexagon inset volume enclosure [{lo}, {hi}]");
            // The inset solid: hexagon of circumradius r − 2t/√3 over
            // height 0.25 − 2t (the acceptance's own closed form, seen
            // from the cavity side).
            let s3 = 3.0_f64.sqrt();
            let want = 1.5 * s3 * (r - 2.0 * t / s3).powi(2) * (0.25 - 2.0 * t);
            assert!(
                lo <= want && want <= hi,
                "the enclosure contains the exact inset volume {want}"
            );
        }
        Err(e) => println!(
            "[r2a-interval] hexagon inset: refused/escalated, {e_at}",
            e_at = e.render(geom_brep::recourse::Reading::Build)
        ),
    }
}
