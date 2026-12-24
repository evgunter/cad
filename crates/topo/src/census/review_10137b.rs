//! **NEVER MERGE**: rows of a review of PR 10137. Without its last row,
//! which asks for `geom_brep::line_through`, the file compiles against the
//! PR's base `52cec5bb217` too, so that the ignored rows can be run on both
//! trees and compared.
#![allow(
    clippy::all,
    clippy::pedantic,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    missing_docs,
    dead_code
)]

use geom_core::k_stats::Role;
use geom_core::{Band, Decide, Interval, Point3, Sign, Sym, Tol, UnitVec3, Vec3};

use crate::Body;
use crate::test_support_fixtures as fx;

type Record = Vec<(String, Sign, Role)>;

/// A block: its profile, its height span, and what of it moves with `t`.
#[derive(Clone, Debug)]
struct Block {
    profile: Vec<(f64, f64)>,
    z: (f64, f64),
    yaw: f64,
    /// profile corners whose x (or y) moves with the parameter
    moves: Vec<(usize, bool)>,
    top: bool,
}

#[derive(Clone, Copy, Debug)]
struct Pose {
    axis: [f64; 3],
    angle: f64,
    at: [f64; 3],
}

fn build<T: Decide + crate::props::AtRestPolicy>(b: &Block, pose: Pose, t: T) -> T::Finished {
    let tol = Tol::witness();
    let k = T::from_f64;
    let axis = UnitVec3::squared(Vec3::new(pose.axis[0], pose.axis[1], pose.axis[2]));
    let m = geom_core::RigidMotion::<f64>::rotation(axis, pose.angle).unwrap();
    let col = [
        Vec3::new(1.0, 0.0, 0.0),
        Vec3::new(0.0, 1.0, 0.0),
        Vec3::new(0.0, 0.0, 1.0),
    ]
    .map(|e| m.transform_vec(e));
    let (s, c) = b.yaw.sin_cos();
    let mut body = Body::<T>::new();
    fx::prism_ops(
        &mut body,
        &b.profile,
        b.z,
        |x, y, z| {
            let i = b.profile.iter().position(|&p| p == (x, y)).unwrap();
            let (mut px, mut py, mut pz) = (k(x), k(y), k(z));
            for &(j, along_x) in &b.moves {
                if j == i {
                    if along_x { px = px + t } else { py = py + t }
                }
            }
            if b.top && z == b.z.1 {
                pz = pz + t;
            }
            let (qx, qy) = if b.yaw == 0.0 {
                (px, py)
            } else {
                (px * k(c) - py * k(s), px * k(s) + py * k(c))
            };
            if pose.angle == 0.0 {
                return Point3::new(qx + k(pose.at[0]), qy + k(pose.at[1]), pz + k(pose.at[2]));
            }
            let co = |f: fn(Vec3<f64>) -> f64, o: f64| {
                qx * k(f(col[0])) + qy * k(f(col[1])) + pz * k(f(col[2])) + k(o)
            };
            Point3::new(
                co(|v| v.x, pose.at[0]),
                co(|v| v.y, pose.at[1]),
                co(|v| v.z, pose.at[2]),
            )
        },
        fx::FaceGeometry::Certified,
        tol,
    );
    fx::describe_as_intersections(&mut body, tol);
    crate::test_support::finished("block", body, tol)
}

/// One boolean's record, its open count, and its body's points or refusal.
fn run<T: Decide + geom_core::Bounds + crate::props::AtRestPolicy>(
    op: usize,
    a: &T::Finished,
    b: &T::Finished,
    mode: u32,
) -> (Record, usize, Result<Vec<String>, String>)
where
    T::Finished: crate::FinishedBody<Scalar = T>,
{
    let tol = Tol::witness();
    let (out, rec) = geom_core::k_stats::detached(|| {
        let r = match op {
            0 => crate::union(a, b, tol),
            1 => crate::intersect(a, b, tol),
            _ => crate::subtract(a, b, tol),
        };
        r.map(|r| {
            r.body().map_or_else(Vec::new, |b| {
                b.body
                    .points()
                    .map(|(_, p)| format!("{p:?}"))
                    .collect::<Vec<_>>()
            })
        })
        .map_err(|e| format!("{e:?}").chars().take(160).collect::<String>())
    });
    let r = rec.recorded();
    (
        r.verdicts
            .iter()
            .map(|v| (format!("{:?}", v.predicate), v.sign, v.role))
            .collect(),
        r.escalations.len(),
        out,
    )
}

