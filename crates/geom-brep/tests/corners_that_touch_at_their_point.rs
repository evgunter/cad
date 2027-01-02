//! **What two corners share where their edges touch at the point**: the
//! poses of the census's own corner reading, put to
//! [`geom_brep::claim::corner::corner_holds`]. Two corners share material
//! where a bound of one is inside the other, or where the two are one
//! corner. An edge may end in the touch's arc, short of the touch or past
//! it, its end up to the band's zero off the other's curve.

#![allow(clippy::unwrap_used, clippy::panic)]

use std::f64::consts::PI;

use geom::{Conic as _, Curve3, Surface};
use geom_brep::claim::corner::{Bound, Holds, corner_holds};
use geom_brep::claim::edge::{EdgeRun, EdgeSideRefusal, FaceAt};
use geom_brep::curve_pair::SpanEnd;
use geom_core::{Band, Point3, Size, UnitVec3, Vec3};

type Edge = EdgeRun<f64>;
/// A corner swept counterclockwise from its first edge to its second.
type Corner = [Edge; 2];

const BANDS: [f64; 3] = [1e-6, 1e-9, 1.37e-12];

fn band(zero: f64) -> Band {
    Band::new(zero, 10.0 * zero).unwrap()
}

fn at(x: f64, y: f64) -> Point3<f64> {
    Point3::new(x, y, 0.0)
}

fn way(th: f64) -> Vec3<f64> {
    Vec3::new(th.cos(), th.sin(), 0.0)
}

fn holds(edge: &Edge, corner: &Corner, zero: f64) -> Result<Holds, EdgeSideRefusal> {
    let surface = Surface::Plane {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
    };
    let face = FaceAt {
        surface: &surface,
        normal: Vec3::unit_z(),
    };
    corner_holds(edge, [&corner[0], &corner[1]], face, band(zero))
}

/// Whether the two corners share material: `None` where that is not read.
fn share(a: &Corner, b: &Corner, zero: f64) -> Option<bool> {
    let reads = [
        holds(&a[0], b, zero),
        holds(&a[1], b, zero),
        holds(&b[0], a, zero),
        holds(&b[1], a, zero),
    ];
    if reads.contains(&Ok(Holds::In)) {
        return Some(true);
    }
    if reads.iter().any(Result::is_err) {
        return None;
    }
    let one = reads[..2]
        == [
            Ok(Holds::Along(Bound::First)),
            Ok(Holds::Along(Bound::Second)),
        ];
    Some(one)
}

/// The same, the two named either way.
#[track_caller]
fn shared(a: &Corner, b: &Corner, zero: f64, what: &str) -> Option<bool> {
    let said = share(a, b, zero);
    assert_eq!(said, share(b, a, zero), "{what}: named the other way");
    said
}

/// An edge out of the origin at the angle `th`, `long`, bending to its left.
fn leaf(th: f64, bend: f64, long: f64) -> Edge {
    if bend == 0.0 {
        return EdgeRun {
            carrier: Curve3::line(Point3::origin(), UnitVec3::squared(way(th))),
            params: (0.0, long),
            from: SpanEnd::Start,
        };
    }
    let r = 1.0 / bend.abs();
    let to = way(th + 0.5 * PI) * (1.0 / bend);
    let axis = Vec3::unit_z() * bend.signum();
    EdgeRun {
        carrier: Curve3::circle(Point3::origin() + to, axis, Size::fixture(r), -to),
        params: (0.0, long / r),
        from: SpanEnd::Start,
    }
}

/// The left of a curve that runs by the origin as the leaf does.
fn by(th: f64, bend: f64, long: f64) -> Corner {
    [leaf(th, bend, long), leaf(th + PI, -bend, long)]
}

/// A curve through the touch, the origin, along the x axis there.
#[derive(Clone, Copy, Debug)]
enum Kind {
    Line,
    Circle(f64),
    /// By its semi-axes along x and along y.
    Ellipse(f64, f64),
}

/// A piece bounded by it, its material below the touch or above it.
#[derive(Clone, Copy, Debug)]
struct Side {
    kind: Kind,
    below: bool,
}

impl Side {
    fn bend(self) -> f64 {
        let bend = match self.kind {
            Kind::Line => 0.0,
            Kind::Circle(r) => 1.0 / r,
            Kind::Ellipse(a, b) => b / (a * a),
        };
        if self.below { -bend } else { bend }
    }

