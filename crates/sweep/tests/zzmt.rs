//! REVIEW PROBE for PR 10437 (not a suite file).
#![allow(clippy::all, clippy::pedantic, clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::print_stdout, missing_docs, unused)]

use core::f64::consts::{FRAC_PI_2, PI, TAU};
use std::panic::{AssertUnwindSafe, catch_unwind};

use geom::Surface;
use geom::cover::Site;
use geom_core::{Band, Point2, Point3, Real, RigidMotion, Tol, UnitVec3, Vec3};
use sweep::Revolution;
use topo::{Body, FaceContainment, FaceKey, FinishedBody as _, LoopBoundary};

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

fn env<T: std::str::FromStr>(k: &str, d: T) -> T {
    std::env::var(k).ok().and_then(|s| s.parse().ok()).unwrap_or(d)
}

fn spun(axis: Vec3<f64>, angle: f64) -> RigidMotion<f64> {
    let axis = UnitVec3::new(axis, "zzmt", band()).unwrap();
    RigidMotion::rotation(axis, angle).unwrap()
}

fn revolved(profile: Vec<((f64, f64), f64)>, turn: Option<f64>) -> Body<f64> {
    let verts = profile.iter().map(|&((x, y), b)| (Point2::new(x, y), b)).collect();
    let turn = turn.map_or(Revolution::Full, Revolution::Partial);
    sweep::test_support::try_revolved_about_y_at(verts, turn, Tol::witness()).unwrap()
}

#[derive(Clone, Copy, Debug)]
enum Op {
    Intersect,
    Subtract,
    Union,
}

static OP_NANOS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

fn boolean(op: Op, a: Body<f64>, b: Body<f64>) -> Result<Body<f64>, String> {
    let tol = Tol::witness();
    let started = std::time::Instant::now();
    let out = boolean_in(op, a, b);
    OP_NANOS.fetch_add(started.elapsed().as_nanos() as u64, std::sync::atomic::Ordering::Relaxed);
    out
}

fn boolean_in(op: Op, a: Body<f64>, b: Body<f64>) -> Result<Body<f64>, String> {
    let tol = Tol::witness();
    let r = catch_unwind(AssertUnwindSafe(|| {
        let (a, b) = (
            sweep::test_support::finished("a", a, tol),
            sweep::test_support::finished("b", b, tol),
        );
        let out = match op {
            Op::Intersect => topo::intersect(&a, &b, tol),
            Op::Subtract => topo::subtract(&a, &b, tol),
            Op::Union => topo::union(&a, &b, tol),
        };
        match out {
            Ok(o) => match o.body() {
                Some(b) => Ok(b.body.clone().into_body()),
                None => Err("no body".to_string()),
            },
            Err(e) => Err(format!("{e:?}").chars().take(80).collect()),
        }
    }));
    match r {
        Ok(x) => x,
        Err(_) => Err("PANIC".to_string()),
    }
}

fn curved(body: &Body<f64>) -> Vec<FaceKey> {
    body.faces()
        .map(|(k, _)| k)
        .filter(|&k| {
            matches!(
                body.face_surface(k),
                Ok(Surface::Sphere { .. } | Surface::Spindle { .. } | Surface::Torus { .. })
            )
        })
        .collect()
}

fn face_edges(body: &Body<f64>, face: FaceKey) -> Vec<topo::EdgeKey> {
    let mut edges = Vec::new();
    for (lk, _, _) in body.face(face).unwrap().loops() {
        let LoopBoundary::Cycle { first } = body.get_loop(lk).unwrap().boundary else {
            continue;
        };
        for he in body.loop_cycle(first).unwrap() {
            edges.push(body.get_half_edge(he).unwrap().edge);
        }
    }
    edges
}

fn directions() -> Vec<Vec3<f64>> {
    let mut out = Vec::new();
    for i in -1..=1 {
        for j in -1..=1 {
            for k in -1..=1 {
                let d = Vec3::new(f64::from(i), f64::from(j), f64::from(k));
                if d.norm() > 0.0 {
                    out.push(d * (1.0 / d.norm()));
                }
            }
        }
    }
    out
}

