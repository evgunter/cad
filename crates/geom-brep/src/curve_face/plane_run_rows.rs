//! **A circle's or an ellipse's run against a plane**, read where it stands
//! highest and lowest (`carrier_distance::at_the_crests`): against the points
//! of the run themselves, and against the walk of its pieces that read it
//! before (`carrier_distance::walk_pieces`).
//!
//! Every distance is a multiple of the session band, so the rows read the
//! same question at each ε row.

#![allow(clippy::unwrap_used, clippy::panic)]

use geom::Curve3;
use geom_core::{Band, Decide, Interval, Point3, Real, Size, Tol, Vec3};
use test_utils::fuzz::{self, Rng};

use super::carrier_distance::{
    Between, EndRunRead, MedialDistance, Nearest, Root, at_the_crests, between, walk_pieces,
};
use super::run_question_rows::{boxed, recorded};

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

/// The nearest of a plane to `q`, which is `dist` off it along `normal`.
fn off<T: Real>(q: Point3<T>, dist: T, normal: Vec3<T>) -> Option<Nearest<T>> {
    Some(Nearest::at((dist, q - normal * dist, normal)))
}

/// A conic about the world's origin in the plane `x, y`, and a plane near it:
/// its unit normal and how far the origin stands over it.
#[derive(Clone, Copy, Debug)]
struct Pose {
    semi: (f64, f64),
    normal: [f64; 3],
    height: f64,
    run: (f64, f64),
}

impl Pose {
    fn conic<T: Real>(&self) -> Curve3<T> {
        let [a, b] = [self.semi.0, self.semi.1].map(|x| Size::fixture(T::from_f64(x)));
        let frame = geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x());
        if self.semi.0 == self.semi.1 {
            Curve3::Circle(geom::Circle::new(frame, a))
        } else {
            Curve3::Ellipse(geom::Ellipse::new(frame, a, b))
        }
    }

    /// The distance from the plane, which stands `moved` lower.
    fn dist<T: Real>(&self, moved: T) -> impl Fn(Point3<T>) -> Option<Nearest<T>> {
        let [x, y, z] = self.normal.map(T::from_f64);
        let (n, height) = (Vec3::new(x, y, z), T::from_f64(self.height) + moved);
        move |q| off(q, (q - Point3::origin()).dot(n) + height, n)
    }

    fn at_its_crests<T: Decide>(&self, moved: T, run: (T, T)) -> Between {
        let carrier = self.conic::<T>();
        let semi = carrier.conic().unwrap().semi_diameters();
        at_the_crests(self.dist(moved), &carrier, semi, run, band())
    }

    fn by_its_pieces(&self) -> Between {
        let (carrier, plane) = (self.conic(), MedialDistance::Unbounded);
        walk_pieces(self.dist(0.0), plane, &carrier, self.run, 64, band())
    }

    /// The farthest any of the run's points stands off the plane, its crests'
    /// among them.
    fn farthest(&self) -> f64 {
        let (c, dist) = (self.conic::<f64>(), self.dist(0.0));
        let (u, v) = c.conic().unwrap().semi_diameters();
        let n = Vec3::new(self.normal[0], self.normal[1], self.normal[2]);
        let crest = f64::atan2(v.dot(n), u.dot(n));
        let (lo, hi) = self.run;
        let crests = (-8..=8).map(|k| crest + f64::from(k) * core::f64::consts::PI);
        let drawn = (0..=64).map(|k| lo + (hi - lo) * f64::from(k) / 64.0);
        crests
            .filter(|t| (lo..=hi).contains(t))
            .chain(drawn)
            .map(|t| dist(c.eval(t)).unwrap().most)
            .fold(0.0, f64::max)
    }

    /// A pose near the band: the plane tilted from square to the conic's own
    /// down to a millionth, or its own, and set so that a crest or a point of the
    /// conic stands within a few bands of it.
    fn drawn(rng: &mut Rng) -> Self {
        let size = [0.01, 1.0, 100.0][rng.below(3)];
        let ratio = if rng.below(2) == 0 {
            1.0
        } else {
            rng.range(0.1, 1.0)
        };
        let semi = (size, size * ratio);
        let tilt = [
            0.0,
            1e-9,
            1e-6,
            1e-3,
            0.1,
            1.0,
            core::f64::consts::FRAC_PI_2,
        ][rng.below(7)];
        let (s, c) = f64::sin_cos(tilt);
        let (sa, ca) = f64::sin_cos(rng.range(-3.0, 3.0));
        let normal = [s * ca, s * sa, c];
        let swing = f64::hypot(semi.0 * normal[0], semi.1 * normal[1]);
        let crest = f64::atan2(semi.1 * normal[1], semi.0 * normal[0]);
        let (lo, hi) = (band().zero() * 1e-2, band().escalate() * 10.0);
        let off = rng.log_uniform(lo, hi) * [-1.0, 1.0][rng.below(2)];
        // A point `at` past the crest set `off` the plane, the run about it.
        let at = [0.0, core::f64::consts::PI, rng.range(-3.0, 3.0)][rng.below(3)];
        let height = off - swing * f64::cos(at);
        let long = rng.log_uniform(1e-6, core::f64::consts::TAU);
        let from = crest + at - long * [0.0, 0.5, 1.0, rng.unit()][rng.below(4)];
        Self {
            semi,
            normal,
            height,
            run: (from, from + long),
        }
    }
}

