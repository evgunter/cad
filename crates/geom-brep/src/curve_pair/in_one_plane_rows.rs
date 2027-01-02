//! **Two spans in one plane, through both doors** ([`InOnePlane`]): each
//! pair in a sketch plane, on a plane record at the origin, and on one off
//! it and tilted; at `f64` and at `Interval`; in both orders. A span that a sketch
//! cannot hold is read on the two records alone.

#![allow(clippy::unwrap_used, clippy::panic)]

test_utils::gated_to![
    "crates/geom-brep/src/curve_pair.rs",
    "crates/geom-brep/src/curve_pair/",
    "crates/geom/src/curves/conic.rs",
    "crates/geom/src/cover.rs",
];

use core::f64::consts::{FRAC_PI_2, PI, TAU};

use geom::{CarrierRead, Curve3, Frame, NurbsCurve3, Radius, StoresFoot, Surface};
use geom_core::k_stats;
use geom_core::lift::Stated;
use geom_core::spline::KnotVector;
use geom_core::{
    Arc2, Band, Decide, Ellipse2, Interval, Point2, Point3, Predicate, Real, Size, Sym, Tol,
    UnitVec2, UnitVec3, Vec2, Vec3,
};
use test_utils::fuzz;

use super::either_way_rows::by_the_picks_way;
use super::on_surface::Charted;
use super::plane::PARTED_VISITS;
use super::pose::{Candidate, Coplanarity, EdgePairPose, Pose, Root};
use super::span::OwnEnd;
use super::{
    Flank, Found, Hit, InOnePlane, MeetFault, MeetRead, MeetRefusal, Meeting, MeetingKind,
    Meetings, Method, PlanePairRefusal, SketchSpan, SketchSpanRefusal, Span, SpanEnd, meet,
    meet_by_route, method, walk,
};
use crate::SketchLine;
use crate::keys::SurfaceKey;
use crate::roots::Unsettled;

/// The band's zero, at which the coordinates of [`Place::Tilted`] round at
/// about a tenth of it.
const Z: f64 = 1e-12;

/// A carrier clearance in the band's gap.
const IN_GAP: f64 = 5.5 * Z;

fn band() -> Band {
    Band::new(Z, 10.0 * Z).unwrap()
}

/// A span drawn in the plane.
#[derive(Clone, Copy, Debug)]
enum Flat {
    Line([f64; 2], [f64; 2]),
    /// [`Self::Line`] on a carrier whose origin stands this far behind its
    /// start, so its parameters start there. A sketch's line cannot.
    Late([f64; 2], [f64; 2], f64),
    /// Centre, radius, start angle, sweep.
    Arc([f64; 2], f64, f64, f64),
    /// [`Self::Arc`] a whole turn, with no ends.
    Turn([f64; 2], f64),
    /// Centre, radius, the seam's angle, and the parameters, run clockwise
    /// from the seam: a circle whose axis is against the plane's normal.
    /// An edge can start off its carrier's seam, and a sketch's arc cannot.
    Back([f64; 2], f64, f64, (f64, f64)),
    /// Centre, semi-axes, the first one's angle, and the parameters.
    Ellipse([f64; 2], (f64, f64), f64, (f64, f64)),
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Place {
    Sketch,
    Flat,
    Tilted,
}

impl Place {
    /// The record's frame.
    fn frame(self) -> Frame<f64> {
        match self {
            Self::Sketch | Self::Flat => Frame::new(
                Point3::origin(),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
            Self::Tilted => Frame::new(
                Point3::new(1e3, 700.0, -300.0),
                Vec3::new(1.0, 2.0, 3.0),
                Vec3::new(3.0, 0.0, -1.0),
            ),
        }
    }
}

impl Flat {
    fn on_circle([x, y]: [f64; 2], r: f64, t: f64) -> [f64; 2] {
        [x + r * t.cos(), y + r * t.sin()]
    }

    /// The span's two ends.
    fn ends(self) -> [[f64; 2]; 2] {
        match self {
            Self::Line(a, b) | Self::Late(a, b, _) => [a, b],
            Self::Arc(c, r, from, sweep) => [from, from + sweep].map(|t| Self::on_circle(c, r, t)),
            Self::Turn(c, r) => [Self::on_circle(c, r, 0.0); 2],
            Self::Back(c, r, seam, (t0, t1)) => [t0, t1].map(|t| Self::on_circle(c, r, seam - t)),
            Self::Ellipse([x, y], (p, q), tilt, (t0, t1)) => [t0, t1].map(|t: f64| {
                let (u, v) = (p * t.cos(), q * t.sin());
                let (sin, cos) = tilt.sin_cos();
                [x + u * cos - v * sin, y + u * sin + v * cos]
            }),
        }
    }

    /// The span as a sketch holds it, where one can.
    fn sketched<T: StoresFoot>(self) -> Option<SketchSpan<T>> {
        let f = T::from_f64;
        let [a, b] = self.ends().map(|[x, y]| Point2::new(f(x), f(y)));
        let arc = |[x, y]: [f64; 2], r, sweep| {
            let arc = Arc2 {
                centre: Point2::new(f(x), f(y)),
                radius: f(r),
                sweep: f(sweep),
            };
            SketchSpan::arc(a, b, arc).unwrap()
        };
        Some(match self {
            Self::Ellipse([x, y], (p, q), tilt, (t0, t1)) => {
                let ellipse = Ellipse2 {
                    centre: Point2::new(f(x), f(y)),
                    principal: UnitVec2::normalized(Vec2::new(f(tilt.cos()), f(tilt.sin()))),
                    semi_u: f(p),
                    semi_v: f(q),
                    sweep: f(t1 - t0),
                };
                SketchSpan::ellipse(a, b, ellipse).unwrap()
            }
            Self::Line(..) => SketchSpan::line(&SketchLine::through(a, b).unwrap(), b),
            Self::Arc(c, r, _, sweep) => arc(c, r, sweep),
            Self::Turn(c, r) => arc(c, r, TAU).endless(),
            Self::Back(..) | Self::Late(..) => return None,
        })
    }

    /// The span as an edge on `frame`'s plane: its carrier and parameters.
    fn placed(self, frame: &Frame<f64>) -> (Curve3<f64>, (f64, f64)) {
        let at = |[x, y]: [f64; 2]| frame.at_local((x, y, 0.0));
        let toward = |t: f64| frame.u_ref() * t.cos() + frame.v_ref() * t.sin();
        let circle = |c, r, from: f64, sweep: f64| {
            let axis = frame.axis() * sweep.signum();
            let on = Frame::new(at(c), axis, toward(from));
            Curve3::Circle(geom::Circle::new(on, Size::fixture(r)))
        };
        match self {
            Self::Line(a, b) => {
                let (line, length) = geom::Line::chord(at(a), at(b));
                (Curve3::Line(line), (0.0, length))
            }
            Self::Late(a, b, t0) => {
                let (line, length) = geom::Line::chord(at(a), at(b));
                let origin = line.origin - line.dir.get() * t0;
                let line = geom::Line { origin, ..line };
                (Curve3::Line(line), (t0, t0 + length))
            }
            Self::Arc(c, r, from, sweep) => (circle(c, r, from, sweep), (0.0, sweep.abs())),
            Self::Turn(c, r) => (circle(c, r, 0.0, 1.0), (0.0, TAU)),
            Self::Back(c, r, seam, span) => (circle(c, r, seam, -1.0), span),
            Self::Ellipse(c, (p, q), tilt, span) => {
                let on = Frame::new(at(c), frame.axis(), toward(tilt));
                let ellipse = geom::Ellipse::new(on, Size::fixture(p), Size::fixture(q));
                (Curve3::Ellipse(ellipse), span)
            }
        }
    }
}

/// A pair as edges of one plane record, at `T`.
struct Edges<T: Real> {
    record: Charted<T>,
    spans: [(Curve3<T>, (T, T)); 2],
    vertices: [[Point3<T>; 2]; 2],
    whole: [bool; 2],
}

impl<T: StoresFoot> Edges<T> {
    fn span(&self, k: usize) -> Span<'_, T> {
        let (carrier, params) = &self.spans[k];
        let span = Span::new(carrier, *params);
        if self.whole[k] {
            return span.endless();
        }
        let [p, q] = self.vertices[k];
        span.joined(SpanEnd::Start, p, band())
            .joined(SpanEnd::Stop, q, band())
    }

    fn in_one_plane(&self) -> InOnePlane<'_, T> {
        let key = self.record.key();
        let edges = [0, 1].map(|k| (key, self.span(k)));
        InOnePlane::on_record(&self.record, edges).unwrap()
    }
}

fn edges(place: Place, pair: [Flat; 2]) -> Edges<f64> {
    let frame = place.frame();
    Edges {
        record: Charted::record(SurfaceKey::default(), &Surface::Plane { frame }),
        spans: pair.map(|s| s.placed(&frame)),
        vertices: pair.map(|s| s.ends().map(|[x, y]| frame.at_local((x, y, 0.0)))),
        whole: pair.map(|s| matches!(s, Flat::Turn(..))),
    }
}

/// The same edges, enclosed.
fn boxed(place: Place, pair: [Flat; 2]) -> Edges<Interval> {
    let i = <Interval as Real>::from_f64;
    let e = edges(place, pair);
    let frame = place.frame().fixture_at(i);
    Edges {
        record: Charted::record(SurfaceKey::default(), &Surface::Plane { frame }),
        spans: e
            .spans
            .map(|(c, (t0, t1))| (c.fixture_at(Stated(i)), (i(t0), i(t1)))),
        vertices: e
            .vertices
            .map(|v| v.map(|q| Point3::new(i(q.x), i(q.y), i(q.z)))),
        whole: e.whole,
    }
}

/// What an answer says, its numbers aside: whether it is one curve, and
/// each meeting's place on each span with its kind, sorted; or the row it
/// refused on.
type Said = Result<(bool, Vec<String>), &'static str>;

/// A meeting's place on a span: a parameter, or an end.
type At = Result<f64, SpanEnd>;

/// An answer read: what it says, and each meeting's point and place on
/// each span, `a`'s first.
struct Read {
    said: Said,
    points: Vec<(Point3<f64>, [At; 2])>,
}

fn read<T: Decide>(got: Result<Meetings<T>, MeetRefusal<T>>, swapped: bool) -> Read {
    let on = |hit: Hit<T>| match hit {
        Hit::On { .. } => "on",
        Hit::End(SpanEnd::Start) => "start",
        Hit::End(SpanEnd::Stop) => "stop",
    };
    let m = match got {
        Ok(m) => m,
        Err(r) => {
            let said = Err(match r.fault {
                MeetFault::Escalated(i) | MeetFault::Touch(i) => i.predicate.name(),
                MeetFault::Unsettled(_) => "unsettled",
                other => panic!("{other:?}"),
            });
            let points = Vec::new();
            return Read { said, points };
        }
    };
    let mut points = Vec::new();
    let mut names = Vec::new();
    for p in &m.points {
        let p = if swapped { p.swapped() } else { *p };
        let kind = match p.kind {
            MeetingKind::Crossing => "crossing",
            MeetingKind::Touch { .. } => "touch",
            MeetingKind::AtEnd => "end",
            MeetingKind::Along => "along",
            MeetingKind::Undecided => "undecided",
        };
        names.push(format!("{} {} {kind}", on(p.on_a), on(p.on_b)));
        let [x, y, z] = [p.point.x, p.point.y, p.point.z].map(|x| x.middle().unwrap());
        let place = |hit: Hit<T>| match hit {
            Hit::On { t, .. } => Ok(t.middle().unwrap()),
            Hit::End(which) => Err(which),
        };
        points.push((Point3::new(x, y, z), [place(p.on_a), place(p.on_b)]));
    }
    names.sort();
    Read {
        said: Ok((m.shared.is_some(), names)),
        points,
    }
}

/// The distance from `q` to `s`'s own point `at` its place, `s` drawn on
/// `place`'s plane; `None` where the parameter is off its span. A sketch's
/// ellipse counts its parameter from its start.
fn off(s: Flat, place: Place, q: Point3<f64>, at: At) -> Option<f64> {
    let (carrier, (t0, t1)) = s.placed(&place.frame());
    let from = match (place, s) {
        (Place::Sketch, Flat::Ellipse(..)) => t0,
        _ => 0.0,
    };
    let t = at.map(|t| from + t);
    let t = t.unwrap_or_else(|end| if end == SpanEnd::Start { t0 } else { t1 });
    // A seam's parameter rounds to either side of it.
    let on = (t0 - Z..=t1 + Z).contains(&t);
    on.then(|| (carrier.eval(t) - q).norm())
}

/// `pair` read by the instance every way there is.
fn every_way(label: &str, pair: [Flat; 2]) -> Vec<(String, Place, Read)> {
    let mut out = Vec::new();
    for (order, swapped) in [("a, b", false), ("b, a", true)] {
        let ordered = if swapped { [pair[1], pair[0]] } else { pair };
        let mut push = |place: Place, at: &str, got| {
            out.push((format!("{label}: {place:?}, {at}, {order}"), place, got));
        };
        if let [Some(a), Some(b)] = ordered.map(Flat::sketched::<f64>) {
            let got = InOnePlane::in_sketch(a, b).meet(band());
            push(Place::Sketch, "f64", read(got, swapped));
        }
        if let [Some(a), Some(b)] = ordered.map(Flat::sketched::<Interval>) {
            let got = InOnePlane::in_sketch(a, b).meet(band());
            push(Place::Sketch, "Interval", read(got, swapped));
        }
        for place in [Place::Flat, Place::Tilted] {
            let got = edges(place, ordered).in_one_plane().meet(band());
            push(place, "f64", read(got, swapped));
            let got = boxed(place, ordered).in_one_plane().meet(band());
            push(place, "Interval", read(got, swapped));
        }
    }
    out
}

/// The instance reads `want` every way, each meeting's parameter on each
/// span naming the meeting's point on that span as it is held.
fn all_read(label: &str, pair: [Flat; 2], want: &Said) -> Vec<(String, Place, Read)> {
    let reads = every_way(label, pair);
    for (how, place, got) in &reads {
        assert_eq!(&got.said, want, "{how}");
        for &(q, hits) in &got.points {
            for (s, hit) in pair.into_iter().zip(hits) {
                let off = off(s, *place, q, hit);
                let near = off.is_some_and(|off| off <= 2.0 * Z);
                assert!(near, "{how}: a meeting {off:?} off {s:?} at {hit:?}");
            }
        }
    }
    reads
}

fn meets(shared: bool, points: &[&str]) -> Said {
    Ok((shared, points.iter().map(|&p| p.to_owned()).collect()))
}

/// What the 3-D door says of the pair on the tilted record, at `f64` and
/// at `Interval`.
fn lifted(pair: [Flat; 2]) -> [Said; 2] {
    let (e, i) = (edges(Place::Tilted, pair), boxed(Place::Tilted, pair));
    [
        read(meet(&e.span(0), &e.span(1), band()), false).said,
        read(meet(&i.span(0), &i.span(1), band()), false).said,
    ]
}

/// What the 3-D door says of two conics on the tilted record, one of them
/// an ellipse: it reads their planes' tilt and height, whose rounding
/// there is past the band's zero.
fn tilt_unread() -> [Said; 2] {
    [Err(CarrierRead::Gap.key()), Err(CarrierRead::Gap.key())]
}

/// **A crossing is a crossing, where the certified walk has it.** `lift` is
/// what the 3-D door says of the tilted pair.
fn crosses(label: &str, pair: [Flat; 2], want: &Said, lift: &[Said; 2]) {
    let reads = all_read(label, pair, want);
    for place in [Place::Flat, Place::Tilted] {
        let e = edges(place, pair);
        let walked = read(walk::meet(&e.span(0), &e.span(1), band()), false);
        assert_eq!(&walked.said, want, "{label}: the walk, {place:?}");
        for (how, _, got) in reads.iter().filter(|(_, at, _)| *at == place) {
            for (q, _) in &walked.points {
                let near = got.points.iter().map(|(p, _)| (*p - *q).norm());
                let near = near.fold(f64::INFINITY, f64::min);
                assert!(near <= 1e-11, "{how}: {near:e} from the walk's point");
            }
        }
    }
    assert_eq!(&lifted(pair), lift, "{label}: the 3-D door, tilted");
}

/// **A touch is one touch, at the point `at` it was drawn at.** The walk
/// refuses a touch, so the drawing is the oracle.
fn touches(label: &str, pair: [Flat; 2], at: [f64; 2], lift: &[Said; 2]) {
    for (how, place, got) in all_read(label, pair, &meets(false, &["on on touch"])) {
        let q = place.frame().at_local((at[0], at[1], 0.0));
        let away = (got.points[0].0 - q).norm();
        // A double root is placed to the square root of its rounding.
        assert!(away <= 2.0 * Z.sqrt(), "{how}: {away:e} from the touch");
    }
    for place in [Place::Flat, Place::Tilted] {
        let e = edges(place, pair);
        let walked = read(walk::meet(&e.span(0), &e.span(1), band()), false);
        assert!(walked.said.is_err(), "{label}: the walk decides {place:?}");
    }
    assert_eq!(&lifted(pair), lift, "{label}: the 3-D door, tilted");
}

const O: [f64; 2] = [0.0; 2];

/// `x²/4 + y² = 1` over `(t0, t1)`.
fn wide(t0: f64, t1: f64) -> Flat {
    Flat::Ellipse(O, (2.0, 1.0), 0.0, (t0, t1))
}

