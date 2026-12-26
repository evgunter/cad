//! **The trace door** (`topo::boolean::trace`), read on carriers whose
//! answers are known in closed form: where a line or a circle crosses a
//! carrier, in which sense, the face's outward gradient there, and
//! whether a plane misses a carrier at all. A piece on the carrier and
//! a piece tangent to it refuse.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom::Surface;
use geom_core::{Band, Point3, Tol, Vec3};
use topo::boolean::trace::{
    Crossing, Passage, TraceFault, circle_crossings_to, plane_misses, ray_crossings,
    ray_crossings_to,
};

/// The whole turn's crossings: a piece that takes none of them.
fn circle_crossings(
    surface: &Surface<f64>,
    sense: bool,
    (center, axis, radius, u_ref): (Point3<f64>, Vec3<f64>, f64, Vec3<f64>),
    band: Band,
) -> Result<Vec<Crossing<f64>>, TraceFault> {
    let circle = (center, axis, u_ref * radius);
    circle_crossings_to(
        surface,
        geom_brep::FaceSense::of_same_sense(sense),
        None,
        circle,
        band,
        |_| None,
    )
}

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

fn sphere() -> Surface<f64> {
    Surface::Sphere {
        frame: geom::Frame::new(
            Point3::origin(),
            Vec3::new(0.0, 0.0, 1.0),
            Vec3::new(1.0, 0.0, 0.0),
        ),
        radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
    }
}

fn torus() -> Surface<f64> {
    Surface::Torus {
        frame: geom::Frame::new(
            Point3::origin(),
            Vec3::new(0.0, 0.0, 1.0),
            Vec3::new(1.0, 0.0, 0.0),
        ),
        ring: geom::RingTorus::fixture(2.0, 0.5, geom_core::Tol::witness()),
    }
}

fn floor() -> Surface<f64> {
    Surface::Plane {
        frame: geom::Frame::new(
            Point3::origin(),
            Vec3::new(0.0, 0.0, 1.0),
            Vec3::new(1.0, 0.0, 0.0),
        ),
    }
}

fn near(a: f64, b: f64, what: &str) {
    assert!((a - b).abs() <= 1e-12, "{what}: {a} against {b}");
}

/// A line through a unit ball enters at one and leaves at three, nearest
/// first, the outward gradient pointing out of the ball at each; the
/// face's sense reversed, the ball is the hole, and the passages swap.
#[test]
fn a_line_enters_and_leaves_a_ball_in_the_faces_sense() {
    let ray = |sense| {
        ray_crossings(
            &sphere(),
            sense,
            None,
            &geom::Ray::new(
                Point3::new(-2.0, 0.0, 0.0),
                geom::stated_direction(Vec3::new(1.0, 0.0, 0.0)),
            ),
            4.0,
            band(),
        )
        .expect("two crossings")
    };
    let out = ray(geom_brep::FaceSense::ALONG);
    assert_eq!(
        out.iter().map(|c| c.passage).collect::<Vec<_>>(),
        [Passage::Enter, Passage::Leave]
    );
    near(out[0].along, 1.0, "the entry");
    near(out[1].along, 3.0, "the exit");
    near(out[0].point.x, -1.0, "the entry's point");
    assert!(
        out[0].outward.x < 0.0 && out[1].outward.x > 0.0,
        "out of the ball"
    );
    let hole = ray(geom_brep::FaceSense::AGAINST);
    assert_eq!(
        hole.iter().map(|c| c.passage).collect::<Vec<_>>(),
        [Passage::Leave, Passage::Enter]
    );
    assert!(
        hole[0].outward.x > 0.0,
        "into the ball, out of the hole's material"
    );
}

/// A circle about the floor's `x` axis, from `(0, 1, 0)`, turns up and
/// over and crosses the floor once, half a turn on, entering the floor's
/// material below it; the whole turn back to the pen is not a crossing.
#[test]
fn a_circle_crosses_a_plane_half_a_turn_on() {
    let out = circle_crossings(
        &floor(),
        true,
        (
            Point3::origin(),
            Vec3::new(1.0, 0.0, 0.0),
            1.0,
            Vec3::new(0.0, 1.0, 0.0),
        ),
        band(),
    )
    .expect("one crossing");
    assert_eq!(out.len(), 1, "{out:?}");
    near(out[0].along, std::f64::consts::PI, "half a turn");
    near(out[0].point.y, -1.0, "at (0, -1, 0)");
    assert_eq!(out[0].passage, Passage::Enter);
}

