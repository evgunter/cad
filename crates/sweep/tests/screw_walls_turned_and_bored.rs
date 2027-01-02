//! **A screw's walls cut by a cylinder about the axis** (`topo::boolean`):
//! a crest turned down, a hole drilled out, a die run down a thin blank, and
//! a plain shank on a thread's end. What each holds is known in closed form.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::PI;

use profile::{ConstructedProfile, Start, start};
use sweep::{ScrewExtent, ScrewSection, screw_sweep};
use topo::{
    AtRestBody, BooleanBody, BooleanDecision, BooleanError, BooleanResult, Coincide,
    PairRefusalSite,
};

use super::screw_walls_cut_square::{self as square, Pose, bar_volume, made};
use super::sections_swept_along_a_screw::{DEPTH, P, R, axis, m6_climb, outline, p2, tol};

/// A thread of ISO's section, by the radius of its crest and its pitch, with
/// a root as deep as [`super::sections_swept_along_a_screw::m6`]'s for its pitch.
#[derive(Clone, Copy, Debug)]
struct Size {
    crest: f64,
    pitch: f64,
}

const M6: Size = Size { crest: R, pitch: P };

impl Size {
    /// The thread of the diameter `d` and the pitch `p`, both in millimetres.
    const fn of(d: f64, p: f64) -> Self {
        Self {
            crest: 0.5e-3 * d,
            pitch: 1.0e-3 * p,
        }
    }

    fn root(self) -> f64 {
        self.crest - DEPTH / P * self.pitch
    }

    /// The radius that is `share` of the way from the crest in to the root.
    fn at(self, share: f64) -> f64 {
        self.crest - share * (self.crest - self.root())
    }

    /// What one climb holds inside a bar of `radius` about the axis, by
    /// Pappus: the section clipped at that radius, between root and crest.
    fn within(self, radius: f64) -> f64 {
        let low = self.root();
        let clipped = 0.3125 * (self.crest - radius) / (self.crest - low);
        let flank = PI * (0.3125 - clipped) * (radius * radius + radius * low + low * low) / 3.0;
        let flat = (0.125 + 2.0 * clipped) * radius * radius + 0.25 * low * low;
        self.pitch * (PI * flat + 2.0 * flank)
    }

    /// `turns` of it from the axis' own zero, its crest starting `slide` of a
    /// pitch up.
    fn thread(self, pose: &Pose, (slide, hand): (f64, f64), turns: f64) -> AtRestBody<f64> {
        let at = |r: f64, h: f64| (r, (slide + h) * self.pitch);
        let (crest, root) = (self.crest, self.root());
        let across = outline(&[
            at(crest, 0.0),
            at(crest, 0.125),
            at(root, 0.4375),
            at(root, 0.6875),
            at(crest, 1.0),
        ]);
        let section = ScrewSection::Around {
            outline: &across,
            plane: pose.along(0.0),
            axis: axis(0.0),
        };
        screw_sweep(section, hand * self.pitch, ScrewExtent::Turns(turns), tol())
            .unwrap_or_else(|e| panic!("{self:?}: {e}"))
            .body
    }
}

/// [`Size::within`] of the M6 thread.
fn climb_within(radius: f64) -> f64 {
    M6.within(radius)
}

/// Whether the run's tolerance is too loose for threads as fine as these: a
/// cylinder about the axis then leaves their edges at too small an angle for
/// the reach that the tolerance asks.
fn loose() -> bool {
    tol().eps() >= 1.0e-7
}

/// The turns of a long thread, and fewer where the tolerance is so tight that
/// each chord of so many turns takes minutes.
fn many_turns() -> f64 {
    if tol().eps() < 1.0e-10 { 4.0 } else { 20.0 }
}

/// The body that `op` makes, or `None` where the tolerance is [`loose`] and
/// `op` refuses for that: undecided, by which side an edge leaves the
/// cylinder on, how the cylinder stands to a wall, where a point of one lies
/// in a face of the other, where an edge meets a face's boundary, or whether the
/// sides of two corners coincide. At any other tolerance `op` makes its body.
fn tried(
    what: &str,
    op: impl FnOnce() -> Result<BooleanResult<f64>, BooleanError>,
) -> Option<BooleanBody<f64>> {
    if !loose() {
        return Some(made(what, op));
    }
    match op() {
        Ok(BooleanResult::Body(body)) => Some(body),
        Err(BooleanError::Escalated(asked) | BooleanError::CurvedPierceEscalated { asked, .. })
            if matches!(
                asked.decision(),
                BooleanDecision::PierceCurvature
                    | BooleanDecision::ScrewStand
                    | BooleanDecision::BoundaryMeeting
                    | BooleanDecision::Containment { .. }
                    | BooleanDecision::Coincidence(Coincide::SectorSide, _)
            ) =>
        {
            None
        }
        other => panic!("{what}: {other:?}"),
    }
}

/// What a body that was made has to hold ([`holds_walls`], [`stands_walls`]).
type Check = fn(&str, &Option<BooleanBody<f64>>, f64, usize);

/// [`square::holds_walls`] of a body that [`tried`] made.
fn holds_walls(what: &str, made: &Option<BooleanBody<f64>>, want: f64, screws: usize) {
    if let Some(made) = made {
        square::holds_walls(what, made, want, screws);
    }
}

/// [`square::stands_walls`] of a body that [`tried`] made.
fn stands_walls(what: &str, made: &Option<BooleanBody<f64>>, want: f64, screws: usize) {
    if let Some(made) = made {
        square::stands_walls(what, made, want, screws);
    }
}

/// A tube about the axis, from `within` out past the crest.
fn ring(pose: &Pose, within: f64, (from, to): (f64, f64)) -> AtRestBody<f64> {
    let bore = pose.bar(within, (from - P, to + P));
    made("ring", || {
        topo::subtract(&pose.bar(4.0e-3, (from, to)), &bore, tol())
    })
    .body
}