/// **The three readings say what the run's points say**, on drawn poses within
/// a few bands of the plane: `Leaves` where a point stands past the band,
/// `Stays` where all are within its zero, and neither only where the farthest is
/// in its gap. The walk's own answers all stand, and where its budget ran out or
/// it stopped on a middle in the gap this one may decide.
///
/// Mutants: a crest always taken for the run's, one never, and the end's rise
/// with its rate's sign kept, each red.
#[test]
fn a_conics_run_on_a_plane_reads_as_its_points_do() {
    let mut rng = fuzz::start("a conic's run on a plane");
    let (zero, escalate) = (band().zero(), band().escalate());
    let mut moved = std::collections::BTreeMap::<String, usize>::new();
    let kind = |read: Between| match read {
        Between::Undecided(None) => "budget spent",
        Between::Undecided(Some(_)) => "in the gap",
        Between::Stays => "stays",
        Between::Leaves => "leaves",
    };
    for case in 0..fuzz::scaled(20_000) {
        let pose = Pose::drawn(&mut rng);
        let slack = 1e-14 * pose.semi.0 + 1e-3 * zero;
        let (far, read) = (pose.farthest(), pose.at_its_crests(0.0, pose.run));
        let label = || format!("case {case}: {pose:?}, {far:e} off; {}", fuzz::replay());
        match read {
            Between::Stays => assert!(far <= zero + slack, "{}", label()),
            Between::Leaves => assert!(far >= escalate - slack, "{}", label()),
            Between::Undecided(_) => {
                assert!(
                    far >= zero - slack && far <= escalate + slack,
                    "{}",
                    label()
                );
            }
        }
        let before = pose.by_its_pieces();
        if !matches!(before, Between::Undecided(_)) {
            assert_eq!(before, read, "{}", label());
        }
        *moved
            .entry(format!("{} -> {}", kind(before), kind(read)))
            .or_default() += 1;
    }
    println!("{moved:#?}");
}

/// **What is read over a box is true of every member**: the plane moves and the
/// run's ends move, and no member's points say otherwise. Which poses must answer
/// is `crest_box_rows`' table.
#[test]
fn a_conics_run_over_a_box_answers_for_every_member() {
    let mut rng = fuzz::start("a conic's run on a plane over a box");
    for case in 0..fuzz::scaled(5_000) {
        let pose = Pose::drawn(&mut rng);
        let slack = 1e-14 * pose.semi.0 + 1e-3 * band().zero();
        let wide = rng.log_uniform(1e-3, 1e3) * band().zero();
        let by = rng.log_uniform(1e-12, 0.1) * (pose.run.1 - pose.run.0);
        let about = |at: f64, by: f64| Interval::from_bounds(at - by, at + by);
        let run = (about(pose.run.0, by), about(pose.run.1, by));
        let read = pose.at_its_crests(about(0.0, wide), run);
        for _ in 0..4 {
            let mut member = pose;
            member.height += rng.range(-wide, wide);
            member.run = (
                pose.run.0 + rng.range(-by, by),
                pose.run.1 + rng.range(-by, by),
            );
            let far = member.farthest();
            let holds = match read {
                Between::Stays => far <= band().zero() + slack,
                Between::Leaves => far >= band().escalate() - slack,
                Between::Undecided(_) => true,
            };
            assert!(
                holds,
                "case {case}: {read:?}, a member {far:e} off: {member:?}; {}",
                fuzz::replay()
            );
        }
    }
}

