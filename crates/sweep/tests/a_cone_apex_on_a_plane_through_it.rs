//! **A Boolean whose planar face passes through a cone's apex reads the
//! apex as the cone's rulings.** The cone of height 1 about `y`, apex at
//! `(0, 1, 0)`, base radius `tan α` on `y = 0`, its apex reached by one
//! wrap edge (`common::wrap_tip::one_wrap_edge`), so the face's one
//! corner there is its whole turn round the apex. Against the half-space
//! bounded by a plane through the apex, the apex pierces the plane face:
//! the pierce subdivides the turn where the plane's side along the
//! rulings turns (`boolean::sectors::build_sectors`), and a transition
//! sub-sector's germ is the section ruling inside it
//! (`chord_join::apex_section_ruling`). Each op, either way round, holds
//! the cone over its part of the base disc, passes tier 3 and tier 3′
//! over the contacts it records, and
//! places a lattice of points as the analytic region does:
//!
//! - planes holding the axis, one square to the wrap edge's plane and
//!   one holding the wrap edge, which is then a section ruling;
//! - tilted planes, among them the one whose base chord is shorter than
//!   the ruling to its end at 30°, where a rim crossing's nearest site
//!   facing it lies on the other ruling (`boolean::join`'s `facing`);
//! - the same planes against the cone `sweep::revolve` builds, whose seam
//!   meridian runs to the apex;
//! - planes meeting the cone at its apex alone, either side;
//! - wedges of the cone revolved a quarter turn and over a half turn,
//!   whose apex is a corner of the cone face and of the two planar faces
//!   the revolve leaves, against planes holding the axis and tilted off
//!   it.
//!
//! A box whose face holds the apex, cutting the cone's one face along
//! two rulings, leaves a face pinched at the apex, two lobes meeting
//! only there, which builds at its closed form. A cylinder wall
//! resting on the apex refuses `CurvedBooleanUnsupported` on the
//! cylinder: the pierce at an apex reads a plane only.
//!
//! A plane tangent to the cone along a ruling is a tangency between
//! distinct carriers, and an undeclared one refuses typed at the
//! ruling's rim end (`CurvedBooleanUnsupported`), never building. The
//! apex against another solid's vertex is pinned in
//! `a_cone_apex_meets_a_vertex`. A vertex near a needle cone's axis, off its apex, refuses
//! `VertexNearConeAxis` by name.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::common::membership::{self, Region};
use crate::common::wrap_tip::{NORTH, one_wrap_edge};
use core::f64::consts::PI;
use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
use sweep::Revolution;
use sweep::test_support::{finished, revolved_about_y};
use topo::{AtRestBody, BooleanError, BooleanResult, intersect, subtract, union};

fn tol() -> Tol {
    Tol::witness()
}

/// The cone of half-angle `alpha` (degrees), height 1, apex at `NORTH`.
fn cone(alpha: f64) -> topo::Body<f64> {
    let r = alpha.to_radians().tan();
    revolved_about_y(
        vec![
            (Point2::new(0.0, 0.0), 0.0),
            (Point2::new(r, 0.0), 0.0),
            (Point2::new(0.0, 1.0), 0.0),
        ],
        Revolution::Full,
        tol(),
    )
}

/// [`cone`] with its apex reached by one wrap edge.
fn tipped(alpha: f64) -> AtRestBody<f64> {
    finished("the tipped cone", one_wrap_edge(cone(alpha), true).0, tol())
}

/// The cone's region, its base radius `r`.
fn the_cone(r: f64) -> Region {
    Box::new(move |p: Point3<f64>| (r * (1.0 - p.y) - p.x.hypot(p.z)).min(p.y).min(1.0 - p.y))
}

/// The turn taking `+x` onto the unit `n`, about the origin.
fn turn_onto(n: Vec3<f64>) -> Affine3<f64> {
    let x = Vec3::new(1.0, 0.0, 0.0);
    if x.cross(n).norm() < 1e-15 {
        Affine3::rotation_about_axis(
            Point3::origin(),
            Vec3::new(0.0, 0.0, 1.0),
            PI * (1.0 - n.x) / 2.0,
        )
    } else {
        Affine3::rotation_about_axis(
            Point3::origin(),
            x.cross(n).normalize(),
            x.dot(n).clamp(-1.0, 1.0).acos(),
        )
    }
}

/// The half-space `n·(p − NORTH) > 0`, as the cube of side 8 with a face
/// on its plane, the apex at that face's centre.
fn half_space(n: Vec3<f64>) -> AtRestBody<f64> {
    let n = n.normalize();
    let b = topo::test_support::brick((0.0, 8.0), (-4.0, 4.0), (-4.0, 4.0), tol());
    let m = Affine3::translation(NORTH - Point3::origin()) * turn_onto(n);
    let moved = topo::transform_rigid(&b, &geom_core::test_support::rigid(&m, tol())).unwrap();
    finished("the half-space", moved, tol())
}

/// The half-space's region: [`half_space`]'s cube, its sides along `n`
/// and the turned `y` and `z`.
fn the_half_space(n: Vec3<f64>) -> Region {
    let n = n.normalize();
    let turn = turn_onto(n);
    let (u, v) = (
        turn.transform_vec(Vec3::new(0.0, 1.0, 0.0)),
        turn.transform_vec(Vec3::new(0.0, 0.0, 1.0)),
    );
    Box::new(move |p: Point3<f64>| {
        let q = p - NORTH;
        let along = n.dot(q);
        along
            .min(8.0 - along)
            .min(4.0 - u.dot(q).abs())
            .min(4.0 - v.dot(q).abs())
    })
}

