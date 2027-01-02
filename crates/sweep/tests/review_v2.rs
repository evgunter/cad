//! Review probes for PR 12459 (reviewer v2), through the public boolean: a
//! target of its own, self-contained, so that the same file builds on the
//! base tree. Each family writes one line per boolean to
//! `$REVIEW_V2_OUT/<family>.tsv` (case, op, class, detail) and a summary.
//!
//! Classes: `B` built and right by every check made, `E` empty and right,
//! `R` refused (typed), `P` panicked, `W` wrong (a body whose membership,
//! volume, validity or kind of meeting contradicts the oracle).
#![allow(clippy::all, clippy::pedantic, clippy::restriction, clippy::nursery)]
#![allow(missing_docs, unused)]

use core::f64::consts::{FRAC_PI_2, PI, TAU};
use geom_core::{Affine3, Band, Mat3, Point2, Point3, Tol, Vec3};
use profile::{Profile, SketchPlane, test_support::bulge_loop};
use std::io::Write as _;
use std::panic::{AssertUnwindSafe, catch_unwind};
use sweep::test_support::{brick, finished, spheroid_zone};
use sweep::{ExtrudeSide, Extrusion, Revolution, extrude};
use topo::{AtRestBody, BooleanError, BooleanResult, SolidContainment, point_in_solid};

type V = Vec3<f64>;
type P = Point3<f64>;
type Inside = Box<dyn Fn(P) -> Option<bool>>;
type Op = fn(&AtRestBody<f64>, &AtRestBody<f64>, Tol) -> Result<BooleanResult<f64>, BooleanError>;

fn tol() -> Tol {
    Tol::witness()
}

struct Rng(u64);
impl Rng {
    fn unit(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((z ^ (z >> 31)) >> 11) as f64 / 2.0_f64.powi(53)
    }
    fn way(&mut self) -> V {
        let z = 2.0 * self.unit() - 1.0;
        let (s, c) = (TAU * self.unit()).sin_cos();
        let r = (1.0 - z * z).sqrt();
        Vec3::new(r * c, z, r * s)
    }
}

fn p3(v: V) -> P {
    Point3::new(v.x, v.y, v.z)
}
fn v3(p: P) -> V {
    Vec3::new(p.x, p.y, p.z)
}

/// Sample points about `about` at scales from `fine` to `coarse`, and in
/// the box of half-size `wide` about `centre`.
fn points(rng: &mut Rng, about: &[V], fine: f64, coarse: f64, centre: V, wide: V, n: usize) -> Vec<P> {
    let mut out = Vec::new();
    for &at in about {
        for k in 0..n {
            let s = fine * (coarse / fine).powf(k as f64 / (n.max(2) - 1) as f64);
            out.push(p3(at + rng.way() * s));
        }
    }
    for _ in 0..n {
        let d = Vec3::new(
            (2.0 * rng.unit() - 1.0) * wide.x,
            (2.0 * rng.unit() - 1.0) * wide.y,
            (2.0 * rng.unit() - 1.0) * wide.z,
        );
        out.push(p3(centre + d));
    }
    out
}

/// A brick `[x]×[y]×[z]` in the frame of columns `(e0, e1, e2)` at `at`,
/// with its membership.
fn placed_brick(at: V, [e0, e1, e2]: [V; 3], x: (f64, f64), y: (f64, f64), z: (f64, f64)) -> Option<(AtRestBody<f64>, Inside)> {
    let frame = Affine3::from_parts(Mat3::from_cols(e0, e1, e2), at);
    let made = catch_unwind(AssertUnwindSafe(|| {
        let b = finished("brick", brick::<f64>(x, y, z, tol()), tol());
        let rigid = geom_core::test_support::rigid(&frame, tol());
        finished("brick laid", topo::transform_rigid(&b, &rigid).unwrap(), tol())
    }))
    .ok()?;
    let size = (x.1 - x.0).max(y.1 - y.0).max(z.1 - z.0);
    let inside: Inside = Box::new(move |p: P| {
        let d = v3(p) - at;
        let l = [d.dot(e0), d.dot(e1), d.dot(e2)];
        let mut least = f64::INFINITY;
        for (c, (lo, hi)) in l.into_iter().zip([x, y, z]) {
            least = least.min(c - lo).min(hi - c);
        }
        (least.abs() > 1e-7 * size).then_some(least > 0.0)
    });
    Some((made, inside))
}

fn frame_of(up: V, along: V) -> [V; 3] {
    let along = (along - up * along.dot(up)).normalize();
    [along, up.cross(along), up]
}

fn any_square_to(n: V) -> V {
    let k = if n.x.abs() < 0.6 { Vec3::unit_x() } else { Vec3::unit_y() };
    (k - n * k.dot(n)).normalize()
}

static LAST_PANIC: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());

fn quiet_panics() {
    std::panic::set_hook(Box::new(|info| {
        let mut s = info.to_string();
        s.truncate(300);
        *LAST_PANIC.lock().unwrap() = s.replace('\n', " ");
    }));
}

#[derive(Default)]
struct Tally {
    built: u32,
    empty: u32,
    refused: u32,
    panicked: u32,
    wrong: u32,
    unplaced: u32,
    points: u64,
}

struct Out {
    file: std::fs::File,
    tally: Tally,
    name: String,
}

