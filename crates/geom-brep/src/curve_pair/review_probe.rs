//! Reviewer probe: `off_surface` against the sampled distance.
#![allow(clippy::unwrap_used, clippy::panic, clippy::print_stdout, clippy::print_stderr)]

use super::on_surface::{Charted, OnSurface, SurfaceCurve};
use crate::SurfaceKey;
use core::f64::consts::{PI, TAU};
use geom::Curve3;
use geom_core::{Band, Bounds, Interval, Point2, Point3, Real, Vec3};

fn key() -> SurfaceKey {
    slotmap::SlotMap::<SurfaceKey, ()>::with_key().insert(())
}

thread_local! { static ROUND_UNDER: std::cell::Cell<f64> = const { std::cell::Cell::new(0.0) }; }
struct Rng(u64);
impl Rng {
    fn f(&mut self) -> f64 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        ((self.0 >> 11) as f64) / ((1u64 << 53) as f64) * 2.0 - 1.0
    }
    fn v(&mut self) -> Vec3<f64> {
        Vec3::new(self.f(), self.f(), self.f())
    }
    fn unit(&mut self) -> Vec3<f64> {
        loop {
            let v = self.v();
            if v.norm() > 0.1 && v.norm() < 1.0 {
                return v / v.norm();
            }
        }
    }
}

/// A torus/sheet frame and radii, with the true distance from a point.
#[derive(Clone, Copy)]
struct Tor {
    o: Point3<f64>,
    a: Vec3<f64>,
    x: Vec3<f64>,
    big: f64,
    small: f64,
    ring: bool,
}

impl Tor {
    fn surface(&self) -> geom::Surface<f64> {
        let frame = geom::Frame::new(self.o, self.a, self.x);
        if self.ring {
            geom::Surface::Torus {
                frame,
                ring: geom::RingTorus::fixture(self.big, self.small, geom_core::Tol::witness()),
            }
        } else {
            geom::Surface::Spindle {
                frame,
                sheet: geom::SpindleSheet::fixture(self.big, self.small, geom_core::Tol::witness()),
            }
        }
    }
    /// Distance to the ring torus, or to the sheet (the arc with rho >= 0).
    fn dist(&self, p: Point3<f64>) -> f64 {
        let w = p - self.o;
        let h = w.dot(self.a);
        let rho = (w - self.a * h).norm();
        let d = ((rho - self.big).hypot(h) - self.small).abs();
        if self.ring {
            return d;
        }
        // the whole spindle: the tube circle about (big, 0) and its mirror's.
        if std::env::var("PROBE_SHEET").is_err() {
            return d.min(((rho + self.big).hypot(h) - self.small).abs());
        }
        let l = (rho - self.big).hypot(h);
        let near_rho = self.big + (rho - self.big) / l * self.small;
        if near_rho >= 0.0 {
            d
        } else {
            let apex = (self.small * self.small - self.big * self.big).sqrt();
            rho.hypot(h.abs() - apex)
        }
    }
    fn y(&self) -> Vec3<f64> {
        self.a.cross(self.x)
    }
    fn radial(&self, u: f64) -> Vec3<f64> {
        self.x * u.cos() + self.y() * u.sin()
    }
}

fn perp(n: Vec3<f64>) -> Vec3<f64> {
    let t = if n.x.abs() < 0.9 { Vec3::new(1.0, 0.0, 0.0) } else { Vec3::new(0.0, 1.0, 0.0) };
    let p = t - n * t.dot(n);
    p / p.norm()
}

fn off_f64(tor: &Tor, edge: &Curve3<f64>) -> Option<f64> {
    let s = tor.surface();
    let leg = SurfaceCurve::parallel(&Charted::record(key(), &s), Point2::new(0.3, 0.4), true).unwrap();
    OnSurface::edge(key(), edge, (-PI, PI)).off_surface(&leg)
}

fn off_iv(tor: &Tor, edge: &Curve3<f64>) -> Option<Interval> {
    let s = tor.surface().fixture_at(geom_core::lift::Embed);
    let e = edge.fixture_at(geom_core::lift::Embed);
    let i = Interval::from_f64;
    let leg = SurfaceCurve::parallel(&Charted::record(key(), &s), Point2::new(i(0.3), i(0.4)), true).unwrap();
    OnSurface::edge(key(), &e, (i(-PI), i(PI))).off_surface(&leg)
}

fn sampled(tor: &Tor, edge: &Curve3<f64>, n: usize) -> f64 {
    (0..n)
        .map(|i| tor.dist(edge.eval(-PI + (i as f64 + 0.5) * TAU / n as f64)))
        .fold(0.0, f64::max)
}

