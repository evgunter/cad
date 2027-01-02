//! **The ring composite over a box against the box's members**
//! ([`geom_core::test_support::members`]). The walk drops the undecided
//! readings that only steer it (`clear`, `within_the_band`, `near_run`), so
//! a leaf may certify past them. A family of spans in one parameter is read
//! by the table ([`crate::curve_face::cross()`]) over a box of it and at its
//! members, with the boxes set about each place where the `f64` answer
//! turns, found by bisection: a reading missed is missed there or nowhere.
//!
//! The families hold some heights still at dyadic numbers, so that an end on
//! the plane is on it at every member and the box leaves nothing open.

#![allow(clippy::unwrap_used, clippy::panic, clippy::cast_precision_loss)]

use geom::{Curve3, NurbsCurve3, Surface};
use geom_core::k_stats::Bracket;
use geom_core::spline::KnotVector;
use geom_core::test_support::RawEnds;
use geom_core::test_support::members::{Tally, trial};
use geom_core::{Band, Interval, Point3, Tol};
use test_utils::fuzz;

use super::fuzz_rows::{carrier, surface};
use crate::curve_face::{OnSpan, Place, cross};
use crate::curve_pair::{Span, SpanEnd};

test_utils::gated_to![
    "crates/geom-brep/src/curve_face/composite.rs",
    "crates/geom-brep/src/curve_face/composite/",
    "crates/geom-brep/src/curve_face/cross.rs",
];

/// How the span reads a meeting, the parameters that hold its root, and how
/// far apart two places of one meeting may stand.
#[derive(Clone, Debug)]
struct Met(&'static str, (f64, f64), f64);

/// The same reading of one root: a member's stands where the box says. A
/// root that the band joins to an end may stand at the root or at the end,
/// so there the two agree within the band. The places are parameters and the
/// band is a length, so [`met`] divides it by the span's speed there.
impl PartialEq for Met {
    fn eq(&self, other: &Self) -> bool {
        let (a, b) = (self.1, other.1);
        self.0 == other.0 && a.0 <= b.1 + self.2 && b.0 <= a.1 + self.2
    }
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

/// The meetings of `net` over `span` with `face`; `None` where any stretch
/// is refused. `speed` is the span's at its start and its stop.
fn met<T: crate::ScalarLanes>(
    net: NurbsCurve3<T>,
    span: (T, T),
    face: &Surface<T>,
    band: Band,
    speed: [f64; 2],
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
                let on = on(&m.on_span);
                let apart = match on {
                    "inside" => 1e-12,
                    "start" => band.escalate() / speed[0],
                    _ => band.escalate() / speed[1],
                };
                Met(on, outer(lo, hi), apart)
            })
            .collect(),
    )
}

fn stated(x: f64) -> Interval {
    Interval::from_bounds(x, x)
}

/// A family of spans of one net over `span`: control point `i` at its place
/// and `moves[i]` of the parameter further along `z`.
#[derive(Clone, Debug)]
struct Family {
    net: NurbsCurve3<f64>,
    moves: Vec<f64>,
    span: (f64, f64),
    form: usize,
}

impl Family {
    fn read<T: crate::ScalarLanes>(
        &self,
        x: T,
        band: Band,
        lift: impl Fn(f64) -> T,
        outer: impl Fn(T::Value, T::Value) -> (f64, f64),
    ) -> Option<Vec<Met>> {
        let at = std::cell::Cell::new(0);
        let net = self.net.fixture_at(&lift).map_points(|q| {
            let by = self.moves[at.replace(at.get() + 1)];
            // A height the family does not move stays a point.
            let z = if by == 0.0 { q.z } else { q.z + lift(by) * x };
            Point3::new(q.x, q.y, z)
        });
        let face = surface(self.form).fixture_at(geom_core::lift::Stated(&lift));
        // The moves are along `z`, so the speed across `z` is every member's
        // least.
        let speed = [self.span.0, self.span.1].map(|t| {
            let v = self.net.deriv(t);
            v.x.hypot(v.y)
        });
        met(
            net,
            (lift(self.span.0), lift(self.span.1)),
            &face,
            band,
            speed,
            outer,
        )
    }