/// A line in the floor lies on it, and a line grazing the ball touches
/// it once: both refuse.
#[test]
fn a_piece_on_or_tangent_to_a_carrier_refuses() {
    let on = ray_crossings(
        &floor(),
        geom_brep::FaceSense::ALONG,
        None,
        &geom::Ray::new(
            Point3::origin(),
            geom::stated_direction(Vec3::new(1.0, 0.0, 0.0)),
        ),
        1.0,
        band(),
    );
    assert_eq!(on.map(|c| c.len()), Err(TraceFault::OnCarrier));
    let grazing = ray_crossings(
        &sphere(),
        geom_brep::FaceSense::ALONG,
        None,
        &geom::Ray::new(
            Point3::new(-2.0, 1.0, 0.0),
            geom::stated_direction(Vec3::new(1.0, 0.0, 0.0)),
        ),
        4.0,
        band(),
    );
    assert_eq!(grazing.map(|c| c.len()), Err(TraceFault::Grazing));
}

/// A plane misses a ball beyond its radius and a torus beyond its tube
/// (along the axis) or its spine's shadow and tube (across it); one
/// carrier-extent table answers both, and the largest reach of a torus
/// in any direction is its spine and tube together.
#[test]
fn a_plane_misses_a_carrier_beyond_its_extent() {
    let misses = |surface: &Surface<f64>, at: [f64; 3], normal: [f64; 3]| {
        plane_misses(
            surface,
            Point3::new(at[0], at[1], at[2]),
            Vec3::new(normal[0], normal[1], normal[2]),
            band(),
        )
        .expect("decided")
    };
    let up = [0.0, 0.0, 1.0];
    let across = [1.0, 0.0, 0.0];
    assert!(misses(&sphere(), [0.0, 0.0, 1.5], up));
    assert!(!misses(&sphere(), [0.0, 0.0, 0.5], up));
    assert!(misses(&torus(), [0.0, 0.0, 0.75], up));
    assert!(!misses(&torus(), [0.0, 0.0, 0.25], up));
    assert!(misses(&torus(), [2.75, 0.0, 0.0], across));
    assert!(!misses(&torus(), [2.25, 0.0, 0.0], across));
    assert!(misses(&floor(), [0.0, 0.0, 1.0], up));
    assert!(!misses(&floor(), [0.0, 0.0, 0.0], up));
    assert!(!misses(&floor(), [0.0, 0.0, 1.0], across));

    let along_axis = torus()
        .cover()
        .expect("a bounded carrier")
        .support(Vec3::new(0.0, 0.0, 1.0));
    near(along_axis, 0.5, "the tube alone along the axis");

    // A sphere whose centre is not a finite point bounds no region:
    // the refusal says so, rather than calling it a carrier with no
    // closed form.
    let unbounded = Surface::Sphere {
        frame: geom::Frame::new(
            Point3::new(f64::INFINITY, 0.0, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
            Vec3::new(1.0, 0.0, 0.0),
        ),
        radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
    };
    assert_eq!(
        plane_misses(
            &unbounded,
            Point3::new(0.0, 0.0, 2.0),
            Vec3::new(0.0, 0.0, 1.0),
            band()
        ),
        Err(TraceFault::Unbounded {
            carrier: geom::SurfaceKind::Sphere,
            what: geom::cover::Unknown::NonFinite,
        }),
        "a non-finite sphere"
    );
}

/// A piece through a cone's apex crosses it where the cone has no
/// outward normal, so no sense to read: a line through the apex (its one
/// double root there) and a circle through it in a meridian plane (the
/// apex's double root among its crossings) refuse
/// [`TraceFault::Apex`]: the curve × face pose reads each `Through` the
/// apex, its datum and no meeting, and the trace refuses it.
#[test]
fn a_piece_through_a_cones_apex_refuses_at_the_apex() {
    let cone = Surface::Cone {
        frame: geom::Frame::new(
            Point3::origin(),
            Vec3::new(0.0, 0.0, 1.0),
            Vec3::new(1.0, 0.0, 0.0),
        ),
        slope: geom::ConeSlope::fixture_half_angle(0.5),
    };
    let line = ray_crossings(
        &cone,
        geom_brep::FaceSense::ALONG,
        None,
        // The ray from `(−2, 0, 0.3)` through the apex, its reach `4` along
        // `(1, 0, −0.15)`, in metres on its unit direction.
        &geom::Ray::new(
            Point3::new(-2.0, 0.0, 0.3),
            geom_core::UnitVec3::squared(Vec3::new(1.0, 0.0, -0.15)),
        ),
        4.0 * Vec3::new(1.0, 0.0, -0.15).norm(),
        band(),
    );
    assert_eq!(
        line.map(|c| c.len()),
        Err(TraceFault::Apex),
        "a line through the apex"
    );
    let (cx, cz) = (0.5f64, 0.2f64);
    let circle = circle_crossings(
        &cone,
        true,
        (
            Point3::new(cx, 0.0, cz),
            Vec3::new(0.0, 1.0, 0.0),
            cx.hypot(cz),
            Vec3::new(1.0, 0.0, 0.0),
        ),
        band(),
    );
    assert_eq!(
        circle.map(|c| c.len()),
        Err(TraceFault::Apex),
        "a circle through the apex"
    );
}

/// A circle along the torus's top parallel, 5e-9 m below it, is in the
/// curve × face pose's escalation gap at a band of `[1e-9, 1e-8]` (a
/// coaxial circle's constant residual): the trace refuses with the
/// pose's own escalation (`TraceFault::Escalated`, named by its K name),
/// which states its own recourse, and with no decision of the Boolean's.
#[test]
fn a_circle_in_the_torus_poses_band_refuses_with_the_poses_escalation() {
    let got = circle_crossings(
        &torus(),
        true,
        (
            Point3::new(0.0, 0.0, 0.5 - 5e-9),
            Vec3::new(0.0, 0.0, 1.0),
            2.0,
            Vec3::new(1.0, 0.0, 0.0),
        ),
        Band::new(1e-9, 1e-8).unwrap(),
    );
    let Err(TraceFault::Escalated(diag)) = got else {
        panic!("the door's escalation, not {got:?}");
    };
    assert!(
        matches!(
            diag.decided(),
            Some(
                geom_brep::EdgeFacePose::TorusTilt
                    | geom_brep::EdgeFacePose::TorusOffset
                    | geom_brep::EdgeFacePose::TorusConstant
                    | geom_brep::EdgeFacePose::TorusPlaneHeight
            )
        ),
        "named by the pose's torus rung: {diag:?}"
    );
}

/// **A graze past the crossing a piece takes refuses nothing** (DESIGN
/// `[placement]`: a trace decides nothing past the crossing a piece
/// takes). A line along `x` at `y = 1.5`, in the torus's middle plane,
/// enters its tube at `x = −2` and runs on to touch the tube's inner
/// equator at `x = 0`. Read whole, the line grazes the carrier and
/// refuses. A piece that takes its first entry reads that entry: the
/// graze stands past it, and no turn is involved.
///
/// *Breaks if* the step reads the run whole and refuses on the graze.
#[test]
fn a_graze_past_the_taken_crossing_refuses_nothing() {
    // Pinned red: the curve × face pose classes the line's whole carrier
    // tangent, so every prefix of the run refuses
    // (`work/germ/the-curve-face-pose-classes-the-carrier-not-the-span-a-trace-reads.md`).
    test_utils::pinned_red::row(
        Tol::witness().eps(),
        &test_utils::pinned_red::every_row(),
        "the graze past the taken entry",
        &["the piece takes its first entry: Grazing"],
        a_graze_past_the_taken_crossing_reads_the_entry,
    );
}

/// The row [`a_graze_past_the_taken_crossing_refuses_nothing`] pins.
fn a_graze_past_the_taken_crossing_reads_the_entry() {
    use topo::boolean::trace::ray_crossings_to;
    let ray = geom::Ray::new(Point3::new(-4.0, 1.5, 0.0), geom_core::UnitVec3::exact_x());
    let whole = ray_crossings(
        &torus(),
        geom_brep::FaceSense::ALONG,
        None,
        &ray,
        8.0,
        band(),
    );
    assert!(
        matches!(whole, Err(TraceFault::Grazing)),
        "read whole, the line grazes the inner equator: {whole:?}"
    );
    let first_entry = |crossings: &[topo::boolean::trace::Crossing<f64>]| {
        crossings.iter().position(|c| c.passage == Passage::Enter)
    };
    let taken = ray_crossings_to(
        &torus(),
        geom_brep::FaceSense::ALONG,
        None,
        &ray,
        8.0,
        band(),
        first_entry,
    )
    .expect("the piece takes its first entry");
    let entry = taken[first_entry(&taken).expect("the entry")];
    near(
        entry.along,
        4.0 - (2.5f64 * 2.5 - 1.5 * 1.5).sqrt(),
        "the entry along the line",
    );
    assert!(
        taken.iter().all(|c| c.along < 4.0),
        "nothing past the entry and its gap is read: {taken:?}"
    );
}

/// A ray tilted `c = 7.5·10⁻⁹` off the floor, crossing it at the middle
/// of a run of 2: the curve × face pose reads its drift over the run,
/// `c·2`, definite, and roots it there, while the crossing's sense over
/// the run's reach from the crossing, 1, is `7.5·10⁻⁹`, in band under
/// `(10⁻⁹, 10⁻⁸)`. The whole run stands within `7.5·10⁻⁹` of the floor.
fn mid_run_ray() -> geom::Ray<f64> {
    let c = 7.5e-9_f64;
    let dir = Vec3::new((1.0 - c * c).sqrt(), 0.0, c);
    geom::Ray::new(
        Point3::origin() + dir * -1.0,
        geom_core::UnitVec3::squared(dir),
    )
}

/// **A ray's crossing is levered at the run's reach from the crossing,
/// not at the run.** The mid-run ray above refuses its sense in band, at
/// both doors: the run (2), or the reach from the ray's start, would
/// claim a passage on a run that stands within the band of the floor.
#[test]
fn a_rays_crossing_mid_run_is_levered_at_its_reach_from_the_crossing() {
    let band = Band::new(1e-9, 1e-8).unwrap();
    let any = |cs: &[Crossing<f64>]| (!cs.is_empty()).then_some(0);
    let to = ray_crossings_to(
        &floor(),
        geom_brep::FaceSense::ALONG,
        None,
        &mid_run_ray(),
        2.0,
        band,
        any,
    );
    assert!(
        matches!(to, Err(TraceFault::Escalated(_))),
        "ray_crossings_to: the sense at the reach 1 is in band: {to:?}"
    );
    let whole = ray_crossings(
        &floor(),
        geom_brep::FaceSense::ALONG,
        None,
        &mid_run_ray(),
        2.0,
        band,
    );
    assert!(
        matches!(whole, Err(TraceFault::Escalated(_))),
        "ray_crossings: the sense at the reach 1 is in band: {whole:?}"
    );
}

/// **An arc's crossing is levered at the read arc's reach from the
/// crossing.** A circle of radius 10 about the origin, its plane tilted
/// `c = 1.2·10⁻⁹` about `x̂`, so it swings `1.2·10⁻⁸` off the floor and
/// crosses it at `θ = 0` and `θ = π`, at the sine `c`. It starts at
/// `θ = −1.2`, `1.1·10⁻⁸` off the floor, decided off it: a start nearer
/// the crossing stands within the band's zero over a run the end rule's
/// certificate cannot finish, and refuses
/// (`work/splice/a-conics-run-on-a-plane-is-certified-at-its-curvature.md`).
/// The piece takes its first crossing, at `1.2` along it,
/// and is read again to halfway to the next, about a quarter turn: that
/// arc reaches `√2·10` from the crossing, so the sense reads
/// `1.7·10⁻⁸`, a definite passage under `(10⁻⁹, 10⁻⁸)`. The arc's ball,
/// about half that radius, would read it in band and refuse.
#[test]
fn an_arcs_crossing_is_levered_at_its_reach_from_the_crossing() {
    let band = Band::new(1e-9, 1e-8).unwrap();
    let (r, c) = (10.0_f64, 1.2e-9_f64);
    let axis = Vec3::new(0.0, -c.sin(), c.cos());
    let (u0, v0) = (Vec3::new(1.0, 0.0, 0.0), Vec3::new(0.0, c.cos(), c.sin()));
    let start = -1.2_f64;
    let u = u0 * start.cos() + v0 * start.sin();
    let first = |cs: &[Crossing<f64>]| (!cs.is_empty()).then_some(0);
    let got = circle_crossings_to(
        &floor(),
        geom_brep::FaceSense::ALONG,
        None,
        (Point3::origin(), axis, u * r),
        band,
        first,
    );
    let along: Vec<f64> = got
        .as_ref()
        .unwrap_or_else(|e| panic!("the quarter arc reads its crossing definite: {e:?}"))
        .iter()
        .map(|x| x.along)
        .collect();
    assert!(
        along.len() == 1 && (along[0] - 1.2).abs() < 1e-9,
        "the one crossing taken, 1.2 along: {along:?}"
    );
}

/// **A circle whose stated directions name no frame refuses typed**: its
/// seam along its axis, or an axis of no length, is a frame the trace
/// decides it cannot mint ([`TraceFault::Frame`]), each naming the axis
/// that has no direction, and never a crossing read on a poisoned frame.
#[test]
fn a_circle_naming_no_frame_refuses_typed() {
    let circle = |axis: Vec3<f64>, seam: Vec3<f64>| {
        circle_crossings(&floor(), true, (Point3::origin(), axis, 1.0, seam), band())
    };
    let x = Vec3::new(1.0, 0.0, 0.0);
    for (what, read, axis) in [
        (
            "a seam along the axis",
            circle(x, x * 2.0),
            geom_core::OrthoAxis::V,
        ),
        (
            "an axis of no length",
            circle(Vec3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 1.0, 0.0)),
            geom_core::OrthoAxis::U,
        ),
    ] {
        assert!(
            matches!(
                &read,
                Err(TraceFault::Frame(geom_core::OrthonormalizeError { axis: a, .. })) if *a == axis
            ),
            "{what}: {read:?}"
        );
    }
}

