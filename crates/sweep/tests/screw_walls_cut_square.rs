//! **A screw's walls cut square to the axis** (`topo::boolean`): a tap
//! through a plate, a die, a bar cut by it and a bar joined on a thread's
//! end. Each cut wall keeps its screw and what its edges state, and the
//! result is measured, meshed and finished with no general reading of one.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::PI;

use geom::surfaces::screw::general_routes_of;
use geom_brep::{CurveSelector, EdgeDescription, Structural};
use geom_core::{Point3, Vec3};
use profile::{ConstructedProfile, Open, SketchPlane, Start};
use sweep::{ExtrudeSide, Extrusion, ScrewSection, screw_sweep};
use topo::{AtRestBody, BooleanBody, BooleanError, BooleanResult};

use super::sections_swept_along_a_screw::{
    DEPTH, P, R, axis, m6, m6_climb, meshed_within, p2, tol,
};

/// Where a scene stands: its thread's axis runs along `w` from `o`.
pub(super) struct Pose {
    pub(super) o: Point3<f64>,
    pub(super) u: Vec3<f64>,
    pub(super) v: Vec3<f64>,
    pub(super) w: Vec3<f64>,
}

impl Pose {
    pub(super) fn upright() -> Self {
        Self {
            o: Point3::origin(),
            u: Vec3::new(1.0, 0.0, 0.0),
            v: Vec3::new(0.0, 1.0, 0.0),
            w: Vec3::new(0.0, 0.0, 1.0),
        }
    }

    /// An axis that is no coordinate axis, off the origin.
    pub(super) fn leaning() -> Self {
        Self {
            o: Point3::new(0.11, -0.07, 0.05),
            u: Vec3::new(2.0, 1.0, -2.0) / 3.0,
            v: Vec3::new(1.0, 2.0, 2.0) / 3.0,
            w: Vec3::new(2.0, -2.0, 1.0) / 3.0,
        }
    }

    /// The plane that holds the axis, its `y` along it from height `h`.
    pub(super) fn along(&self, h: f64) -> SketchPlane<f64> {
        sweep::test_support::sketch_from_axes(self.o + self.w * h, self.u, self.w, tol())
    }

    /// The plane square to the axis at height `h`.
    pub(super) fn square(&self, h: f64) -> SketchPlane<f64> {
        sweep::test_support::sketch_from_axes(self.o + self.w * h, self.u, self.v, tol())
    }

    /// The thread from `from` to `to`, its crest starting `slide` up it.
    pub(super) fn thread(
        &self,
        (slide, hand): (f64, f64),
        (from, to): (f64, f64),
    ) -> AtRestBody<f64> {
        let section = ScrewSection::Around {
            outline: &m6(slide),
            plane: self.along(from),
            axis: axis(0.0),
        };
        screw_sweep(section, P * hand, (to - from) / P, tol())
            .unwrap_or_else(|e| panic!("{e}"))
            .body
    }

    pub(super) fn lifted(&self, profile: ConstructedProfile<f64>, height: f64) -> AtRestBody<f64> {
        let along = Extrusion::Distance {
            depth: height,
            side: ExtrudeSide::Along,
        };
        sweep::extrude(&profile.validate(tol()).unwrap(), along, tol())
            .unwrap()
            .body
    }

    /// A square plate, ten millimetres wide.
    pub(super) fn plate(&self, (from, to): (f64, f64)) -> AtRestBody<f64> {
        let a = 5.0e-3;
        let outline = Open
            .at(p2(-a, -a))
            .line_to(p2(a, -a), tol())
            .unwrap()
            .line_to(p2(a, a), tol())
            .unwrap()
            .line_to(p2(-a, a), tol())
            .unwrap()
            .line_to(Start, tol())
            .unwrap();
        self.lifted(
            ConstructedProfile::new(self.square(from), vec![outline.into()]),
            to - from,
        )
    }

    pub(super) fn bar(&self, radius: f64, (from, to): (f64, f64)) -> AtRestBody<f64> {
        let round = profile::circle(p2(0.0, 0.0), radius, tol()).unwrap();
        self.lifted(
            ConstructedProfile::new(self.square(from), vec![round.loop_]),
            to - from,
        )
    }
}

