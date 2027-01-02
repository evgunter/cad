//! **`profile::seg`'s pair and ray readers against the plane instance**,
//! `geom_brep::curve_pair::InOnePlane`: one pair, or one ray, read by both,
//! and the two answers compared.
//!
//! `seg` is not taken at its word. A **referee** that is neither reader
//! ([`apart_by`]: the least distance between the two segments, from their
//! ends, their carriers' crossings and their common normals) says which
//! side a difference bears out. Every difference is one of [`Difference`]'s,
//! each with its ruling, or it is a fault that [`judge_pair`] refuses to
//! name. A corpus says which of them it holds today.
//!
//! Compiled into both of the crate's test binaries: the rows and the reach
//! fuzz are unit tests, the rejection rows an integration suite.
#![allow(dead_code)] // each binary uses the half that its corpora need
#![allow(unreachable_pub)] // why: root Cargo.toml, the `unreachable_pub` stanza
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::any::Any;
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};

use geom::StoresFoot;
use geom_brep::SketchLine;
use geom_brep::curve_pair::{InOnePlane, MeetFault, MeetingKind, SketchSpan, SpanEnd};
use geom_core::{Arc2, Band, Decide, Interval, Point2, Sym, Tol, UnitVec2};
use profile::test_support::{
    CarrierAsRead, ContactAsRead, PairAsRead, RayAsRead, SegmentAsRead, pairs_and_rays_as_read,
};
use profile::{ConstructedLoop, ConstructedProfile, Profile, SketchPlane};

type P = (f64, f64);

/// A scalar that both readers run at.
pub trait Lane: StoresFoot {
    /// How many pairs and rays a test compares at this scalar
    /// where it reads them for its own sake. [`still_there`] compares all.
    const AS_IT_RUNS: usize;
    /// Its value, or the middle of what encloses it.
    fn mid(self) -> f64;
}

impl Lane for f64 {
    const AS_IT_RUNS: usize = 40;

    fn mid(self) -> f64 {
        self
    }
}

impl Lane for Interval {
    const AS_IT_RUNS: usize = 12;

    fn mid(self) -> f64 {
        geom_core::interval::middle_of(self)
    }
}

impl Lane for Sym<Interval> {
    const AS_IT_RUNS: usize = 2;

    fn mid(self) -> f64 {
        self.value().mid()
    }
}

/// `f` in a session of the symbolic lane, under the shipped rules.
pub fn in_session<R>(f: impl FnOnce() -> R) -> R {
    let budget = geom_core::SymBudget {
        max_terms: 4096,
        max_degree: 128,
    };
    geom_core::sym::with_session_rules(budget, geom_core::SymRules::shipped(), f).0
}

/// **Where the two readers differ, and who is right.**
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Difference {
    /// One meeting, and the instance leaves open whether the two cross there,
    /// where `seg` reads a crossing: the other root of a shallow chord, one
    /// end of which is a joint. `seg` is right, and its pass refuses either
    /// way (`work/ovoid/the-other-root-of-a-shallow-chord-has-no-kind.md`).
    KindLeftOpen,
    /// One meeting, a touch as `seg` has it, and the instance leaves its kind
    /// open: the carriers are so large that their rounding is wider than the
    /// band's zero. Neither is wrong, and `seg`'s pass refuses either way. A run
    /// admits no such carrier (`crates/geom-core/README.md`, "Stored lengths").
    TouchLeftOpenPastTheReach,
    /// One meeting, an end's as the instance has it, and `seg` reads a
    /// crossing or a tangency inside both segments. The instance is right: an
    /// end is within the band's zero of the other segment there, so it owns
    /// the stretch (C5's end rule).
    AnEndOwnsTheMeeting,
    /// One meeting, a crossing or a tangency inside both segments as the instance
    /// has it, and `seg` reads a touch at an end. The instance is right: no end is within the band's zero
    /// of the other segment all the way to it. `seg`'s margin along an arc near a
    /// full turn takes a place well inside the arc for its end, as for
    /// [`Self::SegTouchesPastAnArcsEnd`].
    SegReadsAnEndThere,
    /// `seg` escalates and the instance answers, as the referee has it. The
    /// instance is right: it reads a question that `seg` left in the band.
    SegEscalates,
    /// `seg` answers and the instance refuses, on the predicate named.
    /// Neither is wrong, and a profile that `seg` validates would refuse
    /// (`work/ovoid/`: the rows this differential filed).
    InstanceRefuses(Option<geom_core::Predicate>),
    /// `seg` reads a touch between two segments that are past the band of
    /// each other, one of them an arc near a full turn. The instance is
    /// right: `arc_span`'s margin moves by `cos(θ/4)` of the distance past
    /// the arc's end (its doc), so the band there reaches further.
    SegTouchesPastAnArcsEnd,
    /// Each reads one meeting, at places that the segments stay within the band
    /// between, and `seg`'s is no crossing, or one that is the rounding's
    /// ([`crosses_by_rounding`]), or that is on the arc of the instance's touch. Neither is wrong: it is one stretch, and each
    /// names a point of it, `seg` the carriers' and the instance the end that is
    /// on it.
    OneStretchNamedElsewhere,
    /// `seg` reads an overlap, or a crossing in a stretch where the instance has
    /// a meeting that is not at it, and the instance names what that meeting's
    /// stretch took in (`Meetings::took_in`). Neither is wrong, and a pass that
    /// excuses the meeting reads that it excuses more.
    StretchNamesWhatItTookIn,
    /// `seg` reads an overlap where the instance has a meeting, and says no more
    /// of. `seg` is right: the run is longer than a point, and the meeting does not
    /// say so
    /// (`work/ovoid/a-meeting-does-not-say-how-far-its-stretch-runs.md`).
    StretchAsAPoint,
    /// The instance reads a meeting of two segments that are apart. `seg`
    /// is right: the band there is finer than the rounding of the points'
    /// own coordinates
    /// (`work/ovoid/a-sketch-pair-far-from-the-origin-reads-a-meeting-past-a-fine-band.md`).
    MeetsPastAFineBand,
    /// The two overlap for longer than the escalation, and `seg` gives the
    /// overlap's ends as touches, or one of them: its charge for rounding, at
    /// ends that stand far from the origin, is longer than the overlap, or the two
    /// are arcs near a full turn, and by its margin there each one's end is on the
    /// other. The instance is right, and `seg`'s pass refuses either way: two
    /// neighbours' shared end is one point to the instance, and no overlap.
    SegTouchesAtTheEndsOfARun,
    /// The two overlap for longer than the escalation, and `seg` reads them
    /// apart. The instance is right: `seg` reads the side of an end that
    /// stands far from the origin, at a band finer than that end's own
    /// rounding.
    SegMissesARun,
    /// `seg` places a meeting off one of the segments: it solves for the
    /// crossing of two lines that are parallel to the rounding of their
    /// points, at a band finer than that. The instance is right, and
    /// `seg`'s pass refuses either way.
    SegPlacesItOffTheSegments,
    /// The instance reads a meeting that `seg` leaves out beside the one it
    /// gives: an arc's far end, come round to the other arc near their joint.
    /// The instance is right. `seg`'s pass can read such a joint clear, and
    /// the loop is refused all the same, by the next segment, which starts
    /// at that end.
    SegLeavesAMeetingOut,
}

