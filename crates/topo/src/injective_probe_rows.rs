//! REVIEW PROBE (embedchart/chart-image-review-B). Not for merging.
use super::*;
use geom_core::interval::Interval;
use geom_core::spline::KnotVector;
use geom_core::{Bounds, Point2};
use std::sync::Arc;

fn general(pts: Vec<(f64, f64)>) -> geom_brep::Pcurve<Interval> {
    let n = pts.len();
    let mut kv = vec![0.0; 3];
    for i in 1..n - 2 {
        kv.push(i as f64 / (n - 2) as f64);
    }
    kv.extend([1.0; 3]);
    let net = geom::NurbsCurve2::new(
        KnotVector::clamped(kv, 2).unwrap(),
        pts.iter().map(|&(x, y)| Point2::new(x, y)).collect(),
        vec![1.0; n],
    )
    .unwrap();
    geom_brep::Pcurve::General(Arc::new(net.map_scalar(Interval::from_f64)))
}

fn f64_general(pts: Vec<(f64, f64)>) -> geom_brep::Pcurve<f64> {
    let n = pts.len();
    let mut kv = vec![0.0; 3];
    for i in 1..n - 2 {
        kv.push(i as f64 / (n - 2) as f64);
    }
    kv.extend([1.0; 3]);
    geom_brep::Pcurve::General(Arc::new(
        geom::NurbsCurve2::new(
            KnotVector::clamped(kv, 2).unwrap(),
            pts.iter().map(|&(x, y)| Point2::new(x, y)).collect(),
            vec![1.0; n],
        )
        .unwrap(),
    ))
}

/// Claim 3: an OPEN edge whose row's ends are a whole turn apart reads no
/// deck element; a closed one does; a gap over JOIN_GAP reads none.
#[test]
fn probe_wind_open_edge_near_a_whole_turn() {
    let pts = |end: f64| vec![(0.0, 0.0), (1.0, 0.5), (3.0, -0.5), (end, 0.0)];
    for (end, closed, want) in [
        (TURN, false, None),
        (TURN + 0.5e-9, false, None),
        (TURN, true, Some(1)),
        (TURN + 0.5e-9, true, Some(1)),
        (TURN + 5e-9, true, None),
        (-TURN, true, Some(-1)),
    ] {
        let c = ChartCurve::of(general(pts(end)), (0.0, 1.0), closed).unwrap();
        let got = c.wind(Axis::U);
        eprintln!("end {end} closed {closed}: wind {got:?}");
        assert_eq!(got, want, "end {end} closed {closed}");
        // An open edge past its span reads the whole line.
        if !closed {
            let w = c.at(Interval::from_bounds(1.0, 1.1));
            assert!(!w[0].is_certified() || w[0].hi() - w[0].lo() > 1e10, "{w:?}");
        }
    }
}

/// Claim 3: reading across the join encloses the next lap, for t straddling
/// the joint by less than JOIN_GAP·width (clipped) and by a whole piece.
#[test]
fn probe_join_straddle_encloses_next_lap() {
    let p = vec![(0.0, 0.0), (1.0, 0.5), (3.0, -0.5), (TURN, 0.0)];
    let c = ChartCurve::of(general(p.clone()), (0.0, 1.0), true).unwrap();
    let f = f64_general(p);
    // the true lifted curve past the span: row(t - 1) + 1 turn.
    let truth = |t: f64| {
        if t <= 1.0 {
            let q = f.eval(t);
            (q.x, q.y)
        } else {
            let q = f.eval(t - 1.0);
            (q.x + TURN, q.y)
        }
    };
    for (lo, hi) in [(0.99, 1.0 + 0.9e-9), (1.0, 1.01), (1.2, 1.3), (-0.3, -0.2)] {
        let w = c.at(Interval::from_bounds(lo, hi));
        let mut worst = 0.0f64;
        for k in 0..=1000 {
            let t = lo + (hi - lo) * f64::from(k) / 1000.0;
            let (x, y) = truth(if t < 0.0 { t + 1.0 } else { t });
            let x = if t < 0.0 { x - TURN } else { x };
            worst = worst.max(w[0].lo() - x).max(x - w[0].hi());
            worst = worst.max(w[1].lo() - y).max(y - w[1].hi());
        }
        eprintln!("t [{lo}, {hi}]: box {w:?}, worst miss {worst:e}");
    }
}

