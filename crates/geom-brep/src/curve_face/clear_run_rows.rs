//! **A run clear of a face says that alone, whichever way it leans**
//! (`EdgeFacePose::Clearance`): a line against a cylinder wall, and a spiric
//! section against a plane. Each is asked first whether it stands clear, so
//! a box that is parallel to the face at its nominal and at no other member
//! leaves nothing open.

#![allow(clippy::unwrap_used, clippy::panic)]

test_utils::gated_to![
    "crates/geom-brep/src/curve_face/pose.rs",
    "crates/geom-brep/src/curve_face/cross.rs",
    "crates/geom-brep/src/curve_face/line_quadric.rs",
];

use geom::{Curve3, Surface};
use geom_core::{Band, Interval, Point3, Real, Sign, Tol, Vec3};

use super::pose::{EdgeFacePose, Pose};
use super::{CrossRefusal, Crossings, cross};
use crate::curve_pair::Span;

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

/// A depth in the middle of the band's escalation gap.
fn gap() -> f64 {
    (band().zero() + band().escalate()) / 2.0
}

fn at(lo: f64, hi: f64) -> Interval {
    Interval::from_bounds(lo, hi)
}

/// What a run answers: the crossing reading, its verdicts, and the questions
/// left open.
struct Said<T: Real> {
    got: Result<Crossings<T>, CrossRefusal<T>>,
    record: Vec<(geom_core::Predicate, Sign)>,
    open: Vec<Option<geom_core::Predicate>>,
}

impl<T: Real> Said<T> {
    /// Whether it answered clear, with one verdict that says so and nothing
    /// open.
    fn clear_alone(&self) -> bool {
        matches!(&self.got, Ok(found) if matches!(found.pose, Pose::Apart))
            && self.record == [(EdgeFacePose::Clearance.erased(), Sign::Positive)]
            && self.closed()
    }

    /// Whether nothing was left open.
    fn closed(&self) -> bool {
        self.open.is_empty()
    }

    /// How many meetings it answered, `None` where it refused.
    fn meetings(&self) -> Option<usize> {
        self.got.as_ref().ok().map(|found| found.meetings.len())
    }
}

fn read<T: crate::ScalarLanes>(
    (carrier, span): (&Curve3<T>, (T, T)),
    surface: &Surface<T>,
) -> Said<T> {
    let bracket = geom_core::k_stats::Bracket::open();
    let got = cross(&Span::new(carrier, span), surface, band());
    let log = bracket.finish();
    Said {
        got,
        record: log.verdicts.iter().map(|v| (v.predicate, v.sign)).collect(),
        open: log.escalations.iter().map(|e| e.source.predicate).collect(),
    }
}

/// The line from `(x0, 0, 0)` to `(x1, 0, 1)` against the unit wall about
/// `z`.
fn beside_the_wall<T: crate::ScalarLanes>((x0, x1): (T, T)) -> Said<T> {
    let start = Point3::new(x0, T::zero(), T::zero());
    let along = Point3::new(x1, T::zero(), T::one()) - start;
    let carrier = Curve3::line(start, geom_core::UnitVec3::squared(along));
    let wall = Surface::Cylinder {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        radius: geom::Radius::fixture(T::one(), Tol::witness()),
    };
    read((&carrier, (T::zero(), along.norm())), &wall)
}

/// The oval of the torus `(2, 0.7)` about `z` cut by `x = 1`, over most of
/// its turn, against the plane `off` past it along `x`, its normal leaning by
/// `lean` toward `y`.
fn beside_the_plane<T: crate::ScalarLanes>((off, lean): (T, T)) -> Said<T> {
    let t = T::from_f64;
    let oval = Curve3::spiric(
        Point3::origin(),
        Vec3::unit_z(),
        Vec3::unit_x(),
        geom::RingTorus::fixture(2.0, 0.7, Tol::witness()),
        1.0,
        band(),
    )
    .unwrap()
    .fixture_at(geom_core::lift::Embed);
    let size = (T::one() + lean * lean).sqrt();
    let plane = Surface::Plane {
        frame: geom::Frame::new(
            Point3::new(T::one() + off, T::zero(), T::zero()),
            Vec3::new(T::one() / size, lean / size, T::zero()),
            Vec3::unit_z(),
        ),
    };
    read((&oval, (t(-3.0), t(3.0))), &plane)
}

/// **A line clear of a wall says that alone**: half a metre outside it and
/// half a metre inside, along the axis, leaning by a drift in the band's gap
/// and leaning by a millimetre; then boxes of them, along the axis at the
/// nominal and at no other member. Red where the drift is asked first: the
/// box leaves it open.
#[test]
fn a_line_clear_of_a_wall_says_that_alone_however_it_leans() {
    for x in [1.5, 0.5] {
        for lean in [0.0, gap(), -gap(), 1e-3, -1e-3] {
            let said = beside_the_wall((x, x + lean));
            assert!(
                said.clear_alone(),
                "{x} leaning {lean}: {:?} {:?}",
                said.got,
                said.record
            );
        }
        for half in [3e-6, 1e-3] {
            let said = beside_the_wall((at(x, x), at(x - half, x + half)));
            assert!(
                said.clear_alone(),
                "{x} within {half}: {:?} {:?}",
                said.got,
                said.record
            );
        }
    }
}

/// **A spiric section clear of a plane says that alone**: half a metre off
/// it on either side, as [`a_line_clear_of_a_wall_says_that_alone_however_it_leans`].
#[test]
fn a_spiric_clear_of_a_plane_says_that_alone_however_it_leans() {
    for off in [0.5, -0.5] {
        for lean in [0.0, gap(), -gap(), 1e-3, -1e-3] {
            let said = beside_the_plane((off, lean));
            assert!(
                said.clear_alone(),
                "{off} leaning {lean}: {:?} {:?}",
                said.got,
                said.record
            );
        }
        for half in [3e-6, 1e-3] {
            let said = beside_the_plane((at(off, off), at(-half, half)));
            assert!(
                said.clear_alone(),
                "{off} within {half}: {:?} {:?}",
                said.got,
                said.record
            );
        }
    }
}

