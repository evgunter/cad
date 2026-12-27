//! **What the planar reader is spared** ([`crate::meeting::Regions`]): two segments
//! are passed over exactly where a coordinate parts them by more than the escalation,
//! and the reader names no meeting of a pair that is.
//!
//! How far two stand apart is taken from the segments' own closed-form extremes, by a
//! second method and at `f64`.

#![allow(clippy::unwrap_used, clippy::panic)]

test_utils::gated_to![
    "crates/profile/src/meeting.rs",
    "crates/geom-brep/src/curve_pair/plane.rs",
    "crates/geom/src/cover.rs",
];

use std::f64::consts::TAU;

use geom::StoresFoot;
use geom_core::k_stats::{Bracket, Recorded, Verdict};
use geom_core::{Arc2, Band, Decide, Ellipse2, Interval, Point2, Sym, Tol, UnitVec2, Vec2};
use test_utils::fuzz;

use crate::Segment;
use crate::meeting::{Regions, read};
use crate::plane_differential::in_session;
use crate::seg::{Closed, Consistency, Seg, build_seg};
use crate::validate::Meeting;

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

/// A stretch of a line, or of an ellipse, which is a circle where its two sizes are one.
#[derive(Clone, Copy, Debug)]
struct Drawn {
    centre: (f64, f64),
    /// A line's half length, and zero. An ellipse's two sizes otherwise.
    semi: (f64, f64),
    /// The way the first of them runs.
    turned: f64,
    start: f64,
    sweep: f64,
}

impl Drawn {
    fn any(rng: &mut fuzz::Rng) -> Self {
        let u = rng.log_uniform(0.01, 3.0);
        let line = rng.unit() < 0.3;
        let v = u * rng.log_uniform(0.05, 1.0);
        let round = rng.unit() < 0.2;
        let sweep = rng.log_uniform(0.05, 6.2);
        Self {
            centre: (rng.range(-2.0, 2.0), rng.range(-2.0, 2.0)),
            semi: (
                u,
                if line {
                    0.0
                } else if round {
                    u
                } else {
                    v
                },
            ),
            turned: rng.range(0.0, TAU),
            start: rng.range(0.0, TAU),
            sweep: if rng.unit() < 0.5 { sweep } else { -sweep },
        }
    }

    fn is_line(&self) -> bool {
        self.semi.1 == 0.0
    }

    /// The point at `t` of its sweep, from 0 to 1.
    fn at(&self, t: f64) -> (f64, f64) {
        let (s, c) = self.turned.sin_cos();
        let (x, y) = if self.is_line() {
            (self.semi.0 * (2.0 * t - 1.0), 0.0)
        } else {
            let phase = self.start + self.sweep * t;
            (self.semi.0 * phase.cos(), self.semi.1 * phase.sin())
        };
        (self.centre.0 + c * x - s * y, self.centre.1 + s * x + c * y)
    }

    /// Its least and greatest x, and y: at an end, or where it runs across.
    fn extremes(&self) -> [(f64, f64); 2] {
        let (s, c) = self.turned.sin_cos();
        let (u, v) = self.semi;
        [(u * c, -v * s), (u * s, v * c)]
            .map(|(p, q)| (p, q))
            .into_iter()
            .enumerate()
            .fold([(0.0, 0.0); 2], |mut all, (k, (p, q))| {
                let along = |t: f64| if k == 0 { self.at(t).0 } else { self.at(t).1 };
                let mut at = vec![along(0.0), along(1.0)];
                if !self.is_line() {
                    for half in 0..2 {
                        let phase = q.atan2(p) + f64::from(half) * TAU / 2.0;
                        let past = ((phase - self.start) * self.sweep.signum()).rem_euclid(TAU);
                        if past < self.sweep.abs() {
                            at.push(along(past / self.sweep.abs()));
                        }
                    }
                }
                let least = at.iter().copied().fold(f64::INFINITY, f64::min);
                let most = at.iter().copied().fold(f64::NEG_INFINITY, f64::max);
                all[k] = (least, most);
                all
            })
    }

    /// How far a coordinate parts the two, the farther of the two.
    fn apart(&self, other: &Self) -> f64 {
        let (one, two) = (self.extremes(), other.extremes());
        let gap = |k: usize| (two[k].0 - one[k].1).max(one[k].0 - two[k].1);
        gap(0).max(gap(1))
    }

    fn moved(self, by: (f64, f64)) -> Self {
        let centre = (self.centre.0 + by.0, self.centre.1 + by.1);
        Self { centre, ..self }
    }

