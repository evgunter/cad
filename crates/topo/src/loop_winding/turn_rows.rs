//! **The planar loop reader's own rows** ([`super::turn`]): the shapes it
//! reads and refuses at each scale of ε, and its promise, that no movement
//! by less than ε turns over a loop it reads.

use super::turn::{LoopTurnEdge, LoopTurnRead, LoopTurnWhy};
use super::*;
use geom_core::k_stats::Bracket;
use geom_core::lift::Stated;
use geom_core::{Band, Interval, Point3};
use slotmap::KeyData;
use test_utils::fuzz::{self, Rng};

pub(super) const EPS: [f64; 3] = [1e-6, 1e-9, 1e-12];

pub(super) type P = [f64; 2];

pub(super) fn band(eps: f64) -> Band {
    Band::new(eps, 10.0 * eps).unwrap()
}

pub(super) fn sub(a: P, b: P) -> P {
    [a[0] - b[0], a[1] - b[1]]
}

fn cross(a: P, b: P) -> f64 {
    a[0] * b[1] - a[1] * b[0]
}

pub(super) fn norm(a: P) -> f64 {
    a[0].hypot(a[1])
}

fn at3([x, y]: P) -> Point3<f64> {
    Point3::new(x, y, 0.0)
}

/// An edge as built: its curve, the stretch, and whether the loop runs it
/// forward; `None` for a chord.
pub(super) type Arc = Option<(Curve3<f64>, (f64, f64), bool)>;

/// A loop in `z = 0`: each corner and the edge that leaves it.
#[derive(Clone, Debug)]
pub(super) struct Loop(pub(super) Vec<(P, Arc)>);

/// The arc from `a` to `b` that stands `rise` to the right of its chord
/// at its middle, run forward.
fn arc(a: P, b: P, rise: f64) -> Arc {
    let along = sub(b, a);
    let half = norm(along) * 0.5;
    let right = [along[1] / (2.0 * half), -along[0] / (2.0 * half)];
    let radius = (half * half + rise * rise) / (2.0 * rise.abs());
    let mid = [(a[0] + b[0]) * 0.5, (a[1] + b[1]) * 0.5];
    let off = rise - radius * rise.signum();
    let centre = [mid[0] + right[0] * off, mid[1] + right[1] * off];
    let out = sub(a, centre);
    let sweep = 2.0 * (half / radius).atan2((radius - rise.abs()) / radius);
    let axis = Vec3::unit_z() * rise.signum();
    let circle = Curve3::circle(
        at3(centre),
        axis,
        geom_core::Size::fixture(radius),
        Vec3::new(out[0], out[1], 0.0) / norm(out),
    );
    Some((circle, (0.0, sweep), true))
}

fn polygon(corners: &[P]) -> Loop {
    Loop(corners.iter().map(|&p| (p, None)).collect())
}

impl Loop {
    /// The loop run the other way.
    fn back(&self) -> Self {
        let n = self.0.len();
        let run = |i: usize| {
            let (_, arc) = self.0[(n - 1 - i) % n].clone();
            let start = self.0[(n - i) % n].0;
            (start, arc.map(|(c, s, fwd)| (c, s, !fwd)))
        };
        Self((0..n).map(run).collect())
    }

    /// The reader's answer at `band` about `normal`, `f64`.
    fn read(&self, normal: f64, band: Band) -> LoopWinding {
        self.read_at(normal, band, |x| x)
    }

    /// The same over the scalar `lift` gives.
    fn read_at<T: crate::props::AtRestPolicy>(
        &self,
        normal: f64,
        band: Band,
        lift: impl Fn(f64) -> T + Copy,
    ) -> LoopWinding {
        let curves: Vec<_> = self
            .0
            .iter()
            .map(|(_, arc)| {
                arc.as_ref().map(|(c, (a, b), fwd)| {
                    (c.fixture_at(Stated(lift)), (lift(*a), lift(*b)), *fwd)
                })
            })
            .collect();
        let n = self.0.len();
        let point = |i: usize| at3(self.0[i % n].0).map(lift);
        let sides = (0..n)
            .map(|i| Side {
                name: named(i),
                from: point(i),
                to: point(i + 1),
                curve: curves[i]
                    .as_ref()
                    .map(|(c, s, fwd)| Carried::run(((c, *s), *fwd))),
            })
            .collect();
        Body::winding_of(Ok((sides, 0)), (Vec3::unit_z() * normal).map(lift), band)
    }

    /// The loop as a polygon, each arc cut into `n` chords.
    fn sampled(&self, n: u32) -> Vec<P> {
        let mut out = Vec::new();
        for (p, arc) in &self.0 {
            out.push(*p);
            if let Some((c, (a, b), fwd)) = arc {
                for k in 1..n {
                    let s = f64::from(if *fwd { k } else { n - k }) / f64::from(n);
                    let q = c.eval(a + (b - a) * s);
                    out.push([q.x, q.y]);
                }
            }
        }
        out
    }
}

/// The name of edge `i`, whose corner it leaves.
pub(super) fn named(i: usize) -> LoopTurnEdge {
    LoopTurnEdge::Edge(KeyData::from_ffi(i as u64 + 1).into())
}

/// Twice the signed area of a polygon.
pub(super) fn area(poly: &[P]) -> f64 {
    let p0 = poly[0];
    poly.windows(2)
        .map(|w| cross(sub(w[0], p0), sub(w[1], p0)))
        .sum()
}

