//! Reviewer's probes of PR 10881, one file compiled into both trees
//! (`mod probe;` beside `mod spline_rows;` in `loop_winding.rs`).
use super::*;
use core::f64::consts::{PI, TAU};
use geom::{NurbsCurve3, PeriodicNurbs3};
use geom_brep::props::{SegmentKind, SegmentQ, segment_kind};
use geom_core::interval::Interval;
use geom_core::interval::certification::Certification;
use geom_core::k_stats::Bracket;
use geom_core::spline::{KnotVector, Knots};
use geom_core::test_support::RawEnds as _;
use geom_core::{Band, Point3, Tol};
use std::fmt::Write as _;

/// xorshift, so that both trees draw the same loops.
pub(super) struct Rng(pub(super) u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    pub(super) fn u(&mut self) -> f64 {
        (self.next() >> 11) as f64 / (1u64 << 53) as f64
    }
    fn r(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * self.u()
    }
    fn n(&mut self, a: usize, b: usize) -> usize {
        a + (self.next() % (b - a + 1) as u64) as usize
    }
}

fn nurbs(knots: Vec<f64>, d: usize, pts: Vec<Point3<f64>>, w: Vec<f64>) -> Curve3<f64> {
    Curve3::Nurbs(std::sync::Arc::new(
        NurbsCurve3::new(Knots::from(KnotVector::clamped(knots, d).unwrap()), pts, w).unwrap(),
    ))
}

/// A wavy spline from `a` to `b`: `d` its degree, `spans` its spans.
fn wavy(g: &mut Rng, a: [f64; 2], b: [f64; 2], amp: f64, wmax: f64, off: f64) -> Curve3<f64> {
    let d = g.n(1, 7);
    let spans = g.n(1, 4);
    let n = d + spans;
    let mut knots = vec![0.0; d + 1];
    for i in 1..spans {
        knots.push((i as f64 + g.r(-0.3, 0.3)) / spans as f64);
    }
    knots.extend(vec![1.0; d + 1]);
    let pts = (0..n)
        .map(|i| {
            let x = i as f64 / (n - 1) as f64;
            let in_ = if i == 0 || i == n - 1 { 0.0 } else { amp };
            Point3::new(
                a[0] + (b[0] - a[0]) * x + g.r(-in_, in_),
                a[1] + (b[1] - a[1]) * x + g.r(-in_, in_),
                g.r(-off, off),
            )
        })
        .collect();
    let w = (0..n).map(|_| wmax.powf(g.r(-1.0, 1.0))).collect();
    nurbs(knots, d, pts, w)
}

fn periodic(g: &mut Rng, n: usize, r: f64, wob: f64) -> Curve3<f64> {
    let pts: Vec<_> = (0..n)
        .map(|i| {
            let th = TAU * (i as f64 + g.r(-0.2, 0.2)) / n as f64;
            let r = r * (1.0 + g.r(-wob, wob));
            Point3::new(r * th.cos(), r * th.sin(), 0.0)
        })
        .collect();
    Curve3::Periodic(std::sync::Arc::new(PeriodicNurbs3::interpolate(&pts).unwrap()))
}

/// An oval in the plane z = 0.
fn oval(big: f64, r: f64, d: f64) -> Curve3<f64> {
    Curve3::Spiric {
        frame: geom::Frame::new(Point3::new(0.0, 0.0, -d), Vec3::unit_y(), Vec3::unit_z()),
        ring: geom::RingTorus::fixture(big, r, Tol::witness()),
        offset: d,
    }
}

fn lift(c: &Curve3<f64>) -> Curve3<Interval> {
    c.fixture_at(geom_core::lift::Stated(Interval::from_certified))
}