impl Out {
    fn new(name: &str) -> Self {
        quiet_panics();
        let dir = std::env::var("REVIEW_V2_OUT").unwrap_or_else(|_| "/tmp".into());
        let eps = tol().eps();
        let file = std::fs::File::create(format!("{dir}/{name}-{eps:e}.tsv")).unwrap();
        Self { file, tally: Tally::default(), name: name.into() }
    }
    fn line(&mut self, case: &str, op: &str, class: char, detail: &str) {
        match class {
            'B' => self.tally.built += 1,
            'E' => self.tally.empty += 1,
            'R' => self.tally.refused += 1,
            'P' => self.tally.panicked += 1,
            'W' => self.tally.wrong += 1,
            _ => self.tally.unplaced += 1,
        }
        writeln!(self.file, "{case}\t{op}\t{class}\t{detail}").unwrap();
    }
    fn done(mut self) {
        let t = &self.tally;
        let s = format!(
            "SUMMARY {} eps {:e}: built {} empty {} refused {} panicked {} WRONG {} unplaced {} points {}",
            self.name, tol().eps(), t.built, t.empty, t.refused, t.panicked, t.wrong, t.unplaced, t.points
        );
        writeln!(self.file, "{s}").unwrap();
        eprintln!("{s}");
    }
}

fn short(e: &str) -> String {
    let mut s: String = e.chars().take(110).collect();
    s = s.replace(['\n', '\t'], " ");
    s
}

/// What a meeting must be, by how far a plane or an edge stands off the
/// wall, where that is known.
#[derive(Clone, Copy, PartialEq)]
enum Meet {
    Unknown,
    /// Clear by more than the band: nothing shared, no contact.
    Clear,
    /// Deeper than the band: something is shared.
    Cut,
}

struct Case<'a> {
    id: String,
    a: &'a AtRestBody<f64>,
    b: &'a AtRestBody<f64>,
    ina: &'a Inside,
    inb: &'a Inside,
    /// Sample points, in the frame the memberships read, and the map that
    /// takes them to where the bodies are.
    pts: &'a [P],
    map: Option<Affine3<f64>>,
    /// The volumes of a, b and what they share, and the slack, where known.
    vols: Option<(f64, f64, f64, f64)>,
    meet: Meet,
}

fn run(out: &mut Out, case: &Case<'_>) {
    let band = Band::linear(tol()).unwrap();
    let ops: [(&str, Op, bool, fn(bool, bool) -> bool); 4] = [
        ("union", topo::union as Op, false, |x, y| x || y),
        ("a-b", topo::subtract as Op, false, |x, y| x && !y),
        ("b-a", topo::subtract as Op, true, |x, y| !x && y),
        ("inter", topo::intersect as Op, false, |x, y| x && y),
    ];
    let mut vols = [None; 4];
    for (k, (name, op, swap, truth)) in ops.into_iter().enumerate() {
        let (x, y) = if swap { (case.b, case.a) } else { (case.a, case.b) };
        let got = catch_unwind(AssertUnwindSafe(|| op(x, y, tol())));
        let res = match got {
            Err(_) => {
                let why = LAST_PANIC.lock().unwrap().clone();
                out.line(&case.id, name, 'P', &short(&why));
                continue;
            }
            Ok(Err(e)) => {
                out.line(&case.id, name, 'R', &short(&format!("{e:?}")));
                continue;
            }
            Ok(Ok(res)) => res,
        };
        let want_at = |p: P| Some(truth((case.ina)(p)?, (case.inb)(p)?));
        let mut wrong: Option<String> = None;
        let mut detail = String::new();
        let built = res.body();
        let mut checked = 0u64;
        match built {
            None => {
                for &p in case.pts {
                    if want_at(p) == Some(true) {
                        wrong = Some(format!("empty, but {p:?} is in it"));
                        break;
                    }
                    checked += 1;
                }
                vols[k] = Some(0.0);
                if name == "inter" && case.meet == Meet::Cut {
                    wrong = Some("nothing shared where the wall is cut deeper than the band".into());
                }
            }
            Some(b) => {
                let records = b.contacts();
                let n_records = if records.is_empty() { 0 } else { 1 };
                let body = b.body.clone();
                let fin = catch_unwind(AssertUnwindSafe(|| finished("made", body, tol())));
                match fin {
                    Err(_) => {
                        let why = LAST_PANIC.lock().unwrap().clone();
                        wrong = Some(format!("not at rest: {}", short(&why)));
                    }
                    Ok(fin) => {
                        if let Err(e) = topo::validate_pseudomanifold(&b.body, records, tol()) {
                            wrong = Some(format!("invalid: {}", short(&format!("{e:?}"))));
                        }
                        let m = catch_unwind(AssertUnwindSafe(|| {
                            topo::mass_properties(&fin, tol(), topo::test_support::pinned_resolution(tol()))
                                .map(|m| (m.enclosure.volume, m.enclosure.volume_pad))
                        }));
                        match m {
                            Ok(Ok((v, pad))) => {
                                vols[k] = Some(v);
                                detail = format!("vol {v:.9e} contacts {n_records}");
                                if let Some((va, vb, shared, slack)) = case.vols {
                                    let want = match name {
                                        "union" => va + vb - shared,
                                        "a-b" => va - shared,
                                        "b-a" => vb - shared,
                                        _ => shared,
                                    };
                                    if (v - want).abs() > slack + pad {
                                        wrong = Some(format!("volume {v:.9e} against {want:.9e} (slack {slack:e}, pad {pad:e})"));
                                    }
                                }
                            }
                            Ok(Err(e)) => detail = format!("unmeasured {}", short(&format!("{e:?}"))),
                            Err(_) => detail = "measure panicked".into(),
                        }
                        for &p in case.pts {
                            let Some(want) = want_at(p) else { continue };
                            let q = case.map.map_or(p, |m| m.transform_point(p));
                            let got = catch_unwind(AssertUnwindSafe(|| point_in_solid(&fin, q, band, tol())));
                            let got = match got {
                                Ok(Ok(SolidContainment::In)) => true,
                                Ok(Ok(SolidContainment::Out)) => false,
                                _ => continue,
                            };
                            checked += 1;
                            if got != want {
                                wrong = Some(format!("{p:?} is {} it, and is read {}", if want { "in" } else { "out of" }, if got { "in" } else { "out" }));
                                break;
                            }
                        }
                        if name == "union" && case.meet == Meet::Clear && n_records != 0 {
                            wrong = Some("a contact recorded where the two stand clear by more than the band".into());
                        }
                    }
                }
            }
        }
        out.tally.points += checked;
        match (wrong, built.is_some()) {
            (Some(why), _) => out.line(&case.id, name, 'W', &why),
            (None, true) => out.line(&case.id, name, 'B', &detail),
            (None, false) => out.line(&case.id, name, 'E', ""),
        }
    }
    // The four add up, whatever the closed forms.
    if let [Some(u), Some(ab), Some(ba), Some(i)] = vols {
        let size = u.abs().max(1e-300);
        if (u - ab - ba - i).abs() > 1e-6 * size {
            out.line(&case.id, "sum", 'W', &format!("union {u:.9e} against a-b {ab:.9e} + b-a {ba:.9e} + inter {i:.9e}"));
        }
    }
}

