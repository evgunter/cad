//! Drawn laminas on one turned plane, for the review of PR 11811.
use geom::{Curve3, Surface};
use geom_brep::{EdgeCurveSpec, EdgeDescriptionSpec, FaceSense, ScalarLanes};
use geom_core::test_support::fixture;
use geom_core::{Band, Decide, Point3, Size, Tol, Vec3};
use topo::construction::{Construct as _, FaceSurface, MefSite, MevSite};
use topo::{Body, CarrierRegion, FaceKey, RegionMeets, region_meeting};

pub struct Rng(u64);
impl Rng {
    pub fn new(seed: u64) -> Self { Self(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1) }
    pub fn u(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    pub fn f(&mut self, lo: f64, hi: f64) -> f64 { lo + (hi - lo) * (self.u() >> 11) as f64 / (1u64 << 53) as f64 }
    pub fn below(&mut self, n: usize) -> usize { (self.u() % n as u64) as usize }
    pub fn pick<T: Copy>(&mut self, of: &[T]) -> T { of[self.below(of.len())] }
    pub fn yes(&mut self) -> bool { self.u() & 1 == 0 }
}

pub fn tol() -> Tol { Tol::witness() }
pub fn eps() -> f64 { tol().eps() }
pub fn band() -> Band { Band::linear(tol()).unwrap() }

/// A frame: origin, normal, and the plane's two axes.
#[derive(Clone, Copy, Debug)]
pub struct Frame { pub o: [f64; 3], pub n: [f64; 3], pub u: [f64; 3], pub v: [f64; 3] }

pub fn frame(rng: &mut Rng) -> Frame {
    let mut dir = || loop {
        let d = [rng.f(-1.0, 1.0), rng.f(-1.0, 1.0), rng.f(-1.0, 1.0)];
        let l = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
        if l > 0.2 && l < 1.0 { return d.map(|x| x / l); }
    };
    let cross = |a: [f64; 3], b: [f64; 3]| [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
    let n = dir();
    let w = cross(n, dir());
    let l = (w[0] * w[0] + w[1] * w[1] + w[2] * w[2]).sqrt();
    let u = w.map(|x| x / l);
    let v = cross(n, u);
    let o = [rng.f(-5.0, 5.0), rng.f(-5.0, 5.0), rng.f(-5.0, 5.0)];
    Frame { o, n, u, v }
}

impl Frame {
    pub fn vec<T: Decide>(d: [f64; 3]) -> Vec3<T> { Vec3::new(fixture(d[0]), fixture(d[1]), fixture(d[2])) }
    pub fn at<T: Decide>(&self, x: T, y: T) -> Point3<T> {
        let c = |i: usize| fixture::<T>(self.o[i]) + fixture::<T>(self.u[i]) * x + fixture::<T>(self.v[i]) * y;
        Point3::new(c(0), c(1), c(2))
    }
}

/// A side of a lamina, from the last one's end.
#[derive(Clone, Debug)]
pub enum Seg<T> {
    Line { to: (T, T) },
    /// An ellipse's arc (`a == b` is a circle's) about `c`, whose major axis
    /// is at `tilt`, from the angle `t0` to `t1`, falling or rising.
    Arc { c: (T, T), a: T, b: T, circle: bool, flip: bool, t0: T, t1: T, rising: bool, to: (T, T) },
}

pub fn arc<T: Decide>(c: (T, T), (a, b): (T, T), circle: bool, (t0, t1): (T, T), rising: bool, flip: bool) -> Seg<T> {
    let to = on((c, a, b), t1);
    Seg::Arc { c, a, b, circle, flip, t0, t1, rising, to }
}
pub fn on<T: Decide>((c, a, b): ((T, T), T, T), t: T) -> (T, T) { (c.0 + a * t.cos(), c.1 + b * t.sin()) }

pub fn curve<T: Decide>(f: &Frame, s: &Seg<T>) -> Option<(Curve3<T>, (T, T))> {
    let Seg::Arc { c, a, b, circle, flip, t0, t1, rising, .. } = s else { return None };
    let n = Frame::vec::<T>(f.n);
    let u = Frame::vec::<T>(f.u);
    // `flip` starts the same curve's angle half a turn round.
    let u = if *flip { -u } else { u };
    let pi = fixture::<T>(core::f64::consts::PI);
    let tau = pi + pi;
    let shift = if *flip { pi } else { fixture(0.0) };
    let (n, t0, t1) = if *rising { (n, *t0 - shift, *t1 - shift) } else { (-n, shift - *t0, shift - *t1) };
    let (t0, t1) = if *flip && *rising { (t0 + tau, t1 + tau) } else { (t0, t1) };
    let centre = f.at(c.0, c.1);
    let curve = if *circle { Curve3::circle(centre, n, Size::fixture(*a), u) }
        else { Curve3::ellipse(centre, n, Size::fixture(*a), Size::fixture(*b), u).unwrap() };
    Some((curve, (t0, t1)))
}

/// The lamina whose boundary runs counter-clockwise from `start` along `segs`
/// and closes by a line.
pub fn lamina<T: Decide + topo::AtRestPolicy>(f: &Frame, start: (T, T), segs: &[Seg<T>]) -> Result<(Body<T>, FaceKey), String> {
    let mut body = Body::<T>::new();
    let seed = body.mvfs(f.at(start.0, start.1), FaceSense::ALONG).map_err(|e| format!("{e:?}"))?;
    let flat = Surface::Plane { frame: geom::Frame::new(f.at(fixture(0.0), fixture(0.0)), Frame::vec(f.n), Frame::vec(f.u)) };
    body.set_face_surface(seed.face, FaceSurface::New { surface: flat, sense: FaceSense::AGAINST }).map_err(|e| format!("{e:?}"))?;
    let plane = body.get_face(seed.face).unwrap().surface;
    let mut from = f.at(start.0, start.1);
    let mut chain: Vec<topo::construction::MevCreated> = Vec::new();
    for s in segs {
        let (to, spec) = match s {
            Seg::Line { to } => { let to = f.at(to.0, to.1); (to, EdgeCurveSpec::line_between(from, to)) }
            Seg::Arc { .. } => {
                let (c, (t0, t1)) = curve(f, s).unwrap();
                let to = c.eval(t1);
                (to, EdgeCurveSpec {
                    description: EdgeDescriptionSpec::Chart { surface: plane, image: None, wrap: false, declared: None },
                    carrier: geom_brep::StatedCurve::new(c), param_start: t0, param_end: t1,
                })
            }
        };
        let site = match chain.last() {
            None => MevSite::Lone { r#loop: seed.r#loop },
            Some(m) => MevSite::Fan { he1: m.he_minus, he2: m.he_minus },
        };
        chain.push(body.mev(site, to, spec, tol()).map_err(|e| format!("mev {e:?}"))?);
        from = to;
    }
    let made = body.mef(
        MefSite::Chords { he1: chain.last().unwrap().he_minus, he2: chain[0].he_plus },
        EdgeCurveSpec::line_between(from, f.at(start.0, start.1)),
        FaceSurface::Shared { key: plane, sense: FaceSense::AGAINST }, tol(),
    ).map_err(|e| format!("mef {e:?}"))?;
    Ok((body, made.face))
}

pub type Lam<T> = (Body<T>, FaceKey);

pub fn share<T: Decide + ScalarLanes>(a: &Lam<T>, b: &Lam<T>) -> Result<bool, String> {
    region_meeting(CarrierRegion::face(&a.0, a.1), CarrierRegion::face(&b.0, b.1), band())
        .and_then(|m| m.at_least(RegionMeets::Area))
        .map_err(|e| { let s = format!("{e:?}"); s.chars().take(60).collect() })
}