/// **A circle's radius is minted after its frame, as its seam's reach in
/// the plane**: a seam whose length the format cannot square, finite or
/// not, refuses at the frame ([`TraceFault::Frame`]), before any radius
/// is minted; and a seam with a part along the axis states the radius of
/// its part in the plane. About `(0, 0, ½)` in the plane square to `ŷ`,
/// the seam `(1, 7, 0)` is the unit circle there, which meets the floor
/// at `x = ±√¾`; read as the seam's whole length, `√50`, it would meet
/// it at `±√49.75`.
#[test]
fn a_circles_radius_is_its_seams_reach_after_its_frame() {
    let read = |seam: Vec3<f64>| {
        circle_crossings_to(
            &floor(),
            geom_brep::FaceSense::ALONG,
            None,
            (Point3::origin(), Vec3::new(0.0, 0.0, 1.0), seam),
            band(),
            |_| None,
        )
    };
    for (what, seam) in [
        (
            "a seam whose square overflows",
            Vec3::new(1e308, 1e308, 0.0),
        ),
        ("a seam not finite", Vec3::new(f64::INFINITY, 0.0, 0.0)),
    ] {
        let got = read(seam);
        assert!(
            matches!(
                got,
                Err(TraceFault::Frame(geom_core::OrthonormalizeError {
                    axis: geom_core::OrthoAxis::V,
                    error: geom_core::UnitVec3Error::NonFiniteLength,
                }))
            ),
            "{what} is no frame: {got:?}"
        );
    }
    let tilted = circle_crossings_to(
        &floor(),
        geom_brep::FaceSense::ALONG,
        None,
        (
            Point3::new(0.0, 0.0, 0.5),
            Vec3::new(0.0, 1.0, 0.0),
            Vec3::new(1.0, 7.0, 0.0),
        ),
        band(),
        |_| None,
    )
    .unwrap_or_else(|e| panic!("the unit circle meets the floor: {e:?}"));
    let mut xs: Vec<f64> = tilted.iter().map(|c| c.point.x).collect();
    xs.sort_by(f64::total_cmp);
    let foot = 0.75_f64.sqrt();
    assert!(
        xs.len() == 2 && (xs[0] + foot).abs() < 1e-12 && (xs[1] - foot).abs() < 1e-12,
        "the unit circle meets the floor at ±√¾: {xs:?}"
    );
}

