//! REVIEW PROBES for PR 10982 (see REPORT.md). Every row prints; the sweeps
//! assert only that main's reading and the head's agree on built or refused.

#![allow(clippy::all, clippy::pedantic, clippy::unwrap_used, clippy::expect_used, clippy::panic)]
#![allow(clippy::disallowed_methods, clippy::print_stdout, dead_code)]

use core::f64::consts::PI;
use std::collections::BTreeMap;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::atomic::Ordering::Relaxed;

use geom_core::{Angle, Point2, Point3, RigidMotion, Tol, UnitVec3};
use profile::SketchPlane;
use profile::test_support::bulge_loop;
use sweep::Revolution;
use sweep::blend::{chamfer_edges, fillet_edges};
use sweep::test_support::{block, finished, prism, prism_on, revolved_about_y};
use topo::{AtRestBody, Body, Draft, EdgeKey, FaceKey, NeutralPlane, ReplaceFaceError, ShellError};

type P = [f64; 2];

fn tol() -> Tol {
    Tol::witness()
}

struct Lcg(u64);
impl Lcg {
    fn u(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64
    }
    fn r(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * self.u()
    }
    fn n(&mut self, n: usize) -> usize {
        (self.u() * n as f64) as usize
    }
}

fn quiet<R>(f: impl FnOnce() -> R) -> Option<R> {
    let was = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    let out = catch_unwind(AssertUnwindSafe(f)).ok();
    std::panic::set_hook(was);
    out
}

fn shelled(b: &AtRestBody<f64>, t: f64, open: &[FaceKey]) -> Result<AtRestBody<f64>, ShellError<f64>> {
    topo::shell_open(b, t, open, tol(), geom_core::WorkAllowance::ONE).map(|s| s.body)
}

fn as_mutant<R>(m: u8, f: impl FnOnce() -> R) -> R {
    topo::REVIEW_MUTANT.store(m, Relaxed);
    let out = f();
    topo::REVIEW_MUTANT.store(0, Relaxed);
    out
}

fn at(body: &Body<f64>, v: topo::VertexKey) -> Point3<f64> {
    body.vertex_points().find(|(k, _)| *k == v).unwrap().1
}

fn ring(body: &Body<f64>, f: FaceKey) -> Vec<Point3<f64>> {
    body.loop_vertices(body.get_face(f).unwrap().outer).unwrap().into_iter().map(|v| at(body, v)).collect()
}

fn mean(ps: &[Point3<f64>]) -> [f64; 3] {
    let n = ps.len() as f64;
    [ps.iter().map(|p| p.x).sum::<f64>() / n, ps.iter().map(|p| p.y).sum::<f64>() / n, ps.iter().map(|p| p.z).sum::<f64>() / n]
}

fn name_of(e: &ShellError<f64>) -> String {
    let d = match e {
        ShellError::Face { error, .. } => format!("Face/{error:?}"),
        other => format!("{other:?}"),
    };
    let mut head: String = d.chars().take_while(|c| c.is_alphanumeric() || *c == '/').collect();
    if let ShellError::Face { error, .. } = e {
        match &**error {
            ReplaceFaceError::MovedCornersPass { used_up, .. } => {
                head += if used_up.is_some() { "+named" } else { "+none" }
            }
            ReplaceFaceError::Escalated { source } => head += &format!(":{:?}", source.predicate),
            _ => {}
        }
    }
    head
}

/// Which face the refusal is about, as a person would point at it.
fn about(body: &Body<f64>, e: &ShellError<f64>) -> String {
    let ShellError::Face { face, .. } = e else { return "-".into() };
    let r = ring(body, *face);
    let k = body.face_surface(*face).map(|s| s.kind().adjective()).unwrap_or("?");
    let (mut lo, mut hi) = ([f64::MAX; 3], [f64::MIN; 3]);
    for p in &r {
        for (i, c) in [p.x, p.y, p.z].into_iter().enumerate() {
            lo[i] = lo[i].min(c);
            hi[i] = hi[i].max(c);
        }
    }
    let f = |x: f64| (x * 1e6).round() / 1e6;
    format!("{k} {} corners box {:?}..{:?}", r.len(), lo.map(f), hi.map(f))
}

/// The largest wall the head builds under `hi`, to a relative 1e-6, or none.
fn limit(b: &AtRestBody<f64>, hi: f64, steps: usize) -> Option<(f64, f64)> {
    let builds = |t| shelled(b, t, &[]).is_ok();
    let mut lo = [1e-3, 1e-2, 5e-2].into_iter().map(|s| s * hi).find(|&t| builds(t))?;
    let mut hi = hi;
    if builds(hi) {
        return None;
    }
    for _ in 0..steps {
        let mid = 0.5 * (lo + hi);
        if builds(mid) { lo = mid } else { hi = mid }
    }
    Some((lo, hi))
}

fn show(what: &str, b: &AtRestBody<f64>, ts: &[f64]) {
    println!("== {what}");
    for &t in ts {
        let main = as_mutant(20, || quiet(|| shelled(b, t, &[]).map(|_| ())));
        let head = quiet(|| shelled(b, t, &[]).map(|_| ()));
        match head {
            None => println!("  t={t}: PANIC (main {})", main.is_none()),
            Some(Ok(())) => println!("  t={t}: builds (main builds: {:?})", main.map(|m| m.is_ok())),
            Some(Err(e)) => {
                println!("  t={t}: {} about [{}]\n      {e}", name_of(&e), about(b, &e));
                if let Some(Err(m)) = main {
                    println!("      MAIN {} about [{}]: {m}", name_of(&m), about(b, &m));
                } else {
                    println!("      MAIN DIFFERS: {:?}", main.map(|m| m.is_ok()));
                }
            }
        }
    }
}

fn pr(vs: &[(P, f64)], h: f64) -> AtRestBody<f64> {
    let vs = vs.iter().map(|&([x, y], b)| (Point2::new(x, y), b)).collect();
    finished("the prism", prism(vs, h, tol()), tol())
}