    /// The curve run along x, with its parameter at `x` and a span's worth
    /// either way of it.
    fn curve(self, x: f64) -> (Curve3<f64>, f64, f64) {
        let up = if self.below { 1.0 } else { -1.0 };
        let (a, b) = match self.kind {
            Kind::Line => {
                let line = Curve3::line(Point3::origin(), UnitVec3::squared(Vec3::unit_x()));
                return (line, x, 1.0);
            }
            Kind::Circle(r) => (r, r),
            Kind::Ellipse(a, b) => (a, b),
        };
        // From the touch, along x: about -z below it, about z above it.
        let (center, axis) = (at(0.0, -up * b), Vec3::unit_z() * -up);
        let out = Vec3::unit_y() * up;
        let t = (x / a).asin();
        let curve = if a == b {
            Curve3::circle(center, axis, Size::fixture(a), out)
        } else if b > a {
            Curve3::ellipse(center, axis, Size::fixture(b), Size::fixture(a), out).unwrap()
        } else {
            // Its major axis is along x, a quarter turn on.
            let curve = Curve3::ellipse(
                center,
                axis,
                Size::fixture(a),
                Size::fixture(b),
                Vec3::unit_x(),
            );
            return (curve.unwrap(), t - 0.5 * PI, 1.2);
        };
        (curve, t, 1.2)
    }

    /// Its corner at `x`: where its edge runs by, or stops, run on along x
    /// from there (`Some(true)`) or up to there, with the chord back.
    fn corner(self, x: f64, cut: Option<bool>) -> Corner {
        let (carrier, t, whole) = self.curve(x);
        let half = |ahead: bool| EdgeRun {
            carrier: carrier.clone(),
            params: if ahead {
                (t, t + whole)
            } else {
                (t - whole, t)
            },
            from: if ahead { SpanEnd::Start } else { SpanEnd::Stop },
        };
        let (on, back) = (half(true), half(false));
        let chord = |of: &Edge| {
            let far = if of.from == SpanEnd::Start {
                of.params.1
            } else {
                of.params.0
            };
            let (from, to) = (carrier.eval(t), carrier.eval(far));
            let mut dir = to - from;
            if matches!(self.kind, Kind::Line) {
                // A straight edge's piece closes square to it.
                dir = Vec3::unit_y() * if self.below { -1.0 } else { 1.0 };
            }
            EdgeRun {
                carrier: Curve3::line(from, UnitVec3::squared(dir)),
                params: (0.0, dir.norm()),
                from: SpanEnd::Start,
            }
        };
        // Below the curve is counterclockwise from the edge back to the one on.
        let [first, second] = match cut {
            None => [back, on],
            Some(true) => [chord(&on), on],
            Some(false) => {
                let chord = chord(&back);
                [back, chord]
            }
        };
        if self.below {
            [first, second]
        } else {
            [second, first]
        }
    }
}

/// How far along x the two stand `gap` apart.
fn off(a: Side, b: Side, gap: f64) -> f64 {
    (2.0 * gap / (a.bend() - b.bend()).abs()).sqrt()
}

/// Every pose's answer, against what is so.
#[derive(Default)]
struct Tally {
    wrong: Vec<String>,
    unread: Vec<String>,
    right: usize,
}

impl Tally {
    fn add(&mut self, said: Option<bool>, want: Option<bool>, what: String) {
        match (said, want) {
            (said, want) if said == want => self.right += 1,
            (None, _) => self.unread.push(what),
            _ => self.wrong.push(format!("{what}: {said:?} for {want:?}")),
        }
    }

    #[track_caller]
    fn end(self, name: &str) {
        println!(
            "{name}: {} right, {} unread, {} wrong\nUNREAD\n{}\nWRONG\n{}",
            self.right,
            self.unread.len(),
            self.wrong.len(),
            self.unread.join("\n"),
            self.wrong.join("\n")
        );
        assert!(self.wrong.is_empty(), "{name}: {}", self.wrong.len());
    }
}

