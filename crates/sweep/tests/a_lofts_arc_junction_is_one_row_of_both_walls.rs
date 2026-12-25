//! **A loft's walls meet along one row of both their charts**, where the
//! profile's segments meet at an arc's end: the two walls are skinned
//! through one column of the sections' corner points, so a tangency
//! between arcs that meet G1 is read over the whole edge by the
//! shared-row method (C7). An arc's own end is its evaluation, which
//! lands on the stored vertex only to the rotation's rounding (these
//! arcs) or, for a table arc, within the tolerance band, so a skin that
//! took each strip's end as it stood would hold two rows apart, which no
//! identity reads, and the junction would stay unread and unmarked. A lens's tips, creases
//! between arcs, read as creases. Every junction is stated as that row of
//! both walls (D2's structural selector), so its edge certificate reads
//! the walls' contact along it too. Red where a junction is unmarked, or
//! stated on one wall, or the body refuses.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Point2, Tol};
use profile::test_support::bulge_loop;
use sweep::test_support::{arc_polygon, stacked_at};
use topo::{Body, ContactMark};

/// A loft at v-degree 2 through three sections of `scales` times the
/// loop `vertices`, at `z = 0, 1, 2`.
fn lofted(vertices: &[(Point2<f64>, f64)], scales: [f64; 3]) -> Body<f64> {
    let sections: Vec<sweep::Section> = scales
        .iter()
        .map(|&k| {
            vec![bulge_loop(
                vertices
                    .iter()
                    .map(|&(p, bulge)| (Point2::new(k * p.x, k * p.y), bulge))
                    .collect(),
            )]
        })
        .collect();
    sweep::loft_body::<f64>(
        &sections,
        &stacked_at(&[0.0, 1.0, 2.0]),
        &sweep::LoftMatch::InOrder,
        2,
        Tol::witness(),
    )
    .expect("the loop lofts")
    .body
    .into_body()
}

/// Every edge's mark, counted: `(smooth, transverse, other)`, a smooth
/// edge a tangency whether or not its jet determines its bend.
fn marks(body: &Body<f64>) -> (usize, usize, Vec<ContactMark>) {
    let tol = Tol::witness();
    assert_eq!(
        topo::validate_geometric(body, tol),
        Ok(()),
        "the loft is legal at rest"
    );
    let marks = topo::contact_marks(body, tol).expect("the body is valid");
    let smooth =
        |m: &ContactMark| matches!(m, ContactMark::Tangent | ContactMark::SmoothUnderdetermined);
    let count = |keep: &dyn Fn(&ContactMark) -> bool| marks.iter().filter(|(_, m)| keep(m)).count();
    let other = marks
        .iter()
        .map(|(_, m)| *m)
        .filter(|m| !smooth(m) && *m != ContactMark::Transverse)
        .collect();
    (
        count(&smooth),
        count(&|m| *m == ContactMark::Transverse),
        other,
    )
}

/// How many of `body`'s edges are stated as a shared row.
fn shared_rows(body: &Body<f64>) -> usize {
    body.edges()
        .filter(|(_, edge)| {
            let curve = body.get_curve_geom(edge.curve).expect("a live curve");
            matches!(
                curve.certified().expect("a certified edge").description(),
                geom_brep::EdgeDescription::Intersection {
                    selector: geom_brep::CurveSelector::Structural(
                        geom_brep::Structural::SharedRow(_)
                    ),
                    ..
                }
            )
        })
        .count()
}

/// A circle of four quarter arcs, swelling between its ends: the four
/// junctions between its walls are smooth, and the eight cap rims
/// creases.
#[test]
fn a_circle_of_arcs_lofts_with_its_junctions_tangent() {
    let body = lofted(&arc_polygon(4, 1.0, Point2::new(0.0, 0.0)), [1.0, 1.4, 1.0]);
    assert_eq!(marks(&body), (4, 8, Vec::new()));
    assert_eq!(
        shared_rows(&body),
        4,
        "each junction is one row of both walls"
    );
}

/// A lens of two arcs of 106° each: its two tips are creases between
/// its walls, as are the eight cap rims; each arc is two sub-arcs, cut
/// into two walls at their smooth joint.
#[test]
fn a_lens_lofts_with_its_tips_creased() {
    let lens = [(Point2::new(1.0, 0.0), 0.5), (Point2::new(-1.0, 0.0), 0.5)];
    let body = lofted(&lens, [1.0, 1.4, 1.0]);
    assert_eq!(marks(&body), (2, 10, Vec::new()));
    assert_eq!(
        shared_rows(&body),
        4,
        "each tip and sub-arc joint is one row of both walls"
    );
}