    fn member(&self, x: f64, band: Band) -> Option<Vec<Met>> {
        self.read(x, band, |v| v, |lo, hi| (lo, hi))
    }

    fn over(&self, x: Interval, band: Band) -> Option<Vec<Met>> {
        self.read(x, band, stated, |lo, hi| (lo.lo(), hi.hi()))
    }
}

/// What the boxes came to.
#[derive(Debug, Default)]
struct Found {
    tally: Tally,
    /// The boxes that refuse with nothing open, which no split settles,
    /// where every member answers.
    mute: Vec<String>,
    /// The boxes that answer beside an escalation, which `tally` reads no
    /// further, and the members that answer otherwise beside one. No leaf
    /// certifies there, and the answer is still a claim on them.
    beside_open: usize,
    otherwise: Vec<String>,
}

impl Found {
    /// Reads the boxes of `family` about where its `f64` answer turns in
    /// `[-far, far]`, looked for between `steps` values.
    fn about_the_turns(&mut self, family: &Family, tol: Tol, far: f64, steps: u32) {
        let band = Band::linear(tol).unwrap();
        let kind = |x: f64| {
            family
                .member(x, band)
                .map(|m| m.into_iter().map(|m| m.0).collect::<Vec<_>>())
        };
        let at = |k: u32| far * (2.0 * f64::from(k) / f64::from(steps) - 1.0);
        for k in 0..steps {
            let (mut a, mut b) = (at(k), at(k + 1));
            self.read(family, tol, 0.5 * (a + b), 100.0 * tol.eps());
            let from = kind(a);
            if from == kind(b) {
                continue;
            }
            for _ in 0..60 {
                let m = 0.5 * (a + b);
                if kind(m) == from { a = m } else { b = m }
            }
            for half in [0.3, 4.0, 100.0, 1e4].map(|k| k * tol.eps()) {
                // The turn at an edge of the box, just inside it, just out of
                // it, in its middle and clear of it.
                for off in [-3.0, -1.01, -1.0, -0.99, 0.0, 0.99, 1.0, 1.01, 3.0] {
                    self.read(family, tol, b + off * half, half);
                }
            }
        }
    }

    /// The box `half` wide either way of `at`, against its members.
    fn read(&mut self, family: &Family, tol: Tol, at: f64, half: f64) {
        let band = Band::linear(tol).unwrap();
        let shift = |x: Interval| stated(at) + x;
        let bracket = Bracket::open();
        let over = family.over(shift(Interval::from_bounds(-half, half)), band);
        let open = !bracket.finish().escalations.is_empty();
        let members = (-4..=4)
            .map(|k| at + half * f64::from(k) / 4.0)
            .map(|x| (x, family.member(x, band)));
        match over {
            None if !open => {
                if members.into_iter().all(|(_, member)| member.is_some()) {
                    self.mute.push(format!("{family:?} at {at:e} ± {half:e}"));
                }
            }
            Some(over) if open => {
                self.beside_open += 1;
                for (x, member) in members {
                    if member.as_ref().is_some_and(|member| *member != over) {
                        self.otherwise.push(format!(
                            "{family:?} at {at:e} ± {half:e}: {over:?}, at {x:e} {member:?}"
                        ));
                    }
                }
            }
            _ => {}
        }
        trial(
            &mut self.tally,
            (half, tol),
            |x| family.over(shift(x), band),
            |x| family.member(at + x, band),
            || format!("{family:?} at {at:e} ± {half:e}"),
        );
    }

    /// Whether at least `clean` boxes answer with nothing open, and `open`
    /// beside something open.
    fn has(&self, clean: usize, open: usize) -> bool {
        self.tally.answered >= clean && self.beside_open >= open
    }

