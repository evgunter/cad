//! Review rows of the planar loop reader ([`super::turn`]): loops that
//! hold a point well past ε from every edge and are refused all the same,
//! a reading that moves with the edge the loop is started from, and what a
//! loop read off a point alone costs.

use super::turn::{LoopTurnEdge, Side};
use super::*;
use geom_core::{Band, NonzeroSign, Point3};
use slotmap::KeyData;

type P = [f64; 2];

fn band(e: f64) -> Band {
    Band::new(e, 10.0 * e).unwrap()
}

fn sub(a: P, b: P) -> P {
    [a[0] - b[0], a[1] - b[1]]
}

fn cross(a: P, b: P) -> f64 {
    a[0] * b[1] - a[1] * b[0]
}

/// The reader's answer for a polygon in `z = 0` about `+z`.
fn read(poly: &[P], band: Band) -> LoopWinding {
    let n = poly.len();
    let at = |i: usize| Point3::new(poly[i % n][0], poly[i % n][1], 0.0);
    let sides = (0..n)
        .map(|i| Side {
            name: LoopTurnEdge::Edge(KeyData::from_ffi(i as u64 + 1).into()),
            from: at(i),
            to: at(i + 1),
            curve: None,
        })
        .collect();
    Body::<f64>::winding_of((sides, 0), Vec3::unit_z(), band)
}

/// How far `q` stands from the nearest edge of `poly`.
fn clearance(poly: &[P], q: P) -> f64 {
    let n = poly.len();
    (0..n)
        .map(|i| {
            let (a, b) = (poly[i], poly[(i + 1) % n]);
            let (d, r) = (sub(b, a), sub(q, a));
            let len2 = d[0] * d[0] + d[1] * d[1];
            let s = ((r[0] * d[0] + r[1] * d[1]) / len2).clamp(0.0, 1.0);
            let off = sub(r, [d[0] * s, d[1] * s]);
            off[0].hypot(off[1])
        })
        .fold(f64::INFINITY, f64::min)
}

/// How many times `poly` winds round `q`.
fn winds(poly: &[P], q: P) -> f64 {
    let n = poly.len();
    let turn: f64 = (0..n)
        .map(|i| {
            let (a, b) = (sub(poly[i], q), sub(poly[(i + 1) % n], q));
            cross(a, b).atan2(a[0] * b[0] + a[1] * b[1])
        })
        .sum();
    (turn / core::f64::consts::TAU).round()
}

/// Twice the area over the length: the mean width that the base held
/// against the band.
fn mean_width(poly: &[P]) -> f64 {
    let n = poly.len();
    let twice: f64 = (0..n)
        .map(|i| cross(sub(poly[i], poly[0]), sub(poly[(i + 1) % n], poly[0])))
        .sum();
    let length: f64 = (0..n)
        .map(|i| {
            let d = sub(poly[(i + 1) % n], poly[i]);
            d[0].hypot(d[1])
        })
        .sum();
    twice / length
}

/// `n` corridors `w` wide and `len` long that meet in one pocket, a
/// regular polygon whose sides are the corridors' mouths. Counterclockwise.
/// The pocket's centre stands `w / (2 sin(π/n))` from every edge.
fn sun(n: usize, w: f64, len: f64) -> Vec<P> {
    let step = core::f64::consts::TAU / n as f64;
    let radius = w / (2.0 * (step * 0.5).sin());
    let mut out = Vec::new();
    for k in 0..n {
        let mid = step * k as f64;
        let (lo, hi) = (mid - step * 0.5, mid + step * 0.5);
        let a = [radius * lo.cos(), radius * lo.sin()];
        let b = [radius * hi.cos(), radius * hi.sin()];
        let far = [len * mid.cos(), len * mid.sin()];
        out.extend([
            a,
            [a[0] + far[0], a[1] + far[1]],
            [b[0] + far[0], b[1] + far[1]],
        ]);
    }
    out
}

/// A strip `w` high from `x = 0` to `x = 1`, each long side in `cuts`
/// edges, with a square pocket of side `s` standing on the top side over
/// the stretch of the top side's edge `at` (counted from the right end).
/// Counterclockwise from the origin. The pocket's own three edges are
/// `cuts + 2 + at ..= cuts + 4 + at`.
fn strip_with_pocket(w: f64, cuts: usize, at: usize, s: f64) -> (Vec<P>, P) {
    let mut out = Vec::new();
    for k in 0..cuts {
        out.push([k as f64 / cuts as f64, 0.0]);
    }
    out.push([1.0, 0.0]);
    let mut centre = [0.0, 0.0];
    for k in 0..cuts {
        let x = 1.0 - k as f64 / cuts as f64;
        out.push([x, w]);
        if k == at {
            let left = x - 0.5 / cuts as f64 - s * 0.5;
            // The top side runs leftwards: the pocket's right wall first.
            out.extend([[left + s, w], [left + s, w + s], [left, w + s], [left, w]]);
            centre = [left + s * 0.5, w + s * 0.5];
        }
    }
    out.push([0.0, w]);
    (out, centre)
}

