//! Reviewer probes.
#![allow(clippy::all, clippy::unwrap_used, clippy::expect_used, clippy::panic)]
use std::f64::consts::{PI, TAU};
use std::time::Instant;

use geom::{ApproxWindow, BlendDescription, BlendForm, BlendSupport, NormalSide, NurbsSurface, Surface};
use geom_core::spline::KnotVector;
use geom_core::{Point3, Tol, Vec3};

use super::rows::{certifies, crossing, cylinder, nearest, restated, witnesses, Exact, X, Y, Z};
use super::spine::Band;
use super::{fit_to, SpineStretch, StretchEnd};
use NormalSide::{Against, Along};

fn say(s: String) {
    println!("PROBE {s}");
}

/// A fit whose sections are at spine angle `t(u)`, cubic on each piece of
/// `cuts`, with a triple knot between two pieces.
fn pieced(exact: &Exact, d: &BlendDescription<f64>, pieces: &[(f64, f64, f64, f64)], n: usize) -> NurbsSurface<f64> {
    let r = d.length;
    let row = |t: f64| -> Vec<f64> {
        let t = if t == TAU { 0.0 } else { t };
        let [p, q] = exact.feet(t);
        let mut v = p.to_array().to_vec();
        v.extend(q.to_array());
        if d.form == BlendForm::Ball {
            let c = exact.spine(t);
            let (a, b) = ((p - c) * (1.0 / r), (q - c) * (1.0 / r));
            let cos = a.dot(b);
            let w = ((1.0 + cos) / 2.0).sqrt();
            let m = c + (a + b) * (r / (1.0 + cos));
            v.extend([m.x * w, m.y * w, m.z * w, w]);
        }
        v
    };
    let (mut knots, mut net): (Vec<f64>, Vec<Vec<f64>>) = (vec![], vec![]);
    for (k, &(u0, u1, t0, t1)) in pieces.iter().enumerate() {
        let params: Vec<f64> = (0..=n).map(|i| i as f64 / n as f64).collect();
        let rows: Vec<Vec<f64>> = (0..=n).map(|i| row(if i == n { t1 } else { t0 + (t1 - t0) * i as f64 / n as f64 })).collect();
        let (kv, mut c) = geom::curves::fit::interpolate_columns(&params, 3, &rows).unwrap();
        c[0] = rows[0].clone();
        *c.last_mut().unwrap() = rows[n].clone();
        let ks: Vec<f64> = kv.knots().iter().map(|x| if *x == 1.0 { u1 } else { u0 + (u1 - u0) * x }).collect();
        if k == 0 {
            knots.extend_from_slice(&ks[..ks.len() - 1]);
            net.extend(c);
        } else {
            knots.extend_from_slice(&ks[4..ks.len() - 1]);
            net.extend(c.into_iter().skip(1));
        }
    }
    knots.push(*knots.last().unwrap());
    let ku = KnotVector::clamped(knots, 3).unwrap();
    let across = if d.form == BlendForm::Ball { 2 } else { 1 };
    let kv = KnotVector::bezier(across, (0.0, 1.0)).unwrap();
    let (mut control, mut weights) = (vec![], vec![]);
    for r in &net {
        control.push(Point3::new(r[0], r[1], r[2]));
        weights.push(1.0);
        if d.form == BlendForm::Ball {
            let w = r[9];
            control.push(Point3::new(r[6] / w, r[7] / w, r[8] / w));
            weights.push(w);
        }
        control.push(Point3::new(r[3], r[4], r[5]));
        weights.push(1.0);
    }
    NurbsSurface::new(ku, kv, control, weights).unwrap()
}

/// Folds at a triple knot, through the public certifying door.
#[test]
fn p1_folds() {
    const EPS: f64 = 1e-6;
    let tol = Tol::witness();
    for (name, d, _) in witnesses() {
        let exact = Exact::of(&d);
        let pi = PI;
        for (what, pieces) in [
            ("once round, smooth halves (control)", vec![(0.0, 0.5, 0.0, pi), (0.5, 1.0, pi, TAU)]),
            ("out half way and back, closed", vec![(0.0, 0.5, 0.0, pi), (0.5, 1.0, pi, 0.0)]),
            ("open, 0->2->1 rad", vec![(0.0, 0.5, 0.0, 2.0), (0.5, 1.0, 2.0, 1.0)]),
            ("open zigzag 0->2->1->3", vec![(0.0, 0.25, 0.0, 2.0), (0.25, 0.5, 2.0, 1.0), (0.5, 1.0, 1.0, 3.0)]),
        ] {
            let fit = pieced(&exact, &d, &pieces, 48);
            let r = certifies(&d, &fit, EPS);
            // The far point of the band, and how far the fit is from it.
            let far = exact.at(1.5 * PI, 0.5);
            let miss = nearest(far, 1.0, |u, v| fit.eval(u, v));
            let public = crate::offset_fit::certify_offset_over(
                &geom::SurfaceDescription::Blend(std::sync::Arc::new(d.clone())),
                &fit, ApproxWindow::of(&fit), tol);
            say(format!("fold | {name} | {what} | {} | public door at run eps {:.0e}: {} | band point at 3pi/2 is {miss:.2e} m from the fit",
                match &r { Ok(c) => format!("CERTIFIES hull {:.2e}", c.hull_sup), Err(e) => format!("refuses {e:?}") },
                tol.eps(), if public.is_ok() {"CERTIFIES"} else {"refuses"}));
        }
    }
}