/// An arc held on a point of its own, its centre as far as a semi-axis: its
/// height over a plane is `rise + p·(cos θ − 1) + q·sin θ`, `θ` from the anchor.
#[derive(Clone, Copy, Debug)]
struct FarArc {
    semi: (f64, f64),
    /// The anchor's anomaly from the principal direction.
    phase: f64,
    /// The plane's normal in the arc's frame, principal direction first.
    normal: [f64; 3],
    rise: f64,
    wave: (f64, f64),
    run: (f64, f64),
    /// The run's length in metres, about.
    long: f64,
}

impl FarArc {
    /// A run of a millimetre to a metre on an arc of a radius from 1e2 to 1e9,
    /// which bends away from the plane by a few bands, its crest or its trough
    /// within the run or beside it, and one point of it set off the plane.
    fn drawn(rng: &mut Rng) -> Self {
        let a = rng.log_uniform(1e2, 1e9);
        let b = a * [1.0, rng.range(0.1, 1.0)][rng.below(2)];
        let phase = [0.0, rng.range(-3.0, 3.0)][rng.below(2)];
        let (s0, c0) = f64::sin_cos(phase);
        let long = rng.log_uniform(1e-3, 1.0);
        let half = 0.5 * long / f64::hypot(a * s0, b * c0);
        let mid = half * rng.range(-4.0, 4.0);
        let crest = mid + half * [0.0, rng.range(-1.0, 1.0), rng.range(-3.0, 3.0)][rng.below(3)];
        let near = |rng: &mut Rng| {
            rng.log_uniform(band().zero() * 1e-2, band().escalate() * 10.0)
                * [-1.0, 1.0][rng.below(2)]
        };
        // The bend over the half run, as far as a unit normal reaches.
        let bend = near(rng) / (0.5 * half * half);
        let turned = |p: f64| {
            let q = p * f64::tan(crest);
            (q, [(p * c0 - q * s0) / a, (p * s0 + q * c0) / b])
        };
        let (_, [x, y]) = turned(bend);
        let p = bend / f64::hypot(x, y).max(1.0);
        let (q, [x, y]) = turned(p);
        let normal = [x, y, (1.0 - x * x - y * y).max(0.0).sqrt()];
        let run = (mid - half, mid + half);
        let at = [run.0, run.1, crest, mid][rng.below(4)];
        let mut arc = Self {
            semi: (a, b),
            phase,
            normal,
            rise: 0.0,
            wave: (p, q),
            run,
            long,
        };
        arc.rise = near(rng) - arc.height(at);
        arc
    }

    /// The height at `t`, no term of it of the radius's size.
    fn height(&self, t: f64) -> f64 {
        let (p, q) = self.wave;
        self.rise - 2.0 * p * f64::sin(0.5 * t).powi(2) + q * f64::sin(t)
    }

    /// The farthest off the plane that the run goes.
    fn farthest(&self) -> f64 {
        let (lo, hi) = self.run;
        let crest = f64::atan(self.wave.1 / self.wave.0);
        (0..=64)
            .map(|k| lo + (hi - lo) * f64::from(k) / 64.0)
            .chain([crest].into_iter().filter(|t| (lo..=hi).contains(t)))
            .map(|t| self.height(t).abs())
            .fold(0.0, f64::max)
    }

    /// The run at its crests, and by its pieces.
    fn read(&self) -> [Between; 2] {
        let frame = geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x());
        let semi = (Size::fixture(self.semi.0), Size::fixture(self.semi.1));
        let phase = (self.phase.cos(), self.phase.sin());
        let c = Curve3::Ellipse(geom::Ellipse::anchored_at(frame, semi, phase));
        let [x, y, z] = self.normal;
        let n = Vec3::new(x, y, z);
        let dist = |at: Point3<f64>| off(at, (at - Point3::origin()).dot(n) + self.rise, n);
        let semi = c.conic().unwrap().semi_diameters();
        [
            at_the_crests(dist, &c, semi, self.run, band()),
            walk_pieces(dist, MedialDistance::Unbounded, &c, self.run, 64, band()),
        ]
    }
}

