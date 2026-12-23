//! Review probe: a sphere's aimed paths beside circles off it, at random.
use super::*;
use crate::region::targets;

#[derive(Clone, Debug)]
pub struct Rng(u64);
impl Rng {
    pub fn from_seed(seed: u64) -> Self { Self(seed.max(1)) }
    pub fn next_u64(&mut self) -> u64 { let mut x = self.0; x ^= x << 13; x ^= x >> 7; x ^= x << 17; self.0 = x; x.wrapping_mul(0x2545_f491_4f6c_dd1d) }
    pub fn unit(&mut self) -> f64 { (self.next_u64() >> 11) as f64 * (1.0 / 9_007_199_254_740_992.0) }
    pub fn range(&mut self, lo: f64, hi: f64) -> f64 { lo + (hi - lo) * self.unit() }
    pub fn log_uniform(&mut self, lo: f64, hi: f64) -> f64 { 10f64.powf(self.range(lo.log10(), hi.log10())) }
    pub fn below(&mut self, n: usize) -> usize { (self.next_u64() % n as u64) as usize }
}

fn dial(name: &str, or: f64) -> f64 {
    std::env::var(name).ok().and_then(|s| s.parse().ok()).unwrap_or(or)
}

/// Two parallel rims about `n`, `x`; the zone between the sines `levels`.
fn zone(o: Vec3<f64>, z: [Vec3<f64>; 2], [n, e]: [Vec3<f64>; 2], size: f64, moved: f64, levels: [f64; 2], spline: bool, sense: bool) -> SphereFaceRegion<f64> {
    let surface = geom::Surface::Sphere {
        frame: geom::Frame::new(Point3::origin() + o, z[0], z[1]),
        radius: geom::Radius::fixture(size + moved, geom_core::Tol::witness()),
    };
    let mut edges = Vec::new();
    for (i, level) in levels.into_iter().enumerate() {
        let circle = Curve3::circle(
            Point3::origin() + o + n * (size * level),
            n,
            geom_core::Size::fixture(size * (1.0 - level * level).sqrt()),
            e,
        );
        for (t0, t1) in [(0.0, PI), (PI, TAU)] {
            edges.push(RegionEdge {
                edge: crate::EdgeKey::default(),
                r#loop: crate::entity::LoopKey::default(),
                cycle: 0,
                carrier: if spline { fixture_spline_of_conic(&circle, (t0, t1)) } else { circle.clone() },
                t0: if spline { 0.0 } else { t0 },
                t1: if spline { 1.0 } else { t1 },
                turn: (!spline).then(|| fixture_turn(t0, t1)).flatten(),
                forward: (i == 0) == sense,
                slit: false,
            });
        }
    }
    SphereFaceRegion::on(
        Charted::record(crate::SurfaceKey::default(), &surface),
        if sense { geom_brep::FaceSense::ALONG } else { geom_brep::FaceSense::AGAINST },
        edges,
    )
}