/// **A spline carrier is refused as unsupported**, not read: C5's line
/// arm finds a line's crossings of a chart, but a crossing's sense is
/// read off a closed-form outward normal, which a spline has none of.
#[test]
fn a_ray_across_a_spline_carrier_refuses_as_unsupported() {
    let patch = geom::test_support::unit_patch();
    let ray = geom::Ray::new(
        Point3::new(0.3, 0.4, -1.0),
        geom::stated_direction(Vec3::new(0.0, 0.0, 1.0)),
    );
    let got = ray_crossings(&patch, geom_brep::FaceSense::ALONG, None, &ray, 4.0, band());
    assert!(
        matches!(got, Err(TraceFault::Unsupported { carrier }) if carrier == patch.kind()),
        "{got:?}"
    );
}

/// A frame at `origin`, its axis `z` and its seam `x`.
fn frame_at(origin: Point3<f64>, z: Vec3<f64>, x: Vec3<f64>) -> geom::Frame<f64> {
    geom::Frame::new(origin, z, x)
}

/// A cylinder of radius `r` about the `z` axis, its origin stored `slid`
/// along it.
fn pin(r: f64, slid: f64) -> Surface<f64> {
    Surface::Cylinder {
        frame: frame_at(
            Point3::new(0.0, 0.0, slid),
            Vec3::new(0.0, 0.0, 1.0),
            Vec3::new(1.0, 0.0, 0.0),
        ),
        radius: geom::Radius::fixture(r, Tol::witness()),
    }
}

