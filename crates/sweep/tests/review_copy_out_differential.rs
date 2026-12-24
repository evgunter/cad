//! **A dual body with live tangents, copied out, is the plain build's
//! body** (`topo::copy_out`), on curved, spline and blended bodies at
//! `Dual64` and at `Dual<Interval>`: a ball, a hemisphere on a flat, a
//! D-profile rod, a rod filleted along a crease, and a loft whose wall
//! is a spline (an arc-sided one at `Dual64`, a straight one at
//! `Dual<Interval>`, where an arc section does not loft), and at `Dual64`
//! a loft whose junctions are smooth shared rows.
//!
//! Each fixture's driving number is seeded with a tangent of one where
//! the fixture takes a scalar, so a scalar read off the tangent, or with
//! it, moves a stored number.
//!
//! The comparison is held two ways: the typed one
//! (`topo::copy_out::stored_differences`), and the bodies' `Debug`,
//! which reads the fields the map clones (a knot vector, a winding) and
//! does not go through the map under test.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Decide, Dual, Interval, Point2, Point3, Real as _, Tol, Vec3};
use profile::SketchPlane;
use profile::test_support::bulge_loop;
use topo::Body;
use topo::FinishedBody as _;
use topo::LeafBody as _;

/// A fixture's driving number at `Self`, with a tangent of one where
/// the scalar carries one.
trait Driven: Decide + geom_core::Bounds + topo::AtRestPolicy {
    fn driven(x: f64) -> Self;

    /// The loft's arc bulge: an enclosure scalar's loft refuses an arc
    /// section (a carrier's weight is not a point there), so its wall
    /// is the straight one.
    fn bulge() -> Self {
        Self::driven(0.2)
    }
}
impl Driven for f64 {
    fn driven(x: f64) -> Self {
        x
    }
}
impl Driven for Interval {
    fn driven(x: f64) -> Self {
        Interval::from_f64(x)
    }
    fn bulge() -> Self {
        Self::zero()
    }
}
impl Driven for Dual<f64> {
    fn driven(x: f64) -> Self {
        Dual::new(x, 1.0)
    }
}
impl Driven for Dual<Interval> {
    fn driven(x: f64) -> Self {
        Dual::new(Interval::from_f64(x), Interval::from_f64(1.0))
    }
    fn bulge() -> Self {
        Self::zero()
    }
}

fn ball<T: Driven>() -> Body<T> {
    let tol = Tol::witness();
    sweep::test_support::ball_poled_y(
        T::driven(1.0),
        Vec3::new(T::driven(0.25), T::zero(), T::zero()),
        tol,
    )
}

fn hemisphere<T: Driven>() -> Body<T> {
    sweep::test_support::hemisphere_on_flat_base_at(T::driven(1.0), Tol::witness())
}

fn rod<T: Driven>() -> Body<T> {
    sweep::test_support::rod_d_profile_at(Tol::witness())
}

fn filleted_rod<T: Driven>() -> Body<T> {
    let tol = Tol::witness();
    let rod = rod::<T>();
    let creases = sweep::test_support::rod_creases(&rod);
    sweep::blend::fillet_edges(
        &sweep::test_support::at_rest(&rod, tol),
        &creases[..1],
        T::driven(0.0625),
        tol,
    )
    .expect("the filleted rod")
    .body
    .into_body()
}

fn lofted<T: Driven>() -> Body<T> {
    let p = |x: f64, y: f64| Point2::new(T::from_f64(x), T::from_f64(y));
    let section = |b: T| {
        vec![bulge_loop(vec![
            (p(-1.0, -1.0), T::zero()),
            (p(1.0, -1.0), b),
            (p(1.0, 1.0), T::zero()),
            (p(-1.0, 1.0), T::zero()),
        ])]
    };
    let places = [
        SketchPlane::xy(),
        SketchPlane::xy_at(Point3::new(T::zero(), T::zero(), T::one())),
    ];
    let b = T::bulge();
    sweep::test_support::loft_body_construction::<T>(
        &[section(b), section(b)],
        &places,
        &sweep::LoftMatch::InOrder,
        1,
        Tol::witness(),
    )
    .expect("the arc-sided prism lofts")
    .body
}