/// **A ray clear of a wall misses it and leaves nothing open**: a box of
/// rays along the axis at the nominal and at no other member, half a metre
/// off the wall. The same box about the wall itself keeps its question. Red
/// where the drift that the miss does not rest on stays open.
#[test]
fn a_ray_clear_of_a_wall_leaves_no_drift_open() {
    use crate::curve_face::line_quadric::{WallRoots, line_wall_roots};
    let half = 1e-5;
    let cast = |x: f64| {
        let start = Point3::new(at(x, x), Interval::zero(), Interval::zero());
        let along = Vec3::new(at(-half, half), Interval::zero(), Interval::one());
        let line = |origin, dir| geom::Line {
            origin,
            dir: geom_core::UnitVec3::squared(dir),
        };
        let bracket = geom_core::k_stats::Bracket::open();
        let got = line_wall_roots(
            line(start, along),
            line(Point3::origin(), Vec3::unit_z()),
            Interval::one(),
            Interval::one(),
            band(),
        );
        (got, bracket.finish().escalations.is_empty())
    };
    for x in [1.5, 0.5] {
        let (got, closed) = cast(x);
        assert!(matches!(got, Ok(WallRoots::Miss)) && closed, "{x}: {got:?}");
    }
    let (got, closed) = cast(1.0);
    assert!(got.is_err() && !closed, "about the wall: {got:?}");
}

/// **A run that meets the face, or that its drift alone decides, keeps its
/// question open.** Lines against the wall: one that crosses it has one
/// meeting and says nothing of a clearance; one with an end in the band's gap
/// off it refuses; and a box along the axis at its nominal, about the wall
/// itself, refuses on the drift. Each that refuses leaves the clearance open
/// too, since a member may be shown clear. Red where such a run is answered
/// clear, or where its refusal says nothing of the clearance.
#[test]
fn a_run_not_clear_of_a_wall_keeps_its_question_open() {
    let crosses = beside_the_wall((0.5, 1.5));
    assert_eq!(crosses.meetings(), Some(1), "{:?}", crosses.got);
    let clearance = EdgeFacePose::Clearance.erased();
    assert!(crosses.record.iter().all(|&(row, _)| row != clearance));
    for far in [1.5, 0.5] {
        let end = beside_the_wall((1.0 + gap(), far));
        assert!(end.got.is_err(), "{far}: {:?}", end.got);
        assert!(end.open.contains(&Some(clearance)), "{far}: {:?}", end.open);
    }
    let about = beside_the_wall((at(1.0, 1.0), at(1.0 - 3e-6, 1.0 + 3e-6)));
    assert!(about.got.is_err(), "{:?}", about.got);
    assert!(about.open.contains(&Some(clearance)), "{:?}", about.open);
}

/// **A box and its members answer and record alike, or the box is open**:
/// lines against the wall and spirics against the plane, drawn clear, just
/// clear by the middle's distance less half the drift, past that and still
/// off the face, and across it, each known to a box. Red where a clear run's
/// record tells which reading showed it.
#[test]
fn a_box_and_its_members_say_alike_of_a_run_beside_a_face() {
    let mut rng = test_utils::fuzz::start("clear-run-box-and-member");
    for case in 0..test_utils::fuzz::scaled(1500) {
        let wall = case % 2 == 0;
        let (pose, half) = draw(&mut rng, wall);
        let boxes = [0, 1].map(|k| at(pose[k] - half[k], pose[k] + half[k]));
        let whole = beside((boxes[0], boxes[1]), wall);
        if !whole.closed() || whole.got.is_err() {
            continue;
        }
        for _ in 0..3 {
            let one = [0, 1].map(|k| pose[k] + half[k] * [-1.0, 0.0, 1.0][rng.below(3)]);
            let member = beside((one[0], one[1]), wall);
            assert_eq!(
                (member.meetings(), &member.record, member.closed()),
                (whole.meetings(), &whole.record, true),
                "{pose:?} within {half:?}, wall {wall}, at {one:?}\n{}",
                test_utils::fuzz::replay()
            );
        }
    }
}

fn beside<T: crate::ScalarLanes>(pose: (T, T), wall: bool) -> Said<T> {
    if wall {
        beside_the_wall(pose)
    } else {
        beside_the_plane(pose)
    }
}

/// A run's pose, `(x0, x1)` beside the wall or `(off, lean)` beside the
/// plane, and the half-widths it is known to.
fn draw(rng: &mut test_utils::fuzz::Rng, wall: bool) -> ([f64; 2], [f64; 2]) {
    let escalate = band().escalate();
    let near = [0.0, 0.5 * escalate, 1.5 * escalate, 1e-6, 1e-2, 0.5][rng.below(6)];
    let off = near * rng.range(0.8, 1.2) * [-1.0, 1.0][rng.below(2)];
    let lean = [0.0, 0.5 * escalate, 1e-6, 1e-2, 0.6][rng.below(5)] * rng.range(-1.0, 1.0);
    let half = |rng: &mut test_utils::fuzz::Rng| {
        [0.0, 0.1 * escalate, 1e-7, 1e-4][rng.below(4)] * rng.unit()
    };
    let half = [half(rng), half(rng)];
    let pose = if wall {
        // A steep line's middle less half its drift can fall short of the
        // wall though the run stands off it.
        [1.0 + off, 1.0 + off + lean]
    } else {
        [off, lean]
    };
    (pose, half)
}
