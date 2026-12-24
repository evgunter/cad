//! Review probe: main's `clears_every_stop` beside this branch's.
use super::*;
use geom_core::lift::Stated;
use geom_core::Size;
use test_utils::fuzz::{self, Rng};

fn band() -> Band {
    Band::linear(geom_core::Tol::witness()).unwrap()
}
fn at(x: f64) -> Interval {
    Interval::from_bounds(x, x)
}
fn hi(x: Interval) -> f64 {
    x.ends().map_or(f64::INFINITY, |e| e.hi())
}
type C = geom::Curve3<f64>;

fn carrier(r: &mut Rng, kind: usize) -> Option<(C, (f64, f64))> {
    let p = |r: &mut Rng, s: f64| Point3::new(r.range(-s, s), r.range(-s, s), r.range(-s, s));
    let v = |r: &mut Rng| Vec3::new(r.range(-1.0, 1.0), r.range(-1.0, 1.0), r.range(-1.0, 1.0));
    let tau = core::f64::consts::TAU;
    let a = r.range(-7.0, 7.0);
    let span = (a, a + tau * if r.unit() < 0.3 { r.range(0.5, 1.0) } else { r.log_uniform(1e-4, 0.5) });
    match kind {
        0 => Some((
            geom::Curve3::Line(geom::Line::chord(p(r, 1.0), p(r, 1.0)).0),
            (-r.range(0.0, 1.0), r.log_uniform(1e-3, 3.0)),
        )),
        1 => {
            let axis = v(r);
            let u = axis.cross(v(r));
            Some((C::circle(p(r, 1.0), axis, Size::new(r.log_uniform(0.1, 3.0)).ok()?, u), span))
        }
        2 => {
            let axis = v(r);
            let u = axis.cross(v(r));
            let (a, b) = (r.log_uniform(0.05, 3.0), r.log_uniform(0.05, 3.0));
            C::ellipse(p(r, 1.0), axis, Size::new(a).ok()?, Size::new(b).ok()?, u).ok().map(|c| (c, span))
        }
        3 => {
            let (major, minor) = (r.range(1.0, 3.0), r.range(0.1, 0.9));
            let off = if r.unit() < 0.3 { major - minor } else { r.range(0.05, 0.8) * minor };
            C::spiric(p(r, 1.0), Vec3::new(0.0, 0.0, 1.0), Vec3::new(1.0, 0.0, 0.0),
                geom::RingTorus::new(major, minor, band()).ok()?, off, band()).ok().map(|c| (c, span))
        }
        4 => {
            let knots = geom_core::KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.0, 0.3, 0.6, 1.0, 1.0, 1.0, 1.0], 3).ok()?;
            let control: Vec<_> = (0..6).map(|_| p(r, 1.5)).collect();
            let w: Vec<f64> = (0..6).map(|_| if r.unit() < 0.5 { 1.0 } else { r.range(0.05, 20.0) }).collect();
            let a = r.range(0.0, 0.9);
            let b = a + (1.0 - a) * r.log_uniform(1e-3, 1.0);
            geom::NurbsCurve3::new(knots, control, w).ok().map(|s| (geom::Curve3::Nurbs(std::sync::Arc::new(s)), (a, b)))
        }
        _ => {
            let n = 6 + r.below(10);
            let pts: Vec<_> = (0..n).map(|i| {
                let a = tau * (i as f64) / (n as f64);
                let q = r.range(0.5, 2.0);
                Point3::new(q * a.cos(), q * a.sin(), r.range(-0.5, 0.5))
            }).collect();
            let s = geom::PeriodicNurbs3::interpolate(&pts).ok()?;
            let turns = s.period();
            let t = turns * r.range(-3.0, 3.0);
            Some((geom::Curve3::Periodic(std::sync::Arc::new(s)), (t, t + turns * r.log_uniform(1e-3, 1.0))))
        }
    }
}

fn sample(c: &C, (a, b): (f64, f64), n: u32) -> Vec<Point3<f64>> {
    (0..=n).map(|k| c.eval((a + (b - a) * f64::from(k) / f64::from(n)).min(b))).collect()
}
fn lift(c: &C, pad: f64) -> geom::Curve3<Interval> {
    c.fixture_at(Stated(move |x: f64| if pad == 0.0 || x == 0.0 { at(x) } else { Interval::from_bounds(x - pad, x + pad) }))
}