/// **Two spans apart on carriers in the band's gap have no meeting**, as
/// they have none at the 3-D door (`spans_apart_rows`).
#[test]
fn spans_apart_in_the_gap_have_no_meeting() {
    let x_axis = Flat::Line([-1.0, 0.0], [1.0, 0.0]);
    let over = |x, from, sweep| Flat::Arc([x, 1.0 + IN_GAP], 1.0, from, sweep);
    let left = |c, r| Flat::Arc(c, r, FRAC_PI_2, PI);
    let pairs = [
        ("a line short of a graze", [x_axis, over(2.0, PI, PI)]),
        ("the arc the far half", [x_axis, over(0.0, 0.25, PI - 0.5)]),
        (
            "an outer near touch",
            [
                left(O, 1.0),
                Flat::Arc([2.0 + IN_GAP, 0.0], 1.0, -FRAC_PI_2, PI),
            ],
        ),
        (
            "an inner near touch",
            [left(O, 1.0), left([0.5 + IN_GAP, 0.0], 0.5)],
        ),
        (
            "nearly one circle, its centre moved",
            [
                Flat::Arc(O, 1.0, 0.0, 1.0),
                Flat::Arc([IN_GAP, 0.0], 1.0, 3.0, 1.0),
            ],
        ),
        (
            "nearly one circle, its radius moved",
            [
                Flat::Arc(O, 1.0, 0.0, 0.5),
                Flat::Arc(O, 1.0 + 3.0 * Z, PI, 0.5),
            ],
        ),
        (
            "a near touch off the arc",
            [
                Flat::Line([-0.5, 1.0 + 3.0 * Z], [0.5, 1.0 + 3.0 * Z]),
                Flat::Arc(O, 1.0, PI, 0.5),
            ],
        ),
        (
            "two ellipses' far halves",
            [
                wide(FRAC_PI_2, 1.5 * PI),
                Flat::Ellipse(
                    [3.0 + IN_GAP, 0.0],
                    (1.0, 0.5),
                    0.0,
                    (-FRAC_PI_2, FRAC_PI_2),
                ),
            ],
        ),
    ];
    for (label, pair) in pairs {
        all_read(label, pair, &meets(false, &[]));
    }
}

/// **A carrier reading in the band's gap that the spans do not clear
/// escalates on its own row.**
#[test]
fn spans_in_the_gap_escalate_on_the_carriers_row() {
    let pairs = [
        (
            "a line over the top",
            [
                Flat::Line([-0.5, 1.0 + IN_GAP], [0.5, 1.0 + IN_GAP]),
                Flat::Arc(O, 1.0, 1.0, 1.0),
            ],
            EdgePairPose::Extreme,
        ),
        (
            "nearly one circle",
            [
                Flat::Arc(O, 1.0, 0.0, 1.0),
                Flat::Arc([IN_GAP, 0.0], 1.0, 0.5, 1.0),
            ],
            EdgePairPose::OneCurve,
        ),
    ];
    for (label, pair, row) in pairs {
        all_read(label, pair, &Err(row.key()));
    }
}

#[test]
fn a_line_or_circle_crosses_where_the_walk_has_it() {
    let once = meets(false, &["on on crossing"]);
    let twice = meets(false, &["on on crossing"; 2]);
    let pairs = [
        (
            "two lines",
            [
                Flat::Line([-1.0, -0.5], [1.0, 0.75]),
                Flat::Line([0.0, 1.0], [0.25, -1.0]),
            ],
            &once,
        ),
        (
            "a line and an arc",
            [Flat::Line(O, [2.0, 0.5]), Flat::Arc(O, 1.0, -1.0, 2.0)],
            &once,
        ),
        (
            "two arcs, one run clockwise",
            [
                Flat::Arc(O, 1.0, 0.0, 2.0),
                Flat::Arc([1.0, 0.0], 1.0, PI, -2.0),
            ],
            &once,
        ),
        (
            "a line and an arc run back from off its seam",
            [
                Flat::Line(O, [2.0, 0.5]),
                Flat::Back(O, 1.0, 2.0, (1.0, 2.5)),
            ],
            &once,
        ),
        (
            "two arcs, one run back from off its seam",
            [
                Flat::Back(O, 1.0, 2.0, (0.25, 1.75)),
                Flat::Arc([1.0, 0.0], 1.0, 1.5, 1.6),
            ],
            &once,
        ),
        (
            "a full turn and a line",
            [Flat::Turn(O, 1.0), Flat::Line([-2.0, 0.25], [2.0, 0.5])],
            &twice,
        ),
    ];
    for (label, pair, want) in pairs {
        crosses(label, pair, want, &[want.clone(), want.clone()]);
    }
}

#[test]
fn an_ellipse_crosses_where_the_walk_has_it() {
    let once = meets(false, &["on on crossing"]);
    crosses(
        "a line and an ellipse",
        [
            Flat::Line(O, [3.0, 1.0]),
            Flat::Ellipse(O, (2.0, 1.0), 0.5, (-1.0, 1.0)),
        ],
        &once,
        &[once.clone(), once.clone()],
    );
    crosses(
        "a circle and an ellipse",
        [Flat::Arc(O, 1.5, 0.0, 1.5), wide(0.0, 1.5)],
        &once,
        &tilt_unread(),
    );
    crosses(
        "two ellipses",
        [
            wide(0.0, 1.5),
            Flat::Ellipse(O, (2.0, 1.0), FRAC_PI_2, (-1.5, 0.0)),
        ],
        &once,
        &tilt_unread(),
    );
}

#[test]
fn a_touch_is_one_touch() {
    let touch = meets(false, &["on on touch"]);
    let same = [touch.clone(), touch];
    let top = Flat::Line([-1.0, 1.0], [1.0, 1.0]);
    touches(
        "a line and an arc",
        [top, Flat::Arc(O, 1.0, 0.5, 2.0)],
        [0.0, 1.0],
        &same,
    );
    touches(
        "two arcs",
        [
            Flat::Arc(O, 1.0, -1.0, 2.0),
            Flat::Arc([1.75, 0.0], 0.75, PI - 1.0, 2.0),
        ],
        [1.0, 0.0],
        &same,
    );
    touches(
        "a line and an ellipse",
        [top, wide(1.0, 2.0)],
        [0.0, 1.0],
        &same,
    );
    touches(
        "a circle and an ellipse",
        [Flat::Arc([3.0, 0.0], 1.0, 2.5, 1.5), wide(-0.5, 0.75)],
        [2.0, 0.0],
        &tilt_unread(),
    );
    touches(
        "two ellipses",
        [
            wide(-0.5, 0.75),
            Flat::Ellipse([3.5, 0.0], (1.5, 1.0), 0.0, (2.5, 3.75)),
        ],
        [2.0, 0.0],
        &tilt_unread(),
    );
}

/// **A joint is a meeting at its end**, a square one and a smooth one
/// alike, and an end inside the other span is one too.
#[test]
fn a_joint_is_a_meeting_at_its_ends() {
    let corner = meets(false, &["stop start end"]);
    let up = Flat::Line([1.0, -1.0], [1.0, 0.0]);
    let pairs = [
        (
            "two lines",
            [
                Flat::Line(O, [1.0, 0.5]),
                Flat::Line([1.0, 0.5], [0.25, 2.0]),
            ],
        ),
        (
            "a line and an arc",
            [
                Flat::Line([0.25, 0.5], [1.0, 0.0]),
                Flat::Arc(O, 1.0, 0.0, -1.0),
            ],
        ),
        (
            "a line smooth into an arc",
            [up, Flat::Arc(O, 1.0, 0.0, 1.0)],
        ),
        (
            "a line and an ellipse",
            [Flat::Line([0.25, 0.5], [2.0, 0.0]), wide(0.0, 1.0)],
        ),
        (
            "a line smooth into an ellipse",
            [Flat::Line([2.0, -1.0], [2.0, 0.0]), wide(0.0, 1.0)],
        ),
        (
            "an arc and an ellipse",
            [
                Flat::Arc([2.5, 0.0], 0.5, FRAC_PI_2, FRAC_PI_2),
                wide(0.0, 1.0),
            ],
        ),
    ];
    for (label, pair) in pairs {
        all_read(label, pair, &corner);
    }
    all_read(
        "a line's end on a line",
        [
            Flat::Line([0.5, 1.0], [0.5, 0.25]),
            Flat::Line(O, [1.0, 0.5]),
        ],
        &meets(false, &["stop on end"]),
    );
}

/// **Two spans of one curve share a run**: two arcs meet at each end of it and
/// along it, and two lines say it by one place on it.
#[test]
fn spans_of_one_curve_share_a_run() {
    let run = meets(true, &["on on along", "on start end", "stop on end"]);
    let pairs = [
        (
            "two arcs",
            [Flat::Arc(O, 1.0, 0.0, 1.0), Flat::Arc(O, 1.0, 0.5, 1.0)],
            &run,
        ),
        (
            "two lines",
            [
                Flat::Line(O, [1.0, 0.5]),
                Flat::Line([0.5, 0.25], [2.0, 1.0]),
            ],
            &meets(true, &["on on along"]),
        ),
        ("two ellipses", [wide(0.0, 1.0), wide(0.5, 1.5)], &run),
        (
            "two arcs run opposite ways",
            [Flat::Arc(O, 1.0, 0.0, 1.0), Flat::Arc(O, 1.0, 1.5, -1.0)],
            &meets(true, &["on on along", "on stop end", "stop on end"]),
        ),
        (
            "two arcs, one run back from off its seam",
            [
                Flat::Arc(O, 1.0, 0.0, 1.0),
                Flat::Back(O, 1.0, 2.0, (0.5, 1.5)),
            ],
            &meets(true, &["on on along", "on stop end", "stop on end"]),
        ),
    ];
    for (label, pair, want) in pairs {
        all_read(label, pair, want);
    }
}

/// **A touch says how the two part, on the caller's own spans**: about the
/// record's own normal, and on the flat record and the tilted one alike each
/// curve is on the side of the other, and clear of it from the parameters,
/// that `meet` gives on the flat one.
#[test]
fn a_touch_parts_on_the_edges_as_the_reader_in_space_has_it() {
    let line = Flat::Line([-1.0, 1.0], [1.0, 1.0]);
    let round = Flat::Arc(O, 1.0, 0.5, 2.0);
    let (small, half) = ([0.0, 1.5], (FRAC_PI_2 - 1.0, FRAC_PI_2 + 1.0));
    let touch = |label: &str, got: Meetings<f64>| {
        let [m] = got.points[..] else {
            panic!("{label}: {got:?}");
        };
        let MeetingKind::Touch { parting } = m.kind else {
            panic!("{label}: {m:?}");
        };
        parting
    };
    for (label, pair) in [
        ("a line and a circle", [line, round]),
        (
            "two circles",
            [round, Flat::Arc(small, 0.5, -FRAC_PI_2 - 1.0, 2.0)],
        ),
        ("one run back", [round, Flat::Back(small, 0.5, 0.0, half)]),
        ("a line and an ellipse", [line, wide(0.5, 2.5)]),
        (
            "a circle in an ellipse",
            [Flat::Arc(O, 1.0, 0.5, 2.0), wide(0.5, 2.5)],
        ),
    ] {
        for pair in [pair, [pair[1], pair[0]]] {
            let flat = edges(Place::Flat, pair);
            let lifted = meet(&flat.span(0), &flat.span(1), band());
            let lifted = touch(label, lifted.unwrap());
            for place in [Place::Flat, Place::Tilted] {
                let held = edges(place, pair).in_one_plane().meet(band());
                let held = touch(label, held.unwrap());
                let what = format!("{label}, {place:?}: {held:?}, and {lifted:?} in space");
                let side = held.normal.dot(place.frame().axis());
                assert!((side.abs() - 1.0).abs() < 1e-12, "{what}");
                let same = side * lifted.normal.z > 0.0;
                let sided = |f: Flank| if same { f } else { f.other() };
                assert_eq!(held.of_first, sided(lifted.of_first), "{what}");
                assert_eq!(held.of_second, sided(lifted.of_second), "{what}");
                for ((s, t), (s1, t1)) in held.ends.into_iter().zip(lifted.ends) {
                    assert!((s - s1).abs().max((t - t1).abs()) < 1e-6, "{what}");
                }
            }
        }
    }
}

/// **Only two edges of one plane record are held in one plane**: another
/// record's edge, a record that is no plane, and a carrier the table has no
/// in-plane arm for are each refused by name.
#[test]
fn a_pair_not_in_one_plane_is_refused() {
    let mut keys = slotmap::SlotMap::<SurfaceKey, ()>::with_key();
    let (plane, other) = (keys.insert(()), keys.insert(()));
    let frame = Place::Flat.frame();
    let record = Charted::record(plane, &Surface::Plane { frame });
    let (line, params) = Flat::Line(O, [1.0, 0.0]).placed(&frame);
    let span = || Span::new(&line, params);
    let refused = |pair| InOnePlane::on_record(&record, pair).err();
    let off = Some(PlanePairRefusal::OffRecord { edge: other, plane });
    assert_eq!(refused([(plane, span()), (other, span())]), off);
    assert_eq!(refused([(other, span()), (plane, span())]), off);
    assert_eq!(refused([(plane, span()), (plane, span())]), None);

    let round = Surface::Cylinder {
        frame,
        radius: Radius::fixture(1.0, Tol::witness()),
    };
    assert_eq!(
        InOnePlane::on_record(
            &Charted::record(plane, &round),
            [(plane, span()), (plane, span())]
        )
        .err(),
        Some(PlanePairRefusal::NoPlane { record: plane })
    );

    let knots = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
    let ends = vec![Point3::origin(), Point3::new(1.0, 0.0, 0.0)];
    let spline = Curve3::Nurbs(std::sync::Arc::new(
        NurbsCurve3::new(knots, ends, vec![1.0, 1.0]).unwrap(),
    ));
    assert_eq!(
        refused([(plane, span()), (plane, Span::new(&spline, (0.0, 1.0)))]),
        Some(PlanePairRefusal::NoArm {
            kind: spline.kind()
        })
    );
}

/// **An arc that names no way round, or no circle, is no span.**
#[test]
fn an_arc_of_no_turn_or_no_radius_is_no_span() {
    let at = |x, y| Point2::new(x, y);
    let refused = |radius: f64, sweep| {
        let arc = Arc2 {
            centre: at(0.0, 0.0),
            radius,
            sweep,
        };
        SketchSpan::arc(at(1.0, 0.0), at(0.0, 1.0), arc).err()
    };
    assert_eq!(refused(1.0, 0.0), Some(SketchSpanRefusal::NoTurn));
    assert_eq!(refused(1.0, f64::NAN), Some(SketchSpanRefusal::NoTurn));
    assert!(matches!(
        refused(-1.0, 1.0),
        Some(SketchSpanRefusal::Radius(_))
    ));
    assert_eq!(refused(1.0, FRAC_PI_2), None);
}

/// **An ellipse arc that names no way round, or no ellipse, is no span**:
/// either semi-axis no length, or a principal direction that is none.
#[test]
fn an_ellipse_arc_of_no_turn_or_no_ellipse_is_no_span() {
    let at = |x, y| Point2::new(x, y);
    let refused = |principal, (semi_u, semi_v), sweep: f64| {
        let ellipse = Ellipse2 {
            centre: at(0.0, 0.0),
            principal: UnitVec2::normalized(principal),
            semi_u,
            semi_v,
            sweep,
        };
        SketchSpan::ellipse(at(2.0, 0.0), at(0.0, 1.0), ellipse).err()
    };
    let along = Vec2::new(1.0, 0.0);
    assert_eq!(
        refused(along, (2.0, 1.0), 0.0),
        Some(SketchSpanRefusal::NoTurn)
    );
    for semis in [(-2.0, 1.0), (2.0, 0.0)] {
        assert!(matches!(
            refused(along, semis, FRAC_PI_2),
            Some(SketchSpanRefusal::SemiAxis(_))
        ));
    }
    assert!(matches!(
        refused(Vec2::new(0.0, 0.0), (2.0, 1.0), FRAC_PI_2),
        Some(SketchSpanRefusal::Ellipse(_))
    ));
    assert_eq!(refused(along, (2.0, 1.0), FRAC_PI_2), None);
}

/// **Coplanarity is never read**: no tilt of a line on a conic's plane,
/// and no height of a conic over the other's, is decided. The 3-D door
/// decides one of the two on each of these pairs, as the way that two conics
/// are read by says in its own record.
#[test]
fn no_tilt_or_height_is_read() {
    let line = Flat::Line(O, [3.0, 1.0]);
    let round = Flat::Arc(O, 1.5, 0.0, 1.5);
    let coplanarity = [
        EdgePairPose::Tilt,
        EdgePairPose::RunsLevel,
        EdgePairPose::StandsOff,
        EdgePairPose::PlaneApart,
    ]
    .map(EdgePairPose::erased);
    let decided = |record: &k_stats::Detached| {
        let record = record.recorded();
        let verdicts = record.verdicts.iter().map(|v| v.predicate);
        let escalations = record.escalations.iter().map(|e| e.predicate());
        verdicts.chain(escalations).collect::<Vec<_>>()
    };
    let read = |rows: &[Predicate]| rows.iter().any(|p| coplanarity.contains(p));
    for pair in [
        [line, round],
        [line, wide(0.0, 1.5)],
        [round, Flat::Arc([1.0, 0.0], 1.0, 0.0, 2.0)],
        [round, wide(0.0, 1.5)],
        [
            wide(0.0, 1.5),
            Flat::Ellipse(O, (2.0, 1.0), 1.0, (-1.5, 0.0)),
        ],
    ] {
        let e = edges(Place::Tilted, pair);
        let held = e.in_one_plane();
        let (got, record) = k_stats::detached(|| held.meet_by_route(band()));
        let rows = decided(&record);
        assert!(got.is_ok(), "{pair:?}: {got:?}");
        assert!(!rows.is_empty() && !read(&rows), "{pair:?}: {rows:?}");
        let (_, record) = k_stats::detached(|| match pair {
            [Flat::Line(..), _] => meet_by_route(&e.span(0), &e.span(1), band()),
            _ => by_the_picks_way(&e.span(0), &e.span(1), band()),
        });
        assert!(read(&decided(&record)), "{pair:?}: the 3-D door");
    }
}