/// The body that `op` makes, with no general reading of a screw's wall.
pub(super) fn made(
    what: &str,
    op: impl FnOnce() -> Result<BooleanResult<f64>, BooleanError>,
) -> BooleanBody<f64> {
    let (result, general) = general_routes_of(op);
    let result = result.unwrap_or_else(|e| panic!("{what}: {e}"));
    assert!(general.is_empty(), "{what}: {general:?}");
    match result {
        BooleanResult::Body(body) => body,
        BooleanResult::Empty => panic!("{what}: empty"),
    }
}

/// `made` holds `want`, by the enclosure of its volume and what a wall may
/// stray from its screw; four walls of it are the screw's; and what each of
/// their edges states names the walls that the edge lies on.
fn holds(what: &str, made: &BooleanBody<f64>, want: f64) {
    holds_walls(what, made, want, 4);
}

/// [`holds`], for a body of `count` walls of a screw.
pub(super) fn holds_walls(what: &str, made: &BooleanBody<f64>, want: f64, count: usize) {
    let body = &made.body;
    let (measured, general) = general_routes_of(|| {
        topo::validate_geometric(body, tol()).unwrap_or_else(|e| panic!("{what}: {e:?}"));
        let at = topo::test_support::pinned_resolution(tol());
        topo::mass_properties(body, tol(), at)
            .unwrap_or_else(|e| panic!("{what}: {e}"))
            .met()
            .expect("the resolution is met")
            .enclosure()
    });
    assert!(general.is_empty(), "{what}: {general:?}");
    let by = tol().eps() / 3.9 * measured.surface_area;
    assert!(
        measured.volume_lo - by <= want && want <= measured.volume_hi + by,
        "{what}: {measured:?} for {want:e}"
    );
    let walls = (body.faces())
        .filter(|&(f, _)| body.face_surface(f).unwrap().screw().is_some())
        .count();
    assert_eq!(walls, count, "{what}");
    states_its_walls(what, body);
}

/// Every edge of a screw's wall is a row or a column of a wall that it lies
/// on, by that wall's own slot.
fn states_its_walls(what: &str, body: &topo::Body<f64>) {
    for edge in body.edge_views() {
        let sides = topo::readback::edge_sides(body, edge.key()).unwrap();
        let faces = [sides.plus.face, sides.minus.face];
        let on: Vec<_> = (faces.iter())
            .filter(|&&f| body.face_surface(f).unwrap().screw().is_some())
            .map(|&f| body.get_face(f).unwrap().surface)
            .collect();
        if on.is_empty() {
            continue;
        }
        match edge.certified().unwrap().description() {
            EdgeDescription::Chart(row) => assert!(on.contains(&row.surface), "{what}"),
            EdgeDescription::Intersection {
                pair,
                selector: CurveSelector::Structural(Structural::SharedRow(_)),
            } => assert!(pair.keys().iter().all(|k| on.contains(k)), "{what}"),
            other => panic!("{what}: {other:?}"),
        }
    }
}

/// The census of the whole body, and its mesh.
fn stands(what: &str, made: &BooleanBody<f64>, want: f64) {
    stands_walls(what, made, want, 4);
}

/// [`stands`], for a body of `count` walls of a screw.
pub(super) fn stands_walls(what: &str, made: &BooleanBody<f64>, want: f64, count: usize) {
    holds_walls(what, made, want, count);
    let ((), general) = general_routes_of(|| {
        topo::validate_pseudomanifold(&made.body, made.contacts(), tol())
            .unwrap_or_else(|e| panic!("{what}: {e:?}"));
        meshed_within(what, &made.body, want, 0.05 * want.max(m6_climb()));
    });
    assert!(general.is_empty(), "{what}: {general:?}");
}

/// What a bar of `radius` and `height` holds.
pub(super) fn bar_volume(radius: f64, height: f64) -> f64 {
    PI * radius * radius * height
}

/// The plate `[0, thick]` less a tap that runs `past` it at each end, and
/// what is left of it.
fn tapped(
    pose: &Pose,
    start: (f64, f64),
    thick: f64,
    past: (f64, f64),
) -> (Result<BooleanResult<f64>, BooleanError>, f64) {
    let tap = pose.thread(start, (-past.0, thick + past.1));
    let left = 1.0e-4 * thick - thick / P * m6_climb();
    (topo::subtract(&pose.plate((0.0, thick)), &tap, tol()), left)
}