/// Trials × pads; counts (both clear, neither, new only, old only), unsound clears, ball misses.
fn run(label: &str, n: usize, pads: &[f64]) {
    let mut r = fuzz::start(label);
    let mut unsound = 0;
    let mut missed = 0;
    for &pad in pads {
        let kinds = if pad > 0.0 { 3 } else { 6 };
        let mut t = [[0usize; 4]; 7];
        let mut shown = 0;
        for trial in 0..n {
            let (pk, sk) = (r.below(kinds), r.below(kinds + 1));
            let Some((c, span)) = carrier(&mut r, pk) else { continue };
            // the piece: a share of its edge, short or whole, or a point
            let cut = r.log_uniform(1e-4, 1.0);
            let s0 = span.0 + (span.1 - span.0) * (1.0 - cut) * r.unit();
            let ps = (s0, s0 + (span.1 - span.0) * cut);
            let mine = sample(&c, ps, 160);
            let point = trial % 7 == 0;
            let piece = if point {
                NearPiece::Point(mine[80].map(|x| Interval::from_bounds(x - pad, x + pad)))
            } else {
                NearPiece::over(lift(&c, pad), (at(ps.0), at(ps.1)))
            };
            let mine = if point { vec![mine[80]] } else { mine };
            let (target, theirs, held): (BoundaryStop, Vec<_>, Option<_>) = {
                let Some((d, os)) = carrier(&mut r, sk % kinds) else { continue };
                let q = sample(&d, os, 160);
                if sk == kinds {
                    let q = [mine[r.below(mine.len())] + Vec3::new(r.range(-1.0, 1.0), r.range(-1.0, 1.0), r.range(-1.0, 1.0)) * r.log_uniform(1e-8, 1.0)];
                    (BoundaryStop::Vertex(q[0].map(|x| Interval::from_bounds(x - pad, x + pad)), StopError::Band), vec![q[0]], None)
                } else {
                    // moved beside the piece, more often than not
                    let to = if r.unit() < 0.7 {
                        let a = mine[r.below(mine.len())];
                        let b = q[r.below(q.len())];
                        (a - b) + Vec3::new(r.range(-1.0, 1.0), r.range(-1.0, 1.0), r.range(-1.0, 1.0)) * r.log_uniform(1e-8, 1.0)
                    } else { Vec3::zero() };
                    let d = d.map_points_probe(to);
                    let q = sample(&d, os, 160);
                    (BoundaryStop::Arc(RunEdge::new(lift(&d, pad), (at(os.0), at(os.1))), StopError::Band), q, Some(d))
                }
            };
            let _ = held;
            let least = mine.iter().flat_map(|a| theirs.iter().map(move |b| (*a - *b).norm())).fold(f64::INFINITY, f64::min);
            if let Some(ball) = piece.ball(at(0.0)) {
                let far = mine.iter().map(|q| (q.map(at) - piece.middle()).norm().ends().map_or(0.0, |e| e.lo())).fold(0.0, f64::max);
                missed += usize::from(far > hi(ball.reach()));
            }
            for _ in 0..3 {
                let share = [r.unit() * 1.2, 1.0 - r.log_uniform(1e-9, 1e-1), 1.0 - r.log_uniform(1e-15, 1e-9)][r.below(3)];
                let total = least * share;
                let within = total * r.unit();
                let error = if r.unit() < 0.3 { StopError::Band } else { StopError::Certified(total - within) };
                let stop = match &target {
                    BoundaryStop::Vertex(p, _) => BoundaryStop::Vertex(*p, error),
                    BoundaryStop::Arc(e, _) => BoundaryStop::Arc(e.clone(), error),
                    BoundaryStop::Unreadable => unreachable!(),
                };
                let stops = [stop];
                let reach = Reach::of(within);
                let (new, old) = (clears_every_stop(&piece, &stops, reach, band()), clears_every_stop_old(&piece, &stops, reach, band()));
                let k = match (new, old) { (true, true) => 0, (false, false) => 1, (true, false) => 2, (false, true) => 3 };
                t[if point { 6 } else { pk }][k] += 1;
                let past = match error { StopError::Band => within, StopError::Certified(m) => within + m };
                if new && least < past { unsound += 1; }
                if new != old && shown < 6 {
                    shown += 1;
                    println!("  pad {pad:e} new {new} old {old}: piece kind {pk} point {point} span {ps:?}, stop kind {sk}, least {least:e}, within {within:e}, {error:?}, spare {:e}", least - past);
                }
            }
        }
        println!("{label} pad {pad:e} [both, neither, new only, old only] by piece kind line circle ellipse spiric nurbs periodic point: {t:?}");
    }
    println!("{label}: unsound {unsound}, ball misses {missed}");
    assert_eq!((unsound, missed), (0, 0));
}

trait Moved { fn map_points_probe(&self, by: Vec3<f64>) -> Self; }
impl Moved for C {
    fn map_points_probe(&self, by: Vec3<f64>) -> Self {
        match self {
            Self::Nurbs(n) => Self::Nurbs(std::sync::Arc::new(n.map_points(|q| q + by))),
            Self::Periodic(n) => Self::Periodic(std::sync::Arc::new(n.map_points(|q| q + by))),
            _ => self.translated(by).unwrap(),
        }
    }
}