fn sharp(ps: &[P], h: f64) -> AtRestBody<f64> {
    pr(&ps.iter().map(|&p| (p, 0.0)).collect::<Vec<_>>(), h)
}

fn edges_where(b: &Body<f64>, f: impl Fn(Point3<f64>, Point3<f64>) -> bool) -> Vec<EdgeKey> {
    b.edges().map(|(k, _)| k).filter(|&e| {
        let (p, q) = b.edge_vertices(e).unwrap();
        f(at(b, p), at(b, q))
    }).collect()
}

fn round(b: &AtRestBody<f64>, r: f64, f: impl Fn(Point3<f64>, Point3<f64>) -> bool) -> AtRestBody<f64> {
    let es = edges_where(b, f);
    let got = fillet_edges(b, &es, r, tol()).expect("rounds");
    finished("rounded", Body::clone(&got.body), tol())
}

fn chamfer(b: &AtRestBody<f64>, r: f64, f: impl Fn(Point3<f64>, Point3<f64>) -> bool) -> AtRestBody<f64> {
    let es = edges_where(b, f);
    let got = chamfer_edges(b, &es, r, tol()).expect("chamfers");
    finished("chamfered", Body::clone(&got.body), tol())
}

fn drafted(b: &AtRestBody<f64>, z0: f64, angle: f64) -> AtRestBody<f64> {
    let walls: Vec<FaceKey> = b.faces().map(|(f, _)| f)
        .filter(|&f| topo::face_normal::face_plane(b, f).is_some_and(|p| p.normal.z.abs() < 0.5)).collect();
    drafted_walls(b, &walls, z0, angle)
}

fn drafted_walls(b: &AtRestBody<f64>, walls: &[FaceKey], z0: f64, angle: f64) -> AtRestBody<f64> {
    let d = Draft {
        pull: UnitVec3::exact_z(),
        neutral: NeutralPlane { origin: Point3::new(0.0, 0.0, z0), normal: UnitVec3::exact_z() },
        angle: Angle::radians(angle),
    };
    topo::draft_faces(b, walls, d, tol()).expect("drafts").body
}

/// A shaft of radius 10 mm with a flat at `y = 8 mm`, and the flat's right
/// corner cut by a chamfer.
fn d_shaft_chamfered(flat_to: f64, at_deg: f64) -> AtRestBody<f64> {
    let r = 0.01;
    let a = [-0.006, 0.008];
    let c = [r * at_deg.to_radians().cos(), r * at_deg.to_radians().sin()];
    let turn = 2.0 * PI + at_deg.to_radians() - f64::atan2(a[1], a[0]);
    pr(&[(c, 0.0), ([flat_to, 0.008], 0.0), (a, (turn / 4.0).tan())], 0.05)
}

/// The same shaft, the corner rounded at 3 mm: the round starts smoothly on
/// the flat and ends on the shaft's own round at a crease.
fn d_shaft_rounded(flat_to: f64, r1: f64) -> AtRestBody<f64> {
    let r = 0.01;
    let a = [-0.006, 0.008];
    let ctr = [flat_to, 0.008 - r1];
    let d = f64::hypot(ctr[0], ctr[1]);
    let off = ((r * r - d * d - r1 * r1) / (2.0 * d * r1)).acos();
    let th = f64::atan2(ctr[1], ctr[0]) + off;
    let c = [ctr[0] + r1 * th.cos(), ctr[1] + r1 * th.sin()];
    let small = PI / 2.0 - th;
    let turn = 2.0 * PI + f64::atan2(c[1], c[0]) - f64::atan2(a[1], a[0]);
    pr(&[(c, (small / 4.0).tan()), ([flat_to, 0.008], 0.0), (a, (turn / 4.0).tan())], 0.05)
}

fn turned(ps: &[(P, f64)], rev: Revolution<f64>) -> AtRestBody<f64> {
    let vs = ps.iter().map(|&([x, y], b)| (Point2::new(x, y), b)).collect();
    finished("the turned part", revolved_about_y(vs, rev, tol()), tol())
}

fn near(b: &AtRestBody<f64>, hi: f64) -> Vec<f64> {
    match limit(b, hi, 24) {
        Some((lo, hi)) => vec![lo * 0.999, hi * 1.001, hi * 1.2],
        None => vec![hi],
    }
}

fn case(what: &str, hi: f64, make: impl Fn() -> AtRestBody<f64>) {
    let Some(b) = quiet(make) else {
        println!("== {what}: NOT BUILT");
        return;
    };
    let ts = quiet(|| near(&b, hi)).unwrap_or_else(|| vec![hi]);
    show(what, &b, &ts);
}