/// The bodies of a thread of `turns` and a cylinder of `radius` between its
/// root and its crest, by `check`, which is told how many of the screw's
/// walls are left.
fn every_body(what: &str, pose: &Pose, start: (f64, f64), turns: f64, radius: f64, check: Check) {
    let (len, over) = (turns * P, 0.6 * P);
    let thread = pose.thread(start, (0.0, len));
    let through = pose.bar(radius, (-over, len + over));
    let kept = turns * climb_within(radius);

    let turned = tried(what, || topo::intersect(&thread, &through, tol()));
    check(&format!("{what}: turned"), &turned, kept, 3);

    let bored = tried(what, || topo::subtract(&thread, &through, tol()));
    let ridge = turns * m6_climb() - kept;
    check(&format!("{what}: bored"), &bored, ridge, 3);

    let tap = pose.thread(start, (-over, len + over));
    let block = pose.bar(4.0e-3, (-0.3 * P, len + 0.3 * P));
    let die = tried(what, || topo::subtract(&block, &tap, tol()));
    if let Some(die) = die {
        let blank = pose.bar(radius, (0.0, len));
        let cut = tried(what, || topo::subtract(&blank, &die.body, tol()));
        check(&format!("{what}: blank less die"), &cut, kept, 3);
    }

    joined(what, pose, start, turns, radius, check);
}

/// A plain shank of `radius` on the thread's end, by `check`.
fn joined(what: &str, pose: &Pose, start: (f64, f64), turns: f64, radius: f64, check: Check) {
    let len = turns * P;
    let thread = pose.thread(start, (0.0, len));
    let shank = pose.bar(radius, (len, len + 1.0e-3));
    let bolt = tried(what, || topo::union(&thread, &shank, tol()));
    let want = turns * m6_climb() + bar_volume(radius, 1.0e-3);
    check(&format!("{what}: shank"), &bolt, want, 4);
}

/// *Red where* a column's chord lands off the wall or the cylinder, or a
/// strut of the section is kept on the wrong side of the radius.
#[test]
fn a_thread_is_turned_bored_and_joined_between_root_and_crest() {
    let stands = stands_walls;
    every_body(
        "right",
        &Pose::upright(),
        (0.1 * P, 1.0),
        1.0,
        2.9e-3,
        stands,
    );
    every_body(
        "left",
        &Pose::leaning(),
        (0.7 * P, -1.0),
        2.0,
        2.6e-3,
        stands,
    );
}

/// *Red where* a shank a little wider or thinner than the crest or the root
/// is read as one that runs along it, or its rim is read against every turn
/// of a wall that it hardly parts from.
#[test]
fn a_shank_nearly_as_wide_as_the_crest_or_the_root_is_joined() {
    let hair = 2.0e-6;
    for (what, radius) in [
        ("under the crest", R - hair),
        ("over the crest", R + hair),
        ("under the root", R - DEPTH - hair),
        ("over the root", R - DEPTH + hair),
    ] {
        for (pose, hand, turns) in [(Pose::upright(), 1.0, 2.0), (Pose::leaning(), -1.0, 20.0)] {
            joined(what, &pose, (0.4 * P, hand), turns, radius, holds_walls);
        }
    }
}

/// Twenty turns ([`many_turns`]), a shank joined at each of `angles` of the 24 about the turn,
/// and every body made at the `whole` one.
fn starts_at(angles: core::ops::Range<u8>, whole: u8) {
    for k in angles {
        let (pose, hand) = if k % 2 == 0 {
            (Pose::upright(), 1.0)
        } else {
            (Pose::leaning(), -1.0)
        };
        let start = (P * f64::from(k) / 24.0, hand);
        // From a hair under the crest to a hair over the root.
        let radius = R - DEPTH * (0.02 + 0.04 * f64::from(k));
        let what = format!("{k} of 24");
        if k == whole {
            every_body(&what, &pose, start, many_turns(), radius, holds_walls);
        } else {
            joined(&what, &pose, start, many_turns(), radius, holds_walls);
        }
    }
}

/// `row` pinned red at 1e-6, where since NEWVERBS PR 11577 added these rows
/// the body made at the `whole` angle has a face whose area is not decided
/// positive against the band, so its mass properties refuse
/// (`work/finethread/at-1e-6-twenty-turns-leave-a-face-whose-area-the-band-does-not-decide.md`).
fn pinned_at_loose(row: impl FnOnce() + std::panic::UnwindSafe) {
    test_utils::pinned_red::row(
        tol().eps(),
        &[1e-6],
        "twenty turns at a loose tolerance",
        &[
            " of 24: ",
            "a face's share of the volume and surface area cannot be computed: whether the \
             face's area is positive is undecided",
        ],
        row,
    );
}

#[test]
fn twenty_turns_are_turned_at_any_angle_of_the_first_quarter() {
    pinned_at_loose(|| starts_at(0..6, 5));
}

#[test]
fn twenty_turns_are_turned_at_any_angle_of_the_second_quarter() {
    pinned_at_loose(|| starts_at(6..12, 8));
}

#[test]
fn twenty_turns_are_turned_at_any_angle_of_the_third_quarter() {
    pinned_at_loose(|| starts_at(12..18, 15));
}

#[test]
fn twenty_turns_are_turned_at_any_angle_of_the_last_quarter() {
    pinned_at_loose(|| starts_at(18..24, 22));
}

/// A radius whose column stands beside a knot of the section's, so that a cut
/// edge of the thread's end ends a hair past that knot.
#[test]
fn a_column_beside_a_knot_of_the_section_is_cut() {
    let pose = Pose::upright();
    let thread = pose.thread((0.1 * P, 1.0), (0.0, 2.0 * P));
    for off in [-1e-13, 0.0, 6e-13, 1e-12] {
        let radius = 2.729_367_061_5e-3 + off;
        let bored = tried("beside", || {
            topo::subtract(&thread, &pose.bar(radius, (-P, 3.0 * P)), tol())
        });
        let want = 2.0 * (m6_climb() - climb_within(radius));
        holds_walls("beside", &bored, want, 3);
    }
}

