//! **The ring composite over a box against the box's members.** The walk
//! drops the undecided readings that only steer it (`clear`, `cut`,
//! `within_the_band`, `near_run`), so a leaf may certify past them. A
//! family of poses in one parameter is read by the table
//! ([`crate::curve_face::cross()`]) over a box of it and at nine members,
//! with the boxes set about each place where the `f64` answer turns, found
//! by bisection: a reading missed is missed there or nowhere.

#![allow(clippy::unwrap_used, clippy::cast_precision_loss)]

use geom::{Curve3, NurbsCurve3, Surface};
use geom_core::k_stats::Bracket;
use geom_core::spline::KnotVector;
use geom_core::test_support::RawEnds;
use geom_core::{Band, Interval, Point3};
use test_utils::fuzz;

use super::fuzz_rows::{carrier, surface};
use crate::curve_face::{OnSpan, Place, cross};
use crate::curve_pair::{Span, SpanEnd};

test_utils::gated_to![
    "crates/geom-brep/src/curve_face/composite.rs",
    "crates/geom-brep/src/curve_face/composite/",
    "crates/geom-brep/src/curve_face/cross.rs",
];

/// How the span reads a meeting, and the parameters that hold its root.
type Met = (&'static str, (f64, f64));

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

/// The meetings of `net` over `span` with `face`; `None` where any stretch
/// is refused.
fn met<T: crate::ScalarLanes>(
    net: NurbsCurve3<T>,
    span: (T, T),
    face: &Surface<T>,
    band: Band,
    outer: impl Fn(T::Value, T::Value) -> (f64, f64),
) -> Option<Vec<Met>> {
    let curve = Curve3::Nurbs(std::sync::Arc::new(net));
    let found = cross(&Span::new(&curve, span), face, band).ok()?;
    let ends = |place: &Place<T>| match place {
        Place::Proposed(found) => found.bracket(),
        Place::Solved { .. } => (place.value(), place.value()),
    };
    Some(
        found
            .meetings
            .iter()
            .map(|m| {
                let (lo, hi) = ends(&m.place);
                (on(&m.on_span), outer(lo, hi))
            })
            .collect(),
    )
}

/// A family of poses in one parameter: `point` at a value of it, `over` a
/// box of them.
struct Family<'a> {
    what: String,
    eps: f64,
    point: &'a dyn Fn(f64) -> Option<Vec<Met>>,
    over: &'a dyn Fn(Interval) -> Option<Vec<Met>>,
}

/// What the boxes came to.
#[derive(Debug, Default)]
struct Found {
    /// The boxes read.
    boxes: usize,
    /// The boxes that answered.
    answered: usize,
    /// Of those, the ones that leave nothing open: a leaf certifies there.
    clean: usize,
    /// The boxes a member answers otherwise, whatever they leave open.
    wrong: Vec<String>,
    /// The clean boxes a member refuses.
    refused: Vec<String>,
    /// The boxes that refuse with nothing open, which no split settles,
    /// where every member answers.
    mute: Vec<String>,
}

impl Found {
    /// Reads the boxes of `family` about where its answer turns in
    /// `[lo, hi]`, looked for between `steps` values.
    fn about_the_turns(&mut self, family: &Family<'_>, (lo, hi): (f64, f64), steps: u32) {
        let kind =
            |x: f64| (family.point)(x).map(|m| m.into_iter().map(|(on, _)| on).collect::<Vec<_>>());
        let at = |k: u32| lo + (hi - lo) * f64::from(k) / f64::from(steps);
        for k in 0..steps {
            let (mut a, mut b) = (at(k), at(k + 1));
            let from = kind(a);
            if from == kind(b) {
                continue;
            }
            for _ in 0..60 {
                let m = 0.5 * (a + b);
                if kind(m) == from { a = m } else { b = m }
            }
            for half in [0.3, 4.0, 100.0, 1e4].map(|k| k * family.eps) {
                // The turn at an edge of the box, just inside it, just out
                // of it, in its middle and clear of it.
                for off in [-3.0, -1.01, -1.0, -0.99, 0.0, 0.99, 1.0, 1.01, 3.0] {
                    self.read(family, b + off * half, half);
                }
            }
        }
    }

