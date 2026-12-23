//! Reviewer probes of PR 9867 (the near run's one-way chord).

use geom_core::{Bounds as _, Interval};
use test_utils::fuzz;

use super::rows::{held, lifted, shifted};
use super::*;

fn off_segment(q: Point3<f64>, a: Point3<f64>, b: Point3<f64>) -> f64 {
    let (d, w) = (b - a, q - a);
    let t = if d.dot(d) > 0.0 {
        (w.dot(d) / d.dot(d)).clamp(0.0, 1.0)
    } else {
        0.0
    };
    (w - d * t).norm()
}

fn crease() -> Curve3<f64> {
    // A cubic with an interior knot of multiplicity 3: C0 there.
    let knots = geom_core::KnotVector::clamped(
        vec![0.0, 0.0, 0.0, 0.0, 0.5, 0.5, 0.5, 1.0, 1.0, 1.0, 1.0],
        3,
    )
    .unwrap();
    let pts = [
        (0.0, 0.0),
        (1.0, 0.5),
        (2.0, 0.5),
        (3.0, 0.0),
        (2.5, 1.0),
        (2.8, 2.0),
        (3.5, 3.0),
    ]
    .map(|(x, y)| Point3::new(x, y, 0.1 * x * y))
    .to_vec();
    let w = vec![1.0, 2.0, 0.5, 1.0, 3.0, 1.0, 1.0];
    Curve3::Nurbs(std::sync::Arc::new(
        geom::NurbsCurve3::new(knots, pts, w).unwrap(),
    ))
}

/// Claim 3: `deriv` at a hull holds the derivative at every sampled
/// parameter of it, on every carrier.
#[test]
fn probe_deriv_at_a_hull_holds_every_sampled_derivative() {
    let mut r = fuzz::start("review_deriv_hull");
    let (mut checked, mut bracketed, mut positive) = ([0usize; 7], [0usize; 7], [0usize; 7]);
    let mut worst = 0.0_f64;
    for trial in 0..fuzz::scaled(3000) {
        let kind = trial % 7;
        let (c, (a, b)) = match kind {
            5 => (crease(), (r.range(-0.2, 0.6), r.range(0.4, 1.2))),
            6 => {
                // a spline read past its domain, and at its clamped ends
                let Some((c, _)) = super::super::locus_fuzz::carrier(&mut r, 3) else {
                    continue;
                };
                let a = [0.0, -0.3, 0.9, 0.3, 0.6][r.below(5)];
                (c, (a, a + r.log_uniform(1e-6, 0.5)))
            }
            k => {
                let Some(x) = super::super::locus_fuzz::carrier(&mut r, k) else {
                    continue;
                };
                x
            }
        };
        let (a, b) = (a.min(b), a.max(b));
        let len = (b - a) * r.log_uniform(1e-6, 1.0);
        let a = a + (b - a - len) * r.unit();
        let b = a + len;
        let out = [0.0, 100.0][trial / 7 % 2];
        let c = shifted(&c, Vec3::new(out, -out, out));
        let boxed = lifted(&c);
        let (ia, ib) = held((a, b));
        let d = boxed.deriv(ia.enclosure_hull(ib));
        checked[kind] += 1;
        let br = [d.x, d.y, d.z].map(|x| x.structure_bracket());
        if br.iter().all(Option::is_some) {
            bracketed[kind] += 1;
        }
        let dir = UnitVec3::chord(boxed.eval(ib) - boxed.eval(ia)).0;
        let one_way = runs_along(&boxed, (ia, ib), dir);
        if one_way {
            positive[kind] += 1;
        }
        let pf = c.eval(a);
        let qf = c.eval(b);
        let uf = (qf - pf) * (1.0 / (qf - pf).norm());
        let mut last = f64::NEG_INFINITY;
        for k in 0..=64 {
            let t = (a + (b - a) * f64::from(k) / 64.0).min(b);
            let truth = c.deriv(t);
            let scale = truth.norm().max(1e-300);
            for (bk, v) in br.iter().zip([truth.x, truth.y, truth.z]) {
                if let Some((lo, hi)) = bk {
                    let miss = (lo - v).max(v - hi).max(0.0) / scale;
                    worst = worst.max(miss);
                    assert!(
                        miss <= 1e-9,
                        "trial {trial} kind {kind} {c:?} over ({a}, {b}) at {t}: {v} outside [{lo}, {hi}]; {}",
                        fuzz::replay()
                    );
                }
            }
            if one_way {
                // the argument's conclusion, sampled: the coordinate along the chord rises
                let s = (c.eval(t) - pf).dot(uf);
                assert!(
                    s >= last - 1e-12 * (1.0 + 173.0 * out / 100.0),
                    "trial {trial} kind {kind} over ({a},{b}) at {t}: coordinate falls {last} -> {s}"
                );
                last = s;
            }
        }
    }
    println!(
        "[probe] deriv hull: checked {checked:?} bracketed {bracketed:?} one-way {positive:?} worst relative miss {worst:e}"
    );
}