/// Twice the vector area between the arc and its chord, independent of the
/// enclosure: polygons between breaks, extrapolated twice.
fn polygon(c: &Curve3<f64>, breaks: &[f64]) -> (Vec3<f64>, f64) {
    let p0 = c.eval(breaks[0]);
    let mut tot = Vec3::zero();
    let mut len = 0.0;
    for w in breaks.windows(2) {
        let at = |n: usize, k: usize| {
            c.eval(w[0] + (w[1] - w[0]) * (k as f64 / n as f64))
        };
        let poly = |n: usize| {
            (0..n)
                .map(|k| (at(n, k) - p0).cross(at(n, k + 1) - p0))
                .fold(Vec3::zero(), |a, b| a + b)
        };
        let (a, b, e) = (poly(200), poly(400), poly(800));
        let (x, y) = ((b * 4.0 - a) / 3.0, (e * 4.0 - b) / 3.0);
        tot = tot + (y * 16.0 - x) / 15.0;
        len += (0..800).map(|k| (at(800, k + 1) - at(800, k)).norm()).sum::<f64>();
    }
    (tot, len)
}

fn breaks_of(c: &Curve3<f64>, (a, b): (f64, f64)) -> Vec<f64> {
    let mut out = vec![a];
    let ks: Vec<f64> = match c {
        Curve3::Nurbs(n) => n.knot_values().values().to_vec(),
        Curve3::Periodic(p) => p
            .turn_breaks()
            .iter()
            .flat_map(|k| (-3..4).map(move |j| k + p.period() * f64::from(j)))
            .collect(),
        _ => (1..8).map(|k| a + (b - a) * f64::from(k) / 8.0).collect(),
    };
    let mut ks: Vec<_> = ks.into_iter().filter(|&k| a < k && k < b).collect();
    ks.sort_by(f64::total_cmp);
    ks.dedup();
    out.extend(ks);
    out.push(b);
    out
}