/// The volume of the cone of base radius `r` on the side
/// `n·(p − NORTH) > 0` of a plane through its apex: the cone over that
/// side's part of its base disc, a third of its area.
fn cone_beyond(r: f64, n: Vec3<f64>) -> f64 {
    // On the base, `n·(q − NORTH) = n_x x + n_z z − n_y`: the side is the
    // disc's part beyond the line at signed distance `n_y / |n_xz|`.
    let m = n.x.hypot(n.z);
    let disc = PI * r * r;
    if m < 1e-15 {
        return if n.y < 0.0 { disc / 3.0 } else { 0.0 };
    }
    let d = n.y / m;
    let segment = if d >= r {
        0.0
    } else if d <= -r {
        disc
    } else {
        r * r * (d / r).acos() - d * (r * r - d * d).sqrt()
    };
    segment / 3.0
}

/// Holds the six ops of `c` and `h` to their closed forms and regions,
/// `share` the volume of the cone in the half-space.
fn six(what: &str, (c, r): (&AtRestBody<f64>, f64), (h, n): (&AtRestBody<f64>, Vec3<f64>)) {
    let (vc, vh) = (PI * r * r / 3.0, 512.0);
    let share = cone_beyond(r, n);
    let lattice = (
        Point3::new(-r - 0.25, -0.25, -r - 0.25),
        Point3::new(r + 0.25, 1.25, r + 0.25),
    );
    let both = move || -> Region {
        let (c, h) = (the_cone(r), the_half_space(n));
        Box::new(move |p| c(p).min(h(p)))
    };
    let either = move || -> Region {
        let (c, h) = (the_cone(r), the_half_space(n));
        Box::new(move |p| c(p).max(h(p)))
    };
    let c_less = move || -> Region {
        let (c, h) = (the_cone(r), the_half_space(n));
        Box::new(move |p| c(p).min(-h(p)))
    };
    let h_less = move || -> Region {
        let (c, h) = (the_cone(r), the_half_space(n));
        Box::new(move |p| h(p).min(-c(p)))
    };
    for (op, result, want, region) in [
        ("c ∩ h", intersect(c, h, tol()), share, both()),
        ("h ∩ c", intersect(h, c, tol()), share, both()),
        ("c ∪ h", union(c, h, tol()), vc + vh - share, either()),
        ("h ∪ c", union(h, c, tol()), vc + vh - share, either()),
        ("c ∖ h", subtract(c, h, tol()), vc - share, c_less()),
        ("h ∖ c", subtract(h, c, tol()), vh - share, h_less()),
    ] {
        let what = format!("{what}, {op}");
        match result {
            Ok(BooleanResult::Body(b)) => {
                membership::holds_short_of_tier_3_prime(&what, &b.body, want, &region, lattice, 7);
                // A solid touching the other's face at the apex alone is a
                // contact the result records.
                assert_eq!(
                    topo::validate_pseudomanifold(&b.body, b.contacts(), tol()),
                    Ok(()),
                    "{what}: tier 3′ over the result's contacts"
                );
            }
            Ok(BooleanResult::Empty) => assert!(want.abs() < 1e-12, "{what}: empty, not {want}"),
            Err(e) => panic!("{what}: {e:?}"),
        }
    }
}

