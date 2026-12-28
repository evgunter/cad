//! **`Body::split_edge` carries a fitted-grade pcurve row** — a
//! `General` one the mint stores and a `Fitted` one a caller attaches —
//! on a SPLINE chart, at `f64` and at `Interval`.
//!
//! A fitted-grade image is a 2-D NURBS on the carrier's own parameter,
//! and a split keeps the parent's carrier and cuts only its interval
//! (`EdgeCurve::split_specs`). So each child's row is the parent's
//! image over the child's sub-interval, re-certified through the door
//! that stated it, and the pcurve phase of tier 3 reads the split body
//! clean with no caller mint.
//!
//! The fixture is `m8_4_intersection_iso`'s interior-column body: the
//! offset square prism with its flat wall restated as the plane it is,
//! the bowed wall re-charted on a `u`-widened net so the plane × wall
//! seam is an INTERIOR column, which no exact class reaches and the
//! mint stores as U2's `General` image, certified against the pair.
//! Built at each scalar through the public loft; the keys are read off
//! the `f64` build, which the `T` build reproduces (D9).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::common::approx::band;
use geom::{Curve3, NurbsSurface, Surface};
use geom_brep::{EdgeCurveSpec, EdgeDescriptionSpec, PcurveCache, SurfacePair};
use geom_core::spline::KnotVector;
use geom_core::{Point2, Point3, Real, Tol, Vec3};
use profile::SketchPlane;
use profile::test_support::bulge_loop;
use std::sync::Arc;
use topo::LeafBody as _;
use topo::construction::Construct;
use topo::construction::FaceSurface;
use topo::{AtRestPolicy, Body, EdgeKey, FaceKey, HalfEdgeKey, Pcurve, SurfaceKey};

/// `m8_4_intersection_iso`'s `INTERIOR_COLUMN_SCALE`: small enough that
/// the seam's certified sup fits inside every ε the matrix draws.
const SCALE: f64 = 1.0 / 1024.0;

/// The offset square prism: exactly-planar `y = ±SCALE` walls, bowed
/// `x = ±SCALE` walls.
fn prism<T: AtRestPolicy>() -> Body<T> {
    let square = || -> sweep::Section {
        let v = |x: f64, y: f64| (Point2::new(x, y), 0.0);
        vec![bulge_loop(vec![
            v(-SCALE, -SCALE),
            v(SCALE, -SCALE),
            v(SCALE, SCALE),
            v(-SCALE, SCALE),
        ])]
    };
    let places = vec![
        SketchPlane::xy(),
        SketchPlane::xy_at(Point3::new(0.5 * SCALE, 0.0, SCALE)),
        SketchPlane::xy_at(Point3::new(0.0, 0.0, 2.0 * SCALE)),
    ];
    sweep::test_support::loft_body_on_nets::<T>(
        &sweep::test_support::lift_sections::<T>(&[square(), square(), square()]),
        &sweep::test_support::lift_places::<T>(&places, geom_core::Tol::witness()),
        &sweep::LoftMatch::InOrder,
        2,
        Tol::witness(),
    )
    .expect("the offset square prism builds")
    .body
    .into_body()
}

fn he_surface<T: Real>(body: &Body<T>, he: HalfEdgeKey) -> SurfaceKey {
    let lp = body
        .get_loop(body.get_half_edge(he).unwrap().parent_loop)
        .unwrap();
    body.get_face(lp.face).unwrap().surface
}

fn face_on<T: Real>(body: &Body<T>, surface: SurfaceKey) -> FaceKey {
    body.faces()
        .find(|(_, f)| f.surface == surface)
        .expect("the surface has a face")
        .0
}

/// The plane × bowed-wall seam on the `f64` build, as
/// `(edge, flat face, bowed face, half-edge on the bowed side)`.
fn seam_keys() -> (EdgeKey, FaceKey, FaceKey, HalfEdgeKey) {
    let body = prism::<f64>();
    let flat = |k| {
        matches!(body.get_surface(k), Ok(Surface::Nurbs(n))
            if n.control().iter().all(|p| p.y == -SCALE))
    };
    let bowed = |k| {
        matches!(body.get_surface(k), Ok(Surface::Nurbs(n))
            if n.control().iter().any(|p| p.y != -SCALE)
                && n.control().iter().any(|p| p.x.abs() == SCALE))
    };
    for (ek, e) in body.edges() {
        let spline = matches!(
            body.get_curve_geom(e.curve),
            Some(topo::CurveGeom::Certified(c)) if matches!(c.carrier(), Curve3::Nurbs(_))
        );
        let (sp, sm) = (he_surface(&body, e.he_plus), he_surface(&body, e.he_minus));
        if spline && flat(sp) && bowed(sm) {
            return (ek, face_on(&body, sp), face_on(&body, sm), e.he_minus);
        }
        if spline && flat(sm) && bowed(sp) {
            return (ek, face_on(&body, sm), face_on(&body, sp), e.he_plus);
        }
    }
    panic!("the offset square prism has a flat-wall/bowed-wall seam")
}