fn thin() -> usize {
    std::env::var("REVIEW_V2_THIN").ok().and_then(|s| s.parse().ok()).unwrap_or(1)
}

// ───────────────────────── rods cut aslant ─────────────────────────

struct Rod {
    body: AtRestBody<f64>,
    r: f64,
    depth: f64,
    cut: V,
    mid: V,
    vertex: V,
    tangent: V,
    k: f64,
}

fn rod(r: f64, k: f64, alpha: f64) -> Option<Rod> {
    let theta = (1.0 / k).acos();
    let depth = 2.0 * (r * theta.tan() + 1.0);
    let cut = Vec3::new(-theta.sin() * alpha.cos(), -theta.sin() * alpha.sin(), theta.cos());
    let mid = Vec3::new(0.0, 0.0, depth / 2.0);
    let body = catch_unwind(AssertUnwindSafe(|| {
        let lp = bulge_loop(vec![(Point2::new(-r, 0.0), 1.0), (Point2::new(r, 0.0), 1.0)]);
        let profile = Profile::new(SketchPlane::xy(), vec![lp]).validate(tol()).unwrap();
        let body = extrude(&profile, Extrusion::straight(depth, ExtrudeSide::Along), tol()).unwrap().body;
        let whole = topo::test_support::finished("rod", body, tol());
        topo::splitting::split(&whole, &topo::test_support::split_plane(p3(mid), cut, tol()), tol())
            .unwrap()
            .below
            .body()
            .unwrap()
            .clone()
    }))
    .ok()?;
    Some(Rod {
        body,
        r,
        depth,
        cut,
        mid,
        vertex: Vec3::new(r, 0.0, depth / 2.0 + r * theta.tan() * alpha.cos()),
        tangent: Vec3::new(0.0, 1.0, theta.tan() * alpha.sin()).normalize(),
        k,
    })
}

impl Rod {
    fn inside(&self) -> Inside {
        let (r, cut, mid) = (self.r, self.cut, self.mid);
        Box::new(move |p: P| {
            let d = v3(p);
            let least = (r - (d.x * d.x + d.y * d.y).sqrt()).min(d.z).min(-(d - mid).dot(cut));
            (least.abs() > 1e-7 * r).then_some(least > 0.0)
        })
    }
    fn volume(&self) -> f64 {
        PI * self.r * self.r * self.depth / 2.0
    }
    /// What the rod's piece shares with the half space `up·(p − at) > 0`.
    fn shared(&self, at: V, up: V) -> f64 {
        let (nr, nt) = (160, 320);
        let theta_slope = (self.cut.x.powi(2) + self.cut.y.powi(2)).sqrt() / self.cut.z;
        let mut sum = 0.0;
        for i in 0..nr {
            let rho = self.r * (i as f64 + 0.5) / nr as f64;
            for j in 0..nt {
                let phi = TAU * (j as f64 + 0.5) / nt as f64;
                let (x, y) = (rho * phi.cos(), rho * phi.sin());
                // cut·(p − mid) = 0 at the top.
                let top = self.mid.z - (self.cut.x * x + self.cut.y * y) / self.cut.z;
                let a = up.dot(Vec3::new(x, y, 0.0) - at);
                let b = up.z;
                // z in [0, top] with a + b·z > 0
                let len = if b.abs() < 1e-14 {
                    if a > 0.0 { top } else { 0.0 }
                } else {
                    let z0 = -a / b;
                    if b > 0.0 { (top - z0.max(0.0)).max(0.0) } else { z0.min(top).max(0.0) }
                };
                sum += len * rho;
            }
        }
        let _ = theta_slope;
        sum * (self.r / nr as f64) * (TAU / nt as f64)
    }
}