/// Claim 1: every enclosure, coarse ones first, holds the area.
#[test]
fn probe_enclosures_hold() {
    let mut g = Rng(0x9e37_79b9_7f4a_7c15);
    // per kind: arcs, per count: has a term, bounded; tightest share
    let mut stats = std::collections::BTreeMap::<String, [[usize; 3]; 5]>::new();
    let mut tight = std::collections::BTreeMap::<String, [f64; 5]>::new();
    let mut bad = Vec::new();
    for i in 0..3000 {
        let (kind, c, span) = match i % 5 {
            0 | 1 => {
                let w = if i % 2 == 0 { 1.5 } else { 12.0 };
                let amp = g.r(0.0, 0.8);
                let c = wavy(&mut g, [0.0, 0.0], [1.0, 0.3], amp, w, 0.1);
                let (a, b) = (g.r(0.0, 0.5), g.r(0.5, 1.0));
                let span = if g.u() < 0.5 { (0.0, 1.0) } else { (a, b) };
                (format!("nurbs w{w}"), c, span)
            }
            2 => {
                let c = wavy(&mut g, [0.0, 0.0], [1.0, 0.3], 0.5, 1.0, 0.1);
                (format!("poly"), c, (0.0, 1.0))
            }
            3 => {
                let n = g.n(4, 14);
                let c = periodic(&mut g, n, 1.0, 0.2);
                // whole turns, seam crossings and turns away from the base
                let a = g.r(-2.0, 2.0);
                let b = if g.u() < 0.3 { a + 1.0 } else { a + g.r(0.05, 0.999) };
                ("periodic".into(), c, (a, if b - a > 1.0 { a.next_down() + 1.0 } else { b }))
            }
            _ => {
                let r = g.r(0.05, 0.9);
                let d = if g.u() < 0.3 { (1.0 - r) * (1.0 - 10f64.powf(-g.r(0.5, 6.0))) }
                    else if g.u() < 0.3 { g.r(1.0 - r, 1.0 + r) } else { g.r(-1.0, 1.0) * (1.0 - r) };
                let c = oval(1.0, r, d);
                // d past the hole: f is real on its own arc alone
                let reach = ((d.abs() - 1.0) / r).clamp(-1.0, 1.0).acos();
                let lim = if d.abs() > 1.0 - r { reach * 0.99 } else { PI };
                let (a, b) = if g.u() < 0.3 { (-lim, lim) } else { (g.r(-lim, 0.0), g.r(0.0, lim)) };
                ("spiric".into(), c, (a, b))
            }
        };
        let fwd = g.u() < 0.5;
        let lc = lift(&c);
        let iv = Interval::from_certified;
        let Some(q) = SegmentQ::of((&lc, (iv(span.0), iv(span.1))), fwd) else {
            stats.entry(format!("{kind} unbuilt")).or_default()[0][0] += 1;
            continue;
        };
        let (want, len) = polygon(&c, &breaks_of(&c, span));
        let want = if fwd { want } else { want * -1.0 };
        let want = [want.x, want.y, want.z];
        let st = stats.entry(kind.clone()).or_default();
        let ti = tight.entry(kind.clone()).or_insert([f64::INFINITY; 5]);
        let mut fine: Option<[Interval; 3]> = None;
        for (j, pieces) in [256, 1, 2, 4, 16].into_iter().enumerate() {
            st[j][0] += 1;
            let Ok(Some(t)) = q.term(pieces) else { continue };
            st[j][1] += 1;
            let got = [t.bulge.x, t.bulge.y, t.bulge.z];
            if got.iter().all(|x| x.is_certified()) {
                st[j][2] += 1;
            } else {
                // an uncertified term must not be able to settle a turn
                let m = geom_core::k_stats::choose(
                    turn::LoopTurnRead::EnclosureRefine,
                    geom_core::Margin::sign_of(got[2] + iv(1e300)),
                    CHOICES,
                );
                if m == geom_core::k_stats::Pick::Positive {
                    bad.push(format!("{i} {kind} {pieces}: uncertified yet picked {got:?}"));
                }
                continue;
            }
            for k in 0..3 {
                let tol = 1e-8;
                if !(got[k].lo() - tol <= want[k] && want[k] <= got[k].hi() + tol) {
                    bad.push(format!("{i} {kind} {span:?} fwd {fwd} {pieces} comp {k}: {:?} want {}", got[k], want[k]));
                }
                if let Some(f) = &fine {
                    if !(got[k].lo() <= f[k].hi() && f[k].lo() <= got[k].hi()) {
                        bad.push(format!("{i} {kind} {pieces} comp {k} parts from the fine one"));
                    }
                }
            }
            ti[j] = ti[j].min(got[2].hi() - got[2].lo());
            if t.length.lo() + 1e-9 < len {
                bad.push(format!("{i} {kind} {pieces}: length {:?} under {len}", t.length));
            }
            if j == 0 {
                fine = Some(got);
            }
        }
    }
    for (k, s) in &stats {
        println!("{k}: [asked, term, certified] at 256,1,2,4,16: {s:?} tightest {:?}", tight.get(k));
    }
    assert!(bad.is_empty(), "{} bad\n{}", bad.len(), bad[..bad.len().min(20)].join("\n"));
}

type Step = (Point3<f64>, Option<(Curve3<f64>, (f64, f64), bool)>);