#[test]
fn review_ordinary_parts() {
    // Three corners on the cap, one side a big arc.
    for (f, d) in [(0.004, 40.0), (0.002, 45.0), (0.005, 48.0)] {
        case(&format!("D-shaft, flat to {f}, chamfer to {d} deg"), 0.0095, || d_shaft_chamfered(f, d));
    }
    for f in [0.0048, 0.005] {
        case(&format!("D-shaft, flat to {f}, corner rounded"), 0.0095, || d_shaft_rounded(f, 0.003));
    }
    // The mirror image, so the walk goes the other way.
    case("cam: a drop, two flats and an arc", 0.0095, || {
        let c = [0.006, 0.008];
        let e = f64::to_radians(140.0);
        let a = [0.01 * e.cos(), 0.01 * e.sin()];
        let turn = 2.0 * PI + f64::atan2(c[1], c[0]) - e;
        pr(&[(c, 0.0), ([-0.004, 0.008], 0.0), (a, (turn / 4.0).tan())], 0.05)
    });
    // Plain boxes and other all-planar parts.
    case("cube 20 mm", 0.03, || finished("c", block::<f64>(0.02, 0.02, 0.02, tol()), tol()));
    case("box 60 40 10 mm", 0.03, || finished("c", block::<f64>(0.06, 0.04, 0.01, tol()), tol()));
    case("box 60 10 10 mm", 0.03, || finished("c", block::<f64>(0.06, 0.01, 0.01, tol()), tol()));
    case("triangular bar", 0.03, || sharp(&[[0.0, 0.0], [0.03, 0.0], [0.0, 0.02]], 0.05));
    case("regular hexagon bar", 0.03, || {
        let p: Vec<P> = (0..6).map(|i| f64::to_radians(60.0 * i as f64)).map(|a| [0.01 * a.cos(), 0.01 * a.sin()]).collect();
        sharp(&p, 0.05)
    });
    case("drafted box, 20 deg", 0.05, || drafted(&finished("c", block::<f64>(0.04, 0.06, 0.04, tol()), tol()), 0.0, f64::to_radians(20.0)));
    case("drafted square box, 20 deg", 0.05, || drafted(&finished("c", block::<f64>(0.04, 0.04, 0.04, tol()), tol()), 0.0, f64::to_radians(20.0)));
    // A flat that tapers: it runs out at one end only.
    let plan = [[0.0, 0.0], [0.06, 0.0], [0.06, 0.016], [0.0, 0.012]];
    case("tapered flat beside a chamfer", 0.01, || chamfer(&sharp(&plan, 0.03), 0.01, |p, q| p.y.abs() + q.y.abs() + p.z.abs() + q.z.abs() < 1e-9));
    case("tapered flat beside a round", 0.01, || round(&sharp(&plan, 0.03), 0.01, |p, q| p.y.abs() + q.y.abs() + p.z.abs() + q.z.abs() < 1e-9));
    // A strip whose ends lean: its passing edge is longer than it is wide.
    let lean = [[0.0, 0.0], [0.06, 0.0], [0.072, 0.012], [0.012, 0.012]];
    case("leaning strip 2 mm wide beside a chamfer", 0.01, || chamfer(&sharp(&lean, 0.03), 0.01, |p, q| p.y.abs() + q.y.abs() + p.z.abs() + q.z.abs() < 1e-9));
    case("leaning strip 2 mm wide beside a round", 0.01, || round(&sharp(&lean, 0.03), 0.01, |p, q| p.y.abs() + q.y.abs() + p.z.abs() + q.z.abs() < 1e-9));
    // Drafted, then rounded.
    case("drafted flat between a round and a wall", 0.01, || {
        let b = finished("c", block::<f64>(0.06, 0.0055, 0.03, tol()), tol());
        let d = drafted(&b, 0.0, f64::to_radians(2.0));
        round(&d, 0.004, |p, q| p.y.abs() + q.y.abs() + p.z.abs() + q.z.abs() < 1e-9)
    });
    // Rounds beside rounds.
    case("two rounds with a flat 1 mm wide between them", 0.01, || round(&finished("c", block::<f64>(0.06, 0.009, 0.03, tol()), tol()), 0.004, |p, q| p.z.abs() + q.z.abs() < 1e-9 && (p.y - q.y).abs() < 1e-9));
    case("all four bottom edges rounded, 9 deep", 0.01, || round(&finished("c", block::<f64>(0.06, 0.009, 0.03, tol()), tol()), 0.004, |p, q| p.z.abs() + q.z.abs() < 1e-9));
    case("all twelve edges rounded, 9 deep", 0.01, || round(&finished("c", block::<f64>(0.06, 0.009, 0.03, tol()), tol()), 0.004, |_, _| true));
    // Turned parts: every wall has a seam.
    let shaft = |w: f64| vec![([0.0, 0.0], 0.0), ([0.01, 0.0], 0.0), ([0.014, 0.004], 0.0), ([0.014, 0.004 + w], 0.0), ([0.01, 0.008 + w], 0.0), ([0.0, 0.008 + w], 0.0)];
    case("turned disc, chamfered both sides, land 1 mm", 0.01, || turned(&shaft(0.001), Revolution::Full));
    case("the same disc, half", 0.01, || turned(&shaft(0.001), Revolution::Partial(PI)));
    case("the same disc, a quarter", 0.01, || turned(&shaft(0.001), Revolution::Partial(PI / 2.0)));
    let flange = vec![([0.0, 0.0], 0.0), ([0.03, 0.0], 0.0), ([0.03, 0.004], 0.0), ([0.01, 0.004], 0.0), ([0.01, 0.03], 0.0), ([0.0, 0.03], 0.0)];
    case("turned flange 4 mm thick", 0.012, || turned(&flange, Revolution::Full));
    case("the flange, a quarter", 0.012, || turned(&flange, Revolution::Partial(PI / 2.0)));
    let ringed = vec![([0.02, 0.0], 0.0), ([0.024, 0.0], 0.0), ([0.024, 0.03], 0.0), ([0.02, 0.03], 0.0)];
    case("a tube 4 mm thick", 0.012, || turned(&ringed, Revolution::Full));
    case("a tube 4 mm thick, 200 deg", 0.012, || turned(&ringed, Revolution::Partial(f64::to_radians(200.0))));
    case("a tube 4 mm thick, 180 deg", 0.012, || turned(&ringed, Revolution::Partial(PI)));
    case("a tube 4 mm thick, 181 deg", 0.012, || turned(&ringed, Revolution::Partial(f64::to_radians(181.0))));
    // Concave faces.
    let ell = [[0.0, 0.0], [0.06, 0.0], [0.06, 0.004], [0.006, 0.004], [0.006, 0.05], [0.0, 0.05]];
    case("angle bar, legs 4 and 6 mm", 0.012, || sharp(&ell, 0.08));
    let chan = [[0.0, 0.0], [0.06, 0.0], [0.06, 0.03], [0.055, 0.03], [0.055, 0.005], [0.005, 0.005], [0.005, 0.03], [0.0, 0.03]];
    case("channel 5 mm", 0.012, || sharp(&chan, 0.08));
    // A step: the riser runs out between a tread and a ledge.
    let step = [[0.0, 0.0], [0.06, 0.0], [0.06, 0.03], [0.03, 0.03], [0.029, 0.031], [0.0, 0.031]];
    case("a small sloped step", 0.012, || sharp(&step, 0.08));
    // A face with a hole beside the flat.
    case("a chamfered bar with a bore across it", 0.012, || {
        let bar = chamfer(&finished("c", block::<f64>(0.06, 0.012, 0.03, tol()), tol()), 0.010, |p, q| p.y.abs() + q.y.abs() + p.z.abs() + q.z.abs() < 1e-9);
        let half = vec![(Point2::new(0.01, 0.02), 1.0), (Point2::new(0.02, 0.02), 1.0)];
        let tool = sweep::test_support::extruded(SketchPlane::from_frame(RigidMotion::axes_zx(Point3::new(0.0, -0.01, 0.0))), vec![bulge_loop(half)], 0.05, tol());
        let topo::BooleanResult::Body(out) = topo::subtract(&bar, &finished("t", tool, tol()), tol()).unwrap() else { panic!() };
        out.body
    });
}

