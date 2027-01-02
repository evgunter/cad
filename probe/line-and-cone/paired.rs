use geom_brep::curve_face::{OnSpan, cross};
use geom_core::test_support::members::{Tally, trial};
use geom_core::{Band, Interval, Point3, Real, Tol, UnitVec3, Vec3};
struct R(u64);
impl R { fn u(&mut self, a: f64, b: f64) -> f64 { self.0 = self.0.wrapping_add(0x9E3779B97F4A7C15); let mut z = self.0; z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9); z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB); z ^= z >> 31; a + (b - a) * (z >> 11) as f64 / (1u64 << 53) as f64 } }
fn read<T: geom_brep::ScalarLanes + geom_brep::curve_face::StoresCrossing>(from: [f64; 3], dir: [f64; 3], slope: f64, len: f64, p: T, moves: usize) -> Option<Vec<u8>> {
    let f = T::from_f64; let by = |k: usize| if k == moves { p } else { T::zero() };
    let line = geom::Line { origin: Point3::new(f(from[0]) + by(1), f(from[1]), f(from[2])), dir: UnitVec3::along(Vec3::from_array(dir).normalize().map(f)) };
    let cone = geom::Surface::Cone(geom::Cone::at_apex(geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()), geom::ConeSlope::fixture(f(slope))));
    let c = geom::Curve3::Line(line); let span = geom_brep::curve_pair::Span::new(&c, (T::zero(), f(len) + by(0)));
    Some(cross(&span, &cone, Band::linear(Tol::witness()).unwrap()).ok()?.meetings.iter().map(|m| match m.on_span { OnSpan::Inside => 0, OnSpan::End(_) => 1, OnSpan::Joined { .. } => 2 }).collect())
}
fn main() {
    let n: usize = std::env::args().nth(1).unwrap().parse().unwrap(); let tol = Tol::witness(); let mut r = R(5);
    for i in 0..n {
        let turn = i % 2; let mut at = || [r.u(-2., 2.), r.u(-2., 2.), r.u(-2., 2.)]; let (from, dir) = (at(), at()); let slope = 10f64.powf(r.u(-1., 1.));
        let (d, w0) = (Vec3::from_array(dir).normalize(), Vec3::from_array(from)); let (cc, ss) = (1. / (1. + slope * slope), slope * slope / (1. + slope * slope));
        let q = |x: Vec3<f64>, y: Vec3<f64>| cc * (x.dot(y) - x.z * y.z) - ss * x.z * y.z;
        let past = |l: f64| { let (a, b0, b1) = (q(d, d), q(w0, d), q(w0 + d * l, d)); let g = |t: f64| { let w = w0 + d * t; q(w, w) };
            let fac = |t: f64| { let w = w0 + d * t; (w.x * w.x + w.y * w.y).sqrt() * cc.sqrt() + w.z.abs() * ss.sqrt() }; let f = fac(0.).max(fac(l));
            let least = |x: f64, y: f64| x.min(y).max(-x.max(y));
            // Both bounds of the old head.
            (if turn == 0 { (least(b0, b1) - a.abs() * l) * l / f } else { (least(g(0.), g(l)) - a.abs() * l * l / 4.) / f }) - 10. * tol.eps() };
        let Some(k) = (1..40).find(|&k| (past(k as f64 * 0.1) > 0.) != (past((k + 1) as f64 * 0.1) > 0.)) else { continue };
        let (mut lo, mut hi) = (k as f64 * 0.1, (k + 1) as f64 * 0.1);
        for _ in 0..60 { let m = (lo + hi) / 2.; if (past(m) > 0.) == (past(lo) > 0.) { lo = m } else { hi = m } }
        for half in [1e-3, 1e-6] { for moves in 0..2 {
            let mut t = Tally::default();
            trial(&mut t, (half, tol), |p: Interval| read(from, dir, slope, lo, p, moves), |p: f64| read(from, dir, slope, lo, p, moves), String::new);
            let s = if t.open > 0 { "open" } else if t.answered == 0 { "refused" } else if t.wrong + t.refused > 0 { "WRONG" } else if t.parted + t.beside > 0 { "parted" } else { "closed" };
            let who = (-4..=4).filter(|k| read(from, dir, slope, lo, half * *k as f64 / 4., moves).is_none()).count();
            println!("{i} {turn} {half:e} {moves} {s} {who}");
        } }
    }
}