#[test]
fn rods() {
    let mut out = Out::new("rods");
    let eps = tol().eps();
    let mut rng = Rng(7);
    let mut n = 0usize;
    for (r, k) in [(0.05, 1.25), (0.05, 2.0), (0.05, 5.6), (0.5, 5.6), (0.05, 25.0), (0.05, 80.0)] {
        for alpha in [0.0, 0.4, FRAC_PI_2, 2.0, PI] {
            let Some(rod) = rod(r, k, alpha) else {
                out.line(&format!("rod r{r} k{k} al{alpha}"), "make", 'U', "the rod's piece was not made");
                continue;
            };
            let ina = rod.inside();
            let side = 3.0 * rod.depth;
            let full = [0.0, 0.01, 0.27, 0.8, 1.32, FRAC_PI_2, 2.4, 3.15, 4.0, 5.25, 6.1];
            let mut variants: Vec<(f64, f64, f64)> = full.iter().map(|&l| (l, 0.0, 0.0)).collect();
            if [2.0, 25.0, 80.0].contains(&k) && (alpha == 0.0 || alpha == FRAC_PI_2) {
                for lean in [0.27, 1.32, 3.15, 5.25] {
                    for tilt in [0.4, -0.4, 3.0, -3.0, 30.0, -30.0] {
                        variants.push((lean, tilt, 0.0));
                    }
                    for off in [1.0, -1.0, 3.0, -3.0, 8.0, -8.0, 20.0, -20.0] {
                        variants.push((lean, 0.0, off));
                    }
                }
            }
            for (lean, tilt, off) in variants {
                n += 1;
                if n % thin() != 0 {
                    continue;
                }
                let t = rod.tangent;
                let up = rod.cut * lean.cos() + t.cross(rod.cut) * lean.sin();
                let tau = tilt * eps / (2.0 * r * k);
                let (up, along) = (up * tau.cos() + t * tau.sin(), t * tau.cos() - up * tau.sin());
                let at = rod.vertex + up * (off * eps);
                let id = format!("rod r{r} k{k} al{alpha:.3} lean{lean:.3} tilt{tilt} off{off}");
                let Some((blk, inb)) = placed_brick(at, frame_of(up, along), (-side, side), (-side, side), (0.0, side)) else {
                    out.line(&id, "make", 'U', "the brick was not laid");
                    continue;
                };
                let pts = points(&mut rng, &[rod.vertex], 1e-5 * r, 2.0 * r * k, rod.mid, Vec3::new(r, r, rod.depth / 2.0), 40);
                let shared = rod.shared(at, up);
                let case = Case {
                    id,
                    a: &rod.body,
                    b: &blk,
                    ina: &ina,
                    inb: &inb,
                    pts: &pts,
                    map: None,
                    vols: Some((rod.volume(), 4.0 * side.powi(3), shared, 3e-4 * rod.volume())),
                    meet: Meet::Unknown,
                };
                run(&mut out, &case);
            }
        }
    }
    let wrong = out.tally.wrong + out.tally.panicked;
    out.done();
    assert_eq!(wrong, 0);
}

// ─────────────── every conic edge of other kinds of body ───────────────

fn arcs_cylinder(centre: (f64, f64), r: f64, depth: f64, cuts: &[f64]) -> AtRestBody<f64> {
    let n = cuts.len();
    let chain: Vec<_> = (0..n)
        .map(|i| {
            let (a0, a1) = (cuts[i], if i + 1 < n { cuts[i + 1] } else { cuts[0] + TAU });
            (Point2::new(centre.0 + r * a0.cos(), centre.1 + r * a0.sin()), ((a1 - a0) / 4.0).tan())
        })
        .collect();
    let profile = Profile::new(SketchPlane::xy(), vec![bulge_loop(chain)]).validate(tol()).unwrap();
    extrude(&profile, Extrusion::straight(depth, ExtrudeSide::Along), tol()).unwrap().body
}