/// **A loop that holds a point far past ε from every edge is refused**,
/// where its pocket lies at the corners of long edges: `n` corridors 1.9 ε
/// wide meeting in one pocket. The pocket's centre stands 1.34 ε off every
/// edge for four corridors, 3.7 ε for twelve and 12 ε for forty, so no
/// movement by less than ε turns any of them over, and the rule owes each
/// a reading. The points beside the edges' middles and the discs at the
/// eighths all lie in a corridor, whose ridge the climb does not leave.
#[test]
fn review_q_corridors_meeting_in_a_pocket_are_refused_whatever_the_pocket_holds() {
    let mut refused = Vec::new();
    for e in [1e-6, 1e-9, 1e-12] {
        for n in [4, 6, 12, 40] {
            let poly = sun(n, 1.9 * e, 4000.0 * e);
            let deep = clearance(&poly, [0.0, 0.0]) / e;
            assert!(deep > 1.3 && winds(&poly, [0.0, 0.0]) == 1.0, "{n}: {deep}");
            let got = read(&poly, band(e));
            eprintln!(
                "REVIEW-Q sun ε {e:e} n {n}: a point {deep:.2} ε off every edge, mean width {:.2} ε: {}",
                mean_width(&poly) / e,
                match &got {
                    LoopWinding::Wound(Ok(turn)) => format!("read {turn:?}"),
                    LoopWinding::Wound(Err(unread)) => format!(
                        "REFUSED, naming {:?}, crosses {}",
                        unread.edges, unread.crosses
                    ),
                    other => format!("{other:?}"),
                }
            );
            if got != LoopWinding::Wound(Ok(NonzeroSign::Positive)) {
                refused.push(format!(
                    "ε {e:e}: {n} corridors, a point {deep:.2} ε off every edge"
                ));
            }
        }
        // A star of `points` narrow points: its centre stands `inner` off
        // every edge, since each edge's nearest point to it is a corner.
        for (points, inner) in [(5_usize, 1.9), (5, 5.0), (40, 12.0)] {
            let poly: Vec<P> = (0..2 * points)
                .map(|k| {
                    let r = if k % 2 == 0 { 1.0 } else { inner * e };
                    let a = core::f64::consts::PI * k as f64 / points as f64;
                    [r * a.cos(), r * a.sin()]
                })
                .collect();
            let deep = clearance(&poly, [0.0, 0.0]) / e;
            assert!(
                deep > 0.99 * inner && winds(&poly, [0.0, 0.0]) == 1.0,
                "{deep}"
            );
            let got = read(&poly, band(e));
            eprintln!(
                "REVIEW-Q star ε {e:e} points {points}: a point {deep:.2} ε off every edge, mean width {:.2} ε: read {}",
                mean_width(&poly) / e,
                matches!(got, LoopWinding::Wound(Ok(NonzeroSign::Positive)))
            );
            if got != LoopWinding::Wound(Ok(NonzeroSign::Positive)) {
                refused.push(format!(
                    "ε {e:e}: a star of {points} points, a point {deep:.2} ε off every edge"
                ));
            }
        }
    }
    // What the rule owes. It is not what the head does.
    assert!(
        refused.is_empty(),
        "refused, each with a point no movement carries the loop over:\n{}",
        refused.join("\n")
    );
}

/// **A loop of more than 256 edges is read or refused by which edge it is
/// started from.** A strip 1.5 ε wide with one square pocket 20 ε across
/// (a point 10 ε off every edge) on an edge that is looked from, and the
/// same loop started one edge on.
#[test]
fn review_q_a_reading_does_not_move_with_the_edge_a_loop_starts_from() {
    let e = 1e-9;
    let (poly, centre) = strip_with_pocket(1.5 * e, 500, 250, 20.0 * e);
    assert!(clearance(&poly, centre) / e > 9.9 && winds(&poly, centre) == 1.0);
    let n = poly.len();
    let mut answers = Vec::new();
    for start in 0..8 {
        let turned: Vec<P> = (0..n).map(|i| poly[(i + start) % n]).collect();
        let got = matches!(
            read(&turned, band(e)),
            LoopWinding::Wound(Ok(NonzeroSign::Positive))
        );
        eprintln!("REVIEW-Q start {start}: read {got}");
        answers.push(got);
    }
    assert!(
        answers.iter().all(|&a| a == answers[0]),
        "one loop, started from eight edges in turn: read {answers:?}"
    );
    assert!(
        answers[0],
        "a point 10 ε off every edge, and no start reads it"
    );
}

