//! **A Boolean whose operands meet at a cone's apex vertex reads the
//! apex as its rulings, in the vertex–vertex lane.** The cone of height
//! 1 about `y`, apex at `(0, 1, 0)`, base radius `tan α` on `y = 0`, in
//! the form `sweep::revolve` builds: its apex reached by one wrap edge
//! (`common::wrap_tip::one_wrap_edge`, the face's one corner there its
//! whole turn). Each op, either way round, holds its closed form,
//! tiers 3 and 3′ over the contacts it records, and a lattice of points
//! the analytic region places:
//!
//! - **the cone against its copy**: two fans of one cone, a coincidence
//!   the carrier ladder settles (`boolean::fan::fans_overlap`);
//! - **its copy turned over about the apex**: fans of one double cone
//!   on opposite nappes, which meet at the apex alone, read there as a
//!   touch of the two faces at a vertex both hold;
//! - **an hourglass**, two cones tip to tip on one axis with different
//!   apertures, or turned apart: their nappes meet at the apex alone, and
//!   each cone's rulings ending at the other's apex meet it there alone;
//! - **a box's corner at the apex**, its two faces holding the axis
//!   crossing the cone along two rulings each, turned about the axis so
//!   that the rulings fall inside the fan's quarters as well as on them:
//!   the box holds the cone's quadrant;
//! - **two cones through one apex crossing along two common rulings**,
//!   the copy turned about the apex, whose plane the join rides
//!   (`boolean::join`'s `KindArm::Apex`): the four ops agree with one
//!   another and with the region, and the intersection with its
//!   integral over the directions both cones hold.
//!
//! A result of two parts touching at the apex or along a ruling holds
//! tier 3′ short of the census's cross-solid backstop, which cannot yet
//! clear curved faces of two shells.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::common::membership::{self, Region};
use crate::common::wrap_tip::{NORTH, one_wrap_edge};
use core::f64::consts::PI;
use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
use sweep::Revolution;
use sweep::test_support::{finished, revolved_about_y};
use topo::{AtRestBody, BooleanResult, intersect, subtract, union};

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