fn regime(name: &str, eps: f64, scale: (f64, f64), far: f64, stand: &[f64], great: bool, narrow: bool, spline: bool, interval: bool) {
    let mut rng = Rng::from_seed(dial("RV_SEED", 7.0) as u64);
    let n = dial("RV_N", 60.0) as usize;
    for (bn, band) in [("trim", Band::new(0.5 * eps, eps).unwrap()), ("run", Band::new(eps, 10.0 * eps).unwrap())] {
        for &m in stand {
            let mut tally = [Tally::default(); 2];
            let mut count = 0;
            for _ in 0..n {
                let mut v = || Vec3::new(rng.range(-1.0, 1.0), rng.range(-1.0, 1.0), rng.range(-1.0, 1.0));
                let (z, w, k, l, o) = (v().normalize(), v(), v().normalize(), v(), v() * far);
                let x = (w - z * w.dot(z)).normalize();
                let e = (l - k * l.dot(k)).normalize();
                let size = rng.log_uniform(scale.0, scale.1);
                let moved = m * eps * if rng.below(2) == 0 { 1.0 } else { -1.0 };
                let lo = rng.range(-0.9, 0.6);
                let hi = if narrow { lo + rng.log_uniform(4.0, 1e4) * band.escalate() / size } else { lo + rng.range(0.05, 0.3) };
                let sense = rng.below(2) == 0;
                let region = zone(o, [z, x], [k, e], size, moved, [lo, hi], spline, sense);
                let r = size + moved;
                let f = k.cross(e);
                let truth = |p: Point3<f64>| {
                    let s = (p - (Point3::origin() + o)).normalize().dot(k);
                    let (a, b) = (s.asin() - lo.asin(), hi.asin() - s.asin());
                    (a > 0.0 && b > 0.0, a.abs().min(b.abs()) * r)
                };
                for _ in 0..if interval { 3 } else { 8 } {
                    let rim = if rng.below(2) == 0 { lo } else { hi };
                    let side = if rng.below(2) == 0 { 1.0 } else { -1.0 };
                    let lat = rim.asin() + side * rng.log_uniform(0.02, 3000.0) * band.escalate() / r;
                    let t = rng.range(-PI, PI);
                    let p = Point3::origin() + o + (k * lat.sin() + (e * t.cos() + f * t.sin()) * lat.cos()) * r;
                    let (want, gap) = truth(p);
                    if gap < 0.02 * band.escalate() { continue; }
                    count += 1;
                    let lift = |p: Point3<f64>| p;
                    tally[0].note(region.contains(lift(p), band).ok().flatten(), want);
                    if tally[0].wrong > 0 && region.contains(p, band).ok().flatten() == Some(!want) && tally[0].wrong < 4 {
                        println!("WRONG {name} {bn} m={m} door p {p:?} gap {:.3} size {size} levels {lo} {hi}", gap / band.escalate());
                    }
                    let foot = QueryFoot::read(region.charted.surface(), p, band);
                    // Targets a small circle or one near a great one off the
                    // station, on the face: a path is aimed anywhere.
                    let mut aims: Vec<_> = targets(&region.edges).take(4).collect();
                    let d = (p - (Point3::origin() + o)).normalize();
                    let q = d.cross(k).normalize();
                    for _ in 0..4 {
                        let psi = if great { FRAC_PI_2 + rng.range(-0.125, 0.125) } else if rng.below(2) == 0 { rng.log_uniform(1e-3, 1.0) } else { rng.range(0.1, 3.0) };
                        let g = rng.range(-PI, PI);
                        let t = q * g.cos() + d.cross(q) * g.sin();
                        aims.push(Point3::origin() + o + (d * psi.cos() + t * psi.sin()) * r);
                    }
                    for target in aims {
                        for (a, b) in [(true, true), (true, false), (false, true), (false, false)] {
                            let path = Path::Aimed { target, parallel_first: false, first_forward: a, then_forward: b };
                            let got = read_path(&region, foot, path, band).ok();
                            tally[1].note(got, want);
                            if got == Some(!want) && tally[1].wrong < 4 {
                                println!("WRONG {name} {bn} m={m} aimed p {p:?} t {target:?} gap {:.3} size {size} levels {lo} {hi}", gap / band.escalate());
                            }
                        }
                    }
                }
            }
            let f = |t: Tally| format!("{}/{}/{}", t.right, t.wrong, t.unread);
            println!("TALLY {name} {bn} m={m}eps stations {count}: door {} aimed {}", f(tally[0]), f(tally[1]));
        }
    }
}
const M: [f64; 4] = [0.0, 0.999, 9.9, 100.0];
fn rv_sphere_unit() { regime("s-unit", 1e-9, (0.3, 3.0), 1.0, &M, false, false, false, false); }
fn rv_sphere_far() { regime("s-far", 1e-9, (0.3, 3.0), 100.0, &M[1..2], false, false, false, false); }
fn rv_sphere_great() { regime("s-great", 1e-9, (0.3, 3.0), 1.0, &M, true, false, false, false); }
fn rv_sphere_narrow() { regime("s-narrow", 1e-9, (0.3, 3.0), 1.0, &M[..2], false, true, false, false); }
fn rv_sphere_wide() { regime("s-wide", 1e-9, (20.0, 200.0), 1.0, &M[..2], false, false, false, false); }
fn rv_sphere_spline() { regime("s-spline", 1e-9, (0.3, 3.0), 1.0, &M[1..2], false, false, true, false); }

