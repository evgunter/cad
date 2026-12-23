//! Review probes of `by_feet`: a differential fuzz against main's two
//! readings and a closed-form oracle, and cost rows. Not for merge.
use super::*;
use super::super::RegionAsk;
use super::rows::on_body;
use crate::test_support_fixtures as fixtures;
use crate::{Body, FaceKey};
use geom::Curve3;
use geom_core::{RigidMotion, Tol, Vec3};
use std::time::Instant;



pub(super) fn by_placement(
    at: &PartAt<'_, Interval>,
    w: &FaceRead<'_>,
    trim_low: f64,
    region: &mut Regions<'_>,
    band: Band,
) -> Option<Read> {
    if w.posed {
        return None;
    }
    let surface = w.surface;
    let quarter = crate::cell_region::one_disc_radius(surface)?;
    // The caller asks only where `trim_low` is past the band
    // ([`distance_to_face`]); what is left to check is the reach's share.
    if !past_the_band(quarter, band) {
        return None;
    }
    // Every ball the argument below cuts the carrier with has radius `l`,
    // under a quarter of the reach, and a centre on a piece wholly within
    // `l` of the carrier (`top < l` below): the one-disc premise, read
    // here and at each piece. It is not asserted here: given a true
    // reach it holds by `l`'s construction, so an assertion of it would
    // read nothing, and whether the reach is true is
    // `carrier_distance::reach`'s own, which no check at this site can
    // read. The row `each_run_of_a_part_is_placed_on_its_own` varies it:
    // its two-unit trim reads a reach taken as unbounded as one run.
    let l = trim_low.min(quarter);
    let mut pieces: Vec<Option<(f64, f64)>> = vec![match at {
        PartAt::Edge(_, span) => Some((place(span.0).0, place(span.1).1)),
        PartAt::Point(_) => None,
    }];
    // The run the last piece read belongs to: its end parameter and
    // where its station was placed.
    let mut run: Option<(Option<f64>, FaceContainment)> = None;
    let mut read = 0u32;
    while let Some(t) = pieces.pop() {
        read += 1;
        if read > OLD_PIECES.get() {
            return None;
        }
        let Stretch { enc, mid, .. } = match (at, t) {
            (PartAt::Edge(carrier, _), Some(t)) => Stretch::of(carrier, t)?,
            (PartAt::Point(p), _) => Stretch::point(*p),
            (PartAt::Edge(..), None) => return None,
        };
        let adjacent = match (run, t) {
            (Some((Some(end), _)), Some((t0, _))) => end == t0,
            _ => false,
        };
        let split = |pieces: &mut Vec<Option<(f64, f64)>>| -> bool {
            let Some((t0, t1)) = t else { return false };
            let tm = geom::mid_param(t0, t1);
            if !(t0 < tm && tm < t1) {
                return false;
            }
            pieces.push(Some((tm, t1)));
            pieces.push(Some((t0, tm)));
            true
        };
        // question-mark: not-a-search — `None` hands the part to the cell reading, which reads it
        // whole: a fallback, never a refusal ahead of a later reading that could answer
        if past_the_band(lo(carrier_distance::distance(surface, enc)?.0.abs()), band) {
            run = None;
            continue;
        }
        // The piece's reach about its middle, and so its carrier distance
        // from above.
        let spread = [enc.x, enc.y, enc.z]
            .iter()
            .zip([mid.x, mid.y, mid.z])
            .map(|(&e, m)| (hi(e) - lo_signed(m)).max(hi(m) - lo_signed(e)).powi(2))
            .sum::<f64>()
            .sqrt();
        let top = hi(carrier_distance::distance(surface, mid)?.0.abs()) + spread;
        if top.partial_cmp(&l) != Some(core::cmp::Ordering::Less) {
            run = None;
            if !split(&mut pieces) {
                return None;
            }
            continue;
        }
        let placed = match run {
            Some((_, placed)) if adjacent => placed,
            _ => {
                // question-mark: not-a-search — `None` hands the part to the cell reading, which
                // reads it whole: a fallback, never a refusal ahead of a later reading that could
                // answer
                let uv = foot_station(surface, mid, band)?;
                let station = surface.point_jet(uv.0, uv.1).point;
                if hi(separation(&mid, &station)).partial_cmp(&l) != Some(core::cmp::Ordering::Less)
                {
                    return None;
                }
                match region.station(w, uv)? {
                    p @ (FaceContainment::In | FaceContainment::Out) => p,
                    _ => return None,
                }
            }
        };
        run = Some((t.map(|(_, t1)| t1), placed));
        if placed == FaceContainment::In {
            // The face near the piece is the carrier near it: a foot of
            // its middle within the band refuses; a piece whose carrier
            // distance straddles the band is cut.
            // question-mark: not-a-search — `None` hands the part to the cell reading, which reads
            // it whole: a fallback, never a refusal ahead of a later reading that could answer
            let uv = foot_station(surface, mid, band)?;
            let gap = separation(&mid, &surface.point_jet(uv.0, uv.1).point);
            if !past_the_band(hi(gap), band) {
                return Some(Read::InBand(gap));
            }
            run = None;
            if !split(&mut pieces) {
                return None;
            }
        }
    }
    Some(Read::Clear)
}