impl Difference {
    /// Its name, and the predicate that the instance refused on.
    pub fn name(self) -> String {
        match self {
            Self::InstanceRefuses(Some(why)) => format!("InstanceRefuses {why}"),
            other => format!("{other:?}"),
        }
    }
}

/// What a reader says that two segments do where they meet.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    /// One of them ends there.
    AtEnd,
    /// They cross.
    Crossing,
    /// They touch, inside both.
    Touch,
    /// It is left open.
    Open,
}

impl From<ContactAsRead> for Kind {
    fn from(read: ContactAsRead) -> Self {
        match read {
            ContactAsRead::Touch | ContactAsRead::SharedVertex => Self::AtEnd,
            ContactAsRead::Crossing => Self::Crossing,
            ContactAsRead::Tangency => Self::Touch,
        }
    }
}

impl<T: Lane> From<MeetingKind<T>> for Kind {
    fn from(read: MeetingKind<T>) -> Self {
        match read {
            MeetingKind::AtEnd => Self::AtEnd,
            MeetingKind::Crossing => Self::Crossing,
            MeetingKind::Touch { .. } => Self::Touch,
            MeetingKind::Undecided => Self::Open,
            MeetingKind::Along => unreachable!("a point of a run, and the pair shares none"),
        }
    }
}

/// What one reader says of a pair.
enum Said {
    /// They meet at these points, none if they are apart.
    Points(Vec<(P, Kind)>),
    /// They share a run of positive length.
    Run,
    /// They meet at these points, and a stretch of one took in more than its
    /// point.
    Beside(Vec<(P, Kind)>),
    /// It refuses.
    Undecided(Option<geom_core::Predicate>),
}

fn at<T: Lane>(p: Point2<T>) -> P {
    (p.x.mid(), p.y.mid())
}

/// The segment as a span of its sketch plane, from the points and the
/// carrier that `seg` reads.
pub fn lowered<T: Lane>(s: &SegmentAsRead<T>) -> SketchSpan<T> {
    let [a, b] = s.ends;
    let arc = |arc| SketchSpan::arc(a, b, arc).expect("an arc that profile built is a span");
    match s.carrier {
        CarrierAsRead::Line(along, length) => {
            SketchSpan::line(&SketchLine::along(a, along, length), b)
        }
        CarrierAsRead::Arc(on) => arc(on),
        CarrierAsRead::FullTurn(on) => arc(on).endless(),
    }
}

fn by_the_instance<T: Lane>(
    [a, b]: [SketchSpan<T>; 2],
    vertices: &[[usize; 2]],
    band: Band,
) -> Said {
    let end = |k: usize| [SpanEnd::Start, SpanEnd::Stop][k];
    let vertices: Vec<_> = vertices.iter().map(|&[a, b]| (end(a), end(b))).collect();
    match InOnePlane::in_sketch(a, b)
        .sharing(&vertices, band)
        .meet(band)
    {
        Err(refusal) => Said::Undecided(match refusal.fault {
            MeetFault::Escalated(why) => Some(why.predicate),
            _ => None,
        }),
        Ok(met) if met.shares_a_run() => Said::Run,
        Ok(met) => {
            let points = met.points.iter();
            let points = points
                .map(|m| ((m.point.x.mid(), m.point.y.mid()), m.kind.into()))
                .collect();
            if met.took_in.is_empty() {
                Said::Points(points)
            } else {
                Said::Beside(points)
            }
        }
    }
}

