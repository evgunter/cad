//! Draws arcs and planes, reads each with main's reading and head's, at the
//! point and over a box of the plane's height and lean, and writes what was
//! stored and answered, for an exact oracle outside (`oracle.py`).
use geom::{Curve3, Surface};
use geom_brep::curve_face::pose::{Pose, R11260_AS_MAIN};
use geom_brep::curve_face::cross;
use geom_brep::curve_pair::Span;
use geom_core::{Band, Interval, Point3, Real, Size, Vec3};
use test_utils::fuzz::Rng;

fn arg(n: usize) -> f64 { std::env::args().nth(n).unwrap().parse().unwrap() }

fn say<T: geom_brep::ScalarLanes>(c: &Curve3<T>, run: (T, T), s: &Surface<T>, b: Band, main: bool) -> (String, Vec<String>, usize) {
    R11260_AS_MAIN.with(|m| m.set(main));
    let br = geom_core::k_stats::Bracket::open();
    let got = cross(&Span::new(c, run), s, b);
    let log = br.finish();
    R11260_AS_MAIN.with(|m| m.set(false));
    let said = match &got {
        Ok(f) => format!("{}{}", match f.pose { Pose::Apart => "Apart", Pose::Lies(_) => "Lies", Pose::Tangent(_) => "Tangent", Pose::Through(_) => "Through", Pose::Isolated(_) => "Isolated" }, f.meetings.len()),
        Err(_) => "refused".into(),
    };
    (said, log.verdicts.iter().map(|v| format!("{:?}{:?}", v.predicate, v.sign)).collect(), log.escalations.len())
}

fn unit(r: &mut Rng) -> Vec3<f64> {
    loop {
        let v = Vec3::new(r.range(-1., 1.), r.range(-1., 1.), r.range(-1., 1.));
        let n = v.norm();
        if n > 0.1 && n < 1.0 { return v.normalize(); }
    }
}

struct Drawn { c: [f64; 3], axis: Vec3<f64>, u: Vec3<f64>, a: f64, b: f64, held: Option<(f64, f64)>, run: (f64, f64), n: Vec3<f64>, o: [f64; 3] }

impl Drawn {
    fn build<T: geom_brep::ScalarLanes>(&self, up: T, lean: T) -> (Curve3<T>, Surface<T>, (T, T)) {
        let k = T::from_f64;
        let v = |v: Vec3<f64>| Vec3::new(k(v.x), k(v.y), k(v.z));
        let p = |p: [f64; 3]| Point3::new(k(p[0]), k(p[1]), k(p[2]));
        let frame = geom::Frame::new(p(self.c), v(self.axis), v(self.u));
        let (a, b) = (Size::fixture(k(self.a)), Size::fixture(k(self.b)));
        let c = match self.held {
            Some(ph) => Curve3::Ellipse(geom::Ellipse::anchored_at(frame, (a, b), (k(ph.0), k(ph.1)))),
            None if self.a == self.b => Curve3::circle(p(self.c), v(self.axis), a, v(self.u)),
            None => Curve3::Ellipse(geom::Ellipse::new(frame, a, b)),
        };
        // The normal leaned is not renormalized: an enclosure of nearly units.
        let w = self.n.orthonormal_basis().0;
        let n = v(self.n) + v(w) * lean;
        let s = Surface::Plane { frame: geom::Frame::new(p(self.o) + v(self.n) * up, n, v(self.n.cross(w))) };
        (c, s, (k(self.run.0), k(self.run.1)))
    }
}