/// The ends of the flat past the limit by a few bands, each side.
#[test]
fn review_in_the_band() {
    let eps = tol().eps();
    let bar = |d: f64| {
        let s = [[1.0, 0.0], [6.0, 0.0], [6.0, d], [0.0, d], [0.0, 1.0]];
        sharp(&s, 3.0)
    };
    let gone = 0.2 / 2.0_f64.sqrt();
    let blk = finished("b", block::<f64>(0.06, 0.0055, 0.03, tol()), tol());
    let one = round(&blk, 0.004, |p, q| p.y.abs() + q.y.abs() + p.z.abs() + q.z.abs() < 1e-9);
    let two = round(&blk, 0.004, |p, q| p.z.abs() + q.z.abs() < 1e-9 && (p.y.abs() + q.y.abs() < 1e-9 || p.x.abs() + q.x.abs() < 1e-9));
    for (what, b, t) in [("planar", bar(1.2), gone), ("axial", one, 0.0015), ("general", two, 0.0015)] {
        for k in [-30.0, -8.0, -3.0, -1.5, -0.9, -0.3, 0.0, 0.3, 0.9, 1.5, 3.0, 8.0, 30.0] {
            let t = t + k * eps;
            let head = shelled(&b, t, &[]).map(|_| ());
            let main = as_mutant(20, || shelled(&b, t, &[]).map(|_| ()));
            println!("{what} limit {k:+} eps: head {} | main {} | {}",
                head.as_ref().map_or_else(name_of, |_| "builds".into()),
                main.as_ref().map_or_else(name_of, |_| "builds".into()),
                head.as_ref().map_or_else(|e| e.to_string(), |_| String::new()));
            assert_eq!(head.is_ok(), main.is_ok());
        }
    }
}

struct Tally {
    of: BTreeMap<String, usize>,
    flips: usize,
    asked: usize,
    built: usize,
    bodies: usize,
    no_thinner: usize,
}

impl Tally {
    fn new() -> Self {
        Self { of: BTreeMap::new(), flips: 0, asked: 0, built: 0, bodies: 0, no_thinner: 0 }
    }
    fn add(&mut self, key: String) {
        *self.of.entry(key).or_default() += 1;
    }
    fn ask(&mut self, what: &str, b: &AtRestBody<f64>, t: f64) -> Option<ShellError<f64>> {
        self.asked += 1;
        let head = quiet(|| shelled(b, t, &[]).map(|_| ()));
        let main = as_mutant(20, || quiet(|| shelled(b, t, &[]).map(|_| ())));
        let ok = |r: &Option<Result<(), ShellError<f64>>>| r.as_ref().map(|r| r.is_ok());
        if ok(&head) != ok(&main) {
            self.flips += 1;
            println!("FLIP {what} t={t}: head {:?} main {:?}", ok(&head), ok(&main));
        }
        let say = |r: &Option<Result<(), ShellError<f64>>>| match r {
            None => "PANIC".to_string(),
            Some(Ok(())) => "builds".into(),
            Some(Err(e)) => name_of(e),
        };
        let (h, m) = (say(&head), say(&main));
        if h == "builds" { self.built += 1 }
        self.add(format!("{h}  <-  {m}"));
        head.and_then(Result::err)
    }
    fn print(&self, what: &str) {
        println!("-- {what}: eps {:e}, {} bodies, {} walls asked, {} built, {} flips, {} named refusals with no thinner wall found",
            tol().eps(), self.bodies, self.asked, self.built, self.flips, self.no_thinner);
        for (k, n) in &self.of {
            println!("   {n:6}  {k}");
        }
    }
}

fn seed() -> u64 {
    std::env::var("REVIEW_SEED").ok().and_then(|s| s.parse().ok()).unwrap_or(10982)
}
fn count(n: usize) -> usize {
    std::env::var("REVIEW_COUNT").ok().and_then(|s| s.parse().ok()).unwrap_or(n)
}

