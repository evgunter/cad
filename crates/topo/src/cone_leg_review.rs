//! Review probe: a cone's parallel legs beside plane sections, posed at
//! random. Dials: `RV_N`, `RV_SEED`.
use super::*;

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

/// The pose's rigid placing of the edges' frame.
#[derive(Clone, Copy, Debug)]
struct Place {
    o: Point3<f64>,
    x: Vec3<f64>,
    y: Vec3<f64>,
    z: Vec3<f64>,
}

impl Place {
    fn random(rng: &mut Rng, far: f64) -> Self {
        let mut v = || Vec3::new(rng.range(-1.0, 1.0), rng.range(-1.0, 1.0), rng.range(-1.0, 1.0));
        let (z, w, o) = (v().normalize(), v(), v());
        let x = (w - z * w.dot(z)).normalize();
        Self { o: Point3::origin() + o * far, x, y: z.cross(x), z }
    }
    fn at(&self, p: Vec3<f64>) -> Point3<f64> {
        self.o + self.x * p.x + self.y * p.y + self.z * p.z
    }
    fn dir(&self, p: Vec3<f64>) -> Vec3<f64> {
        self.x * p.x + self.y * p.y + self.z * p.z
    }
}

#[derive(Clone, Copy, Debug)]
struct Strip {
    place: Place,
    a: f64,
    /// The planes' tilts over the most a section may have.
    tips: [f64; 2],
    levels: [f64; 2],
    moved: f64,
    spline: bool,
    sense: bool,
    /// The face's chart's seam's turn from the edges', and its axis reversed.
    seam: f64,
    flip: bool,
}

impl Strip {
    fn tip(&self, i: usize) -> f64 {
        self.tips[i] * (FRAC_PI_2 - self.a)
    }
    fn slant0(&self, i: usize, u: f64) -> f64 {
        let ((sin, cos), (st, ct)) = (self.a.sin_cos(), self.tip(i).sin_cos());
        self.levels[i] * cos / (ct * cos - st * sin * u.cos())
    }
    fn local(&self, i: usize, u: f64) -> Vec3<f64> {
        let (s, (sin, cos)) = (self.slant0(i, u), self.a.sin_cos());
        Vec3::new(s * sin * u.cos(), s * sin * u.sin(), s * cos)
    }
    fn up(&self) -> f64 {
        -self.moved / self.a.sin()
    }
    /// The foot's slant on the face's cone at the azimuth `u`.
    fn foot(&self, i: usize, u: f64) -> f64 {
        // The offset along the ruling: (p - apex)·ruling.
        self.slant0(i, u) - self.up() * self.a.cos()
    }
    /// The face's chart coordinates of the edges' `(u, v)`.
    fn chart(&self, u: f64, v: f64) -> (f64, f64) {
        if self.flip { (PI - (u - self.seam), -v) } else { (u - self.seam, v) }
    }
    fn face(&self) -> geom::Surface<f64> {
        let z = if self.flip { -self.place.z } else { self.place.z };
        geom::Surface::Cone {
            frame: geom::Frame::new(
                self.place.at(Vec3::new(0.0, 0.0, self.up())),
                z,
                self.place.dir(Vec3::new(self.seam.cos(), self.seam.sin(), 0.0)),
            ),
            half_angle: geom::HalfAngle::fixture(self.a),
        }
    }
    fn section(&self, i: usize) -> Curve3<f64> {
        let (p, q) = (self.local(i, 0.0), self.local(i, PI));
        let c = (p + q) * 0.5;
        let (st, ct) = self.tip(i).sin_cos();
        let size = geom_core::Size::fixture;
        if self.tips[i] == 0.0 {
            return Curve3::circle(self.place.at(c), self.place.z, size((p - q).norm() / 2.0), self.place.x);
        }
        let minor = ((c.z * self.a.tan()).powi(2) - c.x.powi(2)).sqrt();
        Curve3::ellipse(
            self.place.at(c),
            self.place.dir(Vec3::new(-st, 0.0, ct)),
            size((p - q).norm() / 2.0),
            size(minor),
            self.place.dir(Vec3::new(ct, 0.0, st)),
        )
        .unwrap()
    }
    fn region(&self) -> RuledFaceRegion<f64> {
        let mut edges = Vec::new();
        for i in [0, 1] {
            let conic = self.section(i);
            for (t0, t1) in [(0.0, PI), (PI, TAU)] {
                edges.push(RegionEdge {
                    edge: crate::EdgeKey::default(),
                    r#loop: crate::entity::LoopKey::default(),
                    cycle: 0,
                    carrier: if self.spline { fixture_spline_of_conic(&conic, (t0, t1)) } else { conic.clone() },
                    t0: if self.spline { 0.0 } else { t0 },
                    t1: if self.spline { 1.0 } else { t1 },
                    turn: (!self.spline).then(|| fixture_turn(t0, t1)).flatten(),
                    // The author's strip runs its near edge forward about
                    // the axis of an outward normal; the nappe below the
                    // apex and a reversed sense each turn it.
                    forward: ((i == 0) == self.sense) == (self.levels[0] > 0.0),
                    slit: false,
                });
            }
        }
        let mut r = on(&self.face(), edges);
        if !self.sense {
            r.sense = geom_brep::FaceSense::AGAINST;
        }
        r
    }
    fn stations(&self, rng: &mut Rng, top: f64, n: usize) -> Vec<((f64, f64), bool, f64)> {
        let mut out = Vec::new();
        for _ in 0..n {
            let i = rng.below(2);
            let u = match rng.below(4) {
                0 => rng.log_uniform(1e-4, 1.0),
                1 => PI - rng.log_uniform(1e-4, 1.0),
                _ => rng.range(-PI, PI),
            };
            let side = if rng.below(2) == 0 { 1.0 } else { -1.0 };
            let off = side * rng.log_uniform(0.01, 3000.0) * top;
            // By the edge's own foot at `u`, or at the height of an end of
            // the edge, where the leg grazes it elsewhere.
            let v = match rng.below(3) {
                0 => self.foot(i, 0.0) + off,
                1 => self.foot(i, PI) + off,
                _ => self.foot(i, u) + off,
            };
            let gaps = [v.abs() - self.foot(0, u).abs(), self.foot(1, u).abs() - v.abs()];
            let least = gaps[0].abs().min(gaps[1].abs());
            if least < 0.02 * top || v * self.levels[0] <= 0.0 || v.abs() * self.a.sin() < 1e-7 {
                continue;
            }
            out.push(((u, v), gaps[0] > 0.0 && gaps[1] > 0.0, least / top));
        }
        out
    }
}