/// **A far centre costs a run no digits**: an arc held on its own point, of a
/// radius up to 1e9, reads as its points do, to a rounding of the run's length
/// and not of the radius. Every definite answer of the walk stands.
///
/// Mutants: the crest's height over the middle as a difference of the swing and
/// the wave, and the end's as `here·(cos h − 1)`, each red.
#[test]
fn a_far_arcs_run_reads_as_its_points_do() {
    let mut rng = fuzz::start("a far arc's run on a plane");
    let (zero, escalate) = (band().zero(), band().escalate());
    let mut wrong = Vec::new();
    for case in 0..fuzz::scaled(20_000) {
        let arc = FarArc::drawn(&mut rng);
        let slack = 2e-15 * arc.long + 1e-3 * zero;
        let (far, [read, before]) = (arc.farthest(), arc.read());
        let holds = match read {
            Between::Stays => far <= zero + slack,
            Between::Leaves => far >= escalate - slack,
            Between::Undecided(_) => far >= zero - slack && far <= escalate + slack,
        };
        let stands = matches!(before, Between::Undecided(_)) || before == read;
        if !(holds && stands) {
            wrong.push(format!(
                "case {case}: {arc:?}, {far:e} off: {read:?}, by pieces {before:?}"
            ));
        }
    }
    let shown = &wrong[..wrong.len().min(4)];
    assert!(
        wrong.is_empty(),
        "{} wrong: {shown:#?}; {}",
        wrong.len(),
        fuzz::replay()
    );
}

type Boxed = geom_core::Sym<Interval>;

/// `read`, of a length `p` about 0.3, `w` either way.
fn over<R>(w: f64, read: impl FnOnce(Boxed) -> R) -> R {
    let budget = geom_core::SymBudget {
        max_terms: 4096,
        max_degree: 128,
    };
    let (lo, hi) = (0.3 - w, 0.3 + w);
    let about = || {
        let symbol = geom_core::ParamSymbol::new(test_utils::symbol_id("p"));
        read(Boxed::param_over(
            symbol,
            Interval::from_bounds(lo, hi),
            lo,
            hi,
        ))
    };
    geom_core::sym::with_session_rules(budget, geom_core::SymRules::shipped(), about).0
}

/// **A zero by form is still one, at every width of the box**: a run of a conic
/// in the plane that moves with it stays, and so does one of no length whose end
/// the plane is set through. A run on to the conic's other
/// crossing of that plane, both its ends on it by form, leaves. The walk of the
/// pieces says the same of the last two, and spends its budget on the first.
///
/// Mutant: the run not read as one piece first, red at the run of no length from
/// ±1e-3 on: its zero is lost in the choice between the crest and the end.
#[test]
fn a_run_on_a_moving_plane_reads_as_on_a_still_one() {
    let up = |z: Boxed| Point3::new(Boxed::zero(), Boxed::zero(), z);
    for w in [1e-6, 1e-3, 1e-2] {
        for b in [1.0, 0.6] {
            let both =
                |centre: Point3<Boxed>, axis: Vec3<Boxed>, height: Boxed, run: (Boxed, Boxed)| {
                    let frame = geom::Frame::new(centre, axis, Vec3::unit_x());
                    let semi = [1.0, b].map(|x| Size::fixture(Boxed::from_f64(x)));
                    let c = Curve3::Ellipse(geom::Ellipse::new(frame, semi[0], semi[1]));
                    let dist = |q: Point3<Boxed>| {
                        off(q, (q - up(height)).dot(Vec3::unit_z()), Vec3::unit_z())
                    };
                    let semi = c.conic().unwrap().semi_diameters();
                    [
                        at_the_crests(dist, &c, semi, run, band()),
                        walk_pieces(dist, MedialDistance::Unbounded, &c, run, 64, band()),
                    ]
                };
            let still = Boxed::from_f64;
            let level = over(w, |p| {
                both(up(p), Vec3::unit_z(), p, (still(0.2), still(2.9)))
            });
            assert_eq!(
                level,
                [Between::Stays, Between::Undecided(None)],
                "in the plane, ±{w}"
            );
            // The conic stands on its side, its point at `θ` `b·sin θ` high.
            let side = || Vec3::unit_y() * still(-1.0);
            let point = over(w, |p| {
                both(up(still(0.0)), side(), p.sin() * still(b), (p, p))
            });
            assert_eq!(point, [Between::Stays; 2], "at its end, ±{w}");
            let across = over(w, |p| {
                both(
                    up(still(0.0)),
                    side(),
                    p.sin() * still(b),
                    (p, Boxed::pi() - p),
                )
            });
            assert_eq!(
                across,
                [Between::Leaves; 2],
                "from crossing to crossing, ±{w}"
            );
        }
    }
}

