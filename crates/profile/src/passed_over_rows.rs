//! **What the planar reader is spared** ([`crate::meeting::Lowered`]): two segments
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
use geom_core::k_stats::{Bracket, CandidateRead, Recorded, Verdict};
use geom_core::{
    Arc2, Band, Decide, Ellipse2, Interval, ParamSymbol, Point2, Real, Sym, Tol, UnitVec2, Vec2,
};
use test_utils::fuzz;

use crate::meeting::{Lowered, read};
use crate::plane_differential::in_session;
use crate::seg::{Closed, Consistency, Seg, build_seg};
use crate::validate::{ContactKind, Meeting, ProfileError};
use crate::{ConstructedProfile, Gate, Profile, ProfileLoop, RawLoop as _, Segment, SketchPlane};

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
    let loops = [vec![a], vec![b]];
    let lowered = Lowered::of(&loops);
    let said = lowered
        .spans([(0, 0), (1, 0)])
        .and_then(|two| read(two, &[], band()));
    let passed = lowered.part((0, 0), (1, 0), band());
    assert_eq!(passed, lowered.part((1, 0), (0, 0), band()));
    Some((passed, said))
}

/// `n` pairs at this scalar, about the escalation and well past it, each read within
/// `run`.
fn holds<T: StoresFoot>(what: &str, n: usize, run: fn(&mut dyn FnMut())) {
    let mut rng = fuzz::start(what);
    let past = band().escalate();
    let (mut passed, mut left, mut open) = (0, 0, 0);
    let n = fuzz::scaled(n);
    for k in 0..n {
        let gap = past
            * match k % 3 {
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
                let named = matches!(said, Ok(ref m) if *m != Meeting::Clear);
                assert!(!named, "{said:?} at {}", at());
            } else {
                left += 1;
                assert!(gap < 1.02, "read at {}", at());
            }
        });
    }
    assert!(passed > n / 3 && left > n / 6, "{passed} and {left} of {n}");
    // All but one in some thousands are clear by the reader too.
    assert!(open <= 1 + passed / 1_000, "{open} of {passed} left open");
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
        Lowered::of(&[Vec::from(pair)]).part((0, 0), (0, 1), band())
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
    let loops = [segs];
    let lowered = Lowered::of(&loops);
    let passed = |i, j| lowered.part((0, i), (0, j), band());
    assert_eq!(
        [passed(0, 1), passed(1, 2), passed(0, 2)],
        [false, false, true]
    );
}

/// An ellipse arc on the world's axes.
fn oval(centre: (f64, f64), semi: (f64, f64), sweep: f64) -> Segment<f64> {
    Segment::Ellipse(Ellipse2 {
        centre: Point2::new(centre.0, centre.1),
        principal: UnitVec2::exact_x(),
        semi_u: semi.0,
        semi_v: semi.1,
        sweep,
    })
}

/// A loop of these vertices, each with the segment that leaves it.
fn a_loop(legs: &[((f64, f64), Segment<f64>)]) -> ProfileLoop<f64> {
    ProfileLoop::new(legs.iter().map(|&((x, y), s)| (Point2::new(x, y), s)))
}

/// **Two members of one sketch hold one record as two of its walls draw level**: a plate
/// with a half ellipse let into its lower edge, and a corner a few decimetres off the arc,
/// a millimetre over the level of its top and a millimetre under. The boxes part the arc
/// from a wall at the one and not at the other, and nothing meets.
///
/// Red where a pair that is read clear stays on the record, as it does where the pass
/// reads its pairs without [`Lowered::ask`].
#[test]
fn a_record_does_not_turn_as_two_walls_draw_level() {
    let line = Segment::Line;
    let said = |over: f64| {
        let plate = a_loop(&[
            ((0.0, 0.0), line),
            ((2.0, 0.0), oval((3.0, 0.0), (1.0, 0.8), -TAU / 2.0)),
            ((4.0, 0.0), line),
            ((6.0, 0.0), line),
            ((6.0, 2.0), line),
            ((3.9, 0.8 + over), line),
            ((3.9, 3.0), line),
            ((0.0, 3.0), line),
        ]);
        let bracket = Bracket::open();
        let got = Profile::new(SketchPlane::xy(), vec![plate]).validate(Tol::witness());
        let said = bracket.finish();
        assert!(got.is_ok(), "{over}: {got:?}");
        said
    };
    let (over, under) = (said(1e-3), said(-1e-3));
    // The lines are asked of each other, and no pair with the arc is on the record.
    let asked = |v: &&Verdict| v.predicate == Gate::SegmentsMeet.erased();
    assert_eq!(over.verdicts.iter().filter(asked).count(), 7 * 6 / 2);
    assert_eq!(over, under);
}

