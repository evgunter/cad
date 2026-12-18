//! Reviewer's direct battery: a line against a wall / a sphere through
//! `line_wall_roots`, `line_sphere_roots` (the ray's readers) and the
//! edge door `curve_face::cross`. One TSV row per reading; inputs in hex
//! (exact), judged offline by an exact rational oracle (oracle.py).
use geom::Curve3;
use geom_brep::curve_face::line_quadric::{WallRoots, line_sphere_roots, line_wall_roots};
use geom_core::{Band, Point3, Tol, Vec3};

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
    fn range(&mut self, a: f64, b: f64) -> f64 { a + (b - a) * self.next() }
    fn unit(&mut self) -> Vec3<f64> {
        loop {
            let v = Vec3::new(self.range(-1.0, 1.0), self.range(-1.0, 1.0), self.range(-1.0, 1.0));
            let n = v.norm();
            if n > 0.2 && n < 1.0 { return v * (1.0 / n); }
        }
    }
}
fn hx(x: f64) -> String { format!("{:016x}", x.to_bits()) }
fn hv(v: Vec3<f64>) -> String { format!("{},{},{}", hx(v.x), hx(v.y), hx(v.z)) }
fn hp(v: Point3<f64>) -> String { format!("{},{},{}", hx(v.x), hx(v.y), hx(v.z)) }

fn show(r: Result<WallRoots<f64>, ()>) -> String {
    match r {
        Err(()) => "refused".into(),
        Ok(WallRoots::AxisParallel) => "parallel".into(),
        Ok(WallRoots::Tangent) => "tangent".into(),
        Ok(WallRoots::Miss) => "miss".into(),
        #[cfg(feature = "base")]
        Ok(WallRoots::Two(ts, _)) => format!("two:{},{}", hx(ts[0]), hx(ts[1])),
        #[cfg(not(feature = "base"))]
        Ok(WallRoots::Two(ts)) => format!("two:{},{}", hx(ts[0]), hx(ts[1])),
    }
}

