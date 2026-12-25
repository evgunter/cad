//! Review probes: the distance floors asked as values, at `Sym`.
use super::pose::{apart_bounds, end_candidates};
use super::span::Span;
use geom::{Curve3, NurbsCurve3};
use geom_core::sym::{ParamSymbol, SymRetry, with_session_retry};
use geom_core::{Band, Interval, Margin, Point3, Real, Size, Sym, SymBudget, SymRules, Vec3};
use std::time::Instant;

type S = Sym<Interval>;
fn c(x: f64) -> S {
    S::from_f64(x)
}
fn band() -> Band {
    Band::new(1e-9, 1e-8).unwrap()
}
fn session(f: impl FnOnce(&dyn Fn(u32, f64) -> S)) {
    let budget = SymBudget {
        max_terms: 4096,
        max_degree: 128,
    };
    let _ = with_session_retry(budget, SymRules::shipped(), SymRetry::kept_atom(), || {
        f(&|id, x| Sym::param_over(ParamSymbol::new(id.into()), Interval::from_f64(x), x, x))
    });
}
fn ask(what: &str, m: S) {
    for bound in [true, false] {
        let t = Instant::now();
        println!("{what}: asking, bound {bound}");
        let m = Margin::of(m);
        let at = geom_core::test_support::StandIn::Reading;
        let got = if bound {
            geom_core::k_stats::decide(at, m.hull_bound(), band()).ok()
        } else {
            geom_core::k_stats::decide(at, m, band()).ok()
        };
        println!("{what}: bound {bound} {got:?} {:?}", t.elapsed());
    }
}
fn bezier(points: Vec<Point3<S>>) -> Curve3<S> {
    let knots = geom_core::spline::KnotVector::bezier(points.len() - 1, (0.0, 1.0)).unwrap();
    let knots = geom_core::spline::Knots::from(knots);
    let n = points.len();
    Curve3::Nurbs(std::sync::Arc::new(
        NurbsCurve3::new(knots.fixture_at(c), points, vec![c(1.0); n]).unwrap(),
    ))
}
fn n() -> usize {
    std::env::var("PROBE_N").unwrap().parse().unwrap()
}

/// `n` lines, or with `PROBE_ARC` arcs or splines, round a plate whose
/// corners stand on a circle of a parameter's radius, and its convex cover
/// asked for its own first corner (`topo`'s `holds_points`).
#[test]
#[ignore = "review probe"]
fn plate() {
    let kind = std::env::var("PROBE_ARC").unwrap_or_default();
    session(|p| {
        let (r, x, tilt) = (p(1, 1.25), p(2, 0.3), p(3, 0.4));
        let (ex, ey) = if kind.contains("tilt") {
            (
                Vec3::new(tilt.cos(), c(0.0), tilt.sin()),
                Vec3::new(c(0.0), c(1.0), c(0.0)),
            )
        } else {
            (
                Vec3::new(c(1.0), c(0.0), c(0.0)),
                Vec3::new(c(0.0), c(1.0), c(0.0)),
            )
        };
        let o = Point3::new(x, c(0.0), c(0.0));
        let at = |k: f64, s: S| {
            let a = k / n() as f64 * core::f64::consts::TAU;
            if kind.contains("own") {
                // Every corner by two parameters of its own.
                let id = 100 + 4 * (2.0 * (k % n() as f64)) as u32;
                return o + ex * p(id, 1.25 * a.cos()) + ey * p(id + 1, 1.25 * a.sin());
            }
            o + ex * (r * s * c(a.cos())) + ey * (r * s * c(a.sin()))
        };
        let mut cover: Option<geom::cover::Cover<S>> = None;
        for k in 0..n() {
            let k = k as f64;
            let ends = (at(k, c(1.0)), at(k + 1.0, c(1.0)));
            let (carrier, span) = if kind.contains("spline") {
                (
                    bezier(vec![ends.0, at(k + 0.5, c(1.2)), ends.1]),
                    (0.0, 1.0),
                )
            } else {
                let d = core::f64::consts::TAU / n() as f64;
                (
                    Curve3::circle(o, ex.cross(ey), Size::fixture(r), ex),
                    (k * d, (k + 1.0) * d),
                )
            };
            let window = geom::cover::ParamWindow::new(c(span.0), c(span.1));
            let one = crate::session_box::edge_cover(&carrier, window, ends)
                .ok()
                .unwrap();
            cover = Some(match cover {
                None => one,
                Some(had) => had.hull(one),
            });
        }
        let cover = cover.unwrap().convex();
        let q = at(0.0, c(1.0));
        let (near, far) = cover.distance_range(&geom::cover::Site::Point(q));
        let scale = (q - Point3::origin()).norm() + far;
        ask(
            "plate",
            geom_core::running::distance_toward_zero(near, scale),
        );
    });
}

