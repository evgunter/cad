//! **A harmonic line's corner reads as the meet of two held values**
//! (`topo::pcurves::Lift::joint_point`), on built bodies: a stored row on
//! a cylinder, torus or sphere face is a harmonic image, and one whose
//! channel is constant is a coordinate line
//! (`geom_brep::Pcurve::coordinate_line`), so a row meeting a column there
//! has the meet of their held values as its joint point, the point
//! `topo::chart_region`'s polygon takes as its vertex.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom::Surface;
use geom_core::{Bounds, CertifiedBounds, Decide, Point2, Point3, Tol};
use topo::pcurves::Lift;
use topo::{Body, FaceKey};

fn tol() -> Tol {
    Tol::witness()
}

/// The scalars a row builds its body at.
trait Scalar:
    Decide
    + Bounds
    + CertifiedBounds
    + topo::CertifiedPolicy
    + topo::AtRestPolicy<Finished = topo::AtRestBody<Self>>
    + topo::validate::ConstructionFacts
{
}
impl<
    T: Decide
        + Bounds
        + CertifiedBounds
        + topo::CertifiedPolicy
        + topo::AtRestPolicy<Finished = topo::AtRestBody<T>>
        + topo::validate::ConstructionFacts,
> Scalar for T
{
}

/// A point's brackets, for comparing two readings bit for bit.
fn bits<T: Bounds>(p: Point2<T>) -> [u64; 4] {
    [p.x.lo(), p.x.hi(), p.y.lo(), p.y.hi()].map(f64::to_bits)
}

/// The middle of `x`'s bracket.
fn mid<T: Bounds>(x: T) -> f64 {
    0.5 * (x.lo() + x.hi())
}

/// The three-arc disc of radius `0.5` and height `1`, its top rim
/// filleted at `0.1`: a torus band whose foot parallel is three arcs.
/// `Err` where the fillet refuses it.
fn filleted_arc_disc<T: Scalar>() -> Result<topo::AtRestBody<T>, String> {
    use sweep::blend::fillet_edges;
    use sweep::test_support::{arc_polygon, finished, prism_at};
    let at = T::from_f64;
    let verts = arc_polygon(3, 0.5, Point2::new(0.0, 0.0))
        .into_iter()
        .map(|(p, bulge)| (p.map(at), at(bulge)))
        .collect();
    let disc = finished(
        "the disc",
        prism_at(verts, T::zero(), T::one(), tol()),
        tol(),
    );
    let rim: Vec<topo::EdgeKey> = disc
        .edges()
        .filter(|(_, e)| {
            matches!(
                disc.get_curve_geom(e.curve).unwrap().certified().map(|g| g.carrier().clone()),
                Some(geom::Curve3::Circle(c)) if (mid(c.frame().origin().z) - 1.0).abs() < 1e-9
            )
        })
        .map(|(k, _)| k)
        .collect();
    assert_eq!(rim.len(), 3, "the rim is three arcs");
    fillet_edges(&disc, &rim, at(0.1), tol())
        .map(|blended| blended.body)
        .map_err(|e| format!("{:?}", e.error))
}

/// The disc as built, turned one radian about a generic axis, a hundred
/// units from the origin, and mirrored across a generic plane.
fn posed_discs<T: Scalar>() -> Vec<(&'static str, Result<Body<T>, String>)> {
    use geom_core::{Affine3, Vec3};
    let at = T::from_f64;
    let moved = |m: Affine3<f64>| -> Result<Body<T>, String> {
        let home = filleted_arc_disc::<T>()?;
        let rigid = geom_core::test_support::rigid(&m.map(at), tol());
        T::finish(
            topo::Built::of(topo::transform_rigid(&home, &rigid).unwrap()),
            tol(),
        )
        .map(topo::AtRestBody::into_body)
        .map_err(|e| format!("{e:?}"))
    };
    let mirrored = || -> Result<Body<T>, String> {
        let home = filleted_arc_disc::<T>()?;
        let across = topo::Reflection::across(
            Point3::new(at(0.3), at(-0.2), at(0.1)),
            Vec3::new(at(0.48), at(-0.6), at(0.64)),
            tol(),
        )
        .map_err(|e| format!("{e:?}"))?;
        let image = topo::mirror_body(&home.into_body(), &across).map_err(|e| format!("{e:?}"))?;
        topo::test_support::completed(image, tol()).map_err(|e| format!("{e:?}"))
    };
    vec![
        (
            "as built",
            filleted_arc_disc::<T>().map(topo::AtRestBody::into_body),
        ),
        (
            "turned about a generic axis",
            moved(Affine3::rotation_about_axis(
                Point3::new(0.3, -0.2, 0.1),
                Vec3::new(0.48, -0.6, 0.64),
                1.0,
            )),
        ),
        (
            "a hundred units from the origin",
            moved(Affine3::translation(Vec3::new(60.0, -80.0, 0.0))),
        ),
        ("mirrored across a generic plane", mirrored()),
    ]
}

/// The octant of the unit ball: a quarter of a quarter disc revolved
/// about `y` by a right angle. Its sphere face is two meridians meeting
/// at the pole and an arc of the equator.
fn octant<T: Scalar>() -> Body<T> {
    use core::f64::consts::FRAC_PI_2;
    let at = T::from_f64;
    sweep::test_support::revolved_about_y_at(
        vec![
            (Point2::new(at(0.0), at(0.0)), at(0.0)),
            (Point2::new(at(1.0), at(0.0)), at((FRAC_PI_2 / 4.0).tan())),
            (Point2::new(at(0.0), at(1.0)), at(0.0)),
        ],
        sweep::Revolution::Partial(at(FRAC_PI_2)),
        tol(),
    )
}