fn kinds() -> Vec<(&'static str, Box<dyn Fn() -> AtRestBody<f64>>)> {
    use sweep::test_support as ts;
    let fin = |what: &'static str, b: topo::Body<f64>| finished(what, b, tol());
    let revolved = move |pts: &[(f64, f64)]| {
        finished("revolved", ts::revolved_about_y(ts::corners::<f64>(pts), Revolution::Full, tol()), tol())
    };
    vec![
        ("cyl3", Box::new(move || arcs_cylinder((0.0, 0.0), 0.5, 2.0, &[0.3, 2.1, 4.4]))),
        ("frustum", Box::new(move || revolved(&[(0.0, 0.0), (1.0, 0.0), (0.4, 1.5), (0.0, 1.5)]))),
        ("cone", Box::new(move || revolved(&[(0.0, 0.0), (1.0, 0.0), (0.0, 2.0)]))),
        ("washer", Box::new(move || revolved(&[(0.3, 0.0), (1.0, 0.0), (0.7, 0.8), (0.3, 0.8)]))),
        ("hemisphere", Box::new(move || fin("hemi", ts::hemisphere_on_flat_base(1.0, tol())))),
        ("ball_zone", Box::new(move || fin("zone", spheroid_zone::<f64>((1.0, 1.0), (-0.5, 0.9), Revolution::Full, tol())))),
        ("egg_zone", Box::new(move || fin("zone", spheroid_zone::<f64>((1.0, 1.5), (-0.5, 0.9), Revolution::Full, tol())))),
        ("lentil", Box::new(move || fin("lentil", ts::lentil(tol())))),
        ("lantern", Box::new(move || fin("lantern", ts::lantern(tol())))),
        ("waisted", Box::new(move || fin("waisted", ts::waisted(tol())))),
        ("boss", Box::new(move || fin("boss", ts::boss(true, tol())))),
        ("dome", Box::new(move || fin("dome", ts::dome(1.0, tol())))),
        (
            "drilled",
            Box::new(move || {
                let rod = arcs_cylinder((0.0, 0.0), 0.5, 2.0, &[0.0, PI]);
                let hole = arcs_cylinder((0.1, 0.05), 0.2, 2.0, &[0.5, 0.5 + PI]);
                let made = topo::subtract(&rod, &hole, tol()).unwrap();
                made.body().unwrap().body.clone()
            }),
        ),
        (
            "cut_rod",
            Box::new(move || {
                let rod = arcs_cylinder((0.0, 0.0), 0.5, 6.0, &[0.0, PI]);
                let th = 0.2_f64.acos();
                let plane = topo::test_support::split_plane(Point3::new(0.0, 0.0, 3.0), Vec3::new(-th.sin() * 0.8, -th.sin() * 0.6, th.cos()), tol());
                topo::splitting::split(&rod, &plane, tol()).unwrap().below.body().unwrap().clone()
            }),
        ),
        (
            "cut_cone",
            Box::new(move || {
                let cone = revolved(&[(0.0, 0.0), (1.0, 0.0), (0.4, 1.5), (0.0, 1.5)]);
                let plane = topo::test_support::split_plane(Point3::new(0.0, 0.7, 0.0), Vec3::new(0.25, 0.95, 0.1).normalize(), tol());
                topo::splitting::split(&cone, &plane, tol()).unwrap().below.body().unwrap().clone()
            }),
        ),
    ]
}

#[test]
fn kinds_of_body() {
    let mut out = Out::new("kinds");
    let band = Band::linear(tol()).unwrap();
    let mut rng = Rng(11);
    let mut n = 0usize;
    for (name, make) in kinds() {
        let Ok(body) = catch_unwind(AssertUnwindSafe(|| make())) else {
            let why = LAST_PANIC.lock().unwrap().clone();
            out.line(name, "make", 'U', &short(&why));
            continue;
        };
        // Every conic edge's ends, once each.
        let mut seen: Vec<(V, V, V)> = Vec::new();
        let (mut lo, mut hi) = (Vec3::new(1e9, 1e9, 1e9), Vec3::new(-1e9, -1e9, -1e9));
        for (_, p) in body.vertex_points() {
            lo = Vec3::new(lo.x.min(p.x), lo.y.min(p.y), lo.z.min(p.z));
            hi = Vec3::new(hi.x.max(p.x), hi.y.max(p.y), hi.z.max(p.z));
        }
        for (key, _) in body.edges() {
            let Ok(curve) = body.stored_curve(key) else { continue };
            let carrier = curve.carrier();
            if !matches!(carrier, geom::Curve3::Circle(_) | geom::Curve3::Ellipse(_)) {
                continue;
            }
            let (t0, t1) = curve.params();
            for t in [t0, t1] {
                let (p, d1, d2) = (v3(carrier.eval(t)), carrier.deriv(t).normalize(), carrier.deriv2(t));
                let nn = (d2 - d1 * d2.dot(d1)).normalize();
                if !seen.iter().any(|(q, e, _)| (*q - p).norm() < 1e-9 && e.cross(d1).norm() < 1e-9) {
                    seen.push((p, d1, nn));
                }
            }
        }
        let (centre, wide) = ((lo + hi) * 0.5, (hi - lo) * 0.5 + Vec3::new(0.1, 0.1, 0.1));
        let size = (hi - lo).norm().max(1.0);
        let fin = body.clone();
        let ina: Inside = Box::new(move |p: P| match catch_unwind(AssertUnwindSafe(|| point_in_solid(&fin, p, band, tol()))) {
            Ok(Ok(SolidContainment::In)) => Some(true),
            Ok(Ok(SolidContainment::Out)) => Some(false),
            _ => None,
        });
        let va = topo::mass_properties(&body, tol(), topo::test_support::pinned_resolution(tol()))
            .map(|m| m.enclosure.volume)
            .ok();
        for (p, t, nn) in seen.into_iter().take(8) {
            for lean in [0.0, 0.3, 1.1, FRAC_PI_2, 2.0, 2.9, PI, 3.7, 4.5, 5.4, 6.0] {
                n += 1;
                if n % thin() != 0 {
                    continue;
                }
                let up = nn * lean.cos() + t.cross(nn) * lean.sin();
                let id = format!("{name} at ({:.4},{:.4},{:.4}) t ({:.3},{:.3},{:.3}) lean{lean:.3}", p.x, p.y, p.z, t.x, t.y, t.z);
                let side = 4.0 * size;
                let Some((blk, inb)) = placed_brick(p, frame_of(up, t), (-side, side), (-side, side), (0.0, side)) else {
                    out.line(&id, "make", 'U', "the brick was not laid");
                    continue;
                };
                let pts = points(&mut rng, &[p], 1e-5 * size, 0.5 * size, centre, wide, 30);
                let case = Case { id, a: &body, b: &blk, ina: &ina, inb: &inb, pts: &pts, map: None, vols: None, meet: Meet::Unknown };
                run(&mut out, &case);
                let _ = va;
            }
        }
    }
    let wrong = out.tally.wrong + out.tally.panicked;
    out.done();
    assert_eq!(wrong, 0);
}

