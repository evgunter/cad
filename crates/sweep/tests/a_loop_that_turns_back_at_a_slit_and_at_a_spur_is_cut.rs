//! **A loop that turns back both ways is cut**: a lump of three wedges and a
//! slab flush with their shared edge, where a hole of the slab's top runs round two
//! lobes on one stretch and out along a slit. It turns back at a spur between the
//! lobes and at the slit's end, and a cut that ends at either asks whether the face goes
//! round it.
#![allow(clippy::unwrap_used, clippy::panic)]

use geom_core::{Point2, Point3, Tol, Vec3};
use profile::test_support::bulge_loop;
use sweep::test_support::{at_rest, extruded, sketch_from_axes};
use topo::{AtRestBody, BooleanError, BooleanResult};

/// The prism on the straight outline `(y, z)` over `x` from `from` to `to`.
fn prism(outline: &[(f64, f64)], (from, to): (f64, f64)) -> AtRestBody<f64> {
    let tol = Tol::witness();
    let across = sketch_from_axes(
        Point3::new(from, 0.0, 0.0),
        Vec3::new(0.0, 1.0, 0.0),
        Vec3::new(0.0, 0.0, 1.0),
        tol,
    );
    let corners = outline.iter().map(|&(y, z)| (Point2::new(y, z), 0.0));
    let made = extruded(across, vec![bulge_loop(corners.collect())], to - from, tol);
    at_rest(&made, tol)
}

/// The body made and its volume.
fn built(what: &str, made: Result<BooleanResult<f64>, BooleanError>) -> (AtRestBody<f64>, f64) {
    let tol = Tol::witness();
    let made = made.unwrap_or_else(|e| panic!("{what}: {e:?}"));
    let body = made.body().unwrap().body.clone();
    assert_eq!(
        topo::validate_geometric(&body, tol),
        Ok(()),
        "{what}: tier 3"
    );
    let read = topo::mass_properties(&body, tol, topo::test_support::pinned_resolution(tol));
    (body, read.unwrap().enclosure.volume)
}

/// **The lump and the slab have their common part in both orders**, `29/96`,
/// and the lump less the slab is what is left.
///
/// Red against: a reading of the loop's half-turns by their sum, where the lump's
/// common part with the slab refuses `SlitFaceGlued` at a tip unread.
#[test]
fn a_lump_and_a_slab_flush_with_its_edge_have_their_common_part() {
    let tol = Tol::witness();
    let slab = prism(
        &[(-1.0, -0.5), (5.0, -0.5), (5.0, 1.0), (-1.0, 1.0)],
        (-1.0, 5.0),
    );
    let wedges = [
        prism(&[(2.0, 1.0), (2.5, 0.5), (2.5, 1.0)], (0.0, 1.0)),
        prism(&[(2.0, 1.0), (1.5, 1.5), (1.5, 0.5)], (0.5, 1.5)),
        prism(&[(2.0, 1.0), (2.75, 0.5), (2.75, 1.25)], (0.5, 1.0)),
    ];
    let [a, b, c] = &wedges;
    let (two, _) = built("two wedges", topo::union(a, b, tol));
    let (lump, whole) = built("the lump", topo::union(&two, c, tol));
    let close = |what: &str, is: f64, want: f64| {
        assert!((is - want).abs() < 1e-9, "{what}: {is} against {want}");
    };
    let part = 29.0 / 96.0;
    let (_, one) = built("lump and slab", topo::intersect(&lump, &slab, tol));
    let (_, other) = built("slab and lump", topo::intersect(&slab, &lump, tol));
    let (_, rest) = built("lump less slab", topo::subtract(&lump, &slab, tol));
    close("lump and slab", one, part);
    close("slab and lump", other, part);
    close("lump less slab", rest, whole - part);
}