pub(super) fn by_projection(
    at: &PartAt<'_, Interval>,
    w: &FaceRead<'_>,
    trim_low: f64,
    region: &mut Regions<'_>,
    band: Band,
) -> Option<Read> {
    if !past_the_band(trim_low, band)
        || w.posed
        || !matches!(w.surface.kind(), geom::SurfaceKind::Plane)
    {
        return None;
    }
    let ends = match at {
        PartAt::Point(p) => [*p; 2],
        PartAt::Edge(carrier, span) => {
            carrier.as_line()?;
            [carrier.eval(span.0), carrier.eval(span.1)]
        }
    };
    let (piece, mid) = plane_feet(w, ends)?;
    let uv = foot_station(w.surface, mid, band)?;
    // The feet lie on the plane up to the projection's rounding, and the
    // set is read at that.
    let within = piece_farthest_from_carrier(w.surface, &piece)?;
    let near = crate::cell_region::Near { piece, within };
    match region.near(w, near, uv) {
        CellRegion::Outside => Some(Read::Clear),
        CellRegion::Inside | CellRegion::Undecided => None,
    }
}
std::thread_local! { pub(super) static OLD_PIECES: std::cell::Cell<u32> = const { std::cell::Cell::new(1 << 16) }; }

type P = Point3<f64>;
type V = Vec3<f64>;

fn b() -> Band {
    Band::linear(Tol::witness()).unwrap()
}
fn p(x: f64, y: f64, z: f64) -> P {
    Point3::new(x, y, z)
}
fn n(v: V) -> f64 {
    v.dot(v).sqrt()
}

struct Rng(u64);
impl Rng {
    fn u(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }
    fn f(&mut self) -> f64 {
        (self.u() >> 11) as f64 / (1u64 << 53) as f64
    }
    fn r(&mut self, a: f64, z: f64) -> f64 {
        a + (z - a) * self.f()
    }
    fn k(&mut self, n: usize) -> usize {
        (self.u() % n as u64) as usize
    }
    fn sign(&mut self) -> f64 {
        if self.u() & 1 == 0 { 1.0 } else { -1.0 }
    }
    /// A length: a few bands, a scale between, or a good part of one.
    fn len(&mut self, b: f64) -> f64 {
        match self.k(4) {
            0 | 1 => self.r(0.0, 3.0) * b,
            2 => b * 10f64.powf(self.r(0.5, 6.5)),
            _ => self.r(0.0, 0.5),
        }
    }
    fn off(&mut self, b: f64) -> f64 {
        let s = self.sign();
        s * match self.k(6) {
            0 => 0.0,
            1..=3 => self.r(0.0, 1.6) * b,
            _ => self.len(b),
        }
    }
}

/// A circle's arc: centre, two unit axes, radius, span.
#[derive(Clone)]
struct Arc(P, V, V, f64, (f64, f64));
impl Arc {
    fn at(&self, t: f64) -> P {
        self.0 + (self.1 * t.cos() + self.2 * t.sin()) * self.3
    }
    fn dist(&self, q: P) -> f64 {
        let d = q - self.0;
        let (x, y) = (d.dot(self.1), d.dot(self.2));
        let z = d.dot(self.1.cross(self.2));
        let mut t = y.atan2(x);
        while t < self.4.0 {
            t += core::f64::consts::TAU;
        }
        if t <= self.4.1 {
            (x.hypot(y) - self.3).hypot(z)
        } else {
            n(q - self.at(self.4.0)).min(n(q - self.at(self.4.1)))
        }
    }
}
fn seg(q: P, a: P, c: P) -> f64 {
    let d = c - a;
    let t = ((q - a).dot(d) / d.dot(d)).clamp(0.0, 1.0);
    n(q - (a + d * t))
}

