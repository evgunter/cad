//! **An edge stated against a wall's boundary column is carried on the
//! column run back, whatever the wall's knots.**
//!
//! `fixtures/reversed-column/against_column.step` is the re-timed
//! straight seam of `fixtures/retimed-seam/seam_spline.step` on walls
//! with `knots_v = (0, 0, 0, 0.3, 1, 1, 1)`, the seam `#93` printed from
//! its top vertex to its bottom one on the knots
//! `(0, 0, 0, 0.7, 1, 1, 1)` (its generator sits beside it). No
//! reflection about `[0, 1]` relates those two vectors in `f64`:
//! `fl(0.3) + fl(0.7)` is not 1. The column run back through 0
//! (`geom::NurbsCurve3::reversed`) is exact on any knots, so the seam is
//! carried on it, on `[−1, 0]`, with the wall's `v` at carrier
//! parameter `t` being `−t`.
//!
//! Without that candidate the seam falls through the iso rung and the
//! import refuses at the Intersection lane.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom::{Curve3, Surface};
use geom_brep::{ChartAxis, EdgeDescription};
use geom_core::Tol;
use geom_core::spline::KnotVector;
use step_import::{ImportOptions, NormalizationKind, StepImport, import_step};
use topo::Pcurve;

/// The seam's `EDGE_CURVE`.
const SEAM: u64 = 93;

#[test]
fn the_seam_against_its_column_is_carried_on_the_reflected_column() {
    let path = format!(
        "{}/tests/fixtures/reversed-column/against_column.step",
        env!("CARGO_MANIFEST_DIR")
    );
    let text = std::fs::read_to_string(path).unwrap();
    let StepImport::Solid {
        body,
        normalizations,
        ..
    } = import_step(&text, &ImportOptions::default(), Tol::witness())
        .unwrap_or_else(|e| panic!("the loft imports: {}", e.render()))
    else {
        panic!("the loft is a solid")
    };
    assert!(
        normalizations
            .iter()
            .any(|n| n.face == SEAM && matches!(n.kind, NormalizationKind::CarrierBuilt { .. })),
        "the seam's built carrier is not the printed one, and is reported: {normalizations:?}"
    );

    assert_eq!(
        (
            body.faces().count(),
            body.edges().count(),
            body.vertices().count()
        ),
        (6, 12, 8),
        "the file's own census (faces, edges, vertices)"
    );

    // The one edge whose carrier lives on a negative domain.
    let mut seams = body.edges().filter_map(|(_, e)| {
        let curve = body
            .get_curve_geom(e.curve)
            .and_then(topo::CurveGeom::certified)?;
        match curve.carrier() {
            Curve3::Nurbs(n) if n.knot_values().domain().0 < 0.0 => Some(curve),
            _ => None,
        }
    });
    let seam = seams
        .next()
        .expect("one seam is carried on a column run back");
    assert!(seams.next().is_none(), "and only one");
    let Curve3::Nurbs(carrier) = seam.carrier() else {
        unreachable!()
    };
    let EdgeDescription::Chart(chart) = seam.description() else {
        panic!(
            "the seam is described on its wall: {:?}",
            seam.description()
        )
    };
    let Ok(Surface::Nurbs(wall)) = body.get_surface(chart.surface) else {
        panic!("the seam's wall is a spline chart")
    };

    let knots_v = wall.knot_values_v();
    assert_eq!(
        knots_v.values(),
        &[0.0, 0.0, 0.0, 0.3, 1.0, 1.0, 1.0],
        "the wall keeps the file's knots"
    );
    let kv = KnotVector::clamped(knots_v.values().to_vec(), knots_v.degree()).unwrap();
    assert!(
        !kv.is_reflection_of(&kv),
        "which are not their own reflection about [0, 1]"
    );
    let bits = |v: &[f64]| v.iter().map(|x| x.to_bits()).collect::<Vec<_>>();
    assert_eq!(
        bits(carrier.knot_values().values()),
        bits(knots_v.negated().values()),
        "the carrier's knots are the wall's reflected through 0, bit for bit"
    );
    assert_eq!(seam.params(), (-1.0, 0.0), "over the whole column");

    let Pcurve::IsoLine { line, at0, rate } = &*chart.pcurve else {
        panic!("a column's image is an iso line: {:?}", chart.pcurve)
    };
    let (u0, u1) = wall.knot_values_u().domain();
    assert!(
        line.axis == ChartAxis::U && (line.value == u0 || line.value == u1),
        "on a boundary column: {line:?}"
    );
    assert_eq!(
        (*at0, *rate),
        (0.0, -1.0),
        "the wall's v at carrier parameter t is −t, with no rounding to hold"
    );
    for t in [-1.0, -0.7, -0.5, -0.3, -0.1, 0.0] {
        let (on_carrier, on_wall) = (carrier.eval(t), wall.eval(line.value, -t));
        let gap = (on_carrier - on_wall).norm();
        assert!(
            gap <= 1e-14,
            "at t = {t} the carrier is the wall's column at v = {}: gap {gap:e}",
            -t
        );
    }
    assert_eq!(
        topo::validate_geometric(&*body, Tol::witness()),
        Ok(()),
        "tier 3 re-certifies the imported body, the reversed image included"
    );
}