/// A segment as the referee reads it.
#[derive(Clone, Copy)]
enum Shape {
    Line(P, P),
    Arc {
        c: P,
        r: f64,
        ends: [P; 2],
        sweep: f64,
    },
}

fn less(p: P, q: P) -> P {
    (p.0 - q.0, p.1 - q.1)
}

fn plus(p: P, u: P, t: f64) -> P {
    (p.0 + u.0 * t, p.1 + u.1 * t)
}

fn dot(u: P, v: P) -> f64 {
    u.0 * v.0 + u.1 * v.1
}

fn far(p: P, q: P) -> f64 {
    (p.0 - q.0).hypot(p.1 - q.1)
}

impl Shape {
    /// `s` about `origin`.
    fn of<T: Lane>(s: &SegmentAsRead<T>, origin: P) -> Self {
        let ends = s.ends.map(|p| less(at(p), origin));
        let arc = |on: Arc2<T>, sweep: f64| Self::Arc {
            c: less(at(on.centre), origin),
            r: on.radius.mid(),
            ends,
            sweep,
        };
        match s.carrier {
            CarrierAsRead::Line(..) => Self::Line(ends[0], ends[1]),
            CarrierAsRead::Arc(on) => arc(on, on.sweep.mid()),
            CarrierAsRead::FullTurn(on) => arc(on, core::f64::consts::TAU),
        }
    }

    fn ends(self) -> [P; 2] {
        match self {
            Self::Line(a, b) => [a, b],
            Self::Arc { ends, .. } => ends,
        }
    }

    /// How far along an arc, the way it sweeps, the direction of `q` is.
    fn turned(self, q: P) -> f64 {
        let Self::Arc { c, ends, sweep, .. } = self else {
            unreachable!("a line does not turn")
        };
        let angle = |p: P| (p.1 - c.1).atan2(p.0 - c.0);
        ((angle(q) - angle(ends[0])) * sweep.signum()).rem_euclid(core::f64::consts::TAU)
    }

    /// Its point nearest `q`.
    fn foot(self, q: P) -> P {
        match self {
            Self::Line(a, b) => {
                let u = less(b, a);
                plus(a, u, (dot(less(q, a), u) / dot(u, u)).clamp(0.0, 1.0))
            }
            Self::Arc { c, r, ends, sweep } => {
                let from = far(q, c);
                if from > 0.0 && self.turned(q) <= sweep.abs() {
                    plus(c, less(q, c), r / from)
                } else if far(q, ends[0]) <= far(q, ends[1]) {
                    ends[0]
                } else {
                    ends[1]
                }
            }
        }
    }

    /// Its radius, and none for a line.
    fn radius(self) -> f64 {
        match self {
            Self::Line(..) => 0.0,
            Self::Arc { r, .. } => r,
        }
    }

    /// How far `q` is from its carrier.
    fn off(self, q: P) -> f64 {
        match self {
            Self::Line(a, b) => {
                let (u, w) = (less(b, a), less(q, a));
                (u.0 * w.1 - u.1 * w.0).abs() / far(a, b)
            }
            Self::Arc { c, r, .. } => (far(q, c) - r).abs(),
        }
    }

    /// The largest number that its arithmetic passes through.
    fn size(self) -> f64 {
        let r = match self {
            Self::Line(..) => 0.0,
            Self::Arc { c, r, .. } => r + far(c, (0.0, 0.0)),
        };
        let [a, b] = self.ends().map(|p| far(p, (0.0, 0.0)));
        r.max(a).max(b)
    }

    /// Its point a share `t` of the way along it.
    fn along(self, t: f64) -> P {
        match self {
            Self::Line(a, b) => plus(a, less(b, a), t),
            Self::Arc { c, ends, sweep, .. } => {
                let (sin, cos) = (sweep * t).sin_cos();
                let v = less(ends[0], c);
                (c.0 + v.0 * cos - v.1 * sin, c.1 + v.0 * sin + v.1 * cos)
            }
        }
    }

    /// What share of the way along it its point `p` is.
    fn share(self, p: P) -> f64 {
        match self {
            Self::Line(a, b) => dot(less(p, a), less(b, a)) / dot(less(b, a), less(b, a)),
            Self::Arc { sweep, .. } => {
                let share = self.turned(p) / sweep.abs();
                // Just behind the start, which is most of a turn past it.
                if share > 1.0 && far(p, self.ends()[0]) < far(p, self.ends()[1]) {
                    0.0
                } else {
                    share.min(1.0)
                }
            }
        }
    }
}