/// **What a loop read off a point alone costs**: a wide end with a thin
/// tail of `edges` edges is read, and only after every look and every
/// disc, since a point is noted and not believed where the area does not
/// vouch for it.
#[test]
fn review_q_cost_of_a_loop_read_off_a_point_alone() {
    let e = 1e-9;
    for edges in [400_usize, 4000] {
        let half = edges / 2;
        // A square 40 ε across at the left, a tail 0.3 ε high to x = 1.
        let mut poly = vec![[-40.0 * e, -20.0 * e], [0.0, -20.0 * e], [0.0, 0.0]];
        poly.extend((1..=half).map(|k| [k as f64 / half as f64, 0.0]));
        poly.extend((0..=half).rev().map(|k| [k as f64 / half as f64, 0.3 * e]));
        poly.extend([[0.0, 20.0 * e], [-40.0 * e, 20.0 * e]]);
        let wide = [
            [-40.0 * e, -20.0 * e],
            [1.0, -20.0 * e],
            [1.0, 20.0 * e],
            [-40.0 * e, 20.0 * e],
        ];
        for (name, loop_) in [("thin tail", &poly[..]), ("as wide all along", &wide[..])] {
            let started = std::time::Instant::now();
            let got = read(loop_, band(e));
            eprintln!(
                "REVIEW-Q cost {name}, {} edges: {:?} in {:.3} s",
                loop_.len(),
                got,
                started.elapsed().as_secs_f64()
            );
            assert_eq!(got, LoopWinding::Wound(Ok(NonzeroSign::Positive)));
        }
    }
}

/// **A loop that nothing reads**: a zigzag strip 1.5 ε wide.
#[test]
fn review_q_cost_of_a_loop_that_nothing_reads() {
    let e = 1e-9;
    for edges in [400_usize, 4000] {
        let half = edges / 2;
        let rise = |k: usize| if k % 2 == 0 { 0.0 } else { 3.0 * e };
        let mut poly: Vec<P> = (0..half)
            .map(|k| [k as f64 / half as f64, rise(k)])
            .collect();
        poly.extend(
            (0..half)
                .rev()
                .map(|k| [k as f64 / half as f64, rise(k) + 1.5 * e]),
        );
        let started = std::time::Instant::now();
        let got = read(&poly, band(e));
        eprintln!(
            "REVIEW-Q cost unread zigzag, {} edges: read {} in {:.3} s",
            poly.len(),
            matches!(got, LoopWinding::Wound(Ok(_))),
            started.elapsed().as_secs_f64()
        );
        assert!(matches!(got, LoopWinding::Wound(Err(_))), "{got:?}");
    }
}

/// **Shapes of my own that the rule owes a reading, and that are read**:
/// a comb, a star with narrow points, a small
/// triangle 10⁶ m from the origin. Both ways round.
#[test]
fn review_q_shapes_that_are_read() {
    for e in [1e-6, 1e-9, 1e-12] {
        // A spine and `teeth` teeth, each `w` wide, the teeth `w` apart.
        let comb = |w: f64, teeth: usize| {
            let mut poly = vec![[0.0, 0.0]];
            let long = 2.0 * w * teeth as f64;
            poly.push([long, 0.0]);
            poly.push([long, w]);
            for k in (0..teeth).rev() {
                let x = 2.0 * w * k as f64;
                poly.extend([[x + w, w], [x + w, 40.0 * w], [x, 40.0 * w], [x, w]]);
            }
            poly.dedup();
            poly
        };
        let star = |points: usize, inner: f64, outer: f64| -> Vec<P> {
            (0..2 * points)
                .map(|k| {
                    let r = if k % 2 == 0 { outer } else { inner };
                    let a = core::f64::consts::PI * k as f64 / points as f64;
                    [r * a.cos(), r * a.sin()]
                })
                .collect()
        };
        let far = 1.0e6 * (e / 1e-9);
        let shapes: Vec<(&str, Vec<P>)> = vec![
            ("a comb 3 ε wide", comb(3.0 * e, 60)),
            ("a comb 2.2 ε wide", comb(2.2 * e, 60)),
            (
                "a star of five points, its centre 40 ε off",
                star(5, 40.0 * e, 3000.0 * e),
            ),
            (
                "a triangle of 40 ε far from the origin",
                vec![[far, far], [far + 40.0 * e, far], [far, far + 40.0 * e]],
            ),
        ];
        for (name, poly) in shapes {
            let back: Vec<P> = poly.iter().rev().copied().collect();
            let (got, got_back) = (read(&poly, band(e)), read(&back, band(e)));
            eprintln!(
                "REVIEW-Q read ε {e:e} {name} ({} edges, mean width {:.2} ε): {} / {}",
                poly.len(),
                mean_width(&poly) / e,
                matches!(got, LoopWinding::Wound(Ok(NonzeroSign::Positive))),
                matches!(got_back, LoopWinding::Wound(Ok(NonzeroSign::Negative))),
            );
            assert!(
                !matches!(got, LoopWinding::Wound(Ok(NonzeroSign::Negative)))
                    && !matches!(got_back, LoopWinding::Wound(Ok(NonzeroSign::Positive))),
                "ε {e:e}: {name} read the wrong way: {got:?} {got_back:?}"
            );
        }
    }
}
