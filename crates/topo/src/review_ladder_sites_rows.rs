//! **Whole operations over boxes that move a cut by a hole, a tangent plane or
//! a cavity's wall, against their members** (the review of PR 11344): the
//! callers' premise that what is asked about is not crossed, driven where it is
//! shown and not at the ladder alone.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::BTreeMap;

use geom_core::test_support::members::{Draw, Off, Tally, off, trial};
use geom_core::{Interval, Point3, Sym, Tol, Vec3};

use crate::props::AtRestPolicy;
use crate::test_support::finished;
use crate::test_support_fixtures as fx;
use crate::{Body, SplitPlane};

/// What a body is counted by.
type Shape = Vec<[usize; 6]>;

fn shape<T: geom_core::Real>(body: Option<&Body<T>>) -> Shape {
    let Some(body) = body else {
        return Vec::new();
    };
    let mut rings: Vec<_> = body.faces().map(|(_, f)| f.rings.len()).collect();
    rings.sort_unstable();
    vec![[
        body.solids().count(),
        body.shells().count(),
        body.faces().count(),
        body.vertices().count(),
        rings.iter().sum(),
        rings.last().copied().unwrap_or(0),
    ]]
}

/// A plane or a cutter's side: where it stands, and its lean.
#[derive(Clone, Copy, Debug)]
struct Cut {
    by: Off,
    lean: f64,
}

/// The names of the questions of the review's PR that a run asked.
fn asked(seen: &mut BTreeMap<String, usize>, run: impl FnOnce()) {
    let ((), log) = geom_core::k_stats::detached(run);
    for v in &log.recorded().verdicts {
        let name = format!("{:?}", v.predicate);
        let ours = ["ring_side", "shell_side", "on_shell", "inside_shell"];
        if ours.iter().any(|o| name.contains(o)) || name.contains("Side") {
            *seen.entry(name).or_insert(0) += 1;
        }
    }
}

fn drive(
    site: &str,
    seed: u64,
    n: usize,
    over: impl Fn(Interval, Cut) -> Option<Shape>,
    point: impl Fn(f64, Cut) -> Option<Shape>,
) -> Tally {
    let tol = Tol::witness();
    let eps = tol.eps();
    let mut draw = Draw(seed);
    let (mut tally, mut said) = (Tally::default(), BTreeMap::new());
    let mut seen = BTreeMap::new();
    for _ in 0..n {
        let near = [0.0, 0.5, 0.97, 5.0, 9.95, 10.05, 10.5, 30.0].map(|x| x * eps);
        let near = draw.pick(&near);
        let by = draw.pick(&[near, near, near, 0.01]) * draw.pick(&[1.0, -1.0]);
        let cut = Cut {
            by: (0.0, by, 1.0),
            lean: draw.pick(&[0.0, 0.25, -0.25]),
        };
        let half = draw.pick(&[0.01, 0.1, 0.4, 5.0, 25.0]) * eps;
        asked(&mut seen, || {
            let _ = point(0.0, cut);
        });
        trial(
            &mut tally,
            (half, tol),
            |p| {
                let got = over(p, cut);
                *said.entry(got.is_some()).or_insert(0) += 1;
                got
            },
            |p| point(p, cut),
            || format!("{cut:?} ±{half:e}"),
        );
    }
    eprintln!("REVIEW {site}: {said:?} asked {seen:?}\n{tally:#?}");
    tally
}

fn split_of<T: AtRestPolicy>(body: &T::Finished, plane: &SplitPlane<T>) -> Option<Shape> {
    let r = crate::split(body, plane, Tol::witness()).ok()?;
    let mut out = shape(r.above.body().map(|b| &**b));
    out.extend(shape(r.below.body().map(|b| &**b)));
    Some(out)
}

fn holed<T: AtRestPolicy>() -> T::Finished {
    let tol = Tol::witness();
    let mut body = fx::holed_block::<T>(4.0, &[1.0, 3.0], tol);
    fx::describe_as_intersections(&mut body, tol);
    finished("the holed block", body, tol)
}

/// The plane past the first hole's side `x = 1.5`, leaning about its corner.
fn past_a_hole<T: AtRestPolicy>(p: T, cut: Cut) -> SplitPlane<T> {
    let k = T::from_f64;
    let y = if cut.lean < 0.0 { 1.5 } else { 0.5 };
    fx::split_plane(
        Point3::new(k(1.5) + off(p, cut.by), k(y), k(1.0)),
        Vec3::new(k(1.0), k(cut.lean), k(0.0)),
        Tol::witness(),
    )
}

#[test]
#[ignore = "a measurement"]
fn review_a_split_by_a_hole() {
    let (over, point) = (holed::<Interval>(), holed::<f64>());
    let t = drive(
        "split by a hole",
        0x4_1001,
        250,
        |p, c| split_of(&over, &past_a_hole(p, c)),
        |p, c| split_of(&point, &past_a_hole(p, c)),
    );
    assert_eq!((t.wrong, t.refused, t.certified), (0, 0, 0), "{t:#?}");
}

fn drum<T: AtRestPolicy>() -> T::Finished {
    let tol = Tol::witness();
    finished("the drum", fx::seamless_drum::<T>(1.0, 1.0, tol), tol)
}

/// The plane by the drum's one vertex on each rim, `x = 1`.
fn by_a_drum<T: AtRestPolicy>(p: T, cut: Cut) -> SplitPlane<T> {
    let k = T::from_f64;
    fx::split_plane(
        Point3::new(k(1.0) + off(p, cut.by), k(0.0), k(0.5)),
        Vec3::new(k(1.0), k(0.0), k(0.0)),
        Tol::witness(),
    )
}