fn planes(form: BlendForm, turn: f64, r: f64, len: f64, scale: f64) -> (BlendDescription<f64>, SpineStretch<f64>) {
    // Two planes along z whose normals stand `turn` apart.
    let n = [X, X * turn.cos() + Y * turn.sin()];
    let u = [Y, Y * turn.cos() - X * turn.sin()];
    let o = Point3::new(0.0, 0.0, 0.0);
    let s = [0, 1].map(|i| BlendSupport { surface: Surface::Plane { frame: geom::Frame::new(o, n[i], u[i]) }, side: Along });
    // centre c with c.n0 = c.n1 = r
    let b = (n[0] + n[1]) * (r / (1.0 + turn.cos()));
    let start = if form == BlendForm::Ball { o + b } else { o };
    (BlendDescription { form, supports: s, length: r, witness: start },
     SpineStretch { start, along: Z, end: StretchEnd::At(start + Z * (len * scale)) })
}

/// The bad fits that only the tilt, or only the cover, stops.
#[test]
fn p2_terms() {
    const EPS: f64 = 1e-6;
    // Cover: a shallow arc whose middle control point is past the far end.
    for turn in [0.02, 0.04, 0.06] {
        let r = 1e-3;
        let (d, s) = planes(BlendForm::Ball, turn, r, 0.01, 1.0);
        let fit = fit_to(&d, &s, EPS / 16.0).unwrap();
        for m in [1.0, 1.5, 2.0, 3.0] {
            let bad = restated(&fit, |s| {
                let (a, b) = (s[0].0, s[2].0);
                let w = s[1].1;
                let mid = s[1].0 * (1.0 / w) + (b - a) * (m - 0.5);
                vec![s[0], (mid * w, w), s[2]]
            });
            // Distance to the band: a cylinder's strip about the line, in the plane z = const.
            let c = d.witness;
            let mut worst = 0.0f64;
            for k in 0..=200 {
                let p = bad.eval(0.5, k as f64 / 200.0);
                let q = Point3::new(p.x, p.y, 0.0) - c;
                // m0 = -n0, m1 = -n1
                let ang = (-q.y).atan2(-q.x);
                let cl = ang.clamp(0.0, turn);
                let on = Vec3::new(-cl.cos(), -cl.sin(), 0.0) * r;
                worst = worst.max((q - on).norm());
            }
            say(format!("cover | DROP={:?} | arc {turn} rad, middle at {m} of the chord | off the band by {:.2e} | {}", std::env::var("DROP").ok(), worst,
                match certifies(&d, &bad, EPS) { Ok(c) => format!("CERTIFIES hull {:.2e}", c.hull_sup), Err(e) => format!("refuses {e:?}") }));
        }
    }
    // The tilt again, where the band curves hard beside a small post.
    for (post, r, eps) in [(1e-5, 1e-3, 1e-9), (1e-4, 1e-1, 1e-7), (1e-5, 1e-1, 1e-7), (1e-4, 1e-1, 1e-8)] {
        let floor = Surface::Plane { frame: geom::Frame::new(Point3::new(0.0, 0.0, 0.0), Z, X) };
        let at = |t: f64| Point3::new((post + r) * t.cos(), (post + r) * t.sin(), r);
        let d = BlendDescription { form: BlendForm::Ball, length: r, witness: at(0.0),
            supports: [BlendSupport { surface: floor, side: Along }, BlendSupport { surface: cylinder(Z, X, post), side: Along }] };
        let fit = match fit_to(&d, &SpineStretch { start: at(0.0), along: Y, end: StretchEnd::Closes }, eps / 64.0) { Ok(f) => f, Err(e) => { say(format!("tilt2 | no fit {post} {r}: {e:?}")); continue } };
        for share in [0.9, 1.0, 1.05, 1.085, 1.1] {
            let by = share * (eps * r).sqrt();
            let bad = restated(&fit, |s| {
                let p = s[1].0 * (1.0 / s[1].1);
                let t = Vec3::new(-p.y, p.x, 0.0).normalize();
                vec![s[0], ((p + t * by) * s[1].1, s[1].1), s[2]]
            });
            let mut worst = 0.0f64;
            for i in 0..20 { for k in 0..=400 {
                let p = bad.eval((i as f64 + 0.31) / 20.0, k as f64 / 400.0);
                let ring = p.x.hypot(p.y) - (post + r);
                worst = worst.max((ring.hypot(p.z - r) - r).abs());
            }}
            let held = super::certificate::measure(&Band::of(&d).unwrap(), &bad).unwrap().certificate.hull_sup;
            say(format!("tilt2 | DROP={:?} | post {post:.0e} r {r:.0e} eps {eps:.0e} middle pushed {by:.2e} | off the band by {:.3} eps, bound {:.3} eps | {}", std::env::var("DROP").ok(), worst / eps, held / eps,
                if certifies(&d, &bad, eps).is_ok() { "CERTIFIES" } else { "refuses" }));
        }
    }
    // Tilt: a thin post on a floor under a large ball, the arc's middle pushed along the spine.
    for (post, r) in [(0.02e-3, 1e-3), (0.05e-3, 1e-3), (0.2e-3, 1e-3)] {
        let floor = Surface::Plane { frame: geom::Frame::new(Point3::new(0.0, 0.0, 0.0), Z, X) };
        let at = |t: f64| Point3::new((post + r) * t.cos(), (post + r) * t.sin(), r);
        let d = BlendDescription { form: BlendForm::Ball, length: r, witness: at(0.0),
            supports: [BlendSupport { surface: floor, side: Along }, BlendSupport { surface: cylinder(Z, X, post), side: Along }] };
        let fit = fit_to(&d, &SpineStretch { start: at(0.0), along: Y, end: StretchEnd::Closes }, EPS / 64.0).unwrap();
        for by in [10e-6, 20e-6, 30e-6, 40e-6, 50e-6, 60e-6] {
            let bad = restated(&fit, |s| {
                let p = s[1].0 * (1.0 / s[1].1);
                let t = Vec3::new(-p.y, p.x, 0.0).normalize();
                vec![s[0], ((p + t * by) * s[1].1, s[1].1), s[2]]
            });
            let mut worst = 0.0f64;
            for i in 0..20 { for k in 0..=40 {
                let p = bad.eval((i as f64 + 0.31) / 20.0, k as f64 / 40.0);
                let ring = p.x.hypot(p.y) - (post + r);
                worst = worst.max((ring.hypot(p.z - r) - r).abs());
            }}
            say(format!("tilt | DROP={:?} | post {post:.0e} r {r:.0e} middle pushed {by:.0e} | off the band by {worst:.2e} | {}", std::env::var("DROP").ok(),
                match certifies(&d, &bad, EPS) { Ok(c) => format!("CERTIFIES hull {:.2e}", c.hull_sup), Err(e) => format!("refuses {e:?}") }));
        }
    }
}

