R='/root/.local/share/cad-work/review-d/crates/'
def sub(f,a,b):
    s=open(R+f).read(); assert s.count(a)==1,(f,a,s.count(a)); open(R+f,'w').write(s.replace(a,b))
f='topo/src/bound_side.rs'
sub(f,'''    fn along(self, dir: Vec3<T>) -> Self {
        match self {''','''    fn along(self, dir: Vec3<T>, old: bool) -> Self {
        match self {
            Self::Wall(wall) if old => if wall.formed { Self::Formed(wall.section) } else { Self::Read(wall.section) },''')
sub(f,'lever.along(dir), arm)','lever.along(dir, old), arm)')
s=open(R+f).read()
s=s.replace('lever.along(ray)','lever.along(ray, false)')
a='''pub(crate) fn read<T: Decide>(
    dir: Vec3<T>,
    reach: BoundSupport<T>,
    face: FaceDatum<T>,
    rd: Reading<T>,
) -> Result<FirstOrder<T>, BoundSideFault<T>> {
'''
assert s.count(a)==1
s=s.replace(a,a+'''    if review_i::CMP.load(std::sync::atomic::Ordering::Relaxed) && let Some(ChargeLever::Wall(w)) = face.lever {
        let (a, b) = (read_as(dir, reach, face, rd, true), read_as(dir, reach, face, rd, false));
        let (ka, kb) = (review_i::class(a), review_i::class(b));
        let n2 = format!("{:?}", dir.norm_squared() - T::one());
        review_i::note(&ka, &kb, || format!("n2-1 {n2} sin2 {:?} slope {:?} reach {:?} wall {w:?} dir {dir:?}", dir.cross(w.axis).norm_squared(), dir.dot(face.reference.vec()), reach.lever().length()));
    }
    read_as(dir, reach, face, rd, geom_brep::review_i::old(4))
}

/// review
pub mod review_i {
    use super::{BoundSideFault, Decide, FirstOrder};
    use std::collections::BTreeMap;
    use std::sync::{Mutex, atomic::AtomicBool};
    /// compare
    pub static CMP: AtomicBool = AtomicBool::new(false);
    /// counts
    pub static SEEN: Mutex<BTreeMap<String, usize>> = Mutex::new(BTreeMap::new());
    pub(super) fn class<T: Decide>(r: Result<FirstOrder<T>, BoundSideFault<T>>) -> String {
        match r {
            Ok(FirstOrder::Off(s)) => format!("Off {s:?}"),
            Ok(FirstOrder::Tied(t)) => { let by = format!("{:?}", t.by); let by = by.split(['(', ' ']).next().unwrap_or("").to_string();
                format!("Tied {by} {}", match t.descend() { Ok(d) => format!("{d:?}"), Err(e) => format!("{e:?}").split(['(', ' ']).next().unwrap_or("").to_string() }) }
            Err(e) => format!("Err {}", format!("{e:?}").split([' ', '{']).next().unwrap_or("")),
        }
    }
    pub(super) fn note(a: &str, b: &str, more: impl Fn() -> String) {
        let sides = |s: &str| if s.contains("Below") { -1 } else if s.contains("Above") { 1 } else { 0 };
        let k = format!("{a} => {b}");
        if sides(a) * sides(b) < 0 || (a.starts_with("Off") && a != b) { println!("FLIP {k} {}", more()); }
        let mut seen = SEEN.lock().unwrap_or_else(|e| e.into_inner());
        let n = seen.entry(k.clone()).or_default(); *n += 1;
        if a != b && *n <= 3 { println!("CHANGED {k} {}", more()); }
    }
}

fn read_as<T: Decide>(
    dir: Vec3<T>,
    reach: BoundSupport<T>,
    face: FaceDatum<T>,
    rd: Reading<T>,
    old: bool,
) -> Result<FirstOrder<T>, BoundSideFault<T>> {
''')
open(R+f,'w').write(s)
f='topo/src/lib.rs'
sub(f,'pub(crate) mod bound_side;','pub(crate) mod bound_side;\n/// review\npub use bound_side::review_i;\n/// review\npub use boolean::{review_i_charge, review_i_interval};')
sub('topo/src/boolean/mod.rs','pub use sectors::{DeclaredSectorRead,','pub use sectors::{review_i_charge, review_i_interval, DeclaredSectorRead,')
s=open(R+'topo/src/boolean/sectors.rs').read()
k=s.index('/// **A side reading\'s arm gate, quoted at the departure it reads**')
s=s[:k]+r'''
struct Ri(u64);
impl Ri {
    fn next(&mut self) -> f64 { self.0 = self.0.wrapping_add(0x9E3779B97F4A7C15); let mut z = self.0; z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9); z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB); ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64 }
    fn r(&mut self, a: f64, b: f64) -> f64 { a + (b - a) * self.next() }
    fn log(&mut self, a: f64, b: f64) -> f64 { 10f64.powf(self.r(a, b)) }
    fn unit(&mut self) -> Vec3<f64> { loop { let v = Vec3::new(self.r(-1.0, 1.0), self.r(-1.0, 1.0), self.r(-1.0, 1.0)); if v.norm() > 0.2 && v.norm() < 1.0 { return v.normalize(); } } }
}
/// The charge against the distance from the wall's own sheet.
pub fn review_i_charge(seed: u64, n: usize) {
    let mut g = Ri(seed);
    let (mut over, mut checked, mut capped, mut far, mut main_over) = (0, 0, 0, 0, 0);
    let (mut worst, mut by_sin, mut lat): (f64, [f64; 9], f64) = (0.0, [0.0; 9], 0.0);
    for i in 0..n {
        let axis = g.unit(); let u = axis.cross(g.unit()).normalize();
        let frame = geom::Frame::new(Point3::new(g.r(-2.0, 2.0), g.r(-2.0, 2.0), 0.0), axis, u);
        let size = g.log(-2.0, 1.5); let ratio = g.log(0.0, 1.31);
        let round = g.next() < 0.3;
        let (a, b) = if round { (size, size) } else if g.next() < 0.5 { (size * ratio, size) } else { (size, size * ratio) };
        let surface = if round { geom::Surface::Cylinder { frame, radius: geom_core::Size::fixture(size) } } else { geom::Surface::EllipticCylinder { frame, section: geom::SectionAxes::fixture(a, b, geom_core::Tol::witness()) } };
        // the point: near the sharp end, the flat or anywhere
        let quarter = core::f64::consts::FRAC_PI_2;
        let at0 = match i % 3 { 0 => g.r(-3.14, 3.14), k => { let sharp = if a >= b { 0.0 } else { quarter }; sharp + if k == 2 { quarter } else { 0.0 } + g.log(-4.0, 0.0) } };
        let (s0, c0) = at0.sin_cos();
        let (e1, e2) = (frame.u_ref(), frame.v_ref());
        let p = frame.origin() + e1 * (a * c0) + e2 * (b * s0) + axis * g.r(-3.0, 3.0);
        let normal = (e1 * (c0 / a) + e2 * (s0 / b)).normalize();
        let tangent = axis.cross(normal);
        let sin = if g.next() < 0.3 { g.r(0.05, 1.0) } else { g.log(-7.0, 0.0) };
        let t = if g.next() < 0.4 { g.r(0.05, 1.0) } else { g.log(-6.0, 0.0) };
        let (way, hand) = (if g.next() < 0.5 { 1.0 } else { -1.0 }, if g.next() < 0.5 { 1.0 } else { -1.0 });
        let (su, sn) = (hand * sin * (1.0 - t * t).sqrt(), way * sin * t);
        let dir = (axis * ((1.0 - sin) * (1.0 + sin)).sqrt() + tangent * su + normal * sn).normalize();
        let reach = size * g.log(-2.0, 9.0);
        let slope = dir.dot(normal).abs();
        let lever = PierceLever::of(&surface, p).within(reach);
        for old in [true, false] {
            let along = lever.along_for_review(dir, old);
            let (ChargeLever::Read(l0) | ChargeLever::Formed(l0)) = along else { continue };
            let charge = sagitta_charge(slope, along, reach).point_for_review();
            let l = (slope * 0.5 * l0).min(reach);
            if !old && l >= reach { capped += 1; }
            let (x, y) = (l * dir.dot(e1), l * dir.dot(e2));
            let across = l * sin; if !old { let sec = match lever { ChargeLever::Wall(w) => w.section, _ => 0.0 }; lat = lat.max(across / sec); }
            // the point on the sheet by Newton from the vertex's own angle, in differences
            let off = |d: f64| { let (sd, k) = (d.sin(), 2.0 * (0.5 * d).sin().powi(2)); (x - a * (-s0 * sd - c0 * k), y - b * (c0 * sd - s0 * k)) };
            let mut best = f64::INFINITY; let speed = (a * s0).hypot(b * c0);
            let span = (4.0 * across / speed).min(1.5);
            for k in 0..=40 { // starts over the sheet near p
                let mut d = span * (f64::from(k) / 20.0 - 1.0);
                for _ in 0..30 { let (ox, oy) = off(d); let (sn1, cs) = (at0 + d).sin_cos(); let (tx, ty) = (-a * sn1, b * cs); let (nx, ny) = (-a * cs, -b * sn1);
                    let f = ox * tx + oy * ty; let fp = -(tx * tx + ty * ty) + ox * nx + oy * ny; if fp >= 0.0 { break; } let step = f / fp; d -= step; if d.abs() > span { break; } if step.abs() < 1e-16 * d.abs() { break; } }
                if d.abs() <= span { let (ox, oy) = off(d); best = best.min(ox.hypot(oy)); }
            }
            if !best.is_finite() { if !old { far += 1; } continue; }
            let grain = 1e-15 * across / t.max(1e-9) * 4.0 + 1e-9 * charge.abs();
            let r = charge / best;
            if old { if charge > best + grain { main_over += 1; } continue; }
            checked += 1; worst = worst.max(r); let k = (-(sin.log10())).clamp(0.0, 8.0) as usize; by_sin[k] = by_sin[k].max(r);
            if charge > best + grain { over += 1; if over < 15 { println!("OVER {i} charge {charge:e} off {best:e} sin {sin:e} t {t:e} a {a} b {b} at {at0} l {l:e} way {way} reach {reach:e}"); } }
        }
    }
    println!("rays {n} checked {checked} no foot {far} capped {capped} over {over} (old {main_over}) worst charge/distance {worst} by sin decade {by_sin:?} farthest across/section {lat}");
}
/// Sides at `Interval`, the ray a box.
pub fn review_i_interval(seed: u64, n: usize) {
    use geom_core::Interval;
    let mut g = Ri(seed); let band = Band::linear(geom_core::Tol::witness()).expect("band");
    let mut tally: BTreeMap<String, usize> = BTreeMap::new(); let mut wrong = 0;
    for i in 0..n {
        let b = |x: f64, w: f64| Interval::from_bounds(x - w, x + w);
        let bv = |v: Vec3<f64>, w: f64| Vec3::new(b(v.x, w), b(v.y, w), b(v.z, w));
        let axis = g.unit(); let normal = axis.cross(g.unit()).normalize(); let tangent = axis.cross(normal);
        let size = g.log(-1.0, 1.0); let sin = g.log(-6.0, 0.0); let t = g.log(-3.0, 0.0);
        let (way, hand) = (if g.next() < 0.5 { 1.0 } else { -1.0 }, if g.next() < 0.5 { 1.0 } else { -1.0 });
        let dir = (axis * ((1.0 - sin) * (1.0 + sin)).sqrt() + tangent * (hand * sin * (1.0 - t * t).sqrt()) + normal * (way * sin * t)).normalize();
        let w = if i % 4 == 0 { 1e-15 } else { sin * g.log(-5.0, 0.5) }; let wa = if i % 2 == 0 { 1e-15 } else { w };
        let len = g.log(-1.0, 2.0);
        let (d, ax, nn) = (bv(dir, w), bv(axis, wa), bv(normal, 1e-15));
        let base = Point3::new(b(0.0, 0.0), b(0.0, 0.0), b(0.0, 0.0));
        let bound = BoundSupport::Chord { base, far: base + d * b(len, 0.0) };
        let k = Interval::from_bounds(1.0 / size, 1.0 / size);
        let col = |e: Vec3<Interval>| (e - ax * ax.dot(e)) * k;
        let (o, z) = (b(1.0, 0.0), b(0.0, 0.0));
        let bend = FaceBend::Implicit { gradient: nn, hessian: geom_core::Mat3::from_cols(col(Vec3::new(o, z, z)), col(Vec3::new(z, o, z)), col(Vec3::new(z, z, o))), radius: b(size, 0.0), round: None };
        let lever = ChargeLever::Wall(crate::bound_side::WallLever { section: b(size, 0.0), formed: g.next() < 0.5, axis: ax });
        let face = FaceDatum::of_face(OutwardNormal::from_chart(nn, geom_brep::FaceSense::ALONG), bend, lever);
        let side = |old| match crate::bound_side::read_for_review(d, bound, face, Reading::plain(band), old) { Ok(FirstOrder::Off(s)) => Some(s), _ => None };
        let (a, c) = (side(true), side(false)); let truth = if way > 0.0 { Side::Above } else { Side::Below };
        if c.is_some_and(|s| s != truth) { wrong += 1; println!("WRONG {i} {c:?}"); }
        let touches = { let s2 = d.cross(ax).norm_squared(); let txt = format!("{s2:?}"); (txt, s2) };
        let zero = geom_core::Bounds::ends(touches.1).is_none_or(|e| e.lo() <= 0.0);
        let key = format!("box/sin 1e{:+} {} old {} new {}", ((w / sin).log10().floor()).max(-9.0), if zero { "sin2 reaches 0" } else { "sin2 off 0     " }, if a.is_some() { "side" } else { "none" }, if c.is_some() { "side" } else { "none" });
        *tally.entry(key.clone()).or_default() += 1;
        if a.is_some() && c.is_none() && tally[&key] <= 2 { println!("LOST {i} sin {sin:e} t {t:e} w {w:e} len {len} size {size} sin2 {} ", touches.0); }
    }
    for (k, v) in &tally { println!("{v:8} {k}"); } println!("boxes {n} wrong {wrong}");
}

'''+s[k:]
open(R+'topo/src/boolean/sectors.rs','w').write(s)
s=open(R+f.replace('lib.rs','bound_side.rs')).read()
s=s.replace('''impl<T: geom_core::Real> FaceDatum<T> {
    /// A face's datum:''','''impl<T: Decide> ChargeLever<T> { pub(crate) fn along_for_review(self, dir: Vec3<T>, old: bool) -> Self { self.along(dir, old) } }
pub(crate) fn read_for_review<T: Decide>(dir: Vec3<T>, reach: BoundSupport<T>, face: FaceDatum<T>, rd: Reading<T>, old: bool) -> Result<FirstOrder<T>, BoundSideFault<T>> { read_as(dir, reach, face, rd, old) }

impl<T: geom_core::Real> FaceDatum<T> {
    /// A face's datum:''',1)
open(R+'topo/src/bound_side.rs','w').write(s)