/// **A root off either span is no meeting**, whichever span comes first: the
/// carriers cross at two places, and one of the two is off one span alone.
#[test]
fn a_root_off_one_span_is_no_meeting() {
    let once = meets(false, &["on on crossing"]);
    let out = Flat::Line(O, [2.0, 0.5]);
    let pairs = [
        ("a line out of a circle", [out, Flat::Turn(O, 1.0)]),
        ("a line out of an ellipse", [out, wide(0.0, TAU)]),
        (
            "an arc through a circle",
            [Flat::Arc([1.0, 0.0], 1.0, 1.0, 2.0), Flat::Turn(O, 1.0)],
        ),
        (
            "an arc through an ellipse",
            [Flat::Arc([2.0, 0.0], 1.0, 1.0, 2.0), wide(-2.0, 2.0)],
        ),
        (
            "an ellipse's arc through an ellipse",
            [
                Flat::Ellipse([2.0, 0.0], (1.0, 1.5), 0.0, (1.0, 3.0)),
                wide(-2.0, 2.0),
            ],
        ),
    ];
    for (label, pair) in pairs {
        all_read(label, pair, &once);
    }
}

/// **A parameter that does not start at zero is kept**: [`all_read`] holds
/// each meeting's parameter to its own span.
#[test]
fn a_line_keeps_parameters_that_start_elsewhere() {
    let late = |t0| Flat::Late(O, [2.0, 0.5], t0);
    for t0 in [7.5, -3.0] {
        let crossing = meets(false, &["on on crossing"]);
        all_read(
            "a circle",
            [late(t0), Flat::Arc(O, 1.0, -1.0, 2.0)],
            &crossing,
        );
        all_read("an ellipse", [late(t0), wide(-1.0, 1.0)], &crossing);
        let other = Flat::Late([1.0, -1.0], [1.0, 1.0], 2.0 * t0);
        all_read("a line", [late(t0), other], &crossing);
    }
}

/// **A full turn has a seam and no end there**: a line across its circle at
/// the seam crosses it.
#[test]
fn a_full_turn_is_crossed_at_its_seam() {
    let across = Flat::Line([0.5, 0.0], [1.5, 0.0]);
    all_read(
        "at the seam",
        [Flat::Turn(O, 1.0), across],
        &meets(false, &["on on crossing"]),
    );
}

/// **Two circles about one centre never meet**, by half their size or by
/// a few bands; and radii that part in the band's gap escalate.
#[test]
fn two_circles_about_one_centre_are_read_by_their_radii() {
    let within = |r| [Flat::Turn(O, 1.0), Flat::Turn(O, r)];
    all_read("half as wide", within(0.5), &meets(false, &[]));
    all_read(
        "a few bands wider",
        within(1.0 + 30.0 * Z),
        &meets(false, &[]),
    );
    all_read(
        "in the gap",
        within(1.0 + IN_GAP),
        &Err(EdgePairPose::OneCurve.key()),
    );
}

/// **An end is the point its holder has.** Two edges stop 0.9 zeros short of
/// their vertex, either side of it, so their own ends are 1.8 zeros apart.
/// Named at the vertex they meet there and at no other point, and the
/// carriers' ends alone do not decide it.
#[test]
fn an_end_is_the_point_its_holder_has() {
    let frame = Place::Flat.frame();
    let record = Charted::record(SurfaceKey::default(), &Surface::Plane { frame });
    let key = record.key();
    let at = |x, y| Point3::new(x, y, 0.0);
    let vertex = at(1.0, 0.0);
    let ends_at = |p: Point3<f64>, q| {
        let (line, length) = geom::Line::chord(p, q);
        (Curve3::Line(line), (0.0, length))
    };
    let (a, on_a) = ends_at(at(0.0, 0.0), at(1.0 - 0.9 * Z, 0.0));
    let (b, on_b) = ends_at(at(1.0 + 0.9 * Z, 0.0), at(1.0 + 0.9 * Z, 1.0));
    let bare = [Span::new(&a, on_a), Span::new(&b, on_b)];
    let named = [
        bare[0].joined(SpanEnd::Stop, vertex, band()),
        bare[1].joined(SpanEnd::Start, vertex, band()),
    ];
    let met = |[p, q]: [Span<'_, f64>; 2]| {
        InOnePlane::on_record(&record, [(key, p), (key, q)])
            .unwrap()
            .meet(band())
    };
    for swapped in [false, true] {
        let ordered = |[p, q]: [_; 2]| if swapped { [q, p] } else { [p, q] };
        assert!(met(ordered(bare)).is_err(), "swapped {swapped}: unnamed");
        let got = met(ordered(named)).unwrap();
        let [m] = got.points[..] else {
            panic!("swapped {swapped}: {got:?}")
        };
        assert_eq!((m.point - vertex).norm(), 0.0, "swapped {swapped}: {m:?}");
    }
}

/// **Two ends that meet at two vertices are given at the first edge's**: the
/// vertices stand 0.9 zeros apart, and a caller who swaps the edges gets the
/// other one.
#[test]
fn two_ends_that_meet_are_given_at_the_first_edges_vertex() {
    let frame = Place::Flat.frame();
    let record = Charted::record(SurfaceKey::default(), &Surface::Plane { frame });
    let key = record.key();
    let corners = [Point3::origin(), Point3::new(0.9 * Z, 0.0, 0.0)];
    let along = [Point3::new(-1.0, 0.0, 0.0), Point3::new(0.9 * Z, 1.0, 0.0)];
    let lines = [0, 1].map(|i| {
        let (line, length) = geom::Line::chord(corners[i], along[i]);
        (Curve3::Line(line), length)
    });
    let edge = |i: usize| (key, Span::new(&lines[i].0, (0.0, lines[i].1)));
    for (first, second) in [(0, 1), (1, 0)] {
        let pair = InOnePlane::on_record(&record, [edge(first), edge(second)]).unwrap();
        let got = pair.meet(band()).unwrap();
        assert_eq!(got.points.len(), 1, "{got:?}");
        let m = &got.points[0];
        assert!(matches!(
            (m.on_a, m.on_b),
            (Hit::End(SpanEnd::Start), Hit::End(SpanEnd::Start))
        ));
        assert_eq!((m.point - corners[first]).norm(), 0.0, "{m:?}");
    }
}

/// **An end inside the other edge is given at the end's own vertex**,
/// whichever edge it ends: the vertex stands 0.9 zeros off its carrier.
#[test]
fn an_end_inside_an_edge_is_given_at_its_own_vertex() {
    let frame = Place::Flat.frame();
    let record = Charted::record(SurfaceKey::default(), &Surface::Plane { frame });
    let key = record.key();
    let vertex = Point3::new(0.5, 0.9 * Z, 0.0);
    let (through, _) = geom::Line::chord(Point3::origin(), Point3::new(1.0, 0.0, 0.0));
    let (up, _) = geom::Line::chord(Point3::new(0.5, 0.0, 0.0), Point3::new(0.5, 1.0, 0.0));
    let (through, up) = (Curve3::Line(through), Curve3::Line(up));
    let long = Span::new(&through, (0.0, 1.0));
    let short = Span::new(&up, (0.0, 1.0)).joined(SpanEnd::Start, vertex, band());
    for pair in [[long, short], [short, long]] {
        let edges = pair.map(|s| (key, s));
        let got = InOnePlane::on_record(&record, edges).unwrap().meet(band());
        let got = got.unwrap();
        assert_eq!(got.points.len(), 1, "{got:?}");
        assert_eq!((got.points[0].point - vertex).norm(), 0.0, "{got:?}");
    }
}

/// **A sketch's end off its carrier is refused by name**, and never told as
/// an answer or a panic: past the band's escalation it is no end of the
/// segment, and up to it the holder's point stands. An arc and a line alike,
/// in either order.
#[test]
fn a_sketchs_end_off_its_carrier_is_refused() {
    let at = |x, y| Point2::new(x, y);
    let unit = Arc2 {
        centre: at(0.0, 0.0),
        radius: 1.0,
        sweep: FRAC_PI_2,
    };
    let off = |zeros: f64| {
        let top = at(0.0, 1.0 + zeros * Z);
        let line = SketchLine::through(at(0.0, 0.0), at(0.0, 1.0)).unwrap();
        [
            SketchSpan::arc(at(1.0, 0.0), top, unit).unwrap(),
            SketchSpan::line(&line, top),
        ]
    };
    let clear = SketchLine::through(at(-3.0, 5.0), at(-2.0, 5.0)).unwrap();
    let clear = SketchSpan::line(&clear, at(-2.0, 5.0));
    for (zeros, refused) in [(0.5, false), (9.0, false), (11.0, true), (1e9, true)] {
        for segment in off(zeros) {
            for (a, b) in [
                (segment.clone(), clear.clone()),
                (clear.clone(), segment.clone()),
            ] {
                let got = InOnePlane::in_sketch(a, b).meet(band());
                let named = matches!(
                    &got,
                    Err(r) if matches!(r.fault, MeetFault::Unsettled(Unsettled::Meter { row })
                        if row == MeetRead::EndOff.erased())
                );
                assert_eq!(named, refused, "{zeros} zeros off: {got:?}");
                assert_eq!(got.is_err(), refused, "{zeros} zeros off: {got:?}");
            }
        }
    }
}

/// A line and a unit circle's quarter, the one ending `up` over the other's
/// top.
fn stopping_over(up: f64) -> [Flat; 2] {
    [
        Flat::Line([0.0, 2.0], [0.0, 1.0 + up]),
        Flat::Arc(O, 1.0, 1.0, 1.0),
    ]
}

/// **A root whose place stands in the gap past a span's end escalates**: a
/// line that stops in the gap over an arc is neither short of it nor on it.
#[test]
fn a_place_in_the_gap_is_undecided() {
    for (up, met) in [(-2.0 * IN_GAP, true), (IN_GAP, false), (-IN_GAP, false)] {
        for (how, _, got) in every_way("a line stopped over an arc", stopping_over(up)) {
            assert_eq!(got.said.is_ok(), met, "{how}, {up:e}: {:?}", got.said);
        }
    }
}

/// **A root is read at both its places, in every arm and either order**: one
/// parameter moved along its span, the other the arm's own. In the gap it
/// escalates and past the band it refuses.
#[test]
fn a_root_one_of_whose_places_is_wrong_is_refused() {
    let line = Flat::Line(O, [3.0, 1.0]);
    let round = Flat::Arc(O, 1.5, 0.0, 1.5);
    let oval = Flat::Ellipse(O, (2.0, 1.0), FRAC_PI_2, (-1.5, 0.0));
    let pairs = [
        [line, Flat::Line([1.0, -1.0], [1.0, 1.0])],
        [line, round],
        [round, line],
        [line, wide(0.0, 1.5)],
        [wide(0.0, 1.5), line],
        [round, Flat::Arc([1.0, 0.0], 1.0, 0.0, 2.0)],
        [round, wide(0.0, 1.5)],
        [wide(0.0, 1.5), round],
        [wide(0.0, 1.5), oval],
    ];
    for pair in pairs {
        let e = edges(Place::Flat, pair);
        let (a, b) = (e.span(0), e.span(1));
        let Method::Closed(arm) = method(a.carrier().kind(), b.carrier().kind()) else {
            panic!("{pair:?}: a closed form")
        };
        let posed = super::pose::closed(
            arm,
            (&a, &b),
            (Coplanarity::Given, &super::Way::new(false)),
            (&[], &[]),
            band(),
        );
        let Ok(Pose::Generic(roots)) = posed else {
            panic!("{pair:?}: {posed:?}")
        };
        let held = |c: Candidate<f64>| {
            let mut found = Found::default();
            found.read_placed(&a, &b, c, band());
            let fault = found.held.first().map(|(_, f)| *f);
            (found.points.len(), fault)
        };
        let met: Vec<_> = roots.iter().filter(|c| held(**c).0 == 1).collect();
        assert_eq!(met.len(), 1, "{pair:?}: {roots:?}");
        let root = *met[0];
        let along = |s: &Span<'_, f64>, t: f64, by: f64| t + by / s.carrier().deriv(t).norm();
        for by in [IN_GAP, 1e-3] {
            let moved = [
                Candidate {
                    ta: along(&a, root.ta, by),
                    ..root
                },
                Candidate {
                    tb: along(&b, root.tb, by),
                    ..root
                },
            ];
            for c in moved {
                let got = held(c);
                let refused = match got.1 {
                    Some(MeetFault::Escalated(_)) => by == IN_GAP,
                    Some(MeetFault::Unsettled(_)) => by == 1e-3,
                    _ => false,
                };
                assert!(got.0 == 0 && refused, "{pair:?} moved by {by:e}: {got:?}");
            }
        }
    }
}

/// **A root is a meeting only where both places name one point**: the gap
/// between them escalates in the band's gap and refuses past it, and is
/// read as no meeting only where a place is off its span.
#[test]
fn a_root_whose_places_part_is_refused() {
    let placed = |gap: f64, tb: f64| {
        let line = |y: f64| {
            let (line, _) = geom::Line::chord(Point3::new(0.0, y, 0.0), Point3::new(1.0, y, 0.0));
            Curve3::Line(line)
        };
        let (a, b) = (line(0.0), line(gap));
        let mut found = Found::default();
        let root = Candidate {
            point: Point3::new(0.5, 0.0, 0.0),
            ta: 0.5,
            tb,
            bound: None,
            root: Root::Crossing,
            members: [crate::curve_pair::Members::Enclosed; 2],
        };
        let spans = [&a, &b].map(|c| Span::new(c, (0.0, 1.0)));
        found.read_placed(&spans[0], &spans[1], root, band());
        (
            found.points.len(),
            found.held.into_iter().map(|(_, f)| f).next(),
        )
    };
    assert!(matches!(placed(0.0, 0.5), (1, None)));
    assert!(matches!(
        placed(IN_GAP, 0.5),
        (0, Some(MeetFault::Escalated(_)))
    ));
    assert!(matches!(
        placed(0.1, 0.5),
        (0, Some(MeetFault::Unsettled(_)))
    ));
    assert!(matches!(placed(0.1, 2.0), (0, None)));
}

/// A sketch's line from `a` along `d`, its length `len`, to `end` as its
/// sketch stores it.
fn boxed_line(
    a: Point2<Interval>,
    d: [f64; 2],
    len: Interval,
    end: Point2<Interval>,
) -> SketchSpan<Interval> {
    let along = UnitVec2::normalized(Vec2::new(
        Interval::from_f64(d[0]),
        Interval::from_f64(d[1]),
    ));
    SketchSpan::line(&SketchLine::along(a, along, len), end)
}

/// A half-width a thousand times the escalation, so that a box of it is read
/// against itself as undecided.
const WIDE: f64 = 1e4 * Z;

/// **Two lines that a found end joins are owed no crossing beside it**: a
/// rectangle's roof, which starts at a corner known to a box and stops at one
/// stored exactly, and the wall down from there. The ends decide that they
/// meet at the exact corner. The crossing is that corner, and solved again
/// from the roof's start it is a box to read against it.
///
/// Red where the crossing is offered: `MeetRead::PairGap` escalates.
#[test]
fn a_found_end_is_the_crossing_of_two_lines() {
    let (zero, one) = (Interval::from_f64(0.0), Interval::from_f64(1.0));
    let width = Interval::from_bounds(1.0 - WIDE, 1.0 + WIDE);
    let corner = Point2::new(zero, one);
    let roof = boxed_line(Point2::new(width, one), [-1.0, 0.0], width, corner);
    let wall = boxed_line(corner, [0.0, -1.0], one, Point2::new(zero, zero));
    for (label, [a, b], at) in [
        (
            "roof first",
            [roof.clone(), wall.clone()],
            [SpanEnd::Stop, SpanEnd::Start],
        ),
        ("wall first", [wall, roof], [SpanEnd::Start, SpanEnd::Stop]),
    ] {
        let met = InOnePlane::in_sketch(a, b)
            .meet(band())
            .unwrap_or_else(|e| panic!("{label}: {:?}", e.fault));
        assert!(
            matches!(&met.points[..], [m] if ends_at(m, at)),
            "{label}: {met:?}"
        );
    }
}