/// [`plane_misses`] at the scalar `T` of the same stated numbers.
fn misses_at<T: geom_core::Decide>(
    surface: &Surface<f64>,
    point: Point3<f64>,
    normal: Vec3<f64>,
) -> bool {
    let lift = T::from_f64;
    plane_misses(
        &surface.fixture_at(geom_core::lift::Stated(lift)),
        Point3::new(lift(point.x), lift(point.y), lift(point.z)),
        Vec3::new(lift(normal.x), lift(normal.y), lift(normal.z)),
        band(),
    )
    .expect("a closed-form carrier is read")
}

/// [`misses_at`] at `f64` and at `Interval`, which agree.
fn misses(surface: &Surface<f64>, point: Point3<f64>, normal: Vec3<f64>, what: &str) -> bool {
    let read = misses_at::<f64>(surface, point, normal);
    assert_eq!(
        read,
        misses_at::<geom_core::Interval>(surface, point, normal),
        "{what}: the two scalars"
    );
    read
}

/// The first crossing of `surface` along `dir` from `from`, `reach` long.
fn first_along(surface: &Surface<f64>, from: Point3<f64>, dir: Vec3<f64>, reach: f64) -> f64 {
    let found = ray_crossings(
        surface,
        geom_brep::FaceSense::ALONG,
        None,
        &geom::Ray::new(from, geom_core::UnitVec3::squared(dir)),
        reach,
        band(),
    )
    .expect("the ray reads its crossings");
    found.first().expect("the plane meets the carrier").along
}

