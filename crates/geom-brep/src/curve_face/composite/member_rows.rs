//! **The ring composite over a box against the box's members**: a spline
//! span slid by one parameter through a plane, a cylinder, a sphere, a cone
//! and a torus, read by the table ([`crate::curve_face::cross()`]) over a
//! box of slides and at nine of its members. The boxes are set where the
//! `f64` answer turns, found by bisection, since a reading that the walk
//! drops can only be missed there.

#![allow(clippy::unwrap_used, clippy::panic, clippy::cast_precision_loss)]

use geom::{Curve3, NurbsCurve3, Surface};
use geom_core::k_stats::Bracket;
use geom_core::test_support::RawEnds;
use geom_core::test_support::members::{Tally, trial};
use geom_core::{Band, Interval, Point3};
use test_utils::fuzz;

use super::fuzz_rows::{carrier, surface};
use crate::curve_face::{OnSpan, Place, cross};
use crate::curve_pair::{Span, SpanEnd};

/// An answer: how the span reads each meeting, and, at a member, whether
/// each stands where the box says it does.
#[derive(Clone, Debug, PartialEq)]
struct Answer {
    on: Vec<&'static str>,
    held: bool,
}

fn on<V>(at: &OnSpan<V>) -> &'static str {
    match at {
        OnSpan::Inside => "inside",
        OnSpan::End(SpanEnd::Start)
        | OnSpan::Joined {
            end: SpanEnd::Start,
            ..
        } => "start",
        OnSpan::End(SpanEnd::Stop)
        | OnSpan::Joined {
            end: SpanEnd::Stop, ..
        } => "stop",
    }
}

/// One pose: `net` over `span`, slid along `z` by `at` and the parameter.
struct Case {
    net: NurbsCurve3<f64>,
    span: (f64, f64),
    face: Surface<f64>,
    band: Band,
}

impl Case {
    fn at<T: crate::ScalarLanes>(
        &self,
        lift: impl Fn(f64) -> T,
        slide: T,
    ) -> Option<Vec<(&'static str, (T::Value, T::Value))>> {
        let net = self
            .net
            .fixture_at(&lift)
            .map_points(|q| Point3::new(q.x, q.y, q.z + slide));
        let curve = Curve3::Nurbs(std::sync::Arc::new(net));
        let face = self.face.fixture_at(geom_core::lift::Stated(&lift));
        let found = cross(
            &Span::new(&curve, (lift(self.span.0), lift(self.span.1))),
            &face,
            self.band,
        )
        .ok()?;
        Some(
            found
                .meetings
                .iter()
                .map(|m| {
                    let ends = match &m.place {
                        Place::Proposed(found) => found.bracket(),
                        Place::Solved { .. } => (m.place.value(), m.place.value()),
                    };
                    (on(&m.on_span), ends)
                })
                .collect(),
        )
    }

    fn point(&self, slide: f64) -> Option<Vec<(&'static str, (f64, f64))>> {
        self.at(|x| x, slide)
    }

    /// Slides in `[-0.3, 0.3]` where the `f64` answer turns.
    fn turns(&self) -> Vec<f64> {
        let kind = |x: f64| {
            self.point(x)
                .map(|m| m.into_iter().map(|(on, _)| on).collect::<Vec<_>>())
        };
        let at = |k: u32| -0.3 + 0.6 * f64::from(k) / 24.0;
        (0..24)
            .filter_map(|k| {
                let (mut a, mut b) = (at(k), at(k + 1));
                let from = kind(a);
                if from == kind(b) {
                    return None;
                }
                for _ in 0..60 {
                    let m = 0.5 * (a + b);
                    if kind(m) == from { a = m } else { b = m }
                }
                Some(b)
            })
            .collect()
    }
}

