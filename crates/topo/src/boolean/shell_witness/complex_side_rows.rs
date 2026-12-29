//! **A box that answers which side of a solid a complex lies on leaves the
//! record of every member** ([`super::complex_side`]): random poses about
//! the band's edges, each read over a box of one parameter at `Sym<Interval>`,
//! as a leaf is, and at its members at `f64`. Where the box answers with no escalation, each
//! member gives the same answer, and the same record. The poses of the
//! searches cross nowhere, which is the question's premise and is not tested
//! here.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

test_utils::gated_to![
    "crates/topo/src/boolean/shell_witness.rs",
    "crates/topo/src/stands.rs",
    "crates/topo/src/solid_contain.rs",
    "crates/topo/src/containment.rs",
    "crates/topo/src/ray_walk.rs",
];

use super::{Against, complex_side};
use crate::body::Body;
use crate::boolean::Operand;
use crate::entity::FaceKey;
use crate::face_boxes::Indexed;
use crate::stands::Strict;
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

/// What the posed faces are to `$other`'s boundary: a side, `Some(None)`
/// where no witness found one, or `None` undecided. What building the pose
/// decided is on no record: the question's is read alone. At one scalar each,
/// since the operand's boxes are.
macro_rules! side {
    ($posed:expr, $other:expr) => {{
        let tol = Tol::witness();
        let building = Bracket::open();
        let ((body, faces), other) = ($posed, $other);
        drop(building);
        let other = Indexed::fresh(&other, band());
        match complex_side(
            &body,
            &faces,
            super::Asked::Region(crate::stands::Rungs::BelowSpline),
            (&other, Operand::B),
            band(),
            tol,
        )
        .unwrap()
        {
            Against::Off(side) => Some(Some(side)),
            Against::NoSide => Some(None),
            Against::Undecided(_) => None,
        }
    }};
}

/// `read`, and how many escalations it left.
fn with_open<R>(read: impl FnOnce() -> R) -> (R, usize) {
    let log = Bracket::open();
    let read = read();
    (read, log.finish().escalations.len())
}