fn draw(surface: &Surface<f64>, rng: &mut test_utils::fuzz::Rng) -> Point3<f64> {
    let end = match surface {
        Surface::Sphere { .. } => FRAC_PI_2,
        Surface::Spindle { sheet, .. } => geom::sheet_apex(sheet.major_radius(), sheet.minor_radius()).v,
        Surface::Torus { .. } => PI,
        other => panic!("{:?}", other.kind()),
    };
    let v = match rng.below(8) {
        0 => end - rng.log_uniform(1e-10, 1e-1),
        1 => rng.log_uniform(1e-10, 1e-1) - end,
        _ => rng.range(-end, end),
    };
    surface.eval(rng.range(0.0, TAU), v)
}

/// (points, how many are interior draws)
fn samples(body: &Body<f64>, face: FaceKey, n: usize, rng: &mut test_utils::fuzz::Rng) -> (Vec<Point3<f64>>, usize) {
    let surface = body.face_surface(face).unwrap().clone();
    let per = 96;
    let mut pts: Vec<Point3<f64>> = face_edges(body, face)
        .into_iter()
        .filter_map(|e| body.get_curve_geom(body.get_edge(e)?.curve)?.certified())
        .flat_map(|c| {
            let (t0, t1) = c.params();
            (0..=per).map(move |i| c.carrier().eval(t0 + (t1 - t0) * f64::from(i) / f64::from(per)))
        })
        .collect();
    let mut inner = 0;
    for _ in 0..n {
        let p = draw(&surface, rng);
        let r = catch_unwind(AssertUnwindSafe(|| topo::curved_face_containment(body, face, p, band())));
        if matches!(r, Ok(Ok(Some(at))) if at != FaceContainment::Out) {
            pts.push(p);
            inner += 1;
        }
    }
    (pts, inner)
}

struct Tally {
    bodies: usize,
    refused: usize,
    faces: usize,
    narrowed: usize,
    fails: Vec<String>,
    slowest: (f64, String),
    kinds: std::collections::BTreeMap<String, usize>,
    total_window_time: f64,
}

fn check(name: &str, body: &Body<f64>, rng: &mut test_utils::fuzz::Rng, tally: &mut Tally, verbose: bool) {
    tally.bodies += 1;
    if env("ZZ_COST", false) {
        return;
    }
    for face in curved(body) {
        tally.faces += 1;
        let what = format!("{name} {face:?}");
        let (bad, info, dt) = topo::cover::review_probe(body, face);
        tally.total_window_time += dt;
        if dt > tally.slowest.0 {
            tally.slowest = (dt, what.clone());
        }
        for line in &info {
            for k in ["general", "fitted", "projected-pole", "projected-net", "projected ", "harmonic", "isoline", "isoarc", "spiric", "focal"] {
                if line.contains(&format!(": {k}")) || (k == "projected " && line.contains(": projected span")) {
                    *tally.kinds.entry(k.to_string()).or_default() += 1;
                }
            }
        }
        for l in &info {
            if l.contains("OLDNEW") {
                println!("{l}");
            }
        }
        if verbose {
            println!("== {what} window time {dt:e}");
            for l in &info {
                println!("   {l}");
            }
        }
        for b in bad {
            tally.fails.push(format!("PROBE {what}: {b}"));
        }
        let cover = match topo::face_cover(body, face, band()) {
            Ok(c) => c,
            Err(e) => {
                tally.fails.push(format!("{what}: no cover {e:?}"));
                continue;
            }
        };
        let whole = body.face_surface(face).unwrap().cover().unwrap();
        let narrow = directions().into_iter().map(|d| whole.support(d) - cover.support(d)).fold(0.0, f64::max);
        let (_, radius) = whole.ball();
        if narrow > 1e-6 * radius {
            tally.narrowed += 1;
        }
        let (points, inner) = samples(body, face, 150, rng);
        if verbose {
            println!("   narrowed {narrow:e}; {} points, {inner} inner", points.len());
        }
        let off = |cover: &geom::cover::Cover<f64>, p: Point3<f64>| cover.distance_range(&Site::Point(p)).0;
        let round = 1e-12 * radius.max(1.0) + points.iter().map(|&p| off(&whole, p)).fold(0.0, f64::max);
        if round > 1e-12 * radius.max(1.0) + band().zero() * 4.0 {
            tally.fails.push(format!("{what}: samples {round:e} off the carrier"));
        }
        let mut worst = 0.0_f64;
        for &p in &points {
            worst = worst.max(off(&cover, p) - round);
        }
        for d in directions() {
            let s = cover.support(d);
            for &p in &points {
                worst = worst.max((p - Point3::origin()).dot(d) - s - round);
            }
        }
        if worst > 0.0 {
            tally.fails.push(format!("MISS {what}: a face point stands {worst:e} outside its cover (radius {radius}, narrowed {narrow:e})"));
            if !verbose {
                for l in &info {
                    println!("   MISSINFO {l}");
                }
            }
        }
    }
}