/// The public door on two arcs in a frame two parameters turn, that cross
/// inside both. Measured in a debug build: 100 s, and 35 s with
/// [`super::pose::spans_apart`]'s gaps asked as bounds (a planted toggle).
#[test]
#[ignore = "review probe"]
fn door() {
    session(|p| {
        let (r, s, x, tilt) = (p(1, 1.25), p(2, 0.75), p(3, 0.3), p(4, 0.4));
        let (u, v) = (p(5, 0.7), p(6, 0.35));
        let unit = |x, y, z| Vec3::new(c(x), c(y), c(z));
        let (ex, ey, ez) = (
            unit(1.0, 0.0, 0.0),
            unit(0.0, 1.0, 0.0),
            unit(0.0, 0.0, 1.0),
        );
        let x1 = ex * u.cos() + ey * u.sin();
        let ey = ey * u.cos() - ex * u.sin();
        let (ex, ez) = (x1 * v.cos() + ez * v.sin(), ez * v.cos() - x1 * v.sin());
        let o = Point3::new(x, c(0.0), c(0.0));
        let a = Curve3::circle(o, ez, Size::fixture(r), ex);
        let axis = ey * tilt.cos() + ez * tilt.sin();
        let b = Curve3::circle(o + ex * (r + s), axis, Size::fixture(s), -ex);
        let span = (c(-0.5), c(1.0));
        let (a, b) = (Span::new(&a, span), Span::new(&b, span));
        let t = Instant::now();
        println!("door: asking");
        let met = super::meet(&a, &b, band());
        println!("door: {:?} ok {}", t.elapsed(), met.is_ok());
    });
}

/// Two arcs that share an end, `PROBE_N` how they lie: 0 in one plane, 1 on
/// two planes, 2 a line and an arc.
#[test]
#[ignore = "review probe"]
fn arcs() {
    session(|p| {
        let (r, s, x, tilt) = (p(1, 1.25), p(2, 0.75), p(3, 0.3), p(4, 0.4));
        let (ex, ey, ez) = (
            Vec3::new(c(1.0), c(0.0), c(0.0)),
            Vec3::new(c(0.0), c(1.0), c(0.0)),
            Vec3::new(c(0.0), c(0.0), c(1.0)),
        );
        let o = Point3::new(x, c(0.0), c(0.0));
        // Both circles in a frame two parameters turn.
        let (ex, ey, ez) = if n() == 2 {
            let (u, v) = (p(5, 0.7), p(6, 0.35));
            let x1 = ex * u.cos() + ey * u.sin();
            let y1 = ey * u.cos() - ex * u.sin();
            (x1 * v.cos() + ez * v.sin(), y1, ez * v.cos() - x1 * v.sin())
        } else {
            (ex, ey, ez)
        };
        let a = Curve3::circle(o, ez, Size::fixture(r), ex);
        let (axis, seam) = if n() == 0 {
            (ez, -ex)
        } else {
            (ey * tilt.cos() + ez * tilt.sin(), -ex)
        };
        // From `a`'s start, on along `x`.
        let b = Curve3::circle(o + ex * (r + s), axis, Size::fixture(s), seam);
        let (a, b) = (
            Span::new(&a, (c(0.0), c(1.0))),
            Span::new(&b, (c(0.0), c(1.0))),
        );
        let ends = end_candidates(&a, &b, band());
        for (i, gap) in apart_bounds((&a, ez), (&b, axis), &ends)
            .into_iter()
            .enumerate()
        {
            ask(&format!("arcs bound {i}"), gap);
        }
    });
}