/// **A plane that meets a carrier in the session box is not shown to miss
/// it, wherever the carrier stores its origin.**
///
/// - A plane carrier leant `√(2.5ε)` stands `0.2` of that lean from the
///   point, so it is met `0.2` along; levered at an origin stored straight
///   under the point, the lean is half of ε.
/// - A pin leant `0.5ε/r` stands `20ε` past its wall, so it is met `40r`
///   along; levered at the pin's radius the lean is half of ε.
///
/// *Breaks if* a tilt is levered at the stored origin's distance, or at
/// the cylinder's curvature arm.
#[test]
fn a_plane_that_meets_a_carrier_in_the_box_is_never_shown_to_miss_it() {
    let eps = band().zero();
    for slid in [0.0, 1.0, -1.0, 300.0] {
        let lean = (2.5 * eps).sqrt();
        let (sin, cos) = lean.sin_cos();
        // The carrier's plane passes through `(0.2, 0, 0)·`, leant about `y`.
        let along = Vec3::new(cos, 0.0, -sin);
        let floor = Surface::Plane {
            frame: frame_at(
                Point3::new(0.2, 0.0, 0.0) + along * (slid - 0.2) + Vec3::new(0.0, slid, 0.0),
                Vec3::new(sin, 0.0, cos),
                along,
            ),
        };
        let what = format!("a leant plane, its origin slid {slid}");
        assert!(
            !misses(&floor, Point3::origin(), Vec3::new(0.0, 0.0, 1.0), &what),
            "{what}"
        );
        let at = first_along(&floor, Point3::origin(), Vec3::new(1.0, 0.0, 0.0), 2.0);
        assert!((at - 0.2).abs() < 1e-9, "{what}: met {at} along");

        for r in [1e-3, 1e-2] {
            let (lean, off) = (0.5 * eps / r, 20.0 * eps);
            let (sin, cos) = lean.sin_cos();
            let from = Point3::new(r + off, 0.0, 0.0);
            let what = format!("a pin of radius {r}, its origin slid {slid}");
            assert!(
                !misses(&pin(r, slid), from, Vec3::new(cos, 0.0, sin), &what),
                "{what}"
            );
            let at = first_along(&pin(r, slid), from, Vec3::new(-sin, 0.0, cos), 2.0);
            assert!((at - 40.0 * r).abs() < 1e-3 * r, "{what}: met {at} along");
        }
    }
}