fn part(a: &Record, b: &Record) -> Option<String> {
    let at = a.iter().zip(b).position(|(x, y)| x != y);
    match at {
        Some(i) => Some(format!("at {i}/{}: {:?} against {:?}", a.len(), a[i], b[i])),
        None if a.len() != b.len() => Some(format!("lengths {} {}", a.len(), b.len())),
        None => None,
    }
}

fn rect(x: (f64, f64), y: (f64, f64)) -> Vec<(f64, f64)> {
    vec![(x.0, y.0), (x.1, y.0), (x.1, y.1), (x.0, y.1)]
}

type B = Sym<Interval>;

fn boxed<R>(half: f64, f: impl FnOnce(B) -> R) -> R {
    let budget = geom_core::SymBudget {
        max_terms: 4096,
        max_degree: 128,
    };
    let retry = if std::env::var_os("REVIEW_NO_RETRY").is_some() {
        geom_core::SymRetry::none()
    } else {
        geom_core::SymRetry::kept_atom()
    };
    geom_core::sym::with_session_retry(budget, geom_core::SymRules::shipped(), retry, || {
        f(B::param_over(
            geom_core::ParamSymbol::new(1),
            Interval::from_bounds(-half, half),
            -half,
            half,
        ))
    })
    .0
}

/// What a box's build says against its middle's, both under `mode`.
fn over_box(
    a: &Block,
    b: &Block,
    at: Pose,
    op: usize,
    half: f64,
    mode: u32,
) -> Option<(String, String)> {
    let f = std::panic::catch_unwind(|| {
        let (fa, fb) = (build::<f64>(a, at, 0.0), build::<f64>(b, at, 0.0));
        run::<f64>(op, &fa, &fb, mode)
    });
    let Ok(mid) = f else { return None };
    let over = std::panic::catch_unwind(|| {
        boxed(half, |t| {
            let (ba, bb) = (build::<B>(a, at, t), build::<B>(b, at, t));
            run::<B>(op, &ba, &bb, mode)
        })
    });
    let Ok(over) = over else {
        return Some(("panicked or refused to build".into(), String::new()));
    };
    if mid.2.is_err() {
        return None;
    }
    let p = part(&mid.0, &over.0);
    Some(match (&p, over.1, over.2.is_ok()) {
        (None, 0, true) => ("certifies".into(), String::new()),
        (Some(p), 0, _) => ("parts, nothing open".into(), p.clone()),
        (p, n, _) => ("open".into(), format!("{n} open, {p:?}")),
    })
}

/// **A block flush on one whose side moves certifies over a box**: the far
/// side of the outer block at ±1e-4, the other block flush with its floor and
/// top and out of one side. Each boolean takes its middle's record whole.
/// Green on the PR's base `a8726a0f7`. Red on `c911669b1` from the first
/// `LoopRead::PolygonBoundary`; green again with
/// `containment::on_straight_edge` alone reading the chord.
#[test]
fn a_block_flush_on_one_whose_side_moves_certifies() {
    let at = Pose {
        axis: [0.0, 0.0, 1.0],
        angle: 0.0,
        at: [0.3, 0.7, 0.1],
    };
    let block = |x, y| Block {
        profile: rect(x, y),
        z: (0.0, 1.0),
        yaw: 0.0,
        moves: vec![],
        top: false,
    };
    let a = Block {
        moves: vec![(1, true), (2, true)],
        ..block((0.0, 2.0), (0.0, 1.0))
    };
    let b = block((0.375, 1.5), (0.2, 1.5));
    let got: Vec<_> = (0..3)
        .map(|op| over_box(&a, &b, at, op, 1e-4, 0).expect("the middle builds"))
        .collect();
    assert!(got.iter().all(|(says, _)| says == "certifies"), "{got:#?}");
}

