//! Review probe (embedcorner/review-past-corner-b): the conic floor's
//! piece walk against sampled distance, at f64 (the touch gate's
//! `arc_clear_of_ball`) and at Interval (`cell_region::Ball`). Never merged.
#![allow(clippy::all, clippy::pedantic, clippy::restriction, missing_docs)]

use super::arc_clear_of_ball;
use crate::cell_region::Ball;
use geom_core::{Band, Interval, Point3, Tol, Vec3};

struct Lcg(u64);
impl Lcg {
    fn u(&mut self) -> f64 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
    fn r(&mut self, lo: f64, hi: f64) -> f64 {
        lo + (hi - lo) * self.u()
    }
    fn pick<T: Copy>(&mut self, xs: &[T]) -> T {
        xs[(self.u() * xs.len() as f64) as usize % xs.len()]
    }
    fn unit(&mut self) -> Vec3<f64> {
        loop {
            let v = Vec3::new(self.r(-1., 1.), self.r(-1., 1.), self.r(-1., 1.));
            let n = v.norm();
            if n > 0.1 && n < 1.0 {
                return v * (1.0 / n);
            }
        }
    }
}

/// Sampled min distance over the span, refined about the best sample.
fn min_dist(c: &geom::Curve3<f64>, (t0, t1): (f64, f64), q: Point3<f64>) -> f64 {
    let n = 20_000;
    let d = |t: f64| (c.eval(t) - q).norm();
    let (mut best, mut bt) = (f64::INFINITY, t0);
    for i in 0..=n {
        let t = t0 + (t1 - t0) * i as f64 / n as f64;
        let x = d(t);
        if x < best {
            best = x;
            bt = t;
        }
    }
    let h = (t1 - t0) / n as f64;
    let (mut lo, mut hi) = ((bt - h).max(t0), (bt + h).min(t1));
    for _ in 0..200 {
        let m1 = lo + (hi - lo) / 3.0;
        let m2 = hi - (hi - lo) / 3.0;
        if d(m1) < d(m2) { hi = m2 } else { lo = m1 }
    }
    best.min(d(0.5 * (lo + hi))).min(d(t0)).min(d(t1))
}

fn interval_clear(c: &geom::Curve3<f64>, span: (f64, f64), q: Point3<f64>, r: f64, band: Band) -> bool {
    let ci = c.map_scalar(geom_core::lift::Certified);
    let centre = Point3::new(Interval::from_certified(q.x), Interval::from_certified(q.y), Interval::from_certified(q.z));
    let patch = Point3::new(Interval::from_certified(q.x + r), centre.y, centre.z);
    let ball = Ball::holding(centre, patch);
    ball.clear_of_arc_as(&ci, (Interval::from_certified(span.0), Interval::from_certified(span.1)), band)
}