/// `[door, parallels, rulings, aimed]`, and whether two paths disagree.
fn all<T: geom::StoresFoot + geom_brep::ScalarLanes>(
    strip: &Strip,
    region: &RuledFaceRegion<T>,
    stations: &[((f64, f64), bool, f64)],
    band: Band,
    say: &str,
    tally: &mut [Tally; 4],
) {
    let surface = region.charted.surface();
    for &((u, v), want, gap) in stations {
        let (cu, cv) = strip.chart(u, v);
        let (tu, tv) = (T::from_f64(cu), T::from_f64(cv));
        let mut note = |i: usize, got: Option<bool>, what: &str| {
            tally[i].note(got, want);
            if got.is_some_and(|g| g != want) && tally[i].wrong <= dial("RV_SAY", 4.0) as usize {
                println!("WRONG {say} {what} u {u:.5} v {v:.12} gap {gap:.3} want {want} {strip:?}");
            }
        };
        note(0, region.contains(surface.eval(tu, tv), band).ok().flatten(), "door");
        let foot = QueryFoot::of_chart(surface, Point2::new(tu, tv));
        for (parallel, i) in [(true, 1), (false, 2)] {
            for forward in [true, false] {
                note(i, read_path(region, foot, Path::Single { parallel, forward }, band).ok(), "single");
            }
        }
        for target in targets(&region.edges).take(dial("RV_AIM", 4.0) as usize) {
            for parallel_first in [true, false] {
                for (a, b) in [(true, true), (true, false), (false, true), (false, false)] {
                    let path = Path::Aimed { target, parallel_first, first_forward: a, then_forward: b };
                    note(3, read_path(region, foot, path, band).ok(), "aimed");
                }
            }
        }
    }
}