    /// The box `half` wide either way of `at`, against nine members.
    fn read(&mut self, family: &Family<'_>, at: f64, half: f64) {
        self.boxes += 1;
        let bracket = Bracket::open();
        let over = (family.over)(Interval::from_bounds(at - half, at + half));
        let open = bracket.finish().escalations.len();
        let members =
            [-4.0, -3.0, -2.0, -1.0, 0.0, 1.0, 2.0, 3.0, 4.0].map(|k| at + half * k / 4.0);
        let say = |x: f64, got: &dyn core::fmt::Debug| {
            format!(
                "{}: over {at:e} ± {half:e} {over:?}, {open} open; at {x:e} {got:?}",
                family.what
            )
        };
        let mut every = true;
        for x in members {
            let got = (family.point)(x);
            every &= got.is_some();
            match (&over, &got) {
                (Some(over), Some(got)) => {
                    let same = over.len() == got.len()
                        && over.iter().zip(got).all(|((a, held), (b, root))| {
                            a == b && held.0 <= root.1 + 1e-12 && root.0 <= held.1 + 1e-12
                        });
                    if !same {
                        self.wrong.push(say(x, got));
                    }
                }
                (Some(_), None) if open == 0 => self.refused.push(say(x, &got)),
                _ => {}
            }
        }
        self.answered += usize::from(over.is_some());
        self.clean += usize::from(over.is_some() && open == 0);
        if over.is_none() && open == 0 && every {
            self.mute.push(say(at, &"every member answers"));
        }
    }

    #[track_caller]
    fn hold(&self, answered: usize, clean: usize) {
        println!(
            "{} boxes, {} answered, {} clean",
            self.boxes, self.answered, self.clean
        );
        for (what, held) in [
            ("a member answers otherwise", &self.wrong),
            ("a member refuses where the box certifies", &self.refused),
            ("a box refuses with nothing open", &self.mute),
        ] {
            assert!(
                held.is_empty(),
                "{what}, {} times ({}):\n{}",
                held.len(),
                fuzz::replay(),
                held.iter().take(4).cloned().collect::<Vec<_>>().join("\n")
            );
        }
        assert!(
            self.answered >= answered && self.clean >= clean,
            "{} answered and {} clean of {} ({})",
            self.answered,
            self.clean,
            self.boxes,
            fuzz::replay()
        );
    }
}

fn stated(x: f64) -> Interval {
    Interval::from_bounds(x, x)
}

/// **A box of slides answers as each of its slides does**: a spline slid
/// along `z` through each analytic form.
#[test]
fn a_box_of_slides_answers_as_every_member() {
    let mut rng = fuzz::start("ring composite members, slid");
    let mut found = Found::default();
    let cases = fuzz::scaled(10);
    for k in 0..cases {
        let eps = [1e-6, 1e-9][rng.below(2)];
        let (count, rational) = (4 + rng.below(3), rng.below(3) == 0);
        let net = carrier(&mut rng, count, rational, 0.2);
        let span = [(0.0, 1.0), (0.13, 0.81)][rng.below(2)];
        let face = surface(k);
        let band = Band::new(eps, 10.0 * eps).unwrap();
        found.about_the_turns(
            &Family {
                what: format!("case {k}, form {}, eps {eps:e}", k % 5),
                eps,
                point: &|x| {
                    let net = net.map_points(|q| Point3::new(q.x, q.y, q.z + x));
                    met(net, span, &face, band, |lo, hi| (lo, hi))
                },
                over: &|x| {
                    let net = net
                        .fixture_at(stated)
                        .map_points(|q| Point3::new(q.x, q.y, q.z + x));
                    let face = face.fixture_at(geom_core::lift::Stated(&stated));
                    let span = (stated(span.0), stated(span.1));
                    met(net, span, &face, band, |lo, hi| (lo.lo(), hi.hi()))
                },
            },
            (-0.3, 0.3),
            24,
        );
    }
    found.hold(cases, cases / 2);
}

