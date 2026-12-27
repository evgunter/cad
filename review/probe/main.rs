use geom::StoresFoot;
use geom_core::{Arc2, Ellipse2, Interval, Point2, Tol, UnitVec2, Vec2};
use profile::{Profile, ProfileError, ProfileLoop, RawLoop, Segment, SketchPlane};
use std::f64::consts::{PI, TAU};
type L = Vec<(Point2<f64>, Segment<f64>)>;

struct Rng(u64);
impl Rng {
    fn u(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9E3779B97F4A7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
        ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64
    }
    fn lu(&mut self, a: f64, b: f64) -> f64 { (a.ln() + self.u() * (b / a).ln()).exp() }
    fn b(&mut self) -> bool { self.u() < 0.5 }
}
fn p(x: f64, y: f64) -> Point2<f64> { Point2::new(x, y) }
fn d(a: Point2<f64>, b: Point2<f64>) -> f64 { (a.x - b.x).hypot(a.y - b.y) }

fn stated<T: StoresFoot>(lp: &L, w: f64, r: &mut dyn FnMut() -> f64) -> ProfileLoop<T>
where T: Boxed {
    let mut f = |x: f64| T::boxed(x, w * r());
    let mut out = vec![];
    for (v, s) in lp {
        let seg = match *s {
            Segment::Line => Segment::Line,
            Segment::Arc(a) => Segment::Arc(Arc2 { centre: Point2::new(T::from_f64(a.centre.x), T::from_f64(a.centre.y)), radius: T::from_f64(a.radius), sweep: T::from_f64(a.sweep) }),
            Segment::Ellipse(e) => Segment::Ellipse(Ellipse2 {
                centre: Point2::new(T::from_f64(e.centre.x), T::from_f64(e.centre.y)),
                principal: if e.principal.get().y == 0.0 && e.principal.get().x == 1.0 { UnitVec2::exact_x() } else { UnitVec2::normalized(Vec2::new(T::from_f64(e.principal.get().x), T::from_f64(e.principal.get().y))) },
                semi_u: T::from_f64(e.semi_u), semi_v: T::from_f64(e.semi_v), sweep: T::from_f64(e.sweep) }),
        };
        out.push((Point2::new(f(v.x), f(v.y)), seg));
    }
    RawLoop::new(out)
}
trait Boxed: geom_core::Real { fn boxed(x: f64, w: f64) -> Self; }
impl Boxed for f64 { fn boxed(x: f64, _: f64) -> f64 { x } }
impl Boxed for Interval { fn boxed(x: f64, w: f64) -> Self { Interval::from_bounds(x - w, x + w) } }