fn attempt(label: &str, d: &BlendDescription<f64>, s: &SpineStretch<f64>, eps: f64) -> Option<NurbsSurface<f64>> {
    let t = Instant::now();
    let r = fit_to(d, s, eps);
    let took = t.elapsed().as_secs_f64();
    match r {
        Ok(f) => {
            let t = Instant::now();
            let c = certifies(d, &f, eps);
            say(format!("{label} | eps {eps:.0e} | OK {} sections, fit {took:.2}s cert {:.2}s, {}", f.control().len() / f.knot_values_v().structure().control_count(), t.elapsed().as_secs_f64(),
                match c { Ok(c) => format!("hull/eps {:.3}", c.hull_sup / eps), Err(e) => format!("RECERT FAILS {e:?}") }));
            Some(f)
        }
        Err(e) => { say(format!("{label} | eps {eps:.0e} | {took:.2}s REFUSES {e:?} :: {e}")); None }
    }
}

fn tilted_pair(form: BlendForm, big: f64, small: f64, angle: f64, sides: [NormalSide; 2], r: f64, swap: bool, off: f64) -> (BlendDescription<f64>, SpineStretch<f64>) {
    // Big about z, small about an axis `angle` from z in the xz plane, shifted by off along y.
    let sg = |s: NormalSide| if s == Along { 1.0 } else { -1.0 };
    let axis = Vec3::new(angle.sin(), 0.0, angle.cos());
    let up = Vec3::new(-angle.cos(), 0.0, angle.sin());
    let lv = [0, 1].map(|k| if form == BlendForm::Ball { sg(sides[k]) * r } else { 0.0 });
    // point: o + axis*s + up*(small+l1), with |xy| = big + l0, y = off
    let (b, a) = (big + lv[0], small + lv[1]);
    let x = (b * b - off * off).sqrt();
    let s = (x - up.x * a) / axis.x;
    let start = Point3::new(0.0, off, 0.0) + axis * s + up * a;
    let c1 = Surface::Cylinder { frame: geom::Frame::new(Point3::new(0.0, 0.0, 0.0), Z, X), radius: geom::Radius::fixture(big, Tol::witness()) };
    let c2 = Surface::Cylinder { frame: geom::Frame::new(Point3::new(0.0, off, 0.0), axis, up), radius: geom::Radius::fixture(small, Tol::witness()) };
    let mut supports = [BlendSupport { surface: c1, side: sides[0] }, BlendSupport { surface: c2, side: sides[1] }];
    if swap { supports.reverse(); }
    (BlendDescription { form, supports, length: r, witness: start }, SpineStretch { start, along: Y, end: StretchEnd::Closes })
}