/// A tool that ends inside the thread cuts it in rows as well, and a row
/// meets a column at a corner. The tool's end may be at the thread's own, a
/// hair from it, on a whole turn from it, or through the crest's start.
#[test]
fn a_cylinder_may_stop_anywhere_along_the_thread() {
    let hair = 1000.0 * tol().eps() / P;
    let (pose, len, radius) = (Pose::upright(), 2.0, 2.8e-3);
    let thread = pose.thread((0.1 * P, 1.0), (0.0, len * P));
    let (all, kept) = (m6_climb(), climb_within(radius));
    for (what, from) in [
        ("flush", 0.0),
        ("a hair in", hair),
        ("through the crest's start", 0.9),
        ("a hair before a turn", 1.0 - hair),
        ("a whole turn", 1.0),
        ("a hair before the end", 2.0 - hair),
    ] {
        // The tool runs out of the far end, where some of it is left.
        let (at, out) = (from * P, (len + 0.6) * P);
        let over = len - from;
        let around = ring(&pose, radius, (at, out));
        let turned = tried(what, || topo::subtract(&thread, &around, tol()));
        // A wall is gone where the tool runs its whole length, and one that
        // the radius cuts stays one face.
        let walls = if from == 0.0 { 3 } else { 4 };
        let want = from * all + over * kept;
        stands_walls(&format!("{what}: turned"), &turned, want, walls);

        let bored = tried(what, || {
            topo::subtract(&thread, &pose.bar(radius, (at, out)), tol())
        });
        let want = len * all - over * kept;
        stands_walls(&format!("{what}: bored"), &bored, want, walls);

        // A shank that reaches down into the thread.
        let bolt = tried(what, || {
            topo::union(&thread, &pose.bar(radius, (at, out)), tol())
        });
        let want = len * all + bar_volume(radius, out - at) - over * kept;
        stands_walls(&format!("{what}: shank"), &bolt, want, walls);
    }
}

/// *Red where* a point straight out from the axis past the crest is read
/// against every turn, which no search budget covers on a long thread at a
/// tight tolerance, or where such a point is called outside though a face of
/// the body stands farther out: the thread, and the same thread tapped
/// through a block.
#[test]
fn a_point_beside_a_long_thread_is_read_past_its_turns() {
    use topo::SolidContainment::{In, Out};
    // A line still visits every turn where the tolerance is loose.
    let turns = if loose() { 6.0 } else { 20.0 };
    let len = turns * P;
    let eps = tol().eps();
    let band = geom_core::Band::new(eps, 10.0 * eps).unwrap();
    let hair = (20.0 * eps).max(2.0e-6);
    for (pose, hand) in [(Pose::upright(), 1.0), (Pose::leaning(), -1.0)] {
        let start = (0.4 * P, hand);
        let thread = pose.thread(start, (0.0, len));
        let tap = pose.thread(start, (-0.6 * P, len + 0.6 * P));
        let block = pose.bar(4.0e-3, (0.0, len));
        let tapped = made("tapped", || topo::subtract(&block, &tap, tol()));
        let reads = |body: &AtRestBody<f64>, r: f64, h: f64| {
            let q = pose.o + pose.u * r + pose.w * h;
            topo::point_in_solid(body, q, band, tol())
        };
        // Beside the end's plane, in it, and between two turns.
        for h in [-0.3 * P, 0.0, 0.5 * P, 0.465 * len, len, len + 0.3 * P] {
            for r in [R + hair, 1.05 * R, 1.3 * R] {
                assert_eq!(reads(&thread, r, h), Ok(Out), "{r} {h}");
            }
        }
        for h in [0.5 * P, 0.465 * len] {
            for r in [R + hair, 1.05 * R, 1.3 * R] {
                match reads(&tapped.body, r, h) {
                    Ok(In) => {}
                    // A ray through that many turns ends undecided at a tight
                    // tolerance.
                    Err(topo::PointInSolidError::RayExhausted) if eps < 1.0e-10 => {}
                    other => panic!("{r} {h}: {other:?}"),
                }
            }
            assert_eq!(reads(&tapped.body, 4.1e-3, h), Ok(Out), "{h}");
        }
    }
}

/// A tool that ends at a knot of the wall's, one of which stands at every
/// twenty-fourth of a turn, or a hair past one, about an axis that leans.
#[test]
fn a_cylinder_may_stop_at_a_round_part_of_a_turn() {
    let (turns, radius, eps) = (2.0, 2.8e-3, tol().eps());
    let (all, kept) = (m6_climb(), climb_within(radius));
    for (what, pose, hand) in [
        ("upright", Pose::upright(), 1.0),
        ("leaning", Pose::leaning(), -1.0),
    ] {
        let start = (0.1 * P, hand);
        let thread = pose.thread(start, (0.0, turns * P));
        for (at, knot) in [6, 8, 12, 24, 36].into_iter().enumerate() {
            let from = f64::from(knot) / 24.0 + [0.0, 1.0, 10.0, 100.0][at % 4] * eps / P;
            let over = turns - from;
            let what = format!("{what}: {knot} of 24");
            let tool = pose.bar(radius, (from * P, (turns + 0.6) * P));
            let bored = tried(&what, || topo::subtract(&thread, &tool, tol()));
            let want = turns * all - over * kept;
            holds_walls(&what, &bored, want, 4);

            // A shank on a thread that ends at the knot.
            let short = pose.thread(start, (0.0, from * P));
            let shank = pose.bar(radius, (from * P, from * P + 1.0e-3));
            let bolt = tried(&what, || topo::union(&short, &shank, tol()));
            let want = from * all + bar_volume(radius, 1.0e-3);
            holds_walls(&what, &bolt, want, 4);
        }
    }
}