/// The four bodies, by `check`: a tap through a plate, a ring less a tap, a
/// bar less that die, and a bar joined on each end of a thread.
fn every_body(
    what: &str,
    pose: &Pose,
    start: (f64, f64),
    turns: f64,
    check: fn(&str, &BooleanBody<f64>, f64),
) {
    let (len, over, room) = (turns * P, 0.6 * P, 0.3 * P);
    let mut left = 0.0;
    let plate = made(what, || {
        let (cut, volume) = tapped(pose, start, len, (over, over));
        left = volume;
        cut
    });
    check(&format!("{what}: tap"), &plate, left);

    let tap = pose.thread(start, (-over, len + over));
    let ring = pose.bar(4.0e-3, (-room, len + room));
    let die = made(what, || topo::subtract(&ring, &tap, tol()));
    let high = len + 2.0 * room;
    let want = bar_volume(4.0e-3, high) - high / P * m6_climb();
    check(&format!("{what}: die"), &die, want);

    let blank = pose.bar(3.3e-3, (0.0, len));
    let cut = made(what, || topo::subtract(&blank, &die.body, tol()));
    check(&format!("{what}: bar less die"), &cut, turns * m6_climb());

    let thread = pose.thread(start, (0.0, len));
    let (foot, head) = (2.0e-3, 1.0e-3);
    let (wide, thin) = (R + 0.5e-3, R - DEPTH - 0.5e-3);
    let footed = made(what, || {
        topo::union(&pose.bar(wide, (-foot, 0.0)), &thread, tol())
    });
    let both = made(what, || {
        topo::union(&footed.body, &pose.bar(thin, (len, len + head)), tol())
    });
    let want = turns * m6_climb() + bar_volume(wide, foot) + bar_volume(thin, head);
    check(&format!("{what}: joined"), &both, want);
}

/// *Red where* a wall that a plane cuts loses its screw or what its edges
/// state, or is read along its turns; or a chord, a rim or a strut lands
/// off the wall.
#[test]
fn a_tap_a_die_a_bar_and_a_join_keep_their_screw() {
    every_body("right", &Pose::upright(), (0.1 * P, 1.0), 1.0, stands);
    every_body("left", &Pose::leaning(), (0.7 * P, -1.0), 2.0, stands);
}

/// The start angle is where the thread's section stands along the axis: at
/// 24 of them about the turn a thread of twenty turns is cut and holds what
/// it should. A wall's edge that runs beside a tool's own planes for a
/// whole turn, met at some angles and not at others, is what this is for.
fn starts_at(angles: core::ops::Range<u8>) {
    for k in angles {
        let (pose, hand) = if k % 2 == 0 {
            (Pose::upright(), 1.0)
        } else {
            (Pose::leaning(), -1.0)
        };
        let slide = P * f64::from(k) / 24.0;
        every_body(&format!("{k} of 24"), &pose, (slide, hand), 20.0, holds);
    }
}

#[test]
fn twenty_turns_are_cut_at_any_angle_of_the_first_quarter() {
    starts_at(0..6);
}

#[test]
fn twenty_turns_are_cut_at_any_angle_of_the_second_quarter() {
    starts_at(6..12);
}

#[test]
fn twenty_turns_are_cut_at_any_angle_of_the_third_quarter() {
    starts_at(12..18);
}

#[test]
fn twenty_turns_are_cut_at_any_angle_of_the_last_quarter() {
    starts_at(18..24);
}