/// Claim 2: ends as wide and as overlapping boxes, on every member.
#[test]
fn probe_boxed_ends_hold_every_member() {
    let mut r = fuzz::start("review_boxed_members");
    let (mut one_way, mut tried, mut overlapping, mut worst) = (0usize, 0usize, 0usize, f64::NEG_INFINITY);
    for trial in 0..fuzz::scaled(4000) {
        let kind = trial % 5;
        let Some((c, (a, b))) = super::super::locus_fuzz::carrier(&mut r, kind) else {
            continue;
        };
        let (a, b) = (a.min(b), a.max(b));
        let len = (b - a) * r.log_uniform(1e-6, 1.0);
        if len <= 0.0 {
            continue;
        }
        let a = a + (b - a - len) * r.unit();
        let b = a + len;
        let out = [0.0, 100.0][trial / 5 % 2];
        let c = shifted(&c, Vec3::new(out, -out, out));
        let curve = lifted(&c);
        // each end a box up to 0.8 of the piece wide: past 0.5 they overlap
        let (pa, pb) = (len * r.range(0.0, 0.8), len * r.range(0.0, 0.8));
        let (t0, t1) = (
            Interval::from_bounds(a, a + pa),
            Interval::from_bounds(b - pb, b),
        );
        tried += 1;
        let cover = curve.cover_over(ParamWindow::new(t0, t1)).ok();
        let chord = Chord::curved(&curve, (t0, t1), cover);
        let along = runs_along(&curve, (t0, t1), chord.dir);
        let (Some(bulge), true) = (chord.bulge, along) else {
            continue;
        };
        one_way += 1;
        if pa + pb > len {
            overlapping += 1;
        }
        let size = (c.eval(a) - Point3::origin()).norm().max(1.0);
        for _ in 0..6 {
            let (s0, s1) = (a + pa * r.unit(), b - pb * r.unit());
            let (p, q) = (c.eval(s0), c.eval(s1));
            for k in 0..=24 {
                let t = s0 + (s1 - s0) * f64::from(k) / 24.0;
                let off = off_segment(c.eval(t), p, q);
                worst = worst.max((off - bulge.hi()) / size);
                assert!(
                    off <= bulge.hi() + 1e-14 * size,
                    "trial {trial} kind {kind} {c:?} ends {t0:?} {t1:?} member ({s0}, {s1}) at {t}: {off:e} off under {bulge:?}; {}",
                    fuzz::replay()
                );
            }
        }
    }
    println!(
        "[probe] boxed ends: tried {tried}, one way {one_way}, with overlapping end boxes {overlapping}, worst (off - bulge)/size {worst:e}"
    );
}

/// Claim 2: a carrier whose own data is wide (a spline's control points
/// as boxes), members drawn inside.
#[test]
fn probe_a_wide_carrier_holds_every_member() {
    let mut r = fuzz::start("review_wide_carrier");
    let (mut one_way, mut tried, mut covered, mut worst) = (0usize, 0usize, 0usize, f64::NEG_INFINITY);
    for trial in 0..fuzz::scaled(3000) {
        let Some((Curve3::Nurbs(n), (a, b))) = super::super::locus_fuzz::carrier(&mut r, 3) else {
            continue;
        };
        let (a, b) = (a.min(b), a.max(b));
        let len = (b - a) * r.log_uniform(1e-4, 1.0);
        if len <= 0.0 {
            continue;
        }
        let a = a + (b - a - len) * r.unit();
        let b = a + len;
        let size = (n.eval(a) - Point3::origin()).norm().max(1e-3);
        let w = size * r.log_uniform(1e-9, 1e-1);
        let Curve3::Nurbs(boxed) = lifted(&Curve3::Nurbs(n.clone())) else {
            unreachable!()
        };
        let wide = Curve3::Nurbs(std::sync::Arc::new(
            boxed.map_points(|q| q.map(|x| Interval::from_bounds(x.lo() - w, x.hi() + w))),
        ));
        let (t0, t1) = held((a, b));
        tried += 1;
        let cover = wide.cover_over(ParamWindow::new(t0, t1)).ok();
        if cover.is_some() {
            covered += 1;
        }
        let chord = Chord::curved(&wide, (t0, t1), cover);
        let along = runs_along(&wide, (t0, t1), chord.dir);
        let (Some(bulge), true) = (chord.bulge, along) else {
            continue;
        };
        one_way += 1;
        for _ in 0..4 {
            // a member: each control point moved inside its box, corners favoured
            let seed: Vec<Vec3<f64>> = (0..n.control().len())
                .map(|_| {
                    let mut c = || {
                        if r.unit() < 0.5 {
                            if r.unit() < 0.5 { -w } else { w }
                        } else {
                            r.range(-w, w)
                        }
                    };
                    Vec3::new(c(), c(), c())
                })
                .collect();
            let idx = core::cell::Cell::new(0usize);
            let member = n.map_points(|q| {
                let i = idx.get();
                idx.set(i + 1);
                q + seed[i]
            });
            let (p, q) = (member.eval(a), member.eval(b));
            for k in 0..=24 {
                let t = a + (b - a) * f64::from(k) / 24.0;
                let off = off_segment(member.eval(t), p, q);
                worst = worst.max((off - bulge.hi()) / size);
                assert!(
                    off <= bulge.hi() + 1e-13 * size,
                    "trial {trial} width {w:e} over ({a}, {b}) at {t}: {off:e} off under {bulge:?}; {}",
                    fuzz::replay()
                );
            }
        }
    }
    println!(
        "[probe] wide carrier: tried {tried}, covered {covered}, one way {one_way}, worst (off - bulge)/size {worst:e}"
    );
}