/// How many times `poly` winds round `q`.
fn winds(poly: &[P], q: P) -> f64 {
    let n = poly.len();
    let seen = |i: usize| {
        let (a, b) = (sub(poly[i], q), sub(poly[(i + 1) % n], q));
        // atan2: turn — the angle an edge is seen under
        cross(a, b).atan2(a[0] * b[0] + a[1] * b[1])
    };
    ((0..n).map(seen).sum::<f64>() / core::f64::consts::TAU).round()
}

/// How far `q` stands from the segment `a → b`.
fn off(q: P, a: P, b: P) -> f64 {
    let (d, r) = (sub(b, a), sub(q, a));
    let len2 = d[0] * d[0] + d[1] * d[1];
    let s = if len2 > 0.0 {
        ((r[0] * d[0] + r[1] * d[1]) / len2).clamp(0.0, 1.0)
    } else {
        0.0
    };
    norm(sub(r, [d[0] * s, d[1] * s]))
}

/// The shapes a turn is read of, counter-clockwise, at `e`.
fn read_shapes(e: f64) -> Vec<(&'static str, Loop)> {
    let bow = |gap: f64| {
        let (a, b) = ([0.0, 0.0], [1.0, 0.0]);
        Loop(vec![(a, arc(a, b, 0.2 + gap)), (b, arc(b, a, -0.2))])
    };
    let circle = Curve3::circle(
        at3([0.3, 0.1]),
        Vec3::unit_z(),
        geom_core::Size::fixture(0.5),
        Vec3::unit_x(),
    );
    let side = 12.0 * e;
    vec![
        (
            "a wide end with a thin tail",
            polygon(&[
                [-20.0 * e, -10.0 * e],
                [0.0, -10.0 * e],
                [0.0, 0.0],
                [1.0, 0.0],
                [1.0, 0.3 * e],
                [0.0, 0.3 * e],
                [0.0, 10.0 * e],
                [-20.0 * e, 10.0 * e],
            ]),
        ),
        (
            "a strip of 2.5 ε with a thin tail ten times its length",
            polygon(&[
                [-1.0, 0.0],
                [10.0, 0.0],
                [10.0, 0.3 * e],
                [0.0, 0.3 * e],
                [0.0, 2.5 * e],
                [-1.0, 2.5 * e],
            ]),
        ),
        ("two arcs that part by 2.6 ε, with a thin tail", {
            let (w, a, b) = (0.3 * e, [-1.0, 0.0], [0.0, 0.0]);
            Loop(vec![
                (a, arc(a, b, 0.2)),
                (b, None),
                ([10.0, 0.0], None),
                ([10.0, w], None),
                ([0.0, w], arc([0.0, w], a, -(0.2 - 2.6 * e))),
            ])
        }),
        (
            "a wedge read at its wide end",
            polygon(&[[0.0, 0.0], [1.0, 0.0], [1.0, 3.0 * e]]),
        ),
        (
            "a wedge",
            polygon(&[[0.0, 0.0], [1.0, 0.0], [1.0, 30.0 * e]]),
        ),
        ("a strip of 5 ε", strip(5.0 * e)),
        ("a strip of 2.5 ε", strip(2.5 * e)),
        ("two arcs that part by 5 ε", bow(5.0 * e)),
        (
            "a triangle with sides of 12 ε",
            polygon(&[
                [0.0, 0.0],
                [side, 0.0],
                [side * 0.5, side * 0.75_f64.sqrt()],
            ]),
        ),
        ("a square with every middle beside a slit", slit_square(e)),
        ("a crescent", bow(0.1)),
        (
            "a circle",
            Loop(vec![(
                [0.8, 0.1],
                Some((circle, (0.0, core::f64::consts::TAU), true)),
            )]),
        ),
    ]
}

/// A square of side 100 ε with a slit beside the middle of every edge, the
/// slits' own among them: no edge's middle has ε of room.
fn slit_square(e: f64) -> Loop {
    let quarter = [
        [0.0, 0.0],
        [99.0, 0.0],
        [99.0, 70.0],
        [99.5, 70.0],
        [99.5, 0.0],
    ];
    let mut corners = Vec::new();
    for turns in 0..4 {
        for corner in quarter {
            let [x, y] = (0..turns).fold(corner, |[x, y], _| [100.0 - y, x]);
            corners.push([x * e, y * e]);
        }
    }
    polygon(&corners)
}

/// A strip `w` wide and 1 m long: its long sides are edges 0 and 2.
fn strip(w: f64) -> Loop {
    polygon(&[[0.0, 0.0], [1.0, 0.0], [1.0, w], [0.0, w]])
}

/// Every answer of `loop_` at `band`: both ways round, about each normal,
/// at `f64` and at `Interval`, each with the turn it owes.
fn answers(loop_: &Loop, band: Band) -> Vec<(LoopWinding, NonzeroSign)> {
    let mut out = Vec::new();
    for (run, way) in [(loop_.clone(), 1.0), (loop_.back(), -1.0)] {
        for normal in [1.0, -1.0] {
            let want = if way * normal > 0.0 {
                NonzeroSign::Positive
            } else {
                NonzeroSign::Negative
            };
            out.push((run.read(normal, band), want));
            out.push((
                run.read_at(normal, band, Interval::from_certified::<f64>),
                want,
            ));
        }
    }
    out
}

