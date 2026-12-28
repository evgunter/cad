//! **A conic's run on a plane over boxes that move the plane, the tilt, the
//! radius, the centre and the run's ends**, one or two at once: against the
//! members, whole records included, and against the walk of the pieces.

#![allow(clippy::unwrap_used, clippy::panic)]

use std::collections::BTreeMap;

use geom::{Curve3, StoresFoot, Surface};
use geom_core::{Decide, Interval, Point3, Size, Vec3};
use test_utils::fuzz::{self, Rng};

use super::carrier_distance::{
    Between, MedialDistance, Nearest, Root, Run, RunReading, at_the_crests, between, distance,
    run_reading, walk_pieces,
};
use super::run_question_rows::{Record, band, boxed, recorded};

/// What a box moves: the plane's height, its tilt, the conic's size, its centre
/// along x, the run's root and its end.
const MOVED: usize = 6;

#[derive(Clone, Copy, Debug)]
struct Spec {
    semi: (f64, f64),
    tilt: f64,
    azimuth: f64,
    height: f64,
    run: (f64, f64),
    /// Each: by how much, and by which symbol.
    moves: [(f64, bool); MOVED],
}

impl Spec {
    fn posed<T: StoresFoot>(&self, x: T, y: T) -> (Curve3<T>, Surface<T>, (T, T)) {
        let k = T::from_f64;
        let by = |i: usize| {
            let (by, first) = self.moves[i];
            if by == 0.0 {
                k(0.0)
            } else {
                k(by) * if first { x } else { y }
            }
        };
        let tilt = if self.moves[1].0 == 0.0 {
            let (s, c) = self.tilt.sin_cos();
            (k(s), k(c))
        } else {
            (k(self.tilt) + by(1)).sin_cos()
        };
        let (sa, ca) = self.azimuth.sin_cos();
        let normal = Vec3::new(tilt.0 * k(ca), tilt.0 * k(sa), tilt.1);
        let seam = Vec3::new(tilt.1 * k(ca), tilt.1 * k(sa), k(0.0) - tilt.0);
        let plane = Surface::Plane {
            frame: geom::Frame::new(
                Point3::new(normal.x, normal.y, normal.z) + normal * (by(0) - k(1.0)),
                normal,
                seam,
            ),
        };
        let nz = self.tilt.cos();
        // The conic stands `height` off the still plane at its centre.
        let centre = if nz.abs() > 0.5 {
            Point3::new(by(3), k(0.0), k(self.height / nz))
        } else {
            let s = self.height / self.tilt.sin();
            Point3::new(k(s * ca) + by(3), k(s * sa), k(0.0))
        };
        let frame = geom::Frame::new(centre, Vec3::unit_z(), Vec3::unit_x());
        let grown = k(1.0) + by(2);
        let a = Size::fixture(k(self.semi.0) * grown);
        let b = Size::fixture(k(self.semi.1) * grown);
        let conic = if self.semi.0 == self.semi.1 {
            Curve3::Circle(geom::Circle::new(frame, a))
        } else {
            Curve3::Ellipse(geom::Ellipse::new(frame, a, b))
        };
        let run = (k(self.run.0) + by(4), k(self.run.1) + by(5));
        (conic, plane, run)
    }

    fn drawn(rng: &mut Rng) -> Self {
        let size = [0.01, 1.0, 100.0][rng.below(3)];
        let ratio = [1.0, rng.range(0.1, 1.0), rng.log_uniform(1e-6, 1.0)][rng.below(3)];
        let semi = (size, size * ratio);
        let tilt = [
            0.0,
            rng.log_uniform(1e-10, 1e-5),
            rng.log_uniform(1e-5, 1.0),
            core::f64::consts::FRAC_PI_2,
        ][rng.below(4)];
        let azimuth = [0.0, rng.range(-3.0, 3.0)][rng.below(2)];
        let (s, c) = tilt.sin_cos();
        let (sa, ca) = azimuth.sin_cos();
        let (u, v) = (semi.0 * s * ca, semi.1 * s * sa);
        let (swing, crest) = (u.hypot(v), v.atan2(u));
        let _ = c;
        let off = rng.log_uniform(1e-11, 1e-6) * [-1.0, 1.0][rng.below(2)];
        let at = [0.0, core::f64::consts::PI, rng.range(-3.0, 3.0)][rng.below(3)];
        let height = off - swing * at.cos();
        let long = rng.log_uniform(1e-6, core::f64::consts::TAU);
        let from = crest + at - long * [0.0, 0.5, 1.0, rng.unit()][rng.below(4)];
        let run = if rng.below(2) == 0 {
            (from, from + long)
        } else {
            (from + long, from)
        };
        let mut moves = [(0.0, true); MOVED];
        for n in 0..=rng.below(2) {
            let i = rng.below(MOVED);
            let by = match i {
                0 | 3 => rng.log_uniform(1e-12, 1e-6),
                1 => rng.log_uniform(1e-12, 1e-2),
                2 => rng.log_uniform(1e-12, 1e-2),
                _ => long * rng.log_uniform(1e-9, 0.3),
            };
            moves[i] = (by, n == 0);
        }
        Self {
            semi,
            tilt,
            azimuth,
            height,
            run,
            moves,
        }
    }