fn pose(body: &Body<f64>, rng: &mut test_utils::fuzz::Rng) -> Body<f64> {
    let axis = Vec3::new(rng.range(-1.0, 1.0), rng.range(-1.0, 1.0), rng.range(-1.0, 1.0) + 1e-3);
    let m = RigidMotion::translation(Vec3::new(rng.range(-5.0, 5.0), rng.range(-5.0, 5.0), rng.range(-5.0, 5.0)))
        .unwrap()
        .compose(spun(axis, rng.range(0.0, TAU)))
        .unwrap();
    topo::transform_rigid(body, &m).unwrap()
}

fn report(label: &str, t: &Tally) {
    use std::sync::atomic::Ordering::Relaxed;
    println!(
        "[zzmt] {label}: booleans took {:.3}s; window reads {} ({} some) took {:.3}s in all",
        OP_NANOS.load(Relaxed) as f64 * 1e-9,
        topo::cover::ZZ_CALLS.load(Relaxed),
        topo::cover::ZZ_SOME.load(Relaxed),
        topo::cover::ZZ_NANOS.load(Relaxed) as f64 * 1e-9
    );
    println!(
        "[zzmt] {label}: bodies {} refused {} faces {} narrowed {} fails {} slowest {:e}s ({}) total window {:e}s kinds {:?}",
        t.bodies, t.refused, t.faces, t.narrowed, t.fails.len(), t.slowest.0, t.slowest.1, t.total_window_time, t.kinds
    );
    for f in &t.fails {
        println!("[zzmt] FAIL {f}");
    }
}

fn tally() -> Tally {
    Tally { bodies: 0, refused: 0, faces: 0, narrowed: 0, fails: vec![], slowest: (0.0, String::new()), kinds: Default::default(), total_window_time: 0.0 }
}

/// A plane-cut ball: random tilts/turns/offsets, 1..=3 cuts.
#[test]
fn planes() {
    let n: usize = env("ZZ_N", 60);
    let verbose: bool = env("ZZ_V", false);
    let mut rng = test_utils::fuzz::start("zzmt_planes");
    let mut t = tally();
    let tol = Tol::witness();
    for case in 0..n {
        let r = if rng.below(3) == 0 { rng.log_uniform(1e-2, 1e2) } else { 1.0 };
        let cuts = 1 + [0, 0, 0, 1, 1, 2][rng.below(6)];
        let mut body = sweep::test_support::ball_poled_y::<f64>(r, Vec3::zero(), tol);
        let mut name = format!("case {case} r {r}");
        let mut ok = true;
        for _ in 0..cuts {
            let special = rng.below(10);
            let tilt = match special {
                0 => FRAC_PI_2,
                1 => 0.0,
                2 => PI,
                3 => rng.log_uniform(1e-6, 1e-1),
                _ => rng.range(0.0, PI),
            };
            let turn = match rng.below(8) {
                0 => -FRAC_PI_2,
                1 => FRAC_PI_2,
                2 => 0.0,
                _ => rng.range(-PI, PI),
            };
            let off = match rng.below(10) {
                // beside a pole: the circle passes delta from the pole
                0 | 1 => tilt.cos() + rng.log_uniform(1e-7, 1e-2) * if rng.below(2) == 0 { 1.0 } else { -1.0 },
                2 => 0.0,
                3 => 1.0 - rng.log_uniform(1e-6, 1e-1),
                4 => -1.0 + rng.log_uniform(1e-6, 1e-1),
                _ => rng.range(-0.95, 0.95),
            };
            let keep = rng.below(2) == 0;
            name.push_str(&format!(" | tilt {tilt} turn {turn} off {off} keep {keep}"));
            let block = sweep::test_support::brick::<f64>((-3.0 * r, 3.0 * r), (off * r, 3.0 * r), (-3.0 * r, 3.0 * r), tol);
            let at = spun(Vec3::unit_y(), turn).compose(spun(Vec3::unit_x(), tilt)).unwrap();
            let block = topo::transform_rigid(&block, &at).unwrap();
            match boolean(if keep { Op::Intersect } else { Op::Subtract }, body.clone(), block) {
                Ok(b) => body = b,
                Err(e) => {
                    t.refused += 1;
                    if verbose { println!("refused {name}: {e}"); }
                    ok = false;
                    break;
                }
            }
        }
        if !ok {
            continue;
        }
        let posed = if rng.below(2) == 0 { pose(&body, &mut rng) } else { body };
        check(&name, &posed, &mut rng, &mut t, verbose);
    }
    report("planes", &t);
    assert!(t.fails.is_empty());
}

