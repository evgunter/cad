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
use crate::face_boxes::Indexed;
use crate::test_support_fixtures::{brick, prism_ops, prism_z};
use geom_core::k_stats::Bracket;
use geom_core::test_support::members::{Draw, Off, Tally, off, trial};
use geom_core::{Band, Interval, ParamSymbol, Point3, Sym, SymBudget, Tol};

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

/// A box's half width ([`Draw::half`]), no wider than a pose is built over
/// at a coarse tolerance: a millimetre.
fn half(draw: &mut Draw) -> f64 {
    draw.half(Tol::witness()).min(1e-3)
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
        let half = half(&mut draw);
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

/// The square `[0, 3]²` with a slot let in from its top, `[2, 2.5] × [1, 3]`.
const SLOTTED: [(f64, f64); 8] = [
    (0.0, 0.0),
    (3.0, 0.0),
    (3.0, 3.0),
    (2.5, 3.0),
    (2.5, 1.0),
    (2.0, 1.0),
    (2.0, 3.0),
    (0.0, 3.0),
];

/// The prism over [`SLOTTED`] from its corner `first` on, its slot moved by
/// `x` along the top, spanning `z`, and its top face.
fn slotted<T: crate::props::AtRestPolicy + geom_core::Decide>(
    x: T,
    first: usize,
    z: (f64, f64),
) -> (Body<T>, FaceKey) {
    let mut profile = SLOTTED;
    profile.rotate_left(first);
    let mut body = Body::<T>::new();
    let ops = prism_ops(
        &mut body,
        &profile,
        z,
        |along, y, z| {
            let slot = along == 2.0 || along == 2.5;
            let along = T::from_f64(along) + if slot { x } else { T::zero() };
            Point3::new(along, T::from_f64(y), T::from_f64(z))
        },
        crate::test_support_fixtures::FaceGeometry::Certified,
        Tol::witness(),
    );
    (body, ops.seed.face)
}

/// A section of the slotted prism, read by its cut face alone: every vertex
/// and edge of it lies on the prism, so its side is read at a point inside.
fn section<T: crate::props::AtRestPolicy + geom_core::Decide>(
    x: T,
    first: usize,
) -> (Body<T>, Vec<FaceKey>) {
    let (body, top) = slotted(x, first, (0.0, 0.5));
    (body, vec![top])
}

/// **The points tried for a face's interior are on no record**: the corner
/// of the slot stands by the first of them, `(2, 1)`, the centroid of the
/// square's corners `(0, 0)`, `(3, 0)`, `(3, 3)`, on it, in band of it or
/// off it, so a box and its members read the face at different points.
#[test]
fn a_section_read_inside_records_what_every_member_records() {
    let tol = Tol::witness();
    // The corner the profile starts at for the face to be walked from
    // `(0, 0)`.
    let first = (0..SLOTTED.len())
        .find(|&first| {
            let (body, top) = slotted(0.0, first, (0.0, 0.5));
            let [from, to] = body.proven_face(top).edges()[0]
                .ends
                .map(|v| *body.get_point(body.get_vertex(v).unwrap().point).unwrap());
            from.equals_exactly(Point3::new(0.0, 0.0, 0.5))
                && to.equals_exactly(Point3::new(3.0, 0.0, 0.5))
        })
        .expect("the walk starts at every corner in turn");
    let mut draw = Draw(0x1225_0002);
    let mut tally = Tally::default();
    for _ in 0..80 {
        let half = half(&mut draw);
        // Within the square: `far` stops at a millimetre.
        let x = (
            0.0,
            draw.near(tol).clamp(-1e-3, 1e-3),
            draw.pick(&[0.0, 1.0, -1.0]),
        );
        trial(
            &mut tally,
            (half, tol),
            |_| {
                over(half, |p| {
                    let x = off(p, x);
                    side!(section(x, first), slotted(x, first, (-1.0, 1.0)).0)
                })
            },
            |p| {
                let x = off(p, x);
                side!(section(x, first), slotted(x, first, (-1.0, 1.0)).0)
            },
            || format!("{x:?} ±{half:e}"),
        );
    }
    eprintln!("section: {tally:?}");
    tally.holds("complex_side, a section", 40);
}

/// **`On` over a face whose search was left open keeps the escalation
/// beside it.** The section of a prism over a triangle twelve ε high on a
/// base a metre long: every vertex and edge middle of it lies on one wall and
/// far from that wall's ends, and every point tried inside it stands in band
/// of a wall, so none is offered.
#[test]
fn on_over_an_open_search_leaves_its_escalation() {
    let tol = Tol::witness();
    let sliver = [(0.0, 0.0), (1.0, 0.0), (0.5, 1.2 * band().escalate())];
    let cut = prism_z::<f64>(&sliver, 0.0, 0.5, tol);
    let whole = prism_z::<f64>(&sliver, -1.0, 1.0, tol).body;
    let log = Bracket::open();
    let read = side!((cut.body, vec![cut.top_face]), &whole);
    let log = log.finish();
    assert_eq!(read, Some(crate::boolean::SideCode::On));
    assert!(!log.escalations.is_empty(), "no leaf certifies on it");
}