/// **Every shape is read, both ways round, about either normal, at `f64`
/// and at `Interval`**, thin parts, thin loops and small ones among them.
#[test]
fn the_shapes_no_movement_reverses_are_read() {
    for e in EPS {
        for (name, shape) in read_shapes(e) {
            for (got, want) in answers(&shape, band(e)) {
                assert_eq!(got, LoopWinding::Wound(Ok(want)), "ε {e:e}: {name}");
            }
        }
    }
}

/// **A loop that a movement can turn over refuses, naming the two edges
/// that it brings together**: a strip 1.5 ε wide by its two long sides,
/// two arcs that part by 1.5 ε by each other, and two edges that run out
/// and back along one segment.
#[test]
fn a_loop_a_movement_turns_over_refuses_naming_its_two_edges() {
    for e in EPS {
        let (a, b) = ([0.0, 0.0], [1.0, 0.0]);
        let arcs = Loop(vec![(a, arc(a, b, 0.2 + 1.5 * e)), (b, arc(b, a, -0.2))]);
        let shapes = [
            ("a strip of 1.5 ε", strip(1.5 * e), [0, 2], 1.5),
            ("two arcs that part by 1.5 ε", arcs, [0, 1], 1.5),
            ("out and back", polygon(&[a, b]), [0, 1], 0.0),
        ];
        for (name, shape, edges, gap) in shapes {
            for (i, (got, _)) in answers(&shape, band(e)).into_iter().enumerate() {
                let LoopWinding::Wound(Err(unread)) = got else {
                    panic!("ε {e:e}: {name}: {got:?}");
                };
                // Run back, edge `i` leaves the corner that it came to.
                let n = shape.0.len();
                let want = if i < 4 {
                    edges.map(named)
                } else {
                    edges.map(|k| named(n - 1 - k))
                };
                let [p, q] = want;
                assert!(
                    [[p, q], [q, p]]
                        .map(LoopTurnWhy::Together)
                        .contains(&unread.why),
                    "ε {e:e}: {name}: {unread:?}"
                );
                assert_eq!(touching(&unread), gap == 0.0, "ε {e:e}: {name}: {unread:?}");
                if i % 2 == 0 {
                    let geom_core::ErrorTextReading::Value(read) =
                        unread.gap.margin.diagnostic_f64_for_error_text()
                    else {
                        panic!("a value: {unread:?}");
                    };
                    assert!((read / e - gap).abs() < 1e-3, "ε {e:e}: {name}: {read:e}");
                }
            }
        }
    }
}

/// Whether the refusal's two edges are decided to stand within ε of each
/// other.
fn touching(unread: &LoopTurnUnread) -> bool {
    unread.gap.margin.rejected_sign() == Some(geom_core::Sign::Zero)
}

/// **A curved edge is read where it runs, never as its chord**: three arcs,
/// two of them 1.5 ε along the third, whose chords enclose a triangle that
/// the loop does not wind round.
#[test]
fn arcs_as_thin_as_a_movement_are_not_read_off_their_chords() {
    for e in EPS {
        let (a, b, m) = ([0.0, 0.0], [1.0, 0.0], [0.5, -0.2]);
        // Half an arc of rise 0.2 over a chord of 1 rises so far over its own.
        let radius = (0.25 + 0.04) / 0.4;
        let half = norm(sub(m, a)) * 0.5;
        let rise = radius - (radius * radius - half * half).sqrt();
        let near = Loop(vec![
            (a, arc(a, m, rise)),
            (m, arc(m, b, rise)),
            (b, arc(b, a, -(0.2 - 1.5 * e))),
        ]);
        for (got, _) in answers(&near, band(e)) {
            let LoopWinding::Wound(Err(unread)) = got else {
                panic!("ε {e:e}: {got:?}");
            };
            assert!(
                matches!(unread.why, LoopTurnWhy::Together(_)),
                "ε {e:e}: {unread:?}"
            );
            assert!(!touching(&unread), "ε {e:e}: {unread:?}");
        }
    }
}

/// **A loop that crosses itself has no turn to read**: a figure of eight
/// whose two lobes run opposite ways, alike or not, unless one is past
/// what the other and the movement can take back. Red where points that
/// disagree are not held against each other.
#[test]
fn a_figure_of_eight_is_refused_as_crossing_itself() {
    let eight = |right: f64| polygon(&[[-1.0, -1.0], [right, right], [right, -right], [-1.0, 1.0]]);
    for right in [1.0, 1.0 + 1e-10] {
        let LoopWinding::Wound(Err(unread)) = eight(right).read(1.0, band(1e-9)) else {
            panic!("{right}: read");
        };
        assert_eq!(unread.why, LoopTurnWhy::Crosses, "{right}: {unread:?}");
    }
    // Two thin lobes, one a little the larger, so that the area has a sign.
    let e = 1e-9;
    let thin = polygon(&[[-1.0, 0.0], [1.0, 20.0 * e], [1.0, 0.0], [-1.0, 20.5 * e]]);
    // A square with a tail that crosses over once: no point of the tail
    // stands clear, and its area leaves less than a disc of the square's.
    let tail = polygon(
        &[
            [-4.0, -2.0],
            [0.0, -2.0],
            [0.0, -0.05],
            [70.0, 0.25],
            [70.0, -0.25],
            [0.0, 0.05],
            [0.0, 2.0],
            [-4.0, 2.0],
        ]
        .map(|p: P| p.map(|x| x * e)),
    );
    for shape in [&thin, &thin.back(), &tail, &tail.back()] {
        let read = shape.read(1.0, band(e));
        assert!(
            matches!(read, LoopWinding::Wound(Err(unread)) if unread.why == LoopTurnWhy::Crosses),
            "{read:?}"
        );
    }
}