/// A plane may cut a wall anywhere along it: at the thread's own flat end,
/// where the two planes are one, on a whole turn from it, a hair past
/// either, through the crest's start, and so near the next plane that no
/// turn fits between them. The tool may stop inside the plate.
#[test]
fn a_plane_cuts_a_wall_at_any_height() {
    // Past the band's far edge, in climbs.
    let hair = 20.0 * tol().eps() / P;
    let rows = [
        ("both ends flush", 1.0, (0.0, 0.0)),
        ("one end flush", 1.0, (0.0, 0.6)),
        ("whole turns", 1.0, (1.0, 2.0)),
        ("a hair past the end", 1.0, (hair, 0.6)),
        ("a hair past a turn", 1.0, (1.0 + hair, 0.6)),
        ("a hair before a turn", 1.0, (1.0 - hair, 0.6)),
        ("through the crest's start", 1.0, (0.9, 0.6)),
        ("a third of a turn", 0.3, (0.6, 0.6)),
        ("a thin plate", 0.05, (0.6, 0.6)),
    ];
    for (what, turns, (below, above)) in rows {
        let mut left = 0.0;
        let plate = made(what, || {
            let past = (below * P, above * P);
            let (cut, volume) = tapped(&Pose::upright(), (0.1 * P, 1.0), turns * P, past);
            left = volume;
            cut
        });
        stands(what, &plate, left);
    }
    // A tap that stops inside the plate, whose flat end is the hole's.
    let tap = Pose::upright().thread((0.1 * P, 1.0), (0.4 * P, 1.5 * P));
    let block = Pose::upright().plate((0.0, P));
    let blind = made("blind", || topo::subtract(&block, &tap, tol()));
    stands("blind", &blind, 1.0e-4 * P - 0.6 * m6_climb());
}

/// What is left, what is shared and what is joined agree, either operand
/// first.
#[test]
fn either_operand_comes_first() {
    let pose = Pose::upright();
    let tap = pose.thread((0.1 * P, 1.0), (-0.6 * P, 1.6 * P));
    let plate = pose.plate((0.0, P));
    let (shared, all) = (m6_climb(), 1.0e-4 * P + 1.2 * m6_climb());
    for (what, first, second) in [("plate", &plate, &tap), ("tap", &tap, &plate)] {
        let both = made(what, || topo::intersect(first, second, tol()));
        stands(&format!("{what} first, shared"), &both, shared);
        let one = made(what, || topo::union(first, second, tol()));
        let measured = topo::test_support::pinned_resolution(tol());
        let got = topo::mass_properties(&one.body, tol(), measured).unwrap();
        assert!(
            (got.enclosure.volume - all).abs() <= 1e-9 * all,
            "{what} first, joined: {:?}",
            got.enclosure
        );
    }
}

/// **A face beside the thread whose plane goes through it is no crossing**:
/// a step in the plate, along the ray from the axis, whose top edge is in a
/// plane that meets every wall in a row.
#[test]
fn a_step_beside_the_thread_is_not_met() {
    let (pose, thick) = (Pose::upright(), 3.0 * P);
    let (a, near, far) = (5.0e-3, 3.2e-3, 9.0e-3);
    let mut outline = Open.at(p2(-a, -a)).line_to(p2(near, -a), tol()).unwrap();
    for (x, y) in [(near, 0.0), (far, 0.0), (far, a), (-a, a)] {
        outline = outline.line_to(p2(x, y), tol()).unwrap();
    }
    let outline = outline.line_to(Start, tol()).unwrap();
    let plate = pose.lifted(
        ConstructedProfile::new(pose.square(0.0), vec![outline.into()]),
        thick,
    );
    let tap = pose.thread((0.1 * P, 1.0), (-0.6 * P, thick + 0.6 * P));
    let cut = made("step", || topo::subtract(&plate, &tap, tol()));
    let area = (near + a) * a + (far + a) * a;
    stands("step", &cut, area * thick - 3.0 * m6_climb());
}

/// A block a little past the thread's end takes nothing from it, and nothing
/// of a wall is read for that.
#[test]
fn a_block_just_past_the_end_takes_nothing() {
    let pose = Pose::leaning();
    let thread = pose.thread((0.1 * P, 1.0), (0.0, 1.4 * P));
    let block = pose.plate((1.4 * P + 1.4e-5, 3.0 * P));
    let left = made("clear", || topo::subtract(&thread, &block, tol()));
    stands("clear", &left, 1.4 * m6_climb());
}