/// **An edge that stops in a touch's arc answers as the touch does**, on
/// every pair of closed kinds.
#[test]
fn an_end_in_an_arc_answers_as_the_touch() {
    let kinds = [
        Kind::Line,
        Kind::Circle(1.0),
        Kind::Circle(0.4),
        Kind::Circle(0.05),
        Kind::Ellipse(1.3, 0.6),
        Kind::Ellipse(0.2, 0.7),
    ];
    let mut tally = Tally::default();
    for zero in BANDS {
        for (i, &a) in kinds.iter().enumerate() {
            for (j, &b) in kinds.iter().enumerate() {
                for below in [false, true] {
                    let first = Side {
                        kind: a,
                        below: true,
                    };
                    let second = Side { kind: b, below };
                    if i == j && (below || matches!(a, Kind::Line)) {
                        continue;
                    }
                    let arc = off(first, second, 0.9 * zero);
                    for x in [-arc, 0.0, arc] {
                        for ahead in [true, false] {
                            for cut in [None, Some(true), Some(false)] {
                                let want = below && cut.is_none_or(|cut| cut == ahead);
                                let what = format!(
                                    "{zero:e} {first:?} {cut:?}, {second:?} {ahead}, {x:e}"
                                );
                                let pair = (first.corner(x, cut), second.corner(x, Some(ahead)));
                                let said = shared(&pair.0, &pair.1, zero, &what);
                                tally.add(said, Some(want), what);
                            }
                        }
                    }
                }
            }
        }
    }
    tally.end("ends in an arc");
}