    /// **Beside at least `clean` boxes that leave nothing open, no member
    /// answers otherwise and none refuses**; none answers otherwise beside
    /// at least `open` boxes that answer with something open; and a box that
    /// refuses with nothing open has a member that does. A clean box may part
    /// from a member on the record, where a piece is cut at another share: no
    /// leaf certifies on it, so it is told and not refused here.
    #[track_caller]
    fn hold(&self, clean: usize, open: usize) {
        let t = &self.tally;
        println!(
            "{} clean, {} of them parted; {} open",
            t.answered, t.parted, self.beside_open
        );
        assert!(
            self.has(clean, open),
            "{} open, {t:?} ({})",
            self.beside_open,
            fuzz::replay()
        );
        let first = [self.mute.first(), self.otherwise.first()];
        assert_eq!(
            [t.wrong, t.refused, self.mute.len(), self.otherwise.len()],
            [0; 4],
            "{t:?}\n{first:?}\n{}",
            fuzz::replay()
        );
    }
}

/// A net of degree `p` at `heights`, evenly along `x`.
fn along_x(p: usize, heights: &[f64], weights: Vec<f64>) -> NurbsCurve3<f64> {
    let n = heights.len();
    let mut knots = vec![0.0; p + 1];
    knots.extend((1..n - p).map(|k| k as f64 / (n - p) as f64));
    knots.extend(vec![1.0; p + 1]);
    let control = heights
        .iter()
        .enumerate()
        .map(|(i, &z)| Point3::new(i as f64 / (n - 1) as f64, 0.0, z))
        .collect();
    NurbsCurve3::new(KnotVector::clamped(knots, p).unwrap(), control, weights).unwrap()
}

/// **Spans with an end on the plane, or clear of it but for one height in
/// the band's gap**, the rest of their heights moving.
///
/// Red where the pose is asked at `f64` alone, where `clear` takes an
/// undecided coefficient for a clear one, and where an end's run is halved
/// inward.
#[test]
fn a_box_of_spans_that_start_on_the_plane_answers_as_every_member() {
    let tol = Tol::witness();
    let eps = tol.eps();
    let mut rng = fuzz::start("ring composite members, from the plane");
    let mut found = Found::default();
    let cases = fuzz::scaled(9);
    let (clean, open) = (2 * cases, 1);
    // How many boxes of a case answer clean is the draw's: a hard draw goes
    // on past its cases until it has the boxes that `hold` asks for.
    for case in 0..4 * cases {
        if case >= cases && found.has(clean, open) {
            break;
        }
        let p = 2 + rng.below(2);
        let n = p + 1 + rng.below(3);
        let scale = [1.0, 0.125, 0.007_812_5, 64.0 * eps, 16.0 * eps][rng.below(5)];
        let mut h: Vec<f64> = (0..n)
            .map(|_| (rng.below(33) as f64 - 16.0) / 16.0 * scale)
            .collect();
        let mut moves: Vec<f64> = (0..n)
            .map(|_| [0.0, 1.0, -1.0, 0.5][rng.below(4)])
            .collect();
        match case % 3 {
            0 => (h[0], moves[0]) = (0.0, 0.0),
            1 => {
                (h[0], moves[0]) = (0.0, 0.0);
                (h[n - 1], moves[n - 1]) = (0.0, 0.0);
            }
            _ => {
                for z in &mut h {
                    *z = z.abs() + 11.0 * eps;
                }
                h[1] = 5.0 * eps;
            }
        }
        let weights = if rng.below(3) == 0 {
            (0..n).map(|_| [1.0, 0.5, 2.0][rng.below(3)]).collect()
        } else {
            vec![1.0; n]
        };
        let family = Family {
            net: along_x(p, &h, weights),
            moves,
            span: (0.0, 1.0),
            form: 0,
        };
        let far = [2.0 * scale, 40.0 * eps][rng.below(2)];
        found.about_the_turns(&family, tol, far, 16);
    }
    found.hold(clean, open);
}