enum Shape {
    Poly(Vec<(f64, f64)>),
    Cyl((f64, f64), (f64, f64)),
    Drum,
    Torus(f64, f64, (f64, f64), (f64, f64)),
    Sphere(f64),
    Cone(f64, f64),
}
const X: V = Vec3 { x: 1.0, y: 0.0, z: 0.0 };
const Y: V = Vec3 { x: 0.0, y: 1.0, z: 0.0 };
const Z: V = Vec3 { x: 0.0, y: 0.0, z: 1.0 };
fn wrap(mut u: f64, from: f64) -> f64 {
    use core::f64::consts::TAU;
    while u < from {
        u += TAU;
    }
    while u >= from + TAU {
        u -= TAU;
    }
    u
}
impl Shape {
    fn at(&self, u: f64, v: f64, off: f64) -> P {
        let (c, s) = (u.cos(), u.sin());
        match self {
            Self::Poly(_) => p(u, v, 1.0 + off),
            Self::Cyl(..) | Self::Drum => p((1.0 + off) * c, (1.0 + off) * s, v),
            Self::Torus(rr, r, ..) => {
                let k = rr + (r + off) * v.cos();
                p(k * c, k * s, (r + off) * v.sin())
            }
            Self::Sphere(_) => {
                let k = (1.0 + off) * v.cos();
                p(k * c, k * s, (1.0 + off) * v.sin())
            }
            Self::Cone(a, _) => {
                let (r, h) = (v * a.sin() + off * a.cos(), v * a.cos() - off * a.sin());
                p(r * c, r * s, h)
            }
        }
    }
    fn dist(&self, q: P) -> f64 {
        use core::f64::consts::TAU;
        let rho = q.x.hypot(q.y);
        let phi = q.y.atan2(q.x);
        match self {
            Self::Poly(v) => {
                let m = v.len();
                let mut inside = false;
                let mut d = f64::INFINITY;
                for i in 0..m {
                    let (a, c) = (v[i], v[(i + 1) % m]);
                    if (a.1 > q.y) != (c.1 > q.y)
                        && q.x < (c.0 - a.0) * (q.y - a.1) / (c.1 - a.1) + a.0
                    {
                        inside = !inside;
                    }
                    d = d.min(seg(q, p(a.0, a.1, 1.0), p(c.0, c.1, 1.0)));
                }
                if inside { (q.z - 1.0).abs() } else { d }
            }
            Self::Drum => {
                let dz = (q.z - q.z.clamp(0.0, 1.0)).abs();
                (rho - 1.0).hypot(dz)
            }
            Self::Cyl(us, vs) => {
                if wrap(phi, us.0) <= us.1 && (vs.0..=vs.1).contains(&q.z) {
                    return (rho - 1.0).abs();
                }
                let mut d = f64::INFINITY;
                for u in [us.0, us.1] {
                    d = d.min(seg(q, self.at(u, vs.0, 0.0), self.at(u, vs.1, 0.0)));
                }
                for v in [vs.0, vs.1] {
                    d = d.min(Arc(p(0.0, 0.0, v), X, Y, 1.0, *us).dist(q));
                }
                d
            }
            Self::Torus(rr, r, us, vs) => {
                let v = q.z.atan2(rho - rr);
                if wrap(phi, us.0) <= us.1 && wrap(v, vs.0) <= vs.1 {
                    return ((rho - rr).hypot(q.z) - r).abs();
                }
                let mut d = f64::INFINITY;
                for u in [us.0, us.1] {
                    let o = X * u.cos() + Y * u.sin();
                    d = d.min(Arc(Point3::origin() + o * *rr, o, Z, *r, *vs).dist(q));
                }
                for v in [vs.0, vs.1] {
                    d = d.min(Arc(p(0.0, 0.0, r * v.sin()), X, Y, rr + r * v.cos(), *us).dist(q));
                }
                d
            }
            Self::Sphere(z) => {
                let rad = rho.hypot(q.z);
                if q.z / rad <= *z {
                    return (rad - 1.0).abs();
                }
                Arc(p(0.0, 0.0, *z), X, Y, (1.0 - z * z).sqrt(), (0.0, TAU)).dist(q)
            }
            Self::Cone(a, z) => {
                let t = rho * a.sin() + q.z * a.cos();
                let slant = z / a.cos();
                if t < 0.0 {
                    rho.hypot(q.z)
                } else if t <= slant {
                    (rho * a.cos() - q.z * a.sin()).abs()
                } else {
                    (rho - slant * a.sin()).hypot(q.z - z)
                }
            }
        }
    }
    /// A chart point near the trim, or anywhere.
    fn place(&self, g: &mut Rng, b: f64) -> (f64, f64) {
        use core::f64::consts::{PI, TAU};
        let near = g.k(3) > 0;
        let d = g.sign() * g.len(b);
        match self {
            Self::Poly(v) => {
                let i = g.k(v.len());
                let (a, c) = (v[i], v[(i + 1) % v.len()]);
                let t = match g.k(4) {
                    0 => 0.0,
                    1 => g.len(b),
                    _ => g.r(-0.1, 1.1),
                };
                let (dx, dy) = (c.0 - a.0, c.1 - a.1);
                let l = dx.hypot(dy);
                (a.0 + dx * t + dy / l * d, a.1 + dy * t - dx / l * d)
            }
            Self::Drum => (g.r(0.0, TAU), if near { g.k(2) as f64 + d } else { g.r(-0.3, 1.3) }),
            Self::Cyl(us, vs) | Self::Torus(_, _, us, vs) => {
                let (u, v) = (g.r(us.0 - 0.3, us.1 + 0.3), g.r(vs.0 - 0.3, vs.1 + 0.3));
                if !near {
                    return (u, v);
                }
                let (ue, ve) = (if g.u() & 1 == 0 { us.0 } else { us.1 }, if g.u() & 1 == 0 { vs.0 } else { vs.1 });
                match g.k(3) {
                    0 => (ue + d, v),
                    1 => (u, ve + d),
                    _ => (ue + d, ve + g.sign() * g.len(b)),
                }
            }
            Self::Sphere(z) => {
                let rim = z.asin();
                (g.r(0.0, TAU), if near { rim + d } else { g.r(-0.5 * PI, 0.5 * PI) })
            }
            Self::Cone(a, z) => {
                let s = z / a.cos();
                let v = match g.k(4) {
                    0 => d,
                    1 => g.r(-0.3 * s, 1.3 * s),
                    _ => s + d,
                };
                (g.r(0.0, TAU), v)
            }
        }
    }
}