/// Claim 5: at `f64` nothing moves: the run's whole state is the old
/// run-on's (mutant 3), and `runs_along` answers false on every curved
/// carrier.
#[test]
fn probe_f64_reads_as_before() {
    let mut r = fuzz::start("review_f64_same");
    let (mut runs, mut states) = (0usize, 0usize);
    for trial in 0..fuzz::scaled(400) {
        let kind = trial % 5;
        let (Some((c, s)), Some((d, o))) = (
            super::super::locus_fuzz::carrier(&mut r, kind),
            super::super::locus_fuzz::carrier(&mut r, (kind + trial / 5) % 5),
        ) else {
            continue;
        };
        let (s, o) = ((s.0.min(s.1), s.0.max(s.1)), (o.0.min(o.1), o.0.max(o.1)));
        if s.0 >= s.1 || o.0 >= o.1 {
            continue;
        }
        let dir = UnitVec3::chord(c.eval(s.1) - c.eval(s.0)).0;
        assert!(!runs_along(&c, s, dir), "f64 one-way on {c:?}");
        let go = |m: u32| {
            with_review_mutant(m, || {
                let mut run = NearRun::of(RunFrom::Span(&c, s), &[RunPart::Edge(&d, o)]).unwrap();
                let mut out = vec![format!("{:?}", run.state())];
                for _ in 0..10 {
                    if !run.step() {
                        break;
                    }
                    out.push(format!("{:?}", run.state()));
                }
                out
            })
        };
        let (new, old) = (go(0), go(3));
        runs += 1;
        states += new.len();
        assert_eq!(new, old, "trial {trial}");
    }
    // A line's derivative does not read its parameter: the doc's "false at a point scalar"
    let line = Curve3::<f64>::line(Point3::origin(), UnitVec3::exact_x());
    let on_line = runs_along(&line, (0.0, 1.0), UnitVec3::chord(Vec3::new(1.0, 0.0, 0.0)).0);
    println!("[probe] f64: {runs} runs, {states} states equal; runs_along on a Line at f64 = {on_line}");
}