/// Random sections, straight sides and arcs, swept straight up and very tall,
/// so only a side wall can run out: a named cap is a wrong pick.
#[test]
fn review_sweep_sections() {
    let mut g = Lcg(seed());
    let mut tally = Tally::new();
    let (mut caps, mut sides, mut none, mut other) = (0, 0, 0, 0);
    let mut cap_by = BTreeMap::<(usize, usize), usize>::new();
    let mut across_bad = 0;
    for i in 0..count(150) {
        let n = 3 + g.n(5);
        let mut th = g.r(0.0, 1.0);
        let gaps: Vec<f64> = (0..n).map(|_| g.r(0.15, 1.0)).collect();
        let sum: f64 = gaps.iter().sum();
        let vs: Vec<(P, f64)> = gaps.iter().map(|w| {
            th += 2.0 * PI * w / sum;
            let r = g.r(0.7, 1.0);
            let bulge = match g.n(4) { 0 => (w / sum * PI / 2.0).tan(), 1 => g.r(0.02, 0.3), 2 => -g.r(0.02, 0.1), _ => 0.0 };
            ([r * th.cos(), r * th.sin()], bulge)
        }).collect();
        let Some(b) = quiet(|| pr(&vs, 6.0)) else { continue };
        tally.bodies += 1;
        let what = format!("section #{i} {vs:?}");
        let Some((lo, hi)) = quiet(|| limit(&b, 0.99, 22)).flatten() else {
            tally.add("no limit found".into());
            continue;
        };
        let eps = tol().eps();
        for t in [lo - 3.0 * eps, lo, hi, hi + 0.5 * eps, hi + 3.0 * eps, 0.5 * lo, g.r(0.0, 1.0) * lo, 1.3 * hi] {
            tally.ask(&what, &b, t);
        }
        let t = hi * (1.0 + 1e-4) + 20.0 * eps;
        let Some(e) = tally.ask(&what, &b, t) else { continue };
        let ShellError::Face { face, error } = &e else { other += 1; continue };
        let ReplaceFaceError::MovedCornersPass { used_up, .. } = &**error else { other += 1; continue };
        let arcs = vs.iter().filter(|v| v.1 != 0.0).count();
        match used_up {
            None => {
                none += 1;
                println!("NONE {what}\n   t={t}: about [{}]", about(&b, &e));
            }
            Some(u) => {
                let r = ring(&b, *face);
                let flat = r.iter().all(|p| (p.z - r[0].z).abs() < 1e-9);
                if flat {
                    caps += 1;
                    *cap_by.entry((n, arcs)).or_default() += 1;
                    println!("CAP {what}\n   t={t}: named {} across [{}]", u.across, about(&b, &e));
                } else {
                    sides += 1;
                    let own = (r[0] - r[1]).norm().min((r[1] - r[2]).norm());
                    if (own - u.across).abs() > 1e-9 { across_bad += 1 }
                }
                if !(shelled(&b, 0.5 * lo, &[]).is_ok()) { tally.no_thinner += 1 }
            }
        }
    }
    tally.print("sections");
    println!("   just past the limit: a side wall named {sides}, a cap named {caps} (sides, arcs: {cap_by:?}), none {none}, another refusal {other}; width not the wall's own {across_bad}");
    assert_eq!(tally.flips, 0);
}

/// Boxes with random edges rounded or chamfered, some drafted first.
#[test]
fn review_sweep_blocks() {
    let mut g = Lcg(seed() ^ 77);
    let mut tally = Tally::new();
    for i in 0..count(60) {
        let dims = [g.r(1.0, 3.0), g.r(0.3, 1.2), g.r(0.5, 2.0)];
        let least = dims.iter().cloned().fold(f64::MAX, f64::min);
        let r = g.r(0.2, 0.85) * least;
        let (mask, how, lean) = (g.n(4096), g.n(3), g.n(4) == 0);
        let want = 1 + g.n(3);
        let angle = f64::to_radians(g.r(-6.0, 6.0));
        let plan_skew = if g.n(3) == 0 { g.r(-0.1, 0.1) } else { 0.0 };
        let what = format!("block #{i} {dims:?} r={r} how={how} lean={lean} {angle} skew {plan_skew} mask {mask:b}/{want}");
        let made = quiet(|| {
            let [w, d, h] = dims;
            let mut b = sharp(&[[0.0, 0.0], [w, 0.0], [w, d + plan_skew], [0.0, d]], h);
            if lean { b = drafted(&b, 0.0, angle) }
            let all: Vec<EdgeKey> = b.edges().map(|(k, _)| k).collect();
            let mut picked: Vec<EdgeKey> = all.iter().enumerate().filter(|(j, _)| mask >> j & 1 == 1).map(|(_, e)| *e).collect();
            picked.truncate(want);
            if picked.is_empty() { return b }
            match how {
                0 => finished("x", Body::clone(&chamfer_edges(&b, &picked, r, tol()).expect("c").body), tol()),
                _ => finished("x", Body::clone(&fillet_edges(&b, &picked, r, tol()).expect("f").body), tol()),
            }
        });
        let Some(b) = made else { tally.add("not built".into()); continue };
        tally.bodies += 1;
        let Some((lo, hi)) = quiet(|| limit(&b, 0.6 * least, 14)).flatten() else {
            tally.add("no limit found".into());
            tally.ask(&what, &b, 0.05 * least);
            continue;
        };
        let eps = tol().eps();
        for t in [lo, hi, 0.5 * lo, hi * 1.02 + 20.0 * eps, 1.4 * hi, 2.5 * hi] {
            let e = tally.ask(&what, &b, t);
            if t > lo && t < 1.03 * hi + 20.0 * eps
                && let Some(e) = e
            {
                println!("{what}\n   t={t}: {} about [{}] :: {e}", name_of(&e), about(&b, &e));
                if matches!(&e, ShellError::Face { error, .. } if matches!(**error, ReplaceFaceError::MovedCornersPass { .. })) && !shelled(&b, 0.5 * lo, &[]).is_ok() {
                    tally.no_thinner += 1;
                }
            }
        }
    }
    tally.print("blocks");
    assert_eq!(tally.flips, 0);
}

/// Turned sections, whole and part: cones, seams, wedge caps.
#[test]
fn review_sweep_turned() {
    let mut g = Lcg(seed() ^ 555);
    let mut tally = Tally::new();
    for i in 0..count(60) {
        let bored = g.n(3) == 0;
        let x0 = if bored { g.r(0.5, 1.5) } else { 0.0 };
        let mut z = 0.0;
        let k = 2 + g.n(3);
        let mut vs = vec![([x0, 0.0], 0.0)];
        for j in 0..k {
            let x = x0 + g.r(0.4, 1.5);
            vs.push(([x, z], 0.0));
            if j + 1 < k { z += g.r(0.1, 1.0) }
        }
        vs.push(([x0, z], 0.0));
        let rev = match g.n(3) { 0 => Revolution::Full, _ => Revolution::Partial(g.r(0.6, 5.5)) };
        let what = format!("turned #{i} {vs:?} {rev:?}");
        let Some(b) = quiet(|| turned(&vs, rev)) else { tally.add("not built".into()); continue };
        tally.bodies += 1;
        let Some((lo, hi)) = quiet(|| limit(&b, 0.8, 14)).flatten() else {
            tally.add("no limit found".into());
            tally.ask(&what, &b, 0.05);
            continue;
        };
        for t in [lo, hi, 0.5 * lo, hi * 1.02 + 20.0 * tol().eps(), 1.4 * hi] {
            let e = tally.ask(&what, &b, t);
            if t > lo && t < 1.03 * hi && let Some(e) = e {
                println!("{what}\n   t={t}: {} about [{}] :: {e}", name_of(&e), about(&b, &e));
            }
        }
    }
    tally.print("turned");
    assert_eq!(tally.flips, 0);
}