/// **The node's record holds the turn once and nothing else of the
/// reading**, whichever attempt read it.
#[test]
fn the_record_holds_the_turn_once() {
    let e = 1e-9;
    for (name, shape) in read_shapes(e) {
        let bracket = Bracket::open();
        let read = shape.read(1.0, band(e));
        let log = bracket.finish();
        assert_eq!(
            read,
            LoopWinding::Wound(Ok(NonzeroSign::Positive)),
            "{name}"
        );
        let named: Vec<_> = log.verdicts.iter().map(|v| v.predicate).collect();
        assert_eq!(named, [LoopTurnRead::Turn.erased()], "{name}");
        assert!(log.escalations.is_empty(), "{name}: {:?}", log.escalations);
    }
}

/// **Over a box the turn holds for every member**: a strip 6 ε wide whose
/// corners are each known to a box of ε is read, and one whose boxes hold
/// a strip of no width is not.
#[test]
fn a_turn_read_over_a_box_holds_for_every_member() {
    for e in EPS {
        let wide = |by: f64| {
            strip(6.0 * e).read_at(1.0, band(e), move |x| {
                // Every number but the strip's own width is exact.
                let y = if x == 6.0 * e { by } else { 0.0 };
                Interval::from_certified(test_interval(x - y, x + y))
            })
        };
        assert_eq!(
            wide(e),
            LoopWinding::Wound(Ok(NonzeroSign::Positive)),
            "ε {e:e}"
        );
        assert!(
            matches!(wide(6.0 * e), LoopWinding::Wound(Err(_))),
            "ε {e:e}: {:?}",
            wide(6.0 * e)
        );
    }
}

fn test_interval(lo: f64, hi: f64) -> Interval {
    Interval::from_bounds(lo, hi)
}

/// Whether `poly` still turns counter-clockwise: by its area, or, where it
/// crosses itself, by some region that it winds round. The region it winds
/// round most lies on the left of a stretch of some edge, between two
/// crossings, so a point beside the middle of each stretch finds it.
pub(super) fn still_turns(poly: &[P]) -> bool {
    if area(poly) > 0.0 {
        return true;
    }
    let n = poly.len();
    let end = |i: usize| (poly[i], poly[(i + 1) % n]);
    (0..n).any(|i| {
        let (a, b) = end(i);
        let d = sub(b, a);
        let len = norm(d);
        if len == 0.0 {
            return false;
        }
        // Where the other edges cross this one, in shares of it.
        let mut cuts = vec![0.0, 1.0];
        for k in (0..n).filter(|&k| k != i) {
            let (p, q) = end(k);
            let (sp, sq) = (cross(d, sub(p, a)), cross(d, sub(q, a)));
            if (sp <= 0.0) != (sq <= 0.0) {
                let s = sp / (sp - sq);
                let x = [p[0] + (q[0] - p[0]) * s, p[1] + (q[1] - p[1]) * s];
                let r = sub(x, a);
                cuts.push(((r[0] * d[0] + r[1] * d[1]) / (len * len)).clamp(0.0, 1.0));
            }
        }
        cuts.sort_by(f64::total_cmp);
        cuts.windows(2).any(|w| {
            let s = (w[0] + w[1]) * 0.5;
            let m = [a[0] + d[0] * s, a[1] + d[1] * s];
            let room = (0..n)
                .filter(|&k| k != i)
                .map(|k| off(m, end(k).0, end(k).1))
                .fold(len, f64::min);
            let by = room * 0.5 / len;
            room > 0.0 && winds(poly, [m[0] - d[1] * by, m[1] + d[0] * by]) > 0.0
        })
    })
}

/// The chords that a curved edge is cut into where a movement is drawn.
pub(super) const SAMPLED: u32 = 24;

/// And where that movement is held to the loop itself ([`turns_over`]).
pub(super) const FINER: u32 = 32 * SAMPLED;

/// **Whether the movement that carries `stood` to `to` turns the loop over**,
/// `stood` being the loop at [`SAMPLED`] chords an edge and `finer` the same
/// at [`FINER`]. The movement is the loop's, and `stood` is only how it is
/// seen: where an edge bends within a few ε, its chords cut inside it by more
/// than a movement is short of ε, and can be turned over where the loop is
/// not. So one that turns them over is carried on to `finer`, each point
/// between two of `stood` moved by the share of their two steps, which is no
/// longer than the longer one, and has to turn that over too.
pub(super) fn turns_over((stood, to): (&[P], &[P]), finer: &[P]) -> bool {
    if still_turns(to) {
        return false;
    }
    let n = stood.len();
    let step = |i: usize| sub(to[i % n], stood[i % n]);
    let mut moved = Vec::with_capacity(finer.len());
    let mut left = finer;
    for i in 0..n {
        // The points of `finer` from this one of `stood` to the next.
        let next = left[1..]
            .iter()
            .position(|p| i + 1 < n && *p == stood[i + 1]);
        let (run, rest) = left.split_at(next.map_or(left.len(), |k| k + 1));
        assert_eq!(run[0], stood[i], "a finer sample holds the coarser one");
        let (from, onto) = (step(i), step(i + 1));
        moved.extend(run.iter().enumerate().map(|(k, p)| {
            let share = k as f64 / run.len() as f64;
            let part = |d: usize| p[d] + from[d] + (onto[d] - from[d]) * share;
            [part(0), part(1)]
        }));
        left = rest;
    }
    !still_turns(&moved)
}