/// **Threads of ISO's sizes**, coarse and fine, cut by or joined to a
/// cylinder that runs through them, one whose ends lie in theirs, one that
/// stops inside them, and one that lies inside them whole, from a start of the
/// outline and in a stance that each size changes; and each result meshes.
///
/// *Red where* a column is placed off the wall's end by more than the band
/// along its rim, or a wall's part that the tool leaves is not given back.
fn sizes_are_cut(sizes: &[(f64, f64)]) {
    let turns = 2.6;
    for (n, &(d, p)) in sizes.iter().enumerate() {
        let size = Size::of(d, p);
        for (k, (pose, hand)) in [(Pose::upright(), 1.0), (Pose::leaning(), -1.0)]
            .into_iter()
            .enumerate()
        {
            let nth = 2 * n + k;
            let slide = [0.05, 0.3, 0.44, 0.61, 0.93][nth % 5];
            let radius = size.at([0.5, 0.15, 0.7, 0.33, 0.9, 0.25, 0.75][nth % 7]);
            let thread = size.thread(&pose, (slide, hand), turns);
            for (m, end) in ENDS.into_iter().enumerate() {
                let what = format!("M{d} x {p} from {slide}, {}", end.0);
                match (n + k + m) % 3 {
                    0 => bored(&what, &thread, (size, &pose, radius, turns), end),
                    1 => turned(&what, &thread, (size, &pose, radius, turns), end),
                    _ => joined_to(&what, &thread, (size, &pose, radius, turns), end),
                }
            }
        }
    }
}

/// Where a tool's two ends stand against a thread of so many turns
/// ([`tool_of`]), and how many walls a bore by it leaves: the crest and the
/// flanks, and the root for each end that is inside the thread.
type Ends = (&'static str, fn(f64) -> (f64, f64), usize);

const ENDS: [Ends; 4] = [
    ("through", |turns| (-0.6, turns + 0.6), 3),
    ("flush", |turns| (0.0, turns), 3),
    ("in from the start to a turn", |_| (-1.0, 2.0), 4),
    ("inside", |_| (0.8, 2.25), 5),
];

/// A thread's size and stance, a radius between its root and its crest, and
/// its turns.
type Cut<'a> = (Size, &'a Pose, f64, f64);

/// The tool with those ends, its volume, and what it holds of the thread.
fn tool_of((size, pose, radius, turns): Cut<'_>, end: Ends) -> (AtRestBody<f64>, f64, f64) {
    let (from, to) = end.1(turns);
    let tool = pose.bar(radius, (from * size.pitch, to * size.pitch));
    let over = to.min(turns) - from.max(0.0);
    let bar = bar_volume(radius, (to - from) * size.pitch);
    (tool, bar, over * size.within(radius))
}

/// The thread less the tool.
fn bored(what: &str, thread: &AtRestBody<f64>, cut: Cut<'_>, end: Ends) {
    let (tool, _, kept) = tool_of(cut, end);
    let all = cut.3 * cut.0.within(cut.0.crest);
    let left = tried(what, || topo::subtract(thread, &tool, tol()));
    stands_walls(what, &left, all - kept, end.2);
}

/// What the two share, either first.
fn turned(what: &str, thread: &AtRestBody<f64>, cut: Cut<'_>, end: Ends) {
    let (tool, _, kept) = tool_of(cut, end);
    for (a, b) in [(thread, &tool), (&tool, thread)] {
        let shared = tried(what, || topo::intersect(a, b, tol()));
        stands_walls(what, &shared, kept, 3);
    }
}

/// The two as one, either first.
fn joined_to(what: &str, thread: &AtRestBody<f64>, cut: Cut<'_>, end: Ends) {
    let (tool, bar, kept) = tool_of(cut, end);
    let all = cut.3 * cut.0.within(cut.0.crest);
    for (a, b) in [(thread, &tool), (&tool, thread)] {
        let one = tried(what, || topo::union(a, b, tol()));
        stands_walls(what, &one, all + bar - kept, end.2);
    }
}

/// **A tool whose ends lie in the thread's own planes** meets each end in
/// the row that the wall ends in, and its rim and the thread's rim meet at the
/// wall's columns and nowhere else, whichever operand comes first.
///
/// *Red where* one reader of the two rims places their meeting where their
/// curves say, and another at the column's end. The two stand apart along
/// them by what the fit is off over the sine that the wall comes to the
/// cylinder at: more than the band where the crest slopes gently, which the
/// last scene's does, and less where a flank is cut.
#[test]
fn a_tool_flush_with_the_threads_ends_is_cut_either_way_round() {
    let turns = 1.8;
    for (pose, hand, slide, share) in [
        (Pose::upright(), -1.0, 0.61, 0.37),
        (Pose::leaning(), 1.0, 0.3, 0.8),
    ] {
        let thread = M6.thread(&pose, (slide, hand), turns);
        let cut = (M6, &pose, M6.at(share), turns);
        let what = format!("from {slide}, {share} of the way in");
        bored(&what, &thread, cut, ENDS[1]);
        turned(&what, &thread, cut, ENDS[1]);
        joined_to(&what, &thread, cut, ENDS[1]);
        let (tool, bar, kept) = tool_of(cut, ENDS[1]);
        let rest = tried(&what, || topo::subtract(&tool, &thread, tol()));
        stands_walls(&what, &rest, bar - kept, 3);
    }

    // A crest that falls by 0.1 mm over half a climb of 1 mm, cut on it.
    let (climb, turns, low) = (1.0e-3, 1.7, 2.4e-3);
    let (crest, fallen, radius) = (3.0e-3, 2.9e-3, 2.957e-3);
    let at = |r: f64, h: f64| (r, (0.1 + h) * climb);
    let across = outline(&[
        at(crest, 0.0),
        at(fallen, 0.5),
        at(low, 0.6),
        at(low, 0.8),
        at(crest, 1.0),
    ]);
    // What each stretch of the section holds inside the bar, a cone's frustum
    // and where the bar cuts it a cylinder.
    let kept = {
        let frustum = |r: f64, s: f64, h: f64| PI * h * climb * (r * r + r * s + s * s) / 3.0;
        let (down, up) = (
            0.5 * (crest - radius) / (crest - fallen),
            0.2 * (crest - radius) / (crest - low),
        );
        turns
            * (frustum(radius, radius, down + up)
                + frustum(radius, fallen, 0.5 - down)
                + frustum(fallen, low, 0.1)
                + frustum(low, low, 0.2)
                + frustum(low, radius, 0.2 - up))
    };
    for (what, pose) in [
        ("a gentle crest", Pose::upright()),
        ("a gentle crest that leans", Pose::leaning()),
    ] {
        let section = ScrewSection::Around {
            outline: &across,
            plane: pose.along(0.0),
            axis: axis(0.0),
        };
        let thread = screw_sweep(section, climb, ScrewExtent::Turns(turns), tol())
            .unwrap()
            .body;
        let tool = pose.bar(radius, (0.0, turns * climb));
        let rest = tried(what, || topo::subtract(&tool, &thread, tol()));
        stands_walls(what, &rest, bar_volume(radius, turns * climb) - kept, 4);
        let shared = tried(what, || topo::intersect(&tool, &thread, tol()));
        stands_walls(what, &shared, kept, 4);
    }
}