/// **A plane beside a carrier is shown to miss it once it stands past the
/// band, and nothing nearer is**: a plane, and a cylinder's wall, `k·ε`
/// off a parallel plane, each with its origin stored near and far along
/// itself, and the plane's own point beside it and a session box's side
/// away. A tilt of one spacing of an `f64` is charged over the box and
/// still leaves `20ε` past the band, at the least ε too.
///
/// *Breaks if* a tilt of rounding's size is levered so far that a
/// parallel plane is no longer shown to miss, or an undecided miss is.
#[test]
fn a_parallel_plane_is_shown_to_miss_only_past_the_band() {
    let eps = band().zero();
    let up = Vec3::new(0.0, 0.0, 1.0);
    let one_spacing = Vec3::new(f64::EPSILON, 0.0, 1.0);
    for (k, want) in [
        (0.0, false),
        (0.5, false),
        (5.0, false),
        (20.0, true),
        (1e4, true),
    ] {
        for slid in [0.0, 1.0, 300.0] {
            for normal in [up, up * -1.0, one_spacing] {
                for point in [Point3::origin(), Point3::new(0.0, 1e3, 0.0)] {
                    let what = format!("{k}ε off, slid {slid}, {normal:?} at {point:?}");
                    let plane = Surface::Plane {
                        frame: frame_at(
                            Point3::new(0.0, slid, k * eps),
                            up,
                            Vec3::new(1.0, 0.0, 0.0),
                        ),
                    };
                    assert_eq!(misses(&plane, point, normal, &what), want, "plane {what}");
                }
            }
            // A cylinder along `y` hangs under the plane, its wall `k·ε`
            // below it.
            let r = 0.5;
            let wall = Surface::Cylinder {
                frame: frame_at(
                    Point3::new(0.0, slid, 0.0),
                    Vec3::new(0.0, 1.0, 0.0),
                    Vec3::new(1.0, 0.0, 0.0),
                ),
                radius: geom::Radius::fixture(r, Tol::witness()),
            };
            for normal in [up, up * -1.0, Vec3::new(0.0, f64::EPSILON, 1.0)] {
                let what = format!("{k}ε off, slid {slid}, {normal:?}");
                let point = Point3::new(0.0, 0.0, r + k * eps);
                assert_eq!(misses(&wall, point, normal, &what), want, "wall {what}");
            }
        }
    }
}