fn main() {
    let tol = Tol::witness();
    let eps = tol.eps();
    let band = Band::linear(tol).unwrap();
    let seed: u64 = std::env::var("RV_SEED").ok().and_then(|s| u64::from_str_radix(&s, 16).ok()).unwrap_or(0x51ed_27a9_0c3f_11d7);
    let reps: usize = std::env::var("RV_REPS").ok().and_then(|s| s.parse().ok()).unwrap_or(3);
    let ks = [-1e6, -1e4, -100.0, -30.0, -12.0, -3.0, -1.0, 0.0, 1.0, 3.0, 12.0, 30.0, 100.0, 1e3, 1e4, 1e6];
    let places = [
        ("origin", Point3::new(0.3, -0.2, 0.1)),
        ("mid", Point3::new(700.0, -650.0, 600.0)),
        ("corner", Point3::new(990.0, -985.0, 970.0)),
    ];
    for kind in ["wall", "sphere"] {
        let mut rng = Rng(seed ^ kind.len() as u64);
        for (place, c) in places {
            for r in [1e-4, 1e-2, 1.0, 30.0, 900.0] {
                if r > 100.0 && place != "origin" { continue; }
                for _ in 0..reps {
                    let axis = rng.unit();
                    let m = rng.unit().cross(axis).normalize();
                    let e = axis.cross(m);
                    let betas: &[f64] = if kind == "wall" { &[1.5707963267948966, 1.0, 0.2, 1e-2, 1e-4] } else { &[0.7] };
                    for &beta0 in betas {
                        let beta = if kind == "wall" { beta0 } else { rng.range(0.0, 6.28) };
                        let d = (axis * beta.cos() + e * beta.sin()).normalize();
                        let dir = geom::stated_direction(d);
                        let p = c + m * r;
                        for big in [0.0, 1.0, 1000.0, 2000.0] {
                            for k in ks {
                                let h = k * eps;
                                let foot = p - m * h;
                                let q = foot - d * big;
                                let line = geom::Line { origin: q, dir };
                                let sinb = if kind == "wall" { beta.sin() } else { 1.0 };
                                // The half run about the foot: at most 100 m.
                                let half = (0.75 * r / sinb).min(100.0);
                                let wall_dir = geom::stated_direction(axis);
                                // runs: about the foot; ending before the foot (clamp hi); starting past it (clamp lo)
                                let chord = (2.0 * r * h.abs()).sqrt() / sinb;
                                let runs = [
                                    ("about", (big - half, big + half)),
                                    ("before", (big - half, big - 0.25 * chord.min(half))),
                                    ("after", (big + 0.25 * chord.min(half), big + half)),
                                ];
                                let head = format!(
                                    "{kind}\t{eps:e}\t{place}\t{r:e}\t{beta0:e}\t{big}\t{k}\t{}\t{}\t{}\t{}\t{}",
                                    hp(q), hv(dir.get()), hp(c), hv(wall_dir.get()), hx(r)
                                );
                                // 1. the ray's reader (run (0, span) of a line restated at the run's start)
                                for (rname, (t0, t1)) in runs {
                                    if kind == "sphere" && rname != "about" { continue; }
                                    // the pub fn reads the run (0, span): restate nothing, hand the far run
                                    let got = if kind == "wall" {
                                        let w = geom::Line { origin: c, dir: wall_dir };
                                        #[cfg(feature = "base")]
                                        let g = line_wall_roots(line, w, r, t1, band, geom_brep::curve_face::line_quadric::About::Nearest);
                                        #[cfg(not(feature = "base"))]
                                        let g = line_wall_roots(line, w, r, t1, band);
                                        g.map_err(|_| ())
                                    } else {
                                        #[cfg(feature = "base")]
                                        let g = line_sphere_roots(line, c, r, band, geom_brep::curve_face::line_quadric::About::Nearest);
                                        #[cfg(not(feature = "base"))]
                                        let g = line_sphere_roots(line, c, r, band);
                                        g.map_err(|_| ())
                                    };
                                    println!("ray\t{head}\t{rname}\t{}\t{}\t{}", hx(0.0), hx(t1), show(got));
                                    // 2. the edge door over the same run
                                    let surface = if kind == "wall" {
                                        geom::Surface::Cylinder { frame: geom::Frame::new(c, axis, m), radius: geom::Radius::fixture(r, tol) }
                                    } else {
                                        geom::Surface::Sphere { frame: geom::Frame::new(c, axis, m), radius: geom::Radius::fixture(r, tol) }
                                    };
                                    let (so, sa) = match &surface {
                                        geom::Surface::Cylinder { frame, .. } | geom::Surface::Sphere { frame, .. } => (frame.origin(), frame.axis_unit().get()),
                                        _ => unreachable!(),
                                    };
                                    let curve = Curve3::Line(line);
                                    let got = geom_brep::curve_face::cross(&geom_brep::curve_pair::Span::new(&curve, (t0, t1)), &surface, band);
                                    let verdict = match got {
                                        Ok(cr) => format!("meet{}:{}", cr.meetings.len(), cr.meetings.iter().map(|m| format!("{:?}/{:?}", m.kind, m.place).replace(['\t', '\n'], " ")).collect::<Vec<_>>().join(";")),
                                        Err(rf) => format!("refused{}:{}", rf.found.len(), rf.windows.first().map(|w| format!("{:?}", w.why).chars().take(60).collect::<String>()).unwrap_or_default()),
                                    };
                                    println!("door\t{kind}\t{eps:e}\t{place}\t{r:e}\t{beta0:e}\t{big}\t{k}\t{}\t{}\t{}\t{}\t{}\t{rname}\t{}\t{}\t{verdict}",
                                        hp(q), hv(dir.get()), hp(so), hv(sa), hx(r), hx(t0), hx(t1));
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
