//! **A section edge on its two planes' line certifies over the box its
//! chord certifies over** (`geom_brep::planes_segment`), and at a box of no
//! width wherever it does at `f64`. Each row builds with the edge minted as
//! the chord of its ends.

#![allow(clippy::unwrap_used)]

use geom_core::test_support::fixture;
use geom_core::{
    Bounds, Decide, Interval, ParamSymbol, Point3, Real, Sym, SymBudget, SymRetry, SymRules, Tol,
    Vec3,
};
use topo::test_support::{finished, mapped_cube, split_plane};

type Boxed = Sym<Interval>;

/// The parallelepiped that `corner` maps the unit cube to, cut by the plane
/// through `at` along `normal`: the refusal, if it refuses.
fn cut<T>(
    corner: impl Fn(f64, f64, f64) -> Point3<T>,
    at: Point3<T>,
    normal: Vec3<T>,
) -> Result<(), String>
where
    T: topo::AtRestPolicy<Finished = topo::AtRestBody<T>> + Decide + Bounds,
{
    let tol = Tol::witness();
    let body = finished("the box", mapped_cube::<T>(corner, tol), tol);
    topo::split(&body, &split_plane(at, normal, tol), tol)
        .map(drop)
        .map_err(|e| e.to_string())
}

/// `work` on the parameter `0 ± half`, in a session at the drive's dials.
fn over<R>(half: f64, work: impl FnOnce(Boxed) -> R) -> R {
    let budget = SymBudget {
        max_terms: 4096,
        max_degree: 128,
    };
    let run = || {
        let within = Interval::from_bounds(-half, half);
        work(Sym::param_over(ParamSymbol::new(1), within, -half, half))
    };
    geom_core::sym::with_session_retry(budget, SymRules::shipped(), SymRetry::kept_atom(), run).0
}

/// `v` in `T`, component by component.
fn up<T: Decide>(v: Vec3<f64>) -> Vec3<T> {
    v.map(fixture::<T>)
}

/// The box on `edges` from `from`.
fn on<T: Decide>(from: Vec3<f64>, edges: [Vec3<f64>; 3]) -> impl Fn(f64, f64, f64) -> Point3<T> {
    move |u, v, w| Point3::origin() + up(from + edges[0] * u + edges[1] * v + edges[2] * w)
}

/// **A shallow cut builds at a box of no width as it does at `f64`.** Boxes
/// 5 to 10 m long, 26 to 42 m out, cut through their tops at a slope of
/// `3e-5` or `1e-5`. The first is red with the sine between the planes left
/// unasked: their direction is enclosed as widely as the slope is small, so
/// such an edge takes its chord. The other two are red with the foot of a
/// line described again read one way (`geom_brep::edge_line`), which stands
/// the edge's midpoint off its witness by more than the band.
#[test]
fn a_shallow_cut_builds_at_a_zero_width_box() {
    fn built<T>(from: Vec3<f64>, edges: [Vec3<f64>; 3], slope: f64)
    where
        T: topo::AtRestPolicy<Finished = topo::AtRestBody<T>> + Decide + Bounds,
    {
        let normal = edges[0].cross(edges[1]).normalize() + edges[0].normalize() * slope;
        let at = from + edges[2] + edges[0] * 0.3 + edges[1] * 0.3;
        let got = cut::<T>(on(from, edges), Point3::origin() + up(at), up(normal));
        assert_eq!(got, Ok(()), "from {from:?} at {}", T::NAME);
    }
    let v = Vec3::new;
    for (from, edges, slope) in [
        (
            v(-31.6, 27.4, 0.0),
            [v(4.8, -0.3, -0.4), v(0.5, 2.8, -0.4), v(0.0, 0.0, 0.9)],
            3e-5,
        ),
        (
            v(28.7, -0.5, 0.0),
            [v(7.9, -0.8, 0.9), v(0.5, 2.8, -0.2), v(0.0, 0.0, 4.6)],
            3e-5,
        ),
        (
            v(-16.0, -20.0, 0.0),
            [v(9.6, -0.5, -0.4), v(-0.5, 2.6, 0.1), v(0.0, 0.0, 1.5)],
            1e-5,
        ),
    ] {
        built::<f64>(from, edges, slope);
        built::<Interval>(from, edges, slope);
        over(0.0, |_| built::<Boxed>(from, edges, slope));
    }
}

/// **A cut whose slope moves**: a unit box turned in plan, cut at a slope of
/// `0.25 ± 1e-5`.
#[test]
fn a_cut_that_turns_certifies() {
    let v = Vec3::new;
    let edges = [v(1.0, 0.25, 0.0), v(-0.25, 1.0, 0.0), v(0.0, 0.0, 1.0)];
    let at = (edges[0] + edges[1] + edges[2]) * 0.5;
    let got = over(1e-5, |t| {
        let normal = Vec3::new(fixture::<Boxed>(0.25) + t, fixture(0.0), fixture(1.0));
        cut(on(Vec3::zero(), edges), Point3::origin() + up(at), normal)
    });
    assert_eq!(got, Ok(()));
}

/// **A brick whose turn is the parameter, and one whose length is**, cut by
/// a plane that stands still: ten metres wide, turned by `0.4 ± 1e-6`, and
/// fifty wide, `1 ± 1e-6` long. Red with an edge's end read as the distance
/// of its carrier's point from the vertex, which multiplies the edge's
/// length into three coordinates and takes it out again.
#[test]
fn a_brick_moved_by_a_parameter_splits() {
    let brick = |width: f64, lean: f64, turns: bool| {
        over(1e-6, |t| {
            let k = fixture::<Boxed>;
            let (sin, cos, long) = if turns {
                let turn = k(0.4) + t;
                (turn.sin(), turn.cos(), k(1.0))
            } else {
                (k(0.0), k(1.0), k(1.0) + t)
            };
            let corner = |u: f64, v: f64, w: f64| {
                let (x, z) = (k(u) * long, k(w - 1.0));
                Point3::new(x * cos - z * sin, k(v * width), x * sin + z * cos)
            };
            let at = Point3::new(k(0.45), k(0.0), k(-0.2));
            cut(corner, at, Vec3::new(k(lean.sin()), k(0.0), k(lean.cos())))
        })
    };
    assert_eq!(brick(10.0, 0.3, true), Ok(()), "turned");
    assert_eq!(brick(50.0, 1.0, false), Ok(()), "lengthened");
}