/// **A box of slides answers as each of its slides does**: a spline slid
/// along `z` through each analytic form.
#[test]
fn a_box_of_slides_answers_as_every_member() {
    let mut rng = fuzz::start("ring composite members, slid");
    let mut found = Found::default();
    let cases = fuzz::scaled(5);
    for k in 0..cases {
        let (count, rational) = (4 + rng.below(3), rng.below(3) == 0);
        let family = Family {
            net: carrier(&mut rng, count, rational, 0.2),
            moves: vec![1.0; count],
            span: [(0.0, 1.0), (0.13, 0.81)][rng.below(2)],
            form: k,
        };
        found.about_the_turns(&family, Tol::witness(), 0.3, 24);
    }
    found.hold(1, 1);
}

/// **A second crossing about the end of the start's run.** The carrier's
/// height is `s·t·(t − d)`: it starts on the plane, and crosses it again at
/// `d`, which the family moves. The start's meeting stands for its run, and
/// a crossing the run reaches is the start's own: a box whose run is longer
/// than a member's may not place the crossing otherwise. A crossing that
/// moves leaves its bracket open over every box, so none here is clean.
#[test]
fn a_crossing_about_the_end_of_a_starts_run_is_placed_as_at_every_member() {
    let tol = Tol::witness();
    let mut found = Found::default();
    for steep in [0.000_976_562_5, 0.031_25, 1.0] {
        // Where the arc's sagitta, `s·d²/4`, passes through the band.
        let reach = (4.0 * 40.0 * tol.eps() / steep).sqrt().min(0.5);
        let mid = 0.5 * reach;
        let family = Family {
            net: hump([0.0, -0.5 * steep * mid, steep * (1.0 - mid)]),
            moves: vec![0.0, -0.5 * steep, -steep],
            span: (0.0, 1.0),
            form: 0,
        };
        found.about_the_turns(&family, tol, mid - tol.eps(), 120);
    }
    found.hold(0, 60);
}

/// **No member refuses beside a start on the plane**, over the slope there:
/// one whose slope is a few roundings is posed past the session's box, and
/// refuses. Red where the pose is asked at `f64` alone: the box answers and
/// leaves nothing open.
#[test]
fn no_member_refuses_beside_a_start_on_the_plane() {
    let family = Family {
        net: hump([0.0, 0.0, 0.25]),
        moves: vec![0.0, 1.0, 0.0],
        span: (0.0, 1.0),
        form: 0,
    };
    let mut found = Found::default();
    let at = 6.25e-5;
    found.read(&family, Tol::witness(), at, at * (1.0 - 1e-12));
    let t = &found.tally;
    assert_eq!((t.refused, found.mute.len()), (0, 0), "{found:?}");
}

/// **A box that leaves nothing open holds its witness's record**, else no
/// leaf certifies there. Red where the pose is asked at `f64` alone, whose
/// verdict no enclosure then has.
#[test]
fn a_clean_box_holds_its_witnesss_record() {
    let family = Family {
        net: hump([0.0, 0.25, 0.5]),
        moves: vec![0.0, 0.0, 1.0],
        span: (0.0, 1.0),
        form: 0,
    };
    let mut found = Found::default();
    found.read(&family, Tol::witness(), 0.0, 1e-6);
    found.tally.holds("a line rising from the plane", 1);
}

/// A quadratic over `[0, 1]` at `heights`, straight along `x`.
fn hump(heights: [f64; 3]) -> NurbsCurve3<f64> {
    along_x(2, &heights, vec![1.0; 3])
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
        let got = at_f64(hump(heights), 0, band);
        let open = bracket.finish().escalations;
        let got: Vec<_> = got.unwrap().into_iter().map(|m| m.0).collect();
        assert_eq!(got, says, "{search}");
        if let Some(first) = open.first() {
            left.push(format!("{search}: {} open, {first:?}", open.len()));
        }
    }
    assert!(left.is_empty(), "{}:\n{}", left.len(), left.join("\n"));
}