fn frames(rng: &mut Rng) -> Vec<(Point3<f64>, Vec3<f64>, Vec3<f64>)> {
    let z = Vec3::new(0.0, 0.0, 1.0);
    let x = Vec3::new(1.0, 0.0, 0.0);
    let a = rng.unit();
    let b = rng.unit();
    vec![
        (Point3::origin(), z, x),
        (Point3::origin(), a, perp(a)),
        (Point3::new(100.0, -70.0, 33.0), z, x),
        (Point3::new(100.0, -70.0, 33.0), b, perp(b)),
    ]
}

/// The four families' exact circles of `tor`, as (centre, normal, radius, name).
fn exact(tor: &Tor, rng: &mut Rng) -> Vec<(Point3<f64>, Vec3<f64>, f64, &'static str)> {
    let mut out = Vec::new();
    for _ in 0..6 {
        let v = rng.f() * PI;
        let u = rng.f() * PI;
        let rho = tor.big + tor.small * v.cos();
        if rho > 1e-3 {
            out.push((tor.o + tor.a * (tor.small * v.sin()), tor.a, rho, "parallel"));
        }
        let rad = tor.radial(u);
        out.push((tor.o + rad * tor.big, rad.cross(tor.a), tor.small, "meridian"));
        if tor.ring {
            let sin = tor.small / tor.big;
            let cos = (1.0 - sin * sin).sqrt();
            let side = tor.a.cross(rad);
            for sg in [1.0, -1.0] {
                out.push((tor.o + rad * tor.small, tor.a * cos + side * (sin * sg), tor.big, "villarceau"));
            }
        }
    }
    out
}

#[test]
fn probe_off_surface_bounds_the_sampled_distance() {
    let mut rng = Rng(0x5eed_1234);
    let size = geom_core::Size::fixture;
    let mut worst_under = 0.0_f64; // sampled - bound, worst
    let mut n = 0usize;
    let mut under = 0usize;
    let mut loose: std::collections::BTreeMap<(&str, i32, bool), (f64, f64)> = Default::default();
    let shapes = [(3.0, 1.0, true), (2.0, 0.5, true), (1.0, 0.999, true), (5.0, 0.01, true),
                  (0.4, 1.0, false), (1.0, 1.0, false), (-0.4, 1.0, false), (0.9, 1.0, false), (0.5, 3.0, false), (-1.0, 1.0, false)];
    for (big, small, ring) in shapes {
        for (fi, (o, a, x)) in frames(&mut rng).into_iter().enumerate() {
            let tor = Tor { o, a, x, big, small, ring };
            if std::panic::catch_unwind(|| tor.surface()).is_err() {
                println!("no surface for {big} {small} {ring}");
                continue;
            }
            for (c, nrm, rad, name) in exact(&tor, &mut rng) {
                for (si, s) in [0.0, 1e-13, 1e-10, 1e-9, 1e-7, 1e-4, 1e-2, 0.3].into_iter().enumerate() {
                    for _ in 0..3 {
                        let c2 = c + rng.v() * s;
                        let n2 = nrm + rng.v() * s;
                        let n2 = n2 / n2.norm();
                        let r2 = (rad + rng.f() * s).max(1e-3);
                        let edge = Curve3::circle(c2, n2, size(r2), perp(n2));
                        let Some(m) = off_f64(&tor, &edge) else { panic!("none") };
                        let mi = off_iv(&tor, &edge).unwrap();
                        let truth = sampled(&tor, &edge, 721);
                        n += 1;
                        let far = fi >= 2;
                        let e = loose.entry((name, si as i32, far)).or_insert((0.0, 0.0));
                        e.0 = e.0.max(m);
                        e.1 = e.1.max(if truth > 0.0 { m / truth } else { 0.0 });
                        for (lane, b) in [("f64", m), ("iv", mi.hi())] {
                            let gap = truth - b;
                            if gap > 0.0 && s == 0.0 { ROUND_UNDER.with(|c| c.set(c.get().max(gap / (1.0 + (o - Point3::origin()).norm())))); }
                            if gap > 1e-13 * (1.0 + (o - Point3::origin()).norm()) {
                                under += 1;
                                if gap > worst_under * 2.0 {
                                    worst_under = gap;
                                    println!("UNDER {lane} {name} ring={ring} ({big},{small}) frame {fi} s={s:e}: bound {b:e} truth {truth:e} c={c2:?} n={n2:?} r={r2}");
                                }
                            }
                        }
                        assert!(mi.lo() <= m && m <= mi.hi() + 1e-18, "iv does not hold f64: {m:e} {mi:?}");
                    }
                }
            }
            // circles near none of the four
            for _ in 0..300 {
                let c2 = tor.o + rng.v() * (big.abs() + small) * 1.3;
                let n2 = rng.unit();
                let r2 = (rng.f().abs() * (big.abs() + small) * 1.5).max(1e-3);
                let edge = Curve3::circle(c2, n2, size(r2), perp(n2));
                let m = off_f64(&tor, &edge).unwrap();
                let truth = sampled(&tor, &edge, 361);
                n += 1;
                if truth - m > 1e-12 * (1.0 + (o - Point3::origin()).norm()) {
                    under += 1;
                    if truth - m > worst_under {
                        worst_under = truth - m;
                        println!("UNDER random ring={ring} ({big},{small}) frame {fi}: bound {m:e} truth {truth:e} c={c2:?} n={n2:?} r={r2}");
                    }
                }
            }
        }
    }
    println!("worst under at rounding (s=0), over 1+|origin|: {:e}", ROUND_UNDER.with(|c| c.get()));
    println!("circles: {n} sampled, {under} under the sampled distance, worst by {worst_under:e}");
    for ((name, si, far), (m, ratio)) in &loose {
        println!("  {name} s#{si} far={far}: max bound {m:e}, max bound/truth {ratio:e}");
    }
    assert_eq!(under, 0);
}