/// Claim 7: no low end falls, against the old run-on (mutant 3): piece
/// by piece, the first state, and after each cut.
#[test]
fn probe_no_low_end_falls_against_the_old_run_on() {
    let mut r = fuzz::start("review_low_ab");
    let mut first = (0usize, 0usize, 0.0_f64); // compared, lower, worst drop relative
    let mut later = (0usize, 0usize, 0.0_f64, 0.0_f64); // compared, lower, worst abs, worst rel
    let mut higher = 0usize;
    let mut piece_out = (0usize, 0.0_f64);
    for trial in 0..fuzz::scaled(600) {
        let kind = trial % 5;
        let mut draw = |k: usize| {
            let (c, (a, b)) = super::super::locus_fuzz::carrier(&mut r, k)?;
            let (a, b) = (a.min(b), a.max(b));
            let out = if trial / 5 % 2 == 0 { 0.0 } else { 100.0 };
            let c = shifted(&c, Vec3::new(out, -out, out));
            let length = (b - a) * r.log_uniform(1e-6, 1.0);
            let start = a + (b - a - length) * r.unit();
            let end = (start + length).min(b);
            (start < end).then_some((c, (start, end)))
        };
        let (Some((c, span)), Some((d, other))) = (draw(kind), draw((kind + trial / 10) % 5)) else {
            continue;
        };
        let (curve, target) = (lifted(&c), lifted(&d));
        // the new segment inside the old one, along the old one's line
        let piece = |m: u32| {
            with_review_mutant(m, || {
                let (t0, t1) = held(span);
                Chord::curved(&curve, (t0, t1), curve.cover_over(ParamWindow::new(t0, t1)).ok())
            })
        };
        let (new, old) = (piece(0), piece(3));
        if let (Some(_), Some(_)) = (new.bulge, old.bulge) {
            let mid = |q: Point3<Interval>| q.map(|x| 0.5 * (x.lo() + x.hi()));
            let (oa, ob) = (mid(old.a), mid(old.b));
            let l = (ob - oa).norm();
            if l > 0.0 {
                for q in [mid(new.a), mid(new.b)] {
                    let s = (q - oa).dot(ob - oa) / l;
                    let outside = (-s).max(s - l).max(0.0);
                    piece_out.0 += 1;
                    piece_out.1 = piece_out.1.max(outside / l);
                }
            }
        }
        let go = |m: u32| {
            with_review_mutant(m, || {
                with_near_run_start((trial % 3) as u32, || {
                    let mut run = NearRun::of(
                        RunFrom::Span(&curve, held(span)),
                        &[RunPart::Edge(&target, held(other))],
                    )
                    .unwrap();
                    let mut lows = vec![key_lo(run.low())];
                    for _ in 0..40 {
                        if !run.step() {
                            break;
                        }
                        lows.push(key_lo(run.low()));
                    }
                    lows
                })
            })
        };
        let (new, old) = (go(0), go(3));
        let scale = |x: f64| x.abs().max(1e-300);
        first.0 += 1;
        if new[0] < old[0] {
            first.1 += 1;
            first.2 = first.2.max((old[0] - new[0]) / scale(old[0]));
        }
        for (n, o) in new.iter().zip(&old).skip(1) {
            later.0 += 1;
            if n < o {
                later.1 += 1;
                later.2 = later.2.max(o - n);
                later.3 = later.3.max((o - n) / scale(*o));
                if (o - n) / scale(*o) > 1e-6 {
                    println!("[probe] trial {trial} kind {kind}: after a cut the low is {n:e}, the old {o:e}");
                }
            } else if n > o {
                higher += 1;
            }
        }
    }
    println!(
        "[probe] low A/B: first state compared {} lower {} worst rel {:e}; after cuts compared {} lower {} worst abs {:e} rel {:e}, higher {higher}; new piece ends outside the old segment: {} read, worst {:e} of its length",
        first.0, first.1, first.2, later.0, later.1, later.2, later.3, piece_out.0, piece_out.1
    );
}

/// Claim 10: how much of the fuzz's slack is used.
#[test]
fn probe_how_much_slack_the_fuzz_needs() {
    const SAMPLES: u32 = 48;
    let mut r = fuzz::start("near_run_pieces");
    let middle = |q: Point3<Interval>| q.map(|x| 0.5 * (x.lo() + x.hi()));
    let (mut worst_piece, mut worst_low) = (f64::NEG_INFINITY, f64::NEG_INFINITY);
    let (mut worst_piece_abs, mut worst_low_abs) = (f64::NEG_INFINITY, f64::NEG_INFINITY);
    for trial in 0..fuzz::scaled(200) {
        let kind = trial % 5;
        let mut draw = || {
            let (c, (a, b)) = super::super::locus_fuzz::carrier(&mut r, kind)?;
            let (a, b) = (a.min(b), a.max(b));
            let out = if trial / 5 % 2 == 0 { 0.0 } else { 100.0 };
            let c = shifted(&c, Vec3::new(out, -out, out));
            let length = (b - a) * r.log_uniform(1e-6, 1.0);
            let start = a + (b - a - length) * r.unit();
            let end = (start + length).min(b);
            let share = r.unit();
            (start < end).then_some((c, (start, end), share))
        };
        let (Some((c, span, _)), Some((d, other, _))) = (draw(), draw()) else {
            continue;
        };
        let between =
            |(a, b): (f64, f64), k: u32| (a + (b - a) * f64::from(k) / f64::from(SAMPLES)).min(b);
        let points = |c: &Curve3<f64>, span: (f64, f64)| -> Vec<Point3<f64>> {
            (0..=SAMPLES).map(|k| c.eval(between(span, k))).collect()
        };
        let ours = points(&c, span);
        let size = ours
            .iter()
            .map(|q| (*q - Point3::origin()).norm())
            .fold(1.0, f64::max);
        let curve = lifted(&c);
        let (t0, t1) = held(span);
        let chord = Chord::curved(&curve, (t0, t1), curve.cover_over(ParamWindow::new(t0, t1)).ok());
        if let Some(bulge) = chord.bulge {
            let (a, b) = (middle(chord.a), middle(chord.b));
            for q in &ours {
                let over = off_segment(*q, a, b) - bulge.hi();
                worst_piece = worst_piece.max(over / size);
                worst_piece_abs = worst_piece_abs.max(over);
            }
        }
        let theirs = points(&d, other);
        let least = ours
            .iter()
            .flat_map(|q| theirs.iter().map(move |s| (*q - *s).norm()))
            .fold(f64::INFINITY, f64::min);
        let target = lifted(&d);
        with_near_run_start((trial % 3) as u32, || {
            let mut run = NearRun::of(RunFrom::Span(&curve, held(span)), &[RunPart::Edge(&target, held(other))]).unwrap();
            for _ in 0..12 {
                let over = key_lo(run.low()) - least;
                worst_low = worst_low.max(over / size);
                worst_low_abs = worst_low_abs.max(over);
                if !run.step() {
                    break;
                }
            }
        });
    }
    println!(
        "[probe] slack used (the fuzz allows 1e-12 of size): piece {worst_piece:e} of size ({worst_piece_abs:e} abs), low {worst_low:e} of size ({worst_low_abs:e} abs)"
    );
}