#[test]
fn a_box_of_slides_answers_as_every_member() {
    let mut rng = fuzz::start("ring composite members");
    let mut tally = Tally::default();
    let (mut boxes, mut mute, mut shown) = (0, 0, Vec::new());
    let mut held = std::collections::BTreeMap::<String, [usize; 3]>::new();
    for k in 0..fuzz::scaled(20) {
        let eps = [1e-6, 1e-9][rng.below(2)];
        let count = 4 + rng.below(3);
        let rational = rng.below(3) == 0;
        let case = Case {
            net: carrier(&mut rng, count, rational, 0.2),
            span: [(0.0, 1.0), (0.13, 0.81)][rng.below(2)],
            face: surface(k),
            band: Band::new(eps, 10.0 * eps).unwrap(),
        };
        for turn in case.turns() {
            for half in [0.3 * eps, 4.0 * eps, 100.0 * eps, 1e-4] {
                // The turn at the box's edge, just inside it, and just out.
                for off in [-1.01, -1.0, -0.99, 0.0, 0.99, 1.0, 1.01, 3.0] {
                    let at = turn + off * half;
                    let boxed = std::cell::RefCell::new(Vec::new());
                    boxes += 1;
                    let bracket = Bracket::open();
                    let over = case.at(
                        |x| Interval::from_bounds(x, x),
                        Interval::from_bounds(at - half, at + half),
                    );
                    let log = bracket.finish();
                    if over.is_none() && log.escalations.is_empty() {
                        let all =
                            (-4..=4).all(|k| case.point(at + half * f64::from(k) / 4.0).is_some());
                        if all {
                            mute += 1;
                            shown.push(format!("mute: case {k} at {at:e} half {half:e}"));
                        }
                    }
                    if over.is_none() {
                        *held.entry("REFUSES".to_string()).or_insert([0usize; 3]) = {
                            let mut h = held.get("REFUSES").copied().unwrap_or_default();
                            h[0] += 1;
                            h
                        };
                    }
                    if over.is_some() {
                        let mut names: Vec<String> = log
                            .escalations
                            .iter()
                            .map(|e| {
                                format!("{:?}", e.source.predicate)
                                    .rsplit("::")
                                    .next()
                                    .unwrap()
                                    .replace("\")", "")
                            })
                            .collect();
                        names.sort();
                        names.dedup();
                        let sides = held.entry(names.join("+")).or_insert([0usize; 3]);
                        sides[0] += 1;
                        let said: Vec<_> = over.as_ref().unwrap().iter().map(|m| m.0).collect();
                        let (mut wrong, mut refused) = (false, false);
                        for k in -4..=4 {
                            match case.point(at + half * f64::from(k) / 4.0) {
                                None => refused = true,
                                Some(m) => {
                                    wrong |= m.iter().map(|x| x.0).collect::<Vec<_>>() != said
                                        || !m.iter().zip(over.as_ref().unwrap()).all(
                                            |((_, (a, b)), (_, (lo, hi)))| {
                                                lo.lo() <= *b + 1e-12 && *a <= hi.hi() + 1e-12
                                            },
                                        );
                                }
                            }
                        }
                        sides[1] += usize::from(wrong);
                        sides[2] += usize::from(refused);
                    }
                    let before = (tally.wrong, tally.refused);
                    trial(
                        &mut tally,
                        half,
                        |x| {
                            let got = case.at(
                                |x| Interval::from_bounds(x, x),
                                Interval::from_bounds(at, at) + x,
                            )?;
                            *boxed.borrow_mut() =
                                got.iter().map(|(_, (a, b))| (a.lo(), b.hi())).collect();
                            Some(Answer {
                                on: got.iter().map(|(on, _)| *on).collect(),
                                held: true,
                            })
                        },
                        |x| {
                            let got = case.point(at + x)?;
                            let held = got.iter().zip(boxed.borrow().iter()).all(
                                |((_, (a, b)), (lo, hi))| *lo <= *b + 1e-12 && *a <= hi + 1e-12,
                            );
                            Some(Answer {
                                on: got.iter().map(|(on, _)| *on).collect(),
                                held,
                            })
                        },
                        || {
                            format!(
                                "case {k} form {} at {at:e} half {half:e} eps {eps:e}",
                                k % 5
                            )
                        },
                    );
                    if before != (tally.wrong, tally.refused) {
                        let of = |x: f64| {
                            case.point(at + x).map(|m| {
                                m.into_iter()
                                    .map(|(on, p)| format!("{on}@{:.12}", p.0))
                                    .collect::<Vec<_>>()
                            })
                        };
                        eprintln!(
                            "BAD case {k} form {} off {off} half {half:e} eps {eps:e} span {:?}\n   box {:?} at {:?}",
                            k % 5,
                            case.span,
                            over.as_ref()
                                .map(|m| m.iter().map(|x| x.0).collect::<Vec<_>>()),
                            boxed.borrow()
                        );
                        for j in [-4, -2, 0, 2, 4] {
                            let x = half * f64::from(j) / 4.0;
                            let b = Bracket::open();
                            let got = of(x);
                            let own = b.finish();
                            eprintln!(
                                "   {j}: {got:?} own {:?}",
                                own.escalations
                                    .iter()
                                    .map(|e| (e.source.predicate, e.source.margin))
                                    .collect::<Vec<_>>()
                            );
                        }
                    }
                }
            }
        }
    }
    eprintln!(
        "MEMBERS boxes {boxes} answered {} wrong {} refused {} parted {} mute {mute} held {}\n{}\n{:?}",
        tally.answered,
        tally.wrong,
        tally.refused,
        tally.parted,
        held.iter()
            .map(|(k, v)| format!("\nHELD {k} {v:?}"))
            .collect::<String>(),
        shown.iter().take(4).cloned().collect::<Vec<_>>().join("\n"),
        tally
            .shown
            .iter()
            .map(|s| {
                // Verdicts as name:sign.
                let mut out = String::new();
                for part in s.split("Verdict { predicate: \"") {
                    match part.split_once("\", sign: ") {
                        Some((name, rest)) => {
                            out.push_str(name.rsplit("::").next().unwrap());
                            out.push(':');
                            out.push_str(&rest[..1]);
                            if let Some((_, tail)) = rest.split_once('}') {
                                out.push_str(tail);
                            }
                        }
                        None => out.push_str(part),
                    }
                }
                out + "\n"
            })
            .collect::<Vec<_>>()
    );
}