/// Points near which two segments are nearest, apart from their ends: where
/// their carriers cross, and where they have a common normal.
fn stations(s: Shape, o: Shape) -> Vec<P> {
    let mut out = Vec::new();
    let secant = |out: &mut Vec<P>, mid: P, u: P, half2: f64| {
        if half2 >= 0.0 {
            out.extend([half2.sqrt(), -half2.sqrt()].map(|h| plus(mid, u, h)));
        }
    };
    match (s, o) {
        (Shape::Line(a, b), Shape::Line(p, q)) => {
            let (u, v) = (less(b, a), less(q, p));
            let w = less(p, a);
            let turn = u.0 * v.1 - u.1 * v.0;
            if turn != 0.0 {
                out.push(plus(a, u, (w.0 * v.1 - w.1 * v.0) / turn));
            }
        }
        (Shape::Line(a, b), Shape::Arc { c, r, .. })
        | (Shape::Arc { c, r, .. }, Shape::Line(a, b)) => {
            let u = less(b, a);
            let u = (u.0 / far(a, b), u.1 / far(a, b));
            let foot = plus(a, u, dot(less(c, a), u));
            let off = far(foot, c);
            secant(&mut out, foot, u, (r - off) * (r + off));
            out.extend([foot, plus(c, (-u.1, u.0), r), plus(c, (-u.1, u.0), -r)]);
        }
        (Shape::Arc { c, r, .. }, Shape::Arc { c: d, r: q, .. }) => {
            // From the smaller circle's centre, where nothing of the
            // larger one's size is squared.
            let ((c, r), (d, q)) = if r <= q {
                ((c, r), (d, q))
            } else {
                ((d, q), (c, r))
            };
            let between = far(c, d);
            if between > 0.0 {
                let u = less(d, c);
                let u = (u.0 / between, u.1 / between);
                let x = 0.5 * ((between - q) * ((between + q) / between) + r * (r / between));
                secant(&mut out, plus(c, u, x), (-u.1, u.0), (r - x) * (r + x));
                out.extend([r, -r].map(|h| plus(c, u, h)));
                out.extend([q, -q].map(|h| plus(d, u, h)));
            }
        }
    }
    out
}

/// **The referee**: the least distance between the two, and how far its own
/// rounding may put that off.
fn apart_by(s: Shape, o: Shape) -> (f64, f64) {
    let mut least = f64::INFINITY;
    for q in stations(s, o).into_iter().chain(s.ends()).chain(o.ends()) {
        for (x, y) in [(s, o), (o, s)] {
            let foot = x.foot(q);
            least = least.min(far(foot, y.foot(foot)));
        }
    }
    (least, 64.0 * f64::EPSILON * s.size().max(o.size()))
}

/// Past how many escalations two segments that meet nowhere are answered, where the
/// band is no finer than what their numbers round to: up to there a reader of their
/// distance may leave it in the band, and one of long arcs side by side may run out of
/// readings (`PARTED_VISITS`, `geom_brep::curve_pair::plane`). All but a few in a
/// million drawn there are within 1.0001.
pub const AT_THE_EDGE: f64 = 1.1;

/// **How near the far ends of a corner's two legs come to the other leg**, `pair`'s
/// first leg running to the corner and its second from there: the lesser of the two
/// distances, and the referee's rounding.
pub fn far_ends_off<T: Lane>(pair: &[SegmentAsRead<T>; 2]) -> (f64, f64) {
    let origin = (pair[0].ends[1].x.mid(), pair[0].ends[1].y.mid());
    let [s, o] = [0, 1].map(|k| Shape::of(&pair[k], origin));
    let off = |q: P, from: Shape| far(q, from.foot(q));
    let least = off(s.ends()[0], o).min(off(o.ends()[1], s));
    (least, 64.0 * f64::EPSILON * s.size().max(o.size()))
}

/// Whether `s` stays within `reach` of `o` all the way from `p` to `q`.
fn stays_within(s: Shape, o: Shape, [p, q]: [P; 2], reach: f64) -> bool {
    let [from, to] = [p, q].map(|p| s.share(s.foot(p)));
    (0..=16).all(|k| {
        let on = s.along(from + (to - from) * f64::from(k) / 16.0);
        far(on, o.foot(on)) <= reach
    })
}

/// **Whether `p` and `q` are one crossing of the carriers, solved for twice**: the
/// two stand no farther apart between them than `rounding` ([`stored_apart`]), which over
/// a shallow angle is a long way along. It asks the carriers, since an end that `q`
/// is at may stand a zero off the other segment's.
fn one_root(s: Shape, o: Shape, [p, q]: [P; 2], rounding: f64) -> bool {
    let [from, to] = [p, q].map(|p| s.share(s.foot(p)));
    (0..=16).all(|k| o.off(s.along(from + (to - from) * f64::from(k) / 16.0)) <= rounding)
}

/// **How far two carriers of these radii are off each other by the rounding of their
/// stored numbers alone**, beside a vertex `far` from the origin: what every judge
/// here allows a crossing.
///
/// In half-units of the three sizes' sum, 18. A centre is a product, a quotient and a
/// sum to each coordinate, `3√2` on the plane, and a radius and the vertex are a
/// rounding each: `3√2 + 2` for each carrier, 12.5 for the two. A judge's own reading
/// of the depth is four more. The last 1.5 is the reader's own reading of it, which
/// is a rounding for each radius and one for the vertex off what a judge reads: it
/// charges 16 half-units of the radii to an extreme that it has computed, so a judge
/// that allowed only the 16.5 would fault it at the edge of that.
///
/// It is a bound and not what drawing makes: the most seen on drawn corners is 1.6. So
/// a crossing of 2 to 18 half-units is allowed though no rounding made it.
pub fn stored_apart(radii: [f64; 2], far: f64) -> f64 {
    18.0 * f64::EPSILON / 2.0 * (radii[0] + radii[1] + far)
}