/// One regime of random strips.
fn regime(name: &str, eps: f64, scale: (f64, f64), far: f64, stand: &[f64], narrow: bool, slender: bool, apex: bool, spline: bool, interval: bool) {
    let mut rng = Rng::from_seed(dial("RV_SEED", 7.0) as u64);
    let n = dial("RV_N", 60.0) as usize;
    for (bn, band) in [("trim", Band::new(0.5 * eps, eps).unwrap()), ("run", Band::new(eps, 10.0 * eps).unwrap())] {
        for &m in stand {
            let mut tally = [Tally::default(); 4];
            let mut count = 0;
            for _ in 0..n {
                let a = if slender {
                    rng.range(0.01, 0.13)
                } else {
                    match rng.below(4) {
                        0 => rng.log_uniform(0.01, 0.3),
                        1 => FRAC_PI_2 - rng.log_uniform(0.01, 0.3),
                        2 => 0.125_f64.atan() + rng.range(-1e-3, 1e-3),
                        _ => rng.range(0.1, 1.5),
                    }
                };
                let near = if apex { rng.log_uniform(dial("RV_AP", 30.0), dial("RV_AP2", 3000.0)) * band.escalate() / a.cos() / a.sin() } else { rng.log_uniform(scale.0, scale.1) / a.sin() };
                let tip = |rng: &mut Rng| match rng.below(4) {
                    0 => 0.0,
                    1 => rng.log_uniform(1e-6, 1e-1),
                    _ => rng.range(0.1, 0.9),
                };
                let t = tip(&mut rng);
                let (gap, t2) = if narrow { (1.0 + rng.log_uniform(4.0, 1e4) * band.escalate() / near, t) } else { (rng.range(1.5, 5.0), t * rng.range(0.0, 1.0)) };
                let nappe = if rng.below(2) == 0 { 1.0 } else { -1.0 };
                // The far edge stands past the near one everywhere.
                let (tm, sn, cs) = ((t * (FRAC_PI_2 - a)).tan(), a.sin(), a.cos());
                let swell = if narrow { 1.0 } else { (cs + tm.abs() * sn) / (cs - tm.abs() * sn).max(1e-3 * cs) / (t * (FRAC_PI_2 - a)).cos() };
                let strip = Strip {
                    place: Place::random(&mut rng, far),
                    a,
                    tips: [t, t2],
                    levels: [nappe * near, nappe * near * gap * swell],
                    moved: m * eps * if rng.below(2) == 0 { 1.0 } else { -1.0 },
                    spline,
                    sense: rng.below(2) == 0,
                    seam: rng.range(-PI, PI),
                    flip: rng.below(2) == 0,
                };
                let region = strip.region();
                let stations = strip.stations(&mut rng, band.escalate(), if interval { 4 } else { 16 });
                count += stations.len();
                let say = format!("{name} {bn} m={m}eps");
                if interval {
                    all(&strip, &{ let mut e = enclosed(&region); e.sense = region.sense; e }, &stations, band, &say, &mut tally);
                } else {
                    all(&strip, &region, &stations, band, &say, &mut tally);
                }
            }
            let f = |t: Tally| format!("{}/{}/{}", t.right, t.wrong, t.unread);
            println!(
                "TALLY {name} {bn} m={m}eps stations {count}: door {} parallel {} ruling {} aimed {}",
                f(tally[0]), f(tally[1]), f(tally[2]), f(tally[3])
            );
        }
    }
}

const M: [f64; 4] = [0.0, 0.999, 9.9, 100.0];

fn rv_cone_unit() { regime("unit", 1e-9, (0.3, 3.0), 1.0, &M, false, false, false, false, false); }
fn rv_cone_far() { regime("far", 1e-9, (0.3, 3.0), 100.0, &M[1..2], false, false, false, false, false); }
fn rv_cone_slender() { regime("slender", 1e-9, (0.3, 3.0), 1.0, &M, false, true, false, false, false); }
fn rv_cone_narrow() { regime("narrow", 1e-9, (0.3, 3.0), 1.0, &M[..2], true, false, false, false, false); }
fn rv_cone_apex() { regime("apex", 1e-9, (0.3, 3.0), 1.0, &M[..2], false, false, true, false, false); }
fn rv_cone_wide() { regime("wide", 1e-9, (20.0, 200.0), 1.0, &M[..2], false, false, false, false, false); }
fn rv_cone_spline() { regime("spline", 1e-9, (0.3, 3.0), 1.0, &M[..2], false, false, false, true, false); }
fn rv_cone_spline_wide() { regime("spline-wide", 1e-9, (5.0, 200.0), 1.0, &M[1..2], false, false, false, true, false); }
fn rv_cone_interval() { regime("interval", 1e-9, (0.3, 3.0), 1.0, &M[1..2], false, false, false, false, true); }