/// What a square bar holds within a circle of `radius` about its axis, for
/// each unit of its length, its sides `offs` from the axis: each corner is
/// farther than the circle, and each side past it takes no segment of it.
fn within_sides(radius: f64, offs: [f64; 4]) -> f64 {
    let segment = |d: f64| {
        let half = (d / radius).min(1.0).acos();
        radius * radius * (half - half.sin() * half.cos())
    };
    PI * radius * radius - offs.into_iter().map(segment).sum::<f64>()
}

/// A bar of `length` twisted once in `climb`, whose sides stand `offs` from
/// its axis: below it, to its right, above it and to its left.
fn square_bar(
    pose: &Pose,
    (climb, length): (f64, f64),
    [below, right, above, left]: [f64; 4],
) -> AtRestBody<f64> {
    let path = start(p2(-left, -below));
    let path = path.line_to(p2(right, -below), tol()).unwrap();
    let path = path.line_to(p2(right, above), tol()).unwrap();
    let path = path.line_to(p2(-left, above), tol()).unwrap();
    let profile = path.line_to(Start, tol()).unwrap();
    let profile = ConstructedProfile::new(pose.square(0.0), vec![profile.into()])
        .validate(tol())
        .unwrap();
    let section = ScrewSection::Across {
        profile: &profile,
        at: p2(0.0, 0.0),
    };
    screw_sweep(
        section,
        climb,
        ScrewExtent::Turns(length / climb.abs()),
        tol(),
    )
    .unwrap()
    .body
}

/// **A twisted bar turned down until a flat side is all but whole**: the tool
/// comes past the side's nearest line to the axis by as little as 0.2 µm, so
/// the side's end meets the cylinder twice within 50 µm, and at a slant of
/// under a degree.
///
/// *Red where* the edge that the tool's rim leaves there, or the piece of the
/// side's end between the two, is searched for a stretch that lies in the
/// other's face: the section says that they only cross.
#[test]
fn a_twisted_bar_is_cut_just_off_a_flat_side() {
    let (climb, length) = (10.0e-3, 4.0e-3);
    let (half, near, far) = (2.1e-3, 1.5e-3, 2.0e-3);
    for (pose, over, to) in [
        (Pose::upright(), 0.2e-6, length + 1.0e-3),
        (Pose::upright(), 1.5e-6, 1.333e-3),
        (Pose::leaning(), 1.5e-6, length + 1.0e-3),
        (Pose::leaning(), 4.0e-6, 1.333e-3),
    ] {
        let bar = square_bar(&pose, (climb, length), [near, half, far, half]);
        let radius = near + over;
        let tool = pose.bar(radius, (-1.0e-3, to));
        let what = format!("{over:e} past a side, up to {to:e}");
        let shared = tried(&what, || topo::intersect(&bar, &tool, tol()));
        let want = within_sides(radius, [near, half, far, half]) * to.min(length);
        // The mesh's chords stand a tenth of a millimetre off a circle of
        // 1.5 mm, which leaves out up to nine hundredths of it.
        if let Some(shared) = &shared {
            square::stands_meshed(&what, shared, want, 1, 0.09);
        }
    }
}

#[test]
fn threads_of_coarse_iso_sizes_are_cut() {
    // Pinned red since LATHE's PR 11775: the cut screw wall's result
    // refuses its volume on a stepped spline trim
    // (`work/lathe/a-cut-screw-wall-refuses-its-volume-on-a-stepped-trim-and-twenty-turns-slow-past-half-an-hour-since-pr-11775.md`).
    test_utils::pinned_red::row(
        geom_core::Tol::witness().eps(),
        &[geom_core::tolerance::DEFAULT_EPS, test_utils::least_eps()],
        "threads of coarse iso sizes are cut",
        &["the kernel cannot yet measure a face of this kind"],
        threads_of_coarse_iso_sizes_are_cut_row,
    );
}

/// The row [`threads_of_coarse_iso_sizes_are_cut`] runs, under its pin.
fn threads_of_coarse_iso_sizes_are_cut_row() {
    sizes_are_cut(&[(3.0, 0.5), (8.0, 1.25), (24.0, 3.0)]);
}

#[test]
fn threads_of_fine_iso_sizes_are_cut() {
    // Pinned red since LATHE's PR 11775: the cut screw wall's result
    // refuses its volume on a stepped spline trim
    // (`work/lathe/a-cut-screw-wall-refuses-its-volume-on-a-stepped-trim-and-twenty-turns-slow-past-half-an-hour-since-pr-11775.md`).
    test_utils::pinned_red::row(
        geom_core::Tol::witness().eps(),
        &[1e-6],
        "threads of fine iso sizes are cut at 1e-6",
        &[
            "VolumeUncomputable {",
            "a stepped trim is outside the rectangle lane",
        ],
        || {
            test_utils::pinned_red::row(
                geom_core::Tol::witness().eps(),
                &[geom_core::tolerance::DEFAULT_EPS, test_utils::least_eps()],
                "threads of fine iso sizes are cut",
                &["the kernel cannot yet measure a face of this kind"],
                threads_of_fine_iso_sizes_are_cut_row,
            )
        },
    );
}