/// The two ends of the segments' overlap, where it is longer than `escalate`
/// and they stay within `zero` of each other over it.
fn overlap([s, o]: [Shape; 2], (escalate, zero): (f64, f64)) -> Option<[P; 2]> {
    let found = |s: Shape, o: Shape| {
        let on = move |&e: &P| far(e, o.foot(e)) <= zero;
        s.ends().into_iter().filter(on)
    };
    let ends: Vec<P> = found(s, o).chain(found(o, s)).collect();
    ends.iter()
        .flat_map(|&p| ends.iter().map(move |&q| [p, q]))
        .filter(|&[p, q]| far(p, q) > escalate && stays_within(s, o, [p, q], zero))
        .max_by(|&[p, q], &[t, u]| far(p, q).total_cmp(&far(t, u)))
}

/// **How far apart two segments can be where `seg` reads a touch**, in the
/// band's zero `z`: `(apart − z)·kept` is at most this many of it.
///
/// `seg` reads a point `q` within an arc of sweep `θ` where
/// `|q − apex| − |end − apex| ≤ z` (`arc_span`). The chord from the apex to
/// the end leaves the circle at the angle `θ/4`, so `q` a length `t` past the
/// end along the circle, and `r` inside it, reads `t·cos(θ/4) − r·sin(θ/4)`,
/// and `cos(θ/4)` is what [`kept`] gives. A touch is read at one of two:
///
/// - **an end of the other segment**, within `z` of the circle. At `r = z`
///   it reads as in the arc up to `t·kept = z·(1 + sin(θ/4)) ≤ 2z`, and it
///   is `t + z` from the arc at most: `(apart − z)·kept ≤ 2z`;
/// - **a place on both carriers**, past the end of both: `z/kept` past each,
///   so `apart·kept ≤ 2z`.
///
/// So where `kept` is one, two segments three zeros apart at most. The
/// thousandth is the second order of the two lengths.
const SEG_REACHES: f64 = 2.002;

/// **Whether the two carriers cross only by the `rounding` of their numbers**
/// ([`stored_apart`]):
/// the extreme of their distance that comes nearest passes zero by no more. Two
/// circles drawn to touch are stored so, and where their bends are near each other
/// the crossings that the rounding makes stand centimetres from the touch.
fn crosses_by_rounding(pair: [Shape; 2], rounding: f64) -> bool {
    let passes = match pair {
        [Shape::Line(..), Shape::Line(..)] => return false,
        [Shape::Line(a, b), Shape::Arc { c, r, .. }]
        | [Shape::Arc { c, r, .. }, Shape::Line(a, b)] => {
            let (u, w) = (less(b, a), less(c, a));
            r - (u.0 * w.1 - u.1 * w.0).abs() / far(a, b)
        }
        [Shape::Arc { c, r, .. }, Shape::Arc { c: d, r: q, .. }] => {
            let between = far(c, d);
            (r + q - between).abs().min((between - (r - q).abs()).abs())
        }
    };
    passes.abs() <= rounding
}

/// How much of a distance past an arc's end `seg`'s span margin keeps.
fn kept(s: Shape) -> f64 {
    match s {
        Shape::Line(..) => 1.0,
        Shape::Arc { sweep, .. } => (sweep / 4.0).cos().abs(),
    }
}

/// **Who is right about one meeting at `m`** that `seg` reads as `read` and
/// the instance as `kind`, which is none of them. `None` where the segments
/// themselves bear out neither [`Difference`] of a kind.
fn judge_kind(
    [s, o]: [Shape; 2],
    m: P,
    (read, kind): (&[Kind], Kind),
    (zero, slack, stored): (f64, f64, f64),
) -> Option<Difference> {
    let mut ends = [(s, o), (o, s)]
        .into_iter()
        .flat_map(|(s, o)| s.ends().map(|e| (s, o, e)));
    match kind {
        // An end stands there, within the zero of the other segment. A root that
        // is within the zero of the end is the end's, and keeps its own place.
        Kind::AtEnd => ends
            .any(|(_, o, e)| far(e, m) <= zero + slack && far(e, o.foot(e)) <= zero + slack)
            .then_some(Difference::AnEndOwnsTheMeeting),
        // By `seg`'s margin along the arc an end is there ([`SEG_REACHES`]). None is within the
        // zero of the other segment all the way from here, as one that owned
        // the meeting would be. `seg` reads the margin off the points as they are
        // stored, so it is off by their rounding.
        Kind::Crossing | Kind::Open | Kind::Touch
            if read.iter().all(|&kind| kind == Kind::AtEnd) =>
        {
            let mut near = ends
                .filter(|&(s, _, e)| far(e, m) * kept(s) <= SEG_REACHES * zero + slack + stored)
                .peekable();
            let owned = |(s, o, e)| stays_within(s, o, [e, m], zero - slack);
            (near.peek().is_some() && !near.any(owned)).then_some(Difference::SegReadsAnEndThere)
        }
        Kind::Open if read.contains(&Kind::Crossing) => Some(Difference::KindLeftOpen),
        Kind::Open if read == [Kind::Touch] && slack > zero => {
            Some(Difference::TouchLeftOpenPastTheReach)
        }
        Kind::Crossing | Kind::Open | Kind::Touch => None,
    }
}