/// Spline walls: a box under a spline cap, and lofts.
#[test]
fn review_splines() {
    let mut tally = Tally::new();
    for bump in [0.0, 0.01] {
        let Some(b) = quiet(|| finished("bumped", crate::common::approx::box_with_bumped_cap(bump).0, tol())) else { println!("no bumped box {bump}"); continue };
        tally.bodies += 1;
        for t in [0.1, 0.4, 0.49, 0.51, 0.6, 0.9, 1.1] {
            if let Some(e) = tally.ask("bumped", &b, t) { println!("bump {bump} t={t}: {} about [{}] :: {e}", name_of(&e), about(&b, &e)) }
        }
    }
    if let Some(b) = quiet(|| finished("loft", sweep::test_support::loft_prism(tol()), tol())) {
        tally.bodies += 1;
        for t in [0.01, 0.05, 0.1, 0.2, 0.3, 0.45] {
            if let Some(e) = tally.ask("loft", &b, t) { println!("loft t={t}: {} about [{}] :: {e}", name_of(&e), about(&b, &e)) }
        }
    }
    tally.print("splines");
    assert_eq!(tally.flips, 0);
}

/// A thin wall's volume against the section's own offset, worked out here.
#[test]
fn review_volumes_near_the_limit() {
    let mut g = Lcg(seed() ^ 9);
    let (mut n, mut worst) = (0, 0.0_f64);
    for _ in 0..count(25) {
        // A box with one corner cut: every face flat.
        let (w, d, c, h) = (g.r(2.0, 6.0), g.r(1.1, 2.0), g.r(0.3, 1.0), g.r(5.0, 8.0));
        let b = sharp(&[[c, 0.0], [w, 0.0], [w, d], [0.0, d], [0.0, c]], h);
        // The flat at x = 0 loses t at the wall and t(√2 − 1) at the cut.
        // The cut itself, c√2 long, loses t·tan 22.5° at each end.
        let stop = ((d - c) / 2.0_f64.sqrt()).min(0.5 * d).min(c * 2.0_f64.sqrt() / (2.0 * (2.0_f64.sqrt() - 1.0)));
        for s in [0.3, 0.9, 0.999999] {
            let t = s * stop;
            let Ok(got) = shelled(&b, t, &[]) else { panic!("w {w} d {d} c {c} t {t} refuses") };
            let area = |w: f64, d: f64, c: f64| w * d - 0.5 * c * c;
            let cut = c - t * (2.0 - 2.0_f64.sqrt());
            let want = area(w, d, c) * h - area(w - 2.0 * t, d - 2.0 * t, cut) * (h - 2.0 * t);
            let v = topo::mass_properties(&got, tol(), topo::test_support::pinned_resolution(tol())).unwrap().enclosure;
            worst = worst.max((v.volume - want).abs() - v.volume_pad);
            n += 1;
        }
    }
    println!("volumes: {n} walls, worst excess past the pad {worst:e}");
    assert!(worst < 1e-12);
}

fn named(b: &AtRestBody<f64>, t: f64) -> Option<(FaceKey, f64)> {
    let Err(ShellError::Face { face, error }) = shelled(b, t, &[]) else { return None };
    match *error {
        ReplaceFaceError::MovedCornersPass { used_up: Some(u), .. } => Some((face, u.across)),
        _ => None,
    }
}

/// Which face is named, and which is where the other side is asked first.
fn both_ways(what: &str, hi: f64, make: impl Fn() -> AtRestBody<f64>) {
    let Some(b) = quiet(make) else {
        println!("== {what}: NOT BUILT");
        return;
    };
    let Some((lo, hi)) = quiet(|| limit(&b, hi, 24)).flatten() else {
        println!("== {what}: no limit");
        return;
    };
    let t = hi * 1.001;
    let (one, two) = (named(&b, t), as_mutant(11, || named(&b, t)));
    println!("== {what}: builds to {lo}; at {t}: {}", shelled(&b, t, &[]).map(|_| ()).map_or_else(|e| format!("[{}] {e}", about(&b, &e)), |_| "builds".into()));
    if let (Some(one), Some(two)) = (one, two) && one.0 != two.0 {
        let say = |f| about(&b, &ShellError::Face { face: f, error: Box::new(ReplaceFaceError::EmptyGroup) });
        println!("   BOTH FACES TURN: head names [{}], the other is [{}]", say(one.0), say(two.0));
    }
}

fn minus(a: &AtRestBody<f64>, b: &AtRestBody<f64>) -> AtRestBody<f64> {
    let topo::BooleanResult::Body(out) = topo::subtract(a, b, tol()).unwrap() else { panic!("no solid") };
    out.body
}
fn meet(a: &AtRestBody<f64>, b: &AtRestBody<f64>) -> AtRestBody<f64> {
    let topo::BooleanResult::Body(out) = topo::intersect(a, b, tol()).unwrap() else { panic!("no solid") };
    out.body
}