#[test]
fn probe_conic_floor_fuzz() {
    let band = Band::linear(Tol::witness()).unwrap();
    let mut g = Lcg(0x5eed_0001);
    let (mut asked, mut clear64, mut cleari, mut false64, mut falsei) = (0, 0, 0, 0, 0);
    let mut worst = Vec::new();
    let mut by_pieces = 0usize;
    let n: usize = std::env::var("PROBE_N").ok().and_then(|s| s.parse().ok()).unwrap_or(3000);
    for _ in 0..n {
        let scale = 10f64.powf(g.r(-2.0, 2.0));
        let origin = Point3::new(g.r(-5., 5.), g.r(-5., 5.), g.r(-5., 5.)) ;
        let axis = g.unit();
        let mut u = g.unit();
        u = u - axis * u.dot(axis);
        let u = u * (1.0 / u.norm());
        let frame = geom::Frame::new(origin, axis, u);
        let ratio: f64 = g.pick(&[1.0, 1.0, 0.9, 0.5, 0.1, 1e-2, 1e-3, 1.0 - 1e-6, 2.0, 30.0]);
        let c = if ratio == 1.0 && g.u() < 0.5 {
            geom::Curve3::Circle(geom::Circle::new(frame, scale))
        } else {
            geom::Curve3::Ellipse(geom::Ellipse::new(frame, scale, scale * ratio))
        };
        let t0 = g.r(-8.0, 8.0);
        let ext: f64 = g.pick(&[1e-4, 1e-2, 0.1, 0.5, 1.0, 2.0, 3.0, 5.0, 6.2, 6.283]);
        let span = (t0, t0 + ext * g.r(0.5, 1.0));
        // A point near the full conic (often off the arc), or near the arc,
        // or near the centre, or far.
        let kind = g.u();
        let base = if kind < 0.4 {
            c.eval(g.r(-4.0, 4.0))
        } else if kind < 0.7 {
            c.eval(g.r(span.0, span.1))
        } else if kind < 0.85 {
            origin
        } else {
            c.eval(g.r(span.0, span.1)) + g.unit() * scale * g.r(0.0, 3.0)
        };
        let q = base + g.unit() * scale * g.pick(&[0.0, 1e-6, 1e-3, 0.03, 0.3]) * g.u();
        let d = min_dist(&c, span, q);
        let rel: f64 = g.pick(&[-0.3, -1e-2, -1e-4, -1e-7, 1e-7, 1e-4, 1e-2, 0.3]);
        let r = (d * (1.0 + rel)).max(1e-12);
        asked += 1;
        let a = arc_clear_of_ball(&c, span, q, r, band);
        let b = interval_clear(&c, span, q, r, band);
        clear64 += a as usize;
        if a {
            if let Some(crate::splitting::containment::ArcFloor::Conic { cover, .. }) =
                crate::splitting::containment::arc_distance_floor(&c, span, q)
            {
                if !super::gap_clears(cover, r, band) {
                    by_pieces += 1;
                }
            }
        }
        cleari += b as usize;
        if a && d <= r {
            false64 += 1;
            worst.push(format!("f64 FALSE CLEAR {c:?} span {span:?} q {q:?} r {r} d {d}"));
        }
        if b && d <= r {
            falsei += 1;
            worst.push(format!("Interval FALSE CLEAR {c:?} span {span:?} q {q:?} r {r} d {d}"));
        }
    }
    eprintln!("asked {asked}: by pieces {by_pieces}; clear f64 {clear64}, Interval {cleari}; false f64 {false64}, Interval {falsei}");
    for w in worst.iter().take(10) {
        eprintln!("{w}");
    }
    assert!(worst.is_empty());
}

/// M2's argument: "a stretch past the band for more pieces than the
/// budget, then an intrusion deeper than the band" from one conic and one
/// ball. A near-circle ellipse about its own centre: the arc's early part
/// stays ~5e-5 outside the ball for ~1 rad, its later part dips 5e-5 in.
#[test]
fn probe_m2_exhaustion_then_intrusion() {
    let band = Band::linear(Tol::witness()).unwrap();
    let frame = geom::Frame::new(Point3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 0.0, 1.0), Vec3::new(1.0, 0.0, 0.0));
    let c = geom::Curve3::Ellipse(geom::Ellipse::new(frame, 1.0, 1.0 - 1e-4));
    let span = (0.0, 1.4);
    let q = Point3::new(0.0, 0.0, 0.0);
    let r = 1.0 - 0.9e-4;
    let d = min_dist(&c, span, q);
    let hi = geom::carrier_speed::speed_range(&c).1;
    let mut pieces = 0usize;
    let walk = c.point_walk(q, span, hi, |p| {
        pieces += 1;
        if !(p.gap - r > band.escalate()) {
            return geom::PieceStep::Stop(());
        }
        if p.gap - p.reach - r > band.escalate() {
            return geom::PieceStep::Settled;
        }
        geom::PieceStep::Halve
    });
    let real = arc_clear_of_ball(&c, span, q, r, band);
    let inter = interval_clear(&c, span, q, r, band);
    eprintln!(
        "M2 probe: sampled min {d} vs r {r} (inside by {}); walk {:?} after {pieces} pieces; real f64 clear = {real}, Interval clear = {inter}",
        r - d,
        walk.map(|o| o.is_some())
    );
    assert!(d < r, "the arc enters the ball");
    assert!(!real && !inter, "the floor clears a ball the arc enters (M2: budget exhaustion read as clear)");
    assert!(walk.is_err(), "the walk exhausts its budget before it reaches the intrusion: under M2 this ball reads clear");
}
