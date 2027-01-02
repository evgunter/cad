//! **A screw's walls cut square to the axis** (`topo::boolean`): a tap
//! through a plate, a die, a bar cut by it and a bar joined on a thread's
//! end. Each cut wall keeps its screw and what its edges state, and the
//! result is measured, meshed and finished with no general reading of one.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::PI;

use geom::surfaces::screw::general_routes_of;
use geom_brep::{CurveSelector, EdgeDescription, Structural};
use geom_core::{Point3, Vec3};
use profile::{ConstructedProfile, SketchPlane, Start, start};
use sweep::{ExtrudeSide, Extrusion, ScrewSection, screw_sweep};
use topo::{AtRestBody, BooleanBody, BooleanError, BooleanResult};

use super::sections_swept_along_a_screw::{
    DEPTH, P, R, axis, m6, m6_climb, meshed_within, none_but_a_ray, outline, p2, tol,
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
        screw_sweep(
            section,
            P * hand,
            sweep::ScrewExtent::Turns((to - from) / P),
            tol(),
        )
        .unwrap_or_else(|e| panic!("{e}"))
        .body
    }

    /// A wire of radius `wire` about the axis, its middle `about` from it.
    pub(super) fn coil(
        &self,
        (about, wire): (f64, f64),
        climb: f64,
        turns: f64,
    ) -> AtRestBody<f64> {
        let ring = profile::circle(p2(about, 0.0), wire, tol()).unwrap();
        let section = ConstructedProfile::new(self.along(0.0), vec![ring.loop_])
            .validate(tol())
            .unwrap();
        let section = ScrewSection::Beside {
            profile: &section,
            axis: axis(0.0),
        };
        screw_sweep(section, climb, sweep::ScrewExtent::Turns(turns), tol())
            .unwrap()
            .body
    }

    pub(super) fn lifted(&self, profile: ConstructedProfile<f64>, height: f64) -> AtRestBody<f64> {
        let along = Extrusion::straight(height, ExtrudeSide::Along);
        sweep::extrude(&profile.validate(tol()).unwrap(), along, tol())
            .unwrap()
            .body
    }

    /// A square plate, ten millimetres wide.
    pub(super) fn plate(&self, (from, to): (f64, f64)) -> AtRestBody<f64> {
        let a = 5.0e-3;
        let outline = start(p2(-a, -a))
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
    made_reading(none_but_a_ray, what, op)
}

/// [`made`], of a body with windows in its walls.
pub(super) fn made_holed(
    what: &str,
    op: impl FnOnce() -> Result<BooleanResult<f64>, BooleanError>,
) -> BooleanBody<f64> {
    made_reading(none_but_a_ray_or_a_ring, what, op)
}

/// Whether these general readings of a screw's wall are ones to expect.
type Reads = fn(&[&str]) -> bool;

/// [`none_but_a_ray`], and the two readings of a wall's holes, which have no
/// other way
/// (`work/finethread/a-window-in-a-screws-wall-is-placed-by-the-walls-cells.md`).
fn none_but_a_ray_or_a_ring(general: &[&str]) -> bool {
    general.iter().all(|stage| {
        none_but_a_ray(&[stage])
            || [
                "the place of a ring in its face",
                "the region of a face with a ring",
            ]
            .contains(stage)
    })
}

fn made_reading(
    reads: Reads,
    what: &str,
    op: impl FnOnce() -> Result<BooleanResult<f64>, BooleanError>,
) -> BooleanBody<f64> {
    let (result, general) = general_routes_of(op);
    let result = result.unwrap_or_else(|e| panic!("{what}: {e}"));
    assert!(reads(&general), "{what}: {general:?}");
    match result {
        BooleanResult::Body(body) => body,
        BooleanResult::Empty => panic!("{what}: empty"),
    }
}

/// [`holds_walls`] of a body with one M6 thread or its hole, whose section
/// has four sides.
fn holds(what: &str, made: &BooleanBody<f64>, want: f64) {
    holds_walls(what, made, want, 4);
}