pub fn run() {
    // dump <count> <seed> <eps> <family>
    let (count, seed, eps, fam) = (arg(2) as usize, arg(3) as u64, arg(4), arg(5) as u32);
    let band = Band::new(eps, 10.0 * eps).unwrap();
    let mut r = Rng::from_seed(seed);
    use std::io::Write;
    let mut out = std::io::BufWriter::new(std::io::stdout().lock());
    let mut parts = 0;
    for _ in 0..count {
        let tau = std::f64::consts::TAU;
        let axis = unit(&mut r);
        let u = unit(&mut r).cross(axis).normalize();
        let a = r.log_uniform(1e-2, if fam == 2 { 1e6 } else { 1e4 });
        let b = if r.below(2) == 0 { a } else { (a * r.log_uniform(1e-3, 1e3)).clamp(1e-3, if fam == 2 { 1e6 } else { 1e4 }) };
        let far = if fam == 1 { r.log_uniform(1.0, 1e6) } else { 10.0 };
        let c = { let d = unit(&mut r) * far; [d.x, d.y, d.z] };
        let held = (fam == 2 || r.below(6) == 0).then(|| { let t = r.range(-3.2, 3.2); (t.cos(), t.sin()) });
        let len = match r.below(4) { 0 => r.log_uniform(1e-6, 1e-2), 1 => r.range(0.01, 1.0), 2 => r.range(1.0, tau), _ => tau };
        let from = match r.below(4) { 0 => r.range(-50.0, 50.0) * tau, _ => r.range(-tau, tau) };
        let run = if r.below(3) == 0 { (from + len, from) } else { (from, from + len) };
        // Family 3: the section of a rod of radius 0.1 to 10 by a plane that leans
        // off its axis by 1e-8 to 1e-3 rad, over 1e-2 to 10 m of the rod: the
        // ellipse is held on its arc, its long semi-axis is the radius over the lean.
        let (a, b, run, c, held) = if fam == 3 {
            let rad = r.log_uniform(0.1, 10.0);
            let a = rad / r.log_uniform(arg(6), 1e-3);
            let t = r.range(0.3, 2.8);
            let long = r.log_uniform(1e-2, 10.0) / (a * t.sin());
            let run = if r.below(2) == 0 { (0.0, long) } else { (-long * r.unit(), long) };
            (a, rad, run, c, Some((t.cos(), t.sin())))
        } else { (a, b, run, c, held) };
        let n = if fam == 3 { match r.below(3) { 0 => u, 1 => (u + axis * r.range(-1.0, 1.0)).normalize(), _ => unit(&mut r) } } else { match r.below(4) { 0 => (axis + u * r.log_uniform(1e-10, 1e-1)).normalize(), 1 => axis, _ => unit(&mut r) } };
        let mut d = Drawn { c, axis, u, a, b, held, run, n, o: [0.0; 3] };
        // Place the plane by the run's own extreme, read about the centre here and
        // moved along the plane by up to 1e6 (family 1).
        let ph = held.map_or(0.0, |(c, s): (f64, f64)| s.atan2(c));
        let vv = axis.cross(u);
        let (p, q) = (a * n.dot(u), b * n.dot(vv));
        let h0 = if held.is_some() { p * ph.cos() + q * ph.sin() } else { 0.0 };
        let crest = q.atan2(p) - ph;
        let (t0, t1) = (run.0.min(run.1), run.0.max(run.1));
        let mut hs = vec![(ph + t0, 0), (ph + t1, 0)];
        let mut k = ((t0 - crest) / std::f64::consts::PI).ceil();
        while crest + k * std::f64::consts::PI <= t1 { hs.push((ph + crest + k * std::f64::consts::PI, 1)); k += 1.0; }
        let hh: Vec<f64> = hs.iter().map(|(t, _)| p * t.cos() + q * t.sin() - h0).collect();
        // Family 3's heights from the anchor, with no difference of the ellipse's size.
        let hh: Vec<f64> = if fam == 3 { [run.0, run.1].iter().map(|t| { let (c0, s0) = held.unwrap(); let (sh, ch) = (t / 2.0).sin_cos(); let (dc, ds) = (-2.0 * sh * (s0 * ch + c0 * sh), 2.0 * sh * (c0 * ch - s0 * sh)); p * dc + q * ds }).collect() } else { hh };
        let lo = hh.iter().copied().fold(f64::INFINITY, f64::min);
        let hi = hh.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        let by = match r.below(4) { 0 => eps * r.range(-2.0, 30.0), 1 => eps * r.range(0.5, 1.5), 2 => eps * r.range(8.0, 12.0), _ => r.log_uniform(1e-8, 1.0) };
        let off = [lo - by, hi + by][r.below(2)];
        let along = if fam == 1 { r.log_uniform(1e4, 1e6) } else if fam == 3 { r.range(0.0, 1.0) } else { r.range(0.0, 20.0) };
        let w = n.cross(unit(&mut r)).normalize();
        let o = Point3::new(c[0], c[1], c[2]) + n * off + w * along;
        d.o = [o.x, o.y, o.z];
        let (cv, s, rn) = d.build(0.0f64, 0.0);
        let old = say(&cv, rn, &s, band, true);
        let new = say(&cv, rn, &s, band, false);
        // The box and its members.
        let up = [0.0, r.log_uniform(1e-10, 1e-3), eps * r.range(0.1, 8.0)][r.below(3)];
        let ln = [0.0, r.log_uniform(1e-12, 1e-3)][r.below(2)];
        let (ci, si, ri) = d.build(Interval::from_bounds(-up, up), Interval::from_bounds(-ln, ln));
        let bn = say(&ci, ri, &si, band, false);
        let bo = say(&ci, ri, &si, band, true);
        if bn.2 == 0 && bn.0 != "refused" {
            for (x, y) in [(0., 0.), (1., 1.), (-1., 1.), (1., -1.), (-1., -1.), (r.range(-1., 1.), r.range(-1., 1.))] {
                let (cm, sm, rm) = d.build(up * x, ln * y);
                let m = say(&cm, rm, &sm, band, false);
                if m != bn {
                    parts += 1;
                    if parts < 12 { eprintln!("PARTED box {bn:?} member {m:?} up {up:e} lean {ln:e} at {x} {y} a {a:e} b {b:e} by {by:e} run {run:?} held {held:?} main-box {bo:?}"); }
                }
            }
        }
        let Surface::Plane { frame } = &s else { unreachable!() };
        let (Some(conic), n) = (cv.conic(), frame.axis()) else { unreachable!() };
        let f = match &cv { Curve3::Ellipse(_) => geom::Frame::new(Point3::new(c[0], c[1], c[2]), axis, u), _ => conic.frame() };
        let (o, fu, fa) = (frame.origin(), f.u_ref(), f.axis());
        let h = held.unwrap_or((0.0, 0.0));
        let nums = [c[0], c[1], c[2], fa.x, fa.y, fa.z, fu.x, fu.y, fu.z, a, b, h.0, h.1, run.0, run.1, o.x, o.y, o.z, n.x, n.y, n.z];
        for x in nums { write!(out, "{:016x} ", x.to_bits()).unwrap(); }
        writeln!(out, "{} {} {} {} {} {} {}", old.0, old.2, new.0, new.2, format!("{}:{}", bo.0, bo.2), format!("{}:{}", bn.0, bn.2), by).unwrap();
    }
    eprintln!("parted: {parts}");
}