/// **How the two readers' answers on one pair compare**: `None` where they
/// agree, and the points they give lie within the escalation of each other.
///
/// # Errors
///
/// What is wrong, where a difference is none of [`Difference`]'s, or where
/// the referee contradicts what the two agree on.
pub fn judge_pair<T: Lane>(p: &PairAsRead<T>, band: Band) -> Result<Option<Difference>, String> {
    let origin = at(p.pair[0].ends[0]);
    let [s, o] = [0, 1].map(|k| Shape::of(&p.pair[k], origin));
    let (apart, slack) = apart_by(s, o);
    let (zero, escalate) = (band.zero(), band.escalate());
    let near = apart <= escalate + slack;
    let clear = apart > zero - slack;
    let met = by_the_instance(
        [lowered(&p.pair[0]), lowered(&p.pair[1])],
        &p.vertices,
        band,
    );
    let seg = match &p.read {
        Err(why) => Said::Undecided(*why),
        Ok(None) => Said::Run,
        Ok(Some(contacts)) => {
            // It reads past a shared vertex, and does not list it.
            let vertices = p.vertices.iter().map(|&[end, _]| {
                let vertex = at(p.pair[0].ends[end]);
                (vertex, Kind::AtEnd)
            });
            let contacts = contacts.iter().map(|&(c, k)| (at(c), k.into()));
            Said::Points(contacts.chain(vertices).collect())
        }
    };
    // About how finely the points are stored where they stand.
    let stored_to = p
        .pair
        .iter()
        .flat_map(|s| s.ends)
        .map(at)
        .fold(0.0, |size: f64, p| size.max(p.0.abs()).max(p.1.abs()))
        * 16.0
        * f64::EPSILON;
    let wrong = |what: &str| {
        Err(format!(
            "{}: {what}; {apart:e} apart by the referee, band {zero:e} to {escalate:e}; {p:?}",
            T::NAME
        ))
    };
    let kept = kept(s).min(kept(o));
    let points = |list: &[(P, Kind)]| {
        list.iter()
            .map(|&(p, _)| less(p, origin))
            .collect::<Vec<_>>()
    };
    let (met, stretch) = match met {
        Said::Beside(m) => (Said::Points(m), Difference::StretchNamesWhatItTookIn),
        met => (met, Difference::StretchAsAPoint),
    };
    match (seg, met) {
        (Said::Beside(_), _) | (_, Said::Beside(_)) => {
            unreachable!("`seg` names no stretch, and the instance's is taken apart above")
        }
        (Said::Undecided(_), Said::Undecided(_)) => Ok(None),
        (Said::Points(m), Said::Undecided(why))
            if m.is_empty()
                && p.vertices.is_empty()
                && slack + stored_apart([0.0; 2], origin.0.hypot(origin.1)) < zero
                && apart > escalate * AT_THE_EDGE + slack =>
        {
            wrong(&format!(
                "the instance refuses two that stand apart, on {why:?}"
            ))
        }
        (_, Said::Undecided(why)) => Ok(Some(Difference::InstanceRefuses(why))),
        (Said::Undecided(_), Said::Points(m)) if m.is_empty() => {
            if clear {
                Ok(Some(Difference::SegEscalates))
            } else {
                wrong("the instance reads two that meet apart, and seg escalates")
            }
        }
        (Said::Undecided(_), _) => {
            if near {
                Ok(Some(Difference::SegEscalates))
            } else {
                wrong("the instance reads two that are apart as meeting, and seg escalates")
            }
        }
        (Said::Run, Said::Run) => Ok(None),
        (Said::Run, Said::Points(m)) if !m.is_empty() => Ok(Some(stretch)),
        (Said::Run, Said::Points(_)) => wrong("seg reads an overlap and the instance none"),
        (Said::Points(c), Said::Run) => {
            let Some(ends) = overlap([s, o], (escalate, zero + slack)) else {
                return wrong(
                    "the instance reads a run, and the two overlap no further than a point",
                );
            };
            // An arc's end just past the run's is there by `seg`'s margin.
            let at_an_end =
                |&p: &P| (ends.iter()).any(|&e| far(e, p) * kept <= SEG_REACHES * zero + slack);
            match &points(&c)[..] {
                [] if stored_to > zero => Ok(Some(Difference::SegMissesARun)),
                [] => wrong("the instance reads a run and seg reads the two apart"),
                touches if touches.iter().all(at_an_end) => {
                    Ok(Some(Difference::SegTouchesAtTheEndsOfARun))
                }
                _ => wrong("the instance reads a run and seg a contact inside it"),
            }
        }
        (Said::Points(c), Said::Points(m)) => match (c.is_empty(), m.is_empty()) {
            (true, true) if clear => Ok(None),
            (true, true) => wrong("both read two that meet apart"),
            (true, false) if stored_to > zero => Ok(Some(Difference::MeetsPastAFineBand)),
            (true, false) => wrong("seg reads two that meet apart"),
            (false, true) => {
                if clear && (apart - zero) * kept <= SEG_REACHES * zero + slack {
                    Ok(Some(Difference::SegTouchesPastAnArcsEnd))
                } else {
                    wrong("the instance reads two that meet apart")
                }
            }
            (false, false) if !near => wrong("both read two that are apart as meeting"),
            (false, false) => {
                let mut differ = None;
                for (at, kind) in m.iter().map(|&(p, kind)| (less(p, origin), kind)) {
                    let near =
                        |&&(q, _): &&(P, Kind)| far(at, less(q, origin)) <= 2.0 * escalate + slack;
                    let read: Vec<Kind> = c.iter().filter(near).map(|&(_, kind)| kind).collect();
                    if read.is_empty() || read.contains(&kind) {
                        continue;
                    }
                    match judge_kind([s, o], at, (&read, kind), (zero, slack, stored_to / 4.0)) {
                        Some(found) => differ = differ.max(Some(found)),
                        None => return wrong(&format!("seg reads {read:?} at {at:?}, a {kind:?}")),
                    }
                }
                let crosses: Vec<P> = (c.iter())
                    .filter(|(_, kind)| *kind == Kind::Crossing)
                    .map(|&(p, _)| less(p, origin))
                    .collect();
                let touches: Vec<P> = (m.iter())
                    .filter(|(_, kind)| *kind == Kind::Touch)
                    .map(|&(p, _)| less(p, origin))
                    .collect();
                let (c, m) = (points(&c), points(&m));
                let held = |p: P, q: P| stays_within(s, o, [p, q], escalate + slack);
                let ends = p.pair.iter().flat_map(|s| s.ends).map(at);
                let farthest = ends.fold(0.0, |most: f64, p| most.max(p.0.hypot(p.1)));
                let rounding = stored_apart([s, o].map(Shape::radius), farthest);
                // A place `seg` reads past an arc's end by its margin there.
                let off = |p: P| far(p, s.foot(p)).max(far(p, o.foot(p)));
                let past = |p| off(p) > zero - slack && off(p) * kept <= escalate + slack;
                for (one, other, seg_alone) in [(&m, &c, false), (&c, &m, true)] {
                    for &p in one {
                        let to = |q: &P| far(p, *q);
                        let nearest = other.iter().map(to).fold(f64::INFINITY, f64::min);
                        if nearest <= 2.0 * escalate + slack {
                            continue;
                        }
                        let found = if other.iter().any(|&q| held(p, q)) {
                            let twice = |&q: &P| one_root(s, o, [p, q], rounding);
                            let crosses = seg_alone
                                && crosses.contains(&p)
                                && !other.iter().any(twice)
                                && !touches.iter().any(|&q| held(p, q))
                                && !crosses_by_rounding([s, o], rounding);
                            match stretch {
                                Difference::StretchNamesWhatItTookIn if crosses => stretch,
                                _ if crosses => {
                                    return wrong(&format!(
                                        "the instance leaves out a crossing at {p:?}, of {m:?}"
                                    ));
                                }
                                _ => Difference::OneStretchNamedElsewhere,
                            }
                        } else if nearest * kept <= 2.0 * escalate + slack || (seg_alone && past(p))
                        {
                            Difference::SegTouchesPastAnArcsEnd
                        } else if seg_alone && stored_to > zero && off(p) > escalate + slack {
                            Difference::SegPlacesItOffTheSegments
                        } else if !seg_alone && off(p) <= zero + slack {
                            Difference::SegLeavesAMeetingOut
                        } else {
                            let who = if seg_alone { "seg" } else { "the instance" };
                            return wrong(&format!("{who} alone meets at {p:?}, of {c:?} {m:?}"));
                        };
                        differ = differ.max(Some(found));
                    }
                }
                Ok(differ)
            }
        },
    }
}

