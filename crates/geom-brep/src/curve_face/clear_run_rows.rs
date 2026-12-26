//! **A run clear of a face says that alone, whichever way it leans**
//! (`EdgeFacePose::Clearance`): a line against a cylinder wall, and a conic
//! or a spiric section against a plane. Each is asked first whether it stands clear, so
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

/// The line through `(x, before, 0)` along `(0, lean, 1)`, over a run of `run`
/// from there, against the unit wall about `z`: at `x = 1` it touches the wall
/// at `y = 0`.
fn near_a_touch<T: crate::ScalarLanes>(x: T, (before, lean, run): (f64, f64, f64)) -> Said<T> {
    let k = T::from_f64;
    let along = Vec3::new(T::zero(), k(lean), T::one());
    let line = Curve3::line(
        Point3::new(x, k(before), T::zero()),
        geom_core::UnitVec3::squared(along),
    );
    let wall = Surface::Cylinder {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        radius: geom::Radius::fixture(T::one(), Tol::witness()),
    };
    read((&line, (T::zero(), k(run))), &wall)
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

/// A quarter of the unit circle about the origin in the plane `z = 0`, from
/// `+x` to `+y`, against the plane `y = depth`.
fn a_quarter_over<T: crate::ScalarLanes>(depth: T) -> Said<T> {
    let circle = Curve3::circle(
        Point3::origin(),
        Vec3::unit_z(),
        geom_core::Size::fixture(T::one()),
        Vec3::unit_x(),
    );
    let plane = Surface::Plane {
        frame: geom::Frame::new(
            Point3::new(T::zero(), depth, T::zero()),
            Vec3::unit_y(),
            Vec3::unit_x(),
        ),
    };
    let quarter = T::pi() / T::from_f64(2.0);
    read((&circle, (T::zero(), quarter)), &plane)
}

/// **An arc clear of a plane says that alone, wherever the rest of its circle
/// is**: a quarter circle over a plane that its circle crosses, grazes or
/// misses, off the quarter, and one under a plane past its top; then boxes of
/// each. A box about the graze is the one that a rod two long and a quarter
/// ball on its cap put to a test ray. Red where the whole circle is asked
/// first: the box about the graze leaves its belly open, and a member that
/// crosses says other things than one that misses.
#[test]
fn an_arc_clear_of_a_plane_says_that_alone_wherever_its_circle_goes() {
    for depth in [-0.5, -1.0, -1.5, 1.5] {
        for off in [0.0, gap(), -gap(), 1e-3, -1e-3] {
            let said = a_quarter_over(depth + off);
            assert!(
                said.clear_alone(),
                "{depth} and {off}: {:?} {:?}",
                said.got,
                said.record
            );
        }
        for half in [3e-6, 1e-3] {
            let said = a_quarter_over(at(depth - half, depth + half));
            assert!(
                said.clear_alone(),
                "{depth} within {half}: {:?} {:?}",
                said.got,
                said.record
            );
        }
    }
}

/// **An arc that comes to the plane keeps its questions**: a quarter circle
/// that crosses has its one meeting and says nothing of a clearance; one whose
/// top stands in the band's gap under the plane refuses, and leaves the
/// clearance open beside the belly; and so does a box about its top. Red where
/// such an arc is answered clear.
#[test]
fn an_arc_that_comes_to_a_plane_keeps_its_questions() {
    let clearance = EdgeFacePose::Clearance.erased();
    let crosses = a_quarter_over(0.5);
    assert_eq!(crosses.meetings(), Some(1), "{:?}", crosses.got);
    assert!(crosses.record.iter().all(|&(row, _)| row != clearance));
    let near = a_quarter_over(1.0 + gap());
    let about = a_quarter_over(at(1.0 - 3e-6, 1.0 + 3e-6));
    for (what, refused, open) in [
        ("in the gap", near.got.is_err(), near.open),
        ("about the top", about.got.is_err(), about.open),
    ] {
        assert!(refused, "{what}");
        assert!(open.contains(&Some(clearance)), "{what}: {open:?}");
        assert!(
            open.contains(&Some(EdgeFacePose::BellyGraze.erased())),
            "{what}: {open:?}"
        );
    }
}

/// **A clearance left open stands ahead of what was read behind it**: a line
/// beside a wall, a spiric beside a plane and an arc beside one, each known to a
/// box about where it is `Kε` off. The driver goes by a leaf's first open
/// question, and to split is what settles this one. Red where the reading behind
/// it is recorded first.
#[test]
fn a_clearance_left_open_stands_ahead_of_the_reading_behind_it() {
    let clearance = Some(EdgeFacePose::Clearance.erased());
    let edge = band().escalate();
    let about = |middle: f64| at(middle - 0.5 * edge, middle + 0.5 * edge);
    let line = beside_the_wall((about(1.0 + edge), about(1.0 + edge)));
    let oval = beside_the_plane((about(edge), at(0.0, 0.0)));
    let arc = a_quarter_over(about(1.0 + edge));
    let mut behind = 0;
    for (what, open) in [
        ("line", line.open),
        ("spiric", oval.open),
        ("arc", arc.open),
    ] {
        assert_eq!(open.first(), Some(&clearance), "{what}: {open:?}");
        behind += usize::from(open.len() > 1);
    }
    assert!(behind > 0, "no reading behind a clearance stayed open");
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

/// **A line read clear of a far wall is farther from it than the zero**, at the
/// least `ε` admitted and hundreds of metres from the origin, where a reading's
/// rounding is most of the band: lines beside a wall, along its axis or leaning by
/// a few `ε` over the run, up to two `Kε` off it on either side. Each that
/// reads `Apart` is walked, its distance told from `ε` by the exact squares of its
/// stored numbers. Red where the drift is not taken off the bound.
#[test]
fn a_far_line_read_clear_is_farther_off_than_the_zero() {
    use geom_core::exact::Dd;
    let eps = geom_core::tolerance::EPS_MIN;
    let band = Band::new(eps, 10.0 * eps).unwrap();
    let mut rng = test_utils::fuzz::start("clear-run-far-line");
    let (mut clear, mut other) = (0, 0);
    for _ in 0..test_utils::fuzz::scaled(4000) {
        let [cx, cy] = [0, 1].map(|_| rng.range(-900.0, 900.0));
        let (r, turn) = (rng.log_uniform(1e-2, 90.0), rng.range(0.0, 6.3));
        let from = r + band.escalate() * rng.range(-2.0, 2.0);
        let (x, y) = (cx + from * turn.cos(), cy + from * turn.sin());
        let len = rng.log_uniform(1e-2, 90.0);
        let lean = [0.0, 3.0 * eps, 20.0 * eps][rng.below(3)] / len;
        let [a, b] = [0, 1].map(|_| lean * rng.range(-1.0, 1.0));
        let dir = geom_core::UnitVec3::squared(Vec3::new(a, b, 1.0));
        let origin = Point3::new(x, y, 0.0);
        let carrier = Curve3::Line(geom::Line { origin, dir });
        let wall = Surface::Cylinder {
            frame: geom::Frame::new(Point3::new(cx, cy, 0.0), Vec3::unit_z(), Vec3::unit_x()),
            radius: geom::Radius::fixture(r, Tol::witness()),
        };
        if !matches!(
            super::pose::pose(&Span::new(&carrier, (0.0, len)), &wall, band),
            Ok(Pose::Apart)
        ) {
            other += 1;
            continue;
        }
        clear += 1;
        let outside = from > r;
        let edge = Dd::of(r) + Dd::of(if outside { eps } else { -eps });
        for i in 0..=16 {
            let t = len * f64::from(i) / 16.0;
            let d = dir.get();
            let [dx, dy] = [(x, d.x, cx), (y, d.y, cy)]
                .map(|(p, d, c)| Dd::of(p) - Dd::of(c) + Dd::of(d) * Dd::of(t));
            let past = (dx * dx + dy * dy - edge * edge).hi();
            assert!(
                if outside { past > 0.0 } else { past < 0.0 },
                "({x}, {y}) along {d:?} at {t}, off the wall of {r} about ({cx}, {cy}); {}",
                test_utils::fuzz::replay()
            );
        }
    }
    assert!(clear > 200 && other > 200, "{clear} clear, {other} not");
}

/// **A ray clear of a wall says that alone, over a box and at each member**:
/// rays along the axis at the nominal and at no other member, half a metre off
/// the wall on either side. Each answers a miss, and the whole records are one:
/// the clearance. The same box about the wall itself keeps its question. Red
/// where the box leaves less than its parallel member, or more.
#[test]
fn a_ray_clear_of_a_wall_says_what_its_members_say() {
    use crate::curve_face::line_quadric::{WallRootFault, WallRoots, line_wall_roots};
    type Cast<T> = (
        Result<WallRoots<T>, WallRootFault>,
        Vec<(geom_core::Predicate, Sign)>,
        usize,
    );
    fn cast<T: geom_core::Decide>(x: f64, lean: T) -> Cast<T> {
        let line = |origin, dir| geom::Line {
            origin,
            dir: geom_core::UnitVec3::squared(dir),
        };
        let bracket = geom_core::k_stats::Bracket::open();
        let got = line_wall_roots(
            line(
                Point3::new(T::from_f64(x), T::zero(), T::zero()),
                Vec3::new(lean, T::zero(), T::one()),
            ),
            line(Point3::origin(), Vec3::unit_z()),
            T::one(),
            T::one(),
            band(),
        );
        let log = bracket.finish();
        let said = log.verdicts.iter().map(|v| (v.predicate, v.sign)).collect();
        (got, said, log.escalations.len())
    }
    let clear = [(EdgeFacePose::Clearance.erased(), Sign::Positive)];
    let half = 1e-5;
    for x in [1.5, 0.5] {
        let (got, said, open) = cast(x, at(-half, half));
        assert!(matches!(got, Ok(WallRoots::Miss)), "{x}: {got:?}");
        assert_eq!((&said[..], open), (&clear[..], 0), "{x}, the box");
        for lean in [0.0, gap(), -gap(), half, -half] {
            let (got, said, open) = cast(x, lean);
            assert!(matches!(got, Ok(WallRoots::Miss)), "{x}, {lean}: {got:?}");
            assert_eq!((&said[..], open), (&clear[..], 0), "{x}, leaning {lean}");
        }
    }
    let (got, _, open) = cast(1.0, at(-half, half));
    assert!(got.is_err() && open > 0, "about the wall: {got:?}");
}

/// **A ray keeps a crossing behind its datum**: a line whose datum stands past a
/// unit wall and that leaves it from there. Its caller reads the crossings
/// either side of the datum, so the wall is no miss. Red where the clearance is
/// read ahead of the datum alone, which loses the wall and turns a solid inside
/// out.
#[test]
fn a_ray_keeps_a_crossing_behind_its_datum() {
    use crate::curve_face::line_quadric::{WallRoots, line_wall_roots};
    let line = |origin, dir| geom::Line {
        origin,
        dir: geom_core::UnitVec3::squared(dir),
    };
    let ray = line(Point3::new(1.5, 0.0, 0.0), Vec3::unit_x());
    let wall = line(Point3::origin(), Vec3::unit_z());
    let got = line_wall_roots(ray, wall, 1.0, 4.0, band());
    let Ok(WallRoots::Two([out, back])) = got else {
        panic!("both roots lie behind the datum: {got:?}");
    };
    assert!((out + 2.5).abs() < 1e-12 && (back + 0.5).abs() < 1e-12);
}

/// **A ray that misses a wall has no point of its window on it**: rays drawn
/// about a turned wall, their datum inside it and out, their window crossing it
/// ahead of the datum, behind it or not at all; at `f64`, and for the members of
/// a box of them. Each `Miss` is walked densely, and no place of it stands within
/// the zero of the wall or on its other side. Red where the miss speaks for half
/// of the window.
#[test]
fn a_ray_that_misses_a_wall_has_no_point_of_its_window_on_it() {
    use crate::curve_face::line_quadric::{WallRoots, line_wall_roots};
    fn cast<T: geom_core::Decide>(ray: [T; 6], axis: Vec3<f64>, r: f64, span: f64) -> bool {
        let k = T::from_f64;
        let [x, y, z, a, b, c] = ray;
        let axis = Vec3::new(k(axis.x), k(axis.y), k(axis.z));
        let line = |origin, dir| geom::Line {
            origin,
            dir: geom_core::UnitVec3::squared(dir),
        };
        let ray = line(Point3::new(x, y, z), Vec3::new(a, b, c));
        let wall = line(Point3::origin(), axis);
        let got = line_wall_roots(ray, wall, k(r), k(span), band());
        matches!(got, Ok(WallRoots::Miss))
    }
    let mut rng = test_utils::fuzz::start("clear-run-ray-window");
    let (mut misses, mut boxed) = (0, 0);
    for _ in 0..test_utils::fuzz::scaled(2000) {
        let r = rng.log_uniform(0.05, 3.0);
        let span = rng.log_uniform(0.1, 12.0);
        let axis = Vec3::new(rng.range(-0.4, 0.4), rng.range(-0.4, 0.4), 1.0).normalize();
        let lean = [1e-9, 1e-3, 1.0, 5.0][rng.below(4)];
        let mut ray = [0.0; 6];
        for v in &mut ray[..3] {
            *v = rng.range(-4.0, 4.0);
        }
        // Along the axis but for the lean, so that some run beside the wall.
        let off = [0, 1, 2].map(|_| lean * rng.range(-1.0, 1.0));
        ray[3..].copy_from_slice(&[axis.x + off[0], axis.y + off[1], axis.z + off[2]]);
        let half = [0.0, 1e-9, 1e-4, 1e-2][rng.below(4)];
        let whole = ray.map(|v| at(v - half, v + half));
        let box_misses = cast(whole, axis, r, span);
        boxed += usize::from(box_misses);
        for side in [0.0, -1.0, 1.0] {
            let one = ray.map(|v| v + half * side);
            let missed = cast(one, axis, r, span);
            misses += usize::from(missed);
            if !(missed || box_misses) {
                continue;
            }
            let d = Vec3::new(one[3], one[4], one[5]).normalize();
            let stands = |i: u32| {
                let p =
                    Vec3::new(one[0], one[1], one[2]) + d * (span * (f64::from(i) / 200.0 - 1.0));
                p.cross(axis).norm() - r
            };
            let first = stands(0);
            assert!(
                (0..=400).all(|i| stands(i) * first > 0.0 && stands(i).abs() > band().zero()),
                "{one:?} over {span} about {axis:?} of {r}; {}",
                test_utils::fuzz::replay()
            );
        }
    }
    assert!(
        misses > 200 && boxed > 100,
        "{misses} missed, {boxed} boxes"
    );
}

/// **A run that meets the face, or that its drift alone decides, keeps its
/// question open.** Lines against the wall: one that crosses it has one
/// meeting and says nothing of a clearance; one with an end in the band's gap
/// off it refuses; and a box along the axis at its nominal, about the wall
/// itself, refuses on the drift, and leaves the clearance open too, since a
/// member may be shown clear. Red where such a run is answered clear, or where
/// the box says nothing of the clearance.
#[test]
fn a_run_not_clear_of_a_wall_keeps_its_question_open() {
    let crosses = beside_the_wall((0.5, 1.5));
    assert_eq!(crosses.meetings(), Some(1), "{:?}", crosses.got);
    let clearance = EdgeFacePose::Clearance.erased();
    assert!(crosses.record.iter().all(|&(row, _)| row != clearance));
    for far in [1.5, 0.5] {
        let end = beside_the_wall((1.0 + gap(), far));
        assert!(end.got.is_err() && !end.closed(), "{far}: {:?}", end.got);
    }
    let about = beside_the_wall((at(1.0, 1.0), at(1.0 - 3e-6, 1.0 + 3e-6)));
    assert!(about.got.is_err(), "{:?}", about.got);
    assert!(about.open.contains(&Some(clearance)), "{:?}", about.open);
}

/// **A line's touch past its run does not speak for the run**: a line that
/// touches the unit wall a little before its start, its short run across the
/// axis, its middle 2.1 to 2.3 `Kε` off the wall. The box refuses on the touch,
/// and a member may be shown clear, so the clearance stays open. Red where the
/// touch refutes it: the box refuses with nothing open.
#[test]
fn a_touch_past_the_run_does_not_speak_for_the_run() {
    let escalate = band().escalate();
    let half = 0.02 * escalate;
    let mut refused = 0;
    for lean in [0.5, 1.0, 1e3] {
        for depth in [2.1, 2.15, 2.18, 2.2, 2.22, 2.25, 2.3] {
            let run = 2.4 * escalate * f64::hypot(1.0, lean) / lean;
            let pose = ((2.0 * depth * escalate).sqrt(), lean, run);
            let whole = near_a_touch(at(1.0 - half, 1.0 + half), pose);
            refused += usize::from(whole.got.is_err());
            for x in [1.0 - half, 1.0 + half] {
                let one = near_a_touch(x, pose);
                assert!(
                    !whole.closed() || !one.clear_alone() || whole.clear_alone(),
                    "{lean}, {depth}, at {x}: {:?} with nothing open",
                    whole.got
                );
            }
        }
    }
    assert!(refused > 0, "no box refused, so no row was asked");
}

/// **A section outside its convention is asked nothing**: a spiric of one oval,
/// its plane past the tube's inner edge, far from the plane it is read against.
/// The arm refuses it, and no clearance is said of it. Red where the bound is
/// read off a section whose regime is not.
#[test]
fn a_spiric_outside_its_convention_is_not_answered_clear() {
    let ring = geom::RingTorus::fixture(2.0, 0.7, Tol::witness());
    let one_oval = Curve3::Spiric {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        ring,
        offset: 1.6,
    };
    let plane = Surface::Plane {
        frame: geom::Frame::new(Point3::new(9.0, 0.0, 0.0), Vec3::unit_x(), Vec3::unit_z()),
    };
    let said = read((&one_oval, (-0.5, 0.5)), &plane);
    let clearance = EdgeFacePose::Clearance.erased();
    assert!(said.got.is_err(), "{:?}", said.got);
    assert!(said.record.iter().all(|&(row, _)| row != clearance));
}

/// **A box and its members answer and record alike, or the box is open**:
/// lines against the wall and spirics against the plane, drawn clear, just
/// clear by the middle's distance less half the drift, past that and still
/// off the face, and across it; and lines that touch the wall, on their run or
/// past an end of it; each known to a box. Red where a clear run's record tells
/// which reading showed it, and where a box refuses with nothing open beside a
/// member that is shown clear.
#[test]
fn a_box_and_its_members_say_alike_of_a_run_beside_a_face() {
    let mut rng = test_utils::fuzz::start("clear-run-box-and-member");
    let alike = |whole: &Said<Interval>, member: &Said<f64>, what: &dyn Fn() -> String| {
        if !whole.closed() {
        } else if whole.got.is_err() {
            assert!(!member.clear_alone(), "{:?}: {}", whole.got, what());
        } else {
            assert_eq!(
                (member.meetings(), &member.record, member.closed()),
                (whole.meetings(), &whole.record, true),
                "{}",
                what()
            );
        }
    };
    let replay = test_utils::fuzz::replay;
    for case in 0..test_utils::fuzz::scaled(1500) {
        let sides = [-1.0, 0.0, 1.0];
        if case % 3 == 2 {
            let (x, half, pose) = draw_a_touch(&mut rng);
            let whole = near_a_touch(at(x - half, x + half), pose);
            for side in sides {
                let member = near_a_touch(x + side * half, pose);
                let what = || format!("{x} ± {half} at {side}, {pose:?}\n{}", replay());
                alike(&whole, &member, &what);
            }
            continue;
        }
        let wall = case % 3 == 0;
        let (pose, half) = draw(&mut rng, wall);
        let boxes = [0, 1].map(|k| at(pose[k] - half[k], pose[k] + half[k]));
        let whole = beside((boxes[0], boxes[1]), wall);
        for _ in 0..3 {
            let one = [0, 1].map(|k| pose[k] + half[k] * sides[rng.below(3)]);
            let member = beside((one[0], one[1]), wall);
            let what = || {
                format!(
                    "{pose:?} within {half:?}, wall {wall}, at {one:?}\n{}",
                    replay()
                )
            };
            alike(&whole, &member, &what);
        }
    }
}

/// **A box of planes and its members answer and record alike of an arc**, or
/// the box is open: the quarter circle against planes `y = depth` from below
/// its circle to past its top, each known to a box. Red where a member whose
/// circle crosses the plane off the quarter says other things than one whose
/// circle misses it.
#[test]
fn a_box_and_its_members_say_alike_of_an_arc_beside_a_plane() {
    let mut rng = test_utils::fuzz::start("arc-over-plane-box-and-member");
    hold_quarter_boxes(&mut rng, test_utils::fuzz::scaled(800));
    // At one seed, so that some boxes are known to answer.
    let mut rng = test_utils::fuzz::Rng::from_seed(0x11260);
    let answered = hold_quarter_boxes(&mut rng, 200);
    assert!(answered > 20, "boxes answered: {answered}");
}

/// `n` drawn boxes of the plane under the quarter circle, each held to its
/// members: how many answered.
fn hold_quarter_boxes(rng: &mut test_utils::fuzz::Rng, n: usize) -> usize {
    let mut answered = 0;
    for _ in 0..n {
        let near = [-1.0, 0.0, 1.0][rng.below(3)];
        let depth = near + rng.range(-1.0, 1.0) * 10f64.powi(-(rng.below(9) as i32));
        let half = 10f64.powf(rng.range(-9.0, -2.0));
        let whole = a_quarter_over(at(depth - half, depth + half));
        if !whole.closed() || whole.got.is_err() {
            continue;
        }
        answered += 1;
        for part in [-1.0, 0.0, 1.0] {
            let member = a_quarter_over(depth + half * part);
            assert_eq!(
                (member.meetings(), &member.record, member.closed()),
                (whole.meetings(), &whole.record, true),
                "{depth} within {half}, at {part}\n{}",
                test_utils::fuzz::replay()
            );
        }
    }
    answered
}

/// What the bare pose answers of a run, and how many questions it leaves open.
fn posed<T: crate::ScalarLanes>(
    (carrier, span): (&Curve3<T>, (T, T)),
    surface: &Surface<T>,
) -> (&'static str, usize) {
    let bracket = geom_core::k_stats::Bracket::open();
    let got = super::pose::pose(&Span::new(carrier, span), surface, band());
    let open = bracket.finish().escalations.len();
    let what = match got {
        Ok(Pose::Apart) => "apart",
        Ok(Pose::Tangent(_)) => "touches",
        Ok(_) => "another",
        Err(_) => "refused",
    };
    (what, open)
}

/// The unit circle from `past` beyond its lowest point, a radian on, over the
/// plane `depth` below that point.
fn beside_its_trough<T: crate::ScalarLanes>(past: T, depth: f64) -> (&'static str, usize) {
    let circle = Curve3::circle(
        Point3::origin(),
        Vec3::unit_z(),
        geom_core::Size::fixture(T::one()),
        Vec3::unit_x(),
    );
    let plane = Surface::Plane {
        frame: geom::Frame::new(
            Point3::new(T::zero(), T::from_f64(-1.0 - depth), T::zero()),
            Vec3::unit_y(),
            Vec3::unit_x(),
        ),
    };
    let from = T::from_f64(1.5 * core::f64::consts::PI) + past;
    posed((&circle, (from, from + T::one())), &plane)
}

/// **An arc's touch past its run is never the answer**: the unit circle stands
/// within the zero over a plane at its lowest point or cuts into it by as little,
/// and the run starts past that, from where the circle is in the band's gap to
/// where it is past `Kε`. In the gap the arc refuses, and past it the run is clear,
/// at points and over boxes of the start. So an arc's touch may refute its
/// clearance (`Pose::meets`). Red where a touch past the run is answered.
#[test]
fn an_arcs_touch_past_its_run_is_never_the_answer() {
    let (zero, escalate) = (band().zero(), band().escalate());
    let (mut refused, mut clear) = (0, 0);
    for depth in [-0.9, -0.5, 0.0, 0.5, 0.9].map(|part| part * zero) {
        for height in [
            3.0 * zero,
            0.9 * escalate,
            escalate,
            1.1 * escalate,
            1.3 * escalate,
        ] {
            // The circle is `depth + s²/2` over the plane at `s` past its lowest point.
            let past = (2.0 * (height - depth)).sqrt();
            let boxed = [1e-4, 1e-2]
                .map(|part| beside_its_trough(at(past * (1.0 - part), past * (1.0 + part)), depth));
            for (what, _) in [beside_its_trough(past, depth)].into_iter().chain(boxed) {
                refused += usize::from(what == "refused");
                clear += usize::from(what == "apart");
                assert!(
                    ["refused", "apart"].contains(&what),
                    "{depth:e}, from {height:e} over the plane: {what}"
                );
            }
        }
    }
    assert!(refused > 0 && clear > 0, "{refused} refused, {clear} clear");
}

/// **An arc that touches a plane on its run leaves nothing open, however wide the
/// box**: the plane touches the circle within the arc, at every member of its
/// radius and of the way it leans, both known to a box. Some point of the run is
/// then on the plane at each, so none can be read clear. Red where a touch refutes
/// the clearance nowhere.
#[test]
fn an_arc_touching_a_plane_on_its_run_leaves_nothing_open() {
    use geom_core::{ParamSymbol, Sym, SymBudget};
    type Boxed = Sym<Interval>;
    let budget = SymBudget {
        max_terms: 256,
        max_degree: 16,
    };
    for half in [1e-5, 3e-5, 1e-4, 3e-4] {
        let (said, _) = geom_core::sym::with_session(budget, || {
            let known = |name: &str, about: f64| {
                let (lo, hi) = (about - half, about + half);
                Sym::param_over(
                    ParamSymbol::new(test_utils::symbol_id(name)),
                    Interval::from_bounds(lo, hi),
                    lo,
                    hi,
                )
            };
            let (radius, lean): (Boxed, Boxed) = (known("radius", 1.0), known("lean", 0.2));
            let circle = Curve3::circle(
                Point3::origin(),
                Vec3::unit_z(),
                geom_core::Size::fixture(radius),
                Vec3::unit_x(),
            );
            let (sin, cos) = lean.sin_cos();
            let normal = Vec3::new(sin, cos, Boxed::zero());
            let plane = Surface::Plane {
                frame: geom::Frame::new(Point3::origin() - normal * radius, normal, Vec3::unit_z()),
            };
            // The touch is at `3π/2 − lean`.
            let k = Boxed::from_f64;
            posed((&circle, (k(4.0), k(5.0))), &plane)
        });
        assert_eq!(said, ("touches", 0), "within {half}");
    }
}

/// A run of a conic and a plane, as drawn: the conic's centre, axis, seam and
/// semi-axes, the run, and the plane's normal and height from the centre.
#[derive(Clone, Copy, Debug)]
struct ArcAndPlane {
    centre: [f64; 3],
    axis: Vec3<f64>,
    seam: Vec3<f64>,
    semi: (f64, f64),
    run: (f64, f64),
    normal: Vec3<f64>,
    offset: f64,
}

impl ArcAndPlane {
    /// A circle or an ellipse of any pose and size, its plane leaning any way
    /// to the face's or nearly along it, over a run that is short, long, a whole
    /// turn, or holds the seam, and falls as often as one time in three. The face stands beside the run's lowest or
    /// highest point: by some `Kε`, or by up to metres.
    fn draw(rng: &mut test_utils::fuzz::Rng) -> Self {
        let any = |rng: &mut test_utils::fuzz::Rng| {
            let [x, y, z] = [0, 1, 2].map(|_| rng.range(-1.0, 1.0));
            Vec3::new(x, y, z + 1.5).normalize()
        };
        let axis = any(rng);
        let seam = {
            let v = any(rng).cross(axis);
            if v.norm() < 1e-2 {
                axis.orthonormal_basis().0
            } else {
                v.normalize()
            }
        };
        let size = rng.log_uniform(1e-2, 30.0);
        let semi = match rng.below(2) {
            0 => (size, size),
            _ => (size, size * rng.log_uniform(0.05, 20.0)),
        };
        let turn = core::f64::consts::TAU;
        let from = rng.range(-turn, turn);
        let run = match rng.below(4) {
            0 => rng.log_uniform(1e-5, 0.1),
            1 | 2 => rng.range(0.1, turn),
            _ => turn,
        };
        let normal = match rng.below(3) {
            0 => (axis + seam * rng.log_uniform(1e-9, 1e-1)).normalize(),
            _ => any(rng),
        };
        let mut drawn = Self {
            centre: [0, 1, 2].map(|_| rng.range(-20.0, 20.0)),
            axis,
            seam,
            semi,
            run: [(from, from + run), (from + run, from)][usize::from(rng.below(3) == 0)],
            normal,
            offset: 0.0,
        };
        let (low, high) = drawn.heights(normal, 0.0);
        let by = match rng.below(2) {
            0 => band().escalate() * rng.range(-1.0, 4.0),
            _ => rng.log_uniform(1e-7, 1.0) * [1.0, -0.3][rng.below(2)],
        };
        drawn.offset = [low - by, high + by][rng.below(2)];
        drawn
    }

    /// The run's least and greatest height over the plane of the unit `normal`
    /// that is `offset` from the centre: at its ends, wherever it holds the
    /// height's crest or trough, and at points between.
    fn heights(&self, normal: Vec3<f64>, offset: f64) -> (f64, f64) {
        let across = self.axis.cross(self.seam);
        let (p, q) = (
            normal.dot(self.seam) * self.semi.0,
            normal.dot(across) * self.semi.1,
        );
        let (t0, t1) = super::ascending(self.run);
        let crest = q.atan2(p);
        let turns = (-6..=6).map(|k| crest + core::f64::consts::PI * f64::from(k));
        let between = (0..=64).map(|i| t0 + (t1 - t0) * f64::from(i) / 64.0);
        turns
            .filter(|t| (t0..=t1).contains(t))
            .chain(between)
            .map(|t| p * t.cos() + q * t.sin() - offset)
            .fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), h| {
                (lo.min(h), hi.max(h))
            })
    }

    /// The run read against the plane moved by `moved` along its normal, which
    /// leans by `lean` toward the seam.
    fn read<T: crate::ScalarLanes>(&self, moved: T, lean: T) -> Said<T> {
        let k = T::from_f64;
        let v = |v: Vec3<f64>| Vec3::new(k(v.x), k(v.y), k(v.z));
        let [x, y, z] = self.centre.map(k);
        let centre = Point3::new(x, y, z);
        let carrier = Curve3::ellipse(
            centre,
            v(self.axis),
            geom_core::Size::fixture(k(self.semi.0)),
            geom_core::Size::fixture(k(self.semi.1)),
            v(self.seam),
        )
        .unwrap();
        let normal = v(self.normal) + v(self.seam) * lean;
        let normal = normal * (T::one() / normal.norm());
        let plane = Surface::Plane {
            frame: geom::Frame::new(
                centre + normal * (k(self.offset) + moved),
                normal,
                v(self.normal.orthonormal_basis().0),
            ),
        };
        read((&carrier, (k(self.run.0), k(self.run.1))), &plane)
    }

    /// How far the run stands off the plane moved and leaned so, zero or less
    /// where it reaches it.
    fn stands_off(&self, moved: f64, lean: f64) -> f64 {
        let normal = (self.normal + self.seam * lean).normalize();
        let (low, high) = self.heights(normal, self.offset + moved);
        low.max(-high)
    }
}