/// A part by its points, and as the kernel's.
#[derive(Clone)]
enum Part {
    Pt(P),
    Line(P, P),
    Arc(Arc),
    Cubic([P; 4]),
}
enum Posed {
    Pt(Point3<Interval>),
    Edge(Curve3<Interval>, (Interval, Interval)),
}
impl Part {
    fn at(&self, t: f64) -> P {
        match self {
            Self::Pt(q) => *q,
            Self::Line(a, c) => *a + (*c - *a) * t,
            Self::Arc(a) => a.at(a.4.0 + (a.4.1 - a.4.0) * t),
            Self::Cubic(c) => {
                let s = 1.0 - t;
                let o = Point3::origin();
                o + (c[0] - o) * (s * s * s)
                    + (c[1] - o) * (3.0 * s * s * t)
                    + (c[2] - o) * (3.0 * s * t * t)
                    + (c[3] - o) * (t * t * t)
            }
        }
    }
    fn posed(&self, m: &RigidMotion<f64>) -> Option<Posed> {
        let iv = |x: f64| Interval::from_bounds(x, x);
        let q = |x: &P| m.transform_point(*x);
        let lift = |c: Curve3<f64>| geom_core::scalar_map::Reads::read_brackets(&c);
        Some(match self {
            Self::Pt(x) => Posed::Pt(q(x).map(iv)),
            Self::Line(a, c) => {
                if n(*c - *a) < 1e-12 {
                    return None;
                }
                let (dir, len) = geom_core::UnitVec3::chord(q(c) - q(a));
                Posed::Edge(lift(Curve3::line(q(a), dir)), (iv(0.0), iv(len)))
            }
            Self::Arc(a) => Posed::Edge(
                lift(Curve3::circle(
                    q(&a.0),
                    m.transform_vec(a.1.cross(a.2)),
                    geom_core::Size::fixture(a.3),
                    m.transform_vec(a.1),
                )),
                (iv(a.4.0), iv(a.4.1)),
            ),
            Self::Cubic(c) => {
                let k = geom_core::KnotVector::clamped(vec![0., 0., 0., 0., 1., 1., 1., 1.], 3).unwrap();
                let net = geom::NurbsCurve3::new(k, c.iter().map(q).collect(), vec![1.0; 4]).ok()?;
                Posed::Edge(lift(Curve3::Nurbs(std::sync::Arc::new(net))), (iv(0.0), iv(1.0)))
            }
        })
    }
    /// Its least distance to `s`, by samples refined at every low one.
    fn truth(&self, s: &Shape) -> f64 {
        if let Self::Pt(q) = self {
            return s.dist(*q);
        }
        let mut ts: Vec<f64> = (0..=1500).map(|i| i as f64 / 1500.0).collect();
        for k in 1..60 {
            let e = 0.7f64.powi(k);
            ts.push(e);
            ts.push(1.0 - e);
        }
        ts.sort_by(f64::total_cmp);
        ts.dedup_by(|a, b| (*a - *b).abs() < 1e-7 && *a > 1e-3 && *a < 0.999);
        ts.dedup();
        let f = |t: f64| s.dist(self.at(t));
        let d: Vec<f64> = ts.iter().map(|&t| f(t)).collect();
        let mut best = d.iter().copied().fold(f64::INFINITY, f64::min);
        for i in 0..ts.len() {
            let (l, r) = (i.saturating_sub(1), (i + 1).min(ts.len() - 1));
            if d[i] <= d[l] && d[i] <= d[r] {
                let (mut a, mut c) = (ts[l], ts[r]);
                for _ in 0..70 {
                    let (x, y) = (a + (c - a) * 0.382, a + (c - a) * 0.618);
                    let (fx, fy) = (f(x), f(y));
                    best = best.min(fx).min(fy);
                    if fx < fy { c = y } else { a = x }
                }
            }
        }
        best
    }
}

