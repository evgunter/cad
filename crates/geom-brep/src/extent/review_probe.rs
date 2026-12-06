//! Reviewer probe (conic-run review): the gauge under the true distance
//! with a sampler of the reviewer's own, and every station on its edge.

use super::*;
use geom_core::{Bounds, Interval, Size};

struct X(u64);
impl X {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn u(&mut self) -> f64 {
        (self.next() >> 11) as f64 / (1u64 << 53) as f64
    }
    fn r(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * self.u()
    }
    fn unit(&mut self) -> Vec3<f64> {
        loop {
            let w = Vec3::new(self.r(-1.0, 1.0), self.r(-1.0, 1.0), self.r(-1.0, 1.0));
            if w.norm() > 0.2 && w.norm() < 1.0 {
                return w.normalize();
            }
        }
    }
}

/// An upper bound of the distance from `p` to the closed curve, within
/// a refinement of the true one: a curve point's distance, never under.
fn dist(c: &Curve3<f64>, p: Point3<f64>) -> f64 {
    let n = 1024usize;
    let tau = core::f64::consts::TAU;
    let d = |t: f64| (p - c.eval(t)).norm();
    let ds: Vec<f64> = (0..n).map(|k| d(tau * k as f64 / n as f64)).collect();
    let mut best = f64::INFINITY;
    for k in 0..n {
        let (l, r) = (ds[(k + n - 1) % n], ds[(k + 1) % n]);
        if ds[k] <= l && ds[k] <= r {
            let dt = tau / n as f64;
            let (mut lo, mut hi) = (tau * k as f64 / n as f64 - dt, tau * k as f64 / n as f64 + dt);
            for _ in 0..50 {
                let (m1, m2) = (lo + (hi - lo) / 3.0, hi - (hi - lo) / 3.0);
                if d(m1) < d(m2) {
                    hi = m2;
                } else {
                    lo = m1;
                }
            }
            best = best.min(d(0.5 * (lo + hi))).min(ds[k]);
        }
    }
    best
}

fn lift(c: &Curve3<f64>) -> Curve3<Interval> {
    c.map_scalar(geom_core::lift::Stated(Interval::from_f64))
}

fn carriers(x: &mut X, shape: usize, scale: f64, far: f64) -> Vec<(String, Curve3<f64>, f64, f64)> {
    let b = scale;
    let a = match shape {
        0 => b,
        1 => b * (1.0 + 1e-9),
        2 => b * x.r(1.0, 3.0),
        3 => b * 1e3,
        4 => b * 1e6,
        _ => b * x.r(0.05, 1.0),
    };
    let axis = x.unit();
    let u = {
        let w = x.unit();
        (w - axis * w.dot(axis)).normalize()
    };
    let centre = Point3::new(x.r(-far, far), x.r(-far, far), x.r(-far, far));
    let held = Curve3::ellipse(centre, axis, Size::fixture(a), Size::fixture(b), u).unwrap();
    let arc = Curve3::ellipse_anchored(
        centre + u * a,
        axis,
        u,
        (Size::fixture(a), Size::fixture(b)),
    )
    .unwrap();
    let mut out = Vec::new();
    for (name, c) in [("centre", held), ("arc", arc)] {
        let th = x.r(0.0, 6.28);
        out.push((format!("{name}"), c.clone(), a, b));
        out.push((format!("{name} reversed"), c.reversed().unwrap(), a, b));
        out.push((format!("{name} seamed {th:.2}"), c.seamed_near(th).unwrap(), a, b));
        out.push((
            format!("{name} seamed {th:.2} reversed"),
            c.seamed_near(th).unwrap().reversed().unwrap(),
            a,
            b,
        ));
    }
    out
}