/// `made` holds `want`, by the enclosure of its volume and what a wall may
/// stray from its screw; `screws` walls of it are screws'; and what each of
/// their edges states names the walls that the edge lies on.
pub(super) fn holds_walls(what: &str, made: &BooleanBody<f64>, want: f64, screws: usize) {
    holds_reading(none_but_a_ray, what, made, want, screws);
}

fn holds_reading(reads: Reads, what: &str, made: &BooleanBody<f64>, want: f64, screws: usize) {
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
    assert!(reads(&general), "{what}: {general:?}");
    let by = tol().eps() / 3.9 * measured.surface_area;
    let (lo, hi) = measured.volume.expect("a volume").pair();
    assert!(
        lo - by <= want && want <= hi + by,
        "{what}: {measured:?} for {want:e}"
    );
    let walls = (body.faces())
        .filter(|&(f, _)| body.face_surface(f).unwrap().screw().is_some())
        .count();
    assert_eq!(walls, screws, "{what}");
    states_its_walls(what, body);
}

/// Every edge of a screw's wall is a row or a column of a wall that it lies
/// on, by that wall's own slot. A rim that comes to an end of its row or its
/// column ends at that line's own end, and not a rounding off it.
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
        let curve = edge.certified().unwrap();
        match curve.description() {
            EdgeDescription::Chart(row) => {
                assert!(on.contains(&row.surface), "{what}");
                if let ([_], geom::Curve3::Nurbs(whole)) = (&on[..], curve.carrier()) {
                    let ((a, b), (start, stop)) = (curve.params(), whole.domain());
                    for (t, end) in [(a.min(b), start), (a.max(b), stop)] {
                        let off = (whole.eval(t) - whole.eval(end)).norm();
                        assert!(t == end || off > tol().eps(), "{what}: {off:e}");
                    }
                }
            }
            EdgeDescription::Intersection {
                pair,
                selector: CurveSelector::Structural(Structural::SharedRow(_)),
            } => assert!(pair.keys().iter().all(|k| on.contains(k)), "{what}"),
            other => panic!("{what}: {other:?}"),
        }
    }
}

/// What [`holds`] asks, the body's mesh, and the census of the whole of it.
///
/// The census is left out at a tolerance of about a micron, where it does
/// not tell the walls of a thread apart that nothing has cut.
fn stands(what: &str, made: &BooleanBody<f64>, want: f64) {
    stands_walls(what, made, want, 4);
}

/// [`stands`], for a body of `count` walls of a screw.
pub(super) fn stands_walls(what: &str, made: &BooleanBody<f64>, want: f64, count: usize) {
    stands_meshed(what, made, want, count, 0.05);
}

/// [`stands_walls`], for a body with windows in its walls.
pub(super) fn stands_holed(what: &str, made: &BooleanBody<f64>, want: f64, count: usize) {
    stands_reading(none_but_a_ray_or_a_ring, what, made, want, (count, 0.05));
}

/// [`stands_walls`], for a body whose mesh strays from it by more: `by` of
/// what it holds.
pub(super) fn stands_meshed(what: &str, made: &BooleanBody<f64>, want: f64, count: usize, by: f64) {
    stands_reading(none_but_a_ray, what, made, want, (count, by));
}

