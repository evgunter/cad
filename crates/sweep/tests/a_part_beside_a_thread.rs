//! **A part that stands beside a thread, clear of it, and inside the corner
//! of its box** (`topo::boolean`'s operand gate): a step, a second thread, a
//! dimple, a countersink, a post inside the hole. Each cuts with no general
//! reading of a wall and holds its volume in closed form, and one that meets
//! the thread refuses.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

test_utils::gated_to![
    "crates/geom/src/cover.rs",
    "crates/geom/src/surfaces/screw_fit/stand.rs",
    "crates/geom-brep/src/screw_stand.rs",
    "crates/topo/src/cover.rs",
    "crates/topo/src/census/depth_gap.rs",
    "crates/topo/src/census/face_pair.rs",
    "crates/topo/src/boolean/reduce.rs",
    "crates/sweep/tests/screw_walls_cut_square.rs",
    "crates/sweep/tests/sections_swept_along_a_screw.rs",
];

use core::f64::consts::{PI, TAU};

use geom_core::{Band, Point3, Vec3};
use profile::{ConstructedProfile, Start, start};
use test_utils::fuzz;
use topo::{
    AtRestBody, BooleanBody, BooleanError, BooleanResult, PairRefusalSite, SolidContainment,
};

use super::screw_walls_cut_square::{Pose, made, stands_walls};
use super::sections_swept_along_a_screw::{DEPTH, P, R, axis, m6_climb, p2, tol};

const MM: f64 = 1.0e-3;

impl Pose {
    /// This pose, its axis moved by `(x, y)` in the plane square to it.
    fn aside(&self, (x, y): (f64, f64)) -> Self {
        Self {
            o: self.o + self.u * x + self.v * y,
            ..*self
        }
    }

    /// The outline through `at`, in the plane square to the axis, lifted over
    /// `(from, to)`.
    pub(super) fn prism(&self, at: &[(f64, f64)], (from, to): (f64, f64)) -> AtRestBody<f64> {
        let mut path = start(p2(at[0].0, at[0].1))
            .line_to(p2(at[1].0, at[1].1), tol())
            .unwrap();
        for &(x, y) in &at[2..] {
            path = path.line_to(p2(x, y), tol()).unwrap();
        }
        let outline = path.line_to(Start, tol()).unwrap();
        let profile = ConstructedProfile::new(self.square(from), vec![outline.into()]);
        self.lifted(profile, to - from)
    }

    /// The box `x` by `y` by `z`.
    fn block(&self, x: (f64, f64), y: (f64, f64), z: (f64, f64)) -> AtRestBody<f64> {
        self.prism(&[(x.0, y.0), (x.1, y.0), (x.1, y.1), (x.0, y.1)], z)
    }

    /// The outline through `at`, in the plane that holds the axis, turned
    /// about the axis.
    fn turned(&self, at: &[(f64, f64)]) -> AtRestBody<f64> {
        let mut path = start(p2(at[0].0, at[0].1))
            .line_to(p2(at[1].0, at[1].1), tol())
            .unwrap();
        for &(x, y) in &at[2..] {
            path = path.line_to(p2(x, y), tol()).unwrap();
        }
        let outline = path.line_to(Start, tol()).unwrap();
        let profile = ConstructedProfile::new(self.along(0.0), vec![outline.into()])
            .validate(tol())
            .unwrap();
        sweep::revolve(&profile, axis(0.0), sweep::Revolution::Full, tol())
            .unwrap()
            .body
    }
}

const START: (f64, f64) = (0.1 * P, 1.0);

/// How many walls of a screw `thread` has, which a cut beside it keeps.
fn walls(thread: &AtRestBody<f64>) -> usize {
    (thread.faces())
        .filter(|&(f, _)| thread.face_surface(f).unwrap().screw().is_some())
        .count()
}

/// A plate one climb thick whose step, two climbs more, fills `x > at` and
/// `y < -at`.
fn stepped(pose: &Pose, at: f64) -> (BooleanBody<f64>, f64) {
    let (a, o) = (5.0 * MM, 6.0 * MM);
    let plate = pose.block((-a, a), (-a, a), (0.0, 3.0 * P));
    let notch = [(-o, -o), (at, -o), (at, -at), (o, -at), (o, o), (-o, o)];
    let notch = pose.prism(&notch, (P, 4.0 * P));
    let volume = 4.0 * a * a * P + (a - at).powi(2) * 2.0 * P;
    (
        made("step", || topo::subtract(&plate, &notch, tol())),
        volume,
    )
}