fn seam_carrier<T: Real>(body: &Body<T>, edge: EdgeKey) -> (Curve3<T>, T, T) {
    let Some(topo::CurveGeom::Certified(c)) =
        body.get_curve_geom(body.get_edge(edge).unwrap().curve)
    else {
        panic!("the seam's carrier is certified")
    };
    let (t0, t1) = c.params();
    (c.carrier().clone(), t0, t1)
}

/// Describes the seam as the intersection of `s1` and `s2`.
fn describe<T: AtRestPolicy>(body: &mut Body<T>, edge: EdgeKey, s1: SurfaceKey, s2: SurfaceKey) {
    let (carrier, t0, t1) = seam_carrier(body, edge);
    body.set_edge_curve(
        edge,
        EdgeCurveSpec {
            description: EdgeDescriptionSpec::Intersection {
                pair: SurfacePair::new(s1, s2),
                selector: geom_brep::CurveSelector::Witness(
                    carrier.eval((t0 + t1) * T::from_f64(0.5)),
                ),
            },
            carrier: geom_brep::StatedCurve::new(carrier),
            param_start: t0,
            param_end: t1,
        },
        Tol::witness(),
    )
    .expect("the seam attaches at every ε this matrix draws");
}

/// The degree-1 `u` net continued one column each way: the face then
/// occupies `u ∈ [1, 2]` of a `[0, 3]` chart, and its seams are
/// interior columns.
fn widened<T: Real + geom_core::SpanLocate>(n: &NurbsSurface<T>) -> Surface<T> {
    let (nu, nv) = n.control_counts();
    assert_eq!(
        (nu, n.knots_u_f64_interim().degree()),
        (2, 1),
        "the loft wall's u span"
    );
    let ku = geom_core::spline::Knots::from(
        KnotVector::clamped(vec![0.0, 0.0, 1.0, 2.0, 3.0, 3.0], 1).unwrap(),
    )
    .fixture_at(T::from_f64);
    let (mut control, mut weights) = (Vec::new(), Vec::new());
    for i in 0..4 {
        for j in 0..nv {
            let (a, b) = (n.control()[j], n.control()[nv + j]);
            control.push(match i {
                0 => a + (a - b),
                1 => a,
                2 => b,
                _ => b + (b - a),
            });
            weights.push(n.held_weights()[if i <= 1 { j } else { nv + j }]);
        }
    }
    Surface::Nurbs(Arc::new(
        NurbsSurface::new(ku, n.knot_values_v().clone(), control, weights).unwrap(),
    ))
}

/// The interior-column body at rest at `T`: the seam's half on the
/// widened chart, its edge, and the chart's key.
fn general_seam_at_rest<T: AtRestPolicy>() -> (Body<T>, HalfEdgeKey, EdgeKey, SurfaceKey) {
    let (edge, flat_face, bowed_face, he) = seam_keys();
    let mut body = prism::<T>();
    let plane = body
        .set_face_surface_unvouched_for_tests(
            flat_face,
            FaceSurface::New {
                surface: Surface::Plane {
                    frame: geom::Frame::new(
                        Point3::new(T::zero(), T::from_f64(-SCALE), T::zero()),
                        Vec3::new(T::zero(), -T::one(), T::zero()),
                        Vec3::new(T::one(), T::zero(), T::zero()),
                    ),
                },
                sense: geom_brep::FaceSense::ALONG,
            },
        )
        .expect("the exactly-planar wall restates as a plane");
    let bowed = body.get_face(bowed_face).unwrap().surface;
    describe(&mut body, edge, plane, bowed);
    let Ok(Surface::Nurbs(net)) = body.get_surface(bowed).cloned() else {
        panic!("the bowed wall is a described NURBS chart")
    };
    let chart = body
        .set_face_surface_unvouched_for_tests(
            bowed_face,
            FaceSurface::New {
                surface: widened(&net),
                sense: geom_brep::FaceSense::ALONG,
            },
        )
        .expect("the wall takes its widened chart");
    // The description must name the chart the face now carries, or the
    // mint finds no mate.
    describe(&mut body, edge, plane, chart);
    topo::mint_pcurves(&mut body, Tol::witness()).expect("the trimmed chart mints at rest");
    assert_eq!(
        he_surface(&body, he),
        chart,
        "the f64 build's seam half lies on the T build's widened chart"
    );
    (body, he, edge, chart)
}