/// **A pair that is passed over is not judged**, and one that is not is.
#[test]
fn what_is_passed_over_is_not_judged() {
    let arc = Drawn {
        centre: (0.0, 0.0),
        semi: (1.0, 0.4),
        turned: 0.0,
        start: 0.0,
        sweep: 2.0,
    };
    let loops = [[0.0, 5.0, 0.5]
        .map(|by| arc.built::<f64>(by).unwrap())
        .into()];
    let lowered = Lowered::of(&loops);
    let judged = |other| {
        let mut asked = false;
        let said = lowered.ask([(0, 0), (0, other)], band(), || {
            asked = true;
            Ok(())
        });
        assert!(said.is_ok());
        asked
    };
    assert_eq!([judged(1), judged(2)], [false, true]);
}

/// **A stored end off its carrier keeps its pair**: an arc whose end is stored 0.9 ε
/// outside its extreme, and an upright line 0.95 of the escalation from that end, so more
/// than the escalation from the arc.
///
/// Red with the stored ends left out of [`geom_brep::curve_pair::SketchSpan::region`].
#[test]
fn a_stored_end_off_its_carrier_keeps_the_pair() {
    let (zero, past) = (band().zero(), band().escalate());
    let point = |x: f64, y: f64| Point2::new(x, y);
    let built = |a, b, s| build_seg::<f64>(a, b, s, Consistency::Decide, band()).ok();
    let (sin, cos) = (-2.5_f64).sin_cos();
    let end = 1.0 + 0.9 * zero;
    let oval = oval((0.0, 0.0), (1.0, 0.5), 2.5);
    for (off, passed) in [(0.95, false), (1.05, true)] {
        let x = end + off * past;
        let line = built(point(x, -0.2), point(x, 0.2), Segment::Line);
        let arc = built(point(cos, 0.5 * sin), point(end, 0.0), oval);
        let loops = [vec![arc.unwrap()], vec![line.unwrap()]];
        let lowered = Lowered::of(&loops);
        assert_eq!(lowered.part((0, 0), (1, 0), band()), passed, "{off}");
    }
}

/// **Two loops that cross do not validate, whichever is first**: a square, and a loop
/// whose ellipse arc runs out through its second side and whose first segment is far from
/// all four.
///
/// Red where a pair across two loops is asked of with another segment's place.
#[test]
fn two_loops_that_cross_at_an_ellipse_arc_do_not_validate() {
    let line = Segment::Line;
    let square = a_loop(&[(-3.0, -3.0), (3.0, -3.0), (3.0, 3.0), (-3.0, 3.0)].map(|p| (p, line)));
    let out = a_loop(&[
        ((0.0, 0.0), line),
        ((2.5, -0.5), oval((2.5, 0.0), (1.0, 0.5), TAU / 2.0)),
        ((2.5, 0.5), line),
    ]);
    for loops in [[&square, &out], [&out, &square]] {
        let loops = loops.map(ProfileLoop::clone).into();
        let got = Profile::new(SketchPlane::xy(), loops).validate(Tol::witness());
        let crossed = matches!(
            got,
            Err(ProfileError::NonSimple {
                kind: ContactKind::Crossing,
                ..
            })
        );
        assert!(crossed, "{got:?}");
    }
}

/// **Passing a pair over says nothing on the log**, and where the segments lie says only
/// that the search is opened, and what an ellipse arc's frame rests on, once an arc.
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
            let loops = [vec![a, b]];
            let bracket = Bracket::open();
            let lowered = Lowered::of(&loops);
            let said = bracket.finish();
            let frame = |v: &Verdict| v.predicate.to_string().starts_with("geom::EllipseFrame::");
            assert!(said.verdicts.iter().all(frame), "{said:?}");
            assert_eq!(said.verdicts.len(), 3 * arcs, "{said:?}");
            assert!(
                said.escalations.is_empty() && said.marks.len() == 1,
                "{said:?}"
            );
            let bracket = Bracket::open();
            assert!(lowered.part((0, 0), (0, 1), band()));
            assert_eq!(bracket.finish(), Recorded::default());
        }
    }
    unsaid::<f64>();
    unsaid::<Interval>();
    in_session(unsaid::<Sym<Interval>>);
}