/// Claim 8: a piece's time, with the sign asked (0) and with the old
/// run-on alone (3).
#[test]
fn probe_time_per_piece() {
    let spline = |n: usize| {
        let mut knots = vec![0.0; 4];
        knots.extend((1..n - 3).map(|k| k as f64 / (n - 3) as f64));
        knots.extend([1.0; 4]);
        let kv = geom_core::KnotVector::clamped(knots, 3).unwrap();
        let pts: Vec<_> = (0..n)
            .map(|i| {
                let x = 4.0 * i as f64 / (n - 1) as f64;
                Point3::new(x, 0.3 * (3.0 * x).sin(), 0.1 * (2.0 * x).cos())
            })
            .collect();
        Curve3::Nurbs(std::sync::Arc::new(
            geom::NurbsCurve3::new(kv, pts, vec![1.0; n]).unwrap(),
        ))
    };
    let ellipse = Curve3::ellipse(
        Point3::new(0.3, 0.2, 0.1),
        Vec3::new(0.0, 1.0, 1.0),
        geom_core::Size::fixture(2.0),
        geom_core::Size::fixture(1.0),
        Vec3::new(0.0, 1.0, -1.0),
    )
    .unwrap();
    for (what, c, span) in [
        ("ellipse", ellipse, (0.2, 1.4)),
        ("spline of 5", spline(5), (0.05, 0.95)),
        ("spline of 60", spline(60), (0.05, 0.95)),
    ] {
        let curve = lifted(&c);
        let side = RunSide::of(Some(&curve), Some(held(span)));
        let spans: Vec<(Interval, Interval)> = (0..512)
            .map(|k| {
                let w = (span.1 - span.0) / 512.0;
                held((span.0 + w * f64::from(k), span.0 + w * f64::from(k + 1)))
            })
            .collect();
        let time = |m: u32| {
            with_review_mutant(m, || {
                let mut best = f64::INFINITY;
                let mut one_way = 0;
                for _ in 0..7 {
                    let at = std::time::Instant::now();
                    for s in &spans {
                        let piece = side.piece(*s).unwrap();
                        std::hint::black_box(&piece);
                    }
                    best = best.min(at.elapsed().as_secs_f64() / spans.len() as f64);
                }
                for s in &spans {
                    let dir = UnitVec3::chord(curve.eval(s.1) - curve.eval(s.0)).0;
                    one_way += usize::from(runs_along(&curve, *s, dir));
                }
                (best, one_way)
            })
        };
        let (old, _) = time(3);
        let (new, n) = time(0);
        // the sign alone
        let at = std::time::Instant::now();
        for _ in 0..7 {
            for s in &spans {
                std::hint::black_box(curve.deriv(s.0.enclosure_hull(s.1)));
            }
        }
        let sign = at.elapsed().as_secs_f64() / (7.0 * spans.len() as f64);
        // whole runs: a parting 1.1e-8 from its own continuation
        println!(
            "[probe] time per piece, {what}: old {:.2} us, new {:.2} us ({:+.1}%), the derivative alone {:.2} us; one way {n} of {}",
            old * 1e6,
            new * 1e6,
            100.0 * (new - old) / old,
            sign * 1e6,
            spans.len()
        );
    }
}