// ───────────────────────────── spheroids ─────────────────────────────

fn radii() -> Vec<(f64, f64)> {
    let eps = tol().eps();
    // `REVIEW_V2_RADII=1:1,3:3` asks other radii: a ball as the control.
    if let Ok(list) = std::env::var("REVIEW_V2_RADII") {
        return list
            .split(',')
            .map(|pair| {
                let (a, c) = pair.split_once(':').unwrap();
                (a.parse().unwrap(), c.parse().unwrap())
            })
            .collect();
    }
    [(1.0, 1.5), (1.5, 1.0), (1.0, 3.0), (3.0, 1.0), (1.0, 10.0), (10.0, 1.0), (0.01, 1.0), (1.0, 0.01), (1.0, 100.0), (100.0, 1.0)]
        .into_iter()
        .filter(|&(a, c): &(f64, f64)| eps > 1e-10 || a.max(c) < 10.0)
        .filter(|&(a, c)| {
            let (least, most) = (a.min(c), a.max(c));
            least * least / most > 2e4 * eps
        })
        .collect()
}

fn egg((a, c): (f64, f64)) -> Option<(AtRestBody<f64>, Inside)> {
    let body = catch_unwind(AssertUnwindSafe(|| {
        finished("egg", spheroid_zone::<f64>((a, c), (-FRAC_PI_2, FRAC_PI_2), Revolution::Full, tol()), tol())
    }))
    .ok()?;
    let inside: Inside = Box::new(move |p: P| {
        let f = (p.x * p.x + p.z * p.z) / (a * a) + p.y * p.y / (c * c) - 1.0;
        (f.abs() > 1e-6).then_some(f < 0.0)
    });
    Some((body, inside))
}

/// A unit ball's direction by azimuth and latitude, the seam at azimuth 0.
fn unit((azimuth, latitude): (f64, f64)) -> V {
    let ((su, cu), (sv, cv)) = (azimuth.sin_cos(), latitude.sin_cos());
    Vec3::new(cv * cu, sv, cv * su)
}

/// The spheroid's point that the unit ball's `toward` goes to, and its
/// outward unit normal there.
fn on_wall((a, c): (f64, f64), toward: V) -> (V, V) {
    (
        Vec3::new(a * toward.x, c * toward.y, a * toward.z),
        Vec3::new(toward.x / a, toward.y / c, toward.z / a).normalize(),
    )
}

fn cap(level: f64) -> f64 {
    PI * (1.0 - level).powi(2) * (2.0 + level) / 3.0
}

const TOWARD: [(f64, f64); 12] = [
    (PI, 0.0),
    (1.9, 0.0),
    (0.7, 0.05),
    (PI, 0.4),
    (4.4, -0.7),
    (1.9, 1.2),
    (PI, -1.5),
    (2.5, 1.5607),
    (0.0, FRAC_PI_2),
    (0.0, -FRAC_PI_2),
    (0.0, 0.3),
    (1e-3, 0.3),
];

#[test]
fn touches() {
    let mut out = Out::new("touches");
    let eps = tol().eps();
    let k = tol().k();
    let mut rng = Rng(13);
    let mut n = 0usize;
    for radii in radii() {
        let Some((e, ina)) = egg(radii) else {
            out.line(&format!("{radii:?}"), "make", 'U', "no egg");
            continue;
        };
        let (a, c) = radii;
        let far = 3.0 * a.max(c);
        let solid = 4.0 / 3.0 * PI * a * a * c;
        for toward in TOWARD {
            let t = if toward.1.abs() == FRAC_PI_2 { Vec3::unit_y() * toward.1.signum() } else { unit(toward) };
            let (p, normal) = on_wall(radii, t);
            for off in [0.0, 0.5, -0.5, 0.9, -0.9, 2.0, -2.0, 5.0, -5.0, 12.0, -12.0, 20.0, -20.0, 40.0, -40.0, 100.0, -100.0, 1000.0, -1000.0, 1e5, -1e5] {
                n += 1;
                if n % thin() != 0 {
                    continue;
                }
                let at = p + normal * (off * eps);
                let id = format!("touch {radii:?} toward {toward:?} off {off}");
                let Some((blk, inb)) = placed_brick(at, frame_of(normal, any_square_to(normal)), (-far, far), (-far, far), (0.0, far)) else {
                    out.line(&id, "make", 'U', "the brick was not laid");
                    continue;
                };
                let pts = points(&mut rng, &[p], 1e-5 * a.min(c), a.max(c), Vec3::zero(), Vec3::new(a, c, a), 25);
                let meet = if off >= k + 1.0 {
                    Meet::Clear
                } else if off <= -(k + 1.0) {
                    Meet::Cut
                } else {
                    Meet::Unknown
                };
                // A cap this shallow is under what the measure resolves: its volume is
                // read only where nothing or everything is shared.
                let vols = (off >= 0.0).then_some((solid, 4.0 * far.powi(3), 0.0, 1e-9 * solid));
                let case = Case { id, a: &e, b: &blk, ina: &ina, inb: &inb, pts: &pts, map: None, vols, meet };
                run(&mut out, &case);
            }
        }
    }
    let wrong = out.tally.wrong + out.tally.panicked;
    out.done();
    assert_eq!(wrong, 0);
}