/// A square about the origin, with its sides at `half`.
fn square<T: Decide>(half: f64) -> ProfileLoop<T> {
    let h = T::from_f64(half);
    let corners = [(-h, -h), (h, -h), (h, h), (-h, h)];
    ProfileLoop::new(corners.map(|(x, y)| (Point2::new(x, y), Segment::Line)))
}

/// **A pair whose segment is no span rests on what left it none**: an ellipse's full turn
/// over a wide range of its direction, whose own checks read no direction, and a second
/// ellipse about it. Its frame is undecided, so the pair is named undecided, and its
/// question is an escalation beside the frame's.
///
/// Red where the refusal is held and handed on without the reading it rests on: the pair
/// is then named unread, with the frame's escalation alone.
#[test]
fn a_pair_of_a_segment_that_is_no_span_is_undecided() {
    type Lane = Sym<Interval>;
    let f = Lane::from_f64;
    let whole = |centre: f64, along, semi: (f64, f64)| {
        let centre = Point2::new(f(centre), f(0.0));
        let got = crate::ellipse(centre, along, f(semi.0), f(semi.1), Tol::witness());
        got.unwrap().loop_
    };
    for hi in [2.0, 3.2, 7.0] {
        for swapped in [false, true] {
            in_session(|| {
                let over = Interval::from_bounds(0.0, hi);
                let turn = ParamSymbol::new(test_utils::symbol_id("turn"));
                let (sin, cos) = Sym::param_over(turn, over, 0.0, hi).sin_cos();
                let mut loops = vec![
                    whole(0.0, Vec2::new(cos, sin), (1.0, 0.6)),
                    whole(0.5, Vec2::new(f(1.0), f(0.0)), (5.0, 4.0)),
                ];
                if swapped {
                    loops.reverse();
                }
                let bracket = Bracket::open();
                let got = ConstructedProfile::new(SketchPlane::xy(), loops);
                let got = got.validate(Tol::witness());
                let said = bracket.finish();
                assert!(got.is_err());
                let named: Vec<_> = said.marks.iter().filter_map(|m| m.candidate()).collect();
                assert!(
                    matches!(named[..], [(CandidateRead::Undecided, _)]),
                    "{named:?}"
                );
                let asked = Gate::SegmentsMeet.erased();
                let left = said.escalations.iter().filter(|e| e.predicate() == asked);
                assert_eq!(left.count(), 1, "{said:?}");
            });
        }
    }
}

/// **The pairs are read of the legs as the joint pass left them**: a whole ellipse so
/// nearly round that the pass makes it a circle is read as the circle, and leaves the
/// pair pass the record that the circle drawn as one leaves.
///
/// Red where the spans are lowered before that pass.
#[test]
fn a_leg_made_a_circles_is_read_as_the_circle() {
    let said = |first: Segment<f64>| {
        let whole = |x: f64, s| a_loop(&[((x, 0.0), s)]);
        let second = oval((1.5, 0.1), (1.0, 0.5), TAU);
        let second = a_loop(&[((2.5, 0.1), second)]);
        let loops = vec![square(4.0), whole(-0.5, first), second];
        let bracket = Bracket::open();
        let got = Profile::new(SketchPlane::xy(), loops).validate(Tol::witness());
        let said = bracket.finish();
        let pass = |v: &&Verdict| {
            let name = v.predicate.to_string();
            name.starts_with("geom::EllipseFrame::") || name.ends_with("Gate::SegmentsMeet")
        };
        let pass: Vec<_> = said.verdicts.iter().filter(pass).cloned().collect();
        let named: Vec<_> = said.marks.iter().filter_map(|m| m.candidate()).collect();
        (got.map(|_| ()), pass, named)
    };
    let round = said(Segment::Arc(Arc2 {
        centre: Point2::new(-1.5, 0.0),
        radius: 1.0,
        sweep: TAU,
    }));
    let nearly = said(oval((-1.5, 0.0), (1.0, 1.0 + 0.1 * band().zero()), TAU));
    assert!(!round.2.is_empty() || !round.1.is_empty(), "{round:?}");
    assert_eq!(format!("{nearly:?}"), format!("{round:?}"));
}