#[test]
fn review_picks_and_tangent_edges() {
    // Three bottom edges rounded: the flat's two short ends are both tangent to a round.
    for d in [0.0045, 0.0055, 0.0065] {
        case(&format!("60 by {} by 30 mm, front, left and right bottom edges rounded at 4 mm", d * 1e3), 0.01, || {
            round(&finished("b", block::<f64>(0.06, d, 0.03, tol()), tol()), 0.004, |p, q| {
                p.z.abs() + q.z.abs() < 1e-9 && !((p.y - d).abs() < 1e-9 && (q.y - d).abs() < 1e-9)
            })
        });
    }
    // A corner cut off in plan, and the bottom rounded all the way round.
    case("a block with a cut corner, all its bottom edges rounded", 0.01, || {
        round(&sharp(&[[0.0, 0.0], [0.057, 0.0], [0.06, 0.003], [0.06, 0.04], [0.0, 0.04]], 0.03), 0.004, |p, q| p.z.abs() + q.z.abs() < 1e-9)
    });
    // One side a little wider than the other.
    for skew in [1e-6, 1e-5, 1e-4, 5e-4] {
        case(&format!("a flat 1.5 mm wide at one end and {} mm wider at the other", skew * 1e3), 0.01, || {
            round(&sharp(&[[0.0, 0.0], [0.06, 0.0], [0.06, 0.0055 + skew], [0.0, 0.0055]], 0.03), 0.004, |p, q| p.y.abs() + q.y.abs() + p.z.abs() + q.z.abs() < 1e-9)
        });
    }
    // One corner section, made by several doors.
    let c = f64::to_radians(40.0);
    let (cx, cy) = (0.01 * c.cos(), 0.01 * c.sin());
    let cutters = |z0: f64, h: f64| {
        let over = finished("over", sweep::test_support::prism_at(vec![(Point2::new(-0.03, 0.008), 0.0), (Point2::new(0.03, 0.008), 0.0), (Point2::new(0.03, 0.03), 0.0), (Point2::new(-0.03, 0.03), 0.0)], z0, h, tol()), tol());
        let (dx, dy) = (0.004 - cx, 0.008 - cy);
        let k = 4.0;
        let p0 = [cx - k * dx, cy - k * dy];
        let p1 = [cx + k * dx, cy + k * dy];
        let n = [-dy, dx].map(|v| -v * 8.0);
        let slab = vec![p0, [p0[0] + n[0], p0[1] + n[1]], [p1[0] + n[0], p1[1] + n[1]], p1];
        let area: f64 = (0..4).map(|i| { let (a, b) = (slab[i], slab[(i + 1) % 4]); a[0] * b[1] - a[1] * b[0] }).sum();
        let slab: Vec<P> = if area > 0.0 { slab } else { slab.into_iter().rev().collect() };
        let slant = finished("slant", sweep::test_support::prism_at(slab.iter().map(|&[x, y]| (Point2::new(x, y), 0.0)).collect(), z0, h, tol()), tol());
        (over, slant)
    };
    let rod = || pr(&[([-0.01, 0.0], 1.0), ([0.01, 0.0], 1.0)], 0.05);
    both_ways("shaft cut by two milling passes", 0.0095, || {
        let (o, s) = cutters(-0.01, 0.07);
        minus(&minus(&rod(), &o), &s)
    });
    both_ways("the same, the chamfer first", 0.0095, || {
        let (o, s) = cutters(-0.01, 0.07);
        minus(&minus(&rod(), &s), &o)
    });
    both_ways("the shaft's extrusion", 0.0095, || d_shaft_chamfered(0.004, 40.0));
    for turn in [0.4, 1.0, 2.0] {
        both_ways(&format!("a D-section with a cut corner swept round an axis by {turn}"), 0.0095, || {
            let a = [-0.006, 0.008];
            let big = 2.0 * PI + c - f64::atan2(a[1], a[0]);
            turned(&[([cx + 0.06, cy], 0.0), ([0.064, 0.008], 0.0), ([0.054, 0.008], (big / 4.0).tan())], Revolution::Partial(turn))
        });
        both_ways(&format!("a half-round section with a small third side swept by {turn}"), 0.0095, || {
            // A half disc on the axis side with its corner cut.
            turned(&[([0.05, 0.0], 0.0), ([0.069, 0.0], 0.0), ([0.0699, 0.002], 0.75)], Revolution::Partial(turn))
        });
    }
    both_ways("a shaft trimmed by one intersection", 0.0095, || {
        let (o, s) = cutters(-0.01, 0.07);
        minus(&minus(&finished("r", block::<f64>(0.001, 0.001, 0.001, tol()), tol()), &o), &s)
    });
    // The D-shaft with the end rounded or tilted, at the general door.
    both_ways("the shaft met by a leaning slab", 0.0095, || {
        let lean = finished("lean", prism_on(SketchPlane::from_frame(RigidMotion::axes_yz(Point3::new(-0.03, 0.0, 0.0))),
            vec![(Point2::new(-0.03, 0.01), 0.0), (Point2::new(0.03, 0.013), 0.0), (Point2::new(0.03, 0.04), 0.0), (Point2::new(-0.03, 0.04), 0.0)], 0.06, tol()), tol());
        meet(&d_shaft_chamfered(0.004, 40.0), &lean)
    });
    let _ = meet;
}

