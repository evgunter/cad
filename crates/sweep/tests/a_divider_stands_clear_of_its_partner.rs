//! **A corner is cut where nothing is read beside it.** A corner of half
//! a turn or more is cut at a direction the star chooses
//! (`topo::star::place`), and that direction is no geometry: a plane or
//! an edge within the band of it is a clean crossing, and builds.
//!
//! A box cut across by a plane square to its long edges, but for a tilt
//! of a few ε over its width, crosses each at a vertex where the box's
//! face has a straight corner. The direction square to the edge there
//! lies as few ε off the plane, at the face's width.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Affine3, Point3, Tol, Vec3};
use sweep::test_support::brick;
use topo::AtRestBody;

fn tol() -> Tol {
    Tol::witness()
}

/// The tilts of the plane, in ε over the box's width of 1: under the
/// band, within it at both ends and in the middle, and past it.
const TILTS: [f64; 9] = [-5.0, -1.0, 0.3, 1.0, 2.0, 3.0, 5.0, 9.0, 40.0];

/// The box `[-2, 2] × [-½, ½]²`, long along `x`.
fn beam() -> AtRestBody<f64> {
    finished(brick((-2.0, 2.0), (-0.5, 0.5), (-0.5, 0.5), tol()))
}

/// The box `[0, 4] × [-3, 3]²`, whose face `x = 0` cuts the beam across,
/// turned `k` ε over the beam's width about each axis across it.
fn cutter((k, l): (f64, f64)) -> AtRestBody<f64> {
    let eps = tol().eps();
    let map = Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_z(), k * eps)
        * Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_y(), l * eps);
    let body = brick::<f64>((0.0, 4.0), (-3.0, 3.0), (-3.0, 3.0), tol());
    finished(
        topo::transform_rigid(&body, &geom_core::test_support::rigid(&map, tol())).unwrap(),
    )
}

fn finished(body: topo::Body<f64>) -> AtRestBody<f64> {
    sweep::test_support::finished("a box", body, tol())
}

/// Each tilt about one axis across the beam, the other, and both.
fn tilts() -> impl Iterator<Item = (f64, f64)> {
    TILTS
        .into_iter()
        .flat_map(|k| [(k, 0.0), (0.0, k), (k, -0.5 * k)])
}

/// `body` passes tiers 1–3 at volume `want`.
fn assert_volume(what: &str, body: Option<&AtRestBody<f64>>, want: f64) {
    let body = body.unwrap_or_else(|| panic!("{what}: empty"));
    topo::validate_closed(body).unwrap_or_else(|e| panic!("{what}: tiers 1–2: {e:?}"));
    topo::validate_geometric(body, tol()).unwrap_or_else(|e| panic!("{what}: tier 3: {e:?}"));
    let got = topo::mass_properties(body, tol(), topo::test_support::pinned_resolution(tol()))
        .unwrap_or_else(|e| panic!("{what}: the volume refused {e:?}"))
        .enclosure;
    assert!(
        (got.volume - want).abs() <= got.volume_pad + 1e-12 * want,
        "{what}: volume {:e} against {want:e}",
        got.volume
    );
}

/// The plane through the beam's middle, tilted, splits it in halves: the
/// tilt's wedges cancel about the middle.
#[test]
fn a_box_splits_across_at_any_small_tilt() {
    let beam = beam();
    let eps = tol().eps();
    for (k, l) in tilts() {
        let what = format!("tilted ({k}, {l}) ε");
        let normal = Vec3::new(1.0, k * eps, -l * eps).normalize();
        let plane = topo::test_support::split_plane(Point3::origin(), normal, tol());
        let got = topo::splitting::split(&beam, &plane, tol())
            .unwrap_or_else(|e| panic!("{what}: the split refused: {e:?}"));
        assert_volume(&format!("{what}, above"), got.above.body(), 2.0);
        assert_volume(&format!("{what}, below"), got.below.body(), 2.0);
    }
}

/// The same cut by a box's face, by every operation in both orders.
#[test]
fn a_box_cuts_a_box_across_at_any_small_tilt() {
    let beam = beam();
    for tilt in tilts() {
        let cutter = cutter(tilt);
        let big = 4.0 * 36.0;
        let (a, b) = (&beam, &cutter);
        for (what, got, want) in [
            ("beam ∖ box", topo::subtract(a, b, tol()), 2.0),
            ("box ∖ beam", topo::subtract(b, a, tol()), big - 2.0),
            ("beam ∩ box", topo::intersect(a, b, tol()), 2.0),
            ("box ∩ beam", topo::intersect(b, a, tol()), 2.0),
            ("beam ∪ box", topo::union(a, b, tol()), big + 2.0),
            ("box ∪ beam", topo::union(b, a, tol()), big + 2.0),
        ] {
            let what = format!("tilted {tilt:?} ε, {what}");
            let got = got.unwrap_or_else(|e| panic!("{what} refused: {e:?}"));
            assert_volume(&what, got.body().map(|b| &b.body), want);
        }
    }
}