fn shapes() -> Vec<(&'static str, Body<f64>, FaceKey, Shape)> {
    let tol = Tol::witness();
    let bd = b().escalate();
    let s = 2.0 * bd;
    let mut out = Vec::new();
    for (what, poly) in [
        ("square", vec![(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]),
        ("slot", vec![(-1.0, -1.0), (1.5, -1.0), (1.5, -s), (0.5, -s), (0.5, s), (1.5, s), (1.5, 1.0), (-1.0, 1.0)]),
        ("tongue", vec![(-1.0, -1.0), (0.5, -1.0), (0.5, -s), (1.5, -s), (1.5, s), (0.5, s), (0.5, 1.0), (-1.0, 1.0)]),
        ("needle", vec![(0.0, 0.0), (1.0, 0.0), (0.0, 1e-3)]),
    ] {
        let prism = fixtures::prism::<f64>(&poly, 1.0, tol);
        out.push((what, prism.body, prism.top_face, Shape::Poly(poly)));
    }
    let raw = fixtures::geometric_cube::<f64>(tol).body;
    let top = raw
        .faces()
        .map(|(k, _)| k)
        .find(|&k| matches!(raw.face(k).unwrap().surface().unwrap(), geom::Surface::Plane { frame }
            if frame.axis_unit().get().z.abs() > 0.5 && (frame.origin().z - 1.0).abs() < 1e-12))
        .unwrap();
    out.push(("raw cube", raw, top, Shape::Poly(vec![(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)])));
    let cyl = |b: &Body<f64>| {
        b.faces()
            .map(|(k, _)| k)
            .find(|&k| matches!(b.face(k).unwrap().surface().unwrap(), geom::Surface::Cylinder { .. }))
            .unwrap()
    };
    let drum = fixtures::seamed_drum::<f64>(1.0, 1.0, tol);
    let wall = cyl(&drum);
    out.push(("drum", drum, wall, Shape::Drum));
    let mut sheet = Body::<f64>::new();
    let (face, _) = fixtures::unit_cyl_sheet(&mut sheet, None, (0.25, 1.0), (-1.0, 1.0), geom_brep::FaceSense::AGAINST, tol);
    out.push(("sheet", sheet, face, Shape::Cyl((0.25, 1.0), (-1.0, 1.0))));
    for (what, us, vs) in [
        ("torus outer", (0.3, 1.8), (-1.0, 1.0)),
        ("torus inner", (0.3, 1.8), (2.2, 4.0)),
    ] {
        let (t, f) = crate::boxes::tests::torus_wall(Point3::origin(), Z, X, 2.0, 0.5, us, vs);
        out.push((what, t, f, Shape::Torus(2.0, 0.5, us, vs)));
    }
    for z in [-0.5, 0.5] {
        let (c, f) = fixtures::sphere_cap(z, tol);
        out.push(("sphere", c, f, Shape::Sphere(z)));
    }
    for a in [20.0f64, 80.0] {
        let (c, f) = fixtures::cone_cap(a.to_radians(), 1.0, tol);
        out.push(("cone", c, f, Shape::Cone(a.to_radians(), 1.0)));
    }
    out
}

fn part(g: &mut Rng, s: &Shape, b: f64) -> Part {
    use core::f64::consts::TAU;
    let mut spot = |g: &mut Rng| {
        let (u, v) = s.place(g, b);
        let off = g.off(b);
        (u, v, off)
    };
    let (u, v, off) = spot(g);
    let q = s.at(u, v, off);
    match g.k(8) {
        0 => Part::Pt(q),
        1 | 2 => {
            let (u, v, o) = spot(g);
            Part::Line(q, s.at(u, v, o))
        }
        3 => {
            // A short or long line leaving along any direction.
            let d = Vec3::new(g.r(-1., 1.), g.r(-1., 1.), g.r(-1., 1.));
            Part::Line(q, q + d * g.len(b))
        }
        4 => {
            // A path on the chart: a cubic near the carrier for small steps.
            let l = g.len(b).min(0.4);
            let c = [0, 1, 2, 3].map(|_| {
                let o = g.off(b).clamp(-0.1, 0.1);
                s.at(u + g.r(-l, l), v + g.r(-l, l), o)
            });
            Part::Cubic(c)
        }
        5 => Part::Cubic([0, 1, 2, 3].map(|_| {
            let (u, v, o) = spot(g);
            s.at(u, v, o)
        })),
        _ => {
            // Along a chart line, a whole turn or a stretch.
            let len = if g.k(4) == 0 { TAU } else { g.len(b).max(1e-9) * 4.0 };
            let t0 = g.r(-3.0, 3.0);
            let span = (t0, t0 + len);
            match s {
                Shape::Poly(_) => {
                    // An arc in a plane square to the top, low at `q`.
                    let r = g.r(0.05, 2.0);
                    let a = g.r(0.0, TAU);
                    let dir = X * a.cos() + Y * a.sin();
                    let h = len.min(3.0) * 0.5;
                    if g.u() & 1 == 0 {
                        Part::Arc(Arc(q + Z * r, Z * -1.0, dir, r, (-h, h)))
                    } else {
                        Part::Arc(Arc(q + dir * r, dir, dir.cross(Z), r, span))
                    }
                }
                Shape::Torus(rr, r, ..) if g.u() & 1 == 0 => {
                    let o = X * u.cos() + Y * u.sin();
                    Part::Arc(Arc(Point3::origin() + o * *rr, o, Z, r + off, span))
                }
                Shape::Sphere(_) if g.u() & 1 == 0 => {
                    let o = X * u.cos() + Y * u.sin();
                    Part::Arc(Arc(Point3::origin(), o, Z, 1.0 + off, span))
                }
                _ => Part::Arc(Arc(p(0.0, 0.0, q.z), X, Y, q.x.hypot(q.y), span)),
            }
        }
    }
}

fn motions() -> Vec<RigidMotion<f64>> {
    let t = RigidMotion::rotation_about_normalized_axis(Point3::origin(), Vec3::new(2.0, 3.0, 6.0).normalize(), 0.9)
        .and_then(|m| m.translated(Vec3::new(3.0, -5.0, 2.0)))
        .unwrap();
    vec![RigidMotion::identity(), t]
}

fn env(k: &str, d: u64) -> u64 {
    std::env::var(k).ok().and_then(|s| s.parse().ok()).unwrap_or(d)
}

/// The fuzz: `SEED`, `SECS`.
#[test]
fn fuzz() {
    let bd = b().escalate();
    let mut g = Rng(env("SEED", 1).wrapping_mul(0x1234_5677));
    let start = Instant::now();
    let secs = env("SECS", 40);
    OLD_PIECES.set(3000);
    let mut stat: std::collections::BTreeMap<String, u64> = Default::default();
    let mut bad = Vec::new();
    let all = shapes();
    let moved: Vec<Vec<Body<f64>>> = all
        .iter()
        .map(|(_, body, ..)| motions().iter().map(|m| crate::transform_rigid(body, m).unwrap()).collect())
        .collect();
    while start.elapsed().as_secs() < secs {
        let k = g.k(all.len());
        let mk = g.k(2);
        let (what, _, face, shape) = &all[k];
        let part = part(&mut g, shape, bd);
        let Some(posed) = part.posed(&motions()[mk]) else { continue };
        let truth = part.truth(shape) / bd;
        let (at, from) = match &posed {
            Posed::Pt(q) => (PartAt::Point(*q), RunFrom::Point(*q)),
            Posed::Edge(c, s) => (PartAt::Edge(c, *s), RunFrom::Span(c, *s)),
        };
        let shown = || match &part {
            Part::Pt(q) => format!("pt {q:?}"),
            Part::Line(a, c) => format!("line {a:?} {c:?}"),
            Part::Arc(a) => format!("arc c {:?} x {:?} y {:?} r {} {:?}", a.0, a.1, a.2, a.3, a.4),
            Part::Cubic(c) => format!("cubic {c:?}"),
        };
        let kind = match &part {
            Part::Pt(_) => "pt",
            Part::Line(..) => "line",
            Part::Arc(_) => "arc",
            Part::Cubic(_) => "cubic",
        };
        on_body(&moved[k][mk], *face, None, b(), |w, keyed, regions| {
            let (trim, _) = keyed.trim_parts();
            let Some(mut run) = NearRun::of(from, &trim) else { return };
            while run.cuts() < 1024 && !past_the_band(lo(run.low()), b()) && run.step() {}
            let low = lo(run.low());
            if !past_the_band(low, b()) {
                *stat.entry("trim within".into()).or_default() += 1;
                return;
            }
            let last = std::cell::Cell::new(None);
            let mut noted = |of: &FaceRead<'_>, ask: RegionAsk| {
                if let RegionAsk::Side(uv) | RegionAsk::Station(uv) = &ask {
                    last.set(Some(*uv));
                }
                (regions.read)(of, ask)
            };
            let regions = &mut Regions { read: &mut noted };
            let mut quiet = |who: &str, f: &mut dyn FnMut(&mut Regions<'_>) -> Option<Read>| {
                match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| f(regions))) {
                    Ok(r) => Some(r),
                    Err(_) => {
                        *stat.entry(format!("PANIC {who} {what} {kind}")).or_default() += 1;
                        println!("PANIC {who} {what} pose {mk} uv {:?} trim_low {}: {}", last.get(), low / bd, shown());
                        None
                    }
                }
            };
            let new = quiet("NEW", &mut |g| by_feet(&at, w, low, g, b()));
            let old = quiet("OLD", &mut |g| by_projection(&at, w, low, g, b())
                .or_else(|| by_placement(&at, w, low, g, b())));
            let (Some(new), Some(old)) = (new, old) else { return };
            let name = |r: &Option<Read>| match r {
                Some(Read::Clear) => "clear",
                Some(Read::InBand(_)) => "inband",
                None => "none",
                _ => "other",
            };
            for (who, r) in [("NEW", &new), ("OLD", &old)] {
                let wrong = match r {
                    Some(Read::Clear) => truth < 1.0 - 1e-6,
                    Some(Read::InBand(_)) => truth > 1.0 + 1e-6,
                    _ => false,
                };
                if wrong {
                    *stat.entry(format!("WRONG {who} {what} {kind} {}", name(r))).or_default() += 1;
                    if bad.len() < 12 {
                        bad.push(format!("{who} {what} pose {mk} {r:?} truth {truth} bands trim_low {}: {}", low / bd, shown()));
                    }
                }
            }
            *stat.entry(format!("{kind}: old {} new {}", name(&old), name(&new))).or_default() += 1;
            if new.is_none() && old.is_some() {
                *stat.entry(format!("LOST {what} {kind}")).or_default() += 1;
                let whole = distance_to_face(&at, w, keyed, regions, b());
                *stat.entry(format!("LOST then cells {}", match whole {
                    Read::Clear => "clear",
                    Read::InBand(_) => "inband",
                    _ => "UNDECIDED",
                })).or_default() += 1;
                if stat[&format!("LOST {what} {kind}")] <= 3 {
                    println!("LOST {what} pose {mk} old {old:?} whole {whole:?} truth {truth} trim {}: {}", low / bd, shown());
                }
            }
        });
    }
    for (k, v) in &stat {
        println!("{v:8} {k}");
    }
    for l in &bad {
        println!("BAD {l}");
    }
    assert!(bad.iter().all(|l| l.starts_with("OLD")), "wrong verdicts");
}