/// The row [`threads_of_fine_iso_sizes_are_cut`] runs, under its pin.
fn threads_of_fine_iso_sizes_are_cut_row() {
    sizes_are_cut(&[(8.0, 1.0), (12.0, 1.0), (20.0, 1.5)]);
}

/// What a thread and a bar through it share, what each has alone, and what
/// they hold together agree, either operand first.
#[test]
fn a_cylinder_and_a_thread_agree_either_way_round() {
    // Pinned red since LATHE's PR 11775: the cut screw wall's result
    // refuses its volume on a stepped spline trim
    // (`work/lathe/a-cut-screw-wall-refuses-its-volume-on-a-stepped-trim-and-twenty-turns-slow-past-half-an-hour-since-pr-11775.md`).
    test_utils::pinned_red::row(
        geom_core::Tol::witness().eps(),
        &[1e-6],
        "a cylinder and a thread agree either way round at 1e-6",
        &[
            "VolumeUncomputable {",
            "a stepped trim is outside the rectangle lane",
        ],
        || {
            test_utils::pinned_red::row(
                geom_core::Tol::witness().eps(),
                &[geom_core::tolerance::DEFAULT_EPS, test_utils::least_eps()],
                "a cylinder and a thread agree either way round",
                &["the kernel cannot yet measure a face of this kind"],
                a_cylinder_and_a_thread_agree_either_way_round_row,
            )
        },
    );
}

/// The row [`a_cylinder_and_a_thread_agree_either_way_round`] runs, under its pin.
fn a_cylinder_and_a_thread_agree_either_way_round_row() {
    let (pose, turns, radius) = (Pose::leaning(), 1.4, 2.75e-3);
    let thread = pose.thread((0.3 * P, 1.0), (0.0, turns * P));
    let bar = pose.bar(radius, (-0.6 * P, (turns + 0.6) * P));
    let volume = |what: &str, made: &BooleanBody<f64>| {
        let measured = topo::test_support::pinned_resolution(tol());
        let got = topo::mass_properties(&made.body, tol(), measured).unwrap();
        assert!(got.enclosure.volume > 0.0, "{what}");
        got.enclosure.volume
    };
    let (a, b) = (turns * m6_climb(), bar_volume(radius, (turns + 1.2) * P));
    let both = turns * climb_within(radius);
    let near = |what: &str, got: f64, want: f64| {
        assert!(
            (got - want).abs() <= tol().eps() / R * (a + b),
            "{what}: {got:e}, {want:e}"
        );
    };
    for (what, first, second, alone) in [
        ("thread", &thread, &bar, a - both),
        ("bar", &bar, &thread, b - both),
    ] {
        let shared = tried(what, || topo::intersect(first, second, tol()));
        let joined = tried(what, || topo::union(first, second, tol()));
        let left = tried(what, || topo::subtract(first, second, tol()));
        let [shared, joined, left] =
            [shared, joined, left].map(|made| made.map(|made| volume(what, &made)));
        for (got, want) in [(shared, both), (left, alone), (joined, a + b - both)] {
            assert!(got.is_some() || loose());
            got.into_iter().for_each(|got| near(what, got, want));
        }
    }
}

/// What a circle of radius `wire` about a point `about` from an axis holds
/// past `radius` from it, carried once round: `2π∫ r·2√(wire² − (r − about)²)`.
fn wire_past((about, wire): (f64, f64), radius: f64) -> f64 {
    let s = (radius - about) / wire;
    let (root, angle) = ((1.0 - s * s).sqrt(), s.acos());
    let area = wire * wire * (angle - s * root);
    let moment = 2.0 / 3.0 * wire.powi(3) * root.powi(3);
    2.0 * PI * (about * area + moment)
}

/// **A section that is round, in two walls**: a cylinder about the axis cuts
/// a coil's walls in columns, and one that only touches the coil along its
/// whole helix, at its widest or its narrowest, is refused by name.
#[test]
fn a_coil_of_round_wire_is_turned_and_not_grazed() {
    let (about, wire, climb) = (5.0e-3, 0.5e-3, 2.0 * P);
    for (what, pose, hand, turns) in [
        ("upright", Pose::upright(), 1.0, 1.0),
        ("leaning", Pose::leaning(), -1.0, 1.6),
    ] {
        let coil = pose.coil((about, wire), hand * climb, turns);
        let bar = |radius: f64| pose.bar(radius, (-P, turns * climb + P));
        let turn = PI * wire * wire * 2.0 * PI * about;
        for radius in [4.7e-3, 5.02e-3, 5.31e-3] {
            let what = format!("{what} at {radius:e}");
            let past = wire_past((about, wire), radius);
            let bored = tried(&what, || topo::subtract(&coil, &bar(radius), tol()));
            holds_walls(&what, &bored, turns * past, 2);
            let turned = tried(&what, || topo::intersect(&coil, &bar(radius), tol()));
            let want = turns * (turn - past);
            holds_walls(&what, &turned, want, 2);
        }
        for radius in [about + wire, about - wire] {
            let why = topo::subtract(&coil, &bar(radius), tol()).expect_err(what);
            match &why {
                BooleanError::CurvedPairUnsupported {
                    site: PairRefusalSite::ScrewStand(_),
                    ..
                } => assert!(why.to_string().contains("by a hundredth of its radius")),
                BooleanError::Escalated(asked) if loose() => {
                    assert_eq!(asked.decision(), BooleanDecision::ScrewStand);
                }
                _ => panic!("{what} at {radius:e}: {why:?}"),
            }
            // The way through that it names.
            for by in [1.01, 0.99] {
                let way = topo::subtract(&coil, &bar(by * radius), tol());
                assert!(
                    way.is_ok() || loose() && matches!(way, Err(BooleanError::Escalated(_))),
                    "{what} at {by} of {radius:e}: {way:?}"
                );
            }
        }
    }
}