/// A second span against `[0, l]`: flush at an end, equal, inside, across, beyond.
fn against(r: &mut test_utils::fuzz::Rng, l: f64) -> (f64, f64) {
    let (a, b) = (r.range(0.1, 0.45) * l, r.range(0.55, 0.9) * l);
    match (r.range(0.0, 7.0)) as u32 {
        0 => (0.0, b),
        1 => (a, l),
        2 => (0.0, l),
        3 => (a, b),
        4 => (a, l + b),
        5 => (l, l + b),
        _ => (-a, l + a),
    }
}

fn pose(r: &mut test_utils::fuzz::Rng, turned: bool) -> Pose {
    let far = [0.0, 1.0, 30.0, 500.0][r.range(0.0, 4.0) as usize];
    Pose {
        axis: [r.range(-1.0, 1.0), r.range(-1.0, 1.0), r.range(0.1, 1.0)],
        angle: if turned { r.range(0.1, 3.0) } else { 0.0 },
        at: [
            far * r.range(-1.0, 1.0),
            far * r.range(-1.0, 1.0),
            far * r.range(-1.0, 1.0),
        ],
    }
}

/// **Random booleans of two blocks, one dimension of the first boxed**: which
/// take their middle's record whole. It asserts nothing: run it on a head and
/// on its base with one `CAD_FUZZ_SEED` and one `REVIEW_DRAWS`, and compare the
/// `DRAW` lines. Seeds of the second review: `0x11`, `0x12`, `0x13` and
/// `0x1ba9936addde7f3c`.
#[test]
#[ignore = "a comparison of two trees, by hand"]
fn draws_over_a_box() {
    let mut r = test_utils::fuzz::start("b2");
    let draws = std::env::var("REVIEW_DRAWS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(40);
    let mut tally = std::collections::BTreeMap::<String, usize>::new();
    for i in 0..draws {
        let (lx, ly, lz) = (r.range(0.5, 3.0), r.range(0.5, 3.0), r.range(0.5, 2.0));
        let mut a = Block {
            profile: rect((0.0, lx), (0.0, ly)),
            z: (0.0, lz),
            yaw: 0.0,
            moves: vec![],
            top: false,
        };
        let b = Block {
            profile: rect(against(&mut r, lx), against(&mut r, ly)),
            z: against(&mut r, lz),
            yaw: if r.range(0.0, 1.0) < 0.3 { 0.3 } else { 0.0 },
            moves: vec![],
            top: false,
        };
        match r.range(0.0, 4.0) as usize {
            0 => a.top = true,
            1 => a.moves = vec![(1, true), (2, true)],
            2 => a.moves = vec![(r.range(0.0, 4.0) as usize, true)],
            _ => a.moves = vec![(r.range(0.0, 4.0) as usize, false)],
        }
        let turned = r.range(0.0, 1.0) < 0.5;
        let at = pose(&mut r, turned);
        let half = [1e-6, 1e-4, 1e-3][r.range(0.0, 3.0) as usize];
        let op = r.range(0.0, 3.0) as usize;
        if let Ok(v) = std::env::var("REVIEW_SHARD") {
            let (k, n) = v.split_once('/').map(|(k, n)| (k.parse::<usize>().unwrap(), n.parse::<usize>().unwrap())).unwrap();
            if i % n != k { continue; }
        }
        if std::env::var("REVIEW_DUMP").is_ok_and(|v| v.parse() != Ok(i)) { continue; }
        let says = over_box(&a, &b, at, op, half, 0)
            .map_or_else(|| "no middle".to_owned(), |(says, _)| says);
        println!("DRAW {i}: {says}");
        *tally.entry(says).or_default() += 1;
    }
    println!("DRAWS {tally:?}");
}

fn fnv(words: impl Iterator<Item = u64>) -> u64 {
    words.fold(0xcbf2_9ce4_8422_2325, |h, w| (h ^ w).wrapping_mul(0x100_0000_01b3))
}

/// **At `f64`, chains of two booleans of near-flush blocks**: one line a draw,
/// its outcome, its record and its points, to be compared between two trees.
/// Offsets inside the zero band leave vertices off their stored lines, which is
/// where a reading of the stored line and one of the chord differ.
#[test]
#[ignore = "a comparison of two trees, by hand"]
fn chains_at_f64() {
    let mut r = test_utils::fuzz::start("chains");
    let draws: usize = std::env::var("REVIEW_DRAWS").ok().and_then(|v| v.parse().ok()).unwrap_or(100);
    let tol = geom_core::Tol::witness();
    let eps = Band::linear(tol).unwrap().zero();
    let mut worst: f64 = 0.0;
    for i in 0..draws {
        let (lx, ly, lz) = (r.range(0.05, 3.0), r.range(0.05, 3.0), r.range(0.05, 2.0));
        let turned = r.range(0.0, 1.0) < 0.6;
        let at = pose(&mut r, turned);
        let nudge = |r: &mut test_utils::fuzz::Rng, (a, b): (f64, f64)| {
            let n = [0.0, 0.0, 0.4, -0.4, 0.8, -0.8][r.range(0.0, 6.0) as usize] * eps;
            (a + n, b + n)
        };
        let mut block = |r: &mut test_utils::fuzz::Rng| {
            let (x, y, z) = (against(r, lx), against(r, ly), against(r, lz));
            let (x, y, z) = (nudge(r, x), nudge(r, y), nudge(r, z));
            Block { profile: rect(x, y), z, yaw: [0.0, 0.0, 0.0, 0.4, 1e-3, 1e-7][r.range(0.0, 6.0) as usize], moves: vec![], top: false }
        };
        let a = Block { profile: rect((0.0, lx), (0.0, ly)), z: (0.0, lz), yaw: 0.0, moves: vec![], top: false };
        let (b, c) = (block(&mut r), block(&mut r));
        let ops = [r.range(0.0, 3.0) as usize, r.range(0.0, 3.0) as usize];
        if let Ok(v) = std::env::var("REVIEW_SHARD") {
            let (k, n) = v.split_once('/').map(|(k, n)| (k.parse::<usize>().unwrap(), n.parse::<usize>().unwrap())).unwrap();
            if i % n != k { continue; }
        }
        if std::env::var("REVIEW_DUMP").is_ok_and(|v| v.parse() != Ok(i)) { continue; }

        let built = std::panic::catch_unwind(|| (build::<f64>(&a, at, 0.0), build::<f64>(&b, at, 0.0), build::<f64>(&c, at, 0.0)));
        let Ok((fa, fb, fc)) = built else { println!("CHAIN {i}: unbuilt"); continue };
        let op = |k: usize, x: &<f64 as crate::props::AtRestPolicy>::Finished, y: &<f64 as crate::props::AtRestPolicy>::Finished| match k {
            0 => crate::union(x, y, tol),
            1 => crate::intersect(x, y, tol),
            _ => crate::subtract(x, y, tol),
        };
        let mut line = String::new();
        let mut off = |body: &crate::Body<f64>| {
            for (key, _) in body.edges() {
                let Some(curve) = body.edge(key).unwrap().certified() else { continue };
                let Some(l) = curve.carrier().as_line() else { continue };
                let (v0, v1) = body.edge_vertices(key).unwrap();
                let p = |v| body.points[body.vertices[v].point];
                worst = worst.max((l.at(curve.params().0) - p(v0)).norm() / eps).max((l.at(curve.params().1) - p(v1)).norm() / eps);
            }
        };
        let mut say = |what: &str, k: usize, x: &<f64 as crate::props::AtRestPolicy>::Finished, y: &<f64 as crate::props::AtRestPolicy>::Finished| {
            let (out, run) = geom_core::k_stats::detached(|| op(k, x, y));
            let rec = run.recorded();
            if std::env::var("REVIEW_DUMP").is_ok_and(|v| v.parse() == Ok(i)) {
                for v in rec.verdicts.iter() { println!("REC {what} {:?} {:?} {:?}", v.predicate, v.sign, v.role); }
                for e in rec.escalations.iter() { println!("ESC {what} {}", format!("{e:?}").chars().take(260).collect::<String>().replace('\n', " ")); }
            }
            let h = fnv(rec.verdicts.iter().flat_map(|v| format!("{:?}{:?}{:?}", v.predicate, v.sign, v.role).into_bytes()).map(u64::from));
            let said = match &out {
                Ok(o) => {
                    let pts = o.body().map_or(0, |b| fnv(b.body.points().flat_map(|(_, p)| [p.x.to_bits(), p.y.to_bits(), p.z.to_bits()])));
                    if let Some(b) = o.body() { off(&b.body); }
                    format!("ok points {pts:016x}")
                }
                Err(e) => format!("refused {}", format!("{e:?}").chars().take(90).collect::<String>().replace('\n', " ")),
            };
            line += &format!(" | {what} {said} record {} {h:016x} open {}", rec.verdicts.len(), rec.escalations.len());
            out.ok()
        };
        let first = std::panic::AssertUnwindSafe(|| {
            if let Some(o) = say("1st", ops[0], &fa, &fb) {
                if let Some(ab) = o.body() { say("2nd", ops[1], &ab.body, &fc); }
            }
        });
        let ran = std::panic::catch_unwind(first);
        println!("CHAIN {i}:{line}{}", if ran.is_err() { " PANICKED" } else { "" });
    }
    println!("OFF worst stored-line end off its vertex {worst:.3} of the band's zero");
}

/// **A planes' direction, whatever its box, never poisons a chord**, nor loses
/// a member's: normals drawn with zero components, so that a cross product can
/// be exact in one component and unbounded in another.
#[test]
fn a_direction_open_in_one_component_leaves_the_chord() {
    use geom_core::test_support::RawEnds as _;
    use geom_core::{Real as _, UnitVec3};
    let mut r = test_utils::fuzz::start("open_direction");
    let (mut poisoned, mut wider, mut lost, mut asked) = (Vec::new(), 0, 0, 0);
    let i = Interval::from_f64;
    for _ in 0..200_000 {
        let half = [0.0, 1e-9, 1e-4, 1e-2, 0.3];
        let mut comp = |zero: f64| {
            if r.range(0.0, 1.0) < zero { return i(0.0); }
            let (m, h) = ([0.0, r.range(-1.0, 1.0), 1.0][r.range(0.0, 3.0) as usize], half[r.range(0.0, 5.0) as usize]);
            Interval::from_bounds(m - h, m + h)
        };
        let mut vec = |z: f64| Vec3::new(comp(z), comp(z), comp(z));
        let (n1, n2) = (vec(0.5), vec(0.5));
        let run = vec(0.5);
        let a = Point3::new(i(0.3), i(0.7), i(0.1));
        let ends = (a, a + run);
        let chord = geom_brep::line_through(None, ends).line.dir.get();
        let read = geom_brep::line_through(Some(UnitVec3::squared(n1.cross(n2))), ends).line.dir.get();
        for (c, d) in [(chord.x, read.x), (chord.y, read.y), (chord.z, read.z)] {
            if c.is_poison() { continue; }
            asked += 1;
            if d.is_poison() { if poisoned.len() < 4 { poisoned.push(format!("n1 {n1:?} n2 {n2:?} run {run:?}")); } else { poisoned.push(String::new()); } continue; }
            wider += usize::from(d.lo() < c.lo() || d.hi() > c.hi());
        }
        // members
        for _ in 0..3 {
            let mut pick = |x: Interval| { let f = r.range(0.0, 1.0); let v = x.lo() + (x.hi() - x.lo()) * f; v.clamp(x.lo(), x.hi()) };
            let m = Vec3::new(pick(ends.1.x) - 0.3, pick(ends.1.y) - 0.7, pick(ends.1.z) - 0.1);
            if m.norm() < 1e-3 { continue; }
            let m = m.normalize();
            for (d, m) in [(read.x, m.x), (read.y, m.y), (read.z, m.z)] {
                lost += usize::from(!d.is_poison() && (m < d.lo() - 1e-12 || m > d.hi() + 1e-12));
            }
        }
    }
    println!("OPEN asked {asked} poisoned {} wider {wider} members lost {lost}", poisoned.len());
    for p in poisoned.iter().take(4) { println!("OPEN {}", p.chars().take(900).collect::<String>()); }
    assert!(poisoned.is_empty() && wider == 0 && lost == 0);
}