/// **Places at an end agree within the band in space, and not in the
/// parameter**: two crossings `6 ε` apart along a span from its start are
/// one place at a hundredth of a unit of speed, and at a hundred, places
/// `500 ε` apart are two. Red with the band taken for a distance in the
/// parameter.
#[test]
fn two_places_at_an_end_are_compared_by_the_spans_speed() {
    let tol = Tol::witness();
    let eps = tol.eps();
    let met = |speed: f64, off: f64| {
        // Shallow, so the start is on the plane, which the span meets `off`
        // along it.
        let start = -0.1 * off;
        let net = along_x(1, &[start, start + 0.1 * speed], vec![1.0; 2])
            .map_points(|q| Point3::new(0.995 * speed * q.x, q.y, q.z));
        let met = at_f64(net, 0, Band::linear(tol).unwrap()).unwrap();
        assert_eq!((met.len(), met[0].0), (1, "start"));
        met[0].clone()
    };
    let (near, far) = (met(0.01, 0.0), met(0.01, 6.0 * eps));
    assert_ne!(near.1, far.1, "two places");
    assert_eq!(near, far);
    let fast = met(100.0, 0.0);
    let at = 5.0 * eps;
    assert_ne!(fast, Met(fast.0, (at, at), fast.2));
}

fn at_f64(net: NurbsCurve3<f64>, form: usize, band: Band) -> Option<Vec<Met>> {
    let speed = [0.0, 1.0].map(|t| net.deriv(t).norm());
    met(net, (0.0, 1.0), &surface(form), band, speed, |lo, hi| {
        (lo, hi)
    })
}

/// **What `clear` puts back is all that a refusal on the pose leaves open**:
/// a carrier longer than the session's box, its middle coefficient in the
/// gap. Red with the piece's own readings not put back.
#[test]
fn a_refusal_on_the_pose_leaves_its_prune_open() {
    let band = Band::new(1e-9, 1e-8).unwrap();
    let net = hump([0.25, 5e-9, -0.5]).map_points(|q| Point3::new(1500.0 * q.x, q.y, q.z));
    let bracket = Bracket::open();
    let got = at_f64(net, 0, band);
    let open = bracket.finish().escalations;
    assert!(got.is_none(), "{got:?}");
    assert!(
        !open.is_empty(),
        "the refusal claims to have met nothing undecided"
    );
}

/// **Which side of the surface a span without a meeting lies on is on the
/// record**: a leaf on the other side from the witness answers "no meeting"
/// as it does, and nothing else would part them. A line inside a cylinder,
/// and the same line outside it. Red where neither the table nor the walk's
/// close leaves the ends' sides on the record.
#[test]
fn a_span_past_the_band_leaves_its_side_on_the_record() {
    let band = Band::new(1e-9, 1e-8).unwrap();
    let [inside, outside] = [0.45, 1.45].map(|from| {
        let net = hump([0.0, 0.1, 0.2]).map_points(|q| Point3::new(from + 0.1 * q.x, q.y, q.z));
        let bracket = Bracket::open();
        let got = at_f64(net, 1, band);
        assert_eq!(got, Some(vec![]), "a line from x = {from} meets nothing");
        bracket.finish().verdicts
    });
    assert_ne!(inside, outside, "the two sides leave one record");
}