/// A loop of `family`, and the ε it is read at.
fn draw(g: &mut Rng, family: usize) -> (Vec<Step>, Point3<f64>, bool, f64) {
    let e = [1e-3, 1e-5, 1e-6, 1e-9][g.n(0, 3)];
    let gap = |g: &mut Rng, p: Point3<f64>, e: f64| {
        let k = if g.u() < 0.5 { 0.0 } else { 0.6 * e };
        Point3::new(p.x + g.r(-k, k), p.y + g.r(-k, k), p.z)
    };
    match family {
        // a polygon of wavy rational edges, crossing itself where they are wild
        0 | 1 => {
            let n = g.n(2, 5);
            let size = 10f64.powf(g.r(-1.0, 1.0)) * if g.u() < 0.5 { e * 30.0 } else { 1.0 };
            let c: Vec<[f64; 2]> = (0..n)
                .map(|i| {
                    let th = TAU * (i as f64 + g.r(-0.3, 0.3)) / n as f64;
                    [size * th.cos(), size * th.sin() * if family == 1 { g.r(0.0, 0.2) } else { 1.0 }]
                })
                .collect();
            let amp = size * [0.05, 0.3, 1.0][g.n(0, 2)];
            let steps: Vec<Step> = (0..n)
                .map(|i| {
                    let (a, b) = (c[i], c[(i + 1) % n]);
                    let p = gap(g, Point3::new(a[0], a[1], 0.0), e);
                    if g.u() < 0.25 && i > 0 {
                        return (p, None);
                    }
                    let fwd = g.u() < 0.5;
                    let (s, t) = if fwd { (a, b) } else { (b, a) };
                    (p, Some((wavy(g, s, t, amp, 3.0, 0.0), (0.0, 1.0), fwd)))
                })
                .collect();
            let first = steps[0].0;
            (steps, first, false, e)
        }
        // the lens of two conics, its width near ε
        2 => {
            let r = g.r(0.5, 3.0);
            let q = |w: f64| {
                nurbs(
                    vec![0., 0., 0., 1., 1., 1.],
                    2,
                    vec![Point3::new(r, 0., 0.), Point3::new(r, r, 0.), Point3::new(0., r, 0.)],
                    vec![1.0, w, 1.0],
                )
            };
            let e = e.min(1e-5);
            let w = core::f64::consts::FRAC_1_SQRT_2;
            let del = e * g.r(1.0, 12.0) / r * if g.u() < 0.2 { 100.0 } else { 1.0 };
            let (a, b) = (q(w), q(w + del));
            let (p, s) = (a.eval(0.0), a.eval(1.0));
            let (a, b) = if g.u() < 0.5 { (a, b) } else { (b, a) };
            let (p, s) = (gap(g, p, e * 0.3), gap(g, s, e * 0.3));
            (vec![(p, Some((a, (0.0, 1.0), true))), (s, Some((b, (0.0, 1.0), false)))], p, false, e)
        }
        // a spiric arc and its chord, whole ovals, ovals near the pinch
        3 | 4 => {
            let r = g.r(0.1, 0.9);
            let d = match g.n(0, 3) {
                0 => (1.0 - r) * (1.0 - 10f64.powf(-g.r(1.0, 7.0))),
                1 => 1.0 + r - 10f64.powf(-g.r(0.5, 3.0)) * r,
                2 => g.r(1.0 - r, 1.0 + r),
                _ => g.r(-1.0, 1.0) * (1.0 - r),
            };
            let c = oval(1.0, r, d);
            let lim = if d.abs() > 1.0 - r {
                ((d.abs() - 1.0) / r).clamp(-1.0, 1.0).acos() * (1.0 - 10f64.powf(-g.r(1.0, 4.0)))
            } else {
                PI
            };
            let mid = g.r(-0.8, 0.8) * lim;
            let h = (lim - mid.abs()) * if family == 4 { 10f64.powf(-g.r(0.0, 3.0)) } else { 1.0 };
            let (a, b) = if g.u() < 0.2 { (-lim, lim) } else { (mid - h, mid + h) };
            let fwd = g.u() < 0.5;
            let (s, t) = if fwd { (a, b) } else { (b, a) };
            let (p, q) = (gap(g, c.eval(s), e), gap(g, c.eval(t), e));
            (vec![(p, Some((c, (a, b), fwd)))], q, true, e)
        }
        // a strip along a spline, its width near 2ε
        5 => {
            let d = 2;
            let y = e * g.r(0.5, 8.0);
            let bend = g.r(0.0, 0.4);
            let w = g.r(0.5, 2.0);
            let arc = |y: f64| {
                nurbs(
                    vec![0., 0., 0., 1., 1., 1.],
                    d,
                    vec![Point3::new(0., y, 0.), Point3::new(0.5, y + bend, 0.), Point3::new(1., y, 0.)],
                    vec![1.0, w, 1.0],
                )
            };
            let (lo, hi) = (arc(0.0), arc(y));
            let ccw = g.u() < 0.5;
            let (a, b) = if ccw { (lo, hi) } else { (hi, lo) };
            let steps = vec![
                (a.eval(0.0), Some((a.clone(), (0.0, 1.0), true))),
                (a.eval(1.0), None),
                (b.eval(1.0), Some((b.clone(), (0.0, 1.0), false))),
            ];
            (steps, b.eval(0.0), true, e)
        }
        // one closed periodic cubic, or an arc of one and its chord
        _ => {
            let r = 10f64.powf(g.r(-1.0, 1.0)) * if g.u() < 0.5 { e * 5.0 } else { 1.0 };
            let n = g.n(4, 9);
            let c = periodic(g, n, r, 0.3);
            let a = g.r(-0.9, 0.9);
            let b = a + if g.u() < 0.4 { 1.0 - 1e-12 } else { g.r(0.1, 0.95) };
            let fwd = g.u() < 0.5;
            let (s, t) = if fwd { (a, b) } else { (b, a) };
            let (p, q) = (c.eval(s), c.eval(t));
            (vec![(p, Some((c, (a, b), fwd)))], q, true, e)
        }
    }
}