/// **The reader in space owes a corner of two lines no second crossing either**
/// ([`meet`]): the corner is a box, and the crossing solved from the lines' starts is
/// a wider one round it.
///
/// Red where the crossing is offered.
#[test]
fn a_boxed_corner_of_two_lines_is_one_meeting_in_space() {
    let [zero, one] = [0.0, 1.0].map(Interval::from_f64);
    let width = Interval::from_bounds(1.0 - WIDE, 1.0 + WIDE);
    let at = |x, y| Point3::new(x, y, zero);
    let (start, corner, foot) = (at(width, one), at(zero, one), at(zero, zero));
    let [roof, wall] =
        [(start, corner), (corner, foot)].map(|(a, b)| Curve3::Line(geom::Line::chord(a, b).0));
    let roof = Span::new(&roof, (zero, width))
        .joined(SpanEnd::Start, start, band())
        .joined(SpanEnd::Stop, corner, band());
    let wall = Span::new(&wall, (zero, one))
        .joined(SpanEnd::Start, corner, band())
        .joined(SpanEnd::Stop, foot, band());
    for (label, met, ends) in [
        (
            "roof first",
            meet(&roof, &wall, band()),
            [SpanEnd::Stop, SpanEnd::Start],
        ),
        (
            "wall first",
            meet(&wall, &roof, band()),
            [SpanEnd::Start, SpanEnd::Stop],
        ),
    ] {
        let met = met.unwrap_or_else(|e| panic!("{label}: {:?}", e.fault));
        assert!(
            matches!(&met.points[..], [m] if ends_at(m, ends)),
            "{label}: {met:?}"
        );
    }
}

/// An arc by its far end, its centre, and its radius and sweep.
type FromCorner = ([f64; 2], [f64; 2], (f64, f64));

/// The two arcs from `corner` in space, read by [`meet`] in both orders: whether each says the corner alone.
fn corner_alone_in_space<T: StoresFoot>(
    zero: f64,
    corner: [f64; 2],
    arcs: [FromCorner; 2],
) -> [bool; 2] {
    let band = Band::new(zero, 10.0 * zero).unwrap();
    let i = T::from_f64;
    let at = |[x, y]: [f64; 2]| Point3::new(i(x), i(y), i(0.0));
    let circles = arcs.map(|(_, centre, (r, sweep))| {
        let up = Vec3::new(i(0.0), i(0.0), i(f64::signum(sweep)));
        let on = Frame::new(at(centre), up, at(corner) - at(centre));
        Curve3::Circle(geom::Circle::new(on, Size::fixture(i(r))))
    });
    let span = |k: usize| {
        let (stop, _, (_, sweep)) = arcs[k];
        Span::new(&circles[k], (i(0.0), i(sweep.abs())))
            .joined(SpanEnd::Start, at(corner), band)
            .joined(SpanEnd::Stop, at(stop), band)
    };
    let at_starts = |m: &Meeting<T>| {
        matches!(
            (m.on_a, m.on_b),
            (Hit::End(SpanEnd::Start), Hit::End(SpanEnd::Start))
        )
    };
    [(0, 1), (1, 0)].map(|(k, l)| {
        meet(&span(k), &span(l), band).is_ok_and(|met| {
            met.took_in.is_empty() && matches!(&met.points[..], [m] if at_starts(m))
        })
    })
}

/// **The reader in space takes a corner of two arcs that nearly touch as one
/// meeting**, a box's too: an extreme within the zero is owed nothing beside a found
/// end there ([`Coplanarity::Read`]), wherever the roots are. Its readers take a
/// meeting as a point, and excuse none.
///
/// Red where the touch is read in space as it is in one plane.
#[test]
fn a_corner_of_two_arcs_that_nearly_touch_is_one_meeting_in_space() {
    let coarse = (
        1e-6,
        [-0.15338079159765372, 0.13388637608468823],
        [
            (
                [-0.2321459570070806, 0.2109030051919189],
                [-0.7369659508821919, -0.38416311327266894],
                (0.7803505055810359, 0.14128648675166455),
            ),
            (
                [-0.381292043351005, 0.3106037490897449],
                [-0.7390123401256257, -0.3860723208445628],
                (0.7831483621534524, 0.3703659455844166),
            ),
        ],
    );
    let fine = (
        1.37e-12,
        [0.04355851880683104, 0.5634015109741726],
        [
            (
                [-0.3064579681083172, 0.31028127096228664],
                [0.3138349371446192, -0.17890143936210656],
                (0.7899765897717776, 0.5538406682101081),
            ),
            (
                [0.08769346244358323, 0.5780153630497236],
                [0.31383493315377664, -0.17890142847748325],
                (0.7899765781786258, -0.05886021877907054),
            ),
        ],
    );
    for (zero, corner, arcs) in [coarse, fine] {
        let points = corner_alone_in_space::<f64>(zero, corner, arcs);
        let boxes = corner_alone_in_space::<Interval>(zero, corner, arcs);
        assert_eq!(
            (points, boxes),
            ([true; 2], [true; 2]),
            "a zero of {zero:e}"
        );
    }
}

/// Whether `m` is at these ends of the two spans.
fn ends_at(m: &Meeting<Interval>, [on_a, on_b]: [SpanEnd; 2]) -> bool {
    matches!((m.on_a, m.on_b), (Hit::End(a), Hit::End(b)) if a == on_a && b == on_b)
}

/// **An end of each span that is one vertex is a meeting with no reading**
/// ([`InOnePlane::sharing`]): a rectangle's corner known to a box, a loop of
/// a chord and an arc that share both ends.
///
/// Red where the ends are read against each other, as each pair is with its
/// vertices unsaid: `CarrierRead::Gap` escalates.
/// Red too where the arc's ends are read from the numbers and not as they are said to
/// stand ([`SketchSpan::landing_within`]), its radius being a box.
#[test]
fn an_end_of_each_that_is_one_vertex_is_a_meeting_unread() {
    use SpanEnd::{Start, Stop};
    let (zero, one) = (Interval::from_f64(0.0), Interval::from_f64(1.0));
    let boxed = |x: f64| Interval::from_bounds(x - WIDE, x + WIDE);
    let corner = Point2::new(boxed(1.0), zero);
    let floor = boxed_line(Point2::new(zero, zero), [1.0, 0.0], boxed(1.0), corner);
    let wall = boxed_line(corner, [0.0, 1.0], one, Point2::new(boxed(1.0), one));
    let (west, east) = (
        Point2::new(boxed(-1.0), zero),
        Point2::new(boxed(1.0), zero),
    );
    let chord = boxed_line(west, [1.0, 0.0], boxed(2.0), east).landing_within([0, 0]);
    let round = |a, b| {
        let arc = Arc2 {
            centre: Point2::new(zero, zero),
            radius: boxed(1.0),
            sweep: Interval::from_f64(PI),
        };
        SketchSpan::arc(a, b, arc).unwrap().landing_within([1, 2])
    };
    for (label, [a, b], vertices) in [
        ("corner", [floor, wall], &[(Stop, Start)][..]),
        (
            "chord and arc",
            [chord, round(east, west)],
            &[(Stop, Start), (Start, Stop)],
        ),
    ] {
        let swapped: Vec<_> = vertices.iter().map(|&(a, b)| (b, a)).collect();
        for (a, b, vertices) in [
            (a.clone(), b.clone(), vertices),
            (b.clone(), a.clone(), &swapped[..]),
        ] {
            let pair = InOnePlane::in_sketch(a, b);
            let unsaid = pair.meet(band()).map_err(|r| r.fault);
            assert!(
                matches!(unsaid, Err(MeetFault::Escalated(_))),
                "{label}, unsaid: {unsaid:?}"
            );
            let met = pair.sharing(vertices, band()).meet(band());
            let met = met.unwrap_or_else(|e| panic!("{label}: {:?}", e.fault));
            let said = |m| vertices.iter().any(|&(a, b)| ends_at(m, [a, b]));
            assert!(
                met.points.len() == vertices.len() && met.points.iter().all(said),
                "{label}: {met:?}"
            );
        }
    }
}

/// Whether `got` is the refusal of a root that a box leaves wider than the band.
fn refuses_a_wide_root(got: &Result<Meetings<Interval>, MeetRefusal<Interval>>) -> bool {
    let row = |why: &geom_core::Indeterminate| why.predicate.name();
    matches!(got, Err(r) if matches!(&r.fault, MeetFault::Escalated(why)
        if row(why) == MeetRead::PairGap.erased().name()))
}

/// **Only the ends that are one vertex go unread.** Two lines that share a
/// corner, and the second's far end is on the first: a corner folded shut.
/// The far end is read, and the two share a run.
#[test]
fn a_shared_vertex_leaves_the_other_ends_read() {
    let zero = Interval::from_f64(0.0);
    let at = |x: f64| Point2::new(Interval::from_f64(x), zero);
    let out = boxed_line(at(0.0), [1.0, 0.0], Interval::from_f64(1.0), at(1.0));
    let back = boxed_line(at(1.0), [-1.0, 0.0], Interval::from_f64(0.5), at(0.5));
    let met = InOnePlane::in_sketch(out, back)
        .sharing(&[(SpanEnd::Stop, SpanEnd::Start)], band())
        .meet(band())
        .unwrap();
    assert!(met.shares_a_run(), "{met:?}");
}

/// Two ends proved past the band of each other are not one vertex.
#[test]
#[cfg(debug_assertions)]
#[should_panic(expected = "two ends named one vertex that stand apart")]
fn two_ends_that_stand_apart_are_not_one_vertex() {
    let (zero, one) = (Interval::from_f64(0.0), Interval::from_f64(1.0));
    let line = |y| {
        let y = Interval::from_f64(y);
        boxed_line(Point2::new(zero, y), [1.0, 0.0], one, Point2::new(one, y))
    };
    let _ = InOnePlane::in_sketch(line(0.0), line(1.0))
        .sharing(&[(SpanEnd::Stop, SpanEnd::Stop)], band());
}

/// **Whether a caller that excuses the spans' shared vertices excuses the whole
/// answer**: every meeting is at one, and its stretch took in nothing beside it
/// ([`Meetings::took_in`]).
fn only_vertices<T: Decide>(
    got: &Result<Meetings<T>, MeetRefusal<T>>,
    vertices: &[(SpanEnd, SpanEnd)],
) -> bool {
    let shared = |m: &Meeting<T>| match (m.on_a, m.on_b) {
        (Hit::End(a), Hit::End(b)) => vertices.contains(&(a, b)),
        _ => false,
    };
    got.as_ref()
        .is_ok_and(|m| m.shared.is_none() && m.took_in.is_empty() && m.points.iter().all(shared))
}