/// **A conic's run read clear of a plane is farther off than the zero, and one
/// that stands well off is read clear**: circles and ellipses against planes
/// that lean any way or nearly lie along them ([`ArcAndPlane::draw`]), and boxes
/// of the plane's height and lean about each. A box read clear has every member
/// clear, with its record. Red where the run's own crest and trough are left out
/// of its heights, and only its ends are read; and where a run that falls is read
/// as if it rose.
#[test]
fn a_conics_run_read_clear_of_any_plane_is_farther_off_than_the_zero() {
    let mut rng = test_utils::fuzz::start("clear-run-any-arc-any-plane");
    hold_any_arcs(&mut rng, test_utils::fuzz::scaled(3000));
}

/// **The draws hold each case**: at one seed, runs read clear, runs that are not,
/// and boxes read clear.
#[test]
fn the_drawn_arcs_and_planes_hold_each_case() {
    let mut rng = test_utils::fuzz::Rng::from_seed(0x11260);
    let (clear, other, boxed) = hold_any_arcs(&mut rng, 1000);
    assert!(
        clear > 100 && other > 100 && boxed > 100,
        "{clear} clear, {other} not, {boxed} boxes"
    );
}

/// `n` drawn arcs and planes held to what
/// [`a_conics_run_read_clear_of_any_plane_is_farther_off_than_the_zero`] says:
/// how many read clear, how many did not, and how many boxes read clear.
fn hold_any_arcs(rng: &mut test_utils::fuzz::Rng, n: usize) -> (usize, usize, usize) {
    let band = band();
    let (mut clear, mut other, mut boxed) = (0, 0, 0);
    for _ in 0..n {
        let drawn = ArcAndPlane::draw(rng);
        let apart = |said: &Result<Crossings<f64>, CrossRefusal<f64>>| matches!(said, Ok(found) if matches!(found.pose, Pose::Apart));
        let said = drawn.read(0.0, 0.0);
        let off = drawn.stands_off(0.0, 0.0);
        if apart(&said.got) {
            clear += 1;
            assert!(
                off > band.zero(),
                "{drawn:?} stands {off:e} off\n{}",
                test_utils::fuzz::replay()
            );
        } else {
            other += 1;
        }
        if off > 2.0 * band.escalate() {
            assert!(
                said.clear_alone(),
                "{drawn:?} stands {off:e} off: {:?} {:?}\n{}",
                said.got,
                said.record,
                test_utils::fuzz::replay()
            );
        }
        let [height, lean] = [0, 1].map(|_| match rng.below(3) {
            0 => 0.0,
            _ => rng.log_uniform(1e-10, 1e-2),
        });
        let whole = drawn.read(at(-height, height), at(-lean, lean));
        if !whole.clear_alone() {
            continue;
        }
        boxed += 1;
        for part in [
            [0.0, 0.0],
            [1.0, 1.0],
            [-1.0, 1.0],
            [1.0, -1.0],
            [-1.0, -1.0],
        ] {
            let (moved, leans) = (height * part[0], lean * part[1]);
            let off = drawn.stands_off(moved, leans);
            assert!(
                off > band.zero() && drawn.read(moved, leans).clear_alone(),
                "{drawn:?} moved {moved:e}, leaning {leans:e}, stands {off:e} off\n{}",
                test_utils::fuzz::replay()
            );
        }
    }
    (clear, other, boxed)
}

/// A line that touches the unit wall or nearly: its `x`, the half-width that is
/// known to, and [`near_a_touch`]'s pose, the run across the axis from a few
/// `Kε` to metres, the touch before it, on it or past it.
fn draw_a_touch(rng: &mut test_utils::fuzz::Rng) -> (f64, f64, (f64, f64, f64)) {
    let escalate = band().escalate();
    let lean = [0.5, 1.0, 1e3][rng.below(3)];
    let across = [2.4 * escalate, 5.0 * escalate, 1e-4, 1.0][rng.below(4)] * rng.range(0.5, 1.5);
    let stands = [0.0, 1.5, 2.2, 3.0, 1e3][rng.below(5)] * rng.range(0.9, 1.1);
    let reach = (2.0 * stands * escalate).sqrt();
    let before = [reach, -reach - across, -rng.unit() * across][rng.below(3)];
    let off = [0.0, 0.05, 0.5][rng.below(3)] * escalate * rng.range(-1.0, 1.0);
    let half = [0.0, 0.02, 0.2][rng.below(3)] * escalate * rng.unit();
    let run = across * f64::hypot(1.0, lean) / lean;
    (1.0 + off, half, (before, lean, run))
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