/// **A box that holds the parallel pose reads as any other.** The plane is
/// level with the conic at one member and tilted either way at the rest, so the
/// crest has no one direction, and none is asked for. Set within the zero it
/// stays. Set past the band the whole turn leaves at every member, and is read so
/// where the tilt is as small and in the box to either side of the pose; over a
/// wide one about it the crest's place is open, and the run may be too. A whole
/// turn whose middle and ends are in the plane leaves by its crest alone.
///
/// Mutant: the crest never taken for the run's, red at that turn.
#[test]
fn a_box_about_the_parallel_pose_reads_as_its_members_do() {
    let (zero, escalate) = (band().zero(), band().escalate());
    let tilted = |b: f64, (rest, tilt): (f64, f64), height: f64, run: (f64, f64)| {
        over(1e-3, |p| {
            // `rest` at the box's middle, `tilt` more and less at its ends.
            let by =
                (p - Boxed::from_f64(0.3)) * Boxed::from_f64(tilt * 1e3) + Boxed::from_f64(rest);
            let n = Vec3::new(by, by * Boxed::from_f64(0.5), Boxed::one());
            let dist = |q: Point3<Boxed>| {
                off(
                    q,
                    (q - Point3::origin()).dot(n) + Boxed::from_f64(height),
                    n,
                )
            };
            let semi = [1.0, b].map(|x| Size::fixture(Boxed::from_f64(x)));
            let frame = geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x());
            let c = Curve3::Ellipse(geom::Ellipse::new(frame, semi[0], semi[1]));
            let semi = c.conic().unwrap().semi_diameters();
            let run = (Boxed::from_f64(run.0), Boxed::from_f64(run.1));
            at_the_crests(dist, &c, semi, run, band())
        })
    };
    let read = |b: f64, tilt: f64, height: f64, run| tilted(b, (0.0, tilt), height, run);
    let beside =
        |b: f64, tilt: f64, height: f64, run| tilted(b, (0.75 * tilt, 0.25 * tilt), height, run);
    let turn = (0.4, 0.4 + core::f64::consts::TAU);
    for b in [1.0, 0.3] {
        for run in [turn, (0.4, 0.5), (2.0, 5.5)] {
            assert_eq!(
                read(b, 0.2 * zero, 0.0, run),
                Between::Stays,
                "{b}, {run:?}"
            );
            // Members stay and members leave: neither.
            let neither = read(b, 1e-3, 0.0, run);
            assert!(
                matches!(neither, Between::Undecided(Some(_))),
                "{b}, {run:?}: {neither:?}"
            );
        }
        // A quarter turn past the crest the conic crosses the plane.
        let crossing = f64::atan2(0.5 * b, 1.0) + core::f64::consts::FRAC_PI_2;
        let about = (
            crossing - core::f64::consts::PI,
            crossing + core::f64::consts::PI,
        );
        for tilt in [-0.1, -10.0 * escalate, 10.0 * escalate, 0.1] {
            assert_eq!(
                beside(b, tilt, 0.0, about),
                Between::Leaves,
                "{b}, {tilt}, by its crest"
            );
        }
        for height in [-2.0 * escalate, 2.0 * escalate] {
            assert_eq!(
                read(b, 0.2 * zero, height, turn),
                Between::Leaves,
                "{b}, {height}"
            );
            for tilt in [1e-6, 1e-3, 0.1] {
                let wide = read(b, tilt, height, turn);
                assert_ne!(wide, Between::Stays, "{b}, {tilt}, {height}");
                // Either half of the box past its middle has its crest one way.
                for side in [-1.0, 1.0] {
                    let half = beside(b, side * tilt, height, turn);
                    assert_eq!(half, Between::Leaves, "{b}, {side}, {tilt}, {height}");
                }
            }
        }
    }
}