/// `poly` moved by just under `e` at each corner: at random, or down its
/// area's own slope, step after step, which is the worst way found.
fn moved(rng: &mut Rng, poly: &[P], e: f64, worst: bool) -> Vec<P> {
    let reach = 0.999 * e;
    let n = poly.len();
    if !worst {
        return poly
            .iter()
            .map(|p| {
                let t = rng.range(0.0, core::f64::consts::TAU);
                [p[0] + reach * t.cos(), p[1] + reach * t.sin()]
            })
            .collect();
    }
    let mut now = poly.to_vec();
    for _ in 0..4 {
        let slope: Vec<P> = (0..n)
            .map(|i| {
                let d = sub(now[(i + 1) % n], now[(i + n - 1) % n]);
                [d[1], -d[0]]
            })
            .collect();
        now = (0..n)
            .map(|i| {
                let len = norm(slope[i]);
                let s = if len > 0.0 { reach / len } else { 0.0 };
                [poly[i][0] - slope[i][0] * s, poly[i][1] - slope[i][1] * s]
            })
            .collect();
    }
    now
}

/// A simple counter-clockwise loop with parts between a tenth of ε and
/// thirty ε across.
pub(super) fn thin_loop(rng: &mut Rng, e: f64) -> Loop {
    let w = |rng: &mut Rng| e * rng.log_uniform(0.1, 30.0);
    let long = [1.0, 100.0 * e, 10.0 * e][rng.below(3)];
    match rng.below(5) {
        0 => {
            let (a, b) = (w(rng), w(rng));
            polygon(&[[0.0, 0.0], [long, 0.0], [long, a], [0.0, b]])
        }
        1 => polygon(&[[0.0, 0.0], [long, 0.0], [long * rng.unit(), w(rng)]]),
        2 => {
            let (tail, high, wide) = (w(rng), w(rng), w(rng));
            polygon(&[
                [-wide, 0.0],
                [long, 0.0],
                [long, tail],
                [0.0, tail],
                [0.0, tail + high],
                [-wide, tail + high],
            ])
        }
        3 => {
            // Star-shaped about the origin, so it is simple: no two corners in
            // turn stand half a turn apart.
            let n = 3 + rng.below(5);
            let round = core::f64::consts::TAU / n as f64;
            let corners: Vec<P> = (0..n)
                .map(|i| {
                    let (t, r) = ((i as f64 + 0.45 * rng.unit()) * round, w(rng));
                    [r * t.cos(), r * t.sin()]
                })
                .collect();
            polygon(&corners)
        }
        _ => {
            let (a, b) = ([0.0, 0.0], [long, 0.0]);
            let rise = 0.2 * long;
            Loop(vec![(a, arc(a, b, rise + w(rng))), (b, arc(b, a, -rise))])
        }
    }
}

/// **The promise: no movement by less than ε turns over a loop that the
/// reader reads.** Each loop's corners, and the points along its arcs, are
/// moved by just under ε at random and by the worst movement found; where
/// the reader read the loop, the moved one still turns that way. Both
/// readings and refusals are met.
///
/// It reddens where a point is believed nearer than ε to an edge, or the
/// area is held against its sign alone.
#[test]
fn no_movement_within_eps_turns_over_a_loop_that_is_read() {
    let mut rng = fuzz::start("loop_turn_promise");
    let (mut read, mut refused) = (0, 0);
    for i in 0..fuzz::scaled(600) {
        let e = EPS[i % 3];
        let shape = thin_loop(&mut rng, e);
        match shape.read(1.0, band(e)) {
            LoopWinding::Wound(Ok(turn)) => {
                assert_eq!(turn, NonzeroSign::Positive, "{shape:?}: {}", fuzz::replay());
                read += 1;
            }
            LoopWinding::Wound(Err(_)) => {
                refused += 1;
                continue;
            }
            other => panic!("{shape:?}: {other:?}"),
        }
        let (stood, finer) = (shape.sampled(SAMPLED), shape.sampled(FINER));
        for k in 0..6 {
            let to = moved(&mut rng, &stood, e, k == 0);
            assert!(
                !turns_over((&stood, &to), &finer),
                "ε {e:e}: {shape:?} turned over by {to:?}: {}",
                fuzz::replay()
            );
        }
    }
    assert!(read > 0 && refused > 0, "{read} read, {refused} refused");
}