    /// The segment, a step of `by` along x farther.
    fn built<T: Decide>(&self, by: T) -> Option<Seg<T>> {
        let lit = T::from_f64;
        let pt = |(x, y): (f64, f64)| Point2::new(lit(x) + by, lit(y));
        let (sweep, centre) = (lit(self.sweep), pt(self.centre));
        let segment = if self.is_line() {
            Segment::Line
        } else if self.semi.0 == self.semi.1 {
            let radius = lit(self.semi.0);
            Segment::Arc(Arc2 {
                centre,
                radius,
                sweep,
            })
        } else {
            let (s, c) = self.turned.sin_cos();
            Segment::Ellipse(Ellipse2 {
                centre,
                principal: UnitVec2::chord(Vec2::new(lit(c), lit(s))).0,
                semi_u: lit(self.semi.0),
                semi_v: lit(self.semi.1),
                sweep,
            })
        };
        let (a, b) = (pt(self.at(0.0)), pt(self.at(1.0)));
        build_seg(a, b, segment, Consistency::Decide, band()).ok()
    }
}

/// Two that a coordinate parts by `gap`, an ellipse's arc among them.
fn parted_by(rng: &mut fuzz::Rng, gap: f64) -> [Drawn; 2] {
    let one = Drawn::any(rng);
    let two = loop {
        let two = Drawn::any(rng);
        let ellipse = |d: &Drawn| !d.is_line() && d.semi.0 != d.semi.1;
        if ellipse(&one) || ellipse(&two) {
            break two;
        }
    };
    // Set beside it along one coordinate, and level with it somewhere in the other.
    let (e1, e2) = (one.extremes(), two.extremes());
    let k = rng.below(2);
    let beside = if rng.unit() < 0.5 {
        e1[k].1 + gap - e2[k].0
    } else {
        e1[k].0 - gap - e2[k].1
    };
    let level = rng.range(e1[1 - k].0, e1[1 - k].1) - rng.range(e2[1 - k].0, e2[1 - k].1);
    let by = if k == 0 {
        (beside, level)
    } else {
        (level, beside)
    };
    [one, two.moved(by)]
}

/// Whether the two are passed over, and what the reader says of them. `None` for a
/// pair that does not come to it: an ellipse's arc that is straight to within the band
/// is built a line.
fn asked<T: StoresFoot>(
    pair: [Drawn; 2],
) -> Option<(bool, Result<Meeting, crate::seg::PairRefusal>)> {
    let [a, b] = pair.map(|d| d.built::<T>(T::zero()));
    let (a, b) = (a?, b?);
    if Closed::of(&a).is_some() && Closed::of(&b).is_some() {
        return None;
    }
    let said = read(&a, &b, &[], band());
    let regions = Regions::of(&[vec![a], vec![b]]);
    let passed = regions.part((0, 0), (1, 0), band());
    assert_eq!(passed, regions.part((1, 0), (0, 0), band()));
    Some((passed, said))
}

/// `n` pairs at this scalar, about the escalation and well past it, each read within
/// `run`.
fn holds<T: StoresFoot>(what: &str, n: usize, run: fn(&mut dyn FnMut())) {
    let mut rng = fuzz::start(what);
    let past = band().escalate();
    let (mut passed, mut left, mut open) = (0, 0, 0);
    let n = fuzz::scaled(n);
    for _ in 0..n {
        let gap = past
            * match rng.below(3) {
                0 => rng.range(0.0, 1.0),
                1 => 1.0 + rng.log_uniform(0.02, 3.0),
                _ => rng.log_uniform(3.0, 1e6),
            };
        let pair = parted_by(&mut rng, gap);
        let gap = pair[0].apart(&pair[1]) / past;
        run(&mut || {
            let Some((over, said)) = asked::<T>(pair) else {
                return;
            };
            let at = || format!("{gap} of the escalation, {pair:?}\n{}", fuzz::replay());
            if over {
                passed += 1;
                assert!(gap > 0.98, "passed over at {}", at());
                open += usize::from(said.is_err());
                let clear = matches!(said, Ok(Meeting::Clear) | Err(_));
                assert!(clear, "{said:?} at {}", at());
            } else {
                left += 1;
                assert!(gap < 1.02, "read at {}", at());
            }
        });
    }
    assert!(passed > n / 3 && left > n / 5, "{passed} and {left} of {n}");
    // All but one in some thousands are clear by the reader too.
    assert!(open <= 1 + passed / 200, "{open} of {passed} left open");
}

