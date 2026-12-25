//! **A box that answers which side of a solid a complex lies on leaves the
//! record of every member** ([`super::complex_side`]): random poses about
//! the band's edges, each read over a box of one parameter at `Sym<Interval>`,
//! as a leaf is, and at its members at `f64`. Where the box answers with no escalation, each
//! member gives the same answer, and the same record.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use super::{Reading, complex_side};
use crate::body::Body;
use crate::boolean::Operand;
use crate::entity::FaceKey;
use crate::euler::FaceSurface;
use crate::face_boxes::Indexed;
use crate::test_support_fixtures::{brick, plant_disc_face, prism_ops, prism_z};
use geom_core::k_stats::Bracket;
use geom_core::test_support::members::{Draw, Off, Tally, off, trial};
use geom_core::{Band, Interval, ParamSymbol, Point3, Sym, SymBudget, Tol, Vec3};

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

/// `read` of a parameter over `[-half, half]`, in a session of its own.
fn over<R>(half: f64, read: impl FnOnce(Sym<Interval>) -> R) -> R {
    let budget = SymBudget {
        max_terms: 64,
        max_degree: 8,
    };
    geom_core::sym::with_session(budget, || {
        read(Sym::param_over(
            ParamSymbol::new(test_utils::symbol_id("complex_side_rows")),
            Interval::from_bounds(-half, half),
            -half,
            half,
        ))
    })
    .0
}

/// The side of `$other` that the posed faces lie on; `None` undecided. What
/// building the pose decided is on no record: the question's is read alone.
/// At one scalar each, since the operand's boxes are.
macro_rules! side {
    ($posed:expr, $other:expr) => {{
        let tol = Tol::witness();
        let building = Bracket::open();
        let ((body, faces), other) = ($posed, $other);
        drop(building);
        let other = Indexed::fresh(&other, band());
        match complex_side(&body, &faces, (&other, Operand::B), band(), tol).unwrap() {
            Reading::Side(side) => Some(side),
            Reading::Undecided(_) => None,
        }
    }};
}

/// A unit brick, and a small one whose left face stands at `x`, by the
/// first's side `x = 1` or off it.
fn beside<T: crate::props::AtRestPolicy + geom_core::Decide>(
    x: T,
    whole: bool,
) -> (Body<T>, Vec<FaceKey>) {
    let tol = Tol::witness();
    let mut body = Body::<T>::new();
    let ops = prism_ops(
        &mut body,
        &[(0.0, 0.2), (0.3, 0.2), (0.3, 0.5), (0.0, 0.5)],
        (0.3, 0.6),
        |along, y, z| Point3::new(x + T::from_f64(along), T::from_f64(y), T::from_f64(z)),
        crate::test_support_fixtures::FaceGeometry::Certified,
        tol,
    );
    // The fourth side runs from the profile's last corner to its first.
    let left = ops.sides[3].face;
    let faces: Vec<FaceKey> = if whole {
        (core::iter::once(left))
            .chain(body.faces().map(|(f, _)| f).filter(|f| *f != left))
            .collect()
    } else {
        vec![left]
    };
    (body, faces)
}

/// **A witness on the boundary, or near it, says nothing on the record.** A
/// small brick's left face stands on a unit brick's side, in band of it, or
/// off it, and is read alone, where all its witnesses stand alike, or ahead
/// of the rest of its brick, where a later witness reads the side.
#[test]
fn a_brick_beside_a_brick_records_what_every_member_records() {
    let tol = Tol::witness();
    let unit = (0.0, 1.0);
    let other = brick::<f64>(unit, unit, unit, tol);
    let mut draw = Draw(0x1225_0001);
    let mut tally = Tally::default();
    for _ in 0..200 {
        let half = draw.half(tol);
        let (_, c, k) = draw.moved(1.0, tol);
        // Past the band the small brick is outside at every member: the
        // question's premise is that it does not cross.
        let reach = c.abs() + k.abs() * half;
        let c = if reach > tol.eps() { reach } else { c };
        let (x, whole): (Off, bool) = ((1.0, c, k), draw.pick(&[true, false]));
        trial(
            &mut tally,
            (half, tol),
            |_| {
                over(half, |p| {
                    side!(beside(off(p, x), whole), brick(unit, unit, unit, tol))
                })
            },
            |p| side!(beside(off(p, x), whole), &other),
            || format!("{x:?} whole {whole} ±{half:e}"),
        );
    }
    eprintln!("beside: {tally:?}");
    tally.holds("complex_side, beside", 100);
}

const SQUARE: [(f64, f64); 4] = [(0.0, 0.0), (3.0, 0.0), (3.0, 3.0), (0.0, 3.0)];

/// A section: the prism `[0, 3]² × [0, 0.5]` with a disc of radius 0.5
/// about `(x, 1.6)` marked off its top, read by the top less the disc
/// against the prism `[0, 3]² × [-1, 1]`, on whose walls the top's outer
/// loop lies.
fn section<T: crate::props::AtRestPolicy + geom_core::Decide>(x: T) -> (Body<T>, Vec<FaceKey>) {
    let tol = Tol::witness();
    let c = T::from_f64;
    let prism = prism_z::<T>(&SQUARE, 0.0, 0.5, tol);
    let (mut body, top) = (prism.body, prism.top_face);
    let first = body.proven_face(top).edges()[0].half;
    let center = Point3::new(x, c(1.6), c(0.5));
    let disc = plant_disc_face(&mut body, first, center, c(0.5), tol);
    // The planted circle is scaffolding, which the in-face walk does not
    // read; at rest it is described in the top's chart.
    let chart = body.get_face(top).unwrap().surface;
    let circle = geom::Curve3::circle(
        center,
        Vec3::new(c(0.0), c(0.0), c(1.0)),
        geom_core::Size::fixture(c(0.5)),
        Vec3::new(c(1.0), c(0.0), c(0.0)),
    );
    let spec = geom_brep::EdgeCurveSpec::arc_of_circle(circle, c(0.0), T::tau())
        .unwrap()
        .at_rest_in_chart(chart, false);
    body.set_edge_curve(disc.edge, spec, tol).unwrap();
    let fd = body.get_face(disc.face).unwrap().clone();
    let surface = body.get_surface(fd.surface).unwrap().clone();
    body.set_face_surface_unvouched_for_tests(
        disc.face,
        FaceSurface::New {
            surface,
            sense: !fd.sense,
        },
    )
    .unwrap();
    (body, vec![top])
}

/// **The points tried for a face's interior are on no record**: the disc's
/// rim passes the first centroid tried, `(1, 2)`, on it, in band of it or
/// off it, so a box and its members read the face at different points.
#[test]
fn a_section_read_inside_records_what_every_member_records() {
    let tol = Tol::witness();
    let other = prism_z::<f64>(&SQUARE, -1.0, 1.0, tol).body;
    let mut draw = Draw(0x1225_0002);
    let mut tally = Tally::default();
    for _ in 0..80 {
        let half = draw.half(tol);
        // Kept clear of the walls: `far` stops at a millimetre.
        let x = (
            1.3,
            draw.near(tol).clamp(-1e-3, 1e-3),
            draw.pick(&[0.0, 1.0, -1.0]),
        );
        trial(
            &mut tally,
            (half, tol),
            |_| {
                over(half, |p| {
                    side!(section(off(p, x)), prism_z(&SQUARE, -1.0, 1.0, tol).body)
                })
            },
            |p| side!(section(off(p, x)), &other),
            || format!("{x:?} ±{half:e}"),
        );
    }
    eprintln!("section: {tally:?}");
    tally.holds("complex_side, a section", 40);
}