/// How the two compare on a ray.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum RayDifference {
    /// `seg` grazes, so that the walk turns to the next ray, and the
    /// instance answers.
    SegGrazes,
    /// `seg` counts, and the instance refuses.
    InstanceRefuses,
}

/// **How the two readers' answers on one ray compare**, the ray read by the
/// instance as a line that ends past the segment.
///
/// # Errors
///
/// What is wrong, where both answer and their counts differ.
pub fn judge_ray<T: Lane>(r: &RayAsRead<T>, band: Band) -> Result<Option<RayDifference>, String> {
    let shape = Shape::of(&r.segment, at(r.origin));
    let along = UnitVec2::chord(r.dir).0;
    let length = T::from_f64(4.0 * shape.size() + 1.0);
    let ray = SketchSpan::line(
        &SketchLine::along(r.origin, along, length),
        r.origin + along.get() * length,
    );
    match (
        r.count,
        by_the_instance([ray, lowered(&r.segment)], &[], band),
    ) {
        (None, Said::Undecided(_)) => Ok(None),
        (None, _) => Ok(Some(RayDifference::SegGrazes)),
        (Some(_), Said::Undecided(_)) => Ok(Some(RayDifference::InstanceRefuses)),
        (Some(n), Said::Points(m) | Said::Beside(m)) if m.len() == n => Ok(None),
        (Some(n), Said::Points(m) | Said::Beside(m)) => {
            Err(format!("seg counts {n}, the instance {m:?}: {r:?}"))
        }
        (Some(n), Said::Run) => Err(format!("seg counts {n}, the instance a run: {r:?}")),
    }
}

/// The differences that a corpus holds today: a test's name, and what its
/// pairs show. A test not listed shows none.
pub type Known = &'static [(&'static str, Shows)];