impl Boxed for geom_core::Dual<f64> { fn boxed(x: f64, _: f64) -> Self { geom_core::Dual::variable(x) } }
impl Boxed for geom_core::Sym<Interval> { fn boxed(x: f64, w: f64) -> Self { if w == 0.0 { geom_core::Real::from_f64(x) } else { panic!("no") } } }
fn valt<T: StoresFoot + Boxed>(lp: &L) -> bool { Profile::new(SketchPlane::<T>::xy(), vec![stated::<T>(lp, 0.0, &mut || 0.0)]).validate(Tol::witness()).is_ok() }
fn vals(lp: &L) -> bool { geom_core::sym::with_session(geom_core::sym::SymBudget { max_terms: 512, max_degree: 16 }, || valt::<geom_core::Sym<Interval>>(lp)).0 }
fn val(lp: &L) -> Result<profile::ValidatedProfile<f64>, ProfileError> {
    Profile::new(SketchPlane::<f64>::xy(), vec![stated::<f64>(lp, 0.0, &mut || 0.0)]).validate(Tol::witness())
}
fn vali(lp: &L, w: f64, r: &mut Rng) -> bool {
    Profile::new(SketchPlane::<Interval>::xy(), vec![stated::<Interval>(lp, w, &mut || r.u())]).validate(Tol::witness()).is_ok()
}
fn rev(lp: &L) -> L {
    let n = lp.len();
    (0..n).map(|k| {
        let v = lp[(n - k) % n].0;
        let s = match lp[(2 * n - 1 - k) % n].1 {
            Segment::Line => Segment::Line,
            Segment::Arc(a) => Segment::Arc(a.reversed()),
            Segment::Ellipse(e) => Segment::Ellipse(e.reversed()),
        };
        (v, s)
    }).collect()
}
fn moved(lp: &L, th: f64, t: (f64, f64)) -> L {
    let (s, c) = th.sin_cos();
    let m = |q: Point2<f64>| p(c * q.x - s * q.y + t.0, s * q.x + c * q.y + t.1);
    lp.iter().map(|(v, g)| (m(*v), match *g {
        Segment::Line => Segment::Line,
        Segment::Arc(a) => Segment::Arc(Arc2 { centre: m(a.centre), ..a }),
        Segment::Ellipse(e) => { let u = e.principal.get(); Segment::Ellipse(Ellipse2 { centre: m(e.centre), principal: UnitVec2::normalized(Vec2::new(c * u.x - s * u.y, s * u.x + c * u.y)), ..e }) }
    })).collect()
}
fn point(seg: &Segment<f64>, a: Point2<f64>, b: Point2<f64>, s: f64) -> Point2<f64> {
    match seg {
        Segment::Line => p(a.x + s * (b.x - a.x), a.y + s * (b.y - a.y)),
        Segment::Arc(g) => { let (rx, ry) = ((a.x - g.centre.x) / g.radius, (a.y - g.centre.y) / g.radius); let ph = s * g.sweep; let (sh, ch) = (0.5 * ph).sin_cos(); let l = 2.0 * g.radius * sh;
            // tangent at a is (-ry, rx); the chord is turned by half the sweep
            p(a.x + l * (-ry * ch - rx * sh), a.y + l * (rx * ch - ry * sh)) }
        Segment::Ellipse(_) => unreachable!(),
    }
}
/// Host ellipse axis-aligned at origin (u,v), arc from phase t0 sweeping sw (>0).
#[derive(Clone, Copy, Debug)]
struct Host { u: f64, v: f64, t0: f64, sw: f64 }
impl Host {
    fn at(&self, t: f64) -> Point2<f64> { p(self.u * t.cos(), self.v * t.sin()) }
    fn seg(&self) -> Segment<f64> { Segment::Ellipse(Ellipse2 { centre: p(0., 0.), principal: UnitVec2::exact_x(), semi_u: self.u, semi_v: self.v, sweep: self.sw }) }
    /// Signed distance to the carrier near it, and the nearest phase as a fraction (0..1 is in the arc). Newton from the phase guess.
    fn dist(&self, q: Point2<f64>) -> (f64, f64) {
        let mut best = (f64::MAX, 0.0);
        let g0 = (q.y / self.v).atan2(q.x / self.u);
        for g in [g0, (q.y * self.v).atan2(q.x * self.u)] {
            let mut t = g;
            for _ in 0..40 {
                let (s, c) = t.sin_cos();
                let (dx, dy) = (self.u * c - q.x, self.v * s - q.y);
                let f = dx * -self.u * s + dy * self.v * c;
                let fp = self.u * self.u * s * s + self.v * self.v * c * c - dx * self.u * c - dy * self.v * s;
                if fp <= 0.0 { break; }
                let st = f / fp; t -= st.clamp(-0.5, 0.5);
                if st.abs() < 1e-15 { break; }
            }
            let c = self.at(t); let dd = d(c, q);
            if dd < best.0 { best = (dd, t); }
        }
        let sg = if (q.x / self.u).powi(2) + (q.y / self.v).powi(2) > 1.0 { 1.0 } else { -1.0 };
        let mut fr = (best.1 - self.t0).rem_euclid(TAU) / self.sw;
        if (best.1 - self.t0).rem_euclid(TAU) > TAU - 1e-9 { fr = 0.0; }
        (sg * best.0, fr)
    }
}
include!("runs.rs");
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let n: usize = a.get(2).map_or(1000, |s| s.parse().unwrap());
    let seed: u64 = a.get(3).map_or(77001, |s| s.parse().unwrap());
    run(&a[1], n, Rng(seed));
}
