//! **Review rows of PR 10183, never merge as they stand**: poses that a
//! section edge drawn as its ends' chord builds, and the two planes' line
//! refuses. Red at `a51acf648`; green with `chord_join`'s `planes_chord`
//! answering `Ok(None)`, as at `e7250fe8f`.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::test_support::fixture;
use geom_core::{
    Bounds, Decide, Interval, ParamSymbol, Point3, Sym, SymBudget, SymRetry, SymRules, Tol, Vec3,
};
use topo::test_support::{finished, mapped_cube, split_plane};

/// The parallelepiped on `edges` from `corner`, cut by the plane through
/// `at` along `normal`.
fn cut<T: topo::AtRestPolicy<Finished = topo::AtRestBody<T>> + Decide + Bounds>(
    (corner, edges): (Vec3<f64>, [Vec3<f64>; 3]),
    at: Vec3<f64>,
    normal: Vec3<T>,
) -> Result<(), String> {
    let tol = Tol::witness();
    let up = |p: Vec3<f64>| Point3::origin() + p.map(fixture::<T>);
    let body = mapped_cube::<T>(
        |u, v, w| up(corner + edges[0] * u + edges[1] * v + edges[2] * w),
        tol,
    );
    topo::split(
        &finished("the box", body, tol),
        &split_plane(up(at), normal, tol),
        tol,
    )
    .map(drop)
    .map_err(|e| e.to_string())
}

/// `work` in a session at the drive's dials (`SymbolicDials::default`).
fn driven<R>(work: impl FnOnce() -> R) -> R {
    let budget = SymBudget {
        max_terms: 4096,
        max_degree: 128,
    };
    geom_core::sym::with_session_retry(budget, SymRules::shipped(), SymRetry::kept_atom(), work).0
}

/// **A shallow cut is decided at a zero-width box as it is at `f64`**
/// (ERROR-DESIGN E6: a zero-width replay records what the witness
/// recorded). A box five metres long, 42 m out, cut through its top at a
/// slope of `3e-5`. The enclosure of `n₁ × n₂` over its length widens by the
/// slope's inverse, so `edge_line_holds` straddles, and no narrower box
/// answers.
#[test]
fn a_shallow_cut_builds_at_a_zero_width_box() {
    let v = Vec3::new;
    let corner = v(-31.6, 27.4, 0.0);
    let edges = [v(4.8, -0.3, -0.4), v(0.5, 2.8, -0.4), v(0.0, 0.0, 0.9)];
    let normal = edges[0].cross(edges[1]).normalize() + edges[0].normalize() * 3e-5;
    let at = corner + edges[2] + edges[0] * 0.3 + edges[1] * 0.3;
    let shape = (corner, edges);
    assert_eq!(cut::<f64>(shape, at, normal), Ok(()), "at f64");
    let point = normal.map(fixture::<Interval>);
    assert_eq!(cut(shape, at, point), Ok(()), "at Interval");
    let point = driven(|| cut(shape, at, normal.map(fixture::<Sym<Interval>>)));
    assert_eq!(point, Ok(()), "at Sym<Interval>");
}

/// **A cut whose slope moves certifies over the box its chords certify
/// over.** A unit box turned in plan, cut at a slope of `0.25 ± 1e-5`.
#[test]
fn a_cut_that_turns_certifies_over_the_box_its_chords_do() {
    let v = Vec3::new;
    let edges = [v(1.0, 0.25, 0.0), v(-0.25, 1.0, 0.0), v(0.0, 0.0, 1.0)];
    let at = (edges[0] + edges[1] + edges[2]) * 0.5;
    let half = 1e-5;
    let got = driven(|| {
        let slope = Sym::param_over(
            ParamSymbol::new(0x10183),
            Interval::from_bounds(-half, half),
            -half,
            half,
        );
        let f = fixture::<Sym<Interval>>;
        let normal = Vec3::new(f(0.25) + slope, f(0.0), f(1.0));
        cut((Vec3::zero(), edges), at, normal)
    });
    assert_eq!(got, Ok(()));
}