#[test]
fn probe_debug_spline_60() {
    for n in [5usize, 8, 20, 60] {
        let mut knots = vec![0.0; 4];
        knots.extend((1..n - 3).map(|k| k as f64 / (n - 3) as f64));
        knots.extend([1.0; 4]);
        let kv = geom_core::KnotVector::clamped(knots, 3).unwrap();
        let pts: Vec<_> = (0..n)
            .map(|i| {
                let x = 4.0 * i as f64 / (n - 1) as f64;
                Point3::new(x, 0.3 * (3.0 * x).sin(), 0.1 * (2.0 * x).cos())
            })
            .collect();
        let c = Curve3::Nurbs(std::sync::Arc::new(
            geom::NurbsCurve3::new(kv, pts, vec![1.0; n]).unwrap(),
        ));
        let curve = lifted(&c);
        for (a, b) in [(0.4001, 0.4002), (0.40, 0.41), (0.3, 0.5), (0.05, 0.05 + 0.9 / 512.0)] {
            let (t0, t1) = held((a, b));
            let d = curve.deriv(t0.enclosure_hull(t1));
            let dir = UnitVec3::chord(curve.eval(t1) - curve.eval(t0)).0;
            println!(
                "[probe] n={n} ({a},{b}): deriv {:?} truth {:?} dir {:?} dot {:?} one-way {}",
                d,
                c.deriv(0.5 * (a + b)),
                dir.get(),
                d.dot(dir.get()),
                runs_along(&curve, (t0, t1), dir)
            );
        }
    }
}

fn knotted(n: usize) -> Curve3<f64> {
    let mut knots = vec![0.0; 4];
    knots.extend((1..n - 3).map(|k| k as f64 / (n - 3) as f64));
    knots.extend([1.0; 4]);
    let kv = geom_core::KnotVector::clamped(knots, 3).unwrap();
    let pts: Vec<_> = (0..n)
        .map(|i| {
            let x = 4.0 * i as f64 / (n - 1) as f64;
            Point3::new(x, 0.3 * (3.0 * x).sin(), 0.1 * (2.0 * x).cos())
        })
        .collect();
    Curve3::Nurbs(std::sync::Arc::new(
        geom::NurbsCurve3::new(kv, pts, vec![1.0; n]).unwrap(),
    ))
}

/// The PR's parted row, on splines with interior knots: cuts to part an
/// edge from its own continuation 1.1e-8 off, with the sign (0) and the
/// old run-on (3).
#[test]
fn probe_parting_on_knotted_splines() {
    for n in [4usize, 8, 20, 60] {
        for at in [0.45, 0.5] {
            for out in [0.0, 100.0] {
                let curve = knotted(n);
                let there = shifted(&curve, Vec3::new(out, -out, out));
                let boxed = lifted(&there);
                let gap = 1.1e-8;
                let step = gap / curve.deriv(at).norm();
                let go = |m: u32| {
                    with_review_mutant(m, || {
                        let mut run = NearRun::of(
                            RunFrom::Span(&boxed, held((at - 0.3, at - step))),
                            &[RunPart::Edge(&boxed, held((at, at + 0.3)))],
                        )
                        .unwrap();
                        let t = std::time::Instant::now();
                        while run.cuts() < 400 && key_lo(run.low()) < 1.02e-8 && run.step() {}
                        (key_lo(run.low()), run.cuts(), t.elapsed().as_secs_f64())
                    })
                };
                println!(
                    "[probe] parting, {n} control points, the gap at t={at}, {out} out: new {:?}, old {:?}",
                    go(0),
                    go(3)
                );
            }
        }
    }
}