#[test]
fn stops_probe_exact() { run("stops_exact", fuzz::scaled(500), &[0.0]); }
#[test]
fn stops_probe_wide() { run("stops_wide", fuzz::scaled(300), &[1e-12, 1e-9, 1e-6, 1e-3]); }

/// Claim 4: the first look at the vertices against a distance the caller holds.
#[test]
fn stops_probe_first_look_and_apart() {
    for w in [0.0, 1e-12, 1e-9, 1e-7] {
        // A vertex 1 metre up from the middle of a unit segment, each coordinate `w` wide.
        let b = |x: f64| Interval::from_bounds(x - w, x + w);
        let p = |x: f64, y: f64| Point3::new(b(x), b(y), b(0.0));
        let piece = NearPiece::chord([p(-0.5, 0.0), p(0.5, 0.0)]);
        for (what, d) in [("thin", 1e-6), ("unit", 1.0)] {
            let stops = [BoundaryStop::Vertex(p(0.0, d), StopError::Certified(0.0))];
            // True of every member: they stand at least d − 2w apart.
            let apart = d - 2.0 * w;
            let reach = Reach { within: apart * (1.0 - 1e-15) - 1e-22, apart, runs: true };
            println!("w {w:e} {what}: new {} old {}, middle to vertex {:?}", clears_every_stop(&piece, &stops, reach, band()),
                clears_every_stop_old(&piece, &stops, reach, band()), match &stops[0] { BoundaryStop::Vertex(q, _) => (*q - piece.middle()).norm(), _ => unreachable!() });
        }
    }
}

/// Claim 3: a threshold that a pair found on the way does not clear and a later low end does.
#[test]
fn stops_probe_exit() {
    use geom_brep::{NearRun, RunPart};
    let mut r = fuzz::start("stops_exit");
    let begin = std::time::Instant::now();
    let lo = |x: Interval| x.ends().map_or(f64::NEG_INFINITY, |e| e.lo());
    for pad in [0.0, 1e-9, 1e-6, 1e-3] {
        let from = std::time::Instant::now();
        let (mut runs, mut flips, mut clamped, mut worst, mut worst_at) = ([0usize; 6], [0usize; 6], 0, 0.0_f64, String::new());
        while from.elapsed().as_secs_f64() < 12.0 {
            let kinds = if pad > 0.0 { 3 } else { 6 };
            let pk = r.below(kinds);
            let (Some((c, ps)), Some((d, os))) = ({ let x = carrier(&mut r, pk); x }, { let k = r_kind(&mut r, kinds); carrier(&mut r, k) }) else { continue };
            let (mine, q) = (sample(&c, ps, 40), sample(&d, os, 40));
            let to = (mine[r.below(41)] - q[r.below(41)]) + Vec3::new(r.range(-1.0, 1.0), r.range(-1.0, 1.0), r.range(-1.0, 1.0)) * r.log_uniform(1e-6, 1.0);
            let (a, b) = (RunEdge::new(lift(&c, pad), (at(ps.0), at(ps.1))), RunEdge::new(lift(&d.map_points_probe(to), pad), (at(os.0), at(os.1))));
            let vertex = r.unit() < 0.3;
            let v = d.map_points_probe(to).eval(os.0).map(|x| Interval::from_bounds(x - pad, x + pad));
            let part = if vertex { RunPart::Vertex(v) } else { RunPart::Edge(&b) };
            let mut run = NearRun::of(geom_brep::RunFrom::Edge(&a), &[part]).unwrap();
            // The least low end of a pair found before each low.
            let mut least = f64::INFINITY;
            runs[pk] += 1;
            loop {
                let low = lo(run.low());
                if low > least {
                    flips[pk] += 1;
                    let width = run.high().and_then(|(h, _)| h.ends()).map_or(0.0, |e| e.hi() - e.lo());
                    let by = (low - least) / width.max(1e-300);
                    if low - least > worst { worst = low - least; worst_at = format!("piece {pk}, vertex {vertex}, {} cuts, low {low:e}, pair {least:e}, {by:.2} of its width {width:e}", run.cuts()); }
                    break;
                }
                if let Some((h, _)) = run.high() {
                    match h.ends() { Some(e) => least = least.min(e.lo()), None => clamped += 1 }
                }
                if run.cuts() >= NEAR_CUTS || !run.step() { break; }
            }
        }
        println!("exit pad {pad:e}: runs {runs:?}, flips {flips:?}, clamped highs {clamped}, worst {worst:e} at {worst_at}");
    }
    println!("{:?}", begin.elapsed());
}
fn r_kind(r: &mut Rng, kinds: usize) -> usize { r.below(kinds) }