/// Every curved face's loops with their lifts: `(face, its surface's
/// kind, the lift)`.
fn curved_lifts<T: Scalar>(body: &Body<T>) -> Vec<(FaceKey, &'static str, Lift<T>)> {
    let mut out = Vec::new();
    for (fk, _) in body.faces() {
        let kind = match body.face_surface(fk).unwrap() {
            Surface::Cylinder { .. } => "cylinder",
            Surface::Torus { .. } => "torus",
            Surface::Sphere { .. } => "sphere",
            _ => continue,
        };
        for (lk, _, _) in body.face(fk).expect("a face of the body").loops() {
            let lift = Lift::read(body, lk).expect("a finished body's curved loop has its lift");
            out.push((fk, kind, lift));
        }
    }
    out
}

/// **A harmonic row meeting a harmonic column has the meet as its joint
/// point**, on a cylinder and a torus face (the three-arc disc in four
/// poses) and a sphere face (the octant), at `f64` and at `Interval`.
/// Every face kind has corners. At every corner the joint point is the
/// column's held value and the row's, bit for bit, as read off the two
/// images' lines (`Pcurve::coordinate_line`), and each image's held
/// coordinate where the chain enters it is its line's value bit for bit,
/// so the meet lies on both images' lines exactly. The runs break exactly
/// where the kinds say a run does not go on.
///
/// Red under `Pcurve::coordinate_line` reading iso images alone ("no

/// **A harmonic row meeting a harmonic column has the meet as its joint
/// point**, on a cylinder and a torus face (the three-arc disc in four
/// poses) and a sphere face (the octant), at `f64` and at `Interval`.
/// Every face kind has corners: joints where the images on either side
/// hold a coordinate line each, one a row and one a column. At every
/// corner the joint point is the column's held value and the row's, bit
/// for bit, as read off the two images' lines, and each image's held
/// coordinate where the chain enters it is its line's value bit for bit,
/// so the meet lies on both images' lines exactly. A pose whose disc does
/// not build fails the row.
///
/// Red under `Pcurve::coordinate_line` reading iso images alone ("no
/// corner on a cylinder").
#[test]
fn a_harmonic_row_meets_a_harmonic_column_at_the_meet_of_their_lines() {
    fn check<T: Scalar>(scalar: &str, bodies: Vec<(&'static str, Body<T>)>) {
        let mut corners: std::collections::BTreeMap<&str, usize> = Default::default();
        for (what, body) in &bodies {
            for (fk, kind, lift) in curved_lifts(body) {
                let n = lift.rows().len();
                for i in 0..n {
                    // The row before, where the chain has one into row `i`.
                    let Some(before) = i
                        .checked_sub(1)
                        .or((lift.closes_in_chart()).then_some(n - 1))
                    else {
                        continue;
                    };
                    let row = &lift.rows()[i];
                    let (Some(line), Some(other)) = (
                        row.pcurve.coordinate_line().map(|h| h.line),
                        lift.rows()[before].pcurve.coordinate_line().map(|h| h.line),
                    ) else {
                        continue;
                    };
                    let (column, row_line) = match (line.axis, other.axis) {
                        (geom_brep::ChartAxis::U, geom_brep::ChartAxis::V) => (line, other),
                        (geom_brep::ChartAxis::V, geom_brep::ChartAxis::U) => (other, line),
                        _ => continue,
                    };
                    *corners.entry(kind).or_default() += 1;
                    assert_eq!(
                        bits(lift.joint_point(i)),
                        bits(Point2::new(column.value, row_line.value)),
                        "{scalar} {what} {fk:?} joint {i}: a corner is the meet"
                    );
                    let (t0, t1) = row.params();
                    let entry = row.pcurve.eval(if row.plus { t0 } else { t1 });
                    let held = match line.axis {
                        geom_brep::ChartAxis::U => entry.x,
                        geom_brep::ChartAxis::V => entry.y,
                    };
                    assert_eq!(
                        [held.lo(), held.hi()].map(f64::to_bits),
                        [line.value.lo(), line.value.hi()].map(f64::to_bits),
                        "{scalar} {what} {fk:?} joint {i}: the image's held coordinate is its line's value"
                    );
                }
            }
        }
        for kind in ["cylinder", "torus", "sphere"] {
            assert!(
                corners.get(kind).copied().unwrap_or(0) > 0,
                "{scalar}: no corner on a {kind} ({corners:?})"
            );
        }
    }
    fn bodies<T: Scalar>(scalar: &str) -> Vec<(&'static str, Body<T>)> {
        let mut out: Vec<(&'static str, Body<T>)> = posed_discs::<T>()
            .into_iter()
            .map(|(what, body)| {
                (
                    what,
                    body.unwrap_or_else(|e| {
                        panic!("{scalar} {what}: the disc does not build: {e}")
                    }),
                )
            })
            .collect();
        out.push(("the octant", octant::<T>()));
        out
    }
    check::<f64>("f64", bodies("f64"));
    check::<geom_core::Interval>("Interval", bodies("Interval"));
}