/// **A bar on the end of a section that was drawn beside the axis**: the coil
/// ends in a plane square to the axis, as every screw does, so a bar whose
/// end is in that plane touches it there alone. One whose end is in the middle
/// of the coil's heights shares them, and cuts it.
#[test]
fn a_bar_on_a_coils_end_only_touches_it_there() {
    let (about, wire, climb) = (5.0e-3, 0.5e-3, 2.0 * P);
    let (pose, turns) = (Pose::leaning(), 1.0);
    let coil = pose.coil((about, wire), climb, turns);
    let turn = PI * wire * wire * 2.0 * PI * about;
    for part in [1.0, 0.9, 0.5] {
        let what = format!("from {part}");
        let from = part * turns * climb;
        let head = pose.bar(7.0e-3, (from, from + 4.0 * P));
        let joined = tried(&what, || topo::union(&coil, &head, tol()));
        let want = part * turn + bar_volume(7.0e-3, 4.0 * P);
        holds_walls(&what, &joined, want, 2);
    }
}

/// **A square thread**, whose flanks run straight out from the axis: each is
/// cut by the cylinder at a right angle, all along it.
#[test]
fn a_square_thread_is_turned_bored_and_joined() {
    let (turns, radius, low) = (2.0, 2.8e-3, R - DEPTH);
    let at = |r: f64, h: f64| (r, (0.1 + h) * P);
    let across = outline(&[
        at(R, 0.0),
        at(R, 0.5),
        at(low, 0.5),
        at(low, 1.0),
        at(R, 1.0),
    ]);
    // Half of each climb is ridge, and half of it root.
    let within = |r: f64| turns * P * PI * 0.5 * (r * r + low * low);
    for (what, pose, hand) in [
        ("right", Pose::upright(), 1.0),
        ("left", Pose::leaning(), -1.0),
    ] {
        let section = ScrewSection::Around {
            outline: &across,
            plane: pose.along(0.0),
            axis: axis(0.0),
        };
        let thread = screw_sweep(section, hand * P, ScrewExtent::Turns(turns), tol())
            .unwrap()
            .body;
        let bar = pose.bar(radius, (-P, (turns + 1.0) * P));
        let turned = tried(what, || topo::intersect(&thread, &bar, tol()));
        holds_walls(what, &turned, within(radius), 3);
        let bored = tried(what, || topo::subtract(&thread, &bar, tol()));
        holds_walls(what, &bored, within(R) - within(radius), 3);
        let shank = pose.bar(radius, (turns * P, (turns + 1.0) * P));
        let bolt = tried(what, || topo::union(&thread, &shank, tol()));
        let want = within(R) + bar_volume(radius, P);
        holds_walls(what, &bolt, want, 4);
    }
}

/// A bar of 6 mm by [`square_bar`] whose sides to the left and the right are
/// out of reach of a cylinder of 1.9 mm, and the two others within it.
struct Windowed {
    pose: Pose,
    bar: AtRestBody<f64>,
}

impl Windowed {
    const SIDES: [f64; 4] = [1.75e-3, 2.1e-3, 1.75e-3, 2.1e-3];
    /// What each unit of the bar's length holds.
    const ACROSS: f64 = 4.0 * 1.75e-3 * 2.1e-3;
    const WHOLE: f64 = Self::ACROSS * 6.0e-3;

