//! **A cap moved beside a tapered loft wall meets it along the wall's own
//! row, and the moved rim is stated as that iso.**
//!
//! A loft between parallel, differently scaled sections has every
//! control row level in the caps' normal, so a cap plane moved along its
//! normal cuts each wall along the wall's row at the new level, a curve
//! known in advance (`docs/DESIGN.md` \[edges\]). The offset door derives
//! the moved rim as the section (the wall does not hold the move) and
//! states it as the wall's iso, on the whole row, as the import states
//! the same section (`step-import` `level_iso`). The rim split at its
//! middle leaves two isos on one chart line, and the body finishes.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Point2, Tol};
use profile::test_support::bulge_loop;
use sweep::test_support::stacked_at;
use topo::construction::Construct;

fn tol() -> Tol {
    Tol::witness()
}

/// A square of half-width `s` with a quarter-circle bulge on its `+x`
/// side: its lofted `+x` wall is rational, and its rows are arcs.
fn arc_section(s: f64) -> sweep::Section {
    let v = |x: f64, y: f64, bulge: f64| (Point2::new(x * s, y * s), bulge);
    vec![bulge_loop(vec![
        v(-1.0, -1.0, 0.0),
        // tan(π/8): a quarter-circle bulge-out.
        v(1.0, -1.0, 0.4142135623730951),
        v(1.0, 1.0, 0.0),
        v(-1.0, 1.0, 0.0),
    ])]
}

/// The edges that are a NURBS wall's iso (a `Chart` edge on a spline
/// chart with an `IsoLine` image) and lie at height `z`, and those that
/// are a section of two surfaces there.
fn rims_at(body: &topo::Body<f64>, z: f64) -> (Vec<topo::EdgeKey>, usize) {
    let (mut isos, mut sections) = (Vec::new(), 0);
    for (k, e) in body.edges() {
        let Some(topo::CurveGeom::Certified(c)) = body.get_curve_geom(e.curve) else {
            continue;
        };
        if (c.mid_point().z - z).abs() > 1e-9 {
            continue;
        }
        match c.description() {
            geom_brep::EdgeDescription::Chart(chart)
                if matches!(body.get_surface(chart.surface), Ok(geom::Surface::Nurbs(_)))
                    && matches!(*chart.pcurve, geom_brep::Pcurve::IsoLine { .. }) =>
            {
                isos.push(k);
            }
            geom_brep::EdgeDescription::Intersection { .. } => sections += 1,
            _ => {}
        }
    }
    (isos, sections)
}

#[test]
fn a_moved_cap_beside_a_tapered_wall_is_the_walls_iso() {
    let mut body = sweep::test_support::loft_body_on_nets::<f64>(
        &[arc_section(1.0), arc_section(0.9), arc_section(0.8)],
        &stacked_at(&[0.0, 1.0, 2.0]),
        &sweep::LoftMatch::InOrder,
        2,
        tol(),
    )
    .expect("the tapered loft builds")
    .body
    .into_body();
    let cap = body
        .faces()
        .map(|(k, _)| k)
        .find(|&f| {
            matches!(body.face_surface(f), Ok(geom::Surface::Plane { frame, .. })
                if (frame.origin().z - 2.0).abs() < 1e-9)
        })
        .expect("the loft has its top cap");
    topo::replace_face_offset(&mut body, cap, -0.25, tol(), geom_core::WorkAllowance::ONE)
        .expect("the top cap moves inward");
    let (isos, sections) = rims_at(&body, 1.75);
    assert_eq!(
        (isos.len(), sections),
        (4, 0),
        "each moved rim is its wall's iso at the cap's new level"
    );
    // The curved wall's rim, split at its middle: both halves keep the
    // row, so the wall's side is one chart line and the body finishes.
    let curved = isos
        .iter()
        .copied()
        .find(|&e| {
            let Some(topo::CurveGeom::Certified(c)) =
                body.get_curve_geom(body.get_edge(e).unwrap().curve)
            else {
                return false;
            };
            c.mid_point().x > 1.0
        })
        .expect("the bulged wall's moved rim");
    let Some(topo::CurveGeom::Certified(c)) =
        body.get_curve_geom(body.get_edge(curved).unwrap().curve)
    else {
        panic!("the moved rim is certified");
    };
    let (t0, t1) = c.params();
    body.split_edge(curved, 0.5 * (t0 + t1), tol())
        .expect("the moved rim splits");
    assert_eq!(
        rims_at(&body, 1.75).0.len(),
        5,
        "both halves of the split rim are the wall's iso"
    );
    topo::finish(topo::Built::of(body), tol()).expect("the moved, split loft finishes");
}
