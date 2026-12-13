//! **A dual body with live tangents, copied out, is the plain build's
//! body** (`topo::copy_out`), on curved, spline and blended bodies at
//! `Dual64` and at `Dual<Interval>`: a ball, a hemisphere on a flat, a
//! D-profile rod, a rod filleted along a crease, and a loft whose wall
//! is a spline (an arc-sided one at `Dual64`, a straight one at
//! `Dual<Interval>`, where an arc section does not loft).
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
        1,
        Tol::witness(),
    )
    .expect("the arc-sided prism lofts")
    .body
}

/// The fields a copy derives again rather than carry.
const CERTIFICATE_KIND: [&str; 3] = [": certificate", ": locus", ": support"];

/// What `dual`'s copy is held to against `plain`.
#[derive(Clone, Copy, PartialEq)]
enum Held {
    /// The plain body's own copy, by the typed comparison and by `Debug`.
    ThePlainCopy,
    /// A body the base finishes, and nothing more.
    Finished,
}

/// `dual`'s copy against `plain` as `held` says; `plain`'s copy is
/// `plain` but for its certificate-kind fields; the copy finishes. What
/// fails, by name.
fn copies_out<D>(name: &str, held: Held, dual: &Body<D>, plain: &Body<D::Value>) -> Vec<String>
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
    match held {
        Held::ThePlainCopy => {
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
        }
        Held::Finished => {
            if differ.is_empty() && prints_alike {
                failed.push(format!(
                    "{name}: held to finish only, and it is the plain body's own copy: hold it to that"
                ));
            }
        }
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

fn every_body<D>(scalar: &str, fillet: Held)
where
    D: Driven,
    D::Value: Driven + geom_core::CertifiedEnclosure,
{
    let named = |body: &str| format!("{body} at {scalar}");
    let same = Held::ThePlainCopy;
    let failed: Vec<String> = [
        copies_out(&named("a ball"), same, &ball::<D>(), &ball::<D::Value>()),
        copies_out(
            &named("a hemisphere"),
            same,
            &hemisphere::<D>(),
            &hemisphere::<D::Value>(),
        ),
        copies_out(&named("a rod"), same, &rod::<D>(), &rod::<D::Value>()),
        copies_out(
            &named("a filleted rod"),
            fillet,
            &filleted_rod::<D>(),
            &filleted_rod::<D::Value>(),
        ),
        copies_out(
            &named("a loft"),
            same,
            &lofted::<D>(),
            &lofted::<D::Value>(),
        ),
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
    every_body::<Dual<f64>>("Dual64", Held::ThePlainCopy);
}

/// The same at the enclosure dual, whose base certifies at `Interval`.
///
/// The filleted rod's copy is NOT the `Interval` build's body: a dual
/// over an enclosure squares a frame by the plain formula where
/// `Interval` encloses it by the centered form
/// (`geom_core::Real::square_frame`, `enclose_unit`,
/// `enclose_rotation`: `None` at every dual), so its value channel is a
/// wider enclosure than the plain build's. The copy is held to finish
/// at `Interval`; the row goes red the day the two agree, to be held to
/// equality then.
#[test]
fn curved_bodies_with_live_tangents_copy_out_at_dual_interval() {
    every_body::<Dual<Interval>>("Dual<Interval>", Held::Finished);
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
