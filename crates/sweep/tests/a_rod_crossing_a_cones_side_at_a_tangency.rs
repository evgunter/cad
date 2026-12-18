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
//! (`topo::boolean::node::mint_nodes`, `is_wall`), so no vertex stands at
//! this node, and the chord join refuses the lobes' chords as crossing
//! their components' seats, in every run, naming one face
//! (`JoinError::SectionInvariant`, which a ladder reads as an abort).
//! Each run's outcome is pinned, so the row goes red the day the join
//! reads a cone face's crossing node
//! (`work/sectcone/the-join-mints-no-node-at-a-cone-faces-crossing-tangency.md`).
//! A desync or a broken invariant other than that one is red whatever the
//! pin says, and a run that builds must be valid at tier 3.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::FRAC_PI_2;
use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
use profile::{ProfileLoop, RawLoop};
use sweep::test_support::finished;
use sweep::{Revolution, revolve};
use topo::AtRestBody;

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

/// The chord join's refusal, naming the face `2v1` with the cone first
/// and `3v1` with the rod first.
fn refused_on(face: &str) -> String {
    format!(
        "Join(BooleanJoin(SectionInvariant {{ face: FaceKey({face}), what: \"a carried chord \
         would cross its component's seat\" }}))"
    )
}

/// **The crossing's lobes refuse at the chord join, typed, in every run**
/// (module docs). Red the day any run builds or refuses otherwise; a
/// built body invalid at tier 3 is red whatever the pin says.
#[test]
fn a_rod_crossing_a_cones_side_refuses_at_the_chord_join_in_every_order() {
    let tol = Tol::witness();
    let (k, r) = (cone(tol), rod(0.2, tol));
    let mut got = Vec::new();
    for (name, a, b) in [("the cone first", &k, &r), ("the rod first", &r, &k)] {
        for (op, run) in [
            ("∪", topo::union(a, b, tol)),
            ("∩", topo::intersect(a, b, tol)),
            ("∖", topo::subtract(a, b, tol)),
        ] {
            got.push(match run {
                Ok(res) => {
                    if let Some(b) = res.body() {
                        topo::validate_geometric(&b.body, tol).unwrap_or_else(|e| {
                            panic!("{name}, {op}: the built body is invalid: {e:?}")
                        });
                    }
                    "built".to_owned()
                }
                Err(
                    e @ (topo::BooleanError::JoinDesync { .. }
                    | topo::BooleanError::ClassificationInvariant { .. }),
                ) => panic!("{name}, {op}: a defect: {e:?}"),
                Err(e) => format!("{e:?}"),
            });
        }
    }
    let (cone_first, rod_first) = (refused_on("2v1"), refused_on("3v1"));
    let pinned = [
        &cone_first,
        &cone_first,
        &cone_first,
        &rod_first,
        &rod_first,
        &rod_first,
    ];
    assert_eq!(got.iter().collect::<Vec<_>>(), pinned, "each run's outcome");
}

// -------------------------------------------------------------------
// Review probe (not for merge): other crossing poses through the join
// -------------------------------------------------------------------

/// A rod of radius `r` and length `2`, laid along `z` about `centre`,
/// then moved by `after`.
fn review_rod(r: f64, centre: Point3<f64>, after: Affine3<f64>, tol: Tol) -> AtRestBody<f64> {
    let rect = ProfileLoop::polygon([
        Point2::new(0.0, -1.0),
        Point2::new(r, -1.0),
        Point2::new(r, 1.0),
        Point2::new(0.0, 1.0),
    ]);
    let body = revolve(&validated(vec![rect]), axis_y(), Revolution::Full, tol)
        .unwrap()
        .body;
    let turn = Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_y(), 1.2);
    let lay = Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_x(), FRAC_PI_2);
    let to = Affine3::translation(centre - Point3::origin());
    finished(
        "the rod",
        topo::transform_rigid(
            &body,
            &geom_core::test_support::rigid(&(after * to * lay * turn), tol),
        )
        .unwrap(),
        tol,
    )
}

fn review_outcomes(k: &AtRestBody<f64>, r: &AtRestBody<f64>, tol: Tol) -> Vec<String> {
    let mut got = Vec::new();
    for (name, a, b) in [("cone first", k, r), ("rod first", r, k)] {
        for (op, run) in [
            ("union", topo::union(a, b, tol)),
            ("intersect", topo::intersect(a, b, tol)),
            ("subtract", topo::subtract(a, b, tol)),
        ] {
            let out = match run {
                Ok(res) => match res.body() {
                    Some(b) => match topo::validate_geometric(&b.body, tol) {
                        Ok(_) => "built, valid at tier 3".to_owned(),
                        Err(e) => format!("BUILT INVALID: {e:?}"),
                    },
                    None => "built, no body".to_owned(),
                },
                Err(e) => format!("{e:?}"),
            };
            got.push(format!("{name}, {op}: {out}"));
        }
    }
    got
}

/// Review probe: the rod grazing both sides of the cone, two crossings
/// at `(±0.4, 1.2, 0)`. Always red: the panic carries the outcomes.
#[test]
fn review_measure_a_rod_grazing_both_sides() {
    let tol = Tol::witness();
    let r = 1.0 / 5.0_f64.sqrt();
    let rod = review_rod(r, Point3::new(0.0, 1.0, 0.0), Affine3::identity(), tol);
    let got = review_outcomes(&cone(tol), &rod, tol);
    panic!("MEASURE {got:#?}");
}

/// Review probe: the pinned pose's rod turned `0.5` about the cone's
/// normal at the tangency, its axis oblique to the generator. Always
/// red: the panic carries the outcomes.
#[test]
fn review_measure_an_oblique_rod_crossing_the_side() {
    let tol = Tol::witness();
    let at = Point3::new(0.5, 1.0, 0.0);
    let out = Vec3::new(1.0, 0.5, 0.0).normalize();
    let rod = review_rod(
        0.2,
        at - out * 0.2,
        Affine3::rotation_about_axis(at, out, 0.5),
        tol,
    );
    let got = review_outcomes(&cone(tol), &rod, tol);
    panic!("MEASURE {got:#?}");
}
