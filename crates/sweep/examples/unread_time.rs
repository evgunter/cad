//! Times the union of a ring and another curved solid, at `f64` and over a box:
//! `UT_ONLY` keeps the pairs whose name holds it, `UT_RUNS` repeats the boxes.
#![allow(warnings, clippy::all)]
use geom_core::{Decide, Interval, Point2, Point3, Real, Tol, Vec3, k_stats::Bracket};
use sweep::test_support::*;
fn lit<T: Real>(x: f64) -> T {
    T::from_f64(x)
}
fn frustum<T: Decide + topo::AtRestPolicy>() -> T::Finished {
    let p = |x: f64, y: f64| (Point2::new(lit(x), lit(y)), T::zero());
    let mut b = revolved_about_y_at::<T>(
        vec![p(0., 0.), p(1., 0.), p(0.3, 0.7), p(0., 0.7)],
        sweep::Revolution::Full,
        Tol::witness(),
    );
    let _ = b.merge_coplanar_faces(Tol::witness());
    finished("a cone", b, Tol::witness())
}
/// A slab on the generator x + y = 1, its face `g` off it: u along the generator (0 at (1,0)), v across.
fn slab<T: Decide + topo::AtRestPolicy>(g: T, u: (f64, f64), v: (f64, f64)) -> T::Finished {
    let s = lit::<T>(0.5).sqrt();
    let o = Point3::new(T::one() + g * s, g * s, T::zero());
    let plane = sketch_from_axes(
        o,
        Vec3::new(-s, s, T::zero()),
        Vec3::new(T::zero(), T::zero(), T::one()),
        Tol::witness(),
    );
    let q = |a: f64, b: f64| (Point2::new(lit(a), lit(b)), T::zero());
    finished(
        "a slab",
        prism_on(
            plane,
            vec![q(u.0, v.0), q(u.1, v.0), q(u.1, v.1), q(u.0, v.1)],
            lit(0.5),
            Tol::witness(),
        ),
        Tol::witness(),
    )
}
type A<T> = geom_core::Affine3<T>;
fn at<T: Decide + topo::AtRestPolicy>(b: &topo::Body<T>, m: A<T>) -> T::Finished {
    finished(
        "moved",
        topo::transform_rigid(b, &geom_core::test_support::rigid(&m, Tol::witness())).unwrap(),
        Tol::witness(),
    )
}
fn out<T: Decide>(g: T) -> A<T> {
    let s = lit::<T>(0.5).sqrt();
    A::translation(Vec3::new(g * s, g * s, T::zero()))
}
fn ring<T: Decide + topo::AtRestPolicy>(big: f64, tube: f64) -> topo::Body<T> {
    let p = |x: f64| (Point2::new(lit(x), T::zero()), T::one());
    revolved_about_y_at::<T>(
        vec![p(big - tube), p(big + tube)],
        sweep::Revolution::Full,
        Tol::witness(),
    )
}

fn pair<T: Decide + topo::AtRestPolicy>(what: &str, x: T) -> (T::Finished, T::Finished) {
    let (o, tol) = (T::zero(), Tol::witness());
    let turn = A::rotation_about_axis(Point3::origin(), Vec3::unit_x(), T::pi() * lit(0.5));
    let a = finished::<_>("ring", ring::<T>(1.0, 0.25), tol);
    let rod = |r: f64, at: [f64; 2]| {
        let plane = sketch_from_axes(
            Point3::new(lit::<T>(at[0]) + x, lit(at[1]), lit(-0.5)),
            Vec3::new(T::one(), o, o),
            Vec3::new(o, T::one(), o),
            tol,
        );
        finished::<_>(
            "rod",
            prism_on(
                plane,
                vec![
                    (Point2::new(lit(-r), o), T::one()),
                    (Point2::new(lit(r), o), T::one()),
                ],
                T::one(),
                tol,
            ),
            tol,
        )
    };
    let b = match what {
        "ring+ring linked" => at::<T>(
            &ring::<T>(1.0, 0.25),
            A::translation(Vec3::new(T::one() + x, o, o)) * turn,
        ),
        "ring+ring side by side" => at::<T>(
            &ring::<T>(1.0, 0.3),
            A::translation(Vec3::new(lit::<T>(2.0) + x, o, lit(2.0))),
        ),
        "ring+ring one in the other" => at::<T>(
            &ring::<T>(0.4, 0.1),
            A::translation(Vec3::new(lit::<T>(0.1) + x, o, o)),
        ),
        "ring+cone across" => at::<T>(
            &frustum::<T>(),
            A::translation(Vec3::new(lit::<T>(1.3) + x, lit(-0.35), o)),
        ),
        "ring+cone beside" => at::<T>(
            &frustum::<T>(),
            A::translation(Vec3::new(lit::<T>(1.9) + x, lit(0.05), lit(0.9))),
        ),
        "ring+rod beside" => rod(0.3, [1.45, 0.45]),
        _ => rod(0.3, [1.35, 0.35]),
    };
    (a, b)
}
fn time<T: Decide + topo::AtRestPolicy + geom_core::Bounds>(what: &str, lane: &str, x: T, n: u32)
where
    T::Finished: topo::FinishedBody<Scalar = T>,
{
    let (a, b) = pair::<T>(what, x);
    let t = std::time::Instant::now();
    let mut said = String::new();
    for _ in 0..n {
        said = match topo::union(&a, &b, Tol::witness()) {
            Ok(r) => format!("built {:?}", r.body().map(|b| b.kind)),
            Err(e) => format!("{e:?}").chars().take(50).collect(),
        };
    }
    println!(
        "{what} | {lane} | {:.2} ms | {said}",
        t.elapsed().as_secs_f64() * 1e3 / f64::from(n)
    );
}
fn main() {
    type S = geom_core::Sym<Interval>;
    for w in [
        "ring+ring linked",
        "ring+ring side by side",
        "ring+ring one in the other",
        "ring+cone across",
        "ring+cone beside",
        "ring+rod beside",
        "ring+rod across",
    ] {
        let only = std::env::var("UT_ONLY").ok();
        if only.as_ref().is_some_and(|only| !w.contains(only.as_str())) {
            continue;
        }
        let runs = std::env::var("UT_RUNS").map_or(1, |n| n.parse().unwrap());
        if runs == 1 {
            time::<f64>(
                w,
                "f64",
                0.0,
                if w.contains("cross") || w.contains("linked") {
                    1
                } else {
                    10
                },
            );
        }
        for h in [1e-6, 1e-3].repeat(runs) {
            geom_core::sym::with_session(
                geom_core::sym::SymBudget {
                    max_degree: 24,
                    max_terms: 4096,
                },
                || {
                    time::<S>(
                        w,
                        &format!("+-{h:e}"),
                        S::param_over(
                            geom_core::sym::ParamSymbol::new(7),
                            Interval::from_bounds(-h, h),
                            -h,
                            h,
                        ),
                        1,
                    )
                },
            );
        }
    }
}