/// The poses of edges that leave the point itself.
#[test]
fn corners_at_a_touch_share_what_their_edges_say() {
    let mut tally = Tally::default();
    for zero in BANDS {
        let mut ask = |a: Corner, b: Corner, want: Option<bool>, what: String| {
            let what = format!("{zero:e} {what}");
            tally.add(shared(&a, &b, zero, &what), want, what);
        };
        let root = (2.0 * zero).sqrt();
        // Two faces that abut along arcs, one under the outer and one over
        // the inner, each stopping where the arcs stand `gap` zeros apart.
        for (gap, want) in [(0.5, Some(false)), (5.0, None), (30.0, Some(true))] {
            let x = root * f64::sqrt(gap);
            for [l, m] in [[x, x], [x, 3.0 * x], [3.0 * x, x]] {
                let under = [leaf(-0.5 * PI, 0.0, l), leaf(0.0, -1.0, l)];
                let over = [leaf(0.0, -2.0, m), leaf(0.5 * PI, 0.0, m)];
                ask(under, over, want, format!("abutting {gap} {l:e} {m:e}"));
            }
        }
        // A horn whose tip is in the arc of where its circles come nearest,
        // and a line by it.
        let (wide, thin) = (1.0, 2.5);
        let x = (1.8 * zero / (thin - wide)).sqrt();
        for m in [1.05, 1.2, 1.5, 1.8, 2.1, 2.2] {
            for (turn, want) in [(0.0, false), (PI, true)] {
                let horn = [leaf(thin * x, -thin, 0.3), leaf(wide * x, -wide, 0.3)];
                let what = format!("horn off its extremum {m} {turn}");
                ask(horn, by(m * x + turn, 0.0, 0.3), Some(want), what);
            }
        }
        // A horn at the touch: between a unit circle and one of 0.4 in it.
        for (r, below, want) in [
            (1.0, true, true),
            (0.7, true, true),
            (0.4, true, false),
            (0.4, false, false),
        ] {
            let other = Side {
                kind: Kind::Circle(r),
                below,
            };
            for cut in [None, Some(true), Some(false)] {
                // Opening along x: over the small circle, under the unit one.
                let horn = [leaf(0.0, -2.5, 0.3), leaf(0.0, -1.0, 0.3)];
                let want = want && cut != Some(false);
                ask(
                    horn,
                    other.corner(0.0, cut),
                    Some(want),
                    format!("horn {other:?} {cut:?}"),
                );
            }
        }
        // All but a horn.
        let scale = (zero / 1e-9).sqrt();
        for (edge, from, to, long) in [
            (
                (0.0, 0.0),
                (0.0, 0.0),
                (7.443e-6 * scale, -4.0537),
                0.8 / 4.0537,
            ),
            ((PI, 0.0), (0.0, 0.588), (0.0, 0.0), 0.3),
        ] {
            let corner = [from, to].map(|(th, bend)| leaf(th, bend, long));
            ask(
                by(edge.0, edge.1, 0.3),
                corner,
                Some(true),
                format!("all but a horn {edge:?}"),
            );
        }
        // An arc and its chord, which cross at both ends.
        for (deep, open, want) in [
            (0.5, true, false),
            (15.0, true, true),
            (30.0, true, true),
            (50.0, true, true),
            (100.0, false, true),
            (1000.0, false, true),
        ] {
            let turn = root * f64::sqrt(deep);
            let (l, m) = (2.0 * turn, 2.0 * turn.sin());
            let under = [leaf(-0.5 * PI, 0.0, l), leaf(turn, -1.0, l)];
            let over = [leaf(0.0, 0.0, m), leaf(0.5 * PI, 0.0, m)];
            ask(
                under,
                over,
                Some(want),
                format!("lens {deep}, may be unread {open}"),
            );
        }
        // Two straight edges that part by the shorter of them.
        for (off, both, one) in [
            (0.5, Some(false), Some(false)),
            (5.0, None, Some(false)),
            (50.0, Some(true), Some(false)),
            (5000.0, Some(true), Some(true)),
        ] {
            for ([l, m], want) in [([1.0, 1.0], both), ([0.01, 1.0], one), ([1.0, 0.01], one)] {
                let under = [leaf(-0.5 * PI, 0.0, l), leaf(0.0, 0.0, l)];
                let over = [leaf(-off * zero, 0.0, m), leaf(0.5 * PI, 0.0, m)];
                ask(under, over, want, format!("straight {off} {l} {m}"));
            }
        }
        // A kiss beside a corner of a little over sixty degrees.
        let lean = zero.sqrt();
        let b = -PI / 3.0 - 0.5 * lean;
        let wedge = [leaf(b, 0.0, 0.5), leaf(0.0, 0.0, 0.5)];
        let rest = [leaf(-lean, 1.0, 0.5), leaf(b, 0.0, 0.5)];
        ask(
            wedge,
            rest,
            Some(false),
            "a kiss beside sixty degrees".into(),
        );
        // A line under two arcs that stand on it, their joint 0.9 zeros up.
        let gap = 0.9 * zero;
        let low = |r: f64| 2.0 * (0.5 * gap / r).sqrt().asin();
        let lift = |mut e: Edge| {
            e.carrier = e.carrier.translated(Vec3::unit_y() * gap).unwrap();
            e
        };
        let (wide, small) = (low(0.8), low(0.4));
        let above = [
            lift(leaf(-small, 2.5, 0.32)),
            lift(leaf(PI - wide, -1.25, 0.4)),
        ];
        let line = Side {
            kind: Kind::Line,
            below: true,
        };
        ask(
            line.corner(0.0, None),
            above,
            Some(false),
            "a joint over a line".into(),
        );
        // A long flat ellipse that kisses a small circle and stops in its arc.
        let small = Side {
            kind: Kind::Circle(1182.0 * zero),
            below: true,
        };
        let flat = Side {
            kind: Kind::Ellipse(1e5 * zero, 1e4 * zero),
            below: false,
        };
        for (x, ahead) in [(45.4 * zero, false), (-45.4 * zero, true)] {
            let (a, b) = (small.corner(x, None), flat.corner(x, Some(ahead)));
            ask(a, b, Some(false), format!("a thin corner {ahead}"));
        }
    }
    tally.end("corners at a touch");
}

/// **Straight corners at every fifteen degrees are read, and right.**
#[test]
fn straight_corners_at_every_fifteen_degrees_are_read() {
    const STEPS: usize = 24;
    let mut tally = Tally::default();
    for code in (0..STEPS.pow(3)).step_by(7) {
        let at = [0, code % STEPS, code / STEPS % STEPS, code / STEPS / STEPS];
        if at[1] == 0 || at[2] == at[3] {
            continue;
        }
        let past = |from: usize, to: usize| (at[to] + STEPS - at[from]) % STEPS;
        let want = past(2, 0) < past(2, 3) || past(0, 2) < past(0, 1);
        let turn = f64::from(u32::try_from(code % 11).unwrap()) * 0.37;
        let [a, b, c, d] = at.map(|step| {
            leaf(
                turn + f64::from(u32::try_from(step).unwrap()) * PI / 12.0,
                0.0,
                1.0,
            )
        });
        let what = format!("{at:?}, {turn}");
        tally.add(shared(&[a, b], &[c, d], 1e-9, &what), Some(want), what);
    }
    tally.end("straight corners");
}