/// Balls cut by balls (tilted circles from sphere-sphere sections).
#[test]
fn balls() {
    let n: usize = env("ZZ_N", 60);
    let verbose: bool = env("ZZ_V", false);
    let mut rng = test_utils::fuzz::start("zzmt_balls");
    let mut t = tally();
    let tol = Tol::witness();
    for case in 0..n {
        let mut body = sweep::test_support::ball_poled_y::<f64>(1.0, Vec3::zero(), tol);
        let mut name = format!("case {case}");
        let cuts = 1 + rng.below(2);
        let mut ok = true;
        for _ in 0..cuts {
            let r = rng.log_uniform(0.05, 3.0);
            let dir = Vec3::new(rng.range(-1.0, 1.0), rng.range(-1.0, 1.0), rng.range(-1.0, 1.0));
            let dir = if rng.below(6) == 0 { Vec3::new(rng.log_uniform(1e-6, 1e-2), 1.0, 0.0) } else { dir };
            let dir = dir * (1.0 / dir.norm());
            let d = rng.range((1.0 - r).abs() + 0.02, 1.0 + r - 0.02);
            let c = dir * d;
            let op = [Op::Intersect, Op::Subtract, Op::Union][rng.below(3)];
            name.push_str(&format!(" | {op:?} ball r {r} at {c:?}"));
            let other = if rng.below(2) == 0 {
                sweep::test_support::ball_poled_y::<f64>(r, c, tol)
            } else {
                sweep::test_support::ball_poled_z(r, c, tol)
            };
            match boolean(op, body.clone(), other) {
                Ok(b) => body = b,
                Err(e) => {
                    t.refused += 1;
                    if verbose { println!("refused {name}: {e}"); }
                    ok = false;
                    break;
                }
            }
        }
        if !ok {
            continue;
        }
        let posed = if rng.below(2) == 0 { pose(&body, &mut rng) } else { body };
        check(&name, &posed, &mut rng, &mut t, verbose);
    }
    report("balls", &t);
    assert!(t.fails.is_empty());
}