/// Claim 6: a frame map of a non-harmonic row holds the mapped samples,
/// for a rotation, a mirror, a shear, composed twice.
#[test]
fn probe_frame2_holds_mapped_samples() {
    let p = vec![(0.3, 0.1), (1.0, 0.9), (2.0, -0.7), (2.5, 0.4)];
    let c = ChartCurve::of(general(p.clone()), (0.0, 1.0), false).unwrap();
    let f = f64_general(p);
    let maps: Vec<([f64; 2], [[f64; 2]; 2])> = vec![
        ([0.2, -0.1], [[0.6, 0.8], [-0.8, 0.6]]),
        ([1.0, 1.0], [[1.0, 0.0], [0.0, -1.0]]),
        ([-0.5, 0.3], [[2.0, 0.5], [0.3, -1.5]]),
    ];
    let lin_of = |m: [[f64; 2]; 2]| {
        move |w: [Interval; 2]| {
            [
                w[0] * Interval::from_f64(m[0][0]) + w[1] * Interval::from_f64(m[0][1]),
                w[0] * Interval::from_f64(m[1][0]) + w[1] * Interval::from_f64(m[1][1]),
            ]
        }
    };
    let apply = |o: [f64; 2], m: [[f64; 2]; 2], q: [f64; 2]| {
        let (x, y) = (q[0] - o[0], q[1] - o[1]);
        [m[0][0] * x + m[0][1] * y, m[1][0] * x + m[1][1] * y]
    };
    let io = |o: [f64; 2]| [Interval::from_f64(o[0]), Interval::from_f64(o[1])];
    for (o, m) in &maps {
        let one = c.in_frame(io(*o), lin_of(*m));
        for (o2, m2) in &maps {
            let two = one.in_frame(io(*o2), lin_of(*m2));
            for k in 0..20 {
                let (a, b) = (f64::from(k) / 20.0, f64::from(k + 1) / 20.0);
                let w1 = one.at(Interval::from_bounds(a, b));
                let w2 = two.at(Interval::from_bounds(a, b));
                let r1 = [Axis::U, Axis::V].map(|ax| one.rate(ax, Interval::from_bounds(a, b)));
                for j in 0..=50 {
                    let t = a + (b - a) * f64::from(j) / 50.0;
                    let q = f.eval(t);
                    let q1 = apply(*o, *m, [q.x, q.y]);
                    let q2 = apply(*o2, *m2, q1);
                    for i in 0..2 {
                        assert!(w1[i].lo() <= q1[i] + 1e-12 && q1[i] <= w1[i].hi() + 1e-12, "one {i} {w1:?} {q1:?}");
                        assert!(w2[i].lo() <= q2[i] + 1e-12 && q2[i] <= w2[i].hi() + 1e-12, "two {i} {w2:?} {q2:?}");
                    }
                    if j < 50 {
                        let t2 = a + (b - a) * f64::from(j + 1) / 50.0;
                        let qq = f.eval(t2);
                        let s1 = apply(*o, *m, [qq.x, qq.y]);
                        for i in 0..2 {
                            let s = (s1[i] - q1[i]) / (t2 - t);
                            assert!(r1[i].lo() - 1e-9 <= s && s <= r1[i].hi() + 1e-9, "rate {i} {r1:?} {s}");
                        }
                    }
                }
            }
        }
    }
}