/// **A run whose bound as one piece is open leaves the record of one whose bound
/// holds it**: the one verdict of its answer and nothing open, over a box as at
/// its members. What the bound left open is on the record of the reading inside,
/// and decides nothing: the crests answer. A circle of radius 1, tilted, over a
/// plane that the box moves; its whole turn on the plane, its whole turn off it at
/// the crests alone, and a run too short to need them.
///
/// Mutant: an open bound read as one that holds, red at the turn that leaves.
#[test]
fn an_open_bound_stands_beside_no_answer() {
    use core::f64::consts::{FRAC_PI_2, TAU};
    // A band of its own, as the runs' heights are.
    let band = super::run_question_rows::band();
    fn posed<T: geom::StoresFoot>(
        tilt: f64,
        long: f64,
        x: T,
    ) -> (Curve3<T>, geom::Surface<T>, (T, T)) {
        let k = T::from_f64;
        let circle = Curve3::circle(
            Point3::new(k(0.0), k(0.0), x * k(1e-10)),
            Vec3::new(k(tilt), k(0.0), k(1.0)),
            Size::fixture(k(1.0)),
            Vec3::new(k(1.0), k(0.0), k(-tilt)),
        );
        let frame = geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x());
        let run = (k(FRAC_PI_2), k(FRAC_PI_2 + long));
        (circle, geom::Surface::Plane { frame }, run)
    }
    let (run_read, throughout) = (EndRunRead::Run.erased(), EndRunRead::Throughout.erased());
    for (tilt, long, says, open) in [
        (3e-10, TAU, Between::Stays, true),
        (2e-8, TAU, Between::Leaves, true),
        (3e-10, 1e-6, Between::Stays, false),
    ] {
        let label = format!("tilt {tilt}, {long} long");
        // Inside: whether the one piece's bound holds the run, at a member.
        let (circle, _, run) = posed::<f64>(tilt, long, 0.0);
        let semi = circle.conic().unwrap().semi_diameters();
        let dist = |q: Point3<f64>| off(q, q.z, Vec3::unit_z());
        let (_, inside) = recorded(|| at_the_crests(dist, &circle, semi, run, band));
        let bound_held = (inside.0.iter())
            .any(|(name, sign, _)| *name == run_read && *sign == geom_core::Sign::Zero);
        assert_eq!(bound_held, !open, "{label}: {inside:?}");

        let over = boxed(|x, _| {
            let (circle, plane, run) = posed(tilt, long, x);
            recorded(|| between(&plane, &circle, run, Root::Read, band))
        });
        assert_eq!(over.0, says, "{label}: {over:?}");
        assert!(over.1.1.is_empty(), "{label}: {over:?}");
        let names: Vec<_> = over.1.0.iter().map(|v| v.0).collect();
        assert_eq!(names, [throughout], "{label}");
        for x in [-1.0, 0.0, 1.0] {
            let (circle, plane, run) = posed::<f64>(tilt, long, x);
            let member = recorded(|| between(&plane, &circle, run, Root::Read, band));
            assert_eq!(member, over, "{label}, the member at {x}");
        }
    }
}

/// **An undecided run leaves all that it read open**: its middle on the plane and
/// its ends in the band's gap, so that the one piece's bound is in the gap and the
/// highest and lowest points are.
///
/// Mutant: what the bound leaves open is dropped from the record, red.
#[test]
fn an_undecided_run_on_a_plane_leaves_its_bound_open() {
    let circle = Curve3::circle(
        Point3::origin(),
        Vec3::new(1e-4, 0.0, 1.0),
        Size::fixture(1.0),
        Vec3::new(1.0, 0.0, -1e-4),
    );
    let frame = geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x());
    let middle = core::f64::consts::FRAC_PI_2;
    let (read, (_, open)) = recorded(|| {
        between(
            &geom::Surface::Plane { frame },
            &circle,
            (middle - 2e-5, middle + 2e-5),
            Root::Read,
            super::run_question_rows::band(),
        )
    });
    assert!(matches!(read, Between::Undecided(Some(_))), "{read:?}");
    for name in [EndRunRead::At, EndRunRead::Run] {
        assert!(open.contains(&name.erased()), "{name:?} in {open:?}");
    }
}