/// Good fits, over a spread.
#[test]
fn p3_spread() {
    let forms = [BlendForm::Ball, BlendForm::Chamfer];
    for form in forms {
        for k in [1e-3, 1e-1, 1.0, 1e2, 1e3] {
            for eps in [1e-6, 1e-9] {
                let (d, s) = crossing(form, (0.010 * k, 0.006 * k), [Along, Along], 0.001 * k);
                attempt(&format!("size {form:?} big radius {:.0e} m", 0.01 * k), &d, &s, eps);
            }
        }
        for sides in [[Along, Along], [Along, Against], [Against, Along], [Against, Against]] {
            for swap in [false, true] {
                let (d, s) = tilted_pair(form, 0.01, 0.006, PI / 2.0, sides, 0.0008, swap, 0.0);
                attempt(&format!("sides {form:?} {sides:?} swap {swap}"), &d, &s, 1e-6);
            }
        }
        for deg in [90.0f64, 60.0, 40.0, 25.0, 15.0, 8.0, 4.0, 2.0] {
            let (d, s) = tilted_pair(form, 0.01, 0.006, deg.to_radians(), [Along, Along], 0.0008, false, 0.0);
            attempt(&format!("angle {form:?} {deg} deg"), &d, &s, 1e-6);
        }
        for r in [1e-3, 1e-4, 1e-5, 1e-6, 1e-7] {
            let (d, s) = crossing(form, (0.010, 0.006), [Along, Along], r);
            attempt(&format!("thin {form:?} length {r:.0e}"), &d, &s, 1e-6);
            attempt(&format!("thin {form:?} length {r:.0e}"), &d, &s, 1e-9);
        }
        for turn in [3.1, 2.5, 1.0, 0.1, 0.01, 1e-3, 1e-4] {
            let (d, s) = planes(form, turn, 1e-3, 0.05, 1.0);
            attempt(&format!("planes {form:?} normals {turn} rad apart"), &d, &s, 1e-6);
        }
    }
}

/// Near-equal radii, near the end of the loop, near neighbours.
#[test]
fn p4_loops() {
    for form in [BlendForm::Ball, BlendForm::Chamfer] {
        for small in [9e-3, 9.9e-3, 9.99e-3, 9.999e-3, 9.99999e-3] {
            let (d, s) = crossing(form, (0.010, small), [Along, Along], 0.0005);
            attempt(&format!("near-equal {form:?} small {small}"), &d, &s, 1e-6);
        }
        // A stretch that is nearly the whole loop.
        let (d, s) = crossing(form, (0.010, 0.006), [Along, Along], 0.001);
        let ex = Exact::of(&d);
        for gap in [1.0, 0.3, 0.1, 0.03, 0.01, 1e-3, 1e-4, 1e-5] {
            for eps in [1e-6, 1e-9] {
                let s = SpineStretch { end: StretchEnd::At(ex.spine(TAU - gap)), ..s };
                attempt(&format!("nearly whole {form:?} gap {gap} rad ({:.1e} m)", gap * 0.007), &d, &s, eps);
            }
        }
        // Witness off the stretch: same branch, the other side of the loop.
        let part = SpineStretch { end: StretchEnd::At(ex.spine(2.0)), ..s };
        for t in [0.0, 1.0, 2.0, 2.05, 2.3, 4.0] {
            let mut w = d.clone();
            w.witness = ex.spine(t);
            attempt(&format!("witness {form:?} at {t} rad of a 0..2 rad stretch"), &w, &part, 1e-6);
        }
        for eps in [1e-6] {
            attempt(&format!("empty stretch {form:?}"), &d, &SpineStretch { end: StretchEnd::At(s.start), ..s }, eps);
            attempt(&format!("end on the other loop {form:?}"), &d, &SpineStretch { end: StretchEnd::At(Point3::new(-s.start.x, 0.0, s.start.z)), ..s }, eps);
        }
    }
}

