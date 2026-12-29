//! **A plane line edge's chart image, read at the pair**
//! ([`crate::injective::Rim::pair_chart`]): on [`tilted`], a brick whose
//! cap height is the box, every chart coordinate of an edge's end that
//! moves is read through the door, where the point and the plane's
//! origin, each carrying the height, enter it once.

use super::*;
use crate::clearance::boundary_for_rows;
use crate::injective::Boundary;
use geom_core::Point2;
use geom_core::test_support::RawEnds as _;

/// Each plane face's line edges' chart ends, as `present_plane` reads
/// them ([`crate::injective::Rim::plane_chart`]), keyed by face and edge,
/// and the same read off the lifted carrier alone (no pair reading).
type Ends = Vec<(
    (FaceKey, crate::EdgeKey),
    [Point2<Interval>; 2],
    [Point2<Interval>; 2],
)>;

// bounds: quadrature — M5 PR 11, the certified-quadrature plumbing: the clearance engine's door;
// the rows read boundary_of's lift, and the frame's bracket as that lift reads it
fn ends_of<T: Decide + geom_core::CertifiedBounds>(body: &Body<T>) -> Ends {
    let mut out = Vec::new();
    for (face, _) in body.faces() {
        let b: Boundary = boundary_for_rows(body, face).expect("a brick face's boundary lifts");
        let Some(Ok(Surface::Plane { frame })) = body.face(face).map(|f| f.surface().cloned())
        else {
            panic!("a brick's face is planar");
        };
        let frame = geom_core::scalar_map::Reads::read_brackets(&frame);
        for rim in &b.edges {
            let read = rim.plane_chart(&frame).expect("a brick's edges are lines");
            let mut bare = rim.clone();
            bare.pair_chart = Default::default();
            let value = bare.plane_chart(&frame).expect("a brick's edges are lines");
            out.push(((face, rim.key), read, value));
        }
    }
    out
}

const HALF: f64 = 0.1;
const MEMBERS: [f64; 5] = [-1.0, -0.5, 0.0, 0.5, 1.0];

/// The four chart coordinates of an edge's two ends, start first.
fn coords(e: [Point2<Interval>; 2]) -> [Interval; 4] {
    [e[0].x, e[0].y, e[1].x, e[1].y]
}

/// **Every member's chart ends lie in the box's, which read narrower than
/// the lifted carrier's where a coordinate moves.** For each tilt, at
/// `1 ± 0.1`: each edge's ends read at the pair hold the `f64` member's
/// ends at five members across the box, its two ends included. Red if
/// the pair reading drops the plane's origin or swaps the chart's
/// references (each then misses the members), or reads a coordinate
/// over the box narrower than its members spread. At the square cap the
/// side faces' moving ends read the box's width once (`0.2` wide), where
/// the lifted carrier's read it twice (`0.4`): red if no coordinate is
/// read narrower.
#[test]
fn a_moving_plane_edges_chart_ends_hold_every_member_and_read_the_box_once() {
    let tol = Tol::witness();
    for tilt in TILTS {
        let boxed = over_tilted(HALF, tilt, false, |b, _| ends_of(b));
        let members: Vec<Ends> = MEMBERS
            .iter()
            .map(|f| ends_of(&tilted::<f64>(1.0 + f * HALF, tilt, false, tol)))
            .collect();
        let mut narrowed = 0;
        for (i, (key, read, value)) in boxed.iter().enumerate() {
            for (m, member) in MEMBERS.iter().zip(&members) {
                let (mkey, at, _) = member[i];
                assert_eq!(*key, mkey, "{tilt:?}: the member's keys are the box's");
                for (k, (r, a)) in coords(*read).iter().zip(coords(at)).enumerate() {
                    let mid = 0.5 * (a.lo() + a.hi());
                    assert!(
                        r.lo() <= mid && mid <= r.hi(),
                        "{tilt:?} {key:?} coordinate {k} at member {m}: {mid} outside the box's {r:?}"
                    );
                }
            }
            for (r, v) in coords(*read).iter().zip(coords(*value)) {
                assert!(
                    r.lo() >= v.lo() && r.hi() <= v.hi(),
                    "{tilt:?} {key:?}: the pair reading {r:?} is met with the value's {v:?}"
                );
                if v.hi() - v.lo() > 0.3 && r.hi() - r.lo() < 0.25 {
                    narrowed += 1;
                }
            }
        }
        println!("tilt {tilt:?}: {narrowed} chart coordinates read the box once");
        if tilt == (0.0, 0.0) {
            assert!(
                narrowed > 0,
                "the square cap's side faces read the box once"
            );
        }
    }
}