fn poses() -> [(&'static str, Pose); 2] {
    [("upright", Pose::upright()), ("leaning", Pose::leaning())]
}

/// *Red where* the gate, the sweep or the section certificate reads the
/// step's side by its plane, which crosses the thread, or by the thread's box.
#[test]
fn a_step_in_the_corner_of_a_threads_box_is_cut_beside() {
    for (what, pose) in poses() {
        let (part, solid) = stepped(&pose, 2.3 * MM);
        let tap = pose.thread(START, (-0.6 * P, 2.4 * P));
        let cut = made(what, || topo::subtract(&part.body, &tap, tol()));
        stands_walls(what, &cut, solid - m6_climb(), walls(&tap));
    }
}

/// Two taps whose threads stand 0.08 mm clear of each other and whose boxes
/// overlap by 1.7 mm each way, cut one after the other from one plate. *Red
/// where* a wall is read against another by their boxes.
#[test]
fn two_taps_side_by_side_are_cut_from_one_plate() {
    for (what, pose) in poses() {
        let (lo, hi, by) = (-5.0 * MM, 9.3 * MM, 4.3 * MM);
        let plate = pose.block((lo, hi), (lo, hi), (0.0, P));
        let over = (-0.6 * P, 1.6 * P);
        let first = pose.thread(START, over);
        let second = pose.aside((by, by)).thread((0.7 * P, -1.0), over);
        let once = made(what, || topo::subtract(&plate, &first, tol()));
        let twice = made(what, || topo::subtract(&once.body, &second, tol()));
        let left = (hi - lo).powi(2) * P - 2.0 * m6_climb();
        stands_walls(what, &twice, left, 2 * walls(&first));
    }
}

/// A thread two climbs long is cut at 1.4, and a block stands a few ε past
/// where it used to end. Nothing of the thread is near, and nothing is taken.
/// *Red where* a face that is left of a wall is read by all of the wall.
#[test]
fn a_block_where_a_cut_thread_used_to_end_takes_nothing() {
    for (what, pose) in poses() {
        let thread = pose.thread(START, (0.0, 2.0 * P));
        let over = |from: f64| pose.plate((from, 3.0 * P));
        let cut = made(what, || topo::subtract(&thread, &over(1.4 * P), tol()));
        for by in [-5.0, 5.0] {
            let block = over(2.0 * P + by * tol().eps());
            let left = made(what, || topo::subtract(&cut.body, &block, tol()));
            stands_walls(what, &left, 1.4 * m6_climb(), walls(&thread));
        }
        // Where the wall does end now, the band still says nothing.
        let block = over(1.4 * P + 5.0 * tol().eps());
        let near = topo::subtract(&cut.body, &block, tol());
        assert!(near.is_err(), "{what}: {near:?}");
    }
}

/// A thread and a tapped plate, each cut in two by a slab through its middle,
/// are checked whole. *Red where* two walls about one axis are not read along
/// it, by the heights that each piece keeps.
#[test]
fn a_thread_and_its_hole_cut_in_two_are_checked_whole() {
    for ((what, pose), turns) in poses().into_iter().zip([3.0, 1.0]) {
        let high = turns * P;
        let wide = (-6.0 * MM, 6.0 * MM);
        let slab = pose.block(wide, wide, (0.4 * high, 0.6 * high));
        let in_two = |body: &AtRestBody<f64>, whole: f64| {
            let cut = made(what, || topo::subtract(body, &slab, tol()));
            stands_walls(what, &cut, 0.8 * whole, 2 * walls(body));
        };
        let thread = pose.thread(START, (0.0, high));
        in_two(&thread, turns * m6_climb());
        let tap = pose.thread(START, (-0.6 * P, high + 0.6 * P));
        let plate = pose.plate((0.0, high));
        let plate = made(what, || topo::subtract(&plate, &tap, tol()));
        in_two(&plate.body, 1.0e-4 * high - turns * m6_climb());
    }
}

/// Two threads that lean past each other, 0.1 mm apart where they are nearest,
/// take nothing off each other. *Red where* two walls are not read along the
/// normal of their two axes: about either axis alone, the other wall comes
/// nearer than it does.
#[test]
fn a_thread_that_leans_past_another_is_clear_of_it() {
    for (what, pose) in poses() {
        let (lean, turns) = (0.5_f64, 2.0);
        let aside = pose.aside((2.0 * R + 0.1 * MM, 0.0));
        let w = pose.w * lean.cos() + pose.v * lean.sin();
        let half = turns / 2.0 * P;
        let other = Pose {
            o: aside.o + pose.w * half - w * half,
            u: pose.u,
            v: w.cross(pose.u),
            w,
        };
        let over = (0.0, turns * P);
        let (thread, other) = (pose.thread(START, over), other.thread(START, over));
        let left = made(what, || topo::subtract(&thread, &other, tol()));
        stands_walls(what, &left, turns * m6_climb(), walls(&thread));
    }
}

/// A countersink 0.3 mm beside the tap, and a ball 0.1 mm beside a thread that
/// takes nothing off it. *Red where* the scan of what a ball may reach takes
/// every fitted wall for one that it may.
#[test]
fn a_round_face_in_the_corner_of_a_threads_box_is_cut_beside() {
    let (what, pose) = ("leaning", Pose::leaning());
    let (a, over) = (7.0 * MM, (-0.6 * P, 1.6 * P));
    let aside = pose.aside((3.0 * MM, 3.0 * MM));
    let (wide, deep) = (0.9 * MM, 0.5 * MM);
    let past = 0.2 * MM;
    // The countersink runs `past` the top at its own slope.
    let sink = [
        (0.0, P - deep),
        (wide * (1.0 + past / deep), P + past),
        (0.0, P + past),
    ];
    let gone = PI * wide * wide * deep / 3.0;
    let plate = pose.block((-a, a), (-a, a), (0.0, P));
    let sunk = made(what, || topo::subtract(&plate, &aside.turned(&sink), tol()));
    let tap = pose.thread(START, over);
    let cut = made(what, || topo::subtract(&sunk.body, &tap, tol()));
    stands_walls(what, &cut, 4.0 * a * a * P - gone - m6_climb(), walls(&tap));
    let thread = pose.thread(START, (0.0, P));
    let (size, off) = (2.0 * MM, (R + 2.1 * MM) * 0.5_f64.sqrt());
    let beside = ball(pose.aside((off, off)).o + pose.w * (0.5 * P), size);
    let left = made(what, || topo::subtract(&thread, &beside, tol()));
    stands_walls(what, &left, m6_climb(), walls(&thread));
}

/// A square post inside a tapped hole, clear of its root. *Red where* a wall
/// is read as all that its crest's cylinder holds.
#[test]
fn a_post_stands_inside_a_tapped_hole() {
    for (what, pose) in poses() {
        let a = 5.0 * MM;
        let plate = pose.block((-a, a), (-a, a), (0.0, P));
        let tap = pose.thread(START, (-0.6 * P, 1.6 * P));
        let holed = made(what, || topo::subtract(&plate, &tap, tol()));
        let w = 1.5 * MM;
        let post = pose.block((-w, w), (-w, w), (0.2 * P, 0.8 * P));
        let both = made(what, || topo::union(&holed.body, &post, tol()));
        let want = 4.0 * a * a * P - m6_climb() + 4.0 * w * w * 0.6 * P;
        stands_walls(what, &both, want, walls(&tap));
    }
}

fn refuses_the_wall(what: &str, got: Result<BooleanResult<f64>, BooleanError>) {
    match got {
        Err(BooleanError::CurvedPairUnsupported {
            site: PairRefusalSite::ScrewStand(_),
            ..
        }) => {}
        other => panic!("{what}: {other:?}"),
    }
}

/// A step that reaches the crest's cylinder, and a second tap that reaches
/// the first, refuse as they did. *Red where* clear is said of two that meet.
#[test]
fn a_step_and_a_second_tap_that_meet_the_thread_refuse() {
    for (what, pose) in poses() {
        let (part, _) = stepped(&pose, 2.0 * MM);
        let tap = pose.thread(START, (-0.6 * P, 2.4 * P));
        refuses_the_wall(what, topo::subtract(&part.body, &tap, tol()));

        let plate = pose.block((-5.0 * MM, 9.0 * MM), (-5.0 * MM, 9.0 * MM), (0.0, P));
        let once = made(what, || topo::subtract(&plate, &tap, tol()));
        let second = pose.aside((3.6 * MM, 3.6 * MM));
        let second = second.thread(START, (-0.6 * P, 1.6 * P));
        refuses_the_wall(what, topo::subtract(&once.body, &second, tol()));
    }
}

/// A direction with nothing to do with the thread's.
fn any_direction(rng: &mut fuzz::Rng) -> Vec3<f64> {
    loop {
        let v = [(); 3].map(|()| rng.range(-1.0, 1.0));
        let v = Vec3::new(v[0], v[1], v[2]);
        if (0.01..=1.0).contains(&v.norm_squared()) {
            return v.normalize();
        }
    }
}

fn ball(centre: Point3<f64>, radius: f64) -> AtRestBody<f64> {
    use sweep::test_support::{at_rest, ball_poled_z};
    at_rest(
        &ball_poled_z(radius, centre - Point3::origin(), tol()),
        tol(),
    )
}

/// A pose about `o` turned anyhow.
fn any_pose(rng: &mut fuzz::Rng, o: Point3<f64>) -> Pose {
    let w = any_direction(rng);
    let u = any_direction(rng);
    let u = (u - w * u.dot(w)).normalize();
    Pose {
        o,
        u,
        v: w.cross(u),
        w,
    }
}

const TURNS: f64 = 2.0;

/// The `slide` and the hand of a thread over `[0, TURNS]` climbs.
fn any_start(rng: &mut fuzz::Rng) -> (f64, f64) {
    let hand = if rng.unit() < 0.5 { 1.0 } else { -1.0 };
    (rng.unit() * P, hand)
}

/// The middle of the crest and of the root, in climbs from where the outline
/// starts.
const CREST: f64 = 0.0625;
const ROOT: f64 = 0.5625;

/// Where round the axis a thread has `phase` of its outline at height `h`.
fn azimuth((slide, hand): (f64, f64), phase: f64, h: f64) -> f64 {
    hand * TAU * ((h - slide) / P - phase)
}

/// What the hunts below take for known, held against the body: well under
/// the crest's middle is the thread's, and past the root's is not.
fn outline_is_where_it_is_said(pose: &Pose, begun: (f64, f64), thread: &AtRestBody<f64>) {
    let (band, h, hair) = (Band::linear(tol()).unwrap(), 0.9 * P, 0.05 * MM);
    for (phase, reach, want) in [
        (CREST, R - hair, SolidContainment::In),
        (ROOT, R - DEPTH + hair, SolidContainment::Out),
    ] {
        let by = azimuth(begun, phase, h);
        let q = pose.o + pose.w * h + (pose.u * by.cos() + pose.v * by.sin()) * reach;
        let side = topo::point_in_solid(thread, q, band, tol()).unwrap();
        assert_eq!(side, want, "phase {phase}. {}", fuzz::replay());
    }
}

/// How far a part stands off a thread, under nought where it reaches in: from
/// a small part of the tolerance to well past it, more often clear than not.
fn any_gap(rng: &mut fuzz::Rng) -> f64 {
    let least = 0.03 * tol().eps();
    if rng.unit() < 0.4 {
        -rng.log_uniform(least, 2.0 * MM)
    } else {
        rng.log_uniform(least, 0.3 * MM)
    }
}

/// How far from its axis a thread reaches at the azimuth `by` and height `h`,
/// by its outline.
pub(super) fn reach((slide, hand): (f64, f64), by: f64, h: f64) -> f64 {
    let phase = ((h - slide) / P - hand * by / TAU).rem_euclid(1.0);
    let down = if phase <= 0.125 {
        0.0
    } else if phase <= 0.4375 {
        (phase - 0.125) / 0.3125
    } else if phase <= 0.6875 {
        1.0
    } else {
        (1.0 - phase) / 0.3125
    };
    R - DEPTH * down
}

/// Where `q` stands about the axis of `pose`: how far off it, and how far a
/// thread over `[0, TURNS]` climbs that begins as `begun` reaches there, nought
/// past its ends.
fn beside_the_outline(pose: &Pose, begun: (f64, f64), q: Point3<f64>) -> (f64, f64) {
    let q = q - pose.o;
    let (x, y, h) = (q.dot(pose.u), q.dot(pose.v), q.dot(pose.w));
    let within = (0.0..=TURNS * P).contains(&h);
    let reach = if within {
        reach(begun, y.atan2(x), h)
    } else {
        0.0
    };
    (x.hypot(y), reach)
}

fn volume(body: &AtRestBody<f64>) -> f64 {
    let at = topo::test_support::pinned_resolution(tol());
    let read = topo::mass_properties(body, tol(), at).unwrap();
    let (lo, hi) = (read.met().unwrap().enclosure().volume.unwrap()).pair();
    f64::midpoint(lo, hi)
}

/// Whether the Boolean says that `a` and `part` hold nothing in common, which
/// two that share a point, `gap` under nought, never do. Where it says that
/// they share something, with no edge of one met by the other, that is all of
/// the part: each vertex of it is `inside` the thread's own outline.
fn judge(
    what: &str,
    gap: f64,
    a: &AtRestBody<f64>,
    part: &AtRestBody<f64>,
    inside: impl Fn(Point3<f64>) -> bool,
) -> bool {
    let said = topo::intersect(a, part, tol());
    let replay = fuzz::replay();
    match said {
        Ok(BooleanResult::Empty) => {
            assert!(gap > 0.0, "{what}, {gap:e} m: said to be clear. {replay}");
            true
        }
        Ok(BooleanResult::Body(shared)) => {
            let (got, all) = (volume(&shared.body), volume(part));
            let held = part.vertex_points().all(|(_, q)| inside(q));
            assert!(
                held && (got - all).abs() <= 1.0e-6 * all,
                "{what}, {gap:e} m: {got:e} of {all:e}. {replay}"
            );
            false
        }
        Err(_) => false,
    }
}

/// **Clear is never said of a thread and a part that reach into each other.**
/// A ball, a block, a frustum or a second thread, turned anyhow, is set with
/// the point of it that is nearest the thread's axis a known gap outside the
/// middle of the crest, or inside it. The crest's cylinder is convex, and all
/// that lies under its middle is the thread's, so the sign of the gap says
/// whether the two meet.
#[test]
fn nothing_that_reaches_into_a_crest_is_said_to_be_clear() {
    let mut rng = fuzz::start("crest");
    let mut clear = [0; 4];
    for _ in 0..fuzz::scaled(3) {
        let o = Point3::origin() + any_direction(&mut rng) * rng.range(0.0, 0.1);
        let pose = any_pose(&mut rng, o);
        let begun = any_start(&mut rng);
        let thread = pose.thread(begun, (0.0, TURNS * P));
        outline_is_where_it_is_said(&pose, begun, &thread);
        for round in 0..16 {
            let h = rng.range(0.4, 1.6) * P;
            let out = azimuth(begun, CREST, h);
            let n = pose.u * out.cos() + pose.v * out.sin();
            let gap = any_gap(&mut rng);
            let at = pose.o + pose.w * h + n * (R + gap);
            let size = rng.range(0.5, 6.0) * MM;
            let (what, part) = match round % 4 {
                0 => ("a ball", ball(at + n * size, size)),
                1 => ("a block", block_above(&mut rng, at, n, size)),
                2 => ("a frustum", frustum_above(&mut rng, at, n, size)),
                _ => {
                    // Leaned about the line between the two axes, its crest's
                    // middle on that line.
                    let lean = rng.range(-1.2, 1.2);
                    let w = pose.w * lean.cos() + n.cross(pose.w) * lean.sin();
                    let middle = TURNS / 2.0 * P;
                    let other = Pose {
                        o: at + n * R - w * middle,
                        u: -n,
                        v: w.cross(-n),
                        w,
                    };
                    let begun = ((middle - CREST * P).rem_euclid(P), begun.1);
                    ("a thread", other.thread(begun, (0.0, TURNS * P)))
                }
            };
            clear[round % 4] += usize::from(judge(what, gap, &thread, &part, |q| {
                let (off, reach) = beside_the_outline(&pose, begun, q);
                off < reach
            }));
        }
    }
    println!("clear: {clear:?}");
}

/// A block turned anyhow whose corner at `at` is its least along `n`.
fn block_above(rng: &mut fuzz::Rng, at: Point3<f64>, n: Vec3<f64>, size: f64) -> AtRestBody<f64> {
    let pose = any_pose(rng, at);
    let half = [(); 3].map(|()| size * rng.range(0.2, 1.0));
    let to_middle = |a: Vec3<f64>, x: f64| a * (x * a.dot(n).signum());
    let [x, y, z] = half;
    let o = at + to_middle(pose.u, x) + to_middle(pose.v, y) + to_middle(pose.w, z);
    let [x, y, z] = half.map(|x| (-x, x));
    Pose { o, ..pose }.block(x, y, z)
}

/// A frustum turned anyhow whose rim's point at `at` is its least along `n`.
fn frustum_above(rng: &mut fuzz::Rng, at: Point3<f64>, n: Vec3<f64>, tall: f64) -> AtRestBody<f64> {
    let pose = any_pose(rng, at);
    // No radius is in a coarse band of the other.
    let wide = tall * rng.range(0.2, 1.0);
    let thin = wide * rng.range(0.1, 0.8);
    let (foot, head) = if rng.unit() < 0.5 {
        (wide, thin)
    } else {
        (thin, wide)
    };
    let down = (pose.w * pose.w.dot(n) - n).normalize();
    let rims = [down * foot, pose.w * tall + down * head];
    let least = (rims.into_iter())
        .min_by(|a, b| a.dot(n).total_cmp(&b.dot(n)))
        .unwrap();
    let o = at - least;
    Pose { o, ..pose }.turned(&[(0.0, 0.0), (foot, 0.0), (head, tall), (0.0, tall)])
}

/// The same inside a threaded ring: a ball, or a block whose corner that is
/// farthest from the axis stands a known gap short of the middle of the root,
/// or past it. All that lies past the root there is the ring's.
#[test]
fn nothing_that_reaches_into_a_root_is_said_to_be_clear() {
    let mut rng = fuzz::start("root");
    let mut clear = [0; 2];
    for _ in 0..fuzz::scaled(1) {
        let o = Point3::origin() + any_direction(&mut rng) * rng.range(0.0, 0.1);
        let pose = any_pose(&mut rng, o);
        let begun = any_start(&mut rng);
        let past = 0.5 * P;
        let tap = pose.thread((begun.0, begun.1), (-past, TURNS * P + past));
        let begun = (begun.0 - past, begun.1);
        outline_is_where_it_is_said(&pose, begun, &tap);
        let ring = pose.bar(4.0 * MM, (0.0, TURNS * P));
        let die = made("die", || topo::subtract(&ring, &tap, tol()));
        for round in 0..24 {
            let gap = any_gap(&mut rng).clamp(-MM, 0.3 * MM);
            let root = R - DEPTH - gap;
            let h = rng.range(0.8, 1.2) * P;
            let turned = |by: f64, h: f64| Pose {
                o: pose.o + pose.w * h,
                u: pose.u * by.cos() + pose.v * by.sin(),
                v: pose.v * by.cos() - pose.u * by.sin(),
                w: pose.w,
            };
            let (what, part) = if round % 2 == 0 {
                let size = rng.range(0.1, 0.95) * root;
                let at = turned(azimuth(begun, ROOT, h), h);
                ("a ball", ball(at.o + at.u * (root - size), size))
            } else {
                (
                    "a block",
                    block_within(&mut rng, root, |corner| {
                        turned(azimuth(begun, ROOT, h + corner.1) - corner.0, h)
                    }),
                )
            };
            clear[round % 2] += usize::from(judge(what, gap, &die.body, &part, |q| {
                let (off, reach) = beside_the_outline(&pose, begun, q);
                (reach..4.0 * MM).contains(&off) && reach > 0.0
            }));
        }
    }
    println!("clear: {clear:?}");
}

/// A block turned anyhow whose corner farthest from an axis stands `reach`
/// from it, in the pose that `place` gives for where that corner is: its
/// azimuth and its height.
fn block_within(
    rng: &mut fuzz::Rng,
    reach: f64,
    place: impl Fn((f64, f64)) -> Pose,
) -> AtRestBody<f64> {
    let [a, b, c] = {
        let p = any_pose(rng, Point3::origin());
        [p.u, p.v, p.w]
    };
    let [x, y, z] = [(); 3].map(|()| rng.range(0.05, 0.35) * MM);
    let corners: Vec<_> = (0..8_u8)
        .map(|k| {
            let side = |i: u8, x: f64| if k >> i & 1 == 0 { x } else { -x };
            a * side(0, x) + b * side(1, y) + c * side(2, z)
        })
        .collect();
    let farthest = |t: f64| {
        let corners = corners.iter().map(|q| *q + Vec3::new(t, 0.0, 0.0));
        corners
            .max_by(|p, q| p.x.hypot(p.y).total_cmp(&q.x.hypot(q.y)))
            .unwrap()
    };
    let (mut near, mut far) = (0.0, reach);
    for _ in 0..80 {
        let t = f64::midpoint(near, far);
        let q = farthest(t);
        if q.x.hypot(q.y) < reach {
            near = t;
        } else {
            far = t;
        }
    }
    let q = farthest(near);
    let at = place((q.y.atan2(q.x), q.z));
    let world = |v: Vec3<f64>| at.u * v.x + at.v * v.y + at.w * v.z;
    let block = Pose {
        o: at.o + at.u * near,
        u: world(a),
        v: world(b),
        w: world(c),
    };
    block.block((-x, x), (-y, y), (-z, z))
}
