//! Two-level parts with a foot and a pocket of random outlines, against the
//! polygon oracle of `flat_parts`.
use std::io::Write;

use geom_core::{RigidMotion, UnitVec3, Vec3, WorkAllowance};
use test_utils::fuzz::Rng;
use topo::{Body, FaceKey, ReplaceFaceError, ShellError};

use crate::flat_parts::{Done, Outline, Polyhedron, at_rest, rect, slab, star, tol};
use crate::sfp::{depths, inset};

fn tilt(body: Body<f64>, about: (f64, f64, f64), axis: Vec3<f64>, angle: f64) -> Option<Body<f64>> {
    let c = Vec3::new(about.0, about.1, about.2);
    let a = topo::transform_rigid(&body, &RigidMotion::translation(c * -1.0).ok()?).ok()?;
    let b = topo::transform_rigid(&a, &RigidMotion::rotation(UnitVec3::along(axis), angle).ok()?).ok()?;
    topo::transform_rigid(&b, &RigidMotion::translation(c).ok()?).ok()
}

/// (part, |tilt|)
fn draw(rng: &mut Rng) -> Option<(Done, f64)> {
    let (h, high) = (rng.range(0.8, 2.0), 3.0);
    let big = if rng.below(2) == 0 { rect((-3.0, 3.0), (-3.0, 3.0)) } else { star(rng, (0.0, 0.0), (2.8, 3.6)) };
    let foot: Outline = match rng.below(3) {
        0 => { let r = rng.range(0.9, 2.2); rect((-r, r), (-r, r)) }
        1 => star(rng, (0.0, 0.0), (1.4, 2.3)),
        _ => { let c = (rng.range(-1.0, 1.0), rng.range(-1.0, 1.0)); star(rng, c, (1.0, 2.0)) }
    };
    let top = at_rest(slab(&big, (h, high)))?;
    let post = at_rest(slab(&foot, (0.0, h + 0.4)))?;
    let u = topo::union(&top, &post, tol()).ok()?;
    let mut body = at_rest(Body::clone(&u.body()?.body))?;
    let mut lean = 0.0;
    for _ in 0..1 + rng.below(2) {
        let c = (rng.range(-1.2, 1.2), rng.range(-1.2, 1.2));
        let hole = star(rng, c, (0.3, 1.3));
        let f = match rng.below(12) {
            0 => h,
            1..=4 => h + rng.range(-0.02, 0.02),
            _ => h + rng.range(-0.6, 0.4),
        };
        let mut tool = slab(&hole, (f, 6.0));
        if rng.below(3) == 0 {
            let angle = rng.log_uniform(1e-10, 0.2);
            lean = f64::max(lean, angle);
            let axis = Vec3::new(rng.range(-1.0, 1.0), rng.range(-1.0, 1.0), 0.0);
            tool = tilt(tool, (c.0, c.1, f), axis, angle)?;
        }
        let cut = topo::subtract(&body, &at_rest(tool)?, tol()).ok()?;
        body = at_rest(Body::clone(&cut.body()?.body))?;
    }
    if rng.below(2) == 0 {
        let whole = tilt(Body::clone(&body), (0.0, 0.0, 0.0), Vec3::new(1.0, 2.0, 3.0), rng.range(0.1, 3.0))?;
        body = at_rest(whole)?;
    }
    Some((body, lean))
}

pub(crate) fn kind(e: &ShellError<f64>) -> String {
    let word = |s: String| s.split([' ', '{', '(']).next().unwrap().to_owned();
    match e {
        ShellError::Face { error, .. } => format!("Face:{}", word(format!("{error:?}"))),
        ShellError::WallClearance { gap, needed, .. } => format!("WallClearance gap {gap:.5} need {needed:.5}"),
        e => word(format!("{e:?}")),
    }
}

#[test]
fn layered() {
    let n: usize = std::env::var("REV_N").map_or(300, |s| s.parse().unwrap());
    let base: u64 = std::env::var("REV_SEED").map_or(1, |s| s.parse().unwrap());
    let mut log = std::fs::File::create(std::env::var("REV_LOG").unwrap_or("/dev/null".into())).unwrap();
    let mut tally = std::collections::BTreeMap::<String, usize>::new();
    for part in 0..n {
        let mut rng = Rng::from_seed(base.wrapping_mul(1_000_003).wrapping_add(part as u64));
        let drawn = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| draw(&mut rng))).ok().flatten();
        let Some((body, lean)) = drawn else { *tally.entry("unbuilt".into()).or_default() += 1; continue };
        let before = Polyhedron::of(&body);
        for turn in 0..5 {
            let mut rng = Rng::from_seed(base.wrapping_mul(7_000_003).wrapping_add((part * 16 + turn) as u64));
            let one = |rng: &mut Rng| before.faces[rng.below(before.faces.len())].key;
            let open: Vec<FaceKey> = match rng.below(4) {
                0 | 1 => vec![],
                2 => vec![one(&mut rng)],
                _ => { let (a, b) = (one(&mut rng), one(&mut rng)); if a == b { vec![a] } else { vec![a, b] } }
            };
            let t = rng.log_uniform(0.02, 0.5);
            let out = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                crate::common::shell_flat(&body, t, &open, tol(), WorkAllowance::ONE)
            }));
            let (want, fault) = inset(&before, &depths(&open, t));
            let fault = fault.or_else(|| want.wrong(&mut rng, 600));
            let (what, served) = match &out {
                Err(_) => ("PANIC".into(), false),
                Ok(Ok(out)) => {
                    let own = Polyhedron::of(&out.body).wrong(&mut rng, 800);
                    (own.map_or("served".to_string(), |w| format!("SERVED-WRONG {w}")), true)
                }
                Ok(Err(e)) => (kind(e), false),
            };
            let verdict = match (served, &fault) {
                (true, Some(_)) => "BAD",
                (true, None) => "ok",
                (false, None) => "sound-refused",
                (false, Some(_)) => "ok-refused",
            };
            let word = what.split(' ').next().unwrap();
            let leans = if lean == 0.0 { "level" } else if lean < 1e-6 { "tiny" } else { "tilt" };
            *tally.entry(format!("{verdict} {word} open{} {leans}", open.len())).or_default() += 1;
            writeln!(log, "{part}.{turn} t={t:.5} open={} lean={lean:.1e} {verdict} | {what} | {}", open.len(), fault.unwrap_or_default().chars().take(60).collect::<String>()).unwrap();
        }
    }
    for (k, v) in tally { println!("{v:6} {k}"); }
}