/// Splits `edge` at its midpoint and asserts what the split owes the
/// fitted-grade row `parent_half` holds on `chart`: both halves on the
/// chart keep the parent's image, of the same variant, over their own
/// sub-intervals, with the parent's check-4 certificate, and the pcurve
/// phase of tier 3 reads the split body clean.
fn split_carries<T: AtRestPolicy + geom_core::CertifiedBounds>(
    mut body: Body<T>,
    parent_half: HalfEdgeKey,
    edge: EdgeKey,
    chart: SurfaceKey,
) {
    let parent = body
        .pcurve(parent_half)
        .expect("the parent carries its row");
    let kind = match parent.pcurve() {
        Pcurve::General(_) => "General",
        Pcurve::Fitted(_) => "Fitted",
        other => panic!("the parent's row is fitted-grade: {other:?}"),
    };
    let row = |p: &PcurveCache<T>| {
        let variant = match p.pcurve() {
            Pcurve::General(_) => "General",
            Pcurve::Fitted(_) => "Fitted",
            _ => "other",
        };
        (variant, format!("{:?}", p.pcurve()))
    };
    let image = row(parent);
    // Check 4 reads the whole image against the chart, and a split
    // keeps every input it reads, so each child's bound is the
    // parent's: at the band the parent was certified at, a child is
    // refused there only if its parent is.
    assert_eq!(
        parent.certificate().statement,
        geom_brep::EnvelopeStatement::MapResidualComposite,
        "{kind} @ {}: the parent's row holds a check-4 hull bound",
        T::NAME
    );
    // The check-4 certificate IS the hull bound (`envelope`, with its
    // statement above), compared as its bits.
    let parent_hull = parent.certificate().envelope.to_bits();
    let (t0, t1) = parent.params();
    let t = (t0 + t1) * T::from_f64(0.5);
    let created = body
        .split_edge(edge, t, Tol::witness())
        .unwrap_or_else(|e| panic!("{kind} @ {}: the split refused: {e:?}", T::NAME));
    let mut spans = Vec::new();
    for ek in [edge, created.new_edge] {
        let e = body.get_edge(ek).unwrap();
        for h in [e.he_plus, e.he_minus] {
            if he_surface(&body, h) != chart {
                continue;
            }
            let cache = body.pcurve(h).unwrap_or_else(|| {
                panic!("{kind} @ {}: {h:?} is rowless after the split", T::NAME)
            });
            assert_eq!(
                row(cache),
                image,
                "{kind} @ {}: {h:?} keeps the parent's image",
                T::NAME
            );
            assert_eq!(
                (
                    cache.certificate().statement,
                    cache.certificate().envelope.to_bits()
                ),
                (
                    geom_brep::EnvelopeStatement::MapResidualComposite,
                    parent_hull
                ),
                "{kind} @ {}: {h:?}'s check 4 is the parent's, bit for bit",
                T::NAME
            );
            spans.push(format!("{:?}", cache.params()));
        }
    }
    spans.sort();
    let mut want = vec![format!("{:?}", (t0, t)), format!("{:?}", (t, t1))];
    want.sort();
    assert_eq!(
        spans,
        want,
        "{kind} @ {}: each half's own sub-interval",
        T::NAME
    );
    let findings = topo::pcurves::validate_pcurves(&body, band());
    assert!(
        findings.is_empty(),
        "{kind} @ {}: tier 3's pcurve phase after the split: {findings:?}",
        T::NAME
    );
}

/// The minted `General` row, split.
fn general_row<T: AtRestPolicy + geom_core::CertifiedBounds>() {
    let (body, he, edge, chart) = general_seam_at_rest::<T>();
    assert!(
        matches!(body.pcurve(he).unwrap().pcurve(), Pcurve::Fitted(_)),
        "the mint stores the interior column's fit"
    );
    split_carries(body, he, edge, chart);
}