/// **Every loop whose edges are all definitely apart is read**: apart, an
/// edge's middle stands `Kε` off every other edge and off its own ends.
/// The loops have two to six edges, chords and arcs of either bend, some
/// closing in like a cusp at both ends.
#[test]
fn a_loop_whose_edges_are_definitely_apart_is_read() {
    let mut rng = fuzz::start("loop_turn_edges_apart");
    let mut met = 0;
    for i in 0..fuzz::scaled(600) {
        let e = EPS[i % 3];
        let far = 10.0 * e;
        // Barely apart, and at the size of a part.
        let size = [30.0 * e, 300.0 * e, 1.0][rng.below(3)];
        let shape = if rng.below(2) == 0 {
            let (a, b) = ([0.0, 0.0], [size, 0.0]);
            let rise = size * rng.range(0.02, 0.45);
            let gap = far * rng.log_uniform(1.0, 4.0);
            Loop(vec![(a, arc(a, b, rise + gap)), (b, arc(b, a, -rise))])
        } else {
            let n = 3 + rng.below(4);
            let round = core::f64::consts::TAU / n as f64;
            let corners: Vec<P> = (0..n)
                .map(|i| {
                    let (t, r) = (
                        (i as f64 + 0.5 * rng.unit()) * round,
                        size * rng.range(0.4, 1.0),
                    );
                    [r * t.cos(), r * t.sin()]
                })
                .collect();
            let bent = |rng: &mut Rng, a: P, b: P| {
                let rise = norm(sub(b, a)) * rng.range(-0.12, 0.3);
                (rng.below(3) > 0).then(|| arc(a, b, rise)).flatten()
            };
            Loop(
                (0..n)
                    .map(|i| (corners[i], bent(&mut rng, corners[i], corners[(i + 1) % n])))
                    .collect(),
            )
        };
        // Each edge's own points, and its middle.
        let n = shape.0.len();
        let runs: Vec<Vec<P>> = (0..n)
            .map(|i| {
                let one = Loop(vec![shape.0[i].clone(), (shape.0[(i + 1) % n].0, None)]);
                let mut pts = one.sampled(32);
                if pts.len() == 2 {
                    pts.insert(
                        1,
                        [(pts[0][0] + pts[1][0]) * 0.5, (pts[0][1] + pts[1][1]) * 0.5],
                    );
                }
                pts
            })
            .collect();
        let apart = (0..n).all(|i| {
            let m = runs[i][runs[i].len() / 2];
            let ends = [runs[i][0], runs[i][runs[i].len() - 1]];
            ends.iter().all(|&p| norm(sub(p, m)) > far)
                && (0..n)
                    .filter(|&k| k != i)
                    .all(|k| runs[k].windows(2).all(|w| off(m, w[0], w[1]) > far))
        });
        if !apart {
            continue;
        }
        met += 1;
        assert_eq!(
            shape.read(1.0, band(e)),
            LoopWinding::Wound(Ok(NonzeroSign::Positive)),
            "ε {e:e}: {shape:?}: {}",
            fuzz::replay()
        );
    }
    assert!(met > 0, "no loop has its edges definitely apart");
}