/// The random row's own draws, judged by the polygon oracle as well as by the
/// grid's `has_room`.
#[test]
fn cut_blocks_judged_twice() {
    use std::collections::BTreeMap;
    let n: u64 = std::env::var("REV_N").map_or(100, |s| s.parse().unwrap());
    let base: u64 = std::env::var("REV_SEED").map_or(1, |s| s.parse().unwrap());
    let mm = 1e-3;
    let mut tally = BTreeMap::<String, usize>::new();
    let mut runs = (0, 0);
    // Runs of the row at effort 1: 12 served, and how many parts of it built.
    let (mut served, mut parts, mut unbuilt) = (0, 0, 0);
    for part in 0..n {
        let mut rng = Rng::from_seed(base * 1_000_003 + part);
        let scale: f64 = std::env::var("REV_SCALE").map_or(1.0, |s| s.parse().unwrap());
        let mut drawn = crate::slots::cut_block(&mut rng);
        let grow = |r: &mut [(f64, f64); 3]| for (lo, hi) in r { *lo *= scale; *hi *= scale; };
        grow(&mut drawn.block);
        drawn.cuts.iter_mut().for_each(grow);
        let mm = mm * scale;
        parts += 1;
        let body = match std::panic::catch_unwind(|| drawn.body(tol())) {
            Ok(b) => b,
            Err(p) => {
                unbuilt += 1;
                let why = p.downcast_ref::<String>().cloned().unwrap_or_default();
                let why = why.rsplit("]: ").next().unwrap_or("").chars().take(90).collect::<String>();
                *tally.entry(format!("UNBUILT {why}")).or_default() += 1;
                continue;
            }
        };
        // The oracle's own lengths are for parts of metres.
        let before = sized(Polyhedron::of(&body), 100.0 / scale);
        for _ in 0..3 {
            let t = rng.log_uniform(0.3, 5.0) * mm;
            let room = drawn.has_room(t);
            let (want, fault) = inset(&before, &depths(&[], t * 100.0 / scale));
            let fault = fault.or_else(|| want.wrong(&mut rng, 800));
            let out = crate::common::shell_flat(&body, t, &[], tol(), WorkAllowance::ONE);
            let what = match &out {
                Ok(o) => {
                    served += 1;
                    let e = topo::mass_properties(&o.body, tol(), topo::test_support::pinned_resolution(tol())).unwrap().enclosure;
                    let off = (e.volume - drawn.walls(t)).abs() > e.volume_pad + 1e-9 * e.volume.abs() + tol().eps() * 0.1 * scale * scale;
                    if off { "SERVED-WRONG".into() } else { "served".to_string() }
                }
                Err(e) => kind(e).split(' ').next().unwrap().to_owned(),
            };
            if let Err(ShellError::ChartSenseMixed { face, other }) = &out {
                let of = |k: &FaceKey| before.faces.iter().find(|f| f.key == *k).unwrap();
                let (a, b) = (of(face), of(other));
                let shared = a.loops.iter().flatten().any(|v| b.loops.iter().flatten().any(|w| v == w));
                *tally.entry(format!("  CHART share-a-corner={shared} fault {}", fault.clone().unwrap_or("none".into()).split(' ').next().unwrap())).or_default() += 1;
            }
            let key = format!("room={room} oracle_sound={} {what}", fault.is_none());
            let served_now = what == "served";
            if (served_now != fault.is_none() || (served_now != room)) && !what.starts_with("Chart") {
                println!("{part} {drawn:?} by {t}: {key} fault {fault:?} {}", out.err().map_or(String::new(), |e| e.to_string()));
            }
            *tally.entry(key).or_default() += 1;
        }
        if served >= 12 {
            runs.0 += 1;
            runs.1 += usize::from(10 * unbuilt > parts);
            (served, parts, unbuilt) = (0, 0, 0);
        }
    }
    println!("runs of 12 served {} of which fail the one-in-ten floor {}", runs.0, runs.1);
    for (k, v) in tally { println!("{v:6} {k}"); }
}

fn sized(mut of: Polyhedron, by: f64) -> Polyhedron {
    let big = |p: geom_core::Point3<f64>| geom_core::Point3::new(p.x * by, p.y * by, p.z * by);
    of.at.values_mut().for_each(|p| *p = big(*p));
    of.faces.iter_mut().for_each(|f| f.through = big(f.through));
    of
}