/// Claims 2 and 4: one line a loop, to be compared between the trees.
#[test]
fn probe_loops() {
    let each: usize = std::env::var("PROBE_N").ok().and_then(|n| n.parse().ok()).unwrap_or(60);
    let out: Vec<String> = std::thread::scope(|s| {
        let hs: Vec<_> = (0..4)
            .map(|job| {
                s.spawn(move || {
                    let mut out = String::new();
                    for i in (0..each * 7).filter(|i| i % 4 == job) {
                        let mut g = Rng(0x1234_5678_9abc_def1 ^ (i as u64 + 1).wrapping_mul(0x9e37_79b9_7f4a_7c15));
                        g.next();
                        let (steps, end, closes, e) = draw(&mut g, i % 7);
                        let band = Band::linear_at(Tol::witness(), e).unwrap();
                        let st: Vec<_> = steps
                            .iter()
                            .map(|(p, c)| (*p, c.as_ref().map(|(c, s, f)| ((c, *s), *f))))
                            .collect();
                        let kind = st.iter().any(|(_, c)| {
                            c.is_some_and(|((c, _), _)| segment_kind(c) == SegmentKind::Enclosed)
                        });
                        let b = Bracket::open();
                        let t = std::time::Instant::now();
                        let w = wind_steps(&st, end, closes, Vec3::unit_z(), band);
                        let ms = t.elapsed().as_micros();
                        let log = b.finish();
                        let v: Vec<_> = log.verdicts.iter().map(|v| (v.predicate, v.sign)).collect();
                        writeln!(out, "{i:05} fam{} enc={kind} e={e:e} {w:?} | V {v:?} E {:?} #us {ms}", i % 7, log.escalations).unwrap();
                    }
                    out
                })
            })
            .collect();
        hs.into_iter().map(|h| h.join().unwrap()).collect()
    });
    let mut lines: Vec<&str> = out.iter().flat_map(|s| s.lines()).collect();
    lines.sort_unstable();
    std::fs::write(std::env::var("PROBE_OUT").unwrap(), lines.join("\n")).unwrap();
}

/// Claim 5: the PR body's lens, for callgrind. `PROBE_DELTA` its weights' gap.
#[test]
fn probe_one_lens() {
    let delta: f64 = std::env::var("PROBE_DELTA").ok().and_then(|d| d.parse().ok()).unwrap_or(1e-2);
    let q = |w: f64| {
        nurbs(
            vec![0., 0., 0., 1., 1., 1.],
            2,
            vec![Point3::new(2., 0., 0.), Point3::new(2., 2., 0.), Point3::new(0., 2., 0.)],
            vec![1.0, w, 1.0],
        )
    };
    let w = core::f64::consts::FRAC_1_SQRT_2;
    let (a, b) = (q(w), q(w + delta));
    let steps = [
        (a.eval(0.0), Some(((&a, (0.0, 1.0)), true))),
        (a.eval(1.0), Some(((&b, (0.0, 1.0)), false))),
    ];
    let band = Band::linear_at(Tol::witness(), 1e-9).unwrap();
    let wound = wind_steps(&steps, a.eval(0.0), false, Vec3::unit_z(), band);
    assert!(matches!(wound, LoopWinding::Wound(Ok(NonzeroSign::Negative))), "{wound:?}");
}
