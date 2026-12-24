//! **NEVER MERGE as it stands**: rows of the second review of PR 10137, at
//! `c911669b1`. Both are red there: a flush block that the PR's base
//! certifies, and a corner that still leaves along a chord.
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
use geom_core::{Decide, Interval, Point3, Sign, Sym, Tol, UnitVec3, Vec3};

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

/// **A corner's edge still leaves along its chord**: the brick of the PR's
/// row, its far side a box. The course does not move; the star's departure
/// is as wide as the box over the length.
#[test]
fn b5_a_corners_departure_is_the_chord() {
    use geom_core::test_support::RawEnds as _;
    let mut body = fx::brick::<Interval>((0.0, 1.5), (0.0, 1.0), (0.0, 1.0), Tol::witness());
    let keys: Vec<_> = body.points.keys().collect();
    for key in keys {
        let x = body.points[key].x.lo();
        // the top's far side alone, so the edges to it lean over the box
        if x > 1.0 {
            body.points[key].x = Interval::from_bounds(x - 5e-5, x + 5e-5);
        }
    }
    let wide = |v: Vec3<Interval>| {
        (v.x.hi() - v.x.lo())
            .max(v.y.hi() - v.y.lo())
            .max(v.z.hi() - v.z.lo())
    };
    let (mut course, mut star): (f64, f64) = (0.0, 0.0);
    for (key, e) in body.edges() {
        let read = crate::straight_edge::course(&body, key).unwrap();
        let (v0, v1) = body.edge_vertices(key).unwrap();
        let at = |v| body.points[body.vertices[v].point];
        if at(v0).x.lo() == at(v0).x.hi() && at(v1).x.lo() != at(v1).x.hi() {
            course = course.max(wide(read.line.dir.get()));
            star = star.max(wide(
                crate::star::Departure::of(&body, v0, e.he_plus)
                    .unwrap()
                    .dir()
                    .get(),
            ));
        }
    }
    assert!(course == 0.0, "the premise: {course:e}");
    assert!(
        star <= course,
        "the course stands still and the corner reads {star:e}"
    );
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
        let says = over_box(&a, &b, at, op, half, 0)
            .map_or_else(|| "no middle".to_owned(), |(says, _)| says);
        println!("DRAW {i}: {says}");
        *tally.entry(says).or_default() += 1;
    }
    println!("DRAWS {tally:?}");
}