/// The fields a copy derives again rather than carry.
const CERTIFICATE_KIND: [&str; 3] = [": certificate", ": locus", ": support"];

/// `dual`'s copy is `plain`'s own copy; `plain`'s copy is `plain` but
/// for its certificate-kind fields; the copy finishes. What
/// fails, by name.
fn copies_out<D>(name: &str, dual: &Body<D>, plain: &Body<D::Value>) -> Vec<String>
where
    D: Driven,
    D::Value: Driven + geom_core::CertifiedEnclosure,
{
    let tol = Tol::witness();
    let mut failed = Vec::new();
    let copy = match topo::copy_out::copied_out(dual, tol) {
        Ok(copy) => copy,
        Err(e) => return vec![format!("{name}: the dual body does not copy out: {e:?}")],
    };
    let own = match topo::copy_out::copied_out(plain, tol) {
        Ok(own) => own,
        Err(e) => return vec![format!("{name}: the plain body does not copy out: {e:?}")],
    };
    let differ = topo::copy_out::stored_differences(&copy, &own);
    let prints_alike = format!("{copy:?}") == format!("{own:?}");
    if !differ.is_empty() {
        failed.push(format!(
            "{name}: the dual copy is not the plain body's own copy: {differ:?}"
        ));
    }
    if !prints_alike {
        failed.push(format!(
            "{name}: the two copies print apart, cloned fields included"
        ));
    }
    let carried: Vec<_> = topo::copy_out::stored_differences(&own, plain)
        .into_iter()
        .filter(|d| !CERTIFICATE_KIND.iter().any(|kind| d.ends_with(kind)))
        .collect();
    if !carried.is_empty() {
        failed.push(format!(
            "{name}: past its certificate-kind fields the plain copy is not the plain body: {carried:?}"
        ));
    }
    if let Err(e) = topo::finish(topo::Built::of(copy), tol) {
        failed.push(format!("{name}: the copy does not finish: {e:?}"));
    }
    failed
}

fn every_body<D>(scalar: &str)
where
    D: Driven,
    D::Value: Driven + geom_core::CertifiedEnclosure,
{
    let named = |body: &str| format!("{body} at {scalar}");
    let failed: Vec<String> = [
        copies_out(&named("a ball"), &ball::<D>(), &ball::<D::Value>()),
        copies_out(
            &named("a hemisphere"),
            &hemisphere::<D>(),
            &hemisphere::<D::Value>(),
        ),
        copies_out(&named("a rod"), &rod::<D>(), &rod::<D::Value>()),
        copies_out(
            &named("a filleted rod"),
            &filleted_rod::<D>(),
            &filleted_rod::<D::Value>(),
        ),
        copies_out(&named("a loft"), &lofted::<D>(), &lofted::<D::Value>()),
    ]
    .into_iter()
    .flatten()
    .collect();
    assert!(failed.is_empty(), "{failed:#?}");
}

/// Red with a scalar crossed with its tangent or by it, a row or an edge
/// carried as it is, or a cloned field (a knot) changed in the copy.
#[test]
fn curved_bodies_with_live_tangents_copy_out_at_dual64() {
    every_body::<Dual<f64>>("Dual64");
}

/// The same at the enclosure dual, whose base certifies at `Interval`:
/// the filleted rod squares its frames through `Interval`'s centered
/// form on the value channel (`geom_core::Real::square_frame`).
#[test]
fn curved_bodies_with_live_tangents_copy_out_at_dual_interval() {
    every_body::<Dual<Interval>>("Dual<Interval>");
}