#[test]
#[ignore = "a measurement"]
fn review_a_split_by_a_drums_side() {
    let (over, point) = (drum::<Interval>(), drum::<f64>());
    let t = drive(
        "split by a drum",
        0x4_1002,
        250,
        |p, c| split_of(&over, &by_a_drum(p, c)),
        |p, c| split_of(&point, &by_a_drum(p, c)),
    );
    assert_eq!((t.wrong, t.refused, t.certified), (0, 0, 0), "{t:#?}");
}

/// `run` over the box `p` as one symbol, `None` where a fixture refuses it.
fn boxed(p: Interval, run: impl FnOnce(Sym<Interval>) -> Option<Shape>) -> Option<Shape> {
    let half = geom_core::Bounds::ends(p).unwrap().hi();
    let budget = geom_core::SymBudget {
        max_terms: 4096,
        max_degree: 128,
    };
    let run = || {
        run(Sym::param_over(
            geom_core::ParamSymbol::new(1),
            Interval::from_bounds(-half, half),
            -half,
            half,
        ))
    };
    let rules = geom_core::SymRules::shipped();
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        geom_core::sym::with_session_rules(budget, rules, run).0
    }))
    .unwrap_or(None)
}

/// A block `x < 1.5 + by` whose top is flush with the holed block's.
fn cutter<T: AtRestPolicy>(p: T, cut: Cut) -> T::Finished {
    let tol = Tol::witness();
    let k = T::from_f64;
    let mut body = Body::<T>::new();
    let lean = cut.lean;
    fx::prism_ops(
        &mut body,
        &[(1.5, -1.0), (5.0, -1.0), (5.0, 3.0), (1.5, 3.0)],
        (1.0, 2.0),
        |x, y, z| {
            let moved = if x == 1.5 {
                let about = if lean < 0.0 { 1.5 } else { 0.5 };
                k(x) + off(p, cut.by) - k(lean) * (k(y) - k(about))
            } else {
                k(x)
            };
            Point3::new(moved, k(y), k(z))
        },
        fx::FaceGeometry::Certified,
        tol,
    );
    fx::describe_as_intersections(&mut body, tol);
    finished("the cutter", body, tol)
}

#[test]
#[ignore = "a measurement"]
fn review_a_flush_cut_by_a_hole() {
    fn run<T: AtRestPolicy + geom_core::Bounds>(
        a: &T::Finished,
        p: T,
        cut: Cut,
        op: usize,
    ) -> Option<Shape> {
        let (b, tol) = (cutter::<T>(p, cut), Tol::witness());
        let r = match op {
            0 => crate::union(a, &b, tol),
            1 => crate::subtract(a, &b, tol),
            _ => crate::intersect(a, &b, tol),
        }
        .ok()?;
        Some(shape(r.body().map(|b| &*b.body)))
    }
    let point = holed::<f64>();
    let mut bad = Vec::new();
    for op in 0..3 {
        let t = drive(
            &format!("flush op {op}"),
            0x4_1003,
            40,
            |p, c| boxed(p, |p| run(&holed::<Sym<Interval>>(), p, c, op)),
            |p, c| run(&point, p, c, op),
        );
        if (t.wrong, t.refused) != (0, 0) {
            bad.push((op, t));
        }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

/// A block with a cavity, cut in two by a slab beside the cavity's wall.
#[test]
#[ignore = "a measurement"]
fn review_a_slab_by_a_cavity() {
    fn hollow<T: AtRestPolicy + geom_core::Bounds>() -> T::Finished {
        let tol = Tol::witness();
        let of = |x, y, z| {
            let mut b = fx::brick::<T>(x, y, z, tol);
            fx::describe_as_intersections(&mut b, tol);
            finished("a brick", b, tol)
        };
        let a = of((0.0, 6.0), (0.0, 2.0), (0.0, 2.0));
        let b = of((0.5, 1.5), (0.5, 1.5), (0.5, 1.5));
        let r = crate::subtract(&a, &b, tol).unwrap();
        let mut body = Body::clone(&r.body().unwrap().body);
        body.merge_all_solids().unwrap();
        finished("hollow", body, tol)
    }
    fn run<T: AtRestPolicy + geom_core::Bounds>(a: &T::Finished, p: T, cut: Cut) -> Option<Shape> {
        let tol = Tol::witness();
        let k = T::from_f64;
        let mut b = Body::<T>::new();
        fx::prism_ops(
            &mut b,
            &[(1.5, -1.0), (3.0, -1.0), (3.0, 3.0), (1.5, 3.0)],
            (-1.0, 3.0),
            |x, y, z| {
                let x = if x == 1.5 { k(x) + off(p, cut.by) } else { k(x) };
                Point3::new(x, k(y), k(z))
            },
            fx::FaceGeometry::Certified,
            tol,
        );
        fx::describe_as_intersections(&mut b, tol);
        let b = finished("slab", b, tol);
        let r = crate::subtract(a, &b, tol).ok()?;
        Some(shape(r.body().map(|b| &*b.body)))
    }
    let point = hollow::<f64>();
    let t = drive(
        "slab",
        0x4_1004,
        40,
        |p, c| boxed(p, |p| run(&hollow::<Sym<Interval>>(), p, c)),
        |p, c| run(&point, p, c),
    );
    assert_eq!((t.wrong, t.refused, t.certified), (0, 0, 0), "{t:#?}");
}
