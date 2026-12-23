//! **The planar loop reader's own rows** ([`super::turn`]): the shapes it
//! reads and refuses at each scale of ε, and its promise, that no movement
//! by less than ε turns over a loop it reads.

use super::turn::{LOOP_TURN, LoopTurnEdge};
use super::*;
use geom_core::k_stats::{Bracket, Role};
use geom_core::lift::Stated;
use geom_core::{Band, Interval, Point3};
use slotmap::KeyData;
use test_utils::fuzz::{self, Rng};

const EPS: [f64; 3] = [1e-6, 1e-9, 1e-12];

type P = [f64; 2];

fn band(eps: f64) -> Band {
    Band::new(eps, 10.0 * eps).unwrap()
}

fn sub(a: P, b: P) -> P {
    [a[0] - b[0], a[1] - b[1]]
}

fn cross(a: P, b: P) -> f64 {
    a[0] * b[1] - a[1] * b[0]
}

fn norm(a: P) -> f64 {
    a[0].hypot(a[1])
}

fn at3([x, y]: P) -> Point3<f64> {
    Point3::new(x, y, 0.0)
}

/// An edge as built: its curve, the stretch, and whether the loop runs it
/// forward; `None` for a chord.
type Arc = Option<(Curve3<f64>, (f64, f64), bool)>;

/// A loop in `z = 0`: each corner and the edge that leaves it.
#[derive(Clone, Debug)]
struct Loop(Vec<(P, Arc)>);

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
                curve: curves[i].as_ref().map(|(c, s, fwd)| ((c, *s), *fwd)),
            })
            .collect();
        Body::winding_of((sides, 0), (Vec3::unit_z() * normal).map(lift), band)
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
fn named(i: usize) -> LoopTurnEdge {
    LoopTurnEdge::Edge(KeyData::from_ffi(i as u64 + 1).into())
}

/// Twice the signed area of a polygon.
fn area(poly: &[P]) -> f64 {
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
                let same =
                    |[p, q]: [LoopTurnEdge; 2]| unread.edges == [p, q] || unread.edges == [q, p];
                assert!(same(want), "ε {e:e}: {name}: {unread:?}");
                assert!(!unread.crosses, "ε {e:e}: {name}");
                assert_eq!(unread.touching(), gap == 0.0, "ε {e:e}: {name}: {unread:?}");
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

/// **A loop that crosses itself has no turn to read**: a figure of eight
/// whose two lobes run opposite ways, alike or not, unless one is past
/// what the other and the movement can take back.
#[test]
fn a_figure_of_eight_is_refused_as_crossing_itself() {
    let eight = |right: f64| polygon(&[[-1.0, -1.0], [right, right], [right, -right], [-1.0, 1.0]]);
    for right in [1.0, 1.0 + 1e-10] {
        let LoopWinding::Wound(Err(unread)) = eight(right).read(1.0, band(1e-9)) else {
            panic!("{right}: read");
        };
        assert!(unread.crosses, "{right}: {unread:?}");
    }
}

/// **The node's record holds the turn once**, whichever attempt read it,
/// and every other verdict of it is a check: a loop read off a point, and
/// one read off its area.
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
        let turns = log.verdicts.iter().filter(|v| v.predicate == LOOP_TURN);
        assert_eq!(turns.count(), 1, "{name}");
        assert!(log.escalations.is_empty(), "{name}: {:?}", log.escalations);
        assert!(
            log.verdicts
                .iter()
                .all(|v| v.predicate == LOOP_TURN || v.role == Role::Check),
            "{name}: {:?}",
            log.verdicts
        );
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

/// Whether the moved `poly` still turns the way it did, counter-clockwise:
/// by its area, or by a point it winds round. The points are tried all the
/// way across the loop as it stood, from the middle of each of its edges to
/// the next one it meets.
fn still_turns(poly: &[P], stood: &[P]) -> bool {
    if area(poly) > 0.0 {
        return true;
    }
    let n = stood.len();
    (0..n).any(|i| {
        let (a, b) = (stood[i], stood[(i + 1) % n]);
        let d = sub(b, a);
        let len = norm(d);
        if len == 0.0 {
            return false;
        }
        let m = [(a[0] + b[0]) * 0.5, (a[1] + b[1]) * 0.5];
        let inward = [-d[1] / len, d[0] / len];
        // Where the ray from `m` meets another edge, as a distance along it.
        let across = (0..n)
            .filter(|&k| k != i)
            .filter_map(|k| {
                let (p, q) = (sub(stood[k], m), sub(stood[(k + 1) % n], m));
                let side = |v: P| inward[0] * v[1] - inward[1] * v[0];
                let along = |v: P| inward[0] * v[0] + inward[1] * v[1];
                let (sp, sq) = (side(p), side(q));
                (sp * sq <= 0.0 && sp != sq)
                    .then(|| (along(p) * sq - along(q) * sp) / (sq - sp))
                    .filter(|&t| t > 0.0)
            })
            .fold(f64::INFINITY, f64::min);
        across.is_finite()
            && (1..40).any(|s| {
                let t = across * f64::from(s) / 40.0;
                winds(poly, [m[0] + inward[0] * t, m[1] + inward[1] * t]) > 0.0
            })
    })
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
fn thin_loop(rng: &mut Rng, e: f64) -> Loop {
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
            // Star-shaped about the origin, so it is simple.
            let n = 3 + rng.below(5);
            let round = core::f64::consts::TAU / n as f64;
            let corners: Vec<P> = (0..n)
                .map(|i| {
                    let (t, r) = ((i as f64 + 0.8 * rng.unit()) * round, w(rng));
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
        let stood = shape.sampled(24);
        for k in 0..6 {
            let to = moved(&mut rng, &stood, e, k == 0);
            assert!(
                still_turns(&to, &stood),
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