/// [`only_vertices`] of `pair` in both orders, at `f64` and at `Interval`.
fn lanes_excuse(pair: [Flat; 2], vertices: &[(SpanEnd, SpanEnd)]) -> [(&'static str, bool); 4] {
    let swapped: Vec<_> = vertices.iter().map(|&(a, b)| (b, a)).collect();
    let said = |pair, vertices: &[_]| {
        let got = edges(Place::Flat, pair);
        let got = got.in_one_plane().sharing(vertices, band()).meet(band());
        let over = boxed(Place::Flat, pair);
        let over = over.in_one_plane().sharing(vertices, band()).meet(band());
        [
            ("f64", only_vertices(&got, vertices)),
            ("Interval", only_vertices(&over, vertices)),
        ]
    };
    let ([a, b], [c, d]) = (said(pair, vertices), said([pair[1], pair[0]], &swapped));
    [a, b, c, d]
}

/// [`only_vertices`] of `pair` on a record, in both orders and at `f64` and
/// `Interval`: what they all say.
fn excused(label: &str, pair: [Flat; 2], vertices: &[(SpanEnd, SpanEnd)]) -> bool {
    let said = lanes_excuse(pair, vertices);
    assert!(said.iter().all(|s| s.1 == said[0].1), "{label}: {said:?}");
    said[0].1
}

/// The unit circle's or ellipse's arc to `at`, and back from there along one
/// `d` off it and `g` larger where the two are nearest, at the angle zero. The
/// two part by about `d(1 − cos θ) − g`.
fn cusp([d, g, at]: [f64; 3], sweep: f64, q: f64) -> [Flat; 2] {
    let arc = |c, k: f64, (t0, t1)| {
        if q == 1.0 {
            Flat::Arc(c, k, t0, t1 - t0)
        } else {
            Flat::Ellipse(c, (k, k * q), 0.0, (t0, t1))
        }
    };
    [
        arc([0.0, 0.0], 1.0, (at - 2.0, at)),
        arc([d, 0.0], 1.0 - d + g, (at - sweep, at)),
    ]
}

/// **A crossing inside a joint's stretch is not the joint's.** Two arcs meet in
/// a cusp on circles that nearly share a centre, stay within the zero of each
/// other for centimetres, and cross there at `√(2g/d)`. The joint is on both
/// circles to within the zero and at neither root. Where `g < 0` the circles do
/// not cross and the cusp is the one meeting, and so where the chord between the
/// roots is too shallow to be told from a touch at the joint.
///
/// Red where a pair within the zero at an extreme owes no root, which answers
/// the joint alone for all of them.
#[test]
fn a_crossing_inside_a_joints_stretch_is_not_the_joints() {
    let stop = [(SpanEnd::Stop, SpanEnd::Stop)];
    for (d, g, at, sweep, sound) in [
        (17.0, 0.5, 0.0, 1.6, false),
        (17.0, 0.9, 0.0, 1.6, false),
        (34.0, 0.5, 0.0, 1.2, false),
        (100.0, 0.5, 0.0, 0.8, false),
        (1e3, 0.5, 0.0, 0.3, false),
        (17.0, 0.5, -10.0, 1.6, false),
        (17.0, 0.5, 10.0, 1.6, false),
        (1e3, 0.5, -10.0, 0.3, false),
        (1e10, 0.2, 0.0, 0.5, false),
        (17.0, -0.5, 0.0, 1.6, true),
        (1e11, -0.5, 0.0, 0.5, true),
        (5e11, 0.4, 0.0, 0.5, true),
    ] {
        let posed = [d * Z, g * Z, at * Z];
        let label = format!("d = {d}ε, g = {g}ε, joint at {at}ε");
        let round = excused(&label, cusp(posed, sweep, 1.0), &stop);
        assert_eq!(round, sound, "{label}, circles");
        // An ellipse's pair is not divided by what the ends found, and refuses
        // the sound ones too
        // (`work/ovoid/two-ellipses-that-stay-within-the-band-beside-a-joint-refuse.md`).
        for q in [0.6, 1.5] {
            let round = excused(
                &format!("{label}, ellipses of {q}"),
                cusp(posed, sweep, q),
                &stop,
            );
            assert!(sound || !round, "{label}, ellipses of {q}");
        }
    }
}

/// A leg from `j` through `x`: on the ellipse of semi-axes `(p, q)` turned by
/// `tilt`, counterclockwise and on through `sweep`; or along the line, `sweep`
/// long. And, where `past` is said, the same leg with `x` behind it: from `x`'s
/// own place on.
fn leg_through(
    (j, x): ([f64; 2], [f64; 2]),
    axes: Option<(f64, f64, f64)>,
    sweep: f64,
    past: bool,
) -> Flat {
    let d = [x[0] - j[0], x[1] - j[1]];
    let len = d[0].hypot(d[1]);
    let Some((p, q, tilt)) = axes else {
        let from = if past { x } else { j };
        return Flat::Line(from, [0, 1].map(|k| from[k] + d[k] / len * sweep));
    };
    let (sin, cos) = tilt.sin_cos();
    let (u, v) = (d[0] * cos + d[1] * sin, d[1] * cos - d[0] * sin);
    let at = (-u / p).atan2(v / q);
    let half = (len / 2.0 / (p * at.sin()).hypot(q * at.cos())).asin();
    let from = at - half;
    let (u, v) = (p * from.cos(), q * from.sin());
    let c = [j[0] - (u * cos - v * sin), j[1] - (u * sin + v * cos)];
    let from = if past { at + half } else { from };
    if p == q {
        Flat::Arc(c, p, from + tilt, sweep)
    } else {
        Flat::Ellipse(c, (p, q), tilt, (from, from + sweep))
    }
}

/// How far `leg`'s point at `share` of it is off the ellipse `(big, small)`
/// about the origin, positive outside and to first order.
fn off_the_host((big, small): (f64, f64), leg: Flat, share: f64) -> f64 {
    let (carrier, (t0, t1)) = leg.placed(&Place::Flat.frame());
    let p = carrier.eval(t0 + (t1 - t0) * share);
    level_off((big, small), [p.x, p.y])
}

/// [`off_the_host`] of the point `(x, y)`.
fn level_off((big, small): (f64, f64), [x, y]: [f64; 2]) -> f64 {
    let level = (x / big).powi(2) + (y / small).powi(2) - 1.0;
    level / (2.0 * (x / big.powi(2)).hypot(y / small.powi(2)))
}

/// **A leg folded back over its neighbour is not one meeting at their joint**,
/// however shallow the lens between the joint and the place where it crosses:
/// from `1e-13` of the neighbour's size to `1e-5`, the band's zero `1e-12`. The
/// leg passes through the joint and through the neighbour's own point, by
/// construction, and at its end stands clear on the other side. A leg that has
/// the neighbour's point behind it does not come back, and the joint is their
/// one meeting.
///
/// Red where the pair's touch is not offered beside the joint, or a stretch does
/// not name what it took in: folds by lines and circles are then the joint
/// alone.
#[test]
fn a_leg_folded_back_over_its_neighbour_is_not_the_joint_alone() {
    let joint = [(SpanEnd::Stop, SpanEnd::Start)];
    let mut rng = test_utils::fuzz::start("folded legs");
    for (host, turns) in [("circle", 1.0), ("ellipse", 3.0)] {
        for leg in ["line", "circle", "ellipse"] {
            let (mut folds, mut left) = (0, 0);
            for _ in 0..test_utils::fuzz::scaled(300) {
                let axes = (rng.range(1.0, turns), 1.0);
                let (tj, back) = (rng.range(-3.0, 3.0), rng.log_uniform(5e-7, 1e-2));
                let on = |t: f64| [axes.0 * t.cos(), axes.1 * t.sin()];
                let own = match leg {
                    "line" => None,
                    "circle" => Some(rng.log_uniform(0.2, 5.0)).map(|r| (r, r, 0.0)),
                    _ => Some((
                        rng.range(0.3, 3.0),
                        rng.range(0.3, 3.0),
                        rng.range(0.0, 3.0),
                    )),
                };
                let beside = if host == "circle" {
                    Flat::Arc([0.0, 0.0], 1.0, tj - 1.0, 1.0)
                } else {
                    Flat::Ellipse([0.0, 0.0], axes, 0.0, (tj - 1.0, tj))
                };
                let said = |leg| {
                    let pair = edges(Place::Flat, [beside, leg]);
                    let met = pair.in_one_plane().sharing(&joint, band()).meet(band());
                    (only_vertices(&met, &joint), met.map_err(|r| r.fault))
                };
                let of = |leg| format!("{}: {beside:?} {leg:?}", test_utils::fuzz::replay());
                let folded = leg_through((on(tj), on(tj - back)), own, 0.3, false);
                if off_the_host(axes, folded, 1.0).abs() > 100.0 * Z {
                    folds += 1;
                    let (excused, met) = said(folded);
                    assert!(!excused, "{} {met:?}", of(folded));
                }
                let away = leg_through((on(tj + back), on(tj)), own, 0.3, true);
                let end = off_the_host(axes, away, 1.0);
                let stays = (1..=40).all(|k| off_the_host(axes, away, 0.7f64.powi(k)) * end > 0.0);
                if end.abs() > 100.0 * Z && stays {
                    left += 1;
                    let (excused, met) = said(away);
                    // An ellipse's shallow crossing beside the joint is left
                    // open, and refuses.
                    let round = host == "circle" && leg != "ellipse";
                    let open = !round && leg != "line" && met.is_err();
                    // At a shallow angle the last digit of the host puts the
                    // joint's own crossing past the band of it, and it is
                    // named: the two have no width between them there
                    // (`work/ovoid/a-shallow-corner-is-past-the-band-of-its-own-root-at-a-fine-tolerance.md`).
                    let own = met.as_ref().is_ok_and(|m| {
                        m.points.len() == 1
                            && m.took_in.iter().all(|(_, m)| {
                                let half =
                                    [0, 1].map(|k| (on(tj)[k] + [m.point.x, m.point.y][k]) / 2.0);
                                level_off(axes, half).abs() < 1e-15
                            })
                    });
                    assert!(excused || own || open, "{} {met:?}", of(away));
                }
            }
            let least = test_utils::fuzz::scaled(200);
            assert!(
                folds > least && left > least,
                "{host} by {leg}: {folds}, {left}"
            );
        }
    }
}

/// **A cusp drawn a little off is the joint alone where it turns away**, and is
/// not where it turns in: a line back along the arc's tangent, turned by `off`,
/// crosses again `2r·off` on. A turn whose crossing is within the zero of the
/// joint is the joint's.
///
/// Between the two is a turn of `1e3·Z`, which is no row: its lens is under
/// `1e-18` deep, so at `f64` it is a touch (`Range::rootless`), and the box names
/// its crossing, thousands of zeros from the joint.
#[test]
fn a_cusp_drawn_a_little_off_is_the_joint_where_it_turns_away() {
    let joint = [(SpanEnd::Stop, SpanEnd::Start)];
    let hosts = [
        Flat::Arc([0.0, 0.0], 1.5, 0.5, 1.2),
        Flat::Ellipse([0.0, 0.0], (2.0, 1.0), 0.4, (0.5, 1.7)),
    ];
    for host in hosts {
        let (carrier, (_, t1)) = host.placed(&Place::Flat.frame());
        let (at, run) = (carrier.eval(t1), carrier.deriv(t1).normalize());
        for (off, sound) in [
            (0.0, true),
            (-0.1 * Z, true),
            (-1e3 * Z, true),
            (-1e5 * Z, true),
            (0.1 * Z, true),
            (1e5 * Z, false),
            (1e6 * Z, false),
            (1e7 * Z, false),
        ] {
            let (sin, cos) = off.sin_cos();
            let back = [-run.x * cos - run.y * sin, -run.y * cos + run.x * sin];
            let leg = Flat::Line([at.x, at.y], [at.x + 0.5 * back[0], at.y + 0.5 * back[1]]);
            let label = format!("{host:?} turned {off:e}");
            assert_eq!(excused(&label, [host, leg], &joint), sound, "{label}");
        }
    }
}

/// **A corner that stands off an arc by less than the zero accounts for no root
/// that is past the band of it.** The host ends at the corner, `off` along its
/// outward normal, and a leg goes back from there, turned by `turn` toward the
/// normal. Turned in from outside it crosses the host about `off/turn` on, a
/// thousand zeros and more, and runs hundreds of zeros deep. From inside, turned
/// in, it does not meet the host again. Along the tangent the two are a touch at
/// the corner, from up to the zero inside or outside.
///
/// Red where the corner is taken for the root on its side, or for one that is
/// within the zero of the tangent there.
#[test]
fn a_corner_off_its_arc_does_not_account_for_a_crossing_past_its_band() {
    let hosts = [
        (1.5, Flat::Arc([0.0, 0.0], 1.5, 0.5, 1.2)),
        (1.0, Flat::Ellipse([0.0, 0.0], (2.0, 1.0), 0.4, (0.5, 1.7))),
    ];
    let shallow = 30.0 * Z.sqrt();
    for (size, host) in hosts {
        let (carrier, (_, t1)) = host.placed(&Place::Flat.frame());
        let (at, run) = (carrier.eval(t1), carrier.deriv(t1).normalize());
        let out = [run.y, -run.x];
        for (off, turn, crosses) in [
            (0.9, shallow, true),
            (0.1, shallow, true),
            (0.9, 10.0 * shallow, true),
            (-0.9, shallow, false),
            (0.0, 0.0, false),
            (0.9, 0.0, false),
            (-0.9, 0.0, false),
        ] {
            let v = [at.x + out[0] * off * Z, at.y + out[1] * off * Z];
            let (sin, cos) = f64::sin_cos(turn);
            let back = [-run.x * cos - out[0] * sin, -run.y * cos - out[1] * sin];
            // Turned in, short of where it comes out of the host again.
            let long = if turn == 0.0 { 0.3 } else { size * turn };
            // One that bends with the host, less than it does, and ends at the
            // corner.
            let bent = |p: f64, q: f64| {
                let c = [v[0] + back[1] * p, v[1] - back[0] * p];
                let from = (v[1] - c[1]).atan2(v[0] - c[0]);
                if p == q {
                    Flat::Arc(c, p, from - long / p, long / p)
                } else {
                    Flat::Ellipse(c, (p, q), from, (-long / q, 0.0))
                }
            };
            let line = Flat::Line(v, [v[0] + long * back[0], v[1] + long * back[1]]);
            for (leg, there) in [
                (line, SpanEnd::Start),
                (bent(8.0, 8.0), SpanEnd::Stop),
                (bent(8.0, 8.1), SpanEnd::Stop),
            ] {
                let label = format!("{host:?} by {leg:?}, {off} zeros off, turned {turn:e}");
                let round = matches!((host, leg), (Flat::Arc(..), Flat::Line(..) | Flat::Arc(..)));
                for (lane, alone) in lanes_excuse([host, leg], &[(SpanEnd::Stop, there)]) {
                    if crosses {
                        assert!(!alone, "{lane}: {label}");
                    } else {
                        // An ellipse's shallow corner may be left open, and any
                        // over a box.
                        assert!(alone || !round || lane == "Interval", "{lane}: {label}");
                    }
                }
            }
        }
    }
}

/// **A corner known to its last digit that stands off its arc is not the corner
/// alone.** An ellipse's arc ends at the corner, `off` along its outward normal, and a
/// line goes back over it, turned in by `turn` and as long: each member crosses the
/// host about `off/turn` on, 1,400 zeros and more.
///
/// Red where a root whose distance from the corner is not decided is taken for the
/// corner's own.
#[test]
fn a_boxed_corner_off_its_arc_is_not_the_corner_alone() {
    let zero = 1.37e-12;
    let band = Band::new(zero, 10.0 * zero).unwrap();
    let joint = [(SpanEnd::Stop, SpanEnd::Start)];
    let i = <Interval as Real>::from_f64;
    let host = Flat::Ellipse([0.0, 0.0], (2.0, 1.0), 0.0, (-0.1, 0.7));
    let (carrier, (_, t1)) = host.placed(&Place::Flat.frame());
    let (at, run) = (carrier.eval(t1), carrier.deriv(t1).normalize());
    let out = [run.y, -run.x];
    for off in [0.5, 0.9] {
        for turn in [20.0, 30.0, 100.0, 300.0].map(|turn| turn * zero.sqrt()) {
            let up = i(off * zero);
            let v = [i(at.x) + up * i(out[0]), i(at.y) + up * i(out[1])];
            let (sin, cos) = turn.sin_cos();
            let back = [-run.x * cos - out[0] * sin, -run.y * cos - out[1] * sin];
            // The line is through its two ends, as a drawn one is, so its direction is
            // a box too.
            let end = [at.x + turn * back[0], at.y + turn * back[1]].map(i);
            let [v, end] = [v, end].map(|[x, y]| Point3::new(x, y, i(0.0)));
            let (line, length) = geom::Line::chord(v, end);
            let mut pair = boxed(Place::Flat, [host, Flat::Line([0.0, 0.0], back)]);
            pair.spans[1] = (Curve3::Line(line), (i(0.0), length));
            pair.vertices[0][1] = v;
            pair.vertices[1] = [v, end];
            let met = pair.in_one_plane().sharing(&joint, band).meet(band);
            let label = format!("{off} zeros off, turned {turn:e}");
            assert!(!only_vertices(&met, &joint), "{label}: {met:?}");
        }
    }
}

/// **A corner of an arc and a short line known to a box is the corner alone**: a
/// thousandth of the zero each way on every coordinate and size, a line from a
/// micrometre to a tenth of a metre, off a circle's arc and an ellipse's.
///
/// The line's direction is known to the box over its length, and its carrier takes that
/// across the arc, so by the carriers alone the corner's root is open below about a
/// centimetre at 45°. Red where the two spans are not read after it.
#[test]
fn a_boxed_corner_of_a_short_line_is_the_corner_alone() {
    let band = band();
    let joint = [(SpanEnd::Stop, SpanEnd::Start)];
    let i = <Interval as Real>::from_f64;
    let known = |x: f64| Interval::from_bounds(x - 1e-3 * Z, x + 1e-3 * Z);
    let boxed_at = |[x, y]: [f64; 2]| Point3::new(known(x), known(y), i(0.0));
    let span = (-0.7, 0.3);
    for host in [
        Flat::Arc([0.0, 0.0], 1.0, span.0, 1.0),
        Flat::Ellipse([0.0, 0.0], (1.0, 0.6), 0.0, span),
    ] {
        let (carrier, (_, t1)) = host.placed(&Place::Flat.frame());
        let (at, run) = (carrier.eval(t1), carrier.deriv(t1).normalize());
        let v = [at.x, at.y];
        for degrees in [5.0_f64, 45.0, 90.0] {
            // Out of the arc, this far off its tangent.
            let (sin, cos) = degrees.to_radians().sin_cos();
            let u = [run.x * cos + run.y * sin, run.y * cos - run.x * sin];
            for long in [1e-6, 1e-5, 1e-4, 1e-3, 1e-2, 1e-1] {
                let end = [v[0] + long * u[0], v[1] + long * u[1]];
                let mut pair = boxed(Place::Flat, [host, Flat::Line(v, end)]);
                let centred = |frame: Frame<Interval>| frame.with_origin(boxed_at([0.0, 0.0]));
                pair.spans[0].0 = match &pair.spans[0].0 {
                    Curve3::Circle(k) => {
                        let size = Size::fixture(known(1.0));
                        Curve3::Circle(geom::Circle::new(centred(k.frame()), size))
                    }
                    Curve3::Ellipse(k) => {
                        let [a, b] = [1.0, 0.6].map(|r| Size::fixture(known(r)));
                        Curve3::Ellipse(geom::Ellipse::new(centred(k.frame()), a, b))
                    }
                    other => panic!("an arc's carrier is a conic, not {other:?}"),
                };
                let ends = [v, end].map(boxed_at);
                let (line, length) = geom::Line::chord(ends[0], ends[1]);
                pair.spans[1] = (Curve3::Line(line), (i(0.0), length));
                pair.vertices = [[pair.vertices[0][0], ends[0]], ends];
                let met = pair.in_one_plane().sharing(&joint, band).meet(band);
                let label = format!("{host:?}, {long} m at {degrees}\u{b0}");
                assert!(only_vertices(&met, &joint), "{label}: {met:?}");
            }
        }
    }
}

/// **Nor is it for two arcs**, by [`a_boxed_corner_off_its_arc_is_not_the_corner_alone`]:
/// the second one's centre is known to 0.69 of `off` in each coordinate, which moves its
/// circle by 0.973 of `off` at the most. So each member crosses the host 0.027 of
/// `off/turn` from the corner or farther, 38 zeros and more, and the root as computed
/// reaches the corner.
///
/// Red where the reader of two circles takes such a root for the corner's own.
#[test]
fn a_corner_off_its_arc_is_not_the_corner_alone_by_an_arc_with_a_boxed_centre() {
    let zero = 1.37e-12;
    let band = Band::new(zero, 10.0 * zero).unwrap();
    let joint = [(SpanEnd::Stop, SpanEnd::Stop)];
    let i = <Interval as Real>::from_f64;
    let (at, big) = (0.7_f64, 8.0);
    let host = Flat::Arc([0.0, 0.0], 1.5, -0.1, at + 0.1);
    let (out, run) = ([at.cos(), at.sin()], [-at.sin(), at.cos()]);
    for off in [0.5, 0.9] {
        for turn in [20.0, 30.0, 100.0, 300.0].map(|turn| turn * zero.sqrt()) {
            let v = out.map(|x| (1.5 + off * zero) * x);
            let (sin, cos) = turn.sin_cos();
            let back = [0, 1].map(|k| -run[k] * cos - out[k] * sin);
            let c = [v[0] + back[1] * big, v[1] - back[0] * big];
            let (from, sweep) = ((v[1] - c[1]).atan2(v[0] - c[0]), turn / big);
            let mut pair = boxed(Place::Flat, [host, Flat::Arc(c, big, from - sweep, sweep)]);
            let wide = 0.69 * off * zero;
            let known = |x: f64| Interval::from_bounds(x - wide, x + wide);
            let frame = Frame::new(
                Point3::new(known(c[0]), known(c[1]), i(0.0)),
                Vec3::new(i(0.0), i(0.0), i(1.0)),
                Vec3::new(i((from - sweep).cos()), i((from - sweep).sin()), i(0.0)),
            );
            pair.spans[1].0 = Curve3::Circle(geom::Circle::new(frame, Size::fixture(i(big))));
            let met = pair.in_one_plane().sharing(&joint, band).meet(band);
            let label = format!("{off} zeros off, turned {turn:e}");
            assert!(!only_vertices(&met, &joint), "{label}: {met:?}");
        }
    }
}

/// **A line that comes in to a corner off the arc that leaves there** crosses the
/// arc before it, 8,000 zeros from the corner, though the corner is within the
/// zero of the circle.
#[test]
fn a_line_that_crosses_the_next_arc_before_their_corner_is_not_the_corner_alone() {
    let band = Band::new(1e-9, 1e-8).unwrap();
    let joint = [(SpanEnd::Stop, SpanEnd::Start)];
    let line = Flat::Line([1.0, -1e-4], [0.0, 0.0]);
    let arc = Flat::Arc([0.0, 10.0 - 0.8e-9], 10.0, -PI / 2.0, 0.5);
    let met = edges(Place::Flat, [line, arc]);
    let met = met.in_one_plane().sharing(&joint, band).meet(band);
    assert!(!only_vertices(&met, &joint), "{met:?}");
}

/// **A smooth joint of two ellipse arcs is the joint alone**: two halves with
/// one axis shared, their tangents one at the joint and their bends not, and an
/// ellipse's own halves.
#[test]
fn a_smooth_joint_of_two_ellipse_arcs_is_the_joint_alone() {
    let half = |q: f64, from: f64| Flat::Ellipse([0.0, 0.0], (0.6, q), 0.0, (from, from + PI));
    let both = [
        (SpanEnd::Stop, SpanEnd::Start),
        (SpanEnd::Start, SpanEnd::Stop),
    ];
    for (q1, q2) in [(1.2, 0.7), (0.3, 0.9)] {
        let pair = [half(q1, 0.0), half(q2, PI)];
        assert!(excused(&format!("{q1} on {q2}"), pair, &both), "{q1}, {q2}");
    }
}

/// **A loop doubled back on itself has a pair that is not its joint alone**:
/// three arcs, nowhere a zero apart, whose every end is a joint.
#[test]
fn three_arcs_doubled_back_are_not_their_joints_alone() {
    // Drawn for a zero of `1e-9`: lengths along the arcs go as its root.
    let arcs = [
        Flat::Ellipse(
            [0.0, 0.0],
            (1.0, 1.0050954005628465),
            0.0,
            (5.240484518377686, 5.240484518377686 + 0.0004657155350836868),
        ),
        Flat::Arc(
            [0.6795514412585392, -1.1665571641891626],
            0.34625441276792746,
            2.101522281207024,
            9.548709014777063e-5,
        ),
        Flat::Arc(
            [0.001343288371174589, -0.011066983753962312],
            0.9935679104414935,
            -1.0400519888440756,
            -0.0004360616388087398,
        ),
    ];
    let band = Band::new(1e-9, 1e-8).unwrap();
    let joint = [(SpanEnd::Stop, SpanEnd::Start)];
    let alone = (0..3).all(|k| {
        let pair = edges(Place::Flat, [arcs[k], arcs[(k + 1) % 3]]);
        only_vertices(
            &pair.in_one_plane().sharing(&joint, band).meet(band),
            &joint,
        )
    });
    assert!(!alone);
}

/// **Two legs between the same two vertices are not those alone where they
/// cross beside each**: circles whose centres are near, fifty zeros apart
/// between their crossings, and the legs' ends within the zero past each
/// crossing.
///
/// Red where the ends, one on each side of the extremes, are read as the two
/// crossings.
#[test]
fn a_two_leg_loop_that_crosses_beside_each_vertex_is_not_its_vertices_alone() {
    let vertices = [
        (SpanEnd::Stop, SpanEnd::Stop),
        (SpanEnd::Start, SpanEnd::Start),
    ];
    // Where the centres are nearest, the circles cross at so shallow an angle
    // that their last digit puts a crossing past the band of a vertex at it, so the
    // sound loops are no row there
    // (`work/ovoid/a-shallow-corner-is-past-the-band-of-its-own-root-at-a-fine-tolerance.md`).
    let crossing = (0.9, false);
    for (d, cases) in [
        (1e8 * Z, &[crossing][..]),
        (1e11 * Z, &[(0.0, true), crossing, (-0.9, true)]),
    ] {
        // The two cross at this angle on the first, and the second's radius
        // follows.
        let cross = 1e-3_f64;
        let radius = (cross.cos() - d).hypot(cross.sin());
        for &(off, sound) in cases {
            let t = cross + off * Z * radius / (d * cross.sin());
            // The first leg's ends, seen from the second's centre.
            let u = t.sin().atan2(t.cos() - d);
            let legs = [
                Flat::Arc([0.0, 0.0], 1.0, -t, 2.0 * t),
                Flat::Arc([d, 0.0], radius, -u, 2.0 * u),
            ];
            let label = format!("centres {d:e} apart, ends {off}ε past the crossings");
            for (lane, alone) in lanes_excuse(legs, &vertices) {
                // *Not yet*: over a box each root is wider than the band
                // (`work/ovoid/a-boxed-corners-own-root-could-be-excused-by-the-depth-of-its-lobe.md`).
                let wide = lane == "Interval" && sound && !alone && {
                    let over = boxed(Place::Flat, legs);
                    let over = over.in_one_plane().sharing(&vertices, band());
                    refuses_a_wide_root(&over.meet(band()))
                };
                assert!(alone == sound || wide, "{lane}: {label}");
            }
        }
    }
}

/// **What a stretch took in is told with the meeting that took it**, by its index
/// among the answer's meetings, and where its holder has it: each vertex of an arc
/// and its chord has the crossing beside it, on a record off the origin too.
///
/// Red where every index is the first's, and where the places are left in the
/// pair's own coordinates.
#[test]
fn what_a_stretch_took_in_is_told_with_its_meeting_and_in_its_holders_place() {
    let vertices = [
        (SpanEnd::Stop, SpanEnd::Stop),
        (SpanEnd::Start, SpanEnd::Start),
    ];
    // The chord's ends half a zero outside the arc's, so each crosses the arc about
    // `Z/2` over the half angle inside its vertex.
    let half = 1e-4_f64;
    let [x, y] = Flat::on_circle([0.0, 0.0], 1.0 + 0.5 * Z, half);
    let legs = [
        Flat::Arc([0.0, 0.0], 1.0, -half, 2.0 * half),
        Flat::Line([x, -y], [x, y]),
    ];
    for place in [Place::Flat, Place::Tilted] {
        let pair = edges(place, legs);
        let met = pair.in_one_plane().sharing(&vertices, band()).meet(band());
        let met = met.unwrap_or_else(|why| panic!("{place:?}: {why:?}"));
        let mut of: Vec<_> = met.took_in.iter().map(|&(k, _)| k).collect();
        of.sort_unstable();
        assert_eq!((met.points.len(), &of[..]), (2, &[0, 1][..]), "{place:?}");
        for (k, beside) in &met.took_in {
            let far = |m: &Meeting<f64>| (m.point - beside.point).norm();
            let [own, other] = [*k, 1 - *k].map(|k| far(&met.points[k]));
            assert!(
                own < 1e-8 && other > 1e-4,
                "{place:?}: {own:e} from its own and {other:e} from the other"
            );
        }
    }
}

/// **Two ellipses that pass each other within the zero touch where their crossings
/// are within it of the flatter one's tangent, and else cross twice**, in either
/// order: bends of 1 and `bend` at one normal, the rounder `deep` zeros past the
/// flatter, which cross at `±√(2·deep/(1 − bend))`.
///
/// Red where the rounder is asked, or the first, and where the crossings are placed
/// by their share and not by its root.
#[test]
fn two_ellipses_within_the_zero_touch_by_the_flatter_ones_tangent() {
    // The end of the first axis is at `x`, and the bend there is `p/q²`.
    let leg = |x: f64, p: f64, bend: f64| {
        Flat::Ellipse([x - p, 0.0], (p, (p / bend).sqrt()), 0.0, (-0.3, 0.3))
    };
    // The rounder is `deep/(1 − bend)` zeros off its own tangent at the crossings, and
    // the flatter `bend` of that: 0.4 and 0.2, then 1.2 and 0.9, then 2 and 1.8.
    for (bend, deep, one) in [(0.5, 0.2, true), (0.75, 0.3, true), (0.9, 0.2, false)] {
        let pair = [leg(deep * Z, 0.8, 1.0), leg(0.0, 0.9, bend)];
        let half = (2.0 * deep * Z / (1.0 - bend)).sqrt();
        for pair in [pair, [pair[1], pair[0]]] {
            let label = format!("bends 1 and {bend}, {deep}ε deep, {pair:?}");
            let got = edges(Place::Flat, pair);
            let got = got.in_one_plane().meet(band());
            let at: Vec<f64> = match &got {
                Ok(met) => {
                    let (points, beside) = (met.points.iter(), met.took_in.iter());
                    points
                        .chain(beside.map(|(_, m)| m))
                        .map(|m| m.point.y)
                        .collect()
                }
                Err(why) => why.found.iter().map(|m| m.point.y).collect(),
            };
            if one {
                assert!(got.is_ok() && at.len() == 1, "{label}: {got:?}");
                assert!(at[0].abs() < 0.1 * half, "{label}: {at:?}");
            } else {
                assert_eq!(at.len(), 2, "{label}: {got:?}");
                let off = at.iter().map(|y| (y.abs() / half - 1.0).abs());
                assert!(
                    off.fold(0.0, f64::max) < 0.05,
                    "{label}: {at:?}, not ±{half:e}"
                );
                assert!(at[0] * at[1] < 0.0, "{label}: {at:?}");
            }
        }
    }
}

/// Two arcs of conics in `z = 0`, each carrier made at `T` from its own numbers. (A
/// frame read into a symbolic scalar names no rotation.)
fn made<T: StoresFoot>(pair: [Flat; 2]) -> Edges<T> {
    let f = T::from_f64;
    let on = |[x, y]: [f64; 2], way: f64, from: f64| {
        Frame::new(
            Point3::new(f(x), f(y), f(0.0)),
            Vec3::new(f(0.0), f(0.0), f(way)),
            Vec3::new(f(from.cos()), f(from.sin()), f(0.0)),
        )
    };
    let size = |x| Size::fixture(f(x));
    let frame = on([0.0; 2], 1.0, 0.0);
    Edges {
        record: Charted::record(SurfaceKey::default(), &Surface::Plane { frame }),
        spans: pair.map(|flat| match flat {
            Flat::Arc(c, r, from, sweep) => {
                let circle = geom::Circle::new(on(c, sweep.signum(), from), size(r));
                (Curve3::Circle(circle), (f(0.0), f(sweep.abs())))
            }
            Flat::Ellipse(c, (p, q), tilt, (t0, t1)) => {
                let ellipse = geom::Ellipse::new(on(c, 1.0, tilt), size(p), size(q));
                (Curve3::Ellipse(ellipse), (f(t0), f(t1)))
            }
            _ => unreachable!("a conic's arc"),
        }),
        vertices: pair.map(|flat| flat.ends().map(|[x, y]| Point3::new(f(x), f(y), f(0.0)))),
        whole: [false; 2],
    }
}

/// **Whether each of `crossings` is told**: a meeting, or what one took in, stands at
/// it, or the pair refuses. `crossings` are far from each other against `near`.
fn tells<T: StoresFoot>(
    pair: [Flat; 2],
    (vertices, band): (&[(SpanEnd, SpanEnd)], Band),
    (crossings, near): (&[[f64; 2]], f64),
) -> bool {
    let (near, f) = (T::from_f64(near), T::from_f64);
    match made::<T>(pair)
        .in_one_plane()
        .sharing(vertices, band)
        .meet(band)
    {
        Err(_) => true,
        Ok(met) => crossings.iter().all(|&[x, y]| {
            let at = Point3::new(f(x), f(y), f(0.0));
            let beside = met.took_in.iter().map(|(_, m)| m);
            met.points.iter().chain(beside).any(|m| {
                k_stats::prove(
                    MeetRead::PairGap,
                    geom_core::Margin::of((m.point - at).norm() - near),
                )
                .is_ok_and(|sign| sign == geom_core::Sign::Negative)
            })
        }),
    }
}

/// [`tells`] in both orders, at `f64` and `Interval`, and where `symbolic` at
/// `Sym<Interval>`, which is slow: those that do not.
fn untold(
    pair: [Flat; 2],
    vertices: &[(SpanEnd, SpanEnd)],
    crossings: (&[[f64; 2]], f64),
    (band, symbolic): (Band, bool),
) -> Vec<(&'static str, bool)> {
    let back: Vec<_> = vertices.iter().map(|&(a, b)| (b, a)).collect();
    let budget = geom_core::sym::SymBudget {
        max_terms: 512,
        max_degree: 16,
    };
    let mut quiet = Vec::new();
    for (pair, vertices, swapped) in [
        (pair, vertices, false),
        ([pair[1], pair[0]], &back[..], true),
    ] {
        let read = (vertices, band);
        let over = || tells::<Sym<Interval>>(pair, read, crossings);
        let told = [
            ("f64", tells::<f64>(pair, read, crossings)),
            ("Interval", tells::<Interval>(pair, read, crossings)),
            (
                "Sym<Interval>",
                !symbolic || geom_core::sym::with_session(budget, over).0,
            ),
        ];
        quiet.extend(told.iter().filter(|t| !t.1).map(|t| (t.0, swapped)));
    }
    quiet
}

/// Where `other` crosses the ellipse arc `long` beside its parameter `about`, one
/// place either way, by bisection: `other`'s level along `long`, one sign at `about`
/// and the other from some place within `reach` either side.
fn crossed_beside(long: Flat, other: Flat, about: f64, reach: f64) -> Option<[(f64, [f64; 2]); 2]> {
    let Flat::Ellipse(c, axes, tilt, _) = long else {
        unreachable!("an ellipse's arc is walked")
    };
    let at = |t: f64| Flat::Ellipse(c, axes, tilt, (t, t)).ends()[0];
    let level = |t: f64| {
        let [x, y] = at(t);
        let ([cx, cy], (p, q), tilt) = match other {
            Flat::Ellipse(c, axes, tilt, _) => (c, axes, tilt),
            Flat::Arc(c, r, ..) => (c, (r, r), 0.0),
            _ => unreachable!("a conic"),
        };
        let ((sin, cos), (x, y)) = (tilt.sin_cos(), (x - cx, y - cy));
        ((x * cos + y * sin) / p).hypot((y * cos - x * sin) / q) - 1.0
    };
    let inside = level(about) < 0.0;
    let beside = |way: f64| {
        let steps = (1..=400).map(|k| about + way * reach * f64::from(k) / 400.0);
        let (mut near, mut far) = (
            about,
            steps.into_iter().find(|&t| (level(t) < 0.0) != inside)?,
        );
        for _ in 0..60 {
            let middle = 0.5 * (near + far);
            if (level(middle) < 0.0) == inside {
                near = middle;
            } else {
                far = middle;
            }
        }
        Some((near, at(near)))
    };
    Some([beside(-1.0)?, beside(1.0)?])
}

/// **A touch near the start of a long arc that is none is two crossings, told where
/// they are.** The subdivision walks a whole turn from a cut of its own, so there it can
/// find the touch a turn from where the arc has it, and the places on either side with
/// it.
///
/// Two pairs, that were told to meet nowhere, and at their joint alone.
///
/// Red where the two places are not named on the touch's own turn.
#[test]
fn a_touch_near_a_long_arcs_start_is_told_as_its_two_crossings() {
    let zero = 1e-6;
    let band = Band::new(zero, 10.0 * zero).unwrap();
    let from = |[x, y]: [f64; 2], [cx, cy]: [f64; 2]| (y - cy).atan2(x - cx);
    let circle = [-1.524_483_849_761_312_7, -2.179_026_117_490_635];
    let start = from([-1.013_196_849_202_790_3, -1.935_840_198_350_813_3], circle);
    let apart = [
        Flat::Ellipse(
            [-1.355_055_754_838_255_1, -1.639_561_929_947_141_6],
            (0.776_705_729_254_025_9, 0.233_011_718_776_207_77),
            2.019_148_490_629_503_6,
            (-2.552_974_782_434_695_6, 3.508_041_316_417_717_3),
        ),
        Flat::Arc(
            circle,
            0.566_174_697_604_909_2,
            start,
            -0.672_521_732_986_957_3,
        ),
    ];
    let joined = [
        Flat::Ellipse(
            [-0.855_269_446_807_694_2, 0.336_727_387_727_040_9],
            (0.364_760_982_866_465_63, 0.218_856_589_719_879_37),
            0.788_378_494_908_020_6,
            (-2.234_659_704_184_931, 3.877_321_371_824_49),
        ),
        Flat::Ellipse(
            [-0.900_905_602_711_824_2, 0.283_981_448_845_942_3],
            (0.206_799_388_234_005_3, 0.310_199_082_351_007_96),
            2.217_368_903_741_046,
            (2.527_516_692_615_441_3, 2.996_769_330_687_522),
        ),
    ];
    let corner = [(SpanEnd::Stop, SpanEnd::Start)];
    // Each with its touch's angle, how far to look for the crossings, and how near one
    // is told.
    for (pair, vertices, (about, reach), near) in [
        (apart, &[][..], (-2.52, 0.02), 1e-3),
        (joined, &corner[..], (-2.285, 0.3), 2e-2),
    ] {
        let two = crossed_beside(pair[0], pair[1], about, reach).unwrap();
        let quiet = untold(pair, vertices, (&two.map(|c| c.1), near), (band, true));
        assert!(quiet.is_empty(), "{quiet:?}: {pair:?}");
    }
}

/// **[`a_touch_near_a_long_arcs_start_is_told_as_its_two_crossings`], drawn**: an
/// ellipse's arc of 5.9 rad and more, that passes a flatter ellipse's or circle's within
/// the zero, just past its start. Where the flatter is within the zero of its tangent at
/// the crossings the two are one touch, told between them, and else each is told. The
/// crossings are found by bisection.
///
/// Red where the places either side are not named on the touch's own turn: 26 of 278.
#[test]
fn a_drawn_touch_near_a_long_arcs_start_is_told_where_it_is() {
    let zero = 1e-6;
    let band = Band::new(zero, 10.0 * zero).unwrap();
    let mut rng = test_utils::fuzz::pinned_sweep("a touch near a long arc's start", 0x10_651);
    let (mut judged, mut answered, mut wrong) = (0, 0, Vec::new());
    for case in 0..test_utils::fuzz::scaled(300) {
        let (p, q) = (rng.log_uniform(0.2, 1.0), rng.log_uniform(0.2, 1.0));
        let (t0, sweep) = (rng.range(-PI, PI), rng.range(5.9, 6.27));
        // The walked arc's bend at the touch, just past its start, and the flatter
        // one's there.
        let t = t0 + rng.range(0.0, 0.15);
        let speed = (p * t.sin()).hypot(q * t.cos());
        let bend = p * q / speed.powi(3);
        // How far the first passes the flatter, and that one's rise off its tangent at
        // the crossings, in zeros: under one the two are one touch, over it none.
        let (deep, rise) = (rng.range(0.03, 0.25), rng.log_uniform(0.3, 20.0));
        if (rise - 1.0).abs() < 0.1 {
            continue;
        }
        let share = deep / (deep + rise);
        let deep = deep * zero;
        let flat = bend * (1.0 - share);
        // Its first axis ends at the touch, along the normal there.
        let long = Flat::Ellipse([0.0, 0.0], (p, q), 0.0, (t0, t0 + sweep));
        let out = [q * t.cos() / speed, p * t.sin() / speed];
        let axis = if case % 2 == 0 {
            1.0 / flat
        } else {
            rng.log_uniform(0.2, 2.0)
        };
        let on = [p * t.cos(), q * t.sin()];
        let c = [
            on[0] - (axis + deep) * out[0],
            on[1] - (axis + deep) * out[1],
        ];
        let (tilt, other) = (out[1].atan2(out[0]), (axis / flat).sqrt());
        let half = (2.0 * deep / (bend * share)).sqrt();
        // Out to where the two stand 60 zeros apart, clear of the band.
        let wide = (120.0 * zero / (bend * share)).sqrt() / other;
        let short = if case % 2 == 0 {
            Flat::Arc(c, axis, tilt - wide, 2.0 * wide)
        } else {
            Flat::Ellipse(c, (axis, other), tilt, (-wide, wide))
        };
        let Some(two) = crossed_beside(long, short, t, 3.0 * half / speed) else {
            continue;
        };
        // Those that the arc holds, by its start or a turn on by its end; one at an end
        // is not asked for.
        let least = 0.05 * half / speed;
        let (before, after) = (t0 + sweep - TAU, t0);
        let at_an_end = |at: f64| (at - before).abs().min((at - after).abs()) < least;
        if two.iter().any(|c| at_an_end(c.0)) {
            continue;
        }
        let held = two.iter().filter(|c| c.0 < before || c.0 > after);
        let crossings: Vec<_> = held.map(|c| c.1).collect();
        if crossings.is_empty() {
            continue;
        }
        judged += 1;
        let near = if rise < 1.0 { 1.3 * half } else { 0.3 * half };
        let plain = made::<f64>([long, short]);
        answered += usize::from(plain.in_one_plane().meet(band).is_ok());
        let lanes = untold([long, short], &[], (&crossings, near), (band, false));
        if !lanes.is_empty() {
            wrong.push((case, lanes, long, short));
        }
    }
    assert!(answered * 5 > judged, "{answered} of {judged} answered");
    assert!(
        wrong.is_empty(),
        "{} of {judged}: {:?}",
        wrong.len(),
        wrong.first()
    );
}

/// **A line folded back along the line before it is not their joint alone**,
/// where its far end is within the zero of that line: its stretch takes that end
/// in. One that turns off, and is past the band at its end, is.
#[test]
fn a_line_folded_back_along_its_neighbour_is_not_the_joint_alone() {
    let joint = [(SpanEnd::Stop, SpanEnd::Start)];
    for long in [1e-3, 1e-2, 0.1, 0.5, 2.0] {
        for (off, sound) in [
            (0.0, false),
            (0.2, false),
            (-0.5, false),
            (0.9, false),
            (1e3, true),
        ] {
            // A turn over the whole leg's length, or the neighbour's where that
            // is the shorter.
            let legs = [
                Flat::Line([-1.0, 0.0], [0.0, 0.0]),
                Flat::Line([0.0, 0.0], [-long, off * Z * long.max(1.0)]),
            ];
            let label = format!("{long} m back, {off}ε off");
            assert_eq!(excused(&label, legs, &joint), sound, "{label}");
        }
    }
}

/// **An arc and one circle's arc back over it are not their two vertices alone**
/// where they have no width between them: the host an ellipse's arc or a
/// circle's, the way back through a middle within the zero of the host's, both
/// vertices shared.
#[test]
fn an_arc_back_over_another_with_no_width_is_not_its_vertices_alone() {
    let both = [
        (SpanEnd::Stop, SpanEnd::Start),
        (SpanEnd::Start, SpanEnd::Stop),
    ];
    for q in [0.7, 0.995, 1.0, 1.005, 1.05] {
        for (long, off) in [(9.5, 0.2), (9.5, -0.6), (30.0, 0.2), (300.0, 0.4)] {
            let (from, sweep) = (0.4, long * Z.sqrt());
            let host = if q == 1.0 {
                Flat::Arc([0.0, 0.0], 1.0, from, sweep)
            } else {
                Flat::Ellipse([0.0, 0.0], (1.0, q), 0.0, (from, from + sweep))
            };
            let (carrier, (t0, t1)) = host.placed(&Place::Flat.frame());
            let on = |w: f64| carrier.eval(t0 + (t1 - t0) * w);
            let (a, b, m) = (on(0.0), on(1.0), on(0.5));
            // The circle through the two and the middle, `off` further out.
            let k = 1.0 + off * Z / m.x.hypot(m.y);
            let (m, a) = ([m.x * k - b.x, m.y * k - b.y], [a.x - b.x, a.y - b.y]);
            let twice = 2.0 * (m[0] * a[1] - m[1] * a[0]);
            let (mm, aa) = (m[0].powi(2) + m[1].powi(2), a[0].powi(2) + a[1].powi(2));
            let c = [
                (mm * a[1] - aa * m[1]) / twice,
                (m[0] * aa - a[0] * mm) / twice,
            ];
            let (start, stop) = ((-c[1]).atan2(-c[0]), (a[1] - c[1]).atan2(a[0] - c[0]));
            let turn = (stop - start + PI).rem_euclid(TAU) - PI;
            let back = Flat::Arc([b.x + c[0], b.y + c[1]], c[0].hypot(c[1]), start, turn);
            let label = format!("{host:?} and {back:?}");
            assert!(!excused(&label, [host, back], &both), "{label}");
        }
    }
}

/// The ends that two spans share.
type Shared<'a> = &'a [(SpanEnd, SpanEnd)];

/// Every reading of `pair` in a sketch and on a record, in both orders and at `f64`
/// and `Interval`: whether the carriers alone say that it meets at `vertices` and
/// nowhere else, and whether the reader does.
fn read_twice(pair: [Flat; 2], vertices: Shared<'_>) -> Vec<(String, bool, bool)> {
    fn both<T: StoresFoot>(
        pair: &InOnePlane<'_, T>,
        vertices: &[(SpanEnd, SpanEnd)],
    ) -> (bool, bool) {
        let alone = pair.meet_by_carriers(band());
        let met = pair.meet(band());
        if let Ok(alone) = &alone {
            assert_eq!(
                format!("{alone:?}"),
                format!("{:?}", met.as_ref().unwrap()),
                "an answer of the carriers' is the reader's"
            );
        }
        (
            only_vertices(&alone, vertices),
            only_vertices(&met, vertices),
        )
    }
    let mut out = Vec::new();
    for swapped in [false, true] {
        let [mut a, mut b] = pair;
        let mut vertices = vertices.to_vec();
        if swapped {
            core::mem::swap(&mut a, &mut b);
            vertices = vertices.iter().map(|&(x, y)| (y, x)).collect();
        }
        let mut say = |what: String, (alone, met)| out.push((what, alone, met));
        for place in [Place::Flat, Place::Tilted] {
            let (point, over) = (edges(place, [a, b]), boxed(place, [a, b]));
            let point = point.in_one_plane().sharing(&vertices, band());
            say(format!("f64 {place:?} {swapped}"), both(&point, &vertices));
            let over = over.in_one_plane().sharing(&vertices, band());
            say(
                format!("Interval {place:?} {swapped}"),
                both(&over, &vertices),
            );
        }
        let sketch = InOnePlane::in_sketch(a.sketched::<f64>().unwrap(), b.sketched().unwrap());
        say(
            format!("f64 sketch {swapped}"),
            both(&sketch.sharing(&vertices, band()), &vertices),
        );
    }
    out
}

/// **Two spans whose carriers are in the band of each other where neither span is
/// have no meeting**, and two legs whose carriers are, one on each side of a line
/// through their corner, only their corner's: read again from the spans. Red by the
/// carriers alone.
#[test]
fn spans_that_part_are_read_though_their_carriers_are_in_the_band() {
    let gap = |k: f64| k * IN_GAP;
    let corner = [(SpanEnd::Stop, SpanEnd::Start)];
    let near = |d: f64| Flat::Arc([-d, 0.0], 1.0 + d, 0.0, 0.9);
    let cases: [(&str, [Flat; 2], Shared<'_>); 4] = [
        // An end in the gap both across the other's carrier and along it past its end,
        // so past the band of that end by the two together.
        (
            "two lines",
            [
                Flat::Line([0.0, 0.0], [1.0, 0.0]),
                Flat::Line([1.0 + 9.0 * Z, gap(1.0)], [2.0, 0.5]),
            ],
            &[],
        ),
        (
            "a line past an arc's end",
            [
                Flat::Arc([0.0, 0.0], 1.0, -1.0, 1.0),
                Flat::Line([1.0 + gap(1.0), 9.0 * Z], [1.5, 1.0]),
            ],
            &[],
        ),
        (
            "two arcs of nearly one circle, one on from the other",
            [Flat::Arc([0.0, 0.0], 1.0, -1.0, 1.0), near(gap(1.0))],
            &corner,
        ),
        (
            "the same the other way out",
            [Flat::Arc([0.0, 0.0], 1.0, -1.0, 1.0), near(-gap(0.7))],
            &corner,
        ),
    ];
    for (label, pair, vertices) in cases {
        for (lane, alone, met) in read_twice(pair, vertices) {
            assert!(!alone, "{label}, {lane}: the carriers alone answer it");
            assert!(met, "{label}, {lane}: refused");
        }
    }
}

/// **A leg that stays in the band of the one before it, or comes back to it, is
/// refused as before**: a sliver folded back in the gap, two arcs of nearly one
/// circle folded back over each other, and a leg nearly round to where it began.
#[test]
fn legs_that_do_not_part_are_not_read_apart() {
    let corner = [(SpanEnd::Stop, SpanEnd::Start)];
    let host = Flat::Arc([0.0, 0.0], 1.0, -1.0, 1.0);
    let d = 0.8 * IN_GAP;
    for (label, pair) in [
        (
            "a sliver",
            [
                Flat::Line([-1.0, 0.0], [0.0, 0.0]),
                Flat::Line([0.0, 0.0], [-0.7, IN_GAP]),
            ],
        ),
        (
            "nearly one circle, back",
            [host, Flat::Arc([-d, 0.0], 1.0 + d, 0.0, -0.6)],
        ),
        (
            "round to its host's start",
            [host, Flat::Arc([-d, 0.0], 1.0 + d, 0.0, TAU - 1.0 - IN_GAP)],
        ),
    ] {
        for (lane, _, met) in read_twice(pair, &corner) {
            assert!(!met, "{label}, {lane}: read as its corner alone");
        }
    }
}

/// **What the spans answer after the carriers refuse parts for good**: of corners
/// drawn on circles and lines that nearly run together, on from each other or folded
/// back, each leg that has left the band of the other never comes back into it, and
/// neither is in it at its far end. Judged by points along each leg, closer together
/// toward the corner. And what the carriers answer is answered the same.
#[test]
fn what_the_spans_answer_parts_for_good() {
    let corner = [(SpanEnd::Stop, SpanEnd::Start)];
    let mut rng = fuzz::start("in_one_plane_rows::spans after carriers");
    // How far `[x, y]` from the corner stands off a leg from there.
    let off = |[x, y]: [f64; 2], leg: Flat| {
        let to = |[a, b]: [f64; 2]| (x - a).hypot(y - b);
        match leg {
            Flat::Line(a, b) => {
                let (u, v) = (b[0] - a[0], b[1] - a[1]);
                let t = ((x - a[0]) * u + (y - a[1]) * v) / (u * u + v * v);
                let t = t.clamp(0.0, 1.0);
                to([a[0] + t * u, a[1] + t * v])
            }
            Flat::Arc(c, r, from, sweep) => {
                let (dx, dy) = (x - c[0], y - c[1]);
                let along = ((dy.atan2(dx) - from) * sweep.signum()).rem_euclid(TAU);
                let ends = leg.ends().map(to);
                let least = ends[0].min(ends[1]);
                if along <= sweep.abs() {
                    least.min((dx.hypot(dy) - r).abs())
                } else {
                    least
                }
            }
            _ => unreachable!("a line or an arc is drawn"),
        }
    };
    // `leg`'s point a share `s` of the way from its `from` end.
    let at = |leg: Flat, from: SpanEnd, s: f64| {
        let s = if from == SpanEnd::Start { s } else { 1.0 - s };
        match leg {
            Flat::Line(a, b) => [a[0] + s * (b[0] - a[0]), a[1] + s * (b[1] - a[1])],
            Flat::Arc(c, r, from, sweep) => Flat::on_circle(c, r, from + s * sweep),
            _ => unreachable!("a line or an arc is drawn"),
        }
    };
    let (mut won, mut left) = (0, 0);
    for _ in 0..fuzz::scaled(400) {
        let r = rng.log_uniform(0.1, 3.0);
        let host = Flat::Arc([0.0, 0.0], r, -1.0, 1.0);
        let d = rng.log_uniform(0.1, 30.0) * Z * if rng.unit() < 0.5 { -1.0 } else { 1.0 };
        let turned = rng.log_uniform(0.1, 1e3) * Z * if rng.unit() < 0.5 { -1.0 } else { 1.0 };
        let on = if rng.unit() < 0.5 { 1.0 } else { -1.0 };
        let leg = if rng.unit() < 0.8 {
            // From (r, 0), nearly about the host's centre.
            let q = r + d;
            let c = [r - q * turned.cos(), -q * turned.sin()];
            Flat::Arc(c, q, turned, on * rng.log_uniform(1e-2, TAU - 1.1))
        } else {
            let long = rng.log_uniform(1e-3, 1.0);
            Flat::Line([r, 0.0], [r + long * turned, on * long])
        };
        for (lane, alone, met) in read_twice([host, leg], &corner) {
            if alone || !met {
                left += usize::from(!met);
                continue;
            }
            won += 1;
            for (one, from, other) in [(host, SpanEnd::Stop, leg), (leg, SpanEnd::Start, host)] {
                let gaps =
                    (0..=2_000).map(|k| off(at(one, from, (f64::from(k) / 2e3).powi(4)), other));
                let past: Vec<_> = gaps.skip_while(|&gap| gap <= 10.0 * Z).collect();
                let least = past.iter().copied().fold(f64::INFINITY, f64::min);
                assert!(
                    least > 9.99 * Z && least.is_finite(),
                    "{lane}: read apart, and comes to {least:e}: {host:?}, {leg:?}\n{}",
                    fuzz::replay()
                );
            }
        }
    }
    assert!(won > fuzz::scaled(100), "{won} answered, {left} refused");
    assert!(left > fuzz::scaled(100), "{left} refused, {won} answered");
}

/// **Two legs that start past each other at their corner are parted by no line
/// there**, where they cross farther than the escalation from it: a leg whose own end
/// stands 0.9 of a zero over the vertex, and comes down through the leg before it 90
/// zeros on. Where it starts as far under it, or on it, the two never cross.
///
/// Red where the line is read as though both ran from one point, and at the last,
/// which crosses 10.2 zeros along the first leg, where each is let run past the other
/// within twice the escalation.
#[test]
fn legs_that_start_past_each_other_are_not_parted_by_a_line() {
    let corner = [(SpanEnd::Stop, SpanEnd::Start)];
    let turn = 1e-2_f64;
    let vertex = Point3::origin();
    for ([along, over], turn, parted) in [
        ([0.0, 0.9 * Z], turn, false),
        ([0.0, 0.0], turn, true),
        ([0.0, -0.9 * Z], turn, true),
        ([-0.43 * Z, 0.9 * Z], 0.0925, false),
    ] {
        let drawn = [
            Flat::Line([-1.0, 0.0], [0.0, 0.0]),
            Flat::Line([along, over], [along - 1.0, over - turn]),
        ];
        let placed = drawn.map(|flat| flat.placed(&Place::Flat.frame()));
        let [a, b] = [0, 1].map(|k| Span::new(&placed[k].0, placed[k].1));
        let (a, b) = (
            a.joined(SpanEnd::Stop, vertex, band()),
            b.joined(SpanEnd::Start, vertex, band()),
        );
        let up = Some(Vec3::unit_z());
        let got = super::beside::parted_past_ends(&a, &b, &corner, up, PARTED_VISITS, band());
        assert_eq!(got, parted, "{over:e} over the vertex");
    }
}

/// **How far two edges' own ends stand past each other is known to two zeros, over a box
/// of any width**: each is within the zero of the vertex by its certificate. So the census
/// parts two legs on boxes a hundred and a million zeros wide at a corner of 40°, 90° or
/// 180°. At 15° it does not: two that start two zeros past each other cross there 15 zeros
/// along. The plane's reader parts the same, and none of them where nothing is said of the
/// ends, which are then read from the two carriers.
///
/// Red where either reads the named ends from the two carriers alone, and where a corner
/// of ends that no one has vouched for is taken as certified.
#[test]
fn two_wide_boxed_legs_are_parted_at_their_corner() {
    let corner = [(SpanEnd::Stop, SpanEnd::Start)];
    let vertex = Point3::new(0.0, 0.0, 0.0).map(Interval::from_f64);
    for wide in [1e2 * Z, 1e6 * Z] {
        for (degrees, parted) in [(180.0, true), (90.0, true), (40.0, true), (15.0, false)] {
            let boxed = |x: f64| Interval::from_bounds(x - wide, x + wide);
            let leg = |from: [f64; 2], way: f64| {
                let along = Vec3::new(way.cos(), way.sin(), 0.0).map(Interval::from_f64);
                let dir = UnitVec3::along(along);
                let origin = Point3::new(boxed(from[0]), boxed(from[1]), Interval::from_f64(0.0));
                Curve3::Line(geom::Line { origin, dir })
            };
            let carriers = [
                leg([-1.0, 0.0], 0.0),
                leg([0.0, 0.0], PI - f64::to_radians(degrees)),
            ];
            let span = (Interval::from_f64(0.0), Interval::from_f64(1.0));
            let [a, b] = [0, 1].map(|k| Span::new(&carriers[k], span));
            for (own, parted) in [(OwnEnd::Within(1), parted), (OwnEnd::AsRead, false)] {
                let (a, b) = (
                    a.named(SpanEnd::Stop, vertex, own),
                    b.named(SpanEnd::Start, vertex, own),
                );
                let up = Some(Vec3::unit_z());
                let label = format!("{degrees} degrees, on boxes {wide:e} each side, {own:?}");
                let plane =
                    super::beside::parted_past_ends(&a, &b, &corner, up, PARTED_VISITS, band());
                assert_eq!(plane, parted, "{label}");
                // The census's door is asked of no end that nothing is said of.
                if own != OwnEnd::AsRead {
                    let census = super::apart_past_ends(&a, &b, &corner, up, band());
                    assert_eq!(census, parted, "{label}, the census");
                }
            }
        }
    }
}

/// **The line that parts two legs stands still while they turn**: two at 40° to each other,
/// each known to a tenth of a radian, run on from one unit at every member, in either
/// order.
///
/// Red where the unit is read from the two legs over the box: it then turns by what both
/// do, over how far apart they leave.
#[test]
fn two_legs_that_turn_over_a_box_are_parted_by_one_line() {
    let corner = [(SpanEnd::Stop, SpanEnd::Start)];
    let back = [(SpanEnd::Start, SpanEnd::Stop)];
    let k = Interval::from_f64;
    let vertex = Point3::new(0.0, 0.0, 0.0).map(k);
    let out = |way: f64| {
        let way = Interval::from_bounds(way - 0.1, way + 0.1);
        Vec3::new(way.cos(), way.sin(), k(0.0))
    };
    let (into, away) = (out(PI), out(PI - f64::to_radians(40.0)));
    let leg = |origin: Point3<Interval>, d: Vec3<Interval>| {
        let dir = UnitVec3::along(d);
        Curve3::Line(geom::Line { origin, dir })
    };
    let carriers = [leg(vertex + into, -into), leg(vertex, away)];
    let [a, b] = [0, 1].map(|n| Span::new(&carriers[n], (k(0.0), k(1.0))));
    let (a, b) = (
        a.joined(SpanEnd::Stop, vertex, band()),
        b.joined(SpanEnd::Start, vertex, band()),
    );
    let up = Some(Vec3::unit_z());
    assert!(super::apart_past_ends(&a, &b, &corner, up, band()));
    assert!(super::apart_past_ends(&b, &a, &back, up, band()));
}

/// **A leg's far end is read where its holder has it**: a leg that turns away by 20°,
/// whose carrier ends 10.3 zeros off the corner, past the escalation, and whose stored end
/// is 9.5 zeros off it. The next span starts at that end.
///
/// Red where the stored ends are not read first: the line and the nets are the carriers'
/// alone.
#[test]
fn a_far_end_is_read_where_it_is_stored() {
    let corner = [(SpanEnd::Stop, SpanEnd::Start)];
    let (sin, cos) = (PI / 9.0).sin_cos();
    let along = |far: f64| [far * cos, far * sin];
    let drawn = [
        Flat::Line([-1.0, 0.0], [0.0, 0.0]),
        Flat::Line([0.0, 0.0], along(10.3 * Z)),
    ];
    let placed = drawn.map(|flat| flat.placed(&Place::Flat.frame()));
    for (far, parted) in [(10.3 * Z, true), (9.5 * Z, false)] {
        let [a, b] = [0, 1].map(|k| Span::new(&placed[k].0, placed[k].1));
        let [x, y] = along(far);
        let b = b.joined(SpanEnd::Stop, Point3::new(x, y, 0.0), band());
        let normal = Some(Vec3::unit_z());
        let got = super::beside::parted_past_ends(&a, &b, &corner, normal, PARTED_VISITS, band());
        assert_eq!(got, parted, "stored {far:e} off");
    }
}

/// **Two arcs side by side just past the escalation are read apart within what a
/// refusal may cost** ([`PARTED_VISITS`]): 10.2 zeros at their nearest, over some
/// 800,000 zeros of length, where their circles cross off both.
///
/// Red where it may cost half as much.
#[test]
fn two_arcs_just_past_the_escalation_are_read_apart_within_the_cap() {
    let off = 10.2 * Z / 1.0_f64.cos();
    let pair = [[0.0, 0.0], [off, 0.0]].map(|centre| Flat::Arc(centre, 4e5 * Z, -1.0, 2.0));
    let placed = pair.map(|flat| flat.placed(&Place::Flat.frame()));
    let [a, b] = [0, 1].map(|k| Span::new(&placed[k].0, placed[k].1));
    let up = Some(Vec3::unit_z());
    for (a, b) in [(&a, &b), (&b, &a)] {
        let read = |visits| super::beside::parted_past_ends(a, b, &[], up, visits, band());
        assert!(read(PARTED_VISITS));
        // So the row says whether the cap has slack.
        assert!(!read(PARTED_VISITS / 2));
    }
}

/// **What is left of a leg past the part that a line parts is read against the other's
/// near part too**: a leg that goes out and round, and comes down through the middle of
/// the line before it, whose whole is its near part. And with both ends shared, each
/// half beside one is read against the half beside the other: an ellipse's half and a
/// circle's, which cross between their ends in the first's one half and the second's
/// other.
///
/// Red, each, where that one reading is left out.
#[test]
fn a_far_part_is_read_against_the_near_part_of_the_other_leg() {
    let corner = [(SpanEnd::Stop, SpanEnd::Start)];
    let ring = Flat::Arc([-0.25, 0.0], 0.25, 0.0, PI + 0.3);
    let line = Flat::Line([-1.0, 0.0], [0.0, 0.0]);
    // Where the two cross in the first quarter, on each.
    let (r, (p, q)) = (0.7_f64, (1.0_f64, 0.5_f64));
    let t = ((r * r - q * q) / (p * p - q * q)).sqrt().acos();
    let u = (q * t.sin()).atan2(p * t.cos());
    let oval = Flat::Ellipse([0.0, 0.0], (p, q), 0.0, (t, t + PI));
    let round = Flat::Arc([0.0, 0.0], r, u, PI);
    let both = [
        (SpanEnd::Start, SpanEnd::Start),
        (SpanEnd::Stop, SpanEnd::Stop),
    ];
    let turned = |ends: &[(SpanEnd, SpanEnd)]| ends.iter().map(|&(x, y)| (y, x)).collect();
    for (label, [a, b], ends) in [
        ("a ring back through its line", [line, ring], &corner[..]),
        ("two halves", [oval, round], &both[..]),
    ] {
        let swapped: Vec<_> = turned(ends);
        for (pair, ends) in [([a, b], ends), ([b, a], &swapped[..])] {
            let placed = pair.map(|flat| flat.placed(&Place::Flat.frame()));
            let [a, b] = [0, 1].map(|k| Span::new(&placed[k].0, placed[k].1));
            let up = Some(Vec3::unit_z());
            let got = super::beside::parted_past_ends(&a, &b, ends, up, PARTED_VISITS, band());
            assert!(!got, "{label}: read as their shared ends alone");
        }
    }
}

/// The unit circle's arc of a radian up to its lowest longitude, its radius known to a
/// hundredth, its last vertex `off` zeros outside it at every member; and a line of 2 m
/// from that vertex, back into the circle at `turn` from the arc.
fn an_arc_and_a_line_back(off: f64, turn: f64) -> [SketchSpan<Interval>; 2] {
    let i = Interval::from_f64;
    let radius = Interval::from_bounds(0.99, 1.01);
    let v = Point2::new(radius + i(off * band().zero()), i(0.0));
    let arc = Arc2 {
        centre: Point2::new(i(0.0), i(0.0)),
        radius,
        sweep: i(1.0),
    };
    let a = Point2::new(
        radius * i(1.0_f64.cos()),
        i(0.0) - radius * i(1.0_f64.sin()),
    );
    let d = [-turn.sin(), -turn.cos()];
    let end = Point2::new(v.x + i(2.0 * d[0]), v.y + i(2.0 * d[1]));
    [
        SketchSpan::arc(a, v, arc).unwrap(),
        boxed_line(v, d, i(2.0), end).landing_within([0, 0]),
    ]
}

/// **A corner over a box is its vertex alone by what the caller says of its ends, and
/// what it says is its own to hold** ([`SketchSpan::landing_within`]). The arc's end is
/// said to be two zeros from the vertex. Where it is, the corner is excused; told
/// nothing, the reader leaves it open.
///
/// **Where it is fifty, that is a false clear**: at the middle of the box the line
/// crosses the arc past the escalation of the vertex, and nothing is named. Said as it
/// is, nothing is excused. So the figure bears weight, and no reading stands behind it.
#[test]
fn a_boxed_corner_is_excused_by_what_is_said_of_its_ends() {
    let alone = |[arc, line]: [SketchSpan<Interval>; 2]| {
        let joint = [(SpanEnd::Stop, SpanEnd::Start)];
        let pair = InOnePlane::in_sketch(arc, line);
        only_vertices(&pair.sharing(&joint, band()).meet(band()), &joint)
    };
    for turn in [1.0, 1.5] {
        let said = |off, zeros| {
            let [arc, line] = an_arc_and_a_line_back(off, turn);
            alone([arc.landing_within(zeros), line])
        };
        assert!(!alone(an_arc_and_a_line_back(0.0, turn)), "{turn}: unsaid");
        assert!(said(0.0, [1, 2]), "{turn}: on its arc, and said so");
        assert!(
            said(50.0, [1, 2]),
            "{turn}: premise, the false figure is taken"
        );
        assert!(!said(50.0, [0, 50]), "{turn}: off its arc, and said so");
        // The line's crossing at the middle of the box, `h` below the vertex.
        let off = 50.0 * band().zero();
        let h = off / turn.tan();
        assert!(
            h.hypot(off) > band().escalate(),
            "premise: past the escalation"
        );
    }
}

/// **Both of a line's roots at a smooth joint are the joint, and only where both are
/// there**: a line on from an arc of a circle or an ellipse, in the sizes that a sketch
/// has and known to a hundredth, and arcs of some tens of zeros, which the line cuts
/// again past the escalation of the joint. The turn's cosine and sine are doubles, so
/// over a box the roots come out a rounding's square root apart, some 1e-8 m, and the band
/// is one that holds that.
///
/// Read by the carriers alone: red where the two are not read as the joint, and where they
/// are taken for it wherever they stand.
#[test]
fn a_boxed_smooth_joint_is_one_place_and_a_second_crossing_is_not() {
    let joint = [(SpanEnd::Stop, SpanEnd::Start)];
    let band = Band::new(1e-8, 1e-7).unwrap();
    let zero = band.zero();
    let budget = geom_core::SymBudget {
        max_terms: 4096,
        max_degree: 128,
    };
    let alone = |ratio: f64, (size, wide): (f64, f64), turn: f64, d: [f64; 2], long: f64| {
        geom_core::sym::with_session_rules(budget, geom_core::SymRules::shipped(), || {
            let k = Sym::<Interval>::from_f64;
            let u = if wide == 0.0 {
                k(size)
            } else {
                let (lo, hi) = (size - wide, size + wide);
                let over = Interval::from_bounds(lo, hi);
                Sym::param_over(geom_core::ParamSymbol::new(1), over, lo, hi)
            };
            let v = u * k(ratio);
            // The arc ends at the origin, its centre above, on its way along the first axis.
            let (sin, cos) = (k(turn.sin()), k(turn.cos()));
            let about = |x, y| Point2::new(x * cos - y * sin, x * sin + y * cos);
            let (centre, o) = (about(k(0.0), v), about(k(0.0), k(0.0)));
            let (a, sweep) = (about(-u, v), k(core::f64::consts::FRAC_PI_2));
            let host = if ratio == 1.0 {
                let arc = Arc2 {
                    centre,
                    radius: u,
                    sweep,
                };
                let west = UnitVec2::chord(a - centre).0;
                SketchSpan::arc_seamed(a, o, arc, west)
            } else {
                let arc = Ellipse2 {
                    centre,
                    principal: UnitVec2::of_angle(k(turn)),
                    semi_u: u,
                    semi_v: v,
                    sweep,
                };
                SketchSpan::ellipse(a, o, arc)
            };
            let way = UnitVec2::chord(about(k(d[0]), k(d[1])) - o).0;
            let end = about(k(long * d[0]), k(long * d[1]));
            let line = SketchLine::along(o, way, k(long));
            let line = SketchSpan::line(&line, end).landing_within([0, 0]);
            let host = host.unwrap().landing_within([1, 2]);
            let pair = InOnePlane::in_sketch(host, line).sharing(&joint, band);
            only_vertices(&pair.meet_by_carriers(band), &joint)
        })
        .0
    };
    for ratio in [1.0, 0.5] {
        let turned = [(0.01, 0.4), (0.1, 0.4)];
        // Turned over a box, an ellipse's is left open by the carriers and answered by the
        // spans.
        let turned = if ratio == 1.0 { &turned[..] } else { &[] };
        for &(wide, turn) in [(0.0, 0.0), (0.1, 0.0), (0.0, 0.4)].iter().chain(turned) {
            let smooth = alone(ratio, (1.0, wide), turn, [1.0, 0.0], 2.0);
            assert!(smooth, "{ratio}, ±{wide}, turned {turn}: smooth");
        }
        // Back into the arc, which it crosses 0.8 of its first size along.
        let long = 1.0_f64.hypot(0.5 * ratio);
        let back = [-1.0 / long, 0.5 * ratio / long];
        for size in [30.0, 100.0] {
            assert!(
                !alone(ratio, (size * zero, 0.0), 0.0, back, 1.0),
                "{ratio}: crosses again, of {size} zeros"
            );
        }
    }
}

/// **Over a box, a corner of an ellipse arc is answered by its spans, and any other by
/// its carriers**, and the two say one thing: two arcs over the chord from
/// `(1, 0)` to `(-1, 0)`, one above and one below it, and the one above beside the chord.
///
/// Red where the spans are asked first at a point, or of a line and a circle, and where
/// they are asked of an ellipse's corner only once the carriers refuse.
#[test]
fn a_boxed_corner_of_an_ellipse_arc_is_answered_by_its_spans() {
    fn answered<T: StoresFoot>([up, down]: [f64; 2]) -> [(Meetings<T>, bool); 2] {
        let k = T::from_f64;
        let (right, left) = (Point2::new(k(1.0), k(0.0)), Point2::new(k(-1.0), k(0.0)));
        // A half turn about the chord's middle, `high` of it, on round it.
        let half = |a, b, high: f64| {
            let centre = Point2::new(k(0.0), k(0.0));
            let span = if high == 1.0 {
                let (radius, sweep) = (k(1.0), k(PI));
                SketchSpan::arc(
                    a,
                    b,
                    Arc2 {
                        centre,
                        radius,
                        sweep,
                    },
                )
            } else {
                let ellipse = Ellipse2 {
                    centre,
                    principal: UnitVec2::exact_x(),
                    semi_u: k(1.0),
                    semi_v: k(high),
                    sweep: k(PI),
                };
                SketchSpan::ellipse(a, b, ellipse)
            };
            span.unwrap().landing_within([1, 2])
        };
        let chord = SketchSpan::line(&SketchLine::along(left, UnitVec2::exact_x(), k(2.0)), right);
        let ends = [
            (SpanEnd::Stop, SpanEnd::Start),
            (SpanEnd::Start, SpanEnd::Stop),
        ];
        let of_spans = |p| {
            super::beside::BesideRead::ALL
                .iter()
                .any(|row| row.erased() == p)
        };
        [half(left, right, down), chord.landing_within([0, 0])].map(|other| {
            let pair = InOnePlane::in_sketch(half(right, left, up), other).sharing(&ends, band());
            let met = pair.meet(band());
            let (_, record) = k_stats::detached(|| pair.meet_by_route(band()));
            let by_carriers = pair.meet_by_carriers(band()).unwrap();
            let met = met.unwrap();
            assert_eq!(format!("{met:?}"), format!("{by_carriers:?}"));
            let by_spans = (record.recorded().verdicts.iter()).any(|v| of_spans(v.predicate));
            (met, by_spans)
        })
    }
    for heights in [[0.6, 0.8], [0.6, 1.0], [1.0, 0.6], [1.0, 1.0], [0.6, 0.6]] {
        // Two halves of one curve are the carriers' to say.
        let an_ellipse = [heights[0] != heights[1], heights[0] != 1.0];
        let at_a_point = answered::<f64>(heights).map(|(_, by_spans)| by_spans);
        let over = answered::<Interval>(heights).map(|(_, by_spans)| by_spans);
        assert_eq!(at_a_point, [false, false], "{heights:?} at a point");
        assert_eq!(over, an_ellipse, "{heights:?} over a box");
    }
}