/// Paths whose corner stands beside a rim: the second leg starts a few bands
/// from the edge, at every angular radius; `along` turns the legs to run all
/// but along the rim.
fn corners(name: &str, scale: (f64, f64), far: f64, stand: &[f64], along: bool, spline: bool, interval: bool) {
    let eps = 1e-9;
    let mut rng = Rng::from_seed(dial("RV_SEED", 7.0) as u64);
    let n = dial("RV_N", 60.0) as usize;
    for (bn, band) in [("trim", Band::new(0.5 * eps, eps).unwrap()), ("run", Band::new(eps, 10.0 * eps).unwrap())] {
        for &m in stand {
            let mut tally = [Tally::default(); 2];
            let mut count = 0;
            for _ in 0..n {
                let mut v = || Vec3::new(rng.range(-1.0, 1.0), rng.range(-1.0, 1.0), rng.range(-1.0, 1.0));
                let (z, w, k, l, o) = (v().normalize(), v(), v().normalize(), v(), v() * far);
                let x = (w - z * w.dot(z)).normalize();
                let e = (l - k * l.dot(k)).normalize();
                let f = k.cross(e);
                let size = rng.log_uniform(scale.0, scale.1);
                let moved = m * eps * if rng.below(2) == 0 { 1.0 } else { -1.0 };
                let lo = if along { rng.range(-0.12, 0.0) } else { rng.range(-0.9, 0.6) };
                let hi = lo + rng.range(0.05, 0.12);
                let sense = rng.below(2) == 0;
                let region = zone(o, [z, x], [k, e], size, moved, [lo, hi], spline, sense);
                let lifted = interval.then(|| { let mut l = enclosed(&region); l.sense = region.sense; l });
                let r = size + moved;
                let on = |lat: f64, t: f64| k * lat.sin() + (e * t.cos() + f * t.sin()) * lat.cos();
                for _ in 0..if interval { 6 } else { 24 } {
                    let rim = if rng.below(2) == 0 { lo } else { hi };
                    let side = if rng.below(2) == 0 { 1.0 } else { -1.0 };
                    let c = on(rim.asin() + side * rng.log_uniform(0.3, 300.0) * band.escalate().max(if along { 0.2 * m * eps } else { 0.0 }) / r, rng.range(-PI, PI));
                    // The station, `psi` from the corner.
                    let p = if along {
                        let t = rng.range(-PI, PI);
                        (k + (e * t.cos() + f * t.sin()) * rng.log_uniform(1e-9, 1e-5)).normalize()
                    } else {
                        let psi = match rng.below(3) { 0 => rng.log_uniform(5e-3, 1.0), 1 => PI - rng.log_uniform(5e-3, 1.0), _ => FRAC_PI_2 + rng.range(-0.2, 0.2) };
                        let u = e.cross(c).normalize();
                        let g = rng.range(-PI, PI);
                        c * psi.cos() + (u * g.cos() + c.cross(u) * g.sin()) * psi.sin()
                    };
                    let s = p.dot(k).asin();
                    let (a, b) = (s - lo.asin(), hi.asin() - s);
                    if a.abs().min(b.abs()) * r < 30.0 * band.escalate().max(m * eps) { continue; }
                    let want = a > 0.0 && b > 0.0;
                    count += 1;
                    let t = (c - p * p.dot(c)).normalize();
                    for turn in [1.0, -1.0] {
                        let target = Point3::origin() + o + (p * p.dot(c) + p.cross(t) * (turn * p.cross(c).norm())) * r;
                        let q = Point3::origin() + o + p * r;
                        for (x1, x2) in [(true, true), (true, false), (false, true), (false, false)] {
                            let got = if let Some(l) = &lifted {
                                let up = |p: Point3<f64>| p.map(Interval::from_f64);
                                let foot = QueryFoot::read(l.charted.surface(), up(q), band);
                                read_path(l, foot, Path::Aimed { target: up(target), parallel_first: false, first_forward: x1, then_forward: x2 }, band).ok()
                            } else {
                                let foot = QueryFoot::read(region.charted.surface(), q, band);
                                read_path(&region, foot, Path::Aimed { target, parallel_first: false, first_forward: x1, then_forward: x2 }, band).ok()
                            };
                            tally[1].note(got, want);
                            if got == Some(!want) && tally[1].wrong < 3 {
                                println!("WRONG {name} {bn} m={m} psi {:.5} size {size} levels {lo} {hi} moved {moved:e}", p.dot(c).acos());
                            }
                        }
                        let q = Point3::origin() + o + p * r;
                        if turn > 0.0 { tally[0].note(region.contains(q, band).ok().flatten(), want); }
                    }
                }
            }
            let f = |t: Tally| format!("{}/{}/{}", t.right, t.wrong, t.unread);
            println!("TALLY {name} {bn} m={m}eps stations {count}: door {} aimed {}", f(tally[0]), f(tally[1]));
        }
    }
}
fn rv_corner_unit() { corners("c-unit", (0.3, 3.0), 1.0, &M, false, false, false); }
fn rv_corner_far() { corners("c-far", (0.3, 3.0), 100.0, &M[1..2], false, false, false); }
fn rv_corner_wide() { corners("c-wide", (20.0, 200.0), 1.0, &M[1..2], false, false, false); }
fn rv_corner_spline() { corners("c-spline", (0.3, 3.0), 1.0, &M[1..2], false, true, false); }
fn rv_corner_interval() { corners("c-interval", (0.3, 3.0), 1.0, &M[1..2], false, false, true); }
fn rv_corner_along() { corners("c-along", (0.3, 3.0), 1.0, &[0.999, 9.9, 100.0, 300.0, 1000.0], true, false, false); }

pub(crate) fn run(name: &str) -> bool {
 match name {
  "rv_corner_unit" => rv_corner_unit(),
  "rv_corner_far" => rv_corner_far(),
  "rv_corner_wide" => rv_corner_wide(),
  "rv_corner_spline" => rv_corner_spline(),
  "rv_corner_interval" => rv_corner_interval(),
  "rv_corner_along" => rv_corner_along(),
  "rv_sphere_unit" => rv_sphere_unit(),
  "rv_sphere_far" => rv_sphere_far(),
  "rv_sphere_great" => rv_sphere_great(),
  "rv_sphere_narrow" => rv_sphere_narrow(),
  "rv_sphere_wide" => rv_sphere_wide(),
  "rv_sphere_spline" => rv_sphere_spline(),
  _ => return false,
 }
 true
}