/// Named parts, old and new, whole (`distance_to_face`): verdict, asks, time.
#[test]
fn costs() {
    use core::f64::consts::TAU;
    let bd = b().escalate();
    let all = shapes();
    let get = |w: &str| all.iter().find(|s| s.0 == w).unwrap();
    let ring = |h: f64, r: f64, span: (f64, f64)| Part::Arc(Arc(p(0.0, 0.0, h), X, Y, r, span));
    let ngon = |m: usize, r: f64| -> Vec<(f64, f64)> {
        (0..m).map(|k| { let a = TAU * k as f64 / m as f64; (r * a.cos(), r * a.sin()) }).collect()
    };
    let gons: Vec<(String, Body<f64>, FaceKey, Shape)> = [40usize, 160]
        .iter()
        .map(|&m| {
            let q = fixtures::prism::<f64>(&ngon(m, 1.0), 1.0, Tol::witness());
            (format!("{m}-gon"), q.body, q.top_face, Shape::Poly(ngon(m, 1.0)))
        })
        .collect();
    let mut rows: Vec<(String, &Body<f64>, FaceKey, &Shape, Part)> = Vec::new();
    for g in [1e-2, 1e-3, 1e-4, 1e-5, 1e-6, 1e-7, 2.0 * bd] {
        let (_, body, f, s) = get("drum");
        rows.push((format!("drum, whole ring {g:e} over the rim"), body, *f, s, ring(1.0 + g, 1.0, (0.3, 0.3 + TAU))));
        rows.push((format!("drum, 0.05 of ring {g:e} over the rim"), body, *f, s, ring(1.0 + g, 1.0, (0.3, 0.35))));
        for (what, body, f, s) in &gons {
            rows.push((format!("{what}, circle about it {g:e} off, in plane"), body, *f, s, ring(1.0, 1.0 + g, (0.3, 0.3 + TAU))));
        }
        let (_, body, f, s) = get("square");
        // A cubic in the top's plane beside the edge, `g` off at its nearest.
        rows.push((format!("square, planar cubic {g:e} off"), body, *f, s,
            Part::Cubic([p(-0.5, -0.4 - g, 1.0), p(0.3, 0.4 / 3.0 - g, 1.0), p(0.7, 0.4 / 3.0 - g, 1.0), p(1.5, -0.4 - g, 1.0)])));
        rows.push((format!("square, planar cubic ending {g:e} off a corner"), body, *f, s,
            Part::Cubic([p(-g, -g, 1.0), p(-0.3, -0.1, 1.0), p(-0.5, 0.4, 1.0), p(-1.5, 0.4, 1.0)])));
    }
    let (from, to) = (env("LO", 0) as usize, env("HI", 9999) as usize);
    let m = &motions()[env("POSE", 1) as usize];
    for (k, (what, body, f, s, part)) in rows.iter().enumerate() {
        if k % 3 != from % 3 || k > to { continue }
        let moved = crate::transform_rigid(body, m).unwrap();
        let Some(Posed::Edge(c, span)) = part.posed(m) else { continue };
        let truth = part.truth(s) / bd;
        let mut line = format!("COST {what} [truth {truth:.3e} bands]");
        for old in [false, true] {
            OLD.set(old);
            let mut asks = 0u32;
            let t = Instant::now();
            let got = on_body(&moved, *f, None, b(), |w, keyed, regions| {
                let mut counted = |of: &FaceRead<'_>, ask| { asks += 1; (regions.read)(of, ask) };
                distance_to_face(&PartAt::Edge(&c, span), w, keyed, &mut Regions { read: &mut counted }, b())
            });
            line += &format!(" | {} {:.3}s asks {asks} {}", if old { "OLD" } else { "NEW" }, t.elapsed().as_secs_f64(),
                match got { Read::Clear => "clear".into(), o => format!("{o:?}").chars().take(40).collect::<String>() });
        }
        OLD.set(false);
        println!("{line}");
    }
}