#[test]
fn probe_debug_trial_206() {
    let mut r = fuzz::start("review_low_ab");
    for trial in 0..fuzz::scaled(600) {
        let kind = trial % 5;
        let mut draw = |k: usize| {
            let (c, (a, b)) = super::super::locus_fuzz::carrier(&mut r, k)?;
            let (a, b) = (a.min(b), a.max(b));
            let out = if trial / 5 % 2 == 0 { 0.0 } else { 100.0 };
            let c = shifted(&c, Vec3::new(out, -out, out));
            let length = (b - a) * r.log_uniform(1e-6, 1.0);
            let start = a + (b - a - length) * r.unit();
            let end = (start + length).min(b);
            (start < end).then_some((c, (start, end)))
        };
        let (Some((c, span)), Some((d, other))) = (draw(kind), draw((kind + trial / 10) % 5)) else {
            continue;
        };
        if trial != 206 {
            continue;
        }
        println!("[probe] 206: {c:?} over {span:?}\n against {d:?} over {other:?}");
        let (curve, target) = (lifted(&c), lifted(&d));
        for m in [0, 3] {
            with_review_mutant(m, || {
                with_near_run_start((trial % 3) as u32, || {
                    let mut run = NearRun::of(
                        RunFrom::Span(&curve, held(span)),
                        &[RunPart::Edge(&target, held(other))],
                    )
                    .unwrap();
                    let mut fell = false;
                    for _ in 0..400 {
                        let s = run.state();
                        if s.cuts < 2 || (s.low.0 == 0.0 && !fell) {
                            println!("[probe] mutant {m} cuts {} low {:?} high {:?} live {}", s.cuts, s.low, s.high, s.live.len());
                        }
                        if s.low.0 == 0.0 && !fell {
                            fell = true;
                            for (l, pair) in s.live.iter().zip(&run.live) {
                                if l.3.0 == 0.0 {
                                    println!("[probe]    {l:?}");
                                    for c in [&pair.from.chord, &pair.to.chord] {
                                        println!("[probe]      chord a {:?}\n[probe]      b {:?}\n[probe]      dir {:?}\n[probe]      bulge {:?}", c.a, c.b, c.dir, c.bulge);
                                    }
                                    println!("[probe]      off_line {:?} / {:?}", pair.from.chord.off_line(&pair.to.chord), pair.to.chord.off_line(&pair.from.chord));
                                }
                            }
                        }
                        if !run.step() {
                            println!("[probe] mutant {m}: no step after {} cuts, low {:?}", run.cuts(), run.state().low);
                            break;
                        }
                    }
                    println!("[probe] mutant {m}: ended at {} cuts, low {:?}", run.cuts(), run.state().low);
                });
            });
        }
    }
}

/// How often a run's low end falls to zero from above it after a cut,
/// with the sign (0) and with the old run-on (3).
#[test]
fn probe_how_often_a_low_end_falls_to_zero() {
    let mut r = fuzz::start("review_low_ab");
    let mut falls = [0usize; 2];
    let mut runs = 0usize;
    for trial in 0..fuzz::scaled(600) {
        let kind = trial % 5;
        let mut draw = |k: usize| {
            let (c, (a, b)) = super::super::locus_fuzz::carrier(&mut r, k)?;
            let (a, b) = (a.min(b), a.max(b));
            let out = if trial / 5 % 2 == 0 { 0.0 } else { 100.0 };
            let c = shifted(&c, Vec3::new(out, -out, out));
            let length = (b - a) * r.log_uniform(1e-6, 1.0);
            let start = a + (b - a - length) * r.unit();
            let end = (start + length).min(b);
            (start < end).then_some((c, (start, end)))
        };
        let (Some((c, span)), Some((d, other))) = (draw(kind), draw((kind + trial / 10) % 5)) else {
            continue;
        };
        let (curve, target) = (lifted(&c), lifted(&d));
        runs += 1;
        for (slot, m) in [0u32, 3].into_iter().enumerate() {
            with_review_mutant(m, || {
                with_near_run_start((trial % 3) as u32, || {
                    let mut run = NearRun::of(
                        RunFrom::Span(&curve, held(span)),
                        &[RunPart::Edge(&target, held(other))],
                    )
                    .unwrap();
                    let mut last = key_lo(run.low());
                    for _ in 0..120 {
                        if !run.step() {
                            break;
                        }
                        let low = key_lo(run.low());
                        if low < last {
                            falls[slot] += 1;
                            println!("[probe] trial {trial} kind {kind} mutant {m}: low {last:e} -> {low:e} at cut {}", run.cuts());
                            break;
                        }
                        last = low;
                    }
                });
            });
        }
    }
    println!("[probe] runs {runs}: a low end fell after a cut in {} with the sign, {} with the old run-on", falls[0], falls[1]);
}