/// **Planes holding the axis**, square to the wrap edge's plane and
/// holding the wrap edge, each either way round: each side half the
/// cone.
#[test]
fn a_plane_holding_the_axis_cuts_each_tipped_cone_at_its_closed_form() {
    for alpha in [30.0, 45.0, 60.0] {
        let c = tipped(alpha);
        let r = alpha.to_radians().tan();
        for n in [
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::new(-1.0, 0.0, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
            Vec3::new(0.0, 0.0, -1.0),
        ] {
            six(&format!("{alpha}°, n {n:?}"), (&c, r), (&half_space(n), n));
        }
    }
}

/// **Tilted planes through the apex**, among them `(1, 0.3, 0)` at 30°,
/// whose base chord is shorter than the rulings to its ends.
#[test]
fn a_tilted_plane_through_the_apex_cuts_each_tipped_cone_at_its_closed_form() {
    for alpha in [30.0, 45.0, 60.0] {
        let c = tipped(alpha);
        let r = alpha.to_radians().tan();
        for n in [
            Vec3::new(1.0, 0.3, 0.2),
            Vec3::new(-0.4, 0.25, 1.0),
            Vec3::new(1.0, 0.3, 0.0),
            Vec3::new(-1.0, -0.3, 0.1),
        ] {
            six(&format!("{alpha}°, n {n:?}"), (&c, r), (&half_space(n), n));
        }
    }
}

/// [`cone`] as `sweep::revolve` builds it, the form a user gets: its
/// seam meridian runs to the apex, which is a corner of the face on
/// either side of it (`revolve_common::needle`).
fn revolved(alpha: f64) -> AtRestBody<f64> {
    crate::revolve_common::needle(alpha, None, tol())
}

/// **Planes holding the axis cut the revolved cone** as they cut the
/// tipped one: [`a_plane_holding_the_axis_cuts_each_tipped_cone_at_its_closed_form`]
/// on [`revolved`].
#[test]
fn a_plane_holding_the_axis_cuts_each_revolved_cone_at_its_closed_form() {
    for alpha in [30.0, 45.0, 60.0] {
        let c = revolved(alpha);
        let r = alpha.to_radians().tan();
        for n in [
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::new(-1.0, 0.0, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
            Vec3::new(0.0, 0.0, -1.0),
        ] {
            six(&format!("{alpha}°, n {n:?}"), (&c, r), (&half_space(n), n));
        }
    }
}

/// **Tilted planes through the apex cut the revolved cone** as they cut
/// the tipped one: [`a_tilted_plane_through_the_apex_cuts_each_tipped_cone_at_its_closed_form`]
/// on [`revolved`].
#[test]
fn a_tilted_plane_through_the_apex_cuts_each_revolved_cone_at_its_closed_form() {
    for alpha in [30.0, 45.0, 60.0] {
        let c = revolved(alpha);
        let r = alpha.to_radians().tan();
        for n in [
            Vec3::new(1.0, 0.3, 0.2),
            Vec3::new(-0.4, 0.25, 1.0),
            Vec3::new(1.0, 0.3, 0.0),
            Vec3::new(-1.0, -0.3, 0.1),
        ] {
            six(&format!("{alpha}°, n {n:?}"), (&c, r), (&half_space(n), n));
        }
    }
}

/// **A cut along two rulings through the apex leaves a face pinched
/// there, measured**: the box `[−0.3, 0] × [0.95, 1.2] × [−0.3, 0.3]`,
/// its face `x = 0` through the apex, cuts the cone's one face along the
/// two rulings in that plane, leaving one face whose loop is two lobes
/// meeting only at the apex: the whole turn the cone's seam closes, less
/// the notch the box takes of its tip. `c ∪ b`, `b ∪ c` and `c ∖ b`
/// build, on the tipped cone and on the revolved one, at their closed
/// forms (the box holding half the cone's tip of height `0.05`) and
/// their regions, with tier 3′ over the contacts each records, and mesh
/// watertight.
#[test]
fn a_cut_along_two_rulings_through_the_apex_measures_the_pinched_face() {
    let (lo, hi) = (Point3::new(-0.3, 0.95, -0.3), Point3::new(0.0, 1.2, 0.3));
    let b = finished(
        "the box",
        topo::test_support::brick::<f64>((lo.x, hi.x), (lo.y, hi.y), (lo.z, hi.z), tol()),
        tol(),
    );
    let vb = (hi.x - lo.x) * (hi.y - lo.y) * (hi.z - lo.z);
    let the_box = move || -> Region {
        Box::new(move |p: Point3<f64>| {
            (p.x - lo.x)
                .min(hi.x - p.x)
                .min(p.y - lo.y)
                .min(hi.y - p.y)
                .min(p.z - lo.z)
                .min(hi.z - p.z)
        })
    };
    for alpha in [15.0f64, 30.0, 45.0] {
        let r = alpha.to_radians().tan();
        let vc = PI * r * r / 3.0;
        let h = 1.0 - lo.y;
        let tip = PI * (h * r).powi(2) * h / 6.0;
        let lattice = (
            Point3::new(-r - 0.25, -0.25, -r - 0.25),
            Point3::new(r + 0.25, 1.25, r + 0.25),
        );
        let either = move || -> Region {
            let (c, b) = (the_cone(r), the_box());
            Box::new(move |p| c(p).max(b(p)))
        };
        let c_less = move || -> Region {
            let (c, b) = (the_cone(r), the_box());
            Box::new(move |p| c(p).min(-b(p)))
        };
        for (form, t) in [("tipped", tipped(alpha)), ("revolved", revolved(alpha))] {
            for (op, result, want, region) in [
                ("t ∪ b", union(&t, &b, tol()), vc + vb - tip, either()),
                ("b ∪ t", union(&b, &t, tol()), vc + vb - tip, either()),
                ("t ∖ b", subtract(&t, &b, tol()), vc - tip, c_less()),
            ] {
                let what = format!("{alpha}°, {form}, {op}");
                match result {
                    Ok(BooleanResult::Body(body)) => {
                        membership::holds_short_of_tier_3_prime(
                            &what, &body.body, want, &region, lattice, 7,
                        );
                        assert_eq!(
                            topo::validate_pseudomanifold(&body.body, body.contacts(), tol()),
                            Ok(()),
                            "{what}: tier 3′ over the result's contacts"
                        );
                        let m = mesh::tessellate(&body.body, 5e-3, tol())
                            .unwrap_or_else(|e| panic!("{what}: tessellate: {e:?}"));
                        mesh::validate::check_mesh(&m)
                            .unwrap_or_else(|e| panic!("{what}: mesh {e:?}"));
                    }
                    other => panic!("{what}: {other:?}"),
                }
            }
        }
    }
}

/// **A wedge of the cone cut along two rulings through its apex keeps
/// two apex vertices, and refuses**: the cone of radius and height 1
/// revolved through `5.5`, its apex a vertex of its cone face and of
/// the two planar faces the revolve leaves, less the box
/// `[−0.3, 0] × [0.95, 1.2] × [−0.3, 0.3]`. What remains of the tip is
/// two wedges touching along the axis, and the cone face's loop passes
/// the apex point at two DISTINCT vertices, one per wedge: no face
/// pinched at one vertex, and props refuses it by name
/// (`geom_brep::ConeFaceRead::ApexVertices`) at the gate. The union fills the gap
/// and builds at its closed form, its region, tier 3′ and a watertight
/// mesh, and is embedded: a cell in the gap between the cone face's two
/// sectors, along the ruling that ends one of them, is read empty though
/// that sector's other ruling has it on its face side.
#[test]
fn a_wedge_cut_along_two_rulings_through_its_apex_refuses_two_apex_vertices() {
    let theta = 5.5f64;
    let w = finished(
        "the wedge",
        revolved_about_y(
            vec![
                (Point2::new(0.0, 0.0), 0.0),
                (Point2::new(1.0, 0.0), 0.0),
                (Point2::new(0.0, 1.0), 0.0),
            ],
            Revolution::Partial(theta),
            tol(),
        ),
        tol(),
    );
    let (lo, hi) = (Point3::new(-0.3, 0.95, -0.3), Point3::new(0.0, 1.2, 0.3));
    let b = finished(
        "the box",
        topo::test_support::brick::<f64>((lo.x, hi.x), (lo.y, hi.y), (lo.z, hi.z), tol()),
        tol(),
    );
    match subtract(&w, &b, tol()) {
        Err(e @ BooleanError::ResultInvalid { .. }) => assert!(
            format!("{e:?}").contains(geom_brep::ConeFaceRead::ApexVertices.key()),
            "w ∖ b: {e:?}"
        ),
        other => panic!("w ∖ b: refuses two apex vertices, not {other:?}"),
    }
    // The revolve sweeps from `+x` toward `−z`: azimuths in the plane
    // `(X, Y) = (x, −z)`; past a half turn the wedge is the union of
    // the half-planes its two sides bound.
    let region = move |p: Point3<f64>| {
        let (start, end) = (-p.z, theta.sin() * p.x + theta.cos() * p.z);
        let wedge = (1.0 - p.y - p.x.hypot(p.z)).min(p.y).min(start.max(end));
        let the_box = (p.x - lo.x)
            .min(hi.x - p.x)
            .min(p.y - lo.y)
            .min(hi.y - p.y)
            .min(p.z - lo.z)
            .min(hi.z - p.z);
        wedge.max(the_box)
    };
    let h = 1.0 - lo.y;
    let want = PI / 3.0 * theta / (2.0 * PI) + (hi.x - lo.x) * (hi.y - lo.y) * (hi.z - lo.z)
        - PI * h.powi(3) / 6.0;
    match union(&w, &b, tol()) {
        Ok(BooleanResult::Body(body)) => {
            let faces = body.body.faces().map(|(f, _)| f).collect();
            let verdict = topo::clearance::embedded(
                &body.body.geometric(),
                faces,
                geom_core::Band::linear(tol()).unwrap(),
                topo::clearance::Budgets {
                    max_cell_pairs: 1 << 16,
                    ..topo::clearance::Budgets::MIN_SEPARATION
                },
            )
            .verdict;
            assert!(
                matches!(verdict, topo::clearance::Embedding::Embedded),
                "w ∪ b, its cone face two sectors at the apex: {verdict:?}"
            );
            membership::holds_short_of_tier_3_prime(
                "w ∪ b",
                &body.body,
                want,
                &region,
                (Point3::new(-1.2, -0.2, -1.2), Point3::new(1.2, 1.25, 1.2)),
                7,
            );
            assert_eq!(
                topo::validate_pseudomanifold(&body.body, body.contacts(), tol()),
                Ok(()),
                "w ∪ b: tier 3′ over the result's contacts"
            );
            let m = mesh::tessellate(&body.body, 5e-3, tol())
                .unwrap_or_else(|e| panic!("w ∪ b: tessellate: {e:?}"));
            mesh::validate::check_mesh(&m).unwrap_or_else(|e| panic!("w ∪ b: mesh {e:?}"));
        }
        other => panic!("w ∪ b: {other:?}"),
    }
}

/// **A cylinder wall resting on the apex refuses by name**: the rod of
/// radius `ρ` along `z`, its wall's lowest ruling through the apex, the
/// cone wholly below it, either cone and either rod. The wall's tangent
/// plane at the apex meets the cone there alone, so the pair's section
/// lists the apex as a touch, no node, and no arc leaves it for the
/// pierce's germs to ride: `CurvedBooleanUnsupported` on the cylinder,
/// before the extent fallback refuses the pose unnamed.
#[test]
fn a_cylinder_resting_on_a_cone_apex_refuses_its_curved_wall() {
    for alpha in [30.0, 45.0] {
        for (form, c) in [("tipped", tipped(alpha)), ("revolved", revolved(alpha))] {
            for rho in [0.5, 2.0] {
                let rod = finished(
                    "the rod",
                    crate::common::cavity::rod(Point2::new(0.0, 1.0 + rho), rho, -1.0, 1.0),
                    tol(),
                );
                for (op, r) in [
                    ("c ∪ r", union(&c, &rod, tol())),
                    ("c ∩ r", intersect(&c, &rod, tol())),
                    ("c ∖ r", subtract(&c, &rod, tol())),
                    ("r ∖ c", subtract(&rod, &c, tol())),
                ] {
                    assert!(
                        matches!(
                            r,
                            Err(BooleanError::CurvedBooleanUnsupported {
                                kind: geom::SurfaceKind::Cylinder,
                                ..
                            })
                        ),
                        "{alpha}°, {form}, ρ {rho}, {op}: {r:?}"
                    );
                }
            }
        }
    }
}

/// **A cylinder wall resting on the apex refuses by name off every
/// axis**: [`a_cylinder_resting_on_a_cone_apex_refuses_its_curved_wall`]'s
/// cones and rods, both turned 0.7 about `(1, −2, 0.5)` and moved by
/// `(0.3, −0.2, 0.1)`, so no face, axis or box of the pair is aligned
/// with the world's. The rod's lowest ruling still rests on the apex,
/// and the cone pair's section still lists the apex as a touch with no
/// arc leaving it: `CurvedBooleanUnsupported` on the cylinder, in the
/// four runs its unturned row asks (`c ∪ r`, `c ∩ r` and both
/// differences).
#[test]
fn a_cylinder_resting_on_a_turned_cone_apex_refuses_its_curved_wall() {
    let band = geom_core::Band::linear(tol()).unwrap();
    let axis = geom_core::UnitVec3::new(
        Vec3::new(1.0, -2.0, 0.5),
        geom_core::test_support::StandIn::Reading,
        band,
    )
    .unwrap();
    let turn = topo::Isometry::Proper(
        geom_core::RigidMotion::rotation(axis, 0.7)
            .unwrap()
            .translated(Vec3::new(0.3, -0.2, 0.1))
            .unwrap(),
    );
    let moved = |b: &AtRestBody<f64>| b.moved_by(&turn, tol()).expect("a rigid motion");
    for alpha in [30.0, 45.0] {
        for (form, c) in [("tipped", tipped(alpha)), ("revolved", revolved(alpha))] {
            let c = moved(&c);
            for rho in [0.5, 2.0] {
                let rod = moved(&finished(
                    "the rod",
                    crate::common::cavity::rod(Point2::new(0.0, 1.0 + rho), rho, -1.0, 1.0),
                    tol(),
                ));
                for (op, r) in [
                    ("c ∪ r", union(&c, &rod, tol())),
                    ("c ∩ r", intersect(&c, &rod, tol())),
                    ("c ∖ r", subtract(&c, &rod, tol())),
                    ("r ∖ c", subtract(&rod, &c, tol())),
                ] {
                    assert!(
                        matches!(
                            r,
                            Err(BooleanError::CurvedBooleanUnsupported {
                                kind: geom::SurfaceKind::Cylinder,
                                ..
                            })
                        ),
                        "turned, {alpha}°, {form}, ρ {rho}, {op}: {r:?}"
                    );
                }
            }
        }
    }
}

/// **A plane meeting the cone at its apex alone**, from above and below
/// and tilted: the cone lies wholly on one side.
#[test]
fn a_plane_meeting_a_tipped_cone_at_its_apex_alone_keeps_it_whole() {
    for alpha in [30.0, 60.0] {
        let c = tipped(alpha);
        let r = alpha.to_radians().tan();
        for n in [
            Vec3::new(0.0, 1.0, 0.0),
            Vec3::new(0.2, 1.0, 0.1),
            Vec3::new(0.0, -1.0, 0.0),
        ] {
            six(&format!("{alpha}°, n {n:?}"), (&c, r), (&half_space(n), n));
        }
    }
}

/// **A plane tangent to the cone along a ruling refuses typed**, from
/// either side and at the wrap edge's ruling or another: an undeclared
/// tangency between distinct carriers.
#[test]
fn a_plane_grazing_a_tipped_cone_along_a_ruling_refuses_typed() {
    for alpha in [30.0f64, 60.0] {
        let a = alpha.to_radians();
        let c = tipped(alpha);
        for phi in [0.0f64, 1.0, PI] {
            let along = Vec3::new(a.cos() * phi.cos(), a.sin(), a.cos() * phi.sin());
            for n in [along, -along] {
                let h = half_space(n);
                for (op, r) in [
                    ("c ∩ h", intersect(&c, &h, tol())),
                    ("c ∪ h", union(&c, &h, tol())),
                    ("c ∖ h", subtract(&c, &h, tol())),
                    ("h ∖ c", subtract(&h, &c, tol())),
                ] {
                    assert!(
                        matches!(
                            r,
                            Err(BooleanError::CurvedBooleanUnsupported {
                                kind: geom::SurfaceKind::Cone,
                                ..
                            })
                        ),
                        "{alpha}°, φ {phi}, n {n:?}, {op}: {r:?}"
                    );
                }
            }
        }
    }
}

/// The 3° needle (`revolve_common::needle`, its one meridian a wrap
/// edge whose tip is the apex)
/// against the block below the plane through the point `k·ε` down its
/// seam ruling, the plane's normal tilted `tilt` off the axis toward
/// azimuth 0.
fn needle_and_block(
    k: f64,
    tilt: f64,
) -> (AtRestBody<f64>, AtRestBody<f64>, Point3<f64>, Vec3<f64>) {
    use geom_core::{Band, UnitVec3, linalg::RigidMotion};
    let a = 3f64.to_radians();
    let band = Band::linear(tol()).unwrap();
    let foot = NORTH + Vec3::new(a.sin(), -a.cos(), 0.0) * (k * tol().eps());
    let n = Vec3::new(tilt.sin(), tilt.cos(), 0.0);
    let block = sweep::test_support::brick((-2.0, 2.0), (-3.0, 0.0), (-2.0, 2.0), tol());
    let turn = RigidMotion::rotation_then_translation(
        UnitVec3::new(
            Vec3::new(0.0, 0.0, -n.x),
            geom_core::test_support::StandIn::Reading,
            band,
        )
        .unwrap(),
        tilt,
        foot - Point3::origin(),
    )
    .unwrap();
    let block = finished(
        "the block",
        topo::transform_rigid(&block, &turn).unwrap(),
        tol(),
    );
    (
        crate::revolve_common::needle(3.0, None, tol()),
        block,
        foot,
        n,
    )
}

/// **A needle's vertex in the band of its axis, off its apex, refuses by
/// name**: the block's plane through the point `40ε` down the seam cuts
/// the needle's far side `≈ 6ε` from its axis, a vertex whose tangent
/// plane reads ill-conditioned.
#[test]
fn a_needle_vertex_near_its_axis_refuses_by_name() {
    let (needle, block, ..) = needle_and_block(40.0, 1.2);
    let r = intersect(&needle, &block, tol());
    assert!(
        matches!(r, Err(BooleanError::VertexNearConeAxis { .. })),
        "{r:?}"
    );
}

/// **A needle's apex in the band of the block's top builds**: the plane
/// through the point `2ε` down its seam, tilted off every ruling, holds
/// the apex to the band, and the needle lies wholly below it.
#[test]
fn a_needle_apex_in_the_band_of_a_plane_builds() {
    let (needle, block, foot, n) = needle_and_block(2.0, 1.2);
    let r = 3f64.to_radians().tan();
    let lattice = (
        Point3::new(-0.07, -0.05, -0.07),
        Point3::new(0.07, 1.05, 0.07),
    );
    let region = {
        let c = the_cone(r);
        move |p: Point3<f64>| c(p).min(-n.dot(p - foot))
    };
    match intersect(&needle, &block, tol()) {
        // An 8³ lattice: at ε 1e-6 the 9³ one holds a point whose ray
        // `point_in_solid` reads in band of the needle's wall, and refuses.
        Ok(BooleanResult::Body(b)) => {
            membership::holds(
                "needle ∩ block",
                &b.body,
                PI * r * r / 3.0,
                &region,
                lattice,
                8,
            );
        }
        other => panic!("needle ∩ block: {other:?}"),
    }
    let rest = subtract(&needle, &block, tol());
    assert!(
        matches!(rest, Ok(BooleanResult::Empty)),
        "needle ∖ block: {rest:?}"
    );
}

/// The overlap of the arcs `[a0, a1]` and `[b0, b1]` of the circle, each
/// under a full turn: its measure, and how many arcs it is.
fn arc_overlap((a0, a1): (f64, f64), (b0, b1): (f64, f64)) -> (f64, usize) {
    (-2..=2)
        .map(|k| {
            let s = f64::from(k) * 2.0 * PI;
            (a1.min(b1 + s) - a0.max(b0 + s)).max(0.0)
        })
        .filter(|&m| m > 0.0)
        .fold((0.0, 0), |(m, n), arc| (m + arc, n + 1))
}

/// The part of the unit disc's sector of azimuths `[0, θ]` beyond the
/// line `ρ cos(φ + β) = d`, `d ≥ 0` (azimuths in the plane
/// `(X, Y) = (x, −z)`): its area, and how many arcs of azimuth reach it.
/// Along azimuth `φ` the ray is beyond from `ρ = d / cos(φ + β)` to the
/// rim, where `cos(φ + β) > d`, so each arc `[φ₀, φ₁]` of those holds
/// `½(φ₁ − φ₀) − ½d²(tan(φ₁ + β) − tan(φ₀ + β))`.
fn sector_beyond(theta: f64, beta: f64, d: f64) -> (f64, usize) {
    let half = d.acos();
    (-2..=2)
        .map(|k| {
            let s = f64::from(k) * 2.0 * PI;
            (0.0f64.max(-beta - half + s), theta.min(-beta + half + s))
        })
        .filter(|(lo, hi)| hi > lo)
        .fold((0.0, 0), |(area, n), (lo, hi)| {
            let arc = 0.5 * (hi - lo) - 0.5 * d * d * ((hi + beta).tan() - (lo + beta).tan());
            (area + arc, n + 1)
        })
}

/// **A wedge of the cone cut through its apex holds its closed form**:
/// the cone of radius and height 1 revolved through `θ`, a quarter turn
/// and over a half turn, its apex a corner of the cone face and the two
/// planar faces the revolve leaves. Against the half-space beyond a
/// plane through the apex, holding the axis or tilted off it by a lift
/// `0.3` along it, the cut keeps the cone over the base's sector beyond
/// the plane's trace ([`sector_beyond`]): a third of its area, in one
/// lobe per arc of azimuth. Two lobes touch along the axis or at the
/// apex, and the census cannot yet clear their curved faces of two
/// shells (`CensusUndecidable`,
/// `work/reachhold/census-cross-solid-curved-pairs-undecidable-on-shell-results.md`).
#[test]
fn a_wedge_of_the_cone_cut_through_its_apex_holds_its_closed_form() {
    let band = geom_core::Band::linear(tol()).unwrap();
    for theta in [PI / 2.0, 4.5] {
        let wedge = finished(
            "the wedge",
            revolved_about_y(
                vec![
                    (Point2::new(0.0, 0.0), 0.0),
                    (Point2::new(1.0, 0.0), 0.0),
                    (Point2::new(0.0, 1.0), 0.0),
                ],
                Revolution::Partial(theta),
                tol(),
            ),
            tol(),
        );
        // The revolve sweeps from `+x` toward `−z`: azimuths in the
        // plane `(X, Y) = (x, −z)`.
        assert_eq!(
            topo::point_in_solid(&wedge, Point3::new(0.29, 0.2, -0.09), band, tol()),
            Ok(topo::SolidContainment::In),
            "θ {theta}: the wedge sweeps toward −z"
        );
        let in_wedge = move |p: Point3<f64>| {
            let (start, end) = (-p.z, theta.sin() * p.x + theta.cos() * p.z);
            let side = if theta <= PI {
                start.min(end)
            } else {
                start.max(end)
            };
            (1.0 - p.y - p.x.hypot(p.z)).min(p.y).min(side)
        };
        for (beta, lift) in [0.0f64, 1.0, 2.5, 4.0]
            .into_iter()
            .flat_map(|beta| [(beta, 0.0), (beta, 0.3)])
        {
            let n = Vec3::new(beta.cos(), lift, beta.sin());
            let h = half_space(n);
            // On the base `n·(q − NORTH) = ρ cos(φ + β) − lift`: beyond the
            // line at `d = lift`, and short of it the rest of the sector.
            let (area, lobes) = sector_beyond(theta, beta, lift);
            let lobes_left = if lift == 0.0 {
                arc_overlap((0.0, theta), (-beta + PI / 2.0, -beta + 1.5 * PI)).1
            } else {
                // A tilted trace leaves the sector short of it whole round
                // the apex: one lobe.
                1
            };
            let psi = 2.0 * area;
            let beyond = move |p: Point3<f64>| n.dot(p - NORTH);
            let lattice = (Point3::new(-1.2, -0.2, -1.2), Point3::new(1.2, 1.2, 1.2));
            for (op, r, want, pieces, region) in [
                (
                    "w ∩ h",
                    intersect(&wedge, &h, tol()),
                    psi / 6.0,
                    lobes,
                    Box::new(move |p| in_wedge(p).min(beyond(p))) as Region,
                ),
                (
                    "w ∖ h",
                    subtract(&wedge, &h, tol()),
                    (theta - psi) / 6.0,
                    lobes_left,
                    Box::new(move |p| in_wedge(p).min(-beyond(p))),
                ),
            ] {
                let what = format!("θ {theta}, β {beta}, lift {lift}, {op}");
                match r {
                    Ok(BooleanResult::Body(b)) => {
                        membership::holds_short_of_tier_3_prime(
                            &what, &b.body, want, &region, lattice, 7,
                        );
                        assert_eq!(b.body.shells().count(), pieces, "{what}: its lobes");
                        // Two lobes touch along the axis, curved faces of two
                        // parts the census cannot yet clear.
                        let census = topo::validate_pseudomanifold(&b.body, b.contacts(), tol());
                        match pieces {
                            1 => assert_eq!(census, Ok(()), "{what}: tier 3′"),
                            _ => assert!(
                                census.as_ref().is_err_and(|errors| errors.iter().all(
                                    |e| matches!(
                                        e,
                                        topo::ValidationError::CensusUndecidable {
                                            reason: topo::Undecidable::MayOverlap,
                                            ..
                                        }
                                    )
                                )),
                                "{what}: tier 3′ {census:?}"
                            ),
                        }
                    }
                    Ok(BooleanResult::Empty) => assert!(want < 1e-12, "{what}: empty, not {want}"),
                    Err(e) => panic!("{what}: {e:?}"),
                }
            }
        }
    }
}

#[cfg(test)]
#[allow(non_snake_case)]
mod lane_mut {
    #[test]
    fn mut__none__a_cylinder_resting_on_a_cone_apex_refuses_its_curved_wall() {
        geom_brep::set_lane_mutant("");
        super::a_cylinder_resting_on_a_cone_apex_refuses_its_curved_wall();
    }
    #[test]
    fn mut__none__a_cylinder_resting_on_a_turned_cone_apex_refuses_its_curved_wall() {
        geom_brep::set_lane_mutant("");
        super::a_cylinder_resting_on_a_turned_cone_apex_refuses_its_curved_wall();
    }
    #[test]
    fn mut__cone_ruled_operation__a_cylinder_resting_on_a_cone_apex_refuses_its_curved_wall() {
        geom_brep::set_lane_mutant("cone-ruled-operation");
        super::a_cylinder_resting_on_a_cone_apex_refuses_its_curved_wall();
    }
    #[test]
    fn mut__cone_ruled_operation__a_cylinder_resting_on_a_turned_cone_apex_refuses_its_curved_wall()
    {
        geom_brep::set_lane_mutant("cone-ruled-operation");
        super::a_cylinder_resting_on_a_turned_cone_apex_refuses_its_curved_wall();
    }
    #[test]
    fn mut__cone_sphere_ball__a_cylinder_resting_on_a_cone_apex_refuses_its_curved_wall() {
        geom_brep::set_lane_mutant("cone-sphere-ball");
        super::a_cylinder_resting_on_a_cone_apex_refuses_its_curved_wall();
    }
    #[test]
    fn mut__cone_sphere_ball__a_cylinder_resting_on_a_turned_cone_apex_refuses_its_curved_wall() {
        geom_brep::set_lane_mutant("cone-sphere-ball");
        super::a_cylinder_resting_on_a_turned_cone_apex_refuses_its_curved_wall();
    }
    #[test]
    fn mut__cover_as_ball__a_cylinder_resting_on_a_cone_apex_refuses_its_curved_wall() {
        geom_brep::set_lane_mutant("cover-as-ball");
        super::a_cylinder_resting_on_a_cone_apex_refuses_its_curved_wall();
    }
    #[test]
    fn mut__cover_as_ball__a_cylinder_resting_on_a_turned_cone_apex_refuses_its_curved_wall() {
        geom_brep::set_lane_mutant("cover-as-ball");
        super::a_cylinder_resting_on_a_turned_cone_apex_refuses_its_curved_wall();
    }
    #[test]
    fn mut__apex_regardless__a_cylinder_resting_on_a_cone_apex_refuses_its_curved_wall() {
        geom_brep::set_lane_mutant("apex-regardless");
        super::a_cylinder_resting_on_a_cone_apex_refuses_its_curved_wall();
    }
    #[test]
    fn mut__apex_regardless__a_cylinder_resting_on_a_turned_cone_apex_refuses_its_curved_wall() {
        geom_brep::set_lane_mutant("apex-regardless");
        super::a_cylinder_resting_on_a_turned_cone_apex_refuses_its_curved_wall();
    }
    #[test]
    fn mut__no_window_sweep__a_cylinder_resting_on_a_cone_apex_refuses_its_curved_wall() {
        geom_brep::set_lane_mutant("no-window-sweep");
        super::a_cylinder_resting_on_a_cone_apex_refuses_its_curved_wall();
    }
    #[test]
    fn mut__no_window_sweep__a_cylinder_resting_on_a_turned_cone_apex_refuses_its_curved_wall() {
        geom_brep::set_lane_mutant("no-window-sweep");
        super::a_cylinder_resting_on_a_turned_cone_apex_refuses_its_curved_wall();
    }
    #[test]
    fn mut__march_no_window__a_cylinder_resting_on_a_cone_apex_refuses_its_curved_wall() {
        geom_brep::set_lane_mutant("march-no-window");
        super::a_cylinder_resting_on_a_cone_apex_refuses_its_curved_wall();
    }
    #[test]
    fn mut__march_no_window__a_cylinder_resting_on_a_turned_cone_apex_refuses_its_curved_wall() {
        geom_brep::set_lane_mutant("march-no-window");
        super::a_cylinder_resting_on_a_turned_cone_apex_refuses_its_curved_wall();
    }
    #[test]
    fn mut__coverage_no_window__a_cylinder_resting_on_a_cone_apex_refuses_its_curved_wall() {
        geom_brep::set_lane_mutant("coverage-no-window");
        super::a_cylinder_resting_on_a_cone_apex_refuses_its_curved_wall();
    }
    #[test]
    fn mut__coverage_no_window__a_cylinder_resting_on_a_turned_cone_apex_refuses_its_curved_wall() {
        geom_brep::set_lane_mutant("coverage-no-window");
        super::a_cylinder_resting_on_a_turned_cone_apex_refuses_its_curved_wall();
    }
    #[test]
    fn mut__node_keeps_window__a_cylinder_resting_on_a_cone_apex_refuses_its_curved_wall() {
        geom_brep::set_lane_mutant("node-keeps-window");
        super::a_cylinder_resting_on_a_cone_apex_refuses_its_curved_wall();
    }
    #[test]
    fn mut__node_keeps_window__a_cylinder_resting_on_a_turned_cone_apex_refuses_its_curved_wall() {
        geom_brep::set_lane_mutant("node-keeps-window");
        super::a_cylinder_resting_on_a_turned_cone_apex_refuses_its_curved_wall();
    }
    #[test]
    fn mut__window_both_ends__a_cylinder_resting_on_a_cone_apex_refuses_its_curved_wall() {
        geom_brep::set_lane_mutant("window-both-ends");
        super::a_cylinder_resting_on_a_cone_apex_refuses_its_curved_wall();
    }
    #[test]
    fn mut__window_both_ends__a_cylinder_resting_on_a_turned_cone_apex_refuses_its_curved_wall() {
        geom_brep::set_lane_mutant("window-both-ends");
        super::a_cylinder_resting_on_a_turned_cone_apex_refuses_its_curved_wall();
    }
    #[test]
    fn mut__stance_by_nearest__a_cylinder_resting_on_a_cone_apex_refuses_its_curved_wall() {
        geom_brep::set_lane_mutant("stance-by-nearest");
        super::a_cylinder_resting_on_a_cone_apex_refuses_its_curved_wall();
    }
    #[test]
    fn mut__stance_by_nearest__a_cylinder_resting_on_a_turned_cone_apex_refuses_its_curved_wall() {
        geom_brep::set_lane_mutant("stance-by-nearest");
        super::a_cylinder_resting_on_a_turned_cone_apex_refuses_its_curved_wall();
    }
    #[test]
    fn mut__near_halved__a_cylinder_resting_on_a_cone_apex_refuses_its_curved_wall() {
        geom_brep::set_lane_mutant("near-halved");
        super::a_cylinder_resting_on_a_cone_apex_refuses_its_curved_wall();
    }
    #[test]
    fn mut__near_halved__a_cylinder_resting_on_a_turned_cone_apex_refuses_its_curved_wall() {
        geom_brep::set_lane_mutant("near-halved");
        super::a_cylinder_resting_on_a_turned_cone_apex_refuses_its_curved_wall();
    }
    #[test]
    fn mut__hi_dropped__a_cylinder_resting_on_a_cone_apex_refuses_its_curved_wall() {
        geom_brep::set_lane_mutant("hi-dropped");
        super::a_cylinder_resting_on_a_cone_apex_refuses_its_curved_wall();
    }
    #[test]
    fn mut__hi_dropped__a_cylinder_resting_on_a_turned_cone_apex_refuses_its_curved_wall() {
        geom_brep::set_lane_mutant("hi-dropped");
        super::a_cylinder_resting_on_a_turned_cone_apex_refuses_its_curved_wall();
    }
    #[test]
    fn mut__lo_dropped__a_cylinder_resting_on_a_cone_apex_refuses_its_curved_wall() {
        geom_brep::set_lane_mutant("lo-dropped");
        super::a_cylinder_resting_on_a_cone_apex_refuses_its_curved_wall();
    }
    #[test]
    fn mut__lo_dropped__a_cylinder_resting_on_a_turned_cone_apex_refuses_its_curved_wall() {
        geom_brep::set_lane_mutant("lo-dropped");
        super::a_cylinder_resting_on_a_turned_cone_apex_refuses_its_curved_wall();
    }
}