/// Main clears and the feet run hands on: how far a whole turn, and less of
/// one, stands from a rim on its own carrier. `SPAN` in radians.
#[test]
fn window() {
    use core::f64::consts::TAU;
    let bd = b().escalate();
    let all = shapes();
    let get = |w: &str| all.iter().find(|s| s.0 == w).unwrap();
    let m = &motions()[env("POSE", 1) as usize];
    let mut rows: Vec<(String, &Body<f64>, FaceKey, &Shape, Part)> = Vec::new();
    for g in [1e-3, 6e-4, 4e-4, 3e-4, 2.5e-4, 2e-4, 1.7e-4, 1.3e-4] {
        for span in [TAU, 3.0] {
            let sp = (0.3, 0.3 + span);
            let (_, body, f, s) = get("drum");
            rows.push((format!("drum span {span:.2} gap {g:e}"), body, *f, s, Part::Arc(Arc(p(0.0, 0.0, 1.0 + g), X, Y, 1.0, sp))));
            let (_, body, f, s) = get("sphere");
            let Shape::Sphere(z) = s else { panic!() };
            let q = s.at(0.0, z.asin() + g, 0.0);
            rows.push((format!("sphere span {span:.2} gap {g:e}"), body, *f, s, Part::Arc(Arc(p(0.0, 0.0, q.z), X, Y, q.x, sp))));
        }
    }
    for (what, body, f, s, part) in rows.iter() {
        let moved = crate::transform_rigid(body, m).unwrap();
        let Some(Posed::Edge(c, span)) = part.posed(m) else { continue };
        let mut line = format!("WINDOW {what} [truth {:.3e} bands]", part.truth(s) / bd);
        for old in [false, true] {
            OLD.set(old);
            let mut asks = 0u32;
            let t = Instant::now();
            let got = on_body(&moved, *f, None, b(), |w, keyed, regions| {
                let mut counted = |of: &FaceRead<'_>, ask| { asks += 1; (regions.read)(of, ask) };
                distance_to_face(&PartAt::Edge(&c, span), w, keyed, &mut Regions { read: &mut counted }, b())
            });
            line += &format!(" | {} {:.2}s asks {asks} {}", if old { "OLD" } else { "NEW" }, t.elapsed().as_secs_f64(),
                match got { Read::Clear => "clear".into(), o => format!("{o:?}").chars().take(40).collect::<String>() });
        }
        OLD.set(false);
        println!("{line}");
    }
}