/// **A run undecided at its middle and at its crests is so on the middle's
/// reading**: a whole turn whose middle is in the gap and whose highest point is
/// deeper in it.
///
/// Mutant: the crests' reading given first, red.
#[test]
fn an_undecided_run_is_told_by_its_middle_first() {
    let band = super::run_question_rows::band();
    let circle = Curve3::circle(
        Point3::new(0.0, 0.0, 2e-9),
        Vec3::new(3e-9, 0.0, 1.0),
        Size::fixture(1.0),
        Vec3::new(1.0, 0.0, -3e-9),
    );
    let semi = circle.conic().unwrap().semi_diameters();
    let crossing = core::f64::consts::FRAC_PI_2;
    let run = (crossing, crossing + core::f64::consts::TAU);
    let read = at_the_crests(|q| off(q, q.z, Vec3::unit_z()), &circle, semi, run, band);
    let middle = circle.eval(geom::mid_param(run.0, run.1)).z;
    let told = geom_core::k_stats::decide(EndRunRead::At, geom_core::Margin::of(middle), band)
        .map_err(geom_core::Escalation::erased);
    assert_eq!(read, Between::Undecided(told.err()));
    assert_ne!(read, Between::Undecided(None));
}

#[test]
#[ignore = "ZZ"]
fn zz_bits() {
    let mut rng = fuzz::start("zz bits");
    let (mut n, mut moved, mut worst, mut said) = (0, 0, 0.0f64, 0);
    let mut one = |at: f64, u: f64, v: f64, run: (f64, f64)| {
        let mid = geom::mid_param(run.0, run.1);
        let (sin, cos) = Real::sin_cos(mid);
        let (here, rate) = (u * cos + v * sin, (v * cos - u * sin).abs());
        let swing = Real::sqrt(Real::powi(u, 2) + Real::powi(v, 2));
        let half = ((run.1 - run.0) * 0.5).min(core::f64::consts::PI);
        let (sh, ch) = Real::sin_cos(half * 0.5);
        for (at, here) in [(at, here), (-at, -here)] {
            let crest = geom::curves::conic::over_anchor(swing, here, rate);
            let end = 2.0 * sh * (rate * ch - here * sh);
            let near = rate * ch - (swing + here) * sh;
            let far = (swing - here) * ch - rate * sh;
            let past = if here <= 0.0 { far } else { near };
            let plain = if past <= 0.0 { crest } else { end };
            let most = 2.0 * sh * (rate + (-here).max(0.0) * sh);
            let held = plain.max(0.0).min(most);
            n += 1;
            if (at + plain).to_bits() != (at + held).to_bits() {
                moved += 1;
                worst = worst.max((plain - held).abs() / plain.abs().max(f64::MIN_POSITIVE));
                let read = |x: f64| (x.abs() <= band().zero(), x.abs() >= band().escalate());
                said += usize::from(read(at + plain) != read(at + held));
            }
        }
    };
    for _ in 0..200_000 {
        let p = Pose::drawn(&mut rng);
        let c = p.conic::<f64>();
        let (u, v) = c.conic().unwrap().semi_diameters();
        let nn = Vec3::new(p.normal[0], p.normal[1], p.normal[2]);
        let at = p.dist(0.0)(c.eval(geom::mid_param(p.run.0, p.run.1)))
            .unwrap()
            .least;
        one(at, u.dot(nn), v.dot(nn), p.run);
        let a = FarArc::drawn(&mut rng);
        one(
            a.height(geom::mid_param(a.run.0, a.run.1)),
            a.wave.0,
            a.wave.1,
            a.run,
        );
    }
    println!("BITS {n} readings, {moved} moved, worst {worst:e} of the rise, {said} answers");
}