/// A circle of four quarter arcs lofted at v-degree 2 through three
/// sections, its middle section's scale the driving number: its four
/// junctions are smooth, each one row of both walls it parts.
fn smooth_junction_loft<T: Driven>() -> sweep::Lofted<T, Body<T>> {
    let polygon = sweep::test_support::arc_polygon(4, 1.0, Point2::new(0.0, 0.0));
    let section = |k: T| {
        vec![bulge_loop(
            polygon
                .iter()
                .map(|&(p, bulge)| {
                    (
                        Point2::new(k * T::from_f64(p.x), k * T::from_f64(p.y)),
                        T::from_f64(bulge),
                    )
                })
                .collect(),
        )]
    };
    let at = |z: f64| SketchPlane::xy_at(Point3::new(T::zero(), T::zero(), T::from_f64(z)));
    sweep::test_support::loft_body_construction::<T>(
        &[
            section(T::one()),
            section(T::driven(1.4)),
            section(T::one()),
        ],
        &[at(0.0), at(1.0), at(2.0)],
        &sweep::LoftMatch::InOrder,
        2,
        Tol::witness(),
    )
    .expect("the circle of arcs lofts")
}

/// How many of `body`'s edges are stated as a shared row.
fn shared_rows<T: geom_core::Real>(body: &Body<T>) -> usize {
    body.edges()
        .filter(|(_, edge)| {
            matches!(
                body.get_curve_geom(edge.curve)
                    .and_then(topo::CurveGeom::certified)
                    .map(|c| c.description()),
                Some(geom_brep::EdgeDescription::Intersection {
                    selector: geom_brep::CurveSelector::Structural(
                        geom_brep::Structural::SharedRow(_)
                    ),
                    ..
                })
            )
        })
        .count()
}

/// **A loft's smooth junctions are shared rows at a dual as at its
/// base** (DUAL-DESIGN DL3): the junctions of a circle of arcs, read
/// touching on the value channel, are stated as one row of both walls
/// at `Dual64` and at `f64` alike, none held on one wall, and the dual
/// body copies out to the plain build's.
///
/// Red where a dual build states a junction its base states as a shared
/// row on one wall, as when the reader's net identity is read off the
/// tangent.
#[test]
fn a_smooth_junction_loft_copies_out_at_dual64() {
    let dual = smooth_junction_loft::<Dual<f64>>();
    let plain = smooth_junction_loft::<f64>();
    for (scalar, held, shared) in [
        ("Dual64", &dual.one_wall_junctions, shared_rows(&dual.body)),
        ("f64", &plain.one_wall_junctions, shared_rows(&plain.body)),
    ] {
        assert_eq!(*held, [], "{scalar}: no junction is held on one wall");
        assert_eq!(
            shared, 4,
            "{scalar}: each junction is one row of both walls"
        );
    }
    let failed = copies_out("a smooth-junction loft at Dual64", &dual.body, &plain.body);
    assert!(failed.is_empty(), "{failed:#?}");
}