fn stands_reading(
    reads: Reads,
    what: &str,
    made: &BooleanBody<f64>,
    want: f64,
    (count, by): (usize, f64),
) {
    holds_reading(reads, what, made, want, count);
    let ((), general) = general_routes_of(|| {
        if tol().eps() < 1.0e-7 {
            topo::validate_pseudomanifold(&made.body, made.contacts(), tol())
                .unwrap_or_else(|e| panic!("{what}: {e:?}"));
        }
        meshed_within(what, &made.body, want, by * want.max(m6_climb()));
    });
    assert!(reads(&general), "{what}: {general:?}");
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
/// The census is not asked: it gives up on a thread of so many turns that
/// nothing has cut.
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

/// The fewest turns of a thread that hold a volume. A face whose area is in
/// the band has no share of one to read, so at a coarse tolerance a thin
/// slice of a thread is refused for its size.
fn thinnest() -> f64 {
    0.04_f64.max(8.0e5 * tol().eps())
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
        ("a thin plate", thinnest(), (0.6, 0.6)),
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

/// **Heights are written as round parts of a turn**, and there a wall's chart
/// has its knots, where one piece of an edge along the thread ends and the
/// next begins. A thread is cut once, and a tapped plate and a die are cut
/// again, at knots and a little past them.
#[test]
fn a_wall_is_cut_at_a_round_part_of_a_turn() {
    let off = Pose {
        o: Point3::new(0.31, -0.22, 0.7),
        ..Pose::upright()
    };
    let (turns, eps) = (2.0, tol().eps());
    for (what, pose, hand, first) in [
        ("upright", Pose::upright(), 1.0, 0),
        ("leaning", Pose::leaning(), -1.0, 1),
        ("off the origin", off, 1.0, 2),
    ] {
        let start = (0.1 * P, hand);
        let thread = pose.thread(start, (0.0, turns * P));
        let (cut, left) = tapped(&pose, start, turns * P, (P, 0.5 * P));
        let plate = made(what, || cut);
        let ring = pose.bar(4.0e-3, (0.0, turns * P));
        let tap = pose.thread(start, (-P, (turns + 0.5) * P));
        let die = made(what, || topo::subtract(&ring, &tap, tol()));
        let all_of_die = bar_volume(4.0e-3, turns * P) - turns * m6_climb();
        // A knot stands at every twenty-fourth of a turn.
        let knots = [1, 6, 8, 12, 24, 30, 36].into_iter().enumerate();
        for (at, knot) in knots.filter(|&(_, k)| f64::from(k) / 24.0 >= thinnest()) {
            let past = [0.0, 1.0, 10.0, 100.0][(at + first) % 4];
            for hair in [0.0, past * eps] {
                let h = f64::from(knot) / 24.0 * P + hair;
                let slab = pose.plate((h, (turns + 1.0) * P));
                for (which, body, whole) in [
                    ("thread", &thread, turns * m6_climb()),
                    ("plate", &plate.body, left),
                    ("die", &die.body, all_of_die),
                ] {
                    let what = format!("{what}: {which} at {knot} of 24 and {hair:e}");
                    let kept = made(&what, || topo::subtract(body, &slab, tol()));
                    holds(&what, &kept, whole * h / (turns * P));
                }
            }
        }
    }
}

/// **A thread cut at a whole or a half millimetre is sound whole**: a knot of
/// its walls stands there, and what is left is meshed and its census taken.
#[test]
fn a_thread_cut_at_a_whole_or_half_turn_is_meshed() {
    for (what, pose) in [("upright", Pose::upright()), ("leaning", Pose::leaning())] {
        let thread = pose.thread((0.0, 1.0), (0.0, 4.0 * P));
        for turns in [1.0, 2.0, 3.0, 3.5] {
            let what = format!("{what} at {turns}");
            let slab = pose.plate((turns * P, 5.0 * P));
            let kept = made(&what, || topo::subtract(&thread, &slab, tol()));
            stands(&what, &kept, turns * m6_climb());
        }
    }
}

/// **A section of two sides**: a coil of round wire, each of whose walls
/// holds both ends of the other's rims.
#[test]
fn a_coil_of_round_wire_is_cut() {
    let (wire, about, climb) = (0.5e-3, 5.0e-3, 2.0 * P);
    for (what, pose, hand, turns) in [
        ("upright", Pose::upright(), 1.0, 1.0),
        ("leaning", Pose::leaning(), -1.0, 0.6),
        ("leaning on", Pose::leaning(), 1.0, 2.0),
    ] {
        let coil = pose.coil((about, wire), hand * climb, turns);
        // The wire's area, carried round by its middle.
        let turn = PI * wire * wire * 2.0 * PI * about;
        for part in [0.31, 0.5, 0.77] {
            let h = part * turns * climb;
            let what = format!("{what} at {part}");
            let slab = pose.bar(7.0e-3, (h, 10.0 * P));
            let kept = made(&what, || topo::subtract(&coil, &slab, tol()));
            holds_walls(&what, &kept, turn * part * turns, 2);
        }
    }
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
    let mut outline = start(p2(-a, -a)).line_to(p2(near, -a), tol()).unwrap();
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
    use topo::ScrewMeets::{Along, Corner, Crosses};
    // The walls at the crest or the root run along such a bar, and those
    // beside them have a corner on it: the first that is read is named.
    const WIDER: &str = "wider or thinner than it is by a hundredth of its radius";
    let eps = tol().eps();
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
            &[Crosses][..],
            "are square to",
        ),
        (
            "a bore at the root",
            pose.bar(R - DEPTH, (-P, 3.0 * P)),
            &[Along, Corner],
            WIDER,
        ),
        (
            "a bore at the crest",
            pose.bar(R, (-P, 3.0 * P)),
            &[Along, Corner],
            WIDER,
        ),
        (
            "a shank at the crest",
            pose.bar(R, (2.0 * P, 3.0 * P)),
            &[Along, Corner],
            WIDER,
        ),
    ];
    for (what, tool, meets, says) in crosses {
        let (refused, general) = general_routes_of(|| topo::subtract(&thread, &tool, tol()));
        assert!(none_but_a_ray(&general), "{what}: {general:?}");
        let why = refused.expect_err(what);
        // At a tolerance of about a micron a fit is off its section by more
        // than one of them, so whether a wall keeps off a bar at its own
        // radius is itself in the band, and that is what is said.
        if eps >= 1.0e-7
            && let BooleanError::Escalated(asked) = &why
        {
            assert!(
                matches!(asked.decision(), topo::BooleanDecision::ScrewStand),
                "{what}: {why:?}"
            );
            assert!(!meets.contains(&Crosses), "{what}: {why:?}");
            continue;
        }
        assert!(
            matches!(
                &why,
                BooleanError::CurvedPairUnsupported {
                    site: topo::PairRefusalSite::ScrewStand(met),
                    ..
                } if meets.contains(met)
            ),
            "{what}: {why:?}"
        );
        assert!(why.to_string().contains(says), "{what}: {why}");
    }
    let near = pose.plate((3.0 * eps, P));
    let why = topo::subtract(&near, &thread, tol()).expect_err("a plane in band of the end");
    assert!(
        matches!(
            why,
            BooleanError::Escalated(asked)
                if matches!(asked.decision(), topo::BooleanDecision::ScrewStand)
        ),
        "{why:?}"
    );
}