/// Tori (ring), lemons and apples cut by bricks parallel to the axis or tilted.
#[test]
fn rings() {
    let n: usize = env("ZZ_N", 60);
    let verbose: bool = env("ZZ_V", false);
    let mut rng = test_utils::fuzz::start("zzmt_rings");
    let mut t = tally();
    let started = std::time::Instant::now();
    let tol = Tol::witness();
    for case in 0..n {
        let which = rng.below(6);
        let (mut body, reach) = match which {
            0..=2 => {
                let major = rng.range(1.5, 4.0);
                let minor = rng.range(0.2, major - 0.3);
                (revolved(vec![((major - minor, 0.0), 1.0), ((major + minor, 0.0), 1.0)], None), major + minor)
            }
            3 => (revolved(vec![((0.0, -1.0), 0.4), ((0.0, 1.0), 0.0)], None), 1.0),
            4 => (revolved(vec![((0.0, -1.0), 1.6), ((0.0, 1.0), 0.0)], None), 1.7),
            _ => (revolved(vec![((0.0, -1.0), rng.range(0.2, 2.5)), ((0.0, 1.0), 0.0)], None), 2.6),
        };
        let mut name = format!("case {case} kind {which}");
        let cuts = 1 + usize::from(rng.below(4) == 0);
        let mut ok = true;
        for _ in 0..cuts {
            // a half-space block at offset `off` along a direction: parallel
            // to the axis (spiric), square to it, or tilted
            let mode = rng.below(5);
            let off = rng.range(-0.9, 0.9) * reach;
            let turn = rng.range(-PI, PI);
            let tilt = match mode {
                0 | 1 | 2 => FRAC_PI_2,
                3 => 0.0,
                _ => if env("ZZ_TILTED", false) { rng.range(0.0, PI) } else { FRAC_PI_2 },
            };
            let keep = rng.below(2) == 0;
            name.push_str(&format!(" | tilt {tilt} turn {turn} off {off} keep {keep}"));
            let big = 4.0 * reach;
            let block = if rng.below(3) == 0 {
                // a finite brick, as the PR's own row
                sweep::test_support::brick::<f64>((rng.range(-reach, 0.0), rng.range(0.1, reach)), (off, off + rng.range(0.2, big)), (rng.range(-reach, 0.0), rng.range(0.1, reach)), tol)
            } else {
                sweep::test_support::brick::<f64>((-big, big), (off, big), (-big, big), tol)
            };
            let at = spun(Vec3::unit_y(), turn).compose(spun(Vec3::unit_x(), tilt)).unwrap();
            let block = topo::transform_rigid(&block, &at).unwrap();
            match boolean(if keep { Op::Intersect } else { Op::Subtract }, body.clone(), block) {
                Ok(b) => body = b,
                Err(e) => {
                    t.refused += 1;
                    println!("refused {name}: {e}");
                    ok = false;
                    break;
                }
            }
        }
        if !ok {
            println!("[zzmt-progress] {name}: refused, {:.1}s so far", started.elapsed().as_secs_f64());
            continue;
        }
        let posed = if rng.below(2) == 0 { pose(&body, &mut rng) } else { body };
        let fails = t.fails.len();
        check(&name, &posed, &mut rng, &mut t, verbose);
        println!("[zzmt-progress] {name}: checked, fails {} narrowed {}/{} , {:.1}s so far", t.fails.len() - fails, t.narrowed, t.faces, started.elapsed().as_secs_f64());
        for f in &t.fails[fails..] {
            println!("[zzmt] FAIL {f}");
        }
        if started.elapsed().as_secs_f64() > env("ZZ_SECS", 600.0) {
            break;
        }
    }
    report("rings", &t);
    assert!(t.fails.is_empty());
}

/// Claim 9's body: the ball ∩ (cap box ∪ pole box), both orders.
#[test]
fn cap_pole() {
    let tol = Tol::witness();
    let mut rng = test_utils::fuzz::start("zzmt_cap_pole");
    let mut t = tally();
    let ball = || revolved(vec![((0.0, -1.0), 1.0), ((0.0, 1.0), 0.0)], None);
    let cap = sweep::test_support::brick::<f64>((-2.0, 2.0), (-2.0, 2.0), (0.6, 2.0), tol);
    let pole = sweep::test_support::brick::<f64>((-0.2, 0.0), (0.5, 2.0), (0.05, 0.25), tol);
    let both = boolean(Op::Union, cap, pole).unwrap();
    for (order, got) in [
        ("ball first", boolean(Op::Intersect, ball(), both.clone())),
        ("ball second", boolean(Op::Intersect, both.clone(), ball())),
    ] {
        let body = got.unwrap();
        check(order, &body, &mut rng, &mut t, true);
        // the two sphere faces' covers along z: disjoint?
        for f in curved(&body) {
            let c = topo::face_cover(&body, f, band()).unwrap();
            println!("{order} {f:?}: z range {:?} x range {:?} y range {:?}", c.range_along(Vec3::unit_z()), c.range_along(Vec3::unit_x()), c.range_along(Vec3::unit_y()));
        }
    }
    report("cap_pole", &t);
    assert!(t.fails.is_empty());
}

mod common {
    pub mod cap_rims {
        pub fn face_edges(body: &topo::Body<f64>, face: topo::FaceKey) -> Vec<topo::EdgeKey> {
            crate::face_edges(body, face)
        }
    }
}
#[path = "a_sphere_or_spindle_cover_holds_its_face.rs"]
mod pr_rows;

#[test]
fn harmonic_window() {
    println!("[zzmt] harmonic (t, cos t) over (-1, 1): true v range [{}, 1]; spanned {}", 1.0_f64.cos(), topo::cover::review_harmonic_window());
}