/// **A cell between a moving end's members is never read inside the
/// edge.** On the square cap's side face, a cell whose chart `v` lies
/// between the moving end at the box's low member and at its high one is
/// past the edge's end at one member and inside it at the other, so the
/// span `present_plane`'s `along` reads (the cell's reach inside the
/// edge's two ends, `min(x·len, (1 − x)·len)`) over the ends read at the
/// pair is not past the band; a cell at the edge's middle, inside at
/// every member, is.
#[test]
fn a_cell_between_a_moving_ends_members_is_never_read_inside_the_edge() {
    let tol = Tol::witness();
    let band = Band::linear(tol).expect("the witness band");
    let boxed = over_tilted(HALF, (0.0, 0.0), false, |b, _| ends_of(b));
    let low = ends_of(&tilted::<f64>(1.0 - HALF, (0.0, 0.0), false, tol));
    let high = ends_of(&tilted::<f64>(1.0 + HALF, (0.0, 0.0), false, tol));
    let span = |[p, q]: [Point2<Interval>; 2], (u, v): (Interval, Interval)| {
        let a = [q.x - p.x, q.y - p.y];
        let len2 = a[0].powi(2) + a[1].powi(2);
        let x = ((u - p.x) * a[0] + (v - p.y) * a[1]) / len2;
        let len = len2.sqrt();
        (x * len).min((Interval::from_f64(1.0) - x) * len)
    };
    let mid = |x: Interval| 0.5 * (x.lo() + x.hi());
    let (mut straddles, mut inside) = (0, 0);
    for (i, (key, read, _)) in boxed.iter().enumerate() {
        // The ends' members, at the box's two ends.
        let (lo, hi) = (low[i].1, high[i].1);
        for end in 0..2 {
            let (a, b) = (lo[end], hi[end]);
            // An end that moves along the edge's line, not across it.
            let moved = (mid(a.x) - mid(b.x)).abs() + (mid(a.y) - mid(b.y)).abs();
            if moved < 0.1 {
                continue;
            }
            let between = Point2::new(0.5 * (mid(a.x) + mid(b.x)), 0.5 * (mid(a.y) + mid(b.y)));
            let cell = (
                Interval::from_bounds(between.x - 1e-3, between.x + 1e-3),
                Interval::from_bounds(between.y - 1e-3, between.y + 1e-3),
            );
            let inside = span(*read, cell);
            assert!(
                inside.lo() <= band.escalate(),
                "{key:?}: a cell between the end's members read inside the edge: {inside:?}"
            );
            straddles += 1;
        }
        // A cell at the middle of an edge with a moving end is inside it
        // at every member, and the ends read at the pair say so.
        let [p, q] = *read;
        if (mid(lo[0].y) - mid(hi[0].y)).abs() + (mid(lo[1].y) - mid(hi[1].y)).abs() > 0.1 {
            let at = (
                Interval::from_f64(0.5 * (mid(p.x) + mid(q.x))),
                Interval::from_f64(0.5 * (mid(p.y) + mid(q.y))),
            );
            assert!(
                span(*read, at).lo() > band.escalate(),
                "{key:?}: a cell at the edge's middle is inside at every member: {:?}",
                span(*read, at)
            );
            inside += 1;
        }
    }
    assert!(
        straddles > 0 && inside > 0,
        "the square cap's side faces have moving ends: {straddles} straddle, {inside} inside"
    );
}

/// **Where a scalar holds no expression the chart is the lifted
/// carrier's**: at `f64` no chart coordinate is read at the pair, and at
/// `Interval` the pair's reading is the lifted carrier's own arithmetic,
/// so the two meet at its bits and `present_plane` reads what the lifted
/// carrier alone gives it.
#[test]
fn at_f64_and_interval_the_chart_is_the_lifted_carriers() {
    let tol = Tol::witness();
    let none = |faces: Vec<Boundary>| {
        faces.iter().all(|b| {
            b.edges
                .iter()
                .all(|r| r.pair_chart.iter().flatten().all(Option::is_none))
        })
    };
    for tilt in TILTS {
        let at_f64 = tilted::<f64>(1.0, tilt, false, tol);
        let at_interval = tilted::<Interval>(Interval::from_f64(1.0), tilt, false, tol);
        assert!(none(
            at_f64
                .faces()
                .map(|(f, _)| boundary_for_rows(&at_f64, f).expect("lifts"))
                .collect()
        ));
        for (key, read, value) in ends_of(&at_interval) {
            let bits = |e| coords(e).map(|x| (x.lo().to_bits(), x.hi().to_bits()));
            assert_eq!(bits(read), bits(value), "{tilt:?} {key:?}");
        }
    }
}

/// **Read through a motion, no chart is read at the pair.** A window read
/// through a motion pairs the moved carrier with the stored boundary, so
/// a pair reading of the stored plane's chart is another quantity there:
/// the square cap's windows hold pair readings read as they stand, and
/// none read through the identity motion. Red if a window under a motion
/// keeps them.
#[test]
fn a_window_read_through_a_motion_holds_no_pair_reading() {
    let any = |rims: Option<Vec<Vec<crate::injective::Rim>>>| {
        rims.expect("the windows build")
            .iter()
            .flatten()
            .any(|r| r.pair_chart.iter().flatten().any(Option::is_some))
    };
    let (still, moved) = over_tilted(HALF, (0.0, 0.0), false, |b, _| {
        let faces: Vec<FaceKey> = b.faces().map(|(k, _)| k).collect();
        let motion = geom_core::RigidMotion::identity();
        (
            any(crate::clearance::window_rims_for_rows(
                b,
                faces.clone(),
                None,
            )),
            any(crate::clearance::window_rims_for_rows(
                b,
                faces,
                Some(&motion),
            )),
        )
    });
    assert!(
        still,
        "the square cap's windows read their moving ends at the pair"
    );
    assert!(
        !moved,
        "a window read through a motion holds no pair reading"
    );
}