/// **A bar as wide as a bend of the section is refused for that corner**, by
/// name and whichever operand comes first: no wall of this thread runs along
/// a bar, so nothing else of it can be named. A bar a thousandth of a
/// millimetre wider cuts it.
///
/// *Red where* a wall that comes to the cylinder at the end of its chart goes
/// on to the reduction, which refuses it by another name.
#[test]
fn a_bar_as_wide_as_a_bend_of_the_section_is_refused_for_the_corner() {
    let bend = 2.75e-3;
    let across = outline(
        &[
            (3.0, 0.0),
            (2.95, 0.15),
            (2.75, 0.3),
            (2.4, 0.45),
            (2.5, 0.7),
            (3.0, 1.0),
        ]
        .map(|(r, h)| (r * 1.0e-3, (0.1 + h) * P)),
    );
    for pose in [Pose::upright(), Pose::leaning()] {
        let section = ScrewSection::Around {
            outline: &across,
            plane: pose.along(0.0),
            axis: axis(0.0),
        };
        let thread = screw_sweep(section, P, sweep::ScrewExtent::Turns(1.6), tol())
            .unwrap()
            .body;
        let bar = pose.bar(bend, (-P, 2.6 * P));
        for (what, one, other) in [
            ("thread first", &thread, &bar),
            ("bar first", &bar, &thread),
        ] {
            let (cut, _) = general_routes_of(|| topo::intersect(one, other, tol()));
            let why = cut.expect_err(what);
            assert!(
                matches!(
                    why,
                    BooleanError::CurvedPairUnsupported {
                        site: topo::PairRefusalSite::ScrewStand(topo::ScrewMeets::Corner),
                        ..
                    }
                ),
                "{what}: {why:?}"
            );
        }
        let wider = pose.bar(bend + 1.0e-6, (-P, 2.6 * P));
        if tol().eps() < 1.0e-7 {
            made("wider", || topo::intersect(&thread, &wider, tol()));
        }
    }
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
    // Each of the last three below crosses one of the walls, and shows it.
    let mut crossed = [false; 3];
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
                        let (lo, hi) = screw_rows_near(wall, (p + pose.w * by, 0.0), band).unwrap();
                        assert!(lo <= v && v <= hi, "{turns}: {v} in {lo}, {hi}");
                        assert!(hi - lo <= 80.0 * eps / high * end, "{turns}: {lo}, {hi}");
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
        let gap = 1e-5_f64.max(30.0 * eps);
        for clear in [
            beside(R + gap),
            bar(R + gap, 0.0),
            bar(R - DEPTH - gap, 0.0),
            bar(1e-3, R + 1e-3 + gap),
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
                    geom_core::UnitVec3::along(pose.w),
                );
                let heights = (0.0, high);
                let read = column_stretches(wall, column.u, (&ruling, (0.0, high)), heights, band);
                met += 1;
                // At a tolerance of about a micron the band's reach is not
                // short beside a turn, and the column is read whole.
                assert_eq!(read.is_none(), eps >= 1.0e-7);
                let Some(read) = read else { continue };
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
                // The fit alone is off by more than such a tolerance.
                Err(_) if eps >= 1.0e-7 => {}
                other => panic!("{flush}: {other:?}"),
            }
        }
        // Whether these meet the one wall or not, its radii do not say.
        for (open, met) in [lean, beside(1e-3), bar(1e-3, R)].iter().zip(&mut crossed) {
            match stand(open) {
                Ok(ScrewStand::Crosses) => *met = true,
                Ok(ScrewStand::Untold) => {}
                other => panic!("{open:?}: {other:?}"),
            }
        }
    }
    assert_eq!(crossed, [true; 3]);
    // Each flank once at each radius, and it ends at the crest's and at the
    // root's; the crest and the root each run along their own, clear of the
    // other's.
    assert_eq!(met, 6);
    if eps < 1.0e-7 {
        assert_eq!((met, along, ended, clear_of), (6, 2, 4, 2));
    }

    // A bar that leans well over, inside the root's radius less what the two
    // axes stand apart. The root's wall is nearer to the bar's axis than to
    // its own, by the cosine between them, and runs into it.
    let (lean, high) = (0.9_f64, P);
    let turn = pose.thread((0.1 * P, -1.0), (0.0, high));
    let along = pose.w * lean.cos() + pose.u * lean.sin();
    let radius = R - DEPTH - 0.5 * high * lean.sin() - 1e-5;
    let leaning = Surface::Cylinder {
        frame: Frame::new(pose.o + pose.w * (0.5 * high), along, pose.v),
        radius: geom::Radius::fixture(radius, tol()),
    };
    let meets = (turn.faces())
        .map(|(f, _)| turn.face_surface(f).unwrap())
        .filter(|s| s.screw().is_some())
        .filter(|wall| match screw_stand(wall, &leaning, band).unwrap() {
            Ok(ScrewStand::Clear) => false,
            Ok(ScrewStand::Crosses | ScrewStand::Untold) => true,
            other => panic!("{other:?}"),
        });
    assert!(
        meets.count() > 0,
        "a bar that runs into the root is clear of it"
    );
}