/// **A second crossing about the end of the start's run.** The carrier's
/// height is `s·t·(t − d)`: it starts on the plane, and crosses it again at
/// `d`, which the family moves. The start's meeting stands for its run, and
/// a crossing the run reaches is the start's own: a box whose run is longer
/// than a member's may not place the crossing otherwise.
#[test]
fn a_crossing_about_the_end_of_a_starts_run_is_placed_as_at_every_member() {
    let mut found = Found::default();
    for eps in [1e-6, 1e-9] {
        for steep in [1e-3, 3e-2, 1.0] {
            let band = Band::new(eps, 10.0 * eps).unwrap();
            let face = surface(0);
            // Where the arc's sagitta, `s·d²/4`, passes through the band.
            let reach = (4.0 * 40.0 * eps / steep).sqrt().min(0.5);
            found.about_the_turns(
                &Family {
                    what: format!("s {steep:e}, eps {eps:e}"),
                    eps,
                    point: &|d| {
                        let net = hump([0.0, -0.5 * steep * d, steep * (1.0 - d)]);
                        met(net, (0.0, 1.0), &face, band, |lo, hi| (lo, hi))
                    },
                    over: &|d| {
                        let s = stated(steep);
                        let heights = [stated(0.0), stated(-0.5) * s * d, s * (stated(1.0) - d)];
                        let at = std::cell::Cell::new(0);
                        let net = hump([0.0; 3]).fixture_at(stated).map_points(|q| {
                            let z = heights[at.replace(at.get() + 1)];
                            Point3::new(q.x, q.y, z)
                        });
                        let face = face.fixture_at(geom_core::lift::Stated(&stated));
                        met(net, (stated(0.0), stated(1.0)), &face, band, |lo, hi| {
                            (lo.lo(), hi.hi())
                        })
                    },
                },
                (eps, reach),
                400,
            );
        }
    }
    found.hold(1, 0);
}

/// A quadratic over `[0, 1]` at `heights`, straight along `x`.
fn hump(heights: [f64; 3]) -> NurbsCurve3<f64> {
    let control = [0.0, 0.5, 1.0]
        .into_iter()
        .zip(heights)
        .map(|(x, z)| Point3::new(x, 0.0, z))
        .collect();
    let knots = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
    NurbsCurve3::new(knots, control, vec![1.0; 3]).unwrap()
}

/// **A walk that answers leaves nothing open for what steered it**, at
/// `f64`, against the plane `z = 0`. Each search passes through the band's
/// gap here:
///
/// - `clear`, at a middle coefficient in the gap, the carrier nowhere near;
/// - `near_run`, halving towards a start on the plane;
/// - `within_the_band`, halving towards a crossing, over crossings enough
///   that some halving lands in the gap.
///
/// Red for each with its undecided reading kept.
#[test]
fn a_walk_that_answers_leaves_no_steering_open() {
    let band = Band::new(1e-9, 1e-8).unwrap();
    let mut poses = vec![
        ("clear".to_string(), [1.0, 5e-9, 1.0], vec![]),
        ("near_run".to_string(), [0.0, 0.2, 0.4], vec!["start"]),
    ];
    for k in 1..40 {
        let low = -0.4 * f64::from(k) / 40.0 - 1e-3;
        poses.push((
            format!("within_the_band, from {low}"),
            [low, low + 0.2, low + 0.4],
            if low + 0.4 < 0.0 {
                vec![]
            } else {
                vec!["inside"]
            },
        ));
    }
    let mut left = Vec::new();
    for (search, heights, says) in poses {
        let bracket = Bracket::open();
        let got = met(hump(heights), (0.0, 1.0), &surface(0), band, |lo, hi| {
            (lo, hi)
        });
        let open = bracket.finish().escalations;
        let got: Vec<_> = got.unwrap().into_iter().map(|(on, _)| on).collect();
        assert_eq!(got, says, "{search}");
        if let Some(first) = open.first() {
            left.push(format!("{search}: {} open, {first:?}", open.len()));
        }
    }
    assert!(left.is_empty(), "{}:\n{}", left.len(), left.join("\n"));
}

/// **Which side of the surface a span without a meeting lies on is on the
/// record**: a leaf on the other side from the witness answers "no meeting"
/// as it does, and nothing else would part them. A line inside a cylinder,
/// and the same line outside it. Red where neither the table nor
/// the walk's close leaves the ends' sides on the record.
#[test]
fn a_span_past_the_band_leaves_its_side_on_the_record() {
    let band = Band::new(1e-9, 1e-8).unwrap();
    let [inside, outside] = [0.45, 1.45].map(|from| {
        let net = hump([0.0, 0.1, 0.2]).map_points(|q| Point3::new(from + 0.1 * q.x, q.y, q.z));
        let bracket = Bracket::open();
        let got = met(net, (0.0, 1.0), &surface(1), band, |lo, hi| (lo, hi));
        assert_eq!(got, Some(vec![]), "a line from x = {from} meets nothing");
        bracket.finish().verdicts
    });
    assert_ne!(inside, outside, "the two sides leave one record");
}