    /// One of each hand, upright and leaning.
    fn both() -> [(&'static str, Self); 2] {
        [
            ("right", Pose::upright(), 10.0e-3),
            ("left", Pose::leaning(), -10.0e-3),
        ]
        .map(|(what, pose, climb)| {
            let bar = square_bar(&pose, (climb, 6.0e-3), Self::SIDES);
            (what, Self { pose, bar })
        })
    }

    /// A cylinder of `radius` between two heights in millimetres.
    fn tool(&self, radius: f64, (from, to): (f64, f64)) -> AtRestBody<f64> {
        self.pose.bar(radius, (1.0e-3 * from, 1.0e-3 * to))
    }

    /// The bar less a cylinder.
    fn cut(&self, what: &str, radius: f64, over: (f64, f64)) -> BooleanBody<f64> {
        square::made_holed(what, || {
            topo::subtract(&self.bar, &self.tool(radius, over), tol())
        })
    }
}

/// What the bar holds within `radius` of its axis, over `height` millimetres.
fn within_bar(radius: f64, height: f64) -> f64 {
    1.0e-3 * height * within_sides(radius, Windowed::SIDES)
}

/// `made` stands through every stage and holds `want`, in so many of the
/// screw's walls with so many windows in them.
fn stands_holed(what: &str, made: &BooleanBody<f64>, want: f64, (walls, holes): (usize, usize)) {
    square::stands_holed(what, made, want, walls);
    let body = &made.body;
    let rings: usize = (body.faces())
        .filter(|&(f, _)| body.face_surface(f).unwrap().screw().is_some())
        .map(|(_, face)| face.rings.len())
        .sum();
    assert_eq!(rings, holes, "{what}: windows");
}

/// **A tool that begins and ends inside a twisted bar takes a window out of
/// each flat side that it comes past**, and one joined to the bar stands out
/// of such a window, whichever of the two is first.
///
/// *Red where* the window is left in the wall's measure or counted twice.
#[test]
fn a_window_is_cut_in_a_wall_and_a_round_bar_stands_out_of_one() {
    let radius = 1.9e-3;
    for (hand, scene) in Windowed::both() {
        let cut = scene.cut(hand, radius, (1.0, 2.0));
        let kept = within_bar(radius, 1.0);
        let want = Windowed::WHOLE - kept;
        stands_holed(&format!("{hand}: cut"), &cut, want, (4, 2));
        let tool = scene.tool(radius, (1.0, 2.0));
        let want = Windowed::WHOLE + bar_volume(radius, 1.0e-3) - kept;
        for (a, b) in [(&scene.bar, &tool), (&tool, &scene.bar)] {
            let one = square::made_holed(hand, || topo::union(a, b, tol()));
            stands_holed(&format!("{hand}: joined"), &one, want, (4, 2));
        }
    }
}

/// `first` less `tool`.
fn then(what: &str, first: &BooleanBody<f64>, tool: &AtRestBody<f64>) -> BooleanBody<f64> {
    square::made_holed(what, || topo::subtract(&first.body, tool, tol()))
}

/// **Two windows in one wall, one over the other**, and one with a step in
/// it, where a second tool begins at the first one's end.
///
/// *Red where* a second hole is dropped, or a step in one is measured as part
/// of its rectangle.
#[test]
fn a_wall_holds_a_window_over_another_and_one_with_a_step() {
    let (wide, thin) = (1.9e-3, 1.8e-3);
    for (hand, scene) in Windowed::both() {
        let first = scene.cut(hand, wide, (1.0, 2.0));
        let over = then(hand, &first, &scene.tool(wide, (3.0, 4.5)));
        let want = Windowed::WHOLE - within_bar(wide, 2.5);
        stands_holed(&format!("{hand}: one over another"), &over, want, (4, 4));
        let t = std::time::Instant::now();
        eprintln!("PROBE {hand} stepped");
        let stepped = then(hand, &first, &scene.tool(thin, (2.0, 3.0)));
        eprintln!("PROBE {hand} stepped made {:?}", t.elapsed());
        let want = Windowed::WHOLE - within_bar(wide, 1.0) - within_bar(thin, 1.0);
        stands_holed(&format!("{hand}: stepped"), &stepped, want, (4, 2));
        eprintln!("PROBE {hand} stepped stands {:?}", t.elapsed());
    }
}

/// **Two windows in one wall, one beside the other**, which a tube leaves
/// that begins and ends in the bar, and four by two tubes.
///
/// *Red where* holes at the same heights are taken for one.
#[test]
fn a_wall_holds_windows_side_by_side() {
    let (wide, thin) = (1.95e-3, 1.8e-3);
    for (hand, scene) in Windowed::both() {
        let tube = |over: (f64, f64)| {
            let bore = scene.tool(thin, (over.0 - 1.0, over.1 + 1.0));
            made("tube", || {
                topo::subtract(&scene.tool(wide, over), &bore, tol())
            })
            .body
        };
        let ring = |height: f64| within_bar(wide, height) - within_bar(thin, height);
        let t = std::time::Instant::now();
        eprintln!("PROBE {hand} beside");
        let low = tube((1.0, 2.0));
        let beside = square::made_holed(hand, || topo::subtract(&scene.bar, &low, tol()));
        eprintln!("PROBE {hand} beside made {:?}", t.elapsed());
        topo::validate_geometric(&beside.body, tol()).unwrap();
        eprintln!("PROBE {hand} tier3 {:?}", t.elapsed());
        let r = topo::validate_pseudomanifold(&beside.body, beside.contacts(), tol());
        eprintln!("PROBE {hand} census {:?} {:?}", t.elapsed(), r.is_ok());
        let want = Windowed::WHOLE - ring(1.0);
        stands_holed(&format!("{hand}: beside"), &beside, want, (4, 4));
        eprintln!("PROBE {hand} beside stands {:?}", t.elapsed());
        let four = then(hand, &beside, &tube((3.0, 4.5)));
        eprintln!("PROBE {hand} four made {:?}", t.elapsed());
        let want = Windowed::WHOLE - ring(2.5);
        stands_holed(&format!("{hand}: four"), &four, want, (4, 8));
        eprintln!("PROBE {hand} four stands {:?}", t.elapsed());
    }
}

/// **A wall with a window in it is cut again**: square to the axis, through
/// the window and clear of it, and by a cylinder that runs out of an end.
#[test]
fn a_wall_with_a_window_in_it_is_cut_again() {
    let radius = 1.9e-3;
    for (hand, scene) in Windowed::both() {
        let first = scene.cut(hand, radius, (1.0, 2.0));
        for (what, tool, want, holes) in [
            (
                "through it",
                scene.tool(4.0e-3, (1.5, 9.0)),
                1.5e-3 * Windowed::ACROSS - within_bar(radius, 0.5),
                0,
            ),
            (
                "past it",
                scene.tool(4.0e-3, (2.5, 9.0)),
                2.5e-3 * Windowed::ACROSS - within_bar(radius, 1.0),
                2,
            ),
            (
                "out of an end",
                scene.tool(radius, (4.0, 9.0)),
                Windowed::WHOLE - within_bar(radius, 3.0),
                2,
            ),
        ] {
            let what = format!("{hand}: {what}");
            let left = square::made_holed(&what, || topo::subtract(&first.body, &tool, tol()));
            stands_holed(&what, &left, want, (4, holes));
        }
    }
}

#[test]
fn zz_probe_long() {
    for length in [10.0e-3, 50.0e-3, 100.0e-3] {
        let pose = Pose::upright();
        let bar = square_bar(&pose, (10.0e-3, length), Windowed::SIDES);
        let t0 = std::time::Instant::now();
        let cut = topo::subtract(&bar, &pose.bar(1.9e-3, (1.0e-3, 2.0e-3)), tol());
        let a = t0.elapsed();
        let run = topo::subtract(&bar, &pose.bar(1.9e-3, (-1.0e-3, 2.0e-3)), tol());
        let b = t0.elapsed() - a;
        eprintln!(
            "PROBE {length}: window {a:?} {:?}; run out {b:?} {:?}",
            cut.map(|_| ()).err(),
            run.map(|_| ()).err()
        );
    }
}