    /// The farthest off, over the ends, the crests and points between.
    fn farthest(&self, x: f64, y: f64) -> f64 {
        let (c, plane, run) = self.posed(x, y);
        let Surface::Plane { frame } = plane else {
            panic!()
        };
        let n = frame.axis_unit().get();
        let (u, v) = c.conic().unwrap().semi_diameters();
        let crest = f64::atan2(v.dot(n), u.dot(n));
        let (lo, hi) = (run.0.min(run.1), run.0.max(run.1));
        let first = ((lo - crest) / core::f64::consts::PI).ceil();
        let crests = (0..4).map(|k| crest + (first + f64::from(k)) * core::f64::consts::PI);
        let drawn = (0..=64).map(|k| lo + (hi - lo) * f64::from(k) / 64.0);
        crests
            .filter(|t| (lo..=hi).contains(t))
            .chain(drawn)
            .map(|t| distance(&plane, c.eval(t)).unwrap().0.abs())
            .fold(0.0, f64::max)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Says {
    On,
    Off,
    Neither,
}

fn says(read: Between) -> Says {
    match read {
        Between::Stays => Says::On,
        Between::Leaves => Says::Off,
        Between::Undecided(_) => Says::Neither,
    }
}

fn by_between<T: Decide + StoresFoot>(s: &Spec, x: T, y: T) -> (Says, Record) {
    let (c, plane, run) = s.posed(x, y);
    recorded(|| says(between(&plane, &c, run, Root::Read, band())))
}

fn by_end_rule<T: Decide + StoresFoot>(s: &Spec, x: T, y: T) -> (Says, Record) {
    let (c, plane, (root, end)) = s.posed(x, y);
    recorded(
        || match run_reading(&plane, &c, Run { root, end }, band()) {
            RunReading::On => Says::On,
            RunReading::Off => Says::Off,
            _ => Says::Neither,
        },
    )
}

/// The crests' answer and the pieces', the ends not read before.
fn both<T: Decide + StoresFoot>(s: &Spec, x: T, y: T) -> (Says, Says, Says) {
    let (c, plane, run) = s.posed(x, y);
    let dist = |q: Point3<T>| distance(&plane, q).map(Nearest::at);
    let semi = c.conic().unwrap().semi_diameters();
    let up = super::ascending(run);
    let ends = [run.0, run.1].map(|t| {
        let d = dist(c.eval(t)).unwrap().least;
        super::carrier_distance::off(&plane, c.eval(t), band()) && d.is_bounded()
    });
    let e = if ends.contains(&true) {
        Says::Off
    } else {
        Says::Neither
    };
    (
        says(at_the_crests(dist, &c, semi, up, band())),
        says(walk_pieces(
            dist,
            MedialDistance::Unbounded,
            &c,
            up,
            64,
            band(),
        )),
        e,
    )
}

/// **Every definite answer over a box is its members'**, whole records, by both
/// readers and at both box scalars.
#[test]
fn a_box_answers_as_its_members_do_whole_records() {
    let mut rng = fuzz::start("boxes of a conic's run on a plane, whole records");
    let mut tally = BTreeMap::<String, usize>::new();
    let mut wrong = Vec::new();
    for case in 0..fuzz::scaled(120) {
        let s = Spec::drawn(&mut rng);
        let i = Interval::from_bounds(-1.0, 1.0);
        type Read = fn(&Spec, f64, f64) -> (Says, Record);
        let overs: [(&str, (Says, Record), Read); 4] = [
            (
                "sym between",
                boxed(|x, y| by_between(&s, x, y)),
                by_between::<f64>,
            ),
            (
                "sym end rule",
                boxed(|x, y| by_end_rule(&s, x, y)),
                by_end_rule::<f64>,
            ),
            ("int between", by_between(&s, i, i), by_between::<f64>),
            ("int end rule", by_end_rule(&s, i, i), by_end_rule::<f64>),
        ];
        let mut members = vec![
            (0.0, 0.0),
            (-1.0, -1.0),
            (-1.0, 1.0),
            (1.0, -1.0),
            (1.0, 1.0),
        ];
        members.extend((0..4).map(|_| (rng.range(-1.0, 1.0), rng.range(-1.0, 1.0))));
        for (name, over, read) in overs {
            *tally.entry(format!("{name}: {:?}", over.0)).or_default() += 1;
            if over.0 == Says::Neither {
                continue;
            }
            for &(x, y) in &members {
                let far = s.farthest(x, y);
                let member = read(&s, x, y);
                let slack = 1e-14 * s.semi.0.max(1.0) + 1e-12;
                let fits = match over.0 {
                    Says::On => far <= band().zero() + slack,
                    _ => far >= band().escalate() - slack,
                };
                if !fits || member != over {
                    wrong.push(format!("case {case} {name} at ({x},{y}) far {far:e}: member {member:?} box {over:?} {s:?}"));
                }
            }
        }
    }
    println!("{tally:#?}");
    assert!(
        wrong.is_empty(),
        "{} wrong: {:#?}; {}",
        wrong.len(),
        &wrong[..wrong.len().min(4)],
        fuzz::replay()
    );
}

/// **No run that the walk of its pieces holds to the plane is lost at the
/// crests**, at the scalar that a leaf is certified at; and at `f64` no answer of
/// the walk is. A run that the walk reads off over a box may be left open: where
/// the plane tilts through level, a piece's middle can stand off at every member
/// while the highest and lowest points change places
/// (`work/leafrecord/a-conics-run-off-a-plane-that-tilts-through-level-is-left-open.md`).
///
/// Mutant: the rise not held to what the run can hold, red.
#[test]
fn what_the_walk_settles_the_crests_settle() {
    let mut rng = fuzz::start("boxes of a conic's run on a plane, against the walk");
    let mut tally = BTreeMap::<String, usize>::new();
    let mut lost = Vec::new();
    for case in 0..fuzz::scaled(250) {
        let s = Spec::drawn(&mut rng);
        let i = Interval::from_bounds(-1.0, 1.0);
        for (name, (crests, walk, ends)) in [
            ("sym", boxed(|x, y| both(&s, x, y))),
            ("int", both(&s, i, i)),
            ("f64", both(&s, 0.0, 0.0)),
        ] {
            if ends == Says::Off {
                *tally.entry(format!("{name}: an end is off")).or_default() += 1;
                continue;
            }
            *tally
                .entry(format!("{name}: walk {walk:?}, crests {crests:?}"))
                .or_default() += 1;
            let open_off = name != "f64" && walk == Says::Off && crests == Says::Neither;
            let split_end = name == "int" && crests == Says::Neither;
            if walk != Says::Neither && walk != crests && !open_off && !split_end {
                lost.push(format!(
                    "case {case} {name}: walk {walk:?} crests {crests:?} {s:?}"
                ));
            }
        }
    }
    println!("{tally:#?}");
    assert!(
        lost.is_empty(),
        "{} lost: {:#?}; {}",
        lost.len(),
        &lost[..lost.len().min(12)],
        fuzz::replay()
    );
}

/// A unit circle on the plane, a run of it of 2.7 radians, and nothing moved.
const LEVEL: Spec = Spec {
    semi: (1.0, 1.0),
    tilt: 0.0,
    azimuth: 0.0,
    height: 0.0,
    run: (0.2, 2.9),
    moves: [(0.0, true); MOVED],
};

/// `s` with its `i`th measure moved `by` either way, the even by one symbol and
/// the odd by the other.
fn moved(s: Spec, i: usize, by: f64) -> Spec {
    let mut moves = s.moves;
    moves[i] = (by, i.is_multiple_of(2));
    Spec { moves, ..s }
}

/// Each pose answers as told over its box, by both readers and at both box
/// scalars, with the record that its members leave.
fn answered(table: Vec<(&str, Spec, Says)>) {
    let i = Interval::from_bounds(-1.0, 1.0);
    let mut wrong = Vec::new();
    for (name, s, want) in table {
        let members = [-1.0, 0.0, 1.0].map(|x| by_between::<f64>(&s, x, x));
        let ends = [-1.0, 0.0, 1.0].map(|x| by_end_rule::<f64>(&s, x, x));
        for (reader, over, members) in [
            ("sym between", boxed(|x, y| by_between(&s, x, y)), &members),
            ("sym end rule", boxed(|x, y| by_end_rule(&s, x, y)), &ends),
            ("int between", by_between(&s, i, i), &members),
            ("int end rule", by_end_rule(&s, i, i), &ends),
        ] {
            if over.0 != want || members.iter().any(|m| *m != over) {
                wrong.push(format!(
                    "{name}, {reader}: {over:?}, its members {members:?}; {s:?}"
                ));
            }
        }
    }
    assert!(wrong.is_empty(), "{} wrong: {wrong:#?}", wrong.len());
}

/// **Poses that must answer over their box** ([`answered`]): a reading that went
/// looser would leave one open.
#[test]
fn a_table_of_boxes_is_answered() {
    use core::f64::consts::{FRAC_PI_2, PI, TAU};
    let tilted = |tilt: f64, run: (f64, f64)| Spec { tilt, run, ..LEVEL };
    let whole = (FRAC_PI_2, FRAC_PI_2 + TAU);
    let flat = |s: Spec| Spec {
        semi: (1.0, 1e-3),
        ..s
    };
    let table = vec![
        ("level, its height moves", moved(LEVEL, 0, 5e-10), Says::On),
        (
            "level, off, its height moves",
            moved(
                Spec {
                    height: 5e-8,
                    ..LEVEL
                },
                0,
                1e-8,
            ),
            Says::Off,
        ),
        (
            "a turn, its tilt moves",
            moved(tilted(3e-10, whole), 1, 2e-10),
            Says::On,
        ),
        (
            "a turn off at its crests, its tilt moves",
            moved(tilted(3e-8, whole), 1, 1e-8),
            Says::Off,
        ),
        (
            "a turn, its tilt and height move",
            moved(moved(tilted(3e-10, whole), 1, 2e-10), 0, 2e-10),
            Says::On,
        ),
        (
            "a turn, its size moves",
            moved(tilted(3e-10, whole), 2, 1e-2),
            Says::On,
        ),
        (
            "a turn, its centre moves",
            moved(tilted(3e-10, whole), 3, 1e-2),
            Says::On,
        ),
        (
            "its root moves",
            moved(tilted(3e-10, (0.2, 2.9)), 4, 0.1),
            Says::On,
        ),
        (
            "its end moves",
            moved(tilted(3e-10, (0.2, 2.9)), 5, 0.1),
            Says::On,
        ),
        (
            "flat, its tilt moves",
            moved(flat(tilted(3e-10, whole)), 1, 2e-10),
            Says::On,
        ),
        (
            "flat, off at its crests",
            moved(flat(tilted(3e-8, whole)), 1, 1e-8),
            Says::Off,
        ),
        (
            "square to the plane, about the touch",
            moved(
                Spec {
                    tilt: FRAC_PI_2,
                    height: 1.0,
                    run: (PI - 2e-5, PI + 2e-5),
                    ..LEVEL
                },
                0,
                1e-10,
            ),
            Says::On,
        ),
    ];
    answered(table);
}

/// **A short run on a plane that a box tilts through level is held to it**: a
/// plane hinged at the run's root, tilted towards the circle's centre or along
/// the run, and at every member the run stays by far. The crest of the whole
/// circle does not.
///
/// Mutants: the rise not held to what the run can hold, and let under zero, each
/// red.
#[test]
fn a_short_run_on_a_plane_hinged_through_level_stays() {
    fn read<T: Decide + StoresFoot>(long: f64, turn: f64, towards: bool, x: T) -> [Says; 2] {
        let k = T::from_f64;
        let o = k(0.0);
        let (s, c) = (x * k(turn)).sin_cos();
        let (normal, seam) = if towards {
            (Vec3::new(s, o, c), Vec3::new(c, o, o - s))
        } else {
            (Vec3::new(o, s, c), Vec3::new(o, c, o - s))
        };
        let frame = geom::Frame::new(Point3::origin(), normal, seam);
        let about = geom::Frame::new(Point3::new(k(-1.0), o, o), Vec3::unit_z(), Vec3::unit_x());
        let circle = Curve3::Circle(geom::Circle::new(about, Size::fixture(k(1.0))));
        let (plane, run) = (Surface::Plane { frame }, (o, k(long)));
        let whole = says(between(&plane, &circle, run, Root::Read, band()));
        let (root, end) = run;
        let ends = match run_reading(&plane, &circle, Run { root, end }, band()) {
            RunReading::On => Says::On,
            RunReading::Off => Says::Off,
            _ => Says::Neither,
        };
        [whole, ends]
    }
    let mut open = Vec::new();
    for long in [1e-4, 1e-3] {
        for (turn, towards) in [
            (1e-8, true),
            (1e-5, true),
            (1e-8, false),
            (3e-10 / long, false),
        ] {
            let sym = boxed(|x, _| read(long, turn, towards, x));
            let int = read(long, turn, towards, Interval::from_bounds(-1.0, 1.0));
            let members = [-1.0, 0.0, 1.0].map(|x| read(long, turn, towards, x));
            if [sym, int, members[0], members[1], members[2]] != [[Says::On; 2]; 5] {
                open.push(format!(
                    "{long:e} long, {turn:e}, towards {towards}: {sym:?}, {int:?}, {members:?}"
                ));
            }
        }
    }
    assert!(open.is_empty(), "{open:#?}");
}

/// **A run that dips reads as its points do**, at `f64`: of up to three turns,
/// given either way, dipping across the
/// plane and back, or its far point at an end. The walk's answers stand.
///
/// Mutant: the half run not held at half a turn, red.
#[test]
fn a_run_that_dips_reads_as_its_points_do() {
    let mut rng = fuzz::start("a conic's run that dips across a plane");
    let band = geom_core::Band::linear(geom_core::Tol::witness()).unwrap();
    let (zero, esc) = (band.zero(), band.escalate());
    let mut tally = BTreeMap::<String, usize>::new();
    let mut wrong = Vec::new();
    for case in 0..fuzz::scaled(1_800) {
        let mut s = Spec::drawn(&mut rng);
        s.moves = [(0.0, true); MOVED];
        let half = rng.log_uniform(1e-5, 9.5);
        let near = |rng: &mut Rng| rng.log_uniform(zero * 0.05, esc * 4.0);
        // A wave whose rise over the run, crest to end, is `dip`.
        let dip = near(&mut rng) + near(&mut rng);
        let skew = [0.0, 1.0, -1.0, rng.range(-1.5, 1.5)][rng.below(4)];
        let reach = half * (1.0 + f64::abs(skew));
        let bend = 1.0 - f64::cos(reach.min(core::f64::consts::PI));
        let ratio = s.semi.1 / s.semi.0;
        if ratio < 0.01 {
            s.semi.1 = s.semi.0;
        }
        let (sa, ca) = s.azimuth.sin_cos();
        let per = (s.semi.0 * ca).hypot(s.semi.1 * sa);
        s.tilt = (dip / bend / per).min(1.0).asin();
        let (u, v) = (s.semi.0 * s.tilt.sin() * ca, s.semi.1 * s.tilt.sin() * sa);
        let (swing, crest) = (u.hypot(v), v.atan2(u));
        let turned = [0.0, core::f64::consts::PI][rng.below(2)];
        let mid = crest + turned + skew * half;
        s.run = if rng.below(2) == 0 {
            (mid - half, mid + half)
        } else {
            (mid + half, mid - half)
        };
        let up = near(&mut rng) * [1.0, -1.0][rng.below(2)];
        s.height = up - swing * turned.cos();
        let (c, plane, run) = s.posed(0.0, 0.0);
        let far = s.farthest(0.0, 0.0);
        let dist = |q: Point3<f64>| distance(&plane, q).map(Nearest::at);
        let semi = c.conic().unwrap().semi_diameters();
        let read = says(at_the_crests(dist, &c, semi, super::ascending(run), band));
        let whole = says(between(&plane, &c, run, Root::Read, band));
        let walk = says(walk_pieces(
            dist,
            MedialDistance::Unbounded,
            &c,
            super::ascending(run),
            64,
            band,
        ));
        // The centre's height is stored at the swing's size, the points at the conic's.
        let slack = 1e-15 * s.semi.0.max(1.0) + 1e-3 * zero;
        let fits = |r: Says| match r {
            Says::On => far <= zero + slack,
            Says::Off => far >= esc - slack,
            Says::Neither => far >= zero - slack && far <= esc + slack,
        };
        *tally
            .entry(format!("walk {walk:?}, crests {read:?}, between {whole:?}"))
            .or_default() += 1;
        if !fits(read) || !fits(whole) || (walk != Says::Neither && walk != read) {
            wrong.push(format!(
                "case {case} {far:e}: walk {walk:?} crests {read:?} between {whole:?} {s:?}"
            ));
        }
    }
    println!("{tally:#?}");
    assert!(
        wrong.is_empty(),
        "{} wrong {:#?}; {}",
        wrong.len(),
        &wrong[..wrong.len().min(5)],
        fuzz::replay()
    );
}