/// **An edge that turns well clear of the plane reads clear over a box, and
/// leaves nothing open**: where it turns is looked for, and nothing rests on
/// it. The first turns at the middle of its span, where no halving shows
/// which half holds the turn.
///
/// Red where the search for the turn goes on the record, and where a turn not
/// found refuses instead of cutting the piece.
#[test]
fn a_turn_clear_of_the_plane_leaves_nothing_open_over_a_box() {
    let band = Band::linear(Tol::witness()).unwrap();
    for h in [
        vec![1.25, -0.75, 1.25],
        vec![1.1, -0.39, 0.7],
        vec![0.6, -0.1, 0.9],
        vec![-0.5, 0.39, -0.5],
        vec![-1.3, 0.2, -0.45],
        vec![0.9, -0.1, -0.1, 0.9],
        vec![0.4, 0.1, -0.15, 0.8],
    ] {
        let n = h.len();
        let family = Family {
            net: along_x(n - 1, &h, vec![1.0; n]),
            moves: vec![1.0; n],
            span: (0.0, 1.0),
            form: 0,
        };
        for half in [0.0, 1e-12, 1e-9, 1e-6] {
            let bracket = Bracket::open();
            let met = family.over(Interval::from_bounds(-half, half), band);
            let open = bracket.finish().escalations;
            assert!(
                met.as_ref().is_some_and(Vec::is_empty) && open.is_empty(),
                "{h:?} ± {half:e}: {met:?}, open {open:?}"
            );
        }
    }
}

/// **A span that ends at its low point, over a box of nothing, where no halving
/// shows which half holds the turn**: at `f64` it touches the plane there. The
/// box refuses, and leaves open the sign that it could not read.
///
/// Red where the search's signs stay off the record though the end's piece is
/// not cut: the box refuses with nothing open.
#[test]
fn an_end_whose_turn_is_not_found_leaves_it_open() {
    // The pose's own band: at a wider one the halving finds the turn.
    let band = Band::new(1e-9, 1e-8).unwrap();
    let low = [
        0.552_022_644_385_472_8,
        -0.328_977_355_614_527_2,
        0.461_022_644_385_472_8,
        0.331_022_644_385_472_8,
        0.198_022_644_385_472_8,
        0.507_022_644_385_472_8,
        0.396_022_644_385_472_86,
    ];
    let family = Family {
        net: along_x(3, &low.map(|z| z + 0.8 * band.zero()), vec![1.0; 7]),
        moves: vec![1.0; 7],
        span: (0.0, 0.120_117_927_740_017_95),
        form: 0,
    };
    let touch = family.member(0.0, band);
    assert!(
        touch.as_ref().is_some_and(|met| met.len() == 1),
        "at f64: {touch:?}"
    );
    let bracket = Bracket::open();
    let met = family.over(Interval::from_bounds(0.0, 0.0), band);
    let open = bracket.finish().escalations;
    assert!(
        met.is_none() && !open.is_empty(),
        "over a box: {met:?}, open {open:?}"
    );
}

/// **Four hundred edges that turn, each well clear of the plane, over a box of
/// nothing**: every one reads clear and leaves nothing open. Their heights are
/// a tenth or more from the plane, on a side of it, and they turn once or more.
#[test]
fn seeded_turns_clear_of_the_plane_leave_nothing_open() {
    let band = Band::linear(Tol::witness()).unwrap();
    let mut state = 0x2545_f491_4f6c_dd1d_u64;
    let mut unit = || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        (state >> 11) as f64 / (1u64 << 53) as f64
    };
    for case in 0..400 {
        let n = 3 + case % 4;
        let side = if unit() < 0.5 { -1.0 } else { 1.0 };
        let mut h: Vec<f64> = (0..n).map(|_| side * (0.1 + unit())).collect();
        // One in four is symmetric: it turns at the middle of its span, where
        // no halving shows which half holds the turn.
        if case % 16 < 4 {
            for k in 0..n / 2 {
                h[n - 1 - k] = h[k];
            }
        }
        let family = Family {
            net: along_x(n - 1, &h, vec![1.0; n]),
            moves: vec![1.0; n],
            span: (0.0, 1.0),
            form: 0,
        };
        let bracket = Bracket::open();
        let met = family.over(Interval::from_bounds(0.0, 0.0), band);
        let open = bracket.finish().escalations;
        assert!(
            met.as_ref().is_some_and(Vec::is_empty) && open.is_empty(),
            "case {case}, {h:?}: {met:?}, open {open:?}"
        );
    }
}