#[test]
fn probe_gauge_under_distance_f64_and_interval() {
    let mut x = X(0x9E37_79B9_7F4A_7C15);
    let (mut worst_abs, mut worst_rel, mut worst_what) = (f64::NEG_INFINITY, f64::NEG_INFINITY, String::new());
    let (mut worst_box, mut worst_box_what) = (f64::NEG_INFINITY, String::new());
    let (mut n, mut nbox, mut bad, mut badbox, mut nan) = (0usize, 0usize, 0usize, 0usize, 0usize);
    let mut circle_gap: f64 = 0.0;
    let mut min_ratio = [f64::INFINITY; 6];
    let mut by_shape = [(0usize, 0.0f64); 6];
    for round in 0..2 {
        for shape in 0..6 {
            for &scale in &[1e-6, 1e-3, 1.0, 1e3, 1e6] {
                for &far in &[0.0, 50.0, 1e3] {
                    for (name, c, a, b) in carriers(&mut x, shape, scale, far) {
                        let (p0, ppi, pq) = (c.eval(0.0), c.eval(core::f64::consts::PI), c.eval(core::f64::consts::FRAC_PI_2));
                        let ctr = p0.mid(ppi);
                        let (va, vb) = (p0 - ctr, pq - ctr);
                        let nrm = va.cross(vb).normalize();
                        // principal directions from lengths
                        let (maj, min_) = if va.norm() >= vb.norm() { (va, vb) } else { (vb, va) };
                        let f = (maj.norm().powi(2) - min_.norm().powi(2)).max(0.0).sqrt();
                        let fdir = maj.normalize();
                        let t = x.r(0.0, 6.28);
                        let on = c.eval(t);
                        let g = Gauge::of(&c).expect("ellipse");
                        let pts: Vec<(&str, Point3<f64>)> = vec![
                            ("on", on),
                            ("on+1e-9 out", ctr + (on - ctr) * (1.0 + 1e-9)),
                            ("centre", ctr),
                            ("focus+", ctr + fdir * f),
                            ("focus-", ctr - fdir * f),
                            ("major axis", ctr + va * x.r(-1.5, 1.5)),
                            ("minor axis", ctr + vb * x.r(-1.5, 1.5)),
                            ("inside", ctr + va * x.r(-0.7, 0.7) + vb * x.r(-0.7, 0.7)),
                            ("outside", ctr + (va * t.cos() + vb * t.sin()) * x.r(1.0, 3.0)),
                            ("far off plane", ctr + va * x.r(-1.0, 1.0) + nrm * (10.0 * a * if x.u() < 0.5 { 1.0 } else { -1.0 })),
                            ("just off plane", on + nrm * (1e-9 * a)),
                            ("above centre", ctr + nrm * b * x.r(0.1, 2.0)),
                            ("vertex", ctr + va),
                            ("near vertex", ctr + va * (1.0 - 1e-6)),
                        ];
                        for (what, p) in pts {
                            let true_d = dist(&c, p);
                            let got = g.distance_below(p);
                            n += 1;
                            if !got.is_finite() {
                                nan += 1;
                                continue;
                            }
                            let over = got - true_d;
                            let mag = a + (ctr - Point3::new(0.0, 0.0, 0.0)).norm();
                            if over > worst_abs {
                                worst_abs = over;
                            }
                            if over / mag > worst_rel {
                                worst_rel = over / mag;
                                worst_what = format!("round {round} shape {shape} scale {scale} far {far} {name} {what}: gauge {got:e} true {true_d:e} mag {mag:e}");
                            }
                            if over > 4e-16 * mag * 64.0 {
                                bad += 1;
                                by_shape[shape].0 += 1;
                                by_shape[shape].1 = by_shape[shape].1.max(over / true_d.max(1e-300));
                            }
                            if shape == 0 {
                                circle_gap = circle_gap.max((got - true_d).abs() / mag);
                            }
                            if true_d > 1e-6 * a {
                                min_ratio[shape] = min_ratio[shape].min(got / true_d);
                            }
                            // Interval: point and boxes.
                            if (n % 5) == 0 {
                                let li = lift(&c);
                                let gi = Gauge::of(&li).expect("ellipse");
                                for pad in [0.0, 1e-12 * a, 1e-9 * a, 1e-3 * a, 0.3 * a, 2.0 * a] {
                                    let bx = |v: f64| Interval::from_bounds(v - pad, v + pad);
                                    let e = gi.distance_below(Point3::new(bx(p.x), bx(p.y), bx(p.z)));
                                    nbox += 1;
                                    if !(e.lo().is_finite()) {
                                        nan += 1;
                                        continue;
                                    }
                                    let mut least = true_d;
                                    for k in (0..27).step_by(2) {
                                        let o = |i: usize| (((k / 3usize.pow(i as u32)) % 3) as f64 - 1.0) * pad;
                                        least = least.min(dist(&c, Point3::new(p.x + o(0), p.y + o(1), p.z + o(2))));
                                    }
                                    for _ in 0..3 {
                                        least = least.min(dist(&c, Point3::new(p.x + x.r(-pad, pad), p.y + x.r(-pad, pad), p.z + x.r(-pad, pad))));
                                    }
                                    let over = (e.lo() - least) / mag;
                                    if over > worst_box {
                                        worst_box = over;
                                        worst_box_what = format!("shape {shape} scale {scale} far {far} {name} {what} pad {pad:e}: lo {:e} hi {:e} least {least:e}", e.lo(), e.hi());
                                    }
                                    if over > 1e-13 {
                                        badbox += 1;
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    println!("[probe] f64 readings {n}, non-finite {nan}, over by >64ulp·mag: {bad}; worst abs {worst_abs:e}; worst rel {worst_rel:e} at {worst_what}");
    println!("[probe] circle |gauge-true|/mag max {circle_gap:e}; min gauge/true by shape {min_ratio:?}");
    println!("[probe] Interval readings {nbox}, lo over least by >1e-13·mag: {badbox}; worst {worst_box:e} at {worst_box_what}");
    println!("[probe] f64 over-reads by shape (count, worst over/true): {by_shape:?}");
    assert_eq!((bad, badbox, nan), (0, 0, 0));
}

#[test]
fn probe_gauge_answers_for_which_carriers_and_thin_ellipses() {
    let z = Vec3::new(0.0, 0.0, 1.0);
    let xh = Vec3::new(1.0, 0.0, 0.0);
    let o = Point3::new(0.0, 0.0, 0.0);
    let circle = Curve3::circle(o, z, Size::fixture(1.0), xh);
    assert!(Gauge::of(&circle).is_none());
    assert!(Gauge::of(&Curve3::line(o, geom_core::UnitVec3::chord(xh).0)).is_none());
    for ratio in [1e6, 1e8, 1e9, 1e12, 1e15, 1e18, 1e150, 1e200, 1e300] {
        let (a, b) = (1.0, 1.0 / ratio);
        let Ok(e) = Curve3::ellipse(Point3::new(0.3, 0.2, 0.1), Vec3::new(0.3, -0.5, 0.8), Size::fixture(a), Size::fixture(b), Vec3::new(1.0, 0.2, 0.0)) else {
            println!("[thin] ratio {ratio:e}: no ellipse");
            continue;
        };
        let g = Gauge::of(&e).unwrap();
        let ctr = e.eval(0.0).mid(e.eval(core::f64::consts::PI));
        let va = e.eval(0.0) - ctr;
        let p = ctr + va * 0.5;
        let got = g.distance_below(p);
        let li = lift(&e);
        let gi = Gauge::of(&li).unwrap();
        let ei = gi.distance_below(p.map(Interval::from_f64));
        println!("[thin] ratio {ratio:e}: least {:e} det {:e}; f64 at half-major {got:e} (true ~{:e}); Interval [{:e}, {:e}] certified {}", g.least, g.det, dist(&e, p), ei.lo(), ei.hi(), ei.is_certified());
    }
}

#[test]
fn probe_every_station_is_on_its_edge() {
    let mut x = X(0xD1B5_4A32_D192_ED03);
    let tau = core::f64::consts::TAU;
    let mut worst: f64 = 0.0;
    let mut count = 0;
    for trial in 0..400 {
        let scale = [1e-3, 1.0, 50.0][trial % 3];
        let axis = x.unit();
        let u = {
            let w = x.unit();
            (w - axis * w.dot(axis)).normalize()
        };
        let centre = Point3::new(x.r(-5.0, 5.0), x.r(-5.0, 5.0), x.r(-5.0, 5.0));
        let (a, b) = (scale * x.r(0.5, 3.0), scale * x.r(0.2, 0.5));
        let c = match trial % 5 {
            0 => Curve3::ellipse(centre, axis, Size::fixture(a), Size::fixture(b), u).unwrap(),
            1 => Curve3::ellipse_anchored(centre, axis, u, (Size::fixture(a), Size::fixture(b))).unwrap(),
            2 => Curve3::circle(centre, axis, Size::fixture(a), u),
            3 => Curve3::line(centre, geom_core::UnitVec3::chord(u).0),
            _ => {
                let knots = geom_core::KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.0, 0.3, 0.6, 1.0, 1.0, 1.0, 1.0], 3).unwrap();
                let control: Vec<_> = (0..6).map(|_| Point3::new(x.r(-scale, scale), x.r(-scale, scale), x.r(-scale, scale))).collect();
                let weights: Vec<f64> = (0..6).map(|_| x.r(0.2, 5.0)).collect();
                Curve3::Nurbs(std::sync::Arc::new(geom::NurbsCurve3::new(knots, control, weights).unwrap()))
            }
        };
        let span = if trial % 5 == 4 {
            let (s, e) = (x.r(0.0, 0.5), x.r(0.5, 1.0));
            if trial % 2 == 0 { (s, e) } else { (e, s) }
        } else {
            match (trial / 5) % 6 {
                0 => (0.0, tau),
                1 => (tau, 0.0),
                2 => (x.r(4.0, 6.0), x.r(6.5, 9.0)),
                3 => (x.r(-2.0, -0.1), x.r(0.1, 2.0)),
                4 => (x.r(1.0, 3.0), x.r(0.0, 1.0)),
                _ => (x.r(0.0, 3.0), x.r(3.0, 6.0)),
            }
        };
        let st = BoundaryStations::of_boundary([(&c, span)], []);
        assert_eq!(st.0.len(), 5);
        let (lo, hi) = (span.0.min(span.1), span.0.max(span.1));
        let m = 20_000;
        let arc: Vec<Point3<f64>> = (0..=m).map(|k| c.eval(lo + (hi - lo) * k as f64 / m as f64)).collect();
        let step = arc.windows(2).map(|w| (w[1] - w[0]).norm()).fold(0.0, f64::max);
        for (i, s) in st.0.iter().enumerate() {
            let near = arc.iter().map(|q| (*s - *q).norm()).fold(f64::INFINITY, f64::min);
            worst = worst.max(near / step.max(1e-300));
            assert!(near <= 0.5 * step + 1e-12 * scale, "trial {trial} station {i} of {c:?} over {span:?} is {near:e} off its arc (step {step:e})");
            count += 1;
        }
        // Interval: each station box holds a point of the arc within the span.
        let li = lift(&c);
        let sti = BoundaryStations::of_boundary([(&li, (Interval::from_f64(span.0), Interval::from_f64(span.1)))], []);
        for (s, si) in st.0.iter().zip(&sti.0) {
            let holds = |e: Interval, v: f64| e.lo() <= v + 1e-12 * scale.max(1.0) && v - 1e-12 * scale.max(1.0) <= e.hi();
            assert!(holds(si.x, s.x) && holds(si.y, s.y) && holds(si.z, s.z), "trial {trial}: Interval station {si:?} against {s:?}");
            let w = (si.x.hi() - si.x.lo()).max(si.y.hi() - si.y.lo()).max(si.z.hi() - si.z.lo());
            assert!(w <= 1e-9 * scale.max(1.0), "trial {trial}: a station box {w:e} wide");
        }
    }
    println!("[probe] stations checked {count}; worst off-arc in steps {worst:e}");
}

#[test]
fn probe_sigma_of_a_near_circle() {
    let mut x = X(0x1234_5678_9ABC_DEF1);
    for excess in [0.0, 1e-12, 1e-10, 1e-9, 3e-9, 1e-8, 3e-8, 1e-7, 1e-6, 1e-4] {
        let (mut worst_sigma, mut worst_read, mut worst_box): (f64, f64, f64) = (f64::NEG_INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY);
        for _ in 0..400 {
            let b = [1e-3, 1.0, 37.0][(x.next() % 3) as usize];
            let a = b * (1.0 + excess);
            let axis = x.unit();
            let u = {
                let w = x.unit();
                (w - axis * w.dot(axis)).normalize()
            };
            let centre = Point3::new(x.r(-5.0, 5.0), x.r(-5.0, 5.0), x.r(-5.0, 5.0));
            let c = Curve3::ellipse(centre, axis, Size::fixture(a), Size::fixture(b), u).unwrap();
            let g = Gauge::of(&c).unwrap();
            worst_sigma = worst_sigma.max(g.least.sqrt() / b - 1.0);
            // The point twice out along the minor axis: true distance is b exactly (minor vertex is nearest).
            let v = axis.cross(u);
            let p = centre + v * (2.0 * b);
            worst_read = worst_read.max(g.distance_below(p) / b - 1.0);
            let gi = Gauge::of(&lift(&c)).unwrap();
            worst_box = worst_box.max(gi.distance_below(p.map(Interval::from_f64)).lo() / b - 1.0);
        }
        println!("[sigma] a/b-1 = {excess:e}: worst sigma/b-1 {worst_sigma:e}; worst f64 reading/true-1 at 2b on the minor axis {worst_read:e}; worst Interval lo/true-1 {worst_box:e}");
    }
}

/// A circular segment: a chord on the x axis and the short arc of a
/// circle of radius 10 over it (sagitta 0.05). Its run from the chord
/// is the sagitta; a quarter station placed a quarter of the PERIOD on
/// leaves the arc and reads ten units.
#[test]
fn probe_a_short_arcs_quarters_stay_on_its_span() {
    let r = 10.0_f64;
    let sag = 0.05_f64;
    let half = (r * r - (r - sag) * (r - sag)).sqrt();
    let arc = Curve3::circle(
        Point3::new(0.0, sag - r, 0.0),
        Vec3::new(0.0, 0.0, 1.0),
        Size::fixture(r),
        Vec3::new(1.0, 0.0, 0.0),
    );
    let (t0, t1) = ((half / r).acos(), core::f64::consts::PI - (half / r).acos());
    let (dir, len) = geom_core::UnitVec3::chord(Point3::new(-half, 0.0, 0.0) - Point3::new(half, 0.0, 0.0));
    let chord = (Curve3::line(Point3::new(half, 0.0, 0.0), dir), (0.0, len));
    let edges = [chord.clone(), (arc, (t0, t1))];
    let st = BoundaryStations::of_boundary(edges.iter().map(|(c, s)| (c, *s)), []);
    let run = st.run_from_edge(&chord.0, chord.1).length();
    println!("[probe] circular segment of sagitta {sag}: run from its chord {run}");
    assert!(run <= sag + 1e-12 && run >= sag - 1e-12, "{run}");
}

/// Twice out along the major axis of the ellipse (3, 1): 3 from it. The
/// gauge reads 1 there and the pieces read (nearly) 3, so the joined
/// reading must hold the pieces' arm.
#[test]
fn probe_the_pieces_arm_reads_past_the_gauge_outside_a_long_ellipse() {
    let e = Curve3::ellipse(
        Point3::new(0.0, 0.0, 0.0),
        Vec3::new(0.0, 0.0, 1.0),
        Size::fixture(3.0),
        Size::fixture(1.0),
        Vec3::new(1.0, 0.0, 0.0),
    )
    .unwrap();
    let one = BoundaryStations(vec![Point3::new(6.0, 0.0, 0.0)]);
    let run = one.run_from_edge(&e, (0.0, core::f64::consts::TAU)).length();
    let gauge = Gauge::of(&e).unwrap().distance_below(Point3::new(6.0, 0.0, 0.0));
    println!("[probe] twice out along the major axis: joined {run}, gauge {gauge}");
    assert!(run > 2.9 && run <= 3.0 + 1e-12, "{run}");
}