struct Rng(u64);
impl Rng {
    fn f(&mut self) -> f64 {
        self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
    fn s(&mut self) -> f64 { 2.0 * self.f() - 1.0 }
    fn v(&mut self) -> Vec3<f64> { Vec3::new(self.s(), self.s(), self.s()).normalize() }
}

/// How close to ε mints come, and what a turn, a shift or a mirror does.
#[test]
fn p6_margin() {
    let mut rng = Rng(0x9e3779b97f4a7c15);
    for eps in [1e-6, 1e-9] {
        let (mut ratios, mut refused, mut moves) = (vec![], 0, 0);
        let mut worst_growth = 0.0f64;
        for k in 0..if eps == 1e-6 { 80 } else { 16 } {
            let form = if k % 2 == 0 { BlendForm::Ball } else { BlendForm::Chamfer };
            let big = 0.005 + 0.02 * rng.f();
            let small = big * (0.2 + 0.7 * rng.f());
            let r = small * (0.03 + 0.2 * rng.f());
            let sides = [if rng.f() < 0.5 { Along } else { Against }, if rng.f() < 0.5 { Along } else { Against }];
            let (d, s) = tilted_pair(form, big, small, 0.9 + 0.67 * rng.f(), sides, r, rng.f() < 0.5, 0.0);
            let fit = match fit_to(&d, &s, eps) { Ok(f) => f, Err(e) => { say(format!("margin mint refuses {form:?} {big} {small} {r} {sides:?}: {e:?}")); continue } };
            let h = certifies(&d, &fit, eps).unwrap().hull_sup;
            ratios.push(h / eps);
            for m in 0..6 {
                let axis = rng.v();
                let ang = 6.0 * rng.s();
                let shift = rng.v() * [0.0, 0.1, 1.0][m % 3];
                let mirror = m >= 3;
                let turn = |v: Vec3<f64>| {
                    let (c, s) = (ang.cos(), ang.sin());
                    let w = v * c + axis.cross(v) * s + axis * (axis.dot(v) * (1.0 - c));
                    if mirror { Vec3::new(-w.x, w.y, w.z) } else { w }
                };
                let map = |p: Point3<f64>| Point3::new(0.0, 0.0, 0.0) + turn(p - Point3::new(0.0, 0.0, 0.0)) + shift;
                let mut e = d.clone();
                e.witness = map(d.witness);
                for b in &mut e.supports {
                    if let Surface::Cylinder { frame, .. } = &mut b.surface {
                        *frame = geom::Frame::new(map(frame.origin()), turn(frame.axis()), turn(frame.u_ref()));
                    }
                }
                let image = fit.map_points(map);
                moves += 1;
                match certifies(&e, &image, eps) {
                    Ok(c) => worst_growth = worst_growth.max(c.hull_sup / h - 1.0),
                    Err(er) => { refused += 1; say(format!("margin moved refuses: minted {:.6} eps, mirror {mirror}, shift {}: {er:?}", h / eps, shift.norm())); }
                }
            }
        }
        ratios.sort_by(f64::total_cmp);
        let q = |p: f64| ratios[((ratios.len() - 1) as f64 * p) as usize];
        say(format!("margin | eps {eps:.0e} | {} mints: hull/eps min {:.3} median {:.3} p90 {:.3} max {:.5} | {refused} of {moves} images refuse | worst relative growth {worst_growth:.2e}",
            ratios.len(), q(0.0), q(0.5), q(0.9), q(1.0)));
    }
}

/// Random damage near ε: whatever certifies is within ε by the oracle.
#[test]
fn p7_fuzz() {
    const EPS: f64 = 1e-6;
    let mut rng = Rng(77);
    let (mut ok, mut bad, mut tightest) = (0, 0, 0.0f64);
    for (name, d, s) in witnesses() {
        let fit = fit_to(&d, &s, EPS / 16.0).unwrap();
        let exact = Exact::of(&d);
        let across = fit.knot_values_v().structure().control_count();
        let rows = fit.control().len() / across;
        let knots = fit.knot_values_u().values().to_vec();
        for k in 0..60 {
            let i = 2 + (rng.f() * (rows - 4) as f64) as usize;
            let j = (rng.f() * across as f64) as usize;
            let mut control = fit.control().to_vec();
            let mut weights = fit.weights().to_vec();
            let size = EPS * [0.2, 0.5, 1.0, 2.0, 4.0, 30.0][k % 6];
            control[i * across + j] = control[i * across + j] + rng.v() * size;
            if across == 3 && k % 4 == 0 { weights[i * 3 + 1] *= 1.0 + rng.s() * 0.02; }
            let f = NurbsSurface::new(fit.knot_values_u().clone(), fit.knot_values_v().clone(), control, weights).unwrap();
            let Ok(c) = certifies(&d, &f, EPS) else { bad += 1; continue };
            ok += 1;
            let (a, b) = (knots[i], knots[i + 4]);
            let mut worst = 0.0f64;
            for x in 1..6 { for v in [0.0, 0.25, 0.5, 0.75, 1.0] {
                let u = a + (b - a) * x as f64 / 6.0;
                worst = worst.max(nearest(f.eval(u, v), TAU, |t, v| exact.at(t, v)));
            }}
            if worst > c.hull_sup { say(format!("fuzz | {name} row {i} col {j} size {size:.1e} | UNSOUND {worst:.3e} > {:.3e}", c.hull_sup)); }
            tightest = tightest.max(worst / c.hull_sup);
        }
        // Nets that hold no number, and extreme weights.
        for (what, x) in [("NaN", f64::NAN), ("inf", f64::INFINITY), ("huge", 1e300)] {
            for at in [0, 7, fit.control().len() - 1] {
                let mut control = fit.control().to_vec();
                control[at].y = x;
                let r = NurbsSurface::new(fit.knot_values_u().clone(), fit.knot_values_v().clone(), control, fit.weights().to_vec());
                say(format!("poison | {name} | {what} at {at} | {}", match r { Err(e) => format!("no spline: {e:?}"), Ok(f) => match certifies(&d, &f, EPS) { Ok(_) => "CERTIFIES".into(), Err(e) => format!("refuses {e:?}") } }));
            }
        }
        if across == 3 {
            for w in [1e-300, 1e-12, 1e-3, 0.5, 2.0, 1e3, 1e12] {
                let f = restated(&fit, |s| vec![s[0], (s[1].0 * w, s[1].1 * w), s[2]]);
                say(format!("weights | {name} | middle weights x{w:.0e} | {}", match certifies(&d, &f, EPS) { Ok(_) => "CERTIFIES".into(), Err(e) => format!("refuses {e:?}") }));
            }
            // Slip both feet together: the arc turned about the centre.
            // Weights uneven, same arc: [1, w, 1] is held, so a sheared parameter needs unit ends.
        }
        for other in [d.length + 1.5 * EPS, d.length - 1.5 * EPS, d.length * 1.01] {
            let mut e = d.clone();
            e.length = other;
            say(format!("radius | {name} | described {other:.7} fitted {:.7} | {}", d.length, match certifies(&e, &fit, EPS) { Ok(c) => format!("CERTIFIES {:.2e}", c.hull_sup), Err(e) => format!("refuses {e:?}") }));
        }
    }
    say(format!("fuzz | {ok} certify, {bad} refuse; largest oracle distance over bound {tightest:.3}"));
}

/// How it grows.
#[test]
fn p9_cost() {
    for (name, d, s) in witnesses() {
        for eps in [1e-5, 1e-6, 1e-8, 1e-9, 1e-10, 1e-11, 1e-12, 1e-13] {
            attempt(&format!("cost {name}"), &d, &s, eps);
        }
    }
}

/// Where a chamfer's band stops being served.
#[test]
fn p5_chamfer_reach() {
    for (sides, name) in [([Along, Along], "in the corner outside"), ([Against, Along], "hole through a shaft, in the material")] {
        for deg in [90.0f64, 75.0, 60.0, 45.0, 35.0, 30.0, 25.0, 15.0] {
            for share in [0.02, 0.05, 0.1, 0.2, 0.3, 0.5] {
                let small = 0.003;
                let (d, s) = tilted_pair(BlendForm::Chamfer, 0.01, small, deg.to_radians(), sides, small * share, false, 0.0);
                attempt(&format!("reach {name} {deg} deg, setback {share} of the 3 mm hole's radius | FIX {:?}", std::env::var("FIX").ok()), &d, &s, 1e-6);
            }
        }
    }
}

/// Whether the refused chamfers fold, and what smaller tolerances do.
#[test]
fn p8_chamfer_folds() {
    use geom_core::Real as _;
    for (sides, name) in [([Along, Along], "outside"), ([Against, Along], "hole")] {
        for deg in [90.0f64, 75.0, 60.0, 45.0, 35.0, 25.0, 15.0] {
            for share in [0.1, 0.2, 0.3, 0.4, 0.5] {
                let small = 0.003;
                let (d, s) = tilted_pair(BlendForm::Chamfer, 0.01, small, deg.to_radians(), sides, small * share, false, 0.0);
                let label = format!("chamfer {name} {deg} deg setback {share} | FIX {:?}", std::env::var("FIX").ok());
                if true { say(format!("{label} | 1e-6 {}", if fit_to(&d, &s, 1e-6).is_ok() { "OK" } else { "REFUSES" })); } else if let Ok(f) = fit_to(&d, &s, 1e-6) {
                    // How fast each iso-curve runs along the edge's tangent,
                    // over how fast the edge itself does: a fold is a sign change.
                    let mut least = f64::INFINITY;
                    let chart = Surface::Nurbs(std::sync::Arc::new(f.clone()));
                    let band = Band::of(&d).unwrap();
                    for i in 0..400 {
                        let u = i as f64 / 400.0;
                        let sp = |u: f64| band.spine_of_feet([f.eval(u, 0.0), f.eval(u, 1.0)]).unwrap();
                        let h = 1e-5;
                        let u = u.clamp(h, 1.0 - h);
                        let t = (sp(u + h) - sp(u - h)) * (0.5 / h);
                        for v in [0.0, 0.5, 1.0] {
                            least = least.min(chart.jet(u, v).du.dot(t) / t.dot(t));
                        }
                    }
                    say(format!("{label} | 1e-6 OK, least speed along the edge over the edge's own {least:.3}"));
                } else { say(format!("{label} | 1e-6 REFUSES")); }
                for eps in [1e-9, 1e-12] {
                    if deg != 90.0 && deg != 60.0 { continue }
                    let r = fit_to(&d, &s, eps);
                    say(format!("{label} | eps {eps:.0e} {}", match r { Ok(f) => format!("OK {}", f.control().len() / 2), Err(e) => format!("REFUSES {e:?}") }));
                }
            }
        }
    }
}

#[test]
fn p6b_margin_fine() {
    let mut rng = Rng(5);
    let eps = 1e-12;
    for (name, d, s) in witnesses() {
        let fit = fit_to(&d, &s, eps).unwrap();
        let h = certifies(&d, &fit, eps).unwrap().hull_sup;
        for m in 0..4 {
            let axis = rng.v(); let ang = 6.0 * rng.s(); let shift = rng.v() * [0.0, 0.01, 0.1, 1.0][m];
            let turn = |v: Vec3<f64>| { let (c, s) = (ang.cos(), ang.sin()); v * c + axis.cross(v) * s + axis * (axis.dot(v) * (1.0 - c)) };
            let map = |p: Point3<f64>| Point3::new(0.0, 0.0, 0.0) + turn(p - Point3::new(0.0, 0.0, 0.0)) + shift;
            let mut e = d.clone();
            e.witness = map(d.witness);
            for b in &mut e.supports { if let Surface::Cylinder { frame, .. } = &mut b.surface { *frame = geom::Frame::new(map(frame.origin()), turn(frame.axis()), turn(frame.u_ref())); } }
            say(format!("margin 1e-12 | {name} minted {:.4} eps, moved {} m | {}", h / eps, shift.norm(), match certifies(&e, &fit.map_points(map), eps) { Ok(c) => format!("OK, {:.4} eps", c.hull_sup / eps), Err(e) => format!("REFUSES {e:?}") }));
        }
    }
}

/// The coordinator's angles, and the spread of spine solves.
#[test]
fn q3_angles() {
    let (mut ok, mut no) = (0, 0);
    for eps in [1e-6, 1e-9] {
        for form in [BlendForm::Ball, BlendForm::Chamfer] {
            for sides in [[Along, Along], [Against, Along]] {
                for deg in [60.0f64, 45.0, 30.0, 20.0, 10.0, 7.0, 5.0, 3.0, 2.0] {
                    let (d, s) = tilted_pair(form, 0.010, 0.004, deg.to_radians(), sides, 0.0005, false, 0.0);
                    let t = Instant::now();
                    match fit_to(&d, &s, eps) {
                        Ok(f) => { ok += 1; if deg < 6.0 { say(format!("angle {deg} {form:?} {sides:?} {eps:.0e} OK {} rows {:.1}s, recertifies {}", f.knot_values_u().structure().control_count(), t.elapsed().as_secs_f64(), certifies(&d, &f, eps).is_ok())); } }
                        Err(e) => { no += 1; say(format!("angle {deg} {form:?} {sides:?} {eps:.0e} REFUSES {:.1}s {e:?} :: {e}", t.elapsed().as_secs_f64())); }
                    }
                }
            }
        }
    }
    say(format!("angles {ok} fit, {no} refuse"));
}

/// Other radii, offsets of the axes and setbacks: shapes not in the author's sweep.
#[test]
fn q3b_random() {
    let mut rng = Rng(0xdead_beef_1234_5677);
    let (mut ok, mut no) = (0, 0);
    for _ in 0..120 {
        let form = if rng.f() < 0.5 { BlendForm::Ball } else { BlendForm::Chamfer };
        let big = 0.004 + 0.03 * rng.f();
        let small = big * (0.15 + 0.7 * rng.f());
        let off = (big - small) * 0.8 * rng.f();
        let r = small * (0.02 + 0.4 * rng.f());
        let deg = 8.0 + 82.0 * rng.f();
        let sides = [if rng.f() < 0.5 { Along } else { Against }, if rng.f() < 0.5 { Along } else { Against }];
        let (d, s) = tilted_pair(form, big, small, deg.to_radians(), sides, r, rng.f() < 0.5, off);
        if !(d.witness.x.is_finite()) { continue }
        let t = Instant::now();
        match fit_to(&d, &s, 1e-6) {
            Ok(f) => { ok += 1; if certifies(&d, &f, 1e-6).is_err() { say("RECERT FAILS".into()); } }
            Err(e) => { no += 1; say(format!("random {form:?} {sides:?} big {big:.5} small {small:.5} off {off:.5} r {r:.5} {deg:.1} deg REFUSES {:.1}s {e:?}", t.elapsed().as_secs_f64())); }
        }
    }
    say(format!("random {ok} fit, {no} refuse"));
}

/// Folds of other shapes: long after the start, a double knot, a mirrored
/// order, and reversed whole fits, which must still certify.
#[test]
fn q1_signs() {
    const EPS: f64 = 1e-6;
    for (name, d, _) in witnesses() {
        let exact = Exact::of(&d);
        for (what, pieces, want) in [
            ("once round backwards", vec![(0.0, 0.5, TAU, PI), (0.5, 1.0, PI, 0.0)], true),
            ("open backwards", vec![(0.0, 0.5, 3.0, 1.5), (0.5, 1.0, 1.5, 0.0)], true),
            ("backwards then forwards", vec![(0.0, 0.5, 2.0, 0.0), (0.5, 1.0, 0.0, 1.0)], false),
            ("fold by 1e-3 rad late", vec![(0.0, 0.5, 0.0, 3.0), (0.5, 0.6, 3.0, 2.999), (0.6, 1.0, 2.999, 4.0)], false),
            ("round, back a little, and home", vec![(0.0, 0.5, 0.0, 4.0), (0.5, 0.6, 4.0, 3.8), (0.6, 1.0, 3.8, TAU)], false),
        ] {
            let fit = pieced(&exact, &d, &pieces, 48);
            let r = certifies(&d, &fit, EPS);
            say(format!("sign | {name} | {what} | {} | {r:?}", if r.is_ok() == want { "AS WANTED" } else { "WRONG" }));
        }
        // The description with its two supports exchanged, and the fit read across.
        let mut e = d.clone();
        e.supports.reverse();
        let fit = pieced(&exact, &d, &[(0.0, 0.5, 0.0, PI), (0.5, 1.0, PI, 0.0)], 48);
        let across = if d.form == BlendForm::Ball { 3 } else { 2 };
        let flip = |c: &[Point3<f64>]| c.chunks(across).flat_map(|r| r.iter().rev().copied().collect::<Vec<_>>()).collect::<Vec<_>>();
        let w: Vec<f64> = fit.weights().chunks(across).flat_map(|r| r.iter().rev().copied().collect::<Vec<_>>()).collect();
        let f = NurbsSurface::new(fit.knot_values_u().clone(), fit.knot_values_v().clone(), flip(fit.control()), w).unwrap();
        say(format!("sign | {name} | folded, supports exchanged | {}", if certifies(&e, &f, EPS).is_err() { "AS WANTED" } else { "WRONG" }));
    }
}

/// What the requests that cannot be answered say, and what a hard one costs.
#[test]
fn q6_requests() {
    for (name, d, s) in witnesses() {
        let ex = Exact::of(&d);
        for (what, a, b) in [("ends 1.1 eps apart", 0.0, TAU - 1.5e-4), ("ends 3 um apart", 0.0, TAU - 4e-4), ("witness 0.02 rad off", 0.02, 1.0), ("witness 0.002 rad off", 0.002, 1.0)] {
            let st = SpineStretch { start: ex.spine(a), along: s.along, end: StretchEnd::At(ex.spine(b)) };
            attempt(&format!("request {name} {what}"), &d, &st, 1e-6);
        }
        for w in [0.0, 1e-5, 1e-4, 3e-4] {
            let mut e = d.clone();
            e.witness = d.witness + Vec3::new(0.3, 0.5, 0.8).normalize() * w;
            attempt(&format!("request {name} witness {w} m off the spine"), &e, &s, 1e-6);
        }
    }
}

/// The random cases that refuse, one by one.
#[test]
fn q9_refused() {
    let mut rng = Rng(0xdead_beef_1234_5677);
    for _ in 0..120 {
        let form = if rng.f() < 0.5 { BlendForm::Ball } else { BlendForm::Chamfer };
        let big = 0.004 + 0.03 * rng.f();
        let small = big * (0.15 + 0.7 * rng.f());
        let off = (big - small) * 0.8 * rng.f();
        let r = small * (0.02 + 0.4 * rng.f());
        let deg = 8.0 + 82.0 * rng.f();
        let sides = [if rng.f() < 0.5 { Along } else { Against }, if rng.f() < 0.5 { Along } else { Against }];
        let swap = rng.f() < 0.5;
        let near = |a: f64, b: f64| (a - b).abs() < 1e-4;
        if !(near(r, 0.00627) && near(deg / 100.0, 0.149) || near(r, 0.00231) && near(big, 0.01069) || near(r, 0.00065) && near(big, 0.03104)) { continue }
        let (d, s) = tilted_pair(form, big, small, deg.to_radians(), sides, r, swap, off);
        say(format!("case {form:?} {sides:?} {big} {small} off {off} r {r} deg {deg} start {:?}", s.start));
        for r in [r, 0.6 * r, 0.3 * r] {
            let (d, s) = tilted_pair(form, big, small, deg.to_radians(), sides, r, swap, off);
            attempt(&format!("  setback {r:.5}"), &d, &s, 1e-6);
            let band = Band::of(&d).unwrap();
            // The least speed of the feet along the edge over the edge's own.
            let ex: Vec<_> = Vec::<f64>::new(); let _ = ex; let _ = band;
        }
        let _ = d;
    }
}
/// Off-axis pairs in number, the march alone being what may fail.
#[test]
fn q10_offset_axes() {
    let mut rng = Rng(424242);
    let (mut ok, mut lost, mut other) = (0, 0, 0);
    for _ in 0..200 {
        let big = 0.02; let small = 0.02 * (0.2 + 0.6 * rng.f());
        let off = (big - small) * 0.9 * rng.f();
        let deg = 30.0 + 60.0 * rng.f();
        let form = if rng.f() < 0.5 { BlendForm::Ball } else { BlendForm::Chamfer };
        let (d, s) = tilted_pair(form, big, small, deg.to_radians(), [Against, Along], 0.0005, false, off);
        match fit_to(&d, &s, 1e-5) { Ok(_) => ok += 1, Err(super::BlendFitError::SpineLost { at }) => { lost += 1; say(format!("lost small {small} off {off} deg {deg} {form:?} at {at:?} start {:?}", s.start)); }, Err(e) => { other += 1; say(format!("other {e:?}")); } }
    }
    say(format!("offset axes: {ok} fit, {lost} lost, {other} other"));
}

/// Bands that the head before the fix fitted at 1e-6.
#[test]
fn q11_regressed() {
    let (mut ok, mut no) = (0, 0);
    for deg in [6.0f64, 5.0, 4.0, 3.0, 2.0] {
        for (small, r) in [(0.004, 0.0005), (0.006, 0.0008), (0.006, 0.0004), (0.008, 0.0008)] {
            for form in [BlendForm::Ball, BlendForm::Chamfer] {
                let (d, s) = tilted_pair(form, 0.01, small, deg.to_radians(), [Along, Along], r, false, 0.0);
                if attempt(&format!("regressed {form:?} {deg} deg small {small} r {r}"), &d, &s, 1e-6).is_some() { ok += 1 } else { no += 1 }
            }
        }
    }
    say(format!("regressed: {ok} fit, {no} refuse, SQUARE {:?}", std::env::var("SQUARE").ok()));
}