/// What the pairs of one test show.
#[derive(Clone, Copy, Debug)]
pub enum Shows {
    /// These, by name ([`Difference::name`]), and each of them.
    These(&'static [&'static str]),
    /// The first, and the second as well where the run's ε is the third or
    /// finer: a refusal over a box begins where the box's own rounding is wide
    /// against the band.
    TheseAndFrom(&'static [&'static str], &'static str, f64),
    /// Any that has a ruling: the pairs are drawn afresh in each run.
    Drawn,
}

/// The names that `case` lists at the run's ε, `None` where it draws.
fn listed(known: Known, case: &str) -> Option<BTreeSet<String>> {
    let set = |names: &[&str]| names.iter().map(|&name| name.to_owned()).collect();
    match known.iter().find(|(name, _)| *name == case).map(|k| k.1) {
        Some(Shows::These(names)) => Some(set(names)),
        Some(Shows::TheseAndFrom(names, finer, from)) => {
            let mut all: BTreeSet<_> = set(names);
            if Tol::witness().eps() <= from {
                all.insert(finer.to_owned());
            }
            Some(all)
        }
        None => Some(BTreeSet::new()),
        Some(Shows::Drawn) => None,
    }
}

thread_local! {
    /// The test whose pairs are read, where the thread is not named for it,
    /// and the differences that they showed.
    static CASE: RefCell<(Option<&'static str>, BTreeSet<String>)> = const {
        RefCell::new((None, BTreeSet::new()))
    };
}

thread_local! {
    /// How many each scalar has compared so far, by its name, and whether
    /// that is limited.
    static COMPARED: RefCell<(BTreeMap<&'static str, usize>, bool)> = const {
        RefCell::new((BTreeMap::new(), true))
    };
}

/// Whether the running test compares one more at `T`, which counts it.
pub fn one_more<T: Lane>() -> bool {
    COMPARED.with_borrow_mut(|(compared, limited)| {
        let compared = compared.entry(T::NAME).or_default();
        *compared += 1;
        !*limited || *compared <= T::AS_IT_RUNS
    })
}

/// **Holds what [`judge_pair`] says of a pair to what `known` lists for the
/// running test.**
pub fn hold(known: Known, judged: Result<Option<Difference>, String>) {
    let difference = judged.unwrap_or_else(|wrong| panic!("{wrong}"));
    let Some(name) = difference.map(Difference::name) else {
        return;
    };
    CASE.with_borrow_mut(|(case, shown)| {
        let thread = std::thread::current();
        let named = thread.name().and_then(|n| n.rsplit("::").next());
        let case = case.or(named).unwrap_or_default();
        if let Some(listed) = listed(known, case) {
            assert!(
                listed.contains(&name),
                "{case} does not list this difference: {name}"
            );
        }
        shown.insert(name);
    });
}

/// **Compares every pair and every ray of `p`**, as many as the running
/// test takes, each pair held to `known`.
pub fn compare<T: Lane>(p: &Profile<T>, known: Known, band: Band) {
    if !one_more::<T>() {
        return;
    }
    let (pairs, rays) = pairs_and_rays_as_read(p, band);
    for pair in pairs.iter().filter(|_| one_more::<T>()) {
        hold(known, judge_pair(pair, band));
    }
    for ray in rays.iter().filter(|_| one_more::<T>()) {
        if let Err(wrong) = judge_ray(ray, band) {
            panic!("{wrong}");
        }
    }
}

/// [`compare`] on `loops`, where `T` is a [`Lane`]: a helper that a suite
/// calls at every scalar asks this.
pub fn compare_at_a_lane<T: Decide + 'static>(
    loops: &[ConstructedLoop<T>],
    known: Known,
    band: Band,
) {
    fn at<T: Lane>(loops: &dyn Any, known: Known, band: Band) {
        if let Some(loops) = loops.downcast_ref::<Vec<ConstructedLoop<T>>>() {
            let built = ConstructedProfile::new(SketchPlane::xy(), loops.clone());
            compare(&built.into_profile(), known, band);
        }
    }
    let loops = loops.to_vec();
    // Set aside and dropped: a suite reads the decisions that its own build
    // took, and these are not that build's.
    let ((), record) = geom_core::sym::aside(|| {
        at::<f64>(&loops, known, band);
        at::<Interval>(&loops, known, band);
        at::<Sym<Interval>>(&loops, known, band);
    });
    record.discard();
}

/// **Runs `case`, all its pairs and rays compared, and asserts that it
/// shows every difference it lists**, so that a mend takes it off the list.
pub fn still_there(known: Known, case: &'static str, run: fn()) {
    CASE.set((Some(case), BTreeSet::new()));
    COMPARED.with_borrow_mut(|c| c.1 = false);
    run();
    let (_, shown) = CASE.take();
    if let Some(listed) = listed(known, case) {
        assert_eq!(shown, listed, "{case}: shown against listed");
    }
}

/// **Asserts that `named` is every test in `source`** but the one that asks, so that
/// a new row is compared in full too. A test is a `#[test]` and the next `fn`.
pub fn names_every_test(source: &str, named: &[&str]) {
    let tests = source.split("#[test]\n").skip(1).filter_map(|after| {
        let (_, from) = after.split_once("fn ")?;
        from.split_once('(').map(|(name, _)| name)
    });
    let missing: Vec<_> = tests
        .filter(|&name| {
            name != "every_row_shows_the_differences_it_lists" && !named.contains(&name)
        })
        .collect();
    assert!(missing.is_empty(), "not in the list of rows: {missing:?}");
}
