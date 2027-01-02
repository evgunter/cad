//! A loft with spline corner edges, its corner within the band of a cone.
#![allow(clippy::all, clippy::pedantic, clippy::unwrap_used, clippy::expect_used, clippy::panic, missing_docs)]
use geom_core::{Affine3, Mat3, Point2, Point3, Tol, Vec3};
use sweep::test_support::{corners, revolved_about_y, stacked_at};
use topo::{AtRestBody, Body, BooleanError, BooleanResult};
type Op = fn(&AtRestBody<f64>, &AtRestBody<f64>, Tol) -> Result<BooleanResult<f64>, BooleanError>;
fn tol() -> Tol { Tol::witness() }
fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    let eps = tol().eps();
    let d = 1e6 * eps;
    let c = core::f64::consts::FRAC_1_SQRT_2;
    let fin = |b: Body<f64>| topo::finish(topo::Built::of(b), tol()).ok();
    let vol = |b: &AtRestBody<f64>| topo::mass_properties(b, tol(), topo::test_support::resolution(1e-5 * d)).ok().map(|m| m.enclosure.volume);
    let d3 = d * d * d;
    for (site, top, turn) in [("wall", 1.5, 0.7), ("rim", 1.0, 0.7), ("seam", 1.0, 0.0), ("onseam", 1.5, 0.0)] {
        let (lo, hi) = (0.3 * d * c, top * d * c);
        let Some(host) = fin(revolved_about_y(corners(&[(0.0, lo), (lo, lo), (hi, hi), (0.0, hi)]), sweep::Revolution::Full, tol())) else { println!("{site}|no host"); continue };
        let hv = vol(&host).unwrap();
        let (s, co) = f64::sin_cos(turn);
        let rad = Vec3::new(co, 0.0, s);
        let ruling = (rad + Vec3::unit_y()) * c;
        let out = (rad - Vec3::unit_y()) * c;
        let along = -ruling;
        let across = along.cross(out);
        for off in [0.75, 0.3, 0.0, -0.3, -0.75, 3.0, -3.0] {
            for bend in [-0.1, 0.1, -0.02] {
                for roll in [0.0f64, 0.3, 1.2, 3.14159] {
                    let h = 0.1 * d;
                    // The corner at the origin, the square along `u` turned by `roll` from outward.
                    let (rs, rc) = roll.sin_cos();
                    let sq = |t: f64| {
                        let l = bend * d * t * t;
                        [(0.0, 0.0), (h, h), (2.0 * h, 0.0), (h, -h)].map(|(x, y)| (rc * x - rs * y + l, rs * x + rc * y))
                    };
                    let sections: Vec<sweep::Section> = [0.0, 0.5, 1.0].map(|t| vec![<profile::ProfileLoop<f64> as profile::RawLoop<f64>>::polygon({ let mut q = sq(t); q.reverse(); q.map(|(x, y)| Point2::new(x, y)) })]).into();
                    let tag = format!("{site}|{off}|{bend}|{roll:.1}");
                    let loft = sweep::loft_body::<f64>(&sections, &stacked_at(&[0.0, 0.25 * d, 0.5 * d]), &sweep::LoftMatch::InOrder, 2, tol());
                    let loft = match loft { Ok(l) => l.body.into_body(), Err(e) => { println!("{tag}|no loft {e:?}"); continue } };
                    let at = Point3::origin() + ruling * d + out * (off * eps);
                    let m = Affine3 { linear: Mat3::from_cols(out, across, out.cross(across)), translation: at - Point3::origin() };
                    let w = out.cross(across);
                    let Ok(b) = topo::transform_rigid(&loft, &geom_core::test_support::rigid(&m, tol())) else { println!("{tag}|no move"); continue };
                    let Some(tool) = fin(b) else { println!("{tag}|no tool"); continue };
                    let tv = vol(&tool).unwrap();
                    // Overlap: over (t, y) the chord in x of the square, clipped by the host.
                    let (nz, ny, nx) = (120, 120, 160);
                    let mut both = 0.0;
                    for i in 0..nz { let t = (i as f64 + 0.5) / nz as f64; let q = sq(t);
                        let (y0, y1) = q.iter().fold((f64::MAX, f64::MIN), |(a, b), p| (a.min(p.1), b.max(p.1)));
                        for j in 0..ny { let y = y0 + (y1 - y0) * (j as f64 + 0.5) / ny as f64;
                            let mut xs = vec![]; for k in 0..4 { let (p, r) = (q[k], q[(k + 1) % 4]); if (p.1 <= y) != (r.1 <= y) { xs.push(p.0 + (r.0 - p.0) * (y - p.1) / (r.1 - p.1)); } }
                            if xs.len() < 2 { continue } let (a, b) = (xs[0].min(xs[1]), xs[0].max(xs[1]));
                            let inside = |x: f64| { let p = at + out * x + across * y + w * (0.5 * d * t); p.y >= lo && p.y <= hi && p.x.hypot(p.z) <= p.y };
                            let n = (0..nx).filter(|&k| inside(a + (b - a) * (k as f64 + 0.5) / nx as f64)).count();
                            both += (b - a) * n as f64 / nx as f64 * (y1 - y0) / ny as f64 * 0.5 * d / nz as f64; } }
                    let runs: [(&str, Op, bool, f64); 6] = [("h+t", topo::union, false, hv + tv - both), ("t+h", topo::union, true, hv + tv - both), ("h&t", topo::intersect, false, both), ("t&h", topo::intersect, true, both), ("h-t", topo::subtract, false, hv - both), ("t-h", topo::subtract, true, tv - both)];
                    for (op, f, rev, want) in runs {
                        let (x, y) = if rev { (&tool, &host) } else { (&host, &tool) };
                        let got = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match f(x, y, tol()) {
                            Ok(BooleanResult::Empty) => "0".to_owned(),
                            Ok(BooleanResult::Body(b)) => vol(&b.body).map_or("unmeasured".into(), |v| format!("{:.6}", v / d3)),
                            Err(e) => format!("refused {:?}", e.kind()),
                        })).unwrap_or("panicked".into());
                        println!("{tag}|{op}|{:.6}|{got}", want / d3);
                    }
                }
            }
        }
    }
}