/// The PR's own parted fixture, cut until no cut is left (or 1024, the
/// shipped budget), as a caller whose threshold the low end never
/// passes cuts it: the low end at the end, with the sign and with the
/// old run-on.
#[test]
fn probe_the_parted_fixture_cut_to_its_floor() {
    let ellipse = Curve3::ellipse(
        Point3::new(0.0, 0.0, 0.0),
        Vec3::new(0.0, 1.0, 1.0),
        geom_core::Size::fixture(2.0_f64.sqrt()),
        geom_core::Size::fixture(1.0),
        Vec3::new(0.0, 1.0, -1.0),
    )
    .unwrap();
    for (what, curve, at, reach) in [("ellipse", ellipse, 1.571, 1.5), ("spline of 8", knotted(8), 0.45, 0.3)] {
        for out in [0.0, 1.0, 100.0] {
            let there = shifted(&curve, Vec3::new(out, -out, out));
            let boxed = lifted(&there);
            let gap = 1.1e-8;
            let step = gap / curve.deriv(at).norm();
            for m in [0u32, 3] {
                with_review_mutant(m, || {
                    let mut run = NearRun::of(
                        RunFrom::Span(&boxed, held((at - reach, at - step))),
                        &[RunPart::Edge(&boxed, held((at, at + reach)))],
                    )
                    .unwrap();
                    let (mut best, mut at_best, mut fell_at) = (0.0_f64, 0, None);
                    while run.cuts() < 1024 {
                        let low = key_lo(run.low());
                        if low > best {
                            (best, at_best) = (low, run.cuts());
                        }
                        if low < best && fell_at.is_none() {
                            fell_at = Some((run.cuts(), low));
                        }
                        if !run.step() {
                            break;
                        }
                    }
                    println!(
                        "[probe] {what} {out} out, mutant {m}: best low {best:e} at cut {at_best}; fell {fell_at:?}; at the end ({} cuts) {:e}",
                        run.cuts(),
                        key_lo(run.low())
                    );
                });
            }
        }
    }
}

/// The floor guard: a piece that reads cuttable, and its halves' directions.
#[test]
fn probe_the_cut_guard_on_short_pieces() {
    let c = Curve3::ellipse(
        Point3::new(0.3, 0.2, 0.1),
        Vec3::new(0.0, 0.0, 1.0),
        geom_core::Size::fixture(2.0),
        geom_core::Size::fixture(1.0),
        Vec3::new(1.0, 0.0, 0.0),
    )
    .unwrap();
    for out in [0.0, 100.0] {
        let curve = lifted(&shifted(&c, Vec3::new(out, -out, out)));
        let t0 = 0.7;
        for e in 9..=16 {
            let w = 10f64.powi(-e);
            let span = held((t0, t0 + w));
            for m in [0u32, 3] {
                with_review_mutant(m, || {
                    let side = RunSide::of(Some(&curve), Some(span));
                    let piece = side.piece(span).unwrap();
                    let mid = cut_middle(span.0, span.1);
                    let halves = [(span.0, mid), (mid, span.1)].map(|s| {
                        let h = side.piece(s).unwrap();
                        h.chord.dir.get().x.structure_bracket().is_some()
                    });
                    println!(
                        "[probe] {out} out, width {w:e}, mutant {m}: length {:e} cuttable {} one-way {} halves have a direction {halves:?}",
                        piece.length(),
                        piece.cuttable(),
                        runs_along(&curve, span, piece.chord.dir),
                    );
                });
            }
        }
    }
}

/// The tracker row's table: the old run-on past one end, at `Interval`.
#[test]
fn probe_the_rows_table() {
    let e = Curve3::ellipse(
        Point3::new(0.0, 0.0, 0.0),
        Vec3::new(0.0, 1.0, 1.0),
        geom_core::Size::fixture(2.0_f64.sqrt()),
        geom_core::Size::fixture(1.0),
        Vec3::new(0.0, 1.0, -1.0),
    )
    .unwrap();
    for len in [1e-3, 1e-5, 1e-8] {
        for out in [0.0, 100.0] {
            let c = shifted(&e, Vec3::new(out, -out, out));
            let curve = lifted(&c);
            let w = len / e.deriv(1.571).norm();
            let (t0, t1) = held((1.571, 1.571 + w));
            let old = with_review_mutant(3, || {
                Chord::curved(&curve, (t0, t1), curve.cover_over(ParamWindow::new(t0, t1)).ok())
            });
            let p = curve.eval(t0);
            let q = curve.eval(t1);
            println!(
                "[probe] table: piece {len:e}, {out} out: old run-on past the ends {:e} / {:e}",
                key_hi((old.a - p).norm()),
                key_hi((old.b - q).norm())
            );
        }
    }
    // the spline issue's numbers, on a one-span cubic 4 long
    for out in [0.0, 100.0, 1e4] {
        let curve = knotted(4);
        let boxed = lifted(&shifted(&curve, Vec3::new(out, -out, out)));
        let step = 1.1e-8 / curve.deriv(0.45).norm();
        let mut run = NearRun::of(
            RunFrom::Span(&boxed, held((0.15, 0.45 - step))),
            &[RunPart::Edge(&boxed, held((0.45, 0.75)))],
        )
        .unwrap();
        while run.cuts() < 200 && key_lo(run.low()) < 1.02e-8 && run.step() {}
        println!("[probe] one-span cubic {out} out: low {:e} after {} cuts", key_lo(run.low()), run.cuts());
    }
}
