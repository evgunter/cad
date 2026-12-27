//! **A Boolean at a point where a face of one operand touches itself**: a
//! corner of the face stands on another of its own edges, so the operand has
//! two vertices at the point and the face a corner at each. The other operand
//! has a corner, or an edge, there too.
//!
//! What the face holds about the point is less than either corner spans
//! (`crates/topo/src/link/README.md`, "A face's arcs"), and the operation is
//! read by what it holds.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Point3, Tol};
use sweep::test_support::finished;
use topo::test_support as fx;
use topo::{AtRestBody, Body, BooleanError, BooleanErrorKind, BooleanResult};

type Rest = AtRestBody<f64>;
type Out = Result<BooleanResult<f64>, BooleanError>;

fn tol() -> Tol {
    Tol::witness()
}

/// A prism over a `(y, z)` profile, along `x`, all in quarters.
fn along_x(profile: &[(f64, f64)], x: (f64, f64)) -> Rest {
    let mut body = Body::<f64>::new();
    let quarters: Vec<_> = profile.iter().map(|&(y, z)| (y / 4.0, z / 4.0)).collect();
    let at = |y, z, x| Point3::new(x, y, z);
    let span = (x.0 / 4.0, x.1 / 4.0);
    fx::prism_ops(
        &mut body,
        &quarters,
        span,
        at,
        fx::FaceGeometry::Certified,
        tol(),
    );
    fx::describe_as_intersections(&mut body, tol());
    finished("a prism along x", body, tol())
}

fn boxed(x: (f64, f64), (y0, y1): (f64, f64), (z0, z1): (f64, f64)) -> Rest {
    along_x(&[(y0, z0), (y1, z0), (y1, z1), (y0, z1)], x)
}

fn volume(body: &Rest) -> f64 {
    topo::mass_properties_structural(body, tol())
        .unwrap()
        .volume
}

/// A box on two wedges, one either side of `x = 1`, the box reaching to
/// `y = top / 4`. The narrow wedge's top edge comes up from below to the box's
/// bottom edge at `(1, 1.25, 0.75)`, so the wall at `x = 1` has a corner there
/// that stands on its own edge.
fn touching(top: f64, foot: f64) -> Rest {
    let unite = |a: &Rest, b: &Rest| match topo::union(a, b, tol()) {
        Ok(BooleanResult::Body(r)) => r.body,
        other => panic!("the operand builds: {other:?}"),
    };
    let narrow = along_x(&[(foot, 2.0), (5.0, 2.0), (5.0, 3.0)], (4.0, 5.0));
    let wide = along_x(&[(1.0, 0.0), (6.0, 0.0), (6.0, 4.0)], (3.0, 4.0));
    unite(
        &unite(&boxed((4.0, 5.0), (4.0, top), (3.0, 4.0)), &narrow),
        &wide,
    )
}

/// What an operation comes to: its volume, with every face named for what it
/// holds, or a refusal.
#[derive(Debug, PartialEq)]
enum Said {
    Builds(f64),
    Refuses(BooleanErrorKind),
}
use Said::{Builds, Refuses};

fn said(out: Out) -> Said {
    match out {
        Ok(BooleanResult::Empty) => Builds(0.0),
        Ok(BooleanResult::Body(r)) => {
            assert!(
                r.holdings.faces().all(|(_, held)| held.faces().is_some()),
                "a face is not named for what it holds"
            );
            Builds(volume(&r.body))
        }
        Err(why) => Refuses(why.kind()),
    }
}

/// Each operation of `a` and `b`, in the order `a ∪ b`, `b ∪ a`, `a ∩ b`,
/// `b ∩ a`, `a − b`, `b − a`, against `want`.
fn check(what: &str, (a, b): (&Rest, &Rest), want: [Said; 6]) {
    let got = [
        topo::union(a, b, tol()),
        topo::union(b, a, tol()),
        topo::intersect(a, b, tol()),
        topo::intersect(b, a, tol()),
        topo::subtract(a, b, tol()),
        topo::subtract(b, a, tol()),
    ];
    let names = ["a ∪ b", "b ∪ a", "a ∩ b", "b ∩ a", "a − b", "b − a"];
    for ((name, got), want) in names.into_iter().zip(got).zip(want) {
        let got = said(got);
        let same = match (&got, &want) {
            (Builds(x), Builds(y)) => (x - y).abs() < 1e-9,
            _ => got == want,
        };
        assert!(same, "{what}, {name}: {got:?}, want {want:?}");
    }
}

/// **A box whose corner lies in the other's material, on a part of the plane
/// that is no face.** Its wall at `x = 1` runs over directions that the
/// touching face's corner spans and the face does not hold. Nothing crosses at
/// the point. `a − b` meets four sheets on a line past it, which is refused
/// (`work/cleavetail/a-difference-whose-partner-ends-inside-a-slit-overlaps-its-wedges.md`).
/// Red where the pair search takes the corner's span for the face: three of
/// the six then leave loose ends, one refuses in its fates, and one builds
/// with a face unnamed.
#[test]
fn a_corner_over_what_the_face_does_not_hold_neither_crosses_nor_coincides() {
    let a = touching(6.0, 3.0);
    let b = boxed((3.0, 4.0), (5.0, 6.0), (3.0, 4.0));
    let (union, both) = (67.0 / 320.0, 3.0 / 320.0);
    check(
        "a box in the corner",
        (&a, &b),
        [
            Builds(union),
            Builds(union),
            Builds(both),
            Builds(both),
            Refuses(BooleanErrorKind::LineWedges),
            Builds(1.0 / 64.0 - both),
        ],
    );
}

/// **A wedge that crosses at the point, at one of the two vertices.** The
/// corner of the touching face spans two rays of the crossing that the face
/// does not hold there. `a − b` builds its faces and is refused at rest, a
/// corner of one crossing its other corner at the point. Red where a crossing
/// is kept at a vertex whose face does not hold its ray: four of the six then
/// pair it twice.
#[test]
fn a_crossing_is_read_at_the_one_vertex_whose_face_holds_its_ray() {
    let a = touching(7.0, 2.0);
    let b = along_x(&[(5.0, 3.0), (6.0, 3.0), (5.0, 4.0)], (2.0, 5.0));
    let union = 683.0 / 2880.0;
    let both = 29.0 / 128.0 + 3.0 / 128.0 - union;
    check(
        "a wedge through the corner",
        (&a, &b),
        [
            Builds(union),
            Builds(union),
            Builds(both),
            Builds(both),
            Refuses(BooleanErrorKind::ResultInvalid),
            Builds(3.0 / 128.0 - both),
        ],
    );
}

/// **A crossing that runs from an edge at one vertex to an edge at the other**
/// refuses as the limit that it is, where the result keeps the touching face's
/// own copy. A box stands with an edge through the point, its wall at `x = 1`
/// on the face between the two edges. `b ∩ a` meets the same run as a cut in
/// the face that it drops, and refuses there. Red where a pair of vertices
/// left with one crossing is a broken invariant.
#[test]
fn a_run_between_the_two_vertices_is_a_limit() {
    let a = touching(6.0, 3.0);
    let b = boxed((2.0, 4.0), (5.0, 6.0), (2.0, 5.0));
    let run = || Refuses(BooleanErrorKind::RunBetweenVertices);
    check(
        "a box with an edge through the point",
        (&a, &b),
        [
            Builds(87.0 / 320.0),
            run(),
            run(),
            Refuses(BooleanErrorKind::ClassificationInvariant),
            run(),
            Builds(87.0 / 320.0 - 13.0 / 64.0),
        ],
    );
}