/// What a square cut does not serve is refused by name before a wall is
/// read along its turns: a plane that leans, a bore or a shank as wide as its
/// crest or its root, and a plane in the band of the thread's own end.
#[test]
fn what_is_not_cut_square_is_refused() {
    const WIDER: &str = "a little wider or thinner than the thread is at its crest and at its root";
    let pose = Pose::upright();
    let thread = pose.thread((0.1 * P, 1.0), (0.0, 2.0 * P));
    let leaning = Pose {
        w: Vec3::new(0.0, -0.1, 1.0).normalize(),
        v: Vec3::new(0.0, 1.0, 0.1).normalize(),
        ..Pose::upright()
    };
    let crosses = [
        (
            "a plane that leans",
            leaning.plate((0.5 * P, 1.5 * P)),
            "are square to",
        ),
        (
            "a bore at the root",
            pose.bar(R - DEPTH, (-P, 3.0 * P)),
            WIDER,
        ),
        ("a bore at the crest", pose.bar(R, (-P, 3.0 * P)), WIDER),
        (
            "a shank at the crest",
            pose.bar(R, (2.0 * P, 3.0 * P)),
            WIDER,
        ),
    ];
    for (what, tool, says) in crosses {
        let (refused, general) = general_routes_of(|| topo::subtract(&thread, &tool, tol()));
        assert!(general.is_empty(), "{what}: {general:?}");
        let why = refused.expect_err(what);
        assert!(
            matches!(
                why,
                BooleanError::CurvedPairUnsupported {
                    site: topo::PairRefusalSite::ScrewStand,
                    ..
                }
            ),
            "{what}: {why:?}"
        );
        assert!(why.to_string().contains(says), "{what}: {why}");
    }
    let near = pose.plate((3.0 * tol().eps(), P));
    let why = topo::subtract(&near, &thread, tol()).expect_err("a plane in band of the end");
    assert!(
        matches!(
            why,
            BooleanError::Escalated {
                decision: topo::BooleanDecision::ScrewStand,
                ..
            }
        ),
        "{why:?}"
    );
}