/// Claim 2: the new harmonic and wall readings against the old per-kind
/// code (copied from origin/main): both hold the samples, and the new is
/// never much wider.
#[test]
fn probe_differential_harmonic_and_wall() {
    let old_ch = |[p0, pa, pb, pl]: [Interval; 4], t: Interval| {
        let (s, c) = t.sin_cos();
        p0 + pa * c + pb * s + pl * t
    };
    let old_rate = |[_, pa, pb, pl]: [Interval; 4], t: Interval| {
        let (s, c) = t.sin_cos();
        pb * c - pa * s + pl
    };
    let h = Harmonic {
        p0: [at(0.5), at(-1.0)],
        pa: [at(1.2), at(0.3)],
        pb: [at(-0.4), at(0.9)],
        pl: [at(0.25), at(-0.1)],
    };
    let c = ChartCurve::harmonic_for_tests(h);
    let mut worst = [0.0f64; 4];
    for k in 0..200 {
        let a = -1.0 + 0.037 * f64::from(k);
        for wdt in [1e-6, 1e-3, 0.05, 0.3] {
            let t = Interval::from_bounds(a, a + wdt);
            for (i, ax) in [Axis::U, Axis::V].into_iter().enumerate() {
                let ch = [h.p0[i], h.pa[i], h.pb[i], h.pl[i]];
                let (o, n) = (old_ch(ch, t), c.on(ax, t));
                let (or, nr) = (old_rate(ch, t), c.rate(ax, t));
                worst[i] = worst[i].max((n.hi() - n.lo()) / (o.hi() - o.lo()).max(1e-300));
                worst[2 + i] = worst[2 + i].max((nr.hi() - nr.lo()) / (or.hi() - or.lo()).max(1e-300));
                for j in 0..=20 {
                    let s = a + wdt * f64::from(j) / 20.0;
                    let x = old_ch(ch, at(s)).mid();
                    assert!(n.lo() <= x + 1e-12 && x <= n.hi() + 1e-12, "new value misses {x} {n:?}");
                    let r = old_rate(ch, at(s)).mid();
                    assert!(nr.lo() <= r + 1e-12 && r <= nr.hi() + 1e-12, "new rate misses {r} {nr:?}");
                }
            }
        }
    }
    eprintln!("harmonic new/old width ratio max: on u {} v {}, rate u {} v {}", worst[0], worst[1], worst[2], worst[3]);
    // wall
    let w = Wall {
        u0: at(0.4),
        v0: at(-1.0),
        sigma: 1.0,
        kappa: -1.0,
        major: at(3.0),
        minor: at(1.0),
        offset: at(0.9),
    };
    let c = ChartCurve::wall_for_tests(w);
    let old_on = |t: Interval| {
        let (_, f) = geom::spiric_radial(w.major, w.minor, w.offset, t.sin_cos().1);
        w.u0 + at(w.kappa) * f.atan2(w.offset)
    };
    let old_r = |t: Interval| {
        let (s, cc) = t.sin_cos();
        let (rho, f) = geom::spiric_radial(w.major, w.minor, w.offset, cc);
        at(0.0) - at(w.kappa) * w.offset * w.minor * s / (rho * f)
    };
    let mut worst = [0.0f64; 2];
    for k in 0..170 {
        let a = 0.037 * f64::from(k);
        for wdt in [1e-6, 1e-3, 0.05, 0.3] {
            let t = Interval::from_bounds(a, a + wdt);
            let (o, n) = (old_on(t), c.on(Axis::U, t));
            let (or, nr) = (old_r(t), c.rate(Axis::U, t));
            worst[0] = worst[0].max((n.hi() - n.lo()) / (o.hi() - o.lo()).max(1e-300));
            worst[1] = worst[1].max((nr.hi() - nr.lo()) / (or.hi() - or.lo()).max(1e-300));
            for j in 0..=20 {
                let s = a + wdt * f64::from(j) / 20.0;
                let x = old_on(at(s)).mid();
                assert!(n.lo() <= x + 1e-12 && x <= n.hi() + 1e-12, "wall value {x} {n:?}");
                let r = old_r(at(s)).mid();
                assert!(nr.lo() <= r + 1e-12 && r <= nr.hi() + 1e-12, "wall rate {r} {nr:?}");
            }
        }
    }
    eprintln!("wall new/old width ratio max: on {} rate {}", worst[0], worst[1]);
}