/// **A grid of leant planes: a miss is shown only where the trace lies
/// outside the session box, and is shown wherever it lies far outside.**
/// Each plane stands `off` from the carrier at its point and leans by
/// `lean`, so the trace is `off/sin(lean)` from the point: inside the box
/// it is a trace (`false`), past three of the box's diagonals from the
/// point it is none (`true`). Between the two either answer is sound,
/// and the grid holds none. The longest in the box runs across it, from
/// `950` on one side to `950` on the other.
///
/// *Breaks if* the lean is levered at less than the box's far distance
/// from the point (its half side, or its corner's distance from the
/// origin), or read with a sign, or the cylinder's height over the plane
/// is read at its stored origin and not at its axis's foot.
#[test]
fn a_grid_of_leant_planes_is_shown_to_miss_only_past_the_box() {
    let eps = band().zero();
    let far = 3.0 * geom_core::tolerance::SESSION_BOX_DIAGONAL;
    let grid = [20.0 * eps, 1e3 * eps, 1e-3, 1.0]
        .into_iter()
        .flat_map(|off| [1e-2, 1.0, 50.0, 900.0, 1900.0, far, 1e2 * far].map(|met| (off, met)))
        .filter(|(off, met)| off / met <= 0.5);
    let mut told = [0_u32; 2];
    for (off, met) in grid {
        let lean = off / met;
        let want = met >= far;
        let (sin, cos) = (lean, (1.0 - lean * lean).sqrt());
        // The plane's point: the box's middle, or half the way back from it
        // where the trace would else be past the box.
        let back = if met == 1900.0 { -950.0 } else { 0.0 };
        for (slid, face) in [0.0, 1.0, -950.0, 950.0]
            .into_iter()
            .flat_map(|slid| [(slid, 1.0), (slid, -1.0)])
        {
            let what = format!("{off} off, met {met} along, slid {slid}, faced {face}");
            let floor = Surface::Plane {
                frame: frame_at(
                    Point3::new(slid, slid, 0.0),
                    Vec3::new(0.0, 0.0, 1.0),
                    Vec3::new(1.0, 0.0, 0.0),
                ),
            };
            let (at, normal) = (Point3::new(back, 0.0, off), Vec3::new(sin, 0.0, cos) * face);
            assert_eq!(misses(&floor, at, normal, &what), want, "plane {what}");
            told[usize::from(want)] += 1;
            for r in [1e-3, 0.5] {
                let (at, normal) = (
                    Point3::new(r + off, 0.0, back),
                    Vec3::new(cos, 0.0, sin) * face,
                );
                assert_eq!(
                    misses(&pin(r, slid), at, normal, &what),
                    want,
                    "pin of radius {r}, {what}"
                );
            }
        }
    }
    assert!(told.iter().all(|&n| n > 0), "both answers told: {told:?}");
}

/// **A plane grazing a far cylinder's wall is read by its gap, not by
/// what its radius rounds**: a cylinder about a line parallel to the
/// plane, its radius up to the longest the session-box door admits, its
/// wall `k·ε` past the plane, at `f64` and at `Interval`. A gap within ε
/// is never shown to be a miss, and one twice the escalation out always is.
/// The row asks nothing of a gap between ε and twice `Kε`: there the band's
/// answer is no miss up to `Kε`, and rounding at a far radius may move the
/// reading across that edge.
///
/// *Breaks if* the distance less the radius loses more than the headroom
/// at a far radius.
#[test]
fn a_plane_grazing_a_far_cylinder_is_read_by_its_gap() {
    let (eps, k) = (band().zero(), band().k());
    let most = geom_core::tolerance::stored_extent_bound(eps, k) / 2.0;
    for part in [1.0, 0.7, 0.3, 1e-2] {
        let r = most * part;
        for turn in 0..40 {
            let (sin, cos) = (0.1 + 0.157 * f64::from(turn)).sin_cos();
            let normal = Vec3::new(cos, sin, 0.0);
            for (gap, want) in [
                (-2.0 * k, false),
                (-k, false),
                (0.0, false),
                (0.9, false),
                (2.0 * k, true),
                (3.0 * k, true),
            ] {
                let axis = Point3::origin() + normal * (0.0 - (r + gap * eps));
                let wall = Surface::Cylinder {
                    frame: frame_at(axis, Vec3::new(0.0, 0.0, 1.0), Vec3::new(1.0, 0.0, 0.0)),
                    radius: geom::Radius::fixture(r, Tol::witness()),
                };
                let what = format!("radius {r}, turn {turn}, gap {gap}ε");
                assert_eq!(
                    misses(&wall, Point3::origin(), normal, &what),
                    want,
                    "{what}"
                );
            }
        }
    }
}