/// A slender cone whose edges all but run along its parallels, standing off
/// it past the band: the leg's plane misses an edge whose foot crosses it.
fn rv_cone_missed() {
    let mut rng = Rng::from_seed(dial("RV_SEED", 7.0) as u64);
    let band = Band::new(1e-9, 1e-8).unwrap();
    for m in [0.999e-9, 9.9e-9, 5e-8, 1e-7, 3e-7, 1e-6] {
        let mut tally = [Tally::default(); 4];
        for _ in 0..dial("RV_N", 60.0) as usize {
            let t = rng.log_uniform(1e-8, 1e-5);
            let strip = Strip {
                place: Place::random(&mut rng, 1.0), a: rng.range(0.05, 0.124), tips: [t, t], levels: [5.0, 9.0],
                moved: if rng.below(2) == 0 { m } else { -m }, spline: false, sense: true, seam: 0.0, flip: false,
            };
            let region = strip.region();
            let mut stations = Vec::new();
            for _ in 0..12 {
                let i = rng.below(2);
                let end = if rng.below(2) == 0 { 0.0 } else { PI };
                let v = strip.foot(i, end) + rng.range(-2.0, 2.0) * m.max(1e-8) * strip.a;
                let u = end + rng.range(-1.0, 1.0);
                let g = [v - strip.foot(0, u), strip.foot(1, u) - v];
                let least = g[0].abs().min(g[1].abs());
                if least > 1.2e-8 { stations.push(((u, v), g[0] > 0.0 && g[1] > 0.0, least / 1e-8)); }
            }
            all(&strip, &region, &stations, band, "missed", &mut tally);
        }
        let f = |t: Tally| format!("{}/{}/{}", t.right, t.wrong, t.unread);
        println!("TALLY missed m={m:e}: door {} parallel {} ruling {} aimed {}", f(tally[0]), f(tally[1]), f(tally[2]), f(tally[3]));
    }
}

fn costs<T: geom::StoresFoot + geom_brep::ScalarLanes>(strip: &Strip, region: &RuledFaceRegion<T>, stations: &[((f64, f64), bool, f64)], band: Band, what: &str) {
    let s = region.charted.surface();
    let ps: Vec<_> = stations.iter().map(|&((u, v), _, _)| { let (a, b) = strip.chart(u, v); s.eval(T::from_f64(a), T::from_f64(b)) }).collect();
    let mut best = [f64::MAX; 2];
    for _ in 0..5 {
        let t = std::time::Instant::now();
        for p in &ps { std::hint::black_box(region.contains(*p, band).is_ok()); }
        best[0] = best[0].min(t.elapsed().as_secs_f64());
        let t = std::time::Instant::now();
        for p in &ps { let foot = QueryFoot::read(s, *p, band); std::hint::black_box(read_path(region, foot, Path::Single { parallel: true, forward: true }, band).is_ok()); }
        best[1] = best[1].min(t.elapsed().as_secs_f64());
    }
    let n = ps.len() as f64;
    println!("COST {what}: door {:.1} us, parallel leg {:.1} us", best[0] / n * 1e6, best[1] / n * 1e6);
}

fn rv_cost() {
    let band = Band::new(1e-9, 1e-8).unwrap();
    for a in [0.08, 0.8, 1.4] {
        for (name, tip, spline) in [("circle", 0.0, false), ("ellipse", 0.4, false), ("spline", 0.4, true)] {
            let strip = Strip { place: Place::random(&mut Rng::from_seed(3), 1.0), a, tips: [tip, tip / 4.0], levels: [1.0, 12.0], moved: 0.9e-9, spline, sense: true, seam: 0.3, flip: false };
            let stations = strip.stations(&mut Rng::from_seed(5), 1e-8, 40);
            let region = strip.region();
            costs(&strip, &region, &stations, band, &format!("{name} a={a} f64"));
            costs(&strip, &enclosed(&region), &stations[..10], band, &format!("{name} a={a} Interval"));
        }
    }
}

pub(crate) fn run(name: &str) -> bool {
 match name {
  "rv_cone_missed" => rv_cone_missed(),
  "rv_cost" => rv_cost(),
  "rv_cone_unit" => rv_cone_unit(),
  "rv_cone_far" => rv_cone_far(),
  "rv_cone_slender" => rv_cone_slender(),
  "rv_cone_narrow" => rv_cone_narrow(),
  "rv_cone_apex" => rv_cone_apex(),
  "rv_cone_wide" => rv_cone_wide(),
  "rv_cone_spline" => rv_cone_spline(),
  "rv_cone_spline_wide" => rv_cone_spline_wide(),
  "rv_cone_interval" => rv_cone_interval(),
  _ => return false,
 }
 true
}