/// **How a wall stands to a plane, a bar and a point, from its flat
/// section**: a square plane meets it in the row at its height, which lies
/// in the plane; what the wall's radii keep it from is clear of it; and a
/// point near the wall is near it at the rows of its own height.
#[test]
fn a_wall_stands_to_a_surface_as_its_section_says() {
    use geom::{Frame, Surface};
    use geom_brep::screw_stand::{
        Heights, ScrewStand, column_on, column_stretches, screw_parts, screw_rows_near, screw_stand,
    };
    let eps = tol().eps();
    let band = geom_core::Band::new(eps, 10.0 * eps).unwrap();
    let pose = Pose::leaning();
    let high = 3.0 * P;
    let body = pose.thread((0.1 * P, -1.0), (0.0, high));
    let plane = |h: f64, along: Vec3<f64>, across: Vec3<f64>| Surface::Plane {
        frame: Frame::new(pose.o + pose.w * h, along, across),
    };
    let bar = |radius: f64, off: f64| Surface::Cylinder {
        frame: Frame::new(pose.o + pose.u * off, pose.w, pose.v),
        radius: geom::Radius::fixture(radius, tol()),
    };
    let walls: Vec<_> = (body.faces())
        .map(|(f, _)| body.face_surface(f).unwrap())
        .filter(|s| s.screw().is_some())
        .collect();
    assert_eq!(walls.len(), 4);
    let (mut met, mut along, mut ended, mut clear_of) = (0, 0, 0, 0);
    for wall in walls {
        let fit = wall.spline_chart().unwrap();
        let end = fit.knot_values_v().domain().1;
        let stand = |other: &Surface<f64>| screw_stand(wall, other, band).expect("a screw's wall");
        for up in [1.0, -1.0] {
            for turns in [0.0, 0.37, 1.0, 2.0 + 30.0 * eps / P, 3.0] {
                let square = plane(turns * P, pose.w * up, pose.u);
                let Ok(ScrewStand::Row { v, end: side }) = stand(&square) else {
                    panic!("{turns}: {:?}", stand(&square))
                };
                assert_eq!(side.is_some(), turns == 0.0 || turns == 3.0, "{turns}");
                for u in [0.0, 0.3, 1.0] {
                    let p = fit.eval(u, v);
                    let off = (p - pose.o).dot(pose.w) - turns * P;
                    assert!(off.abs() <= eps / 100.0, "{turns}: {off:e}");
                    for by in [0.0, 9.0 * eps, -9.0 * eps] {
                        let (lo, hi) = screw_rows_near(wall, p + pose.w * by, band).unwrap();
                        assert!(lo <= v && v <= hi, "{turns}: {v} in {lo}, {hi}");
                        assert!(hi - lo <= 1e-3 * end, "{turns}: {lo}, {hi}");
                    }
                }
            }
            for h in [-20.0 * eps, high + 20.0 * eps] {
                let past = plane(h, pose.w * up, pose.u);
                assert!(matches!(stand(&past), Ok(ScrewStand::Clear)), "{h:e}");
            }
            let near = plane(5.0 * eps, pose.w * up, pose.u);
            assert!(stand(&near).is_err());
        }
        let beside = |off: f64| Surface::Plane {
            frame: Frame::new(pose.o + pose.u * off, pose.u, pose.w),
        };
        let lean = plane(P, (pose.w + pose.u * 0.01).normalize(), pose.v);
        for clear in [
            beside(R + 1e-5),
            bar(R + 1e-5, 0.0),
            bar(R - DEPTH - 1e-5, 0.0),
            bar(1e-3, R + 1e-3 + 1e-5),
        ] {
            assert!(matches!(stand(&clear), Ok(ScrewStand::Clear)), "{clear:?}");
        }
        // A column stands at the radius, to a rounding of the fit's.
        for deep in [0.1, 0.5, 0.9] {
            let radius = R - deep * DEPTH;
            let columns = match stand(&bar(radius, 0.0)) {
                Ok(ScrewStand::Columns(columns)) => columns,
                Ok(ScrewStand::Clear) => continue,
                other => panic!("{deep}: {other:?}"),
            };
            for column in columns {
                for v in [0.0, 0.3 * end, end] {
                    let p = fit.eval(column.u, v) - pose.o;
                    let off = (p - pose.w * p.dot(pose.w)).norm() - radius;
                    assert!(off.abs() <= eps / 2.0, "{deep}: {off:e}");
                }
                let on = |radius: f64| column_on(wall, column.u, &bar(radius, 0.0), band);
                assert_eq!(on(radius), Some(true));
                assert_eq!(on(radius + 3.0 * eps), None);
                assert_eq!(on(radius + 20.0 * eps), Some(false));
                // A ruling of the bar is met once a turn, and a stretch
                // about each meeting is all that is read.
                let ruling = geom::Curve3::line(
                    pose.o + pose.u * radius,
                    geom_core::UnitVec3::squared(pose.w),
                );
                let from = (pose.o - Point3::origin()).dot(pose.w);
                let heights = (from, from + high);
                let read = column_stretches(wall, column.u, (&ruling, (0.0, high)), heights, band)
                    .expect("read");
                assert!((3..=4).contains(&read.len()), "{read:?}");
                let ruled = |v: f64| (fit.eval(column.u, v) - pose.o).dot(pose.v);
                let mut meetings = 0;
                for k in 0..3000 {
                    let v = |k: u32| end * f64::from(k) / 3000.0;
                    let near = (fit.eval(column.u, v(k)) - pose.o).dot(pose.u) > 0.0;
                    if near && (ruled(v(k)) < 0.0) != (ruled(v(k + 1)) < 0.0) {
                        meetings += 1;
                        assert!(read.iter().any(|&(a, b)| a <= v(k) && v(k + 1) <= b));
                    }
                }
                assert_eq!(meetings, 3);
                met += 1;
            }
        }
        let parts = |by: f64| {
            screw_parts(wall, (0.0, high), (high + by, high + P), band).expect("a screw's wall")
        };
        assert_eq!(parts(0.0), Ok(Heights::Touch));
        assert_eq!(parts(20.0 * eps), Ok(Heights::Apart));
        assert_eq!(parts(-20.0 * eps), Ok(Heights::Shared));
        assert!(parts(5.0 * eps).is_err());
        for flush in [R, R - DEPTH] {
            match stand(&bar(flush, 0.0)) {
                Ok(ScrewStand::Along) => along += 1,
                Ok(ScrewStand::Columns(columns)) => {
                    assert!(columns.iter().all(|c| c.end.is_some()), "{flush}");
                    ended += columns.len();
                }
                Ok(ScrewStand::Clear) => clear_of += 1,
                other => panic!("{flush}: {other:?}"),
            }
        }
        // Whether these meet the one wall or not, its radii do not say.
        for open in [lean, beside(1e-3), bar(1e-3, R)] {
            assert!(matches!(stand(&open), Ok(ScrewStand::Crosses)), "{open:?}");
        }
    }
    // Each flank once at each radius, and it ends at the crest's and at the
    // root's; the crest and the root each run along their own, clear of the
    // other's.
    assert_eq!((met, along, ended, clear_of), (6, 2, 4, 2));
}