/// The cone as `sweep::revolve` builds it: one face, one wrap edge to
/// its apex.
fn forms(alpha: f64) -> [(&'static str, topo::Body<f64>); 1] {
    [("tipped", one_wrap_edge(cone(alpha), true).0)]
}

/// `body` moved rigidly by `m`, finished.
fn moved(body: &topo::Body<f64>, m: Affine3<f64>) -> AtRestBody<f64> {
    finished(
        "moved",
        topo::transform_rigid(body, &geom_core::test_support::rigid(&m, tol())).unwrap(),
        tol(),
    )
}

/// The cone's region, its base radius `r`.
fn the_cone(r: f64) -> Region {
    Box::new(move |p: Point3<f64>| (r * (1.0 - p.y) - p.x.hypot(p.z)).min(p.y).min(1.0 - p.y))
}

/// `region` moved by `m`: a point lies in it where `m⁻¹` takes it into
/// `region`.
fn moved_region(region: Region, m: Affine3<f64>) -> Region {
    let back = m.inverse();
    Box::new(move |p| region(back.transform_point(p)))
}

/// The cone of half-angle `alpha`'s volume, `π tan²α / 3`.
fn volume(alpha: f64) -> f64 {
    PI * alpha.to_radians().tan().powi(2) / 3.0
}

/// One operand of [`four_ops`]: the body, its region, its volume.
type Operand<'a> = (&'a AtRestBody<f64>, &'a dyn Fn() -> Region, f64);

/// Holds the four ops of `a` and `b` to the volumes `share` (their
/// intersection's) sets, and to their regions at the `7³` lattice over
/// `lattice`, with tiers 3 and 3′ over the contacts each result records.
fn four_ops(
    what: &str,
    (a, ra, va): Operand,
    (b, rb, vb): Operand,
    share: f64,
    lattice: (Point3<f64>, Point3<f64>),
) {
    let both: Region = {
        let (x, y) = (ra(), rb());
        Box::new(move |p| x(p).min(y(p)))
    };
    let either: Region = {
        let (x, y) = (ra(), rb());
        Box::new(move |p| x(p).max(y(p)))
    };
    let a_less: Region = {
        let (x, y) = (ra(), rb());
        Box::new(move |p| x(p).min(-y(p)))
    };
    let b_less: Region = {
        let (x, y) = (ra(), rb());
        Box::new(move |p| y(p).min(-x(p)))
    };
    for (op, result, want, region) in [
        ("a ∩ b", intersect(a, b, tol()), share, both),
        ("a ∪ b", union(a, b, tol()), va + vb - share, either),
        ("a ∖ b", subtract(a, b, tol()), va - share, a_less),
        ("b ∖ a", subtract(b, a, tol()), vb - share, b_less),
    ] {
        let what = format!("{what}, {op}");
        match result {
            Ok(BooleanResult::Body(body)) => {
                membership::holds_short_of_tier_3_prime(
                    &what, &body.body, want, &region, lattice, 7,
                );
                // Parts touching at the apex or along a ruling are curved
                // faces of two shells the census cannot yet clear
                // (`work/reachhold/census-cross-solid-curved-pairs-undecidable-on-shell-results.md`).
                // Parts that touch nowhere, no contact recorded between
                // them, clear on their faces' covers.
                let census = topo::validate_pseudomanifold(&body.body, body.contacts(), tol());
                let shells = body.body.shells().count();
                if shells == 1 {
                    assert_eq!(census, Ok(()), "{what}: tier 3′ over the result's contacts");
                } else if body.contacts().is_empty() {
                    assert_eq!(shells, 2, "{what}: two shells apart");
                    assert_eq!(census, Ok(()), "{what}: two shells apart pass tier 3′");
                } else {
                    assert!(
                        census
                            .as_ref()
                            .is_err_and(|errors| errors.iter().all(|e| matches!(
                                e,
                                topo::ValidationError::CensusUndecidable {
                                    reason: topo::Undecidable::MayOverlap,
                                    ..
                                }
                            ))),
                        "{what}: tier 3′ {census:?}"
                    );
                }
            }
            Ok(BooleanResult::Empty) => assert!(want.abs() < 1e-12, "{what}: empty, not {want}"),
            Err(e) => panic!("{what}: {e:?}"),
        }
    }
}

/// The lattice about a cone of base radius `r` and its partner, out to
/// `top` along `y`.
fn about(r: f64, top: f64) -> (Point3<f64>, Point3<f64>) {
    (
        Point3::new(-r - 0.25, -0.25, -r - 0.25),
        Point3::new(r + 0.25, top + 0.25, r + 0.25),
    )
}

/// **A cone against its copy** builds every op: the two fans of one
/// cone overlap, a coincidence settled one carrier.
#[test]
fn a_cone_against_its_copy_builds_every_op() {
    for alpha in [30.0f64, 45.0, 60.0] {
        let r = alpha.to_radians().tan();
        for (form, body) in forms(alpha) {
            let (c, copy) = (
                finished("c", body.clone(), tol()),
                moved(&body, Affine3::identity()),
            );
            let region = || the_cone(r);
            four_ops(
                &format!("{alpha}°, {form}, copy"),
                (&c, &region, volume(alpha)),
                (&copy, &region, volume(alpha)),
                volume(alpha),
                about(r, 1.0),
            );
        }
    }
}

/// The half-turn about `x` through the apex: the cone turned over, its
/// nappe up.
fn turned_over() -> Affine3<f64> {
    Affine3::translation(Vec3::new(0.0, 2.0, 0.0))
        * Affine3::rotation_about_axis(Point3::origin(), Vec3::new(1.0, 0.0, 0.0), PI)
}

/// **A cone against its copy turned over about the apex**, either on its
/// own axis or turned apart, and against a cone of another aperture
/// turned over (an hourglass): the nappes meet at the apex alone, so the
/// union holds both, touching there, and the intersection is empty.
#[test]
fn an_hourglass_touches_at_the_apex_alone() {
    for (alpha, other, tilt) in [
        (30.0f64, 30.0f64, 0.0),
        (45.0, 45.0, 0.0),
        (60.0, 60.0, 0.0),
        (45.0, 30.0, 0.0),
        (30.0, 45.0, 0.0),
        (45.0, 45.0, 0.5),
        (30.0, 45.0, 0.3),
    ] {
        let (r, ro) = (alpha.to_radians().tan(), other.to_radians().tan());
        let m = Affine3::rotation_about_axis(NORTH, Vec3::new(0.0, 0.0, 1.0), tilt) * turned_over();
        for ((form, body), (_, top)) in forms(alpha).into_iter().zip(forms(other)) {
            let c = finished("c", body, tol());
            let up = moved(&top, m);
            let (ra, rb) = (move || the_cone(r), move || moved_region(the_cone(ro), m));
            four_ops(
                &format!("{alpha}° against {other}° turned over, tilted {tilt}, {form}"),
                (&c, &ra, volume(alpha)),
                (&up, &rb, volume(other)),
                0.0,
                about(r.max(ro) + 0.5, 2.0),
            );
        }
    }
}

/// **One hourglass, either way round**: a 45° cone and its copy turned over
/// about the apex are the two halves of one double cone, so each one's rulings
/// and rim lie on the double cone of the other's wall, and are off the wall but
/// for the apex. They share a point and no volume, and their union is both.
///
/// Red where a ruling from the apex into the other half is read as an edge lying
/// on the wall.
#[test]
fn a_cone_and_its_other_half_share_the_apex_alone() {
    let body = one_wrap_edge(cone(45.0), true).0;
    let (down, up) = (
        finished("c", body.clone(), tol()),
        moved(&body, turned_over()),
    );
    for (what, a, b) in [("down, up", &down, &up), ("up, down", &up, &down)] {
        let shared = intersect(a, b, tol());
        assert!(
            matches!(shared, Ok(BooleanResult::Empty)),
            "{what}: {shared:?}"
        );
        let Ok(BooleanResult::Body(both)) = union(a, b, tol()) else {
            panic!("{what}: the union builds")
        };
        assert_eq!(
            both.body.faces().count(),
            4,
            "{what}: two walls and two bases"
        );
    }
}

/// **A box's corner at the apex**, its faces `x = 0` and `z = 0` holding
/// the axis and its top `y = 1` through the apex alone, its far faces
/// clear of the cone: it holds the cone's quadrant, a quarter of the
/// cone. Turned about the axis, its faces' rulings fall inside the fan's
/// quarters rather than on their bounds.
#[test]
fn a_box_corner_at_the_apex_holds_the_cones_quadrant() {
    let block = topo::test_support::brick((0.0, 2.0), (-1.0, 1.0), (0.0, 2.0), tol());
    for alpha in [30.0f64, 45.0, 60.0] {
        let r = alpha.to_radians().tan();
        for turn in [0.0, 0.4, 2.0] {
            let m = Affine3::rotation_about_axis(NORTH, Vec3::new(0.0, 1.0, 0.0), turn);
            let corner = moved(&block, m);
            for (form, body) in forms(alpha) {
                let c = finished("c", body, tol());
                let (ra, rb) = (
                    move || the_cone(r),
                    move || {
                        moved_region(membership::cuboid((0.0, 2.0), (-1.0, 1.0), (0.0, 2.0)), m)
                    },
                );
                four_ops(
                    &format!("{alpha}°, turned {turn}, {form}"),
                    (&c, &ra, volume(alpha)),
                    (&corner, &rb, 8.0),
                    volume(alpha) / 4.0,
                    (Point3::new(-2.5, -1.25, -2.5), Point3::new(2.5, 1.25, 2.5)),
                );
            }
        }
    }
}

/// The volume both cones of half-angle `alpha` (radians) hold, each of
/// height 1 from their common apex along its unit axis `a1`, `a2`
/// (toward its nappe): the integral over the directions `d` within
/// `alpha` of both axes of `⅓ min(1/(d·a1), 1/(d·a2))³`, by the
/// midpoint rule over the first cone's cap.
fn shared_volume(alpha: f64, a1: Vec3<f64>, a2: Vec3<f64>) -> f64 {
    let n = 2000;
    let (dt, dp) = (alpha / f64::from(n), 2.0 * PI / f64::from(n));
    let u = Vec3::new(1.0, 0.0, 0.0);
    let u = (u - a1 * u.dot(a1)).normalize();
    let v = a1.cross(u);
    let mut sum = 0.0;
    for i in 0..n {
        let t = (f64::from(i) + 0.5) * dt;
        for j in 0..n {
            let p = (f64::from(j) + 0.5) * dp;
            let d = a1 * t.cos() + (u * p.cos() + v * p.sin()) * t.sin();
            if d.dot(a2) <= alpha.cos() {
                continue;
            }
            let reach = (1.0 / d.dot(a1)).min(1.0 / d.dot(a2));
            sum += reach.powi(3) / 3.0 * t.sin() * dt * dp;
        }
    }
    sum
}

/// **Two cones through one apex cross along two common rulings**: the
/// 45° cone and its copy turned `0.6` about `z` through the apex. The
/// four ops agree with one another and with the regions at the lattice,
/// and the intersection with [`shared_volume`].
#[test]
fn two_cones_through_one_apex_cross_along_their_common_rulings() {
    let alpha = 45.0f64;
    let r = alpha.to_radians().tan();
    let m = Affine3::rotation_about_axis(NORTH, Vec3::new(0.0, 0.0, 1.0), 0.6);
    let down = Vec3::new(0.0, -1.0, 0.0);
    let want = shared_volume(alpha.to_radians(), down, m.transform_vec(down));
    for (form, body) in forms(alpha) {
        let c = finished("c", body.clone(), tol());
        let turned = moved(&body, m);
        let share = match intersect(&c, &turned, tol()) {
            Ok(BooleanResult::Body(b)) => {
                topo::test_support::pinned_volume("∩", &b.body, tol()).volume
            }
            other => panic!("{form}: the intersection {other:?}"),
        };
        assert!(
            (share - want).abs() < 2e-4,
            "{form}: ∩ {share} against the integral {want}"
        );
        let (ra, rb) = (move || the_cone(r), move || moved_region(the_cone(r), m));
        four_ops(
            &format!("{form}, turned 0.6"),
            (&c, &ra, volume(alpha)),
            (&turned, &rb, volume(alpha)),
            share,
            (
                Point3::new(-1.75, -0.5, -1.75),
                Point3::new(1.75, 1.25, 1.75),
            ),
        );
    }
}

/// **A small box cornered at the apex, its side holding the wrap seam**:
/// `[0, 0.3] × [0.7, 1] × [−0.3, 0]`, its top holding the apex and its
/// side `z = 0` the tipped cone's seam ruling at azimuth `0`. The kept
/// cone face's loop passes the apex once, between the seam vertex's two
/// copies, which props reads from the edge leaving the apex
/// (`geom_brep::props`' `cone_loop_winding`, "Through the apex"). Every op
/// builds at its closed form, the box holding a quarter of the cone
/// above `y = 0.7`: `V·0.3³/4`.
#[test]
fn a_small_box_whose_side_holds_the_wrap_seam_builds_every_op() {
    let (x, y, z) = ((0.0, 0.3), (0.7, 1.0), (-0.3, 0.0));
    let block = moved(
        &topo::test_support::brick(x, y, z, tol()),
        Affine3::identity(),
    );
    for alpha in [10.0f64, 30.0] {
        let r = alpha.to_radians().tan();
        for (form, body) in forms(alpha) {
            let c = finished("c", body, tol());
            let (ra, rb) = (move || the_cone(r), move || membership::cuboid(x, y, z));
            four_ops(
                &format!("{alpha}°, {form}, a small box at the seam"),
                (&c, &ra, volume(alpha)),
                (&block, &rb, 0.027),
                volume(alpha) * 0.3f64.powi(3) / 4.0,
                about(r.max(0.3), 1.0),
            );
        }
    }
}

/// **A box whose side holds the 80° cone's wrap seam builds every op**
/// (the R2 review's `x90` pose): the box
/// `[0, 5] × [−5, 0] × [0, 5]` turned a quarter about `x` and cornered
/// at the apex, its side holding the axis and the wrap edge's ruling.
/// The cone's rim runs past the box's far faces, which cut the wall in
/// hyperbolas: the box holds a quarter of each of the cone's discs less
/// what stands past `x = 5` and `z = −5`, two half segments. The
/// vertex pair at the apex reads the cone's whole turn in four true
/// quarters, its window `2π` by the corner's bounds
/// (`topo::star`'s walk); read off the two bounds'
/// azimuth, a hair past zero where the seam's departures round apart,
/// the quarters collapsed onto the seam and left its bound `On` the
/// box's side (`VertexPairAtConeApex`, box first and `box ∖ cone`).
#[test]
fn a_box_whose_side_holds_the_80_degree_wrap_seam_builds_every_op() {
    let block = topo::test_support::brick((0.0, 5.0), (-5.0, 0.0), (0.0, 5.0), tol());
    let m = Affine3::translation(Vec3::new(0.0, 1.0, 0.0))
        * Affine3::rotation_about_axis(Point3::origin(), Vec3::new(1.0, 0.0, 0.0), PI / 2.0);
    let b = moved(&block, m);
    let c = finished("c", one_wrap_edge(cone(80.0), true).0, tol());
    let t = 80f64.to_radians().tan();
    let past = |r: f64| {
        if r <= 5.0 {
            0.0
        } else {
            r * r * (5.0 / r).acos() - 5.0 * (r * r - 25.0).sqrt()
        }
    };
    let share =
        volume(80.0) / 4.0 - crate::common::oracles::simpson(&|h| past(h * t), 5.0 / t, 1.0);
    let (ra, rb) = (
        move || the_cone(t),
        move || membership::cuboid((0.0, 5.0), (-4.0, 1.0), (-5.0, 0.0)),
    );
    four_ops(
        "80°, a box cornered at the apex",
        (&c, &ra, volume(80.0)),
        (&b, &rb, 125.0),
        share,
        about(6.0, 5.0),
    );
}

/// The volume of the cone of half-angle `alpha` (degrees, apex at
/// `NORTH`, height 1 down `y`) inside the trihedral wedge at its apex
/// spanned by the orthonormal `edges`: the integral over the cone's
/// directions `d` with `d·eᵢ ≥ 0` of `⅓ (1/(d·â))³`, by the midpoint rule
/// over its cap.
fn wedge_volume(alpha: f64, edges: [Vec3<f64>; 3]) -> f64 {
    let a = Vec3::new(0.0, -1.0, 0.0);
    let (u, v) = (Vec3::new(1.0, 0.0, 0.0), Vec3::new(0.0, 0.0, 1.0));
    let n = 2000;
    let (dt, dp) = (alpha.to_radians() / f64::from(n), 2.0 * PI / f64::from(n));
    let mut sum = 0.0;
    for i in 0..n {
        let t = (f64::from(i) + 0.5) * dt;
        for j in 0..n {
            let p = (f64::from(j) + 0.5) * dp;
            let d = a * t.cos() + (u * p.cos() + v * p.sin()) * t.sin();
            if edges.iter().all(|e| d.dot(*e) >= 0.0) {
                sum += (1.0 / d.dot(a)).powi(3) / 3.0 * t.sin() * dt * dp;
            }
        }
    }
    sum
}

/// **A box cornered at the apex, turned off the axis**: the box
/// `[0, 5] × [−5, 0] × [0, 5]` cornered at the apex and turned `0.7`
/// about `(1, 0.3, −0.5)`, so that none of its faces through the apex
/// holds the axis and each face's side of the fan turns inside the
/// fan's quarters. Each flat sector is cut at the fan's extreme rulings
/// along it, and each fan sector at the planes' (`topo::star`'s
/// refinement against the partner's faces). Its far faces clear the cone, so the box holds the
/// cone inside its trihedral wedge, [`wedge_volume`].
#[test]
fn a_box_cornered_at_the_apex_off_the_axis_holds_the_cone_in_its_wedge() {
    let block = topo::test_support::brick((0.0, 5.0), (-5.0, 0.0), (0.0, 5.0), tol());
    let m = Affine3::rotation_about_axis(NORTH, Vec3::new(1.0, 0.3, -0.5).normalize(), 0.7)
        * Affine3::translation(Vec3::new(0.0, 1.0, 0.0));
    let b = moved(&block, m);
    let edges = [
        m.transform_vec(Vec3::new(1.0, 0.0, 0.0)),
        m.transform_vec(Vec3::new(0.0, -1.0, 0.0)),
        m.transform_vec(Vec3::new(0.0, 0.0, 1.0)),
    ];
    for alpha in [30.0f64, 45.0] {
        let r = alpha.to_radians().tan();
        let want = wedge_volume(alpha, edges);
        for (form, body) in forms(alpha) {
            let c = finished("c", body, tol());
            let share = match intersect(&c, &b, tol()) {
                Ok(BooleanResult::Body(x)) => {
                    topo::test_support::pinned_volume("∩", &x.body, tol()).volume
                }
                other => panic!("{alpha}°, {form}: the intersection {other:?}"),
            };
            assert!(
                (share - want).abs() < 2e-4,
                "{alpha}°, {form}: ∩ {share} against the integral {want}"
            );
            let (ra, rb) = (
                move || the_cone(r),
                move || moved_region(membership::cuboid((0.0, 5.0), (-5.0, 0.0), (0.0, 5.0)), m),
            );
            four_ops(
                &format!("{alpha}°, {form}, a box off the axis"),
                (&c, &ra, volume(alpha)),
                (&b, &rb, 125.0),
                share,
                (Point3::new(-2.0, -0.25, -2.0), Point3::new(2.0, 1.75, 2.0)),
            );
        }
    }
}

/// **An edge through the apex, not ending there, is read the same in
/// either order**: the box `[0, 2] × [0.55, 1] × [−2, 2.3]`, its top
/// holding the apex and its edge along `z` there passing through it.
/// Read box first, that edge's root at the apex is placed on the cone
/// face's apex vertex (`geom_brep::curve_face::line_quadric::line_cone_roots`), as the apex
/// vertex splits it cone first, so every op builds either way round at
/// its closed form, the box holding half the cone above `y = 0.55`.
#[test]
fn an_edge_through_the_apex_builds_box_first() {
    let b = moved(
        &topo::test_support::brick((0.0, 2.0), (0.55, 1.0), (-2.0, 2.3), tol()),
        Affine3::identity(),
    );
    let vb = 2.0 * 0.45 * 4.3;
    let r = 30f64.to_radians().tan();
    for (form, body) in forms(30.0) {
        let c = finished("c", body, tol());
        let (rb, rc) = (
            move || membership::cuboid((0.0, 2.0), (0.55, 1.0), (-2.0, 2.3)),
            move || the_cone(r),
        );
        four_ops(
            &format!("{form}, box first, an edge through the apex"),
            (&b, &rb, vb),
            (&c, &rc, volume(30.0)),
            volume(30.0) * 0.45f64.powi(3) / 2.0,
            about(2.3, 1.0),
        );
    }
}

/// The volume both cones hold, of half-angles `alpha1`, `alpha2`
/// (degrees), each of height 1 from their common apex along its unit
/// axis `a1`, `a2` (toward its nappe): [`shared_volume`]'s integral over
/// the first cone's cap, the second read at its own aperture.
fn shared_volume_of(alpha1: f64, a1: Vec3<f64>, alpha2: f64, a2: Vec3<f64>) -> f64 {
    let (h1, c2) = (alpha1.to_radians(), alpha2.to_radians().cos());
    let n = 1500;
    let (dt, dp) = (h1 / f64::from(n), 2.0 * PI / f64::from(n));
    let u = Vec3::new(1.0, 0.0, 0.0);
    let u = (u - a1 * u.dot(a1)).normalize();
    let v = a1.cross(u);
    let mut sum = 0.0;
    for i in 0..n {
        let t = (f64::from(i) + 0.5) * dt;
        for j in 0..n {
            let p = (f64::from(j) + 0.5) * dp;
            let d = a1 * t.cos() + (u * p.cos() + v * p.sin()) * t.sin();
            if d.dot(a2) <= c2 {
                continue;
            }
            let reach = (1.0 / d.dot(a1)).min(1.0 / d.dot(a2));
            sum += reach.powi(3) / 3.0 * t.sin() * dt * dp;
        }
    }
    sum
}

/// **Two cones through one apex, across the families of pose the R2
/// probe swept**: apertures `10/10`, `20/50`, `30/30` and `45/30`, the
/// second cone turned about the apex
///
/// - about `z` by half the sum of the half-angles (crossing mid-fan);
/// - about `z` by `0.02` (near-coaxial);
/// - about `z` by the difference of the half-angles plus a tenth of their
///   sum (just past the inner touch);
/// - about the skew axis `(1, 0.3, 1)` by half the sum (crossing off the
///   plane of the axes).
///
/// Both cones tipped, then both revolved: each op at the closed form its
/// intersection's direction integral sets ([`shared_volume_of`]), with
/// the regions at the lattice, and tier 3′ passing: near-coaxial, the
/// wider cone less the narrower is one shell whose apex holds both
/// cones' nappes, the narrower's void nested in the wider's material. The
/// rim germs of the two common rulings
/// must each pair with the apex germ on their own ruling, not with each
/// other across the apex (`boolean::join`'s `two_rulings`).
#[test]
fn two_cones_through_one_apex_build_across_the_pose_families() {
    let down = Vec3::new(0.0, -1.0, 0.0);
    for (alpha1, alpha2) in [(10.0f64, 10.0f64), (20.0, 50.0), (30.0, 30.0), (45.0, 30.0)] {
        let sum = (alpha1 + alpha2).to_radians();
        let diff = (alpha1 - alpha2).abs().to_radians();
        let z = Vec3::new(0.0, 0.0, 1.0);
        for (pose, axis, turn) in [
            ("cross-mid", z, 0.5 * sum),
            ("near-coaxial", z, 0.02),
            ("near the inner touch", z, diff + 0.1 * sum),
            (
                "skew-cross",
                Vec3::new(1.0, 0.3, 1.0).normalize(),
                0.5 * sum,
            ),
        ] {
            let m = Affine3::rotation_about_axis(NORTH, axis, turn);
            let want = shared_volume_of(alpha1, down, alpha2, m.transform_vec(down));
            let (r1, r2) = (alpha1.to_radians().tan(), alpha2.to_radians().tan());
            for ((form, one), (_, two)) in forms(alpha1).into_iter().zip(forms(alpha2)) {
                let what = format!("{alpha1}/{alpha2}, {pose}, {form}");
                let a = finished("a", one, tol());
                let b = moved(&two, m);
                let share = match intersect(&a, &b, tol()) {
                    Ok(BooleanResult::Body(x)) => {
                        topo::test_support::pinned_volume("∩", &x.body, tol()).volume
                    }
                    Ok(BooleanResult::Empty) => 0.0,
                    Err(e) => panic!("{what}: the intersection {e:?}"),
                };
                assert!(
                    (share - want).abs() < 2e-4 * want.max(1.0),
                    "{what}: ∩ {share} against the integral {want}"
                );
                let (ra, rb) = (move || the_cone(r1), move || moved_region(the_cone(r2), m));
                let reach = r1.max(r2) + 1.0;
                four_ops(
                    &what,
                    (&a, &ra, volume(alpha1)),
                    (&b, &rb, volume(alpha2)),
                    share,
                    (
                        Point3::new(-reach, -0.5, -reach),
                        Point3::new(reach, 1.25 + reach, reach),
                    ),
                );
            }
        }
    }
}

/// **A foot a few ε round from a ruling's end is placed on its own side
/// of a cone's face**, on the body two tipped cones share, as built and
/// turned: a circle edge that leaves a cone face at a vertex runs on the
/// face's own parallel there, so the feet of its first points stand level
/// with the vertex, beside the ruling that ends at it. Each is asked at the
/// band its face's trim sets the point door, `9.8ε` and `3ε` from the
/// vertex, and stands where the foot a hundredth on does. Red where a
/// ruling edge beside a leg along the foot's own ruling is left to the crossing reading: none
/// of them is then placed.
#[test]
fn a_foot_beside_a_rulings_end_is_placed_on_its_own_side_of_a_cones_face() {
    use geom::{Curve3, Surface};
    use topo::{FaceContainment, curved_face_containment};
    let eps = tol().eps();
    let wide = geom_core::Band::linear(tol()).unwrap();
    let tipped = |alpha: f64| {
        forms(alpha)
            .into_iter()
            .find(|(form, _)| *form == "tipped")
            .expect("the tipped form")
            .1
    };
    let about = |axis: Vec3<f64>, by: f64| Affine3::rotation_about_axis(NORTH, axis, by);
    let second = moved(
        &tipped(50.0),
        about(Vec3::new(0.0, 0.0, 1.0), 35.0_f64.to_radians()),
    );
    let Ok(BooleanResult::Body(shared)) =
        intersect(&finished("a", tipped(20.0), tol()), &second, tol())
    else {
        panic!("the two cones share a body")
    };
    let shared = shared.body.into_body();
    let generic = Vec3::new(2.0 / 7.0, 3.0 / 7.0, 6.0 / 7.0);
    let turned = moved(&shared, about(generic, 0.7)).into_body();
    for (pose, body) in [("as built", &shared), ("turned", &turned)] {
        let faces = topo::query::all_faces(body);
        let of = |f| -> Vec<topo::EdgeKey> {
            faces
                .iter()
                .filter(|&&g| g != f)
                .filter_map(|&g| topo::query::edges_between(body, f, g))
                .flatten()
                .collect()
        };
        let curve = |e| body.edge(e).unwrap().certified().unwrap();
        let ends = |e| {
            let (c, (t0, t1)) = (curve(e).carrier(), curve(e).params());
            [(c.eval(t0), t0, 1.0), (c.eval(t1), t1, -1.0)]
        };
        let mut asked = 0;
        for &face in &faces {
            let Ok(cone @ Surface::Cone(_)) = body.face_surface(face) else {
                continue;
            };
            let place = |p, band| match curved_face_containment(body, face, p, band) {
                Ok(Some(FaceContainment::In)) => Some(true),
                Ok(Some(FaceContainment::Out)) => Some(false),
                _ => None,
            };
            let fine = topo::test_support::trim_band(body, face, wide).unwrap();
            assert!(fine.escalate() < 1.5 * eps, "{pose}: {fine:?} on {face:?}");
            let own = of(face);
            for edge in topo::query::all_edges(body) {
                let Curve3::Circle(circle) = curve(edge).carrier() else {
                    continue;
                };
                if own.contains(&edge) {
                    continue;
                }
                for (at, t, way) in ends(edge) {
                    let ruling = own.iter().any(|&e| {
                        matches!(curve(e).carrier(), Curve3::Line(_))
                            && ends(e).iter().any(|(p, ..)| (*p - at).norm() < 1e-7)
                    });
                    let on = |metres: f64| {
                        let p = curve(edge)
                            .carrier()
                            .eval(t + way * metres / circle.radius());
                        cone.foot(p).unwrap()
                    };
                    if !ruling {
                        continue;
                    }
                    let want = place(on(0.01), wide);
                    assert!(want.is_some(), "{pose}: the far foot is placed");
                    for off in [3.0, 9.8] {
                        assert_eq!(
                            place(on(off * eps), fine),
                            want,
                            "{pose}: {off} ε along {edge:?} from {at:?}, on {face:?}"
                        );
                        asked += 1;
                    }
                }
            }
        }
        println!("FEET\t{pose}\t{asked}");
        assert!(asked > 0, "{pose}: no foot asked");
    }
}

/// **The body two tipped cones through one apex share is embedded**, in
/// four poses. Apertures 20 and 50, the second turned about `z` by half
/// their sum, both tipped: their intersection's two cone faces share the
/// apex, two rulings, and vertices alone where a section arc ends.
#[test]
fn the_body_two_tipped_cones_share_is_embedded() {
    use topo::FinishedBody;
    use topo::clearance::{Budgets, DEFAULT_MAX_CELL_DEPTH, Embedding, embedded};
    let (alpha1, alpha2) = (20.0f64, 50.0f64);
    let m = Affine3::rotation_about_axis(
        NORTH,
        Vec3::new(0.0, 0.0, 1.0),
        0.5 * (alpha1 + alpha2).to_radians(),
    );
    let tipped = |alpha: f64| {
        forms(alpha)
            .into_iter()
            .find(|(form, _)| *form == "tipped")
            .expect("the tipped form")
            .1
    };
    let (a, b) = (
        finished("a", tipped(alpha1), tol()),
        moved(&tipped(alpha2), m),
    );
    let Ok(BooleanResult::Body(shared)) = intersect(&a, &b, tol()) else {
        panic!("the two cones share a body")
    };
    let generic = Vec3::new(2.0 / 7.0, 3.0 / 7.0, 6.0 / 7.0);
    let rigid = |m: Affine3<f64>| geom_core::test_support::rigid(&m, tol());
    let moved = |m| shared.body.clone().moved(&rigid(m), tol()).unwrap();
    let across = topo::Reflection::across(Point3::new(0.1, -0.2, 0.3), generic, tol()).unwrap();
    for (pose, body) in [
        ("as built", shared.body.clone()),
        (
            "turned",
            moved(Affine3::rotation_about_axis(NORTH, generic, 0.7)),
        ),
        (
            "a hundred units out",
            moved(Affine3::translation(Vec3::new(60.0, -80.0, 0.0))),
        ),
        (
            "mirrored",
            shared.body.clone().mirrored(&across, tol()).unwrap(),
        ),
    ] {
        let report = embedded(
            &body.geometric(),
            body.faces().map(|(k, _)| k).collect(),
            geom_core::Band::linear(tol()).expect("a band"),
            Budgets {
                max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
                max_cell_pairs: 65_536,
            },
        );
        assert_eq!(
            report.verdict,
            Embedding::Embedded,
            "{pose}: {:?}",
            report.receipt
        );
    }
}

/// **Two cones joined at one apex are embedded across the ellipse one cuts on
/// the other's base.** Each pair is tipped, the second turned about it, and
/// united: 20° and 50°, and 45° and 30°, turned by 0.02, where the wider cone
/// holds all of the narrower but a sliver of its foot; and 45° and 30° turned
/// by half their sum, where the two cross, about `z` and about an axis aslant.
/// One face of the pair along the ellipse is a corner past a straight angle,
/// which no reading presents, so the other, a cone's, is signed by the carrier
/// of that one. Red, refused naming the ellipse's edge, if a section ellipse is
/// read by its enclosures alone.
#[test]
fn two_cones_united_at_one_apex_are_embedded_across_their_section_ellipse() {
    use topo::clearance::{Budgets, DEFAULT_MAX_CELL_DEPTH, Embedding, embedded};
    let z = Vec3::new(0.0, 0.0, 1.0);
    let aslant = Vec3::new(1.0, 0.3, 1.0).normalize();
    let half = 37.5_f64.to_radians();
    for (alpha1, alpha2, axis, turn) in [
        (20.0_f64, 50.0_f64, z, 0.02),
        (45.0, 30.0, z, 0.02),
        (45.0, 30.0, z, half),
        (45.0, 30.0, aslant, half),
    ] {
        let tipped = |alpha: f64| one_wrap_edge(cone(alpha), true).0;
        let m = Affine3::rotation_about_axis(NORTH, axis, turn);
        let (a, b) = (
            finished("a", tipped(alpha1), tol()),
            moved(&tipped(alpha2), m),
        );
        let Ok(BooleanResult::Body(whole)) = union(&a, &b, tol()) else {
            panic!("{alpha1} and {alpha2}, turned {turn} about {axis:?}: a union");
        };
        let report = embedded(
            &whole.body.geometric(),
            whole.body.faces().map(|(k, _)| k).collect(),
            geom_core::Band::linear(tol()).unwrap(),
            Budgets {
                max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
                max_cell_pairs: 65_536,
            },
        );
        assert_eq!(
            report.verdict,
            Embedding::Embedded,
            "{alpha1} and {alpha2}, turned {turn} about {axis:?}: {:?}",
            report.receipt
        );
    }
}

/// **A cut that stands off its cone is conceded to `ε` square to the cone, and no
/// further**: the tip of a 65° cone cut 0.1 off square, and the disc that cuts it
/// off moved toward the apex, its edge and the wall left as they stand. Moved
/// 0.95 `ε`, which tier 3 lets it stand off its edge, the disc is up to 0.9 `ε`
/// from the wall along that edge: embedded, by the rule that a distance is
/// conceded within `ε` (`crates/topo/README.md`). Moved 1.65 `ε` it is 1.4 `ε`
/// from the wall at least, and is not. Red if the value along the ellipse is read
/// up to twice what it is, by its first enclosure alone.
#[test]
fn a_cut_off_its_cone_is_conceded_to_epsilon_square_to_the_cone() {
    use topo::clearance::{Budgets, DEFAULT_MAX_CELL_DEPTH, Embedding, embedded};
    let normal = Vec3::new(0.1_f64.sin(), 0.1_f64.cos(), 0.0);
    let plane = topo::test_support::split_plane(Point3::new(0.0, 0.5, 0.0), normal, tol());
    let whole = finished("the cone", one_wrap_edge(cone(65.0), true).0, tol());
    let split = topo::splitting::split(&whole, &plane, tol()).expect("the cut splits");
    let tip = split.above.body().expect("the tip");
    let (key, frame) = tip
        .faces()
        .find_map(|(k, f)| match tip.face_surface(k) {
            Ok(&geom::Surface::Plane { frame }) => Some((f.surface, frame)),
            _ => None,
        })
        .expect("the disc");
    for (off, conceded) in [(0.0, true), (0.95, true), (1.65, false)] {
        let frame = frame.with_origin(frame.origin() + normal * (off * tol().eps()));
        let moved = tip
            .with_surface_moved_for_tests(key, geom::Surface::Plane { frame })
            .unwrap();
        let report = embedded(
            &topo::Geometric::fixture(&moved),
            moved.faces().map(|(k, _)| k).collect(),
            geom_core::Band::linear(tol()).unwrap(),
            Budgets {
                max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
                max_cell_pairs: 1_024,
            },
        );
        assert_eq!(
            report.verdict == Embedding::Embedded,
            conceded,
            "moved {off} ε: {:?}",
            report.verdict
        );
    }
}

/// **A flat face moved into the wall it ends on is never read embedded**, by a
/// large or a small move square to itself: 1.5, 5 and 100 `ε` as built, and 1.5
/// `ε` and a millimetre turned askew. Its edges and the wall are left as they
/// stand, so the two cross along the ellipse that the moved plane cuts on the
/// cone.
///
/// Each kind of pair that reads a section ellipse is asked: a cone's tip and the
/// disc that cuts it off, the disc moved toward the apex, where it is wider than
/// the cone; and two cones united, the base of one round the foot of the other,
/// moved away from the apex, where that foot is wider than the hole. In place
/// each is embedded within the same thousand cell pairs. Red if a value past `ε`
/// is conceded along the ellipse.
#[test]
fn a_flat_face_moved_into_the_wall_across_its_ellipse_is_not_embedded() {
    use topo::clearance::{Budgets, DEFAULT_MAX_CELL_DEPTH, Embedding, embedded};
    let ask = |body: &topo::Body<f64>| {
        embedded(
            &topo::Geometric::fixture(body),
            body.faces().map(|(k, _)| k).collect(),
            geom_core::Band::linear(tol()).unwrap(),
            Budgets {
                max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
                max_cell_pairs: 1_024,
            },
        )
        .verdict
    };
    // The surface of each flat face that a section ellipse bounds.
    let cut_by_an_ellipse = |body: &topo::Body<f64>| {
        let ellipse = |h| {
            let edge = body.get_half_edge(h).unwrap().edge;
            let carrier = body.edge(edge).unwrap().certified().unwrap().carrier();
            matches!(carrier, geom::Curve3::Ellipse(..))
        };
        let on_an_ellipse = |face| {
            let mut loops = body.face(face).unwrap().loops();
            loops.any(|(_, l, _)| match l.boundary {
                topo::LoopBoundary::Cycle { first } => {
                    body.loop_cycle(first).unwrap().into_iter().any(ellipse)
                }
                topo::LoopBoundary::Empty { .. } => false,
            })
        };
        let flat = |f| matches!(body.face_surface(f), Ok(geom::Surface::Plane { .. }));
        let mut cut: Vec<_> = body
            .faces()
            .filter(|&(k, _)| flat(k) && on_an_ellipse(k))
            .map(|(_, f)| f.surface)
            .collect();
        cut.dedup();
        cut
    };
    let z = Vec3::new(0.0, 0.0, 1.0);
    let normal = Vec3::new(0.3_f64.sin(), 0.3_f64.cos(), 0.0);
    let plane = topo::test_support::split_plane(Point3::new(0.0, 0.5, 0.0), normal, tol());
    let whole = finished("the cone", one_wrap_edge(cone(45.0), true).0, tol());
    let split = topo::splitting::split(&whole, &plane, tol()).expect("the cut splits");
    let tip = topo::Body::clone(split.above.body().expect("the tip"));
    let a = finished("a", one_wrap_edge(cone(20.0), true).0, tol());
    let b = moved(
        &one_wrap_edge(cone(50.0), true).0,
        Affine3::rotation_about_axis(NORTH, z, 0.02),
    );
    let Ok(BooleanResult::Body(united)) = union(&a, &b, tol()) else {
        panic!("the union builds")
    };
    let united = topo::Body::clone(&united.body);
    let askew = Affine3::from_parts(
        Affine3::rotation_about_axis(NORTH, Vec3::new(0.4, -0.7, 0.6).normalize(), 1.1).linear,
        Vec3::new(0.3, -1.2, 0.7),
    );
    for (what, body, into) in [("a tip", &tip, 1.0), ("two cones united", &united, -1.0)] {
        let eps = tol().eps();
        for (pose, offs) in [
            (Affine3::identity(), vec![1.5 * eps, 5.0 * eps, 100.0 * eps]),
            (askew, vec![1.5 * eps, 1e-3]),
        ] {
            let body = moved(body, pose);
            let apex = pose.transform_point(NORTH);
            assert_eq!(ask(&body), Embedding::Embedded, "{what}, in place");
            let cut = cut_by_an_ellipse(&body);
            assert!(!cut.is_empty(), "{what}: a flat face ends on an ellipse");
            for key in cut {
                let Ok(&geom::Surface::Plane { frame }) = body.get_surface(key) else {
                    unreachable!("a plane")
                };
                let up = frame.axis() * (apex - frame.origin()).dot(frame.axis()).signum();
                for &off in &offs {
                    let frame = frame.with_origin(frame.origin() + up * (into * off));
                    let crossed = body
                        .with_surface_moved_for_tests(key, geom::Surface::Plane { frame })
                        .unwrap();
                    let verdict = ask(&crossed);
                    assert_ne!(verdict, Embedding::Embedded, "{what}, moved {off:e}");
                }
            }
        }
    }
}

/// **Two parts of a cone glued along their half-planes refuse by name at
/// the apex**, in both orders: the edges of the glued half-planes that the
/// record puts on the other part bound the cone's fans, which have no
/// tangent plane to read them in.
#[test]
fn two_parts_of_a_cone_refuse_their_union_by_name_at_the_apex() {
    let quarter = |turn: f64| {
        let profile = [(0.0, 0.0), (1.0, 0.0), (0.0, 1.0)];
        let part = revolved_about_y(
            profile.map(|(x, y)| (Point2::new(x, y), 0.0)).to_vec(),
            Revolution::Partial(turn),
            tol(),
        );
        finished("a cone's quarter", part, tol())
    };
    let (a, b) = (quarter(PI / 2.0), quarter(-PI / 2.0));
    for (a, b) in [(&a, &b), (&b, &a)] {
        let refused = union(a, b, tol()).unwrap_err();
        assert!(
            matches!(refused.kind(), topo::BooleanErrorKind::VertexPairAtConeApex),
            "{refused:?}"
        );
    }
}

/// The 45° cone twice as high as [`cone`]'s, its apex at the same place.
fn tall_cone() -> topo::Body<f64> {
    revolved_about_y(
        vec![
            (Point2::new(0.0, -1.0), 0.0),
            (Point2::new(2.0, -1.0), 0.0),
            (Point2::new(0.0, 1.0), 0.0),
        ],
        Revolution::Full,
        tol(),
    )
}

/// **A cone less a shorter one tipped at its apex is embedded**: two of half a
/// right angle's aperture, 1 and 2 high, the taller turned 0.6 about the apex.
/// The cut leaves a notch in the taller wall between two rulings that meet at the
/// apex, so every cell at the apex between them is near both, at any size. Red,
/// out of cell pairs, if no such cell is dropped or parted there.
#[test]
fn a_cone_less_a_shorter_one_tipped_at_its_apex_is_embedded() {
    use topo::clearance::{Budgets, DEFAULT_MAX_CELL_DEPTH, Embedding, embedded};
    let tall = moved(
        &one_wrap_edge(tall_cone(), true).0,
        Affine3::rotation_about_axis(NORTH, Vec3::new(0.0, 0.0, 1.0), 0.6),
    );
    let short = finished("the shorter", one_wrap_edge(cone(45.0), true).0, tol());
    let Ok(BooleanResult::Body(built)) = subtract(&tall, &short, tol()) else {
        panic!("the difference builds")
    };
    let report = embedded(
        &built.body.geometric(),
        built.body.faces().map(|(k, _)| k).collect(),
        geom_core::Band::linear(tol()).expect("a band"),
        Budgets {
            max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
            max_cell_pairs: 65_536,
        },
    );
    assert_eq!(report.verdict, Embedding::Embedded, "{:?}", report.receipt);
    assert!(report.receipt.splits < 2_000, "{:?}", report.receipt);
}

/// **Two cones united at one apex are not refused beside it**: two of
/// half-angles 20 and 50 about two turns of half their sum, and two of 45
/// degrees and heights 1 and 2 turned 1.1. The turned cone's wrap seam leaves
/// the other's face at the apex, and the other cone goes on under it where that
/// face does not. None is refused on that seam's rest. The first two are embedded,
/// their section an ellipse that each cone is read along; the third, whose section
/// is a hyperbola, is embedded or refused at it for the certificate there
/// (`Uncertified` at `Departure`), which it is today at `ε` 1e-9, 1e-6 and
/// 1.37e-12 alike. Red where no cell within the band of a cone's apex is placed
/// off its face, and for the first two where a section ellipse is read by its
/// enclosures alone.
#[test]
fn two_cones_united_at_one_apex_are_not_refused_beside_it() {
    use topo::clearance::{
        Budgets, CertificateArm, DEFAULT_MAX_CELL_DEPTH, Embedding, EngineRefusal, embedded,
    };
    let z = Vec3::new(0.0, 0.0, 1.0);
    let skew = Vec3::new(1.0, 0.3, 1.0).normalize();
    let half = 35f64.to_radians();
    for (what, still, turned, axis, turn, elliptic) in [
        ("20 and 50 about z", cone(20.0), cone(50.0), z, half, true),
        ("20 and 50 aslant", cone(20.0), cone(50.0), skew, half, true),
        (
            "45 and 45, twice as tall",
            cone(45.0),
            tall_cone(),
            z,
            1.1,
            false,
        ),
    ] {
        let a = finished("a", one_wrap_edge(still, true).0, tol());
        let b = moved(
            &one_wrap_edge(turned, true).0,
            Affine3::rotation_about_axis(NORTH, axis, turn),
        );
        let Ok(BooleanResult::Body(built)) = union(&a, &b, tol()) else {
            panic!("{what}: the union builds")
        };
        let report = embedded(
            &built.body.geometric(),
            built.body.faces().map(|(k, _)| k).collect(),
            geom_core::Band::linear(tol()).expect("a band"),
            Budgets {
                max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
                max_cell_pairs: 65_536,
            },
        );
        let at_its_section = matches!(
            report.verdict,
            Embedding::Refused(EngineRefusal::Uncertified {
                arm: CertificateArm::Departure,
                ..
            })
        );
        assert!(
            report.verdict == Embedding::Embedded || (at_its_section && !elliptic),
            "{what}: {:?}",
            report.verdict
        );
    }
}