#[test]
fn nicks() {
    let mut out = Out::new("nicks");
    let eps = tol().eps();
    let k = tol().k();
    let mut rng = Rng(17);
    let mut n = 0usize;
    for radii in radii() {
        let Some((e, ina)) = egg(radii) else { continue };
        let (a, c) = radii;
        let (least, most) = (a.min(c), a.max(c));
        let far = 3.0 * most;
        for toward in [(PI, 0.0), (1.9, 0.6), (4.4, -1.1), (2.5, 1.45), (0.7, 0.05)] {
            let (p, normal) = on_wall(radii, unit(toward));
            let axis = Vec3::unit_y();
            // Along the parallel, and along the meridian.
            let east = axis.cross(normal).normalize();
            let north = normal.cross(east);
            for psi in [0.0, FRAC_PI_2, 0.7] {
                let edge = east * psi.cos() + north * psi.sin();
                let m = edge.cross(normal);
                for (depth, what) in [
                    (0.2 * least, "deep"),
                    (1e-3 * least, "milli"),
                    (1000.0 * eps, "1000eps"),
                    (100.0 * eps, "100eps"),
                    (20.0 * eps, "20eps"),
                    (5.0 * eps, "5eps"),
                    (0.5 * eps, "0.5eps"),
                    (0.0, "0"),
                    (-0.5 * eps, "-0.5eps"),
                    (-5.0 * eps, "-5eps"),
                    (-20.0 * eps, "-20eps"),
                    (-1000.0 * eps, "-1000eps"),
                ] {
                    n += 1;
                    if n % thin() != 0 {
                        continue;
                    }
                    // The edge along `edge` through the point `depth` under the
                    // wall, the brick's two faces at a right angle about it,
                    // opening outward.
                    let at = p - normal * depth;
                    let (q1, q2) = ((normal + m).normalize(), (normal - m).normalize());
                    let id = format!("nick {radii:?} toward {toward:?} psi {psi:.2} depth {what}");
                    let Some((blk, inb)) = placed_brick(at, [q1, q2, q1.cross(q2)], (0.0, far), (0.0, far), (-far, far)) else {
                        out.line(&id, "make", 'U', "the brick was not laid");
                        continue;
                    };
                    let pts = points(&mut rng, &[p, at], 1e-5 * least, most, Vec3::zero(), Vec3::new(a, c, a), 25);
                    // The edge is not the wall's deepest chord where the wall
                    // bends unevenly, so only what is far past the band is named.
                    let meet = if depth <= -(k + 1.0) * 2.0 * eps {
                        Meet::Clear
                    } else if depth >= (k + 1.0) * 2.0 * eps {
                        Meet::Cut
                    } else {
                        Meet::Unknown
                    };
                    let case = Case { id, a: &e, b: &blk, ina: &ina, inb: &inb, pts: &pts, map: None, vols: None, meet };
                    run(&mut out, &case);
                }
            }
            // A corner alone through the wall.
            for (depth, what) in [(0.2 * least, "deep"), (1e-3 * least, "milli"), (1000.0 * eps, "1000eps"), (30.0 * eps, "30eps")] {
                for spin in [0.3, 1.7] {
                    n += 1;
                    if n % thin() != 0 {
                        continue;
                    }
                    let u = any_square_to(normal);
                    let w = normal.cross(u);
                    let ring = |ang: f64| ((u * ang.cos() + w * ang.sin()) * (2.0_f64 / 3.0).sqrt() + normal * (1.0_f64 / 3.0).sqrt());
                    let (e0, e1, e2) = (ring(spin), ring(spin + TAU / 3.0), ring(spin + 2.0 * TAU / 3.0));
                    let e2 = if e0.cross(e1).dot(e2) > 0.0 { e2 } else { -e2 };
                    let at = p - normal * depth;
                    let id = format!("corner {radii:?} toward {toward:?} spin {spin} depth {what}");
                    let Some((blk, inb)) = placed_brick(at, [e0, e1, e0.cross(e1)], (0.0, far), (0.0, far), (0.0, far)) else {
                        out.line(&id, "make", 'U', "the brick was not laid");
                        continue;
                    };
                    let pts = points(&mut rng, &[p, at], 1e-5 * least, most, Vec3::zero(), Vec3::new(a, c, a), 25);
                    let case = Case { id, a: &e, b: &blk, ina: &ina, inb: &inb, pts: &pts, map: None, vols: None, meet: Meet::Cut };
                    run(&mut out, &case);
                    let _ = e2;
                }
            }
        }
    }
    let wrong = out.tally.wrong + out.tally.panicked;
    out.done();
    assert_eq!(wrong, 0);
}