/// One of `from`.
fn pick(rng: &mut test_utils::fuzz::Rng, from: &[f64]) -> f64 {
    from[rng.below(from.len())]
}

/// A direction.
fn direction(rng: &mut test_utils::fuzz::Rng) -> Vec3<f64> {
    loop {
        let v = Vec3::new(
            rng.range(-1.0, 1.0),
            rng.range(-1.0, 1.0),
            rng.range(-1.0, 1.0),
        );
        if v.norm() > 0.2 && v.norm() < 1.0 {
            return v.normalize();
        }
    }
}

/// A direction square to `w`.
fn square_to(w: Vec3<f64>) -> Vec3<f64> {
    let least = if w.x.abs() < 0.6 {
        Vec3::unit_x()
    } else {
        Vec3::unit_y()
    };
    least.cross(w).normalize()
}

/// One of three bodies along `pose`'s axis: a thread, a coil of round wire,
/// and a square bar twisted about an axis off its middle.
fn drawn(pose: &Pose, which: usize, hand: f64, turns: f64) -> AtRestBody<f64> {
    match which {
        0 => pose.thread((0.3 * P, hand), (0.0, turns * P)),
        1 => pose.coil((5.0e-3, 0.4e-3), hand * 2.0 * P, turns),
        _ => {
            let a = 3.0e-3;
            let square = start(p2(-a, -a)).line_to(p2(a, -a), tol()).unwrap();
            let square = square.line_to(p2(a, a), tol()).unwrap();
            let square = square.line_to(p2(-a, a), tol()).unwrap();
            let square = square.line_to(Start, tol()).unwrap();
            let across = ConstructedProfile::new(pose.square(0.0), vec![square.into()])
                .validate(tol())
                .unwrap();
            let section = ScrewSection::Across {
                profile: &across,
                at: p2(1.0e-3, 0.4e-3),
            };
            screw_sweep(
                section,
                hand * 0.02,
                sweep::ScrewExtent::Turns(turns.min(1.0)),
                tol(),
            )
            .unwrap()
            .body
        }
    }
}