/// A fit of the same seam, made by the fitted lane's door
/// (`FittedLaneOf::general_image`) and attached as a caller would,
/// split.
fn fitted_row<T: AtRestPolicy + geom_core::CertifiedBounds>() {
    let (mut body, he, edge, chart) = general_seam_at_rest::<T>();
    assert!(
        matches!(body.pcurve(he).unwrap().pcurve(), Pcurve::Fitted(_)),
        "the mint stores the interior column's fit"
    );
    let (carrier, t0, t1) = seam_carrier(&body, edge);
    let fitted = geom_brep::FittedLaneOf::general_image(
        T::fitted_lane().expect("the scalar holds the fitted door"),
        &carrier,
        (t0, t1),
        body.get_surface(chart).unwrap(),
        band(),
    )
    .expect("the seam is fitted as a Fitted row");
    assert!(
        matches!(fitted.pcurve(), Pcurve::Fitted(_)),
        "the fitted lane's door makes a fit"
    );
    body.attach_pcurve(he, fitted);
    let findings = topo::pcurves::validate_pcurves(&body, band());
    assert!(
        findings.is_empty(),
        "the attached Fitted row is at rest: {findings:?}"
    );
    split_carries(body, he, edge, chart);
}

#[test]
fn a_split_carries_the_general_row_to_each_child() {
    general_row::<f64>();
}

#[test]
fn a_split_carries_an_attached_fitted_row_to_each_child() {
    fitted_row::<f64>();
}

#[test]
fn a_split_carries_the_general_row_to_each_child_at_the_interval_scalar() {
    general_row::<geom_core::Interval>();
}

#[test]
fn a_split_carries_an_attached_fitted_row_to_each_child_at_the_interval_scalar() {
    fitted_row::<geom_core::Interval>();
}

/// Every stored row of `body`, keyed, in full: image, interval and
/// certificate.
fn rows(body: &Body<f64>) -> Vec<String> {
    let mut rows: Vec<String> = body
        .edges()
        .flat_map(|(_, e)| [e.he_plus, e.he_minus])
        .filter_map(|h| {
            body.pcurve(h).map(|c| {
                format!(
                    "{h:?} {:?} {:?} {:?}",
                    c.pcurve(),
                    c.params(),
                    c.certificate()
                )
            })
        })
        .collect();
    rows.sort();
    rows
}

/// What else reads a carried `General` row on the split body. The
/// minting pass, run again, derives exactly the rows the split
/// carried, so on this chart the carry is the pass's own answer. The
/// trimmed quadrature lane reads each child's own part of the parent's
/// image, so the split body measures what the unsplit one does.
/// *Breaks if* a child's image is read whole (its half of the seam is
/// integrated twice).
#[test]
fn the_mint_rederives_the_carried_rows_and_the_trimmed_lane_measures_their_sub_range() {
    // Pinned red at 1e-6, as it has been since PR 10212 landed it: the row
    // asks the measure for a resolution of 1e-9, which ε = 1e-6 refuses as
    // finer than itself
    // (`work/sectarms/the-split-edges-measure-asks-a-resolution-finer-than-1e-6.md`).
    test_utils::pinned_red::row(
        Tol::witness().eps(),
        &[1e-6],
        "the mint rederives the carried rows and the trimmed lane measures their sub range",
        &[
            "the trimmed lane measures the body: ResolutionFinerThanEps { resolution: 1e-9, eps: 1e-6 }",
        ],
        the_mint_rederives_the_carried_rows_and_the_trimmed_lane_measures_their_sub_range_row,
    );
}

/// The row [`the_mint_rederives_the_carried_rows_and_the_trimmed_lane_measures_their_sub_range`] runs, under its pin.
fn the_mint_rederives_the_carried_rows_and_the_trimmed_lane_measures_their_sub_range_row() {
    let (mut body, he, edge, _) = general_seam_at_rest::<f64>();
    let measured = |body: &Body<f64>| {
        // The body is two millimetres across: a nanometre of width.
        let resolution = topo::test_support::resolution(1e-9);
        // Raw door: the measured body is a body whose edge descriptions do not certify, which tier 3 refuses (DescriptionNotAdjacent).
        let read = topo::test_support::measure_unvalidated(body, Tol::witness(), resolution)
            .expect("the trimmed lane measures the body");
        (read.enclosure.volume, read.enclosure.volume_pad)
    };
    let whole = measured(&body);
    let (t0, t1) = body.pcurve(he).unwrap().params();
    body.split_edge(edge, (t0 + t1) * 0.5, Tol::witness())
        .expect("the split carries the General row");
    let carried = rows(&body);
    let mut reminted = body.clone();
    topo::mint_pcurves(&mut reminted, Tol::witness()).expect("the split body mints");
    assert_eq!(
        rows(&reminted),
        carried,
        "the mint derives the rows the split carried, bit for bit"
    );
    let split = measured(&body);
    assert!(
        (split.0 - whole.0).abs() <= split.1 + whole.1 && split.1 + whole.1 < 1e-3 * whole.0.abs(),
        "the split body measures {split:?}, the unsplit one {whole:?}"
    );
}