/// Half spaces at levels of the unit ball, with their closed forms; then a
/// second cut of what a first one left, across its rim; and the same moved.
#[test]
fn cuts() {
    let mut out = Out::new("cuts");
    let mut rng = Rng(19);
    let mut n = 0usize;
    let turn = Affine3::rotation_about_axis(Point3::new(0.3, -0.2, 0.1), Vec3::new(0.3, 0.5, 0.7).normalize(), 0.83)
        * Affine3::translation(Vec3::new(0.7, -3.1, 0.4));
    let far_off = Affine3::translation(Vec3::new(812.0, -1033.0, 641.0)) * turn;
    for radii in radii() {
        let Some((e, ina)) = egg(radii) else { continue };
        let (a, c) = radii;
        let far = 3.0 * a.max(c);
        let solid = 4.0 / 3.0 * PI * a * a * c;
        let half = |toward: V, level: f64| {
            let (p, normal) = on_wall(radii, toward);
            placed_brick(p * level, frame_of(normal, any_square_to(normal)), (-far, far), (-far, far), (0.0, far))
        };
        for (i, toward) in TOWARD.into_iter().enumerate() {
            let t = unit(toward);
            for level in [0.5, 0.97, 0.2, 0.999, -0.6] {
                n += 1;
                if n % thin() != 0 {
                    continue;
                }
                let id = format!("half {radii:?} toward {toward:?} level {level}");
                let Some((blk, inb)) = half(t, level) else {
                    out.line(&id, "make", 'U', "no brick");
                    continue;
                };
                let (p, _) = on_wall(radii, t);
                let pts = points(&mut rng, &[p * level, p], 1e-4 * a.min(c), a.max(c), Vec3::zero(), Vec3::new(a, c, a), 20);
                let vols = Some((solid, 4.0 * far.powi(3), cap(level) * a * a * c, 1e-7 * solid));
                run(&mut out, &Case { id: id.clone(), a: &e, b: &blk, ina: &ina, inb: &inb, pts: &pts, map: None, vols, meet: Meet::Unknown });
                // The same pair, moved, and moved far.
                if i % 3 == 0 && level == 0.5 {
                    for (what, map) in [("moved", turn), ("far", far_off)] {
                        let moved = catch_unwind(AssertUnwindSafe(|| {
                            let rigid = geom_core::test_support::rigid(&map, tol());
                            (
                                finished("moved", topo::transform_rigid(&e, &rigid).unwrap(), tol()),
                                finished("moved", topo::transform_rigid(&blk, &rigid).unwrap(), tol()),
                            )
                        }));
                        let Ok((me, mb)) = moved else {
                            out.line(&format!("{id} {what}"), "make", 'U', "not moved");
                            continue;
                        };
                        run(&mut out, &Case { id: format!("{id} {what}"), a: &me, b: &mb, ina: &ina, inb: &inb, pts: &pts, map: Some(map), vols, meet: Meet::Unknown });
                    }
                }
            }
        }
        // A second cut of the piece that a first one left, across its rim.
        for (t1, l1, t2, l2) in [
            ((PI, 0.0), 0.5, (PI, 0.9), 0.3),
            ((1.9, 0.0), 0.3, (3.4, 0.2), 0.4),
            ((4.4, -0.7), 0.6, (4.4, 0.6), 0.2),
            ((PI, 0.4), 0.2, (1.9, -0.3), 0.5),
            ((1.9, 1.2), 0.5, (PI, 0.0), 0.1),
        ] {
            n += 1;
            if n % thin() != 0 {
                continue;
            }
            let id = format!("second {radii:?} first {t1:?}@{l1} then {t2:?}@{l2}");
            let (Some((b1, in1)), Some((b2, in2))) = (half(unit(t1), l1), half(unit(t2), l2)) else { continue };
            let piece = catch_unwind(AssertUnwindSafe(|| {
                let made = topo::subtract(&e, &b1, tol()).map_err(|e| format!("{e:?}"))?;
                Ok::<_, String>(finished("piece", made.body().unwrap().body.clone(), tol()))
            }));
            let piece = match piece {
                Ok(Ok(piece)) => piece,
                Ok(Err(e)) => {
                    out.line(&id, "first", 'R', &short(&e));
                    continue;
                }
                Err(_) => {
                    out.line(&id, "first", 'P', &short(&LAST_PANIC.lock().unwrap().clone()));
                    continue;
                }
            };
            let (a2, c2) = radii;
            let inp: Inside = Box::new(move |p: P| {
                let f = (p.x * p.x + p.z * p.z) / (a2 * a2) + p.y * p.y / (c2 * c2) - 1.0;
                let x = (f.abs() > 1e-6).then_some(f < 0.0)?;
                Some(x && !in1(p)?)
            });
            let (p1, _) = on_wall(radii, unit(t1));
            let (p2, _) = on_wall(radii, unit(t2));
            let pts = points(&mut rng, &[p1 * l1, p2 * l2, (p1 * l1 + p2 * l2) * 0.5], 1e-4 * a.min(c), a.max(c), Vec3::zero(), Vec3::new(a, c, a), 25);
            run(&mut out, &Case { id, a: &piece, b: &b2, ina: &inp, inb: &in2, pts: &pts, map: None, vols: None, meet: Meet::Unknown });
        }
    }
    let wrong = out.tally.wrong + out.tally.panicked;
    out.done();
    assert_eq!(wrong, 0);
}