/// **Two are passed over where a coordinate parts them by more than the escalation, and
/// only there**: a turned arc's extremes and not its ends say how far. The reader names
/// no meeting of a pair that is passed over. *Not yet* clear every one: it reads whole
/// carriers first, and two of those can touch where neither segment is, which leaves the
/// pair open (`work/ovoid/the-plane-reader-refuses-corners-and-pairs-that-seg-answers.md`).
#[test]
fn a_pair_is_passed_over_past_the_escalation_and_the_reader_names_no_meeting_of_it() {
    holds::<f64>("passed over, f64", 6_000, |read| read());
    holds::<Interval>("passed over, Interval", 600, |read| read());
    holds::<Sym<Interval>>("passed over, Sym", 30, |read| in_session(read));
}

/// **Over a box, two are passed over only where every member of it is parted**: a line
/// whose place is known to a tenth of the escalation or to two of it, beside an
/// ellipse's arc.
#[test]
fn a_box_is_passed_over_where_every_member_is_parted() {
    let past = band().escalate();
    let arc = Drawn {
        centre: (0.0, 0.0),
        semi: (1.0, 0.4),
        turned: 0.7,
        start: -1.5,
        sweep: 2.5,
    };
    let line = Drawn {
        centre: (0.0, 0.0),
        semi: (0.3, 0.0),
        turned: 1.2,
        start: 0.0,
        sweep: 0.0,
    };
    let beside = arc.extremes()[0].1 - line.extremes()[0].0;
    let passed = |lo: f64, hi: f64| {
        let by = Interval::from_bounds(beside + lo * past, beside + hi * past);
        let still = Interval::from_bounds(0.0, 0.0);
        let pair = [arc.built(still).unwrap(), line.built(by).unwrap()];
        Regions::of(&[Vec::from(pair)]).part((0, 0), (0, 1), band())
    };
    for (lo, hi) in [(1.05, 1.15), (1.05, 3.0)] {
        assert!(passed(lo, hi), "{lo} to {hi}");
    }
    for (lo, hi) in [(0.95, 1.05), (0.95, 3.0), (-1.0, 3.0), (0.5, 0.9)] {
        assert!(!passed(lo, hi), "{lo} to {hi}");
    }
}

/// **The two segments of a corner are never passed over**, and nor is a pair that does
/// not come to the planar reader, however far apart.
#[test]
fn a_corner_and_a_pair_of_lines_are_not_passed_over() {
    let point = |x: f64, y: f64| Point2::new(x, y);
    let line = |a, b| {
        build_seg::<f64>(a, b, Segment::Line, Consistency::Decide, band())
            .ok()
            .unwrap()
    };
    let arc = Segment::Ellipse(Ellipse2 {
        centre: point(0.0, 0.0),
        principal: UnitVec2::exact_x(),
        semi_u: 1.0,
        semi_v: 0.4,
        sweep: TAU / 4.0,
    });
    let arc = build_seg(
        point(1.0, 0.0),
        point(0.0, 0.4),
        arc,
        Consistency::Decide,
        band(),
    );
    let segs = vec![
        arc.ok().unwrap(),
        line(point(0.0, 0.4), point(-1.0, 1.0)),
        line(point(-5.0, 1.0), point(-6.0, 2.0)),
    ];
    let regions = Regions::of(&[segs]);
    let passed = |i, j| regions.part((0, i), (0, j), band());
    assert_eq!(
        [passed(0, 1), passed(1, 2), passed(0, 2)],
        [false, false, true]
    );
}

/// **Passing a pair over says nothing on the log**, and where the segments lie says only
/// what an ellipse arc's frame rests on, once an arc, as every pair of it that is read
/// says again.
#[test]
fn passing_over_says_nothing_on_the_log() {
    fn unsaid<T: StoresFoot>() {
        let mut rng = fuzz::start("passed over, the log");
        for _ in 0..20 {
            let pair = parted_by(&mut rng, 5.0 * band().escalate());
            let pair = pair.map(|d| d.built::<T>(T::zero()));
            let [Some(a), Some(b)] = pair else { continue };
            let arcs = [&a, &b].map(|s| usize::from(Closed::of(s).is_none()));
            let arcs = arcs[0] + arcs[1];
            if arcs == 0 {
                continue;
            }
            let bracket = Bracket::open();
            let regions = Regions::of(&[vec![a, b]]);
            let said = bracket.finish();
            let frame = |v: &Verdict| v.predicate.to_string().starts_with("geom::EllipseFrame::");
            assert!(said.verdicts.iter().all(frame), "{said:?}");
            assert_eq!(said.verdicts.len(), 3 * arcs, "{said:?}");
            assert!(said.escalations.is_empty() && said.marks.is_empty());
            let bracket = Bracket::open();
            assert!(regions.part((0, 0), (0, 1), band()));
            assert_eq!(bracket.finish(), Recorded::default());
        }
    }
    unsaid::<f64>();
    unsaid::<Interval>();
    in_session(unsaid::<Sym<Interval>>);
}