/// **What a stand says holds of the wall's own points**, on random walls,
/// planes and bars, most of them a few tolerances from touching: one that is
/// clear has every point on one side, a row lies in its plane, one that
/// crosses has points on both sides, a column lies on its bar and none is
/// missing, and a point is near the wall at the
/// rows that hold it.
#[test]
fn a_stand_holds_of_the_walls_own_points() {
    use geom::{Frame, Surface};
    use geom_brep::screw_stand::{ScrewStand, screw_rows_near, screw_stand};
    let eps = tol().eps();
    let band = geom_core::Band::new(eps, 10.0 * eps).unwrap();
    let mut rng = test_utils::fuzz::pinned("a screw wall's stand", 7);
    let mut seen = [0_u32; 4];
    for case in 0..24_usize {
        // The farthest is where a coordinate still rounds well under a tolerance.
        let far =
            [0.0, 0.01, 0.02, 1.0].map(|part: f64| part * 50.0_f64.min(5.0e10 * eps))[case % 4];
        let w = direction(&mut rng);
        let u = square_to(w);
        let pose = Pose {
            o: Point3::origin() + direction(&mut rng) * far,
            u,
            v: w.cross(u),
            w,
        };
        let hand = if case % 2 == 0 { 1.0 } else { -1.0 };
        let turns = [0.07, 0.6, 1.0, 2.3][(case / 4) % 4];
        let body = drawn(&pose, case % 3, hand, turns);
        for (f, _) in body.faces() {
            let wall = body.face_surface(f).unwrap();
            let Some(stated) = wall.screw() else { continue };
            let (fit, rise) = (wall.spline_chart().unwrap(), stated.rise);
            let end = fit.knot_values_v().domain().1;
            let grid = |n: u32, m: u32| {
                (0..=n).flat_map(move |i| {
                    (0..=m).map(move |j| (f64::from(i) / f64::from(n), f64::from(j) / f64::from(m)))
                })
            };
            let points: Vec<_> = grid(40, 60)
                .chain(grid(16, 8))
                .map(|(s, t)| fit.eval(s, t * end))
                .collect();
            let off_axis = |p: &Point3<f64>| (*p - pose.o).cross(pose.w).norm();
            let near = points.iter().map(off_axis).fold(f64::INFINITY, f64::min);
            let reach = points.iter().map(off_axis).fold(0.0, f64::max);
            for k in 0..60 {
                let hair = eps * pick(&mut rng, &[0.0, 0.5, 2.0, 5.0, 9.0, 11.0, 20.0, 200.0]);
                let hair = if rng.unit() < 0.5 { hair } else { -hair };
                let lean = pick(
                    &mut rng,
                    &[
                        0.0,
                        0.3 * eps / reach,
                        3.0 * eps / reach,
                        12.0 * eps / reach,
                        1e-4,
                        0.1,
                        1.5,
                    ],
                );
                let along = (pose.w + direction(&mut rng).cross(pose.w) * lean).normalize();
                let across = square_to(along);
                let other = if k % 2 == 0 {
                    // Leaned by its own reach, so that it skims an end.
                    let skim = pick(&mut rng, &[0.0, 1.0, -1.0]) * lean * reach;
                    let h = pick(&mut rng, &[0.0, 1.0, 0.37, 0.8]) * rise + hair + skim;
                    let up = if rng.unit() < 0.5 { along } else { -along };
                    let aside = across * (far * rng.unit());
                    Surface::Plane {
                        frame: Frame::new(pose.o + pose.w * h + aside, up, across),
                    }
                } else {
                    let off = pick(&mut rng, &[0.0, eps, 1e-4, 4.0e-3, 0.02]);
                    let radius = pick(
                        &mut rng,
                        &[
                            near,
                            reach,
                            near - off,
                            reach + off,
                            off - reach,
                            off + reach,
                        ],
                    );
                    let from = pose.w * (rise * rng.unit()) + along * (far * rng.unit());
                    Surface::Cylinder {
                        frame: Frame::new(pose.o + from + across * off, along, across),
                        radius: geom::Radius::fixture((radius.abs() + hair).max(1e-5), tol()),
                    }
                };
                let off = |p: &Point3<f64>| match &other {
                    Surface::Plane { frame } => (*p - frame.origin()).dot(frame.axis()),
                    Surface::Cylinder { frame, radius } => {
                        (*p - frame.origin()).cross(frame.axis()).norm() - radius.get()
                    }
                    _ => unreachable!(),
                };
                let least = points.iter().map(off).fold(f64::INFINITY, f64::min);
                let most = points.iter().map(off).fold(f64::NEG_INFINITY, f64::max);
                let what = format!("case {case}, {k}: {other:?}, {least:e} to {most:e}");
                match screw_stand(wall, &other, band).unwrap() {
                    Ok(ScrewStand::Clear) => {
                        assert!(least > eps || most < -eps, "clear, {what}");
                        seen[0] += 1;
                    }
                    Ok(ScrewStand::Row { v, .. }) => {
                        for (s, _) in grid(20, 1) {
                            let d = off(&fit.eval(s, v)).abs();
                            assert!(d <= 2.0 * eps + 1e-15 * (far + 1.0), "off by {d:e}, {what}");
                        }
                        seen[1] += 1;
                    }
                    Ok(ScrewStand::Crosses) => {
                        assert!(least < 0.0 && most > 0.0, "crosses, {what}");
                        seen[2] += 1;
                    }
                    Ok(ScrewStand::Columns(columns)) => {
                        for column in &columns {
                            let at_end = column.end.is_some();
                            for t in [0.0, 0.41, 1.0] {
                                let d = off(&fit.eval(column.u, t * end)).abs();
                                let on = d <= 2.0 * eps + 1e-15 * (far + 1.0);
                                assert!(on || at_end, "off by {d:e}, {what}");
                            }
                        }
                        // Wherever the wall goes from one side to the other,
                        // a column stands.
                        let row = |i: u32| (f64::from(i) / 200.0, 0.37 * end);
                        let sides = (0..=200)
                            .map(|i| (row(i).0, off(&fit.eval(row(i).0, row(i).1))))
                            .filter(|(_, d)| d.abs() > 2.0 * eps + 1e-15 * (far + 1.0));
                        let sides: Vec<_> = sides.collect();
                        for pair in sides.windows(2) {
                            let ((a, from), (b, to)) = (pair[0], pair[1]);
                            let held = columns.iter().any(|c| a <= c.u && c.u <= b);
                            assert!((from < 0.0) == (to < 0.0) || held, "{a} to {b}, {what}");
                        }
                        seen[3] += 1;
                    }
                    Ok(ScrewStand::Along) => {
                        assert!(least < 3e-6 && most > -3e-6, "along, {what}");
                    }
                    Ok(ScrewStand::Untold) | Err(_) => {}
                }
            }
            for _ in 0..40 {
                let v = rng.unit() * end;
                let aside = direction(&mut rng) * (9.9 * eps * rng.unit());
                let p = fit.eval(rng.unit(), v) + aside;
                let (lo, hi) = screw_rows_near(wall, (p, 0.0), band).unwrap();
                assert!(lo <= v && v <= hi, "case {case}: {v} in {lo}, {hi}");
            }
        }
    }
    assert!(seen[..3].iter().all(|&n| n > 50), "{seen:?}");
    assert!(seen[3] > 10, "{seen:?}");
}