/// **A moved body's rows are derived again, not carried**: a rod, a
/// hemisphere and a filleted rod, each turned and shifted by a motion
/// (`topo::transform_rigid` carries every row and edge certificate as
/// data), copied out at their own scalar. Each copy differs from the
/// moved body in certificate-kind fields alone, and among them is a
/// row's certificate.
///
/// Red with a copy that carries a row as it is where the scalar is its
/// own value channel (no row differs).
#[test]
fn a_moved_bodys_rows_are_derived_again() {
    use geom_core::{Affine3, Mat3};
    let tol = Tol::witness();
    let (s, c) = (0.3f64.sin(), 0.3f64.cos());
    let turn = Affine3::from_parts(
        Mat3::from_cols(
            Vec3::new(c, s, 0.0),
            Vec3::new(-s, c, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
        ),
        Vec3::new(0.25, -0.5, 1.0),
    );
    let motion = geom_core::test_support::rigid(&turn, tol);
    for (name, body) in [
        ("a rod", rod::<f64>()),
        ("a hemisphere", hemisphere::<f64>()),
        ("a filleted rod", filleted_rod::<f64>()),
    ] {
        let moved = topo::transform_rigid(&body, &motion).expect("the body moves");
        let copy = topo::copy_out::copied_out(&moved, tol)
            .unwrap_or_else(|e| panic!("{name}: the moved body copies out: {e:?}"));
        let differ = topo::copy_out::stored_differences(&copy, &moved);
        let other: Vec<_> = differ
            .iter()
            .filter(|d| !CERTIFICATE_KIND.iter().any(|kind| d.ends_with(kind)))
            .collect();
        assert!(
            other.is_empty(),
            "{name}: nothing but a certificate differs: {other:?}"
        );
        assert!(
            differ
                .iter()
                .any(|d| d.starts_with("pcurves ") && d.ends_with(": certificate")),
            "{name}: a carried row certificate is derived again: {differ:?}"
        );
    }
}

/// A square on a sketch plane tilted by the driven number, extruded
/// along the plane's normal as a vector, so each wall's plane frame is
/// squared (`RigidMotion::from_axis_and_reference`, through
/// `RigidMotion::squared`) from directions that move with the tilt.
fn tilted_prism<T: Driven>() -> Body<T> {
    let tol = Tol::witness();
    let plane = sweep::test_support::sketch_from_axes(
        Point3::new(T::zero(), T::zero(), T::zero()),
        Vec3::new(T::one(), T::zero(), T::zero()),
        Vec3::new(T::zero(), T::one(), T::driven(0.3)),
        tol,
    );
    let normal = plane.normal().get();
    let p = |x: f64, y: f64| Point2::new(T::from_f64(x), T::from_f64(y));
    let square = bulge_loop(vec![
        (p(0.0, 0.0), T::zero()),
        (p(1.0, 0.0), T::zero()),
        (p(1.0, 1.0), T::zero()),
        (p(0.0, 1.0), T::zero()),
    ]);
    let profile = profile::Profile::new(plane, vec![square])
        .validate(tol)
        .expect("the square is a valid loop");
    sweep::extrude(&profile, sweep::Extrusion::Vector(normal), tol)
        .expect("the tilted square extrudes")
        .body
        .into_body()
}

/// Every plane face's frame entries (`u`, `v`, `w`), face by face.
fn plane_frames<T: geom_core::Real>(body: &Body<T>) -> Vec<T> {
    topo::query::all_faces(body)
        .into_iter()
        .filter_map(|f| match body.face_surface(f) {
            Ok(geom::Surface::Plane { frame }) => Some(frame.motion()),
            _ => None,
        })
        .flat_map(|m| {
            [m.u(), m.v(), m.w()].into_iter().flat_map(|a| {
                let g = a.get();
                [g.x, g.y, g.z]
            })
        })
        .collect()
}

/// **A squared frame's tangent rides through a build at the enclosure
/// dual.** A tilted prism's wall frames are squared from directions
/// that move with the tilt, so they carry a live tangent: at
/// `Dual<Interval>` each plane frame entry's tangent holds the `Dual64`
/// build's at the same seed. The `Dual64` tangent is a rounding of the
/// exact one, which the interval tangent encloses, so it is read
/// within `1e-12` of the enclosure. Red with a zero tangent on the
/// enclosure dual's squared frame (`Dual::square_frame` answering
/// `Dual::still`): the walls' tangents are not zero.
#[test]
fn a_squared_frames_tangent_at_dual_interval_holds_dual64s() {
    use geom_core::test_support::RawEnds as _;
    let boxed = plane_frames(&tilted_prism::<Dual<Interval>>());
    let point = plane_frames(&tilted_prism::<Dual<f64>>());
    assert_eq!(boxed.len(), point.len(), "the two builds' plane faces");
    let mut moving = 0;
    for (i, (b, p)) in boxed.iter().zip(&point).enumerate() {
        let (lo, hi) = (b.deriv.lo(), b.deriv.hi());
        assert!(
            lo - 1e-12 <= p.deriv && p.deriv <= hi + 1e-12,
            "entry {i}: the Dual64 tangent {} outside the enclosure [{lo}, {hi}]",
            p.deriv
        );
        if p.deriv.abs() > 1e-3 {
            moving += 1;
        }
    }
    assert!(moving > 0, "no plane frame entry carries a live tangent");
}
