//! **A spline wall is bounded once, and not once a tessellation.** The
//! certified bounds that size and certify a rational wall's mesh cost most
//! of its first tessellation, and depend on the wall's numbers alone. They
//! are counted here where they are formed, since a clock would say it less
//! surely (`geom_brep::patch_bound::chart_sups`).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_brep::patch_bound::chart_sups_formed;
use geom_core::{Point2, Tol};
use mesh::PatchMemo;
use profile::test_support::bulge_loop;
use sweep::test_support::{finished, stacked_at};
use topo::AtRestBody;

/// A loft of three lenses over `0 ≤ z ≤ 1`, `width` across at its middle,
/// centred on `x`: two rational walls and two caps.
fn lens(x: f64, width: f64, tol: Tol) -> AtRestBody<f64> {
    let section = |w: f64| {
        vec![bulge_loop(vec![
            (Point2::new(x + 0.5 * w, 0.0), 0.31),
            (Point2::new(x - 0.5 * w, 0.0), 0.17),
        ])]
    };
    let sections: Vec<sweep::Section> = [1.0, width, 0.8].map(section).into();
    let places = stacked_at(&[0.0, 0.5, 1.0]);
    let loft = sweep::loft_body::<f64>(&sections, &places, &sweep::LoftMatch::InOrder, 2, tol)
        .expect("the lens lofts");
    finished("the lens", loft.body.into_body(), tol)
}

/// Two lenses side by side, the second `width` across, as one body.
fn pair(width: f64, tol: Tol) -> AtRestBody<f64> {
    let both =
        topo::union(&lens(0.0, 1.27, tol), &lens(4.0, width, tol), tol).expect("they are apart");
    let both = (*both.body().expect("two solids").body).clone();
    finished("the pair", both, tol)
}

/// How many walls' bounds `mesh` forms.
fn formed(mesh: impl FnOnce()) -> usize {
    let before = chart_sups_formed();
    mesh();
    chart_sups_formed() - before
}

/// **A second tessellation forms no bound, and an edit forms its own
/// walls'.** The pair has four rational walls. The edited pair is built
/// from its sections again, so no wall of it is a surface value of the
/// first, and two of its walls hold the first's numbers.
///
/// Red where the bounds are held by one tessellation or by one surface
/// value.
#[test]
fn an_edit_bounds_only_the_walls_it_changed() {
    let tol = Tol::witness();
    let body = pair(1.33, tol);
    let mesh = |body: &AtRestBody<f64>, delta: f64| {
        mesh::tessellate(body, delta, tol).expect("the pair meshes")
    };
    assert_eq!(formed(|| drop(mesh(&body, 1e-2))), 4, "the first");
    assert_eq!(formed(|| drop(mesh(&body, 1e-2))), 0, "again");
    assert_eq!(formed(|| drop(mesh(&body, 3e-3))), 0, "at another delta");
    let mut memo = PatchMemo::default();
    let through = |body: &AtRestBody<f64>, memo: &mut PatchMemo| {
        mesh::tessellate_with(body, 1e-2, tol, memo).expect("the pair meshes");
    };
    assert_eq!(formed(|| through(&body, &mut memo)), 0, "through a memo");
    let edited = pair(1.41, tol);
    assert_eq!(formed(|| through(&edited, &mut memo)), 2, "after an edit");
    assert_eq!(
        formed(|| through(&pair(1.33, tol), &mut memo)),
        0,
        "after the edit is undone"
    );
}