/// Claim 6: what the ball costs and saves by the stops' kind, near (it clears none) and far (it clears all).
#[test]
fn stops_probe_cost() {
    use std::time::Instant;
    let p = |x: f64, y: f64| Point3::new(at(x), at(y), at(0.0));
    let n = 60usize;
    let z = Vec3::new(0.0, 0.0, 1.0);
    let e = Vec3::new(1.0, 0.0, 0.0);
    for kind in ["line", "circle", "ellipse", "nurbs", "vertex"] {
        for (what, half) in [("beside", 1.0), ("far", 0.01)] {
            for piece_kind in ["segment", "arc"] {
                let piece = || if piece_kind == "segment" { NearPiece::chord([p(-half, 0.0), p(half, 0.0)]) } else {
                    let c = C::circle(Point3::new(0.0, -10.0, 0.0), z, Size::fixture(10.0), e);
                    let q = core::f64::consts::FRAC_PI_2;
                    NearPiece::over(lift(&c, 0.0), (at(q - half / 10.0), at(q + half / 10.0)))
                };
                let stops: Vec<_> = (0..n).map(|i| {
                    let x = -0.8 + 1.6 * i as f64 / n as f64;
                    let o = Point3::new(x, 0.05, 0.0);
                    let s = StopError::Certified(1e-9);
                    let (c, span): (C, _) = match kind {
                        "vertex" => return BoundaryStop::Vertex(o.map(at), s),
                        "line" => (geom::Curve3::Line(geom::Line::chord(o, o + e).0), (0.0, 0.01)),
                        "circle" => (C::circle(o, z, Size::fixture(0.004), e), (0.0, 3.0)),
                        "ellipse" => (C::ellipse(o, z, Size::fixture(0.004), Size::fixture(0.003), e).unwrap(), (0.0, 3.0)),
                        _ => {
                            let knots = geom_core::KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.0, 0.3, 0.6, 1.0, 1.0, 1.0, 1.0], 3).unwrap();
                            let control: Vec<_> = (0..6).map(|k| o + e * (0.001 * k as f64) + Vec3::new(0.0, 0.001 * (k % 2) as f64, 0.0)).collect();
                            (geom::Curve3::Nurbs(std::sync::Arc::new(geom::NurbsCurve3::new(knots, control, vec![1.0; 6]).unwrap())), (0.0, 1.0))
                        }
                    };
                    BoundaryStop::Arc(RunEdge::new(lift(&c, 0.0).with_span_memo(), (at(span.0), at(span.1))), s)
                }).collect();
                let _ = (clears_every_stop(&piece(), &stops, Reach::of(1e-9), band()), clears_every_stop_old(&piece(), &stops, Reach::of(1e-9), band()));
                let mut times = [0.0; 2];
                let mut said = [false; 2];
                for _ in 0..30 {
                    let (a, b) = (piece(), piece());
                    let t = Instant::now();
                    said[0] = clears_every_stop(&a, &stops, Reach::of(1e-9), band());
                    times[0] += t.elapsed().as_secs_f64();
                    let t = Instant::now();
                    said[1] = clears_every_stop_old(&b, &stops, Reach::of(1e-9), band());
                    times[1] += t.elapsed().as_secs_f64();
                }
                println!("cost {kind:8} {what:7} {piece_kind:8}: {said:?} new {:9.2} us, old {:9.2} us, ratio {:.2}", times[0] / 30.0 * 1e6, times[1] / 30.0 * 1e6, times[0] / times[1]);
            }
        }
    }
}

/// Claim 6: a chord that spans a near-round ellipse, its ball grazing all of it.
#[test]
fn stops_probe_graze() {
    use std::time::Instant;
    let p = |x: f64| Point3::new(at(x), at(0.0), at(0.0));
    for off in [1e-2, 1e-4, 1e-6, 1e-8] {
        let c = C::ellipse(Point3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 0.0, 1.0), Size::fixture(1.0 + off), Size::fixture(1.0 + 0.5 * off), Vec3::new(1.0, 0.0, 0.0)).unwrap();
        let stops = [BoundaryStop::Arc(RunEdge::new(lift(&c, 0.0), (at(0.0), at(6.2))), StopError::Certified(1e-10))];
        for q in [1.0, 1.0 + 0.45 * off] {
            let piece = || NearPiece::chord([p(-q), p(q)]);
            let (a, b) = (piece(), piece());
            let _ = clears_every_stop_old(&piece(), &stops, Reach::of(1e-10), band());
            let t = Instant::now();
            let new = clears_every_stop(&a, &stops, Reach::of(1e-10), band());
            let tn = t.elapsed().as_secs_f64();
            let t = Instant::now();
            let old = clears_every_stop_old(&b, &stops, Reach::of(1e-10), band());
            println!("graze off {off:e} half {q}: new {new} {:.1} us, old {old} {:.1} us", tn * 1e6, t.elapsed().as_secs_f64() * 1e6);
        }
    }
}