/// How often both faces beside the edge turn, over random three- to
/// five-sided sections with a long arc, so that the order they are stored in picks.
#[test]
fn review_sweep_both_faces_turn() {
    let mut g = Lcg(seed() ^ 31);
    let (mut asked, mut both, mut cap) = (0, 0, 0);
    for i in 0..count(40) {
        let n = 2 + g.n(3);
        // `n` straight sides over a part of the circle, and one arc for the rest.
        let part = g.r(0.6, 2.6);
        let mut cuts: Vec<f64> = (0..n - 1).map(|_| g.r(0.1, 0.9)).collect();
        cuts.sort_by(f64::total_cmp);
        let mut vs = vec![([1.0, 0.0], 0.0)];
        for u in cuts {
            let r = g.r(0.85, 0.99);
            vs.push(([r * (u * part).cos(), r * (u * part).sin()], 0.0));
        }
        vs.push(([part.cos(), part.sin()], ((2.0 * PI - part) / 4.0).tan()));
        let door = g.n(2);
        let Some(b) = quiet(|| match door {
            0 => pr(&vs, 6.0),
            _ => turned(&vs.iter().map(|&([x, y], b)| ([x + 5.0, y], b)).collect::<Vec<_>>(), Revolution::Partial(1.5)),
        }) else { continue };
        let Some((_, hi)) = quiet(|| limit(&b, 0.98, 18)).flatten() else { continue };
        let t = hi * 1.0005;
        let Some(one) = named(&b, t) else { continue };
        let Some(two) = as_mutant(11, || named(&b, t)) else { continue };
        asked += 1;
        if one.0 != two.0 {
            both += 1;
            let corners = ring(&b, one.0).len();
            let other = ring(&b, two.0).len();
            let is_cap = |f: FaceKey| {
                let r = ring(&b, f);
                if door == 0 { r.iter().all(|p| (p.z - r[0].z).abs() < 1e-9) } else { matches!(b.face_surface(f), Ok(geom::Surface::Plane { frame, .. }) if frame.axis().y.abs() < 1e-6) }
            };
            if is_cap(one.0) {
                cap += 1;
                println!("WRONG #{i} door {door} {vs:?} t={t}: names the end face ({corners} corners), across {}; the other has {other}", one.1);
            }
        }
    }
    println!("both faces turn in {both} of {asked} named; the head names the end face, which has not run out, in {cap}");
}

/// The public one-chart door, whose neighbours stand still.
#[test]
fn review_one_face_offset() {
    let b = drafted(&finished("c", block::<f64>(0.04, 0.06, 0.04, tol()), tol()), 0.0, f64::to_radians(20.0));
    let top = b.faces().map(|(f, _)| f).find(|&f| ring(&b, f).iter().all(|p| (p.z - 0.04).abs() < 1e-9)).unwrap();
    for d in [0.001, 0.01, 0.02, 0.03] {
        let mut body: Body<f64> = Body::clone(&b);
        let got = topo::replace_face_offset(&mut body, top, d, tol(), geom_core::WorkAllowance::ONE);
        println!("top out by {d}: {}", got.map(|_| ()).map_or_else(|e| e.to_string(), |_| "builds".into()));
    }
}

/// The section whose cut corner runs out, turned: every wall asked, with the
/// thin solid's volume to hold to an integral worked out elsewhere (`turned.py`).
#[test]
fn review_turned_d_section() {
    let c = f64::to_radians(40.0);
    let a = [-0.006, 0.008];
    let big = 2.0 * PI + c - f64::atan2(a[1], a[0]);
    let vs = [([0.01 * c.cos() + 0.06, 0.01 * c.sin()], 0.0), ([0.064, 0.008], 0.0), ([0.054, 0.008], (big / 4.0).tan())];
    let b = turned(&vs, Revolution::Partial(1.0));
    let whole = topo::mass_properties(&b, tol(), topo::test_support::pinned_resolution(tol())).unwrap().enclosure.volume;
    println!("whole {whole}");
    for i in 0..14 {
        let t = 0.0070 + 0.00015 * i as f64;
        match shelled(&b, t, &[]) {
            Ok(s) => {
                let v = topo::mass_properties(&s, tol(), topo::test_support::pinned_resolution(tol())).unwrap().enclosure;
                println!("t={t:.5}: builds, cavity {:e} pad {:e}", whole - v.volume, v.volume_pad);
            }
            Err(e) => println!("t={t:.5}: {} {}", name_of(&e), e.to_string().chars().take(200).collect::<String>()),
        }
    }
}

/// Two edges the head reads no run of, with the read added (30, 31).
#[test]
fn review_unread_runs() {
    for (d, t) in [(0.0045, 0.0006), (0.0055, 0.0015), (0.0055, 0.0018), (0.0065, 0.003)] {
        let b = round(&finished("b", block::<f64>(0.06, d, 0.03, tol()), tol()), 0.004, |p, q| {
            p.z.abs() + q.z.abs() < 1e-9 && !((p.y - d).abs() < 1e-9 && (q.y - d).abs() < 1e-9)
        });
        for m in [0, 30] {
            let e = as_mutant(m, || shelled(&b, t, &[]).map(|_| ()));
            println!("three rounds, {d} deep, t={t}, probe {m}: {}", e.map_or_else(|e| format!("{} about [{}] {e}", name_of(&e), about(&b, &e)), |_| "builds".into()));
        }
    }
    let c = f64::to_radians(40.0);
    let big = 2.0 * PI + c - f64::atan2(0.008, -0.006);
    let vs = [([0.01 * c.cos() + 0.06, 0.01 * c.sin()], 0.0), ([0.064, 0.008], 0.0), ([0.054, 0.008], (big / 4.0).tan())];
    let b = turned(&vs, Revolution::Partial(1.0));
    for t in [0.0070, 0.0074, 0.0076, 0.0080, 0.0085] {
        for m in [0, 20, 31] {
            let e = as_mutant(m, || shelled(&b, t, &[]));
            println!("turned D, t={t}, probe {m}: {}", match e {
                Err(e) => format!("{} about [{}] {e}", name_of(&e), about(&b, &e)),
                Ok(s) => {
                    let mut lines = String::from("builds; cavity corners");
                    for (_, p) in s.vertex_points() {
                        let r = f64::hypot(p.x, p.z);
                        if !b.vertex_points().any(|(_, q)| (q - p).norm() < 1e-9) { lines += &format!(" ({:.6}, {:.6})", r, p.y) }
                    }
                    lines += &format!("; geometric {:?}", topo::validate_geometric(&s, tol()).map_err(|e| e.len()));
                    let none = topo::ContactRecords::default();
                    lines += &format!("; pseudomanifold {:?}", topo::validate_pseudomanifold(&s, &none, tol()).map_err(|e| e.first().map(|e| e.to_string())));
                    lines
                }
            });
        }
    }
}