/// A part beside a cone near its apex, the body `out` units from the origin:
/// whether each reading answers, or the point door panics.
#[test]
fn near_an_apex() {
    let bd = b().escalate();
    let all = shapes();
    let (_, body, f, s) = all.iter().find(|s| s.0 == "cone").unwrap();
    for out in [0.0, 1.0, 10.0, 100.0] {
        let m = RigidMotion::rotation_about_normalized_axis(Point3::origin(), Vec3::new(2.0, 3.0, 6.0).normalize(), 0.9)
            .and_then(|m| m.translated(Vec3::new(out, -out, out)))
            .unwrap();
        let moved = crate::transform_rigid(body, &m).unwrap();
        for slant in [1e-7, 1e-6, 1e-5, 1e-4, 1e-3] {
            let part = Part::Line(s.at(0.4, slant, 0.5 * bd), s.at(0.4, 1.5 * slant, 0.5 * bd));
            let Some(Posed::Edge(c, span)) = part.posed(&m) else { continue };
            let mut line = format!("APEX out {out} slant {slant:e}");
            for old in [false, true] {
                OLD.set(old);
                let got = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    on_body(&moved, *f, None, b(), |w, keyed, regions| {
                        distance_to_face(&PartAt::Edge(&c, span), w, keyed, regions, b())
                    })
                }));
                line += &format!(" | {} {}", if old { "OLD" } else { "NEW" }, match got {
                    Ok(r) => format!("{r:?}").chars().take(28).collect::<String>(),
                    Err(_) => "PANIC".into(),
                });
            }
            OLD.set(false);
            println!("{line}");
        }
    }
}