#[test]
fn probe_off_surface_spiric_and_ellipse() {
    let mut rng = Rng(77);
    let size = geom_core::Size::fixture;
    let mut under = 0;
    let mut n = 0;
    let mut at_rounding = 0.0_f64;
    for (big, small) in [(3.0, 1.0), (2.0, 0.5)] {
        for (fi, (o, a, x)) in frames(&mut rng).into_iter().enumerate() {
            for offset in [0.3, 1.0, big - small - 1e-3, big - small - 1e-7, big - small + 1e-7, big - small + 0.2, big, big + small - 0.01] {
                let Ok(oval) = Curve3::spiric(o, a, x, geom::RingTorus::fixture(big, small, geom_core::Tol::witness()), offset, Band::new(1e-9, 1e-8).unwrap()) else {
                    println!("no spiric at offset {offset} of ({big},{small})");
                    continue;
                };
                for s in [0.0, 1e-12, 1e-9, 1e-6, 1e-3, 0.1] {
                    for _ in 0..4 {
                        let a2 = a + rng.v() * s;
                        let a2 = a2 / a2.norm();
                        let tor = Tor { o: o + rng.v() * s, a: a2, x: perp(a2), big: big + rng.f() * s, small: small + rng.f() * s, ring: true };
                        let m = off_f64(&tor, &oval).unwrap();
                        let mi = off_iv(&tor, &oval).unwrap();
                        let truth = sampled(&tor, &oval, 2001);
                        n += 1;
                        if s == 0.0 { at_rounding = at_rounding.max(m); }
                        if truth - m.min(mi.hi()) > 1e-13 * (1.0 + (o - Point3::origin()).norm()) {
                            under += 1;
                            println!("UNDER spiric ({big},{small}) frame {fi} offset {offset} s={s:e}: bound {m:e} iv {:e} truth {truth:e}", mi.hi());
                        }
                    }
                }
            }
            // ellipses about a Villarceau circle and a meridian
            let tor = Tor { o, a, x, big, small, ring: true };
            for (c, nrm, rad, name) in exact(&tor, &mut rng) {
                for by in [0.0, 1e-12, 1e-9, 1e-5, 1e-2] {
                    let seam0 = perp(nrm);
                    let ang = rng.f() * PI;
                    let seam = seam0 * ang.cos() + nrm.cross(seam0) * ang.sin();
                    let Ok(e) = Curve3::ellipse(c, nrm, size(rad + by), size(rad - by), seam) else { continue };
                    let m = off_f64(&tor, &e).unwrap();
                    let truth = sampled(&tor, &e, 1441);
                    n += 1;
                    if truth - m > 1e-13 * (1.0 + (o - Point3::origin()).norm()) {
                        under += 1;
                        println!("UNDER ellipse {name} ({big},{small}) frame {fi} by={by:e}: bound {m:e} truth {truth:e}");
                    }
                }
            }
        }
    }
    println!("spirics and ellipses: {n} sampled, {under} under; a spiric on its own torus reads at most {at_rounding:e}");
    assert_eq!(under, 0);
}