/// The draw of a search for a counterexample: its seed varies, and the run
/// says it. That such a box can answer at all is the fixtures' to show.
fn search(label: &str) -> Draw {
    Draw(test_utils::fuzz::start(label).next_u64())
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
    let mut draw = search("complex-side-beside");
    let mut tally = Tally::default();
    for _ in 0..200 * test_utils::fuzz::effort() {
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
    tally.holds("complex_side, beside", 0);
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

/// The corner [`slotted`]'s profile starts at for its top face to be walked
/// from `(0, 0)`.
fn from_origin() -> usize {
    (0..SLOTTED.len())
        .find(|&first| {
            let (body, top) = slotted(0.0, first, (0.0, 0.5));
            let [from, to] = body.proven_face(top).edges()[0]
                .ends
                .map(|v| *body.get_point(body.get_vertex(v).unwrap().point).unwrap());
            from.equals_exactly(Point3::new(0.0, 0.0, 0.5))
                && to.equals_exactly(Point3::new(3.0, 0.0, 0.5))
        })
        .expect("the walk starts at every corner in turn")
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
    let first = from_origin();
    let mut draw = search("complex-side-section");
    let mut tally = Tally::default();
    for _ in 0..80 * test_utils::fuzz::effort() {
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
    tally.holds("complex_side, a section", 0);
}

/// **A witness left undecided is passed for a later one that reads a side**:
/// the small brick five ε off the unit brick, in band of it. Its left face
/// alone finds no side; read ahead of the rest of its brick it leaves nothing
/// open. Red where the ladder leaves a kept rung live.
#[test]
fn a_brick_in_band_is_sided_by_its_far_face_with_nothing_open() {
    let tol = Tol::witness();
    let unit = (0.0, 1.0);
    let other = brick::<f64>(unit, unit, unit, tol);
    let x = 1.0 + 5.0 * tol.eps();
    let (alone, open) = with_open(|| side!(beside(x, false), &other));
    assert!(alone.is_none() && open > 0, "{alone:?}, {open} open");
    let whole = with_open(|| side!(beside(x, true), &other));
    assert_eq!(whole, (Some(Some(Strict::Out)), 0));
}

/// **What the search for a face's point left undecided goes with the side
/// that point reads**: over a box the slot's corner stands about the first
/// point tried, and the point found after it is inside. Red where the search
/// is left live.
#[test]
fn a_section_over_a_box_is_sided_with_nothing_left_open() {
    let first = from_origin();
    over(1e-6, |p| {
        let building = Bracket::open();
        let (body, faces) = section(p, first);
        drop(building);
        let (found, open) =
            with_open(|| crate::stands::planar_interior_point(&body, faces[0], band()).unwrap());
        assert!(found.at.is_some() && open > 0, "the premise: {open} open");
        let read = with_open(|| side!(section(p, first), slotted(p, first, (-1.0, 1.0)).0));
        assert_eq!(read, (Some(Some(Strict::In)), 0));
    });
}

/// Where a tooth of the comb touches the plate ([`resting`]): under each
/// corner and each edge's middle of its top face, and under the centroid of
/// its second corner triple. The first triple's centroid, `x = 2`, is over a
/// valley.
const RIDGES: [f64; 10] = [0.0, 0.875, 1.5, 1.75, 2.125, 2.5, 2.75, 8.5 / 3.0, 2.9, 3.0];

/// A plate whose slot's floor stands at `y = 1 + p`, its top face, and a comb
/// resting on that face along [`RIDGES`]. The comb crosses the plate nowhere:
/// every point of the face off it is outside it.
fn resting<T: crate::props::AtRestPolicy + geom_core::Decide>(
    p: T,
) -> ((Body<T>, Vec<FaceKey>), Body<T>) {
    let (tol, k) = (Tol::witness(), T::from_f64);
    let certified = crate::test_support_fixtures::FaceGeometry::Certified;
    // From this corner on the triples are read in the order that
    // [`RIDGES`] says.
    let plate = [
        (3.0, 0.0),
        (3.0, 3.0),
        (2.5, 3.0),
        (2.5, 1.0),
        (1.75, 1.0),
        (1.75, 3.0),
        (0.0, 3.0),
        (0.0, 0.0),
    ];
    let mut body = Body::<T>::new();
    let ops = prism_ops(
        &mut body,
        &plate,
        (-1.0, 0.0),
        |x, y, z| Point3::new(k(x), if y == 1.0 { k(y) + p } else { k(y) }, k(z)),
        certified,
        tol,
    );
    let mut comb: Vec<(f64, f64)> = Vec::new();
    for (i, &x) in RIDGES.iter().enumerate() {
        comb.push((x, 0.0));
        if let Some(&next) = RIDGES.get(i + 1) {
            comb.push((f64::midpoint(x, next), 0.3));
        }
    }
    comb.extend([(4.0, 0.5), (4.0, 1.0), (-1.0, 1.0), (-1.0, 0.5)]);
    let mut other = Body::<T>::new();
    prism_ops(
        &mut other,
        &comb,
        (-4.0, 1.0),
        |x, z, w| Point3::new(k(x), k(-w), k(z)),
        certified,
        tol,
    );
    ((body, vec![ops.seed.face]), other)
}

/// **A face read at a point on the boundary answers for no point left
/// undecided.** The first point tried stands about the slot's floor, over a
/// valley of the comb, and reads outside where it is in the face; the second
/// is under a ridge, on the boundary. A box about `p = 0` finds no side and
/// leaves that open, so it splits: its members with `p > 0` read `Out`. Red
/// where the search is superseded whatever its point reads.
#[test]
fn no_side_rests_on_every_point_the_search_tried() {
    let member = |p: f64| {
        let (posed, other) = resting(p);
        side!(posed, other)
    };
    // A third of it is how far the point stands from the floor.
    let clear = 100.0 * band().escalate();
    assert_eq!(member(-clear), Some(None), "the floor is under the point");
    assert_eq!(
        member(clear),
        Some(Some(Strict::Out)),
        "the point is in the face"
    );
    for half in [clear, 1e-3] {
        let (boxed, open) = over(half, |p| {
            let (posed, other) = resting(p);
            with_open(|| side!(posed, other))
        });
        assert!(open > 0, "±{half:e}: {boxed:?} with nothing open");
    }
}

/// **No side over a face whose search was left open keeps the escalation
/// beside it.** The section of a prism over a triangle twelve ε high on a
/// base a metre long: every vertex and edge middle of it lies on one wall and
/// far from that wall's ends, and every point tried inside it stands in band
/// of a wall, so none is offered.
#[test]
fn no_side_over_an_open_search_leaves_its_escalation() {
    let tol = Tol::witness();
    let sliver = [(0.0, 0.0), (1.0, 0.0), (0.5, 1.2 * band().escalate())];
    let cut = prism_z::<f64>(&sliver, 0.0, 0.5, tol);
    let whole = prism_z::<f64>(&sliver, -1.0, 1.0, tol).body;
    let (read, open) = with_open(|| side!((cut.body, vec![cut.top_face]), &whole));
    assert_eq!(read, Some(None));
    assert!(open > 0, "no leaf certifies on it");
}
