//! **A rod crossing-tangent to a cone body's side, in every operation
//! and order.** The cone `K` of base radius `1` at `y = 0` and apex
//! `(0, 2, 0)` (half-angle `atan ½`), its seam meridians on `±z`, against
//! a rod of radius `0.2` and length `2` whose axis runs along `z`,
//! tangent to `K`'s side from inside at `(0.5, 1, 0)`: the cone's form is
//! indefinite on the rod's tangent plane there, so the two sides cross
//! there, a crossing tangency, and their section is two lobes through it,
//! one node-joined set. The section value lists the node, and the march
//! now carries its four arcs to it (`geom_brep::ssi::crossing`), where it
//! used to refuse the carry, `NoCarrier::ConeNode`.
//!
//! The join's node pass mints nodes only on cylinder walls
//! (`topo::boolean::node::mint_nodes`, `is_wall`), so it refuses this
//! node, inside both faces, as unbuilt (`NodeUnbuilt`, `NodeWhy::ConeCrossing`,
//! a limit) before the chord join meets the lobes' arcs ending there.
//! Each run's outcome is pinned, so the row goes red the day the join
//! reads a cone face's crossing node
//! (`work/sectcone/the-join-mints-no-node-at-a-cone-faces-crossing-tangency.md`).
//! A refusal that names a broken kernel (`common::op_census::kernel_invariant`)
//! is red whatever the pin says, and a run that builds must be valid at
//! tier 3.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::FRAC_PI_2;
use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
use profile::{ProfileLoop, RawLoop};
use sweep::test_support::finished;
use sweep::{Revolution, revolve};
use topo::AtRestBody;

use crate::common::op_census::kernel_invariant;
use crate::revolve_common::{axis_y, validated};

/// The cone `K`, its seams turned onto `±z`.
fn cone(tol: Tol) -> AtRestBody<f64> {
    let tri = ProfileLoop::polygon([
        Point2::new(0.0, 0.0),
        Point2::new(1.0, 0.0),
        Point2::new(0.0, 2.0),
    ]);
    let body = revolve(&validated(vec![tri]), axis_y(), Revolution::Full, tol)
        .unwrap()
        .body;
    let spin = Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_y(), FRAC_PI_2);
    finished(
        "the cone",
        topo::transform_rigid(&body, &geom_core::test_support::rigid(&spin, tol)).unwrap(),
        tol,
    )
}

/// The rod of radius `r`: revolved about `y`, turned by `2.5` about its
/// axis (its seam clear of the tangency), laid along `z`, and moved so
/// its wall is tangent to `K` at `(0.5, 1, 0)` from inside, its axis `r`
/// in along `K`'s inward normal `−(1, ½, 0)/|·|` there.
fn rod(r: f64, tol: Tol) -> AtRestBody<f64> {
    let rect = ProfileLoop::polygon([
        Point2::new(0.0, -1.0),
        Point2::new(r, -1.0),
        Point2::new(r, 1.0),
        Point2::new(0.0, 1.0),
    ]);
    let body = revolve(&validated(vec![rect]), axis_y(), Revolution::Full, tol)
        .unwrap()
        .body;
    let at = Point3::new(0.5, 1.0, 0.0);
    let out = Vec3::new(1.0, 0.5, 0.0).normalize();
    let turn = Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_y(), 2.5);
    let lay = Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_x(), FRAC_PI_2);
    let to = Affine3::translation((at - out * r) - Point3::origin());
    finished(
        "the rod",
        topo::transform_rigid(
            &body,
            &geom_core::test_support::rigid(&(to * lay * turn), tol),
        )
        .unwrap(),
        tol,
    )
}

/// **The crossing refuses at the node pass, a limit, in every run**
/// (module docs). Red the day any run builds or refuses otherwise; a
/// built body invalid at tier 3, or a refusal naming a broken kernel, is
/// red whatever the pin says.
#[test]
fn a_rod_crossing_a_cones_side_refuses_its_node_unbuilt_in_every_order() {
    let tol = Tol::witness();
    let (k, r) = (cone(tol), rod(0.2, tol));
    for (name, a, b) in [("the cone first", &k, &r), ("the rod first", &r, &k)] {
        for (op, run) in [
            ("∪", topo::union(a, b, tol)),
            ("∩", topo::intersect(a, b, tol)),
            ("∖", topo::subtract(a, b, tol)),
        ] {
            match run {
                Ok(res) => {
                    if let Some(b) = res.body() {
                        topo::validate_geometric(&b.body, tol).unwrap_or_else(|e| {
                            panic!("{name}, {op}: the built body is invalid: {e:?}")
                        });
                    }
                    panic!("{name}, {op}: built, where the pin reads the node unbuilt");
                }
                Err(e) if kernel_invariant(&e) => panic!("{name}, {op}: a defect: {e:?}"),
                Err(e) => assert!(
                    matches!(
                        e,
                        topo::BooleanError::NodeUnbuilt {
                            why: topo::NodeWhy::ConeCrossing,
                            ..
                        }
                    ),
                    "{name}, {op}: {e:?}"
                ),
            }
        }
    }
}