/// **What a loop runs out and back along is left out of it**: a loop that
/// is one edge run both ways encloses nothing, and a triangle with such an
/// edge standing in from a corner turns as the triangle does.
#[test]
fn an_edge_run_both_ways_is_no_part_of_the_turn() {
    let tol = geom_core::Tol::witness();
    let band = Band::linear(tol).unwrap();
    let up = Vec3::unit_z();

    let mut body = Body::<f64>::new();
    let seed = body
        .mvfs(at3([0.0, 0.0]), geom_brep::FaceSense::ALONG)
        .unwrap();
    let lone = crate::euler::MevSite::Lone {
        r#loop: seed.r#loop,
    };
    body.mev_line(lone, at3([1.0, 0.0]), tol).unwrap();
    assert_eq!(
        body.planar_loop_winding(seed.r#loop, up, band),
        LoopWinding::EnclosesNothing
    );

    let mut t = crate::merge_faces::winding_arm_tests::tri(
        at3([0.0, 0.0]),
        at3([2.0, 0.0]),
        at3([0.0, 2.0]),
        tol,
    );
    let crate::LoopBoundary::Cycle { first } = t.body.get_loop(t.r#loop).unwrap().boundary else {
        panic!("the triangle's loop is a cycle");
    };
    let fan = crate::euler::MevSite::Fan {
        he1: first,
        he2: first,
    };
    t.body.mev_line(fan, at3([0.4, 0.4]), tol).unwrap();
    for (normal, want) in [(up, NonzeroSign::Positive), (-up, NonzeroSign::Negative)] {
        assert_eq!(
            t.body.planar_loop_winding(t.r#loop, normal, band),
            LoopWinding::Wound(Ok(want))
        );
    }
}

/// **A point is found where no edge's middle is beside it**: loops that
/// have a point up to 2 ε off every edge, none of them past `ε·P` in area.
/// Red where the search is dropped, or does not climb.
#[test]
fn a_thin_loop_is_read_off_a_point_that_is_searched_for() {
    let star = [
        [3.3, -0.1],
        [2.7, 1.3],
        [1.2, 2.3],
        [0.0, 2.9],
        [-1.3, 4.3],
        [-1.6, 1.1],
        [-4.1, 1.1],
        [-1.9, -0.7],
        [-1.8, -2.3],
        [-1.8, -2.9],
        [0.1, -2.6],
        [3.4, -3.9],
        [1.6, -0.9],
    ];
    // Its deepest point is only climbed to: no disc grown on an edge has
    // its centre there.
    let round = [
        [1.71, -0.13],
        [1.55, 0.96],
        [0.94, 1.21],
        [0.30, 1.95],
        [-0.87, 1.80],
        [-1.54, 1.08],
        [-1.75, 0.15],
        [-1.78, -0.65],
        [-1.10, -1.29],
        [-0.32, -1.69],
        [0.53, -1.84],
        [1.12, -1.47],
        [1.80, -0.57],
    ]
    .map(|p: P| p.map(|x| x * 0.7));
    let wedges = [
        [[0.0, 0.0], [139.9, 0.0], [4.2, 3.8]],
        [[0.0, 0.0], [131.8, 0.0], [129.6, 3.9]],
    ];
    for e in EPS {
        for corners in [&star[..], &round, &wedges[0], &wedges[1]] {
            let shape = polygon(&corners.iter().map(|p| p.map(|x| x * e)).collect::<Vec<_>>());
            let (ccw, cw) = (shape.read(1.0, band(e)), shape.back().read(1.0, band(e)));
            assert_eq!(ccw, LoopWinding::Wound(Ok(NonzeroSign::Positive)), "{e:e}");
            assert_eq!(cw, LoopWinding::Wound(Ok(NonzeroSign::Negative)), "{e:e}");
        }
    }
}

/// **A loop with no point ε off every edge is turned over by a movement of
/// less than ε** ([`super::turn`], "What is asked"): each point of a
/// triangle goes to the centre of the largest disc that touches it there,
/// and a hair past.
#[test]
fn a_refused_triangle_is_turned_over_by_less_than_eps() {
    for corners in [
        [[0.0, 0.0], [3.4, 0.0], [1.7, 2.944]],
        [[0.0, 0.0], [90.0, 0.0], [2.0, 1.9]],
        [[0.0, 0.0], [5.0, 0.0], [4.0, 2.3]],
    ] {
        let shape = polygon(&corners);
        assert!(matches!(
            shape.read(1.0, band(1.0)),
            LoopWinding::Wound(Err(_))
        ));
        let mut moved = Vec::new();
        for i in 0..3 {
            let (a, b, c) = (corners[i], corners[(i + 1) % 3], corners[(i + 2) % 3]);
            let along = sub(b, a);
            let left = [-along[1] / norm(along), along[0] / norm(along)];
            for k in 0..200 {
                let s = f64::from(k) / 200.0;
                let p = [a[0] + along[0] * s, a[1] + along[1] * s];
                let to = |r: f64| [p[0] + left[0] * r, p[1] + left[1] * r];
                // The disc grows, never past the largest.
                let r = (0..200).fold(0.0, |r, _| {
                    (r + off(to(r), b, c).min(off(to(r), c, a))) * 0.5
                });
                assert!(r * 1.01 < 1.0, "{corners:?}: moved by {r}");
                moved.push(to(r * 1.01));
            }
        }
        assert!(area(&corners) > 0.0 && area(&moved) < 0.0, "{corners:?}");
    }
}

/// The sides of `corners`, a chord each.
fn chords(corners: &[P]) -> Vec<Side<'static, f64>> {
    let n = corners.len();
    let side = |i: usize| Side {
        name: named(i),
        from: at3(corners[i]),
        to: at3(corners[(i + 1) % n]),
        curve: None,
    };
    (0..n).map(side).collect()
}

/// **Each cycle past the first is charged a disc of ε** ([`super::turn`],
/// "How it is read"): a region with two holes no wider than a needle's
/// point, whose edges to them are run both ways and left out. Every point
/// of it stands within ε of its border or of a hole, and its area is past
/// `ε·P` all the same.
#[test]
fn an_edge_left_out_is_charged_a_disc() {
    // The union of two discs of 2 ε, their centres 1.2 ε apart, and shrunk
    // until no point stands ε off.
    let scale = 0.94;
    let half = 0.6;
    let open = f64::acos(half / 2.0);
    let mut outer = Vec::new();
    for (side, turn) in [(1.0, 0.0), (-1.0, core::f64::consts::PI)] {
        for k in 0..96 {
            let t = turn - (core::f64::consts::PI - open)
                + 2.0 * (core::f64::consts::PI - open) * f64::from(k) / 96.0;
            outer.push([scale * (side * half + 2.0 * t.cos()), scale * 2.0 * t.sin()]);
        }
    }
    let mut sides = chords(&outer);
    for x in [-half * scale, half * scale] {
        let t = 1e-3;
        sides.extend(chords(&[[x, 0.0], [x, t], [x + t, 0.0]]));
    }
    // It is a region whose area is past what one cycle is charged.
    let one = Body::winding_of(Ok((sides.clone(), 0)), Vec3::unit_z(), band(1.0));
    assert_eq!(one, LoopWinding::Wound(Ok(NonzeroSign::Positive)));
    let read = Body::winding_of(Ok((sides, 2)), Vec3::unit_z(), band(1.0));
    assert!(matches!(read, LoopWinding::Wound(Err(_))), "{read:?}");
}

/// **A pocket is looked for from more edges than a few**: a corridor of 200
/// edges 0.3 ε wide, with one pocket 20 ε across at none of every
/// thirteenth.
#[test]
fn a_pocket_among_many_edges_is_found() {
    let e = 1e-9;
    let (n, wide) = (100, 0.3 * e);
    let x = |k: usize| k as f64 / f64::from(n);
    let mut corners: Vec<P> = (0..=n as usize).map(|k| [x(k), 0.0]).collect();
    for k in (0..=n as usize).rev() {
        corners.push([x(k), wide]);
        if k == 51 {
            let left = 0.505;
            corners.extend(
                [[20.0, 0.0], [20.0, 20.0], [0.0, 20.0], [0.0, 0.0]]
                    .map(|[u, v]| [left + u * e, wide + v * e]),
            );
        }
    }
    let first = corners.iter().position(|p| p[1] > 1.1 * wide).unwrap() - 1;
    let step = corners.len().div_ceil(16);
    assert!((first..first + 3).all(|k| k % step != 0), "{first} {step}");
    assert_eq!(
        polygon(&corners).read(1.0, band(e)),
        LoopWinding::Wound(Ok(NonzeroSign::Positive))
    );
}

/// **A curved edge runs from vertex to vertex, whatever its carrier's ends
/// are off them**: a circle of 1.25 ε cut in twelve, each arc short of its
/// vertices by a share of ε, with a narrow spike whose length keeps the
/// area from answering. The arcs alone are seen under less than half a turn
/// from the centre.
#[test]
fn a_curved_edge_is_joined_to_its_vertices() {
    for e in EPS {
        let step = core::f64::consts::TAU / 12.0;
        let r = 1.25 * e;
        let circle = Curve3::circle(
            at3([0.0, 0.0]),
            Vec3::unit_z(),
            geom_core::Size::fixture(r),
            Vec3::unit_x(),
        );
        let on = |t: f64| [r * t.cos(), r * t.sin()];
        let mut run = vec![(on(0.0), None), ([100.0 * e, 0.0], None)];
        run.extend((0..12).map(|k| {
            let t = f64::from(k) * step;
            let corner = on(if k == 0 { 0.05 } else { t });
            let span = (t + 0.3 * step, t + 0.7 * step);
            (corner, Some((circle.clone(), span, true)))
        }));
        let shape = Loop(run);
        for (got, want) in answers(&shape, band(e)) {
            assert_eq!(got, LoopWinding::Wound(Ok(want)), "ε {e:e}");
        }
    }
}

/// **A closed edge alone is measured against its own far side**: an ellipse
/// 1 m by `b`, whose centre stands `b` off it, `b` from 1.05 ε up; and one
/// of 0.9 ε is refused, naming that edge twice.
#[test]
fn a_thin_closed_edge_is_read_off_its_own_centre() {
    for e in EPS {
        let read = |b: f64| {
            let ellipse = Curve3::Ellipse(geom::Ellipse::new(
                geom::Frame::new(at3([0.0, 0.0]), Vec3::unit_z(), Vec3::unit_x()),
                geom_core::Size::fixture(1.0),
                geom_core::Size::fixture(b * e),
            ));
            let whole = (0.0, core::f64::consts::TAU);
            Body::closed_curve_winding((&ellipse, whole), Vec3::unit_z(), band(e))
        };
        for b in [1.05, 1.2, 1.35, 1.6, 2.0] {
            let turn = LoopWinding::Wound(Ok(NonzeroSign::Positive));
            assert_eq!(read(b), turn, "ε {e:e}: {b} ε");
        }
        let thin = read(0.9);
        let alone = LoopTurnWhy::Together([LoopTurnEdge::Closing; 2]);
        assert!(
            matches!(thin, LoopWinding::Wound(Err(unread)) if unread.why == alone),
            "ε {e:e}: {thin:?}"
        );
    }
}

/// **What the search misses today**
/// (`work/scalar/the-search-for-a-loops-point-misses-pockets-and-moves-with-the-first-edge.md`):
/// four corridors 1.9 ε wide that meet, where the middle stands 1.34 ε off
/// every edge. The rule owes a reading. Whoever builds a search that misses
/// none turns this row round.
#[test]
fn a_pocket_where_corridors_meet_is_not_found_yet() {
    let (half, long) = (0.95, 4000.0);
    let corners = [
        [half, -half],
        [long, -half],
        [long, half],
        [half, half],
        [half, long],
        [-half, long],
        [-half, half],
        [-long, half],
        [-long, -half],
        [-half, -half],
        [-half, -long],
        [half, -long],
    ];
    let clear = (0..12)
        .map(|i| off([0.0, 0.0], corners[i], corners[(i + 1) % 12]))
        .fold(f64::MAX, f64::min);
    assert!(clear > 1.3, "{clear}");
    let read = polygon(&corners).read(1.0, band(1.0));
    assert!(matches!(read, LoopWinding::Wound(Err(_))), "{read:?}");
}

/// **Every door says why a turn is not read, in one spelling**: two edges
/// that come near, a loop with no point clear of its edges though they
/// stand apart, or one that crosses itself, which no user can move.
#[test]
fn each_reason_has_one_subject_and_its_own_ending() {
    use geom_brep::recourse::{ReadAt, Reading};
    let gap = geom_core::Decide::sign_within(3e-9_f64, band(1e-9))
        .unwrap_err()
        .named(geom_core::test_support::StandIn::Reading.erased());
    let written = |why, lever| {
        LoopTurnUnread { why, gap }
            .written(lever, Some(ReadAt::Run(Reading::Build)))
            .to_string()
    };
    let near = LoopTurnWhy::Together([LoopTurnEdge::Closing; 2]);
    for (why, own) in [
        (near, "Recourse: move those two edges clearly apart"),
        (LoopTurnWhy::Thin, "Recourse: make the loop wider"),
    ] {
        assert!(written(why, None).contains(own), "{}", written(why, None));
        let door = written(why, Some("move the plane"));
        assert!(door.ends_with("Recourse: move the plane"), "{door}");
        assert!(door.starts_with(why.subject()), "{door}");
    }
    for lever in [None, Some("move the plane")] {
        let crosses = written(LoopTurnWhy::Crosses, lever);
        assert!(
            crosses.contains("crosses itself")
                && crosses.ends_with(geom_core::KERNEL_DEFECT_ENDING),
            "{crosses}"
        );
    }
}
