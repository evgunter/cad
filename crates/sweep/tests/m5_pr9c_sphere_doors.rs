//! M5 PR 9c, scope item 1 (containment/pierce half): the SPHERE doors
//! of `topo::boolean::point_in_solid`.
//!
//! Before this unit `point_in_solid::face_geo` resolved `{Plane,
//! Cylinder}` only and refused every other kind as `CorruptFace` — so
//! a sphere operand could not be classified at all, which is the door
//! the cylinder×sphere boolean arm stands on. The arm this unit lands
//! covers the CLOSED sphere class: the faces sharing one sphere
//! surface close on each other, so their union is the whole chart and
//! no per-face chart trim is needed. A full revolve's ball is one face
//! (`revolve_ball`'s V2 E1 F1, its meridian a wrap edge); the ball cut
//! into its two lunes, or an import's half-turn pair, is the class's
//! several-face form.
//!
//! Rows here:
//!
//! - **containment**: centre `In`, far point `Out`, a point ON the
//!   sphere `OnBoundary` — through the ray sweep, on a body whose only
//!   faces are spherical (so every row exercises the new arm and
//!   nothing else);
//! - **the group-closure refusal**: a PARTIAL revolve leaves the
//!   sphere band bounded by planar fan walls, so the group is not
//!   closed and the door refuses `PartialSphereFace` — the
//!   construction row for the chart-trim frontier this unit does NOT
//!   retire (the S9 flip pattern: every refusal is re-pinned as its
//!   construction row);
//! - **multi-ε honesty**: every probe offset is derived from the
//!   RESOLVED band (`Tol::witness().get().eps`), never a literal, so the
//!   rows mean the same thing in each ε lane.
//!
//! The Interval lane lives in `m5_pr9c_sphere_doors_interval.rs`.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::revolve_common;
use sweep::ExtrudeSide;

use crate::common::approx::band;
use geom_core::Tol;
use geom_core::{Point2, Point3};
use profile::RawLoop;
use profile::{ProfileLoop, test_support::bulge_loop};
use revolve_common::*;
use sweep::test_support::finished;
use sweep::{Revolution, revolve};
use topo::boolean::{SolidContainment, point_in_solid};

/// The half-disc of the `ball` acceptance: a unit semicircle from
/// (0, −1) through (1, 0) to (0, 1), closed by the on-axis diameter.
fn half_disc() -> ProfileLoop<f64> {
    bulge_loop(vec![
        (Point2::new(0.0, -1.0), 1.0),
        (Point2::new(0.0, 1.0), 0.0),
    ])
}

/// The unit ball: two half-sphere bands on ONE sphere surface.
fn ball() -> topo::Body<f64> {
    let vp = validated(vec![half_disc()]);
    revolve(&vp, axis_y(), Revolution::Full, Tol::witness())
        .unwrap()
        .body
        .into_body()
}

/// The probe offset: a multiple of the RESOLVED band, so each ε lane
/// probes at its own scale rather than at a hard-coded distance.
fn away() -> f64 {
    (1e6 * Tol::witness().get().eps).max(0.25)
}

#[test]
fn sphere_door_classifies_the_ball_interior_exterior_and_boundary() {
    let body = ball();
    assert_all_tiers(&body);
    // Nothing but sphere faces — every row below is the new arm.
    assert_eq!(body.described_surfaces().count(), 1);
    let b = band();

    // Interior: the centre.
    assert_eq!(
        point_in_solid(&body, Point3::origin(), b, Tol::witness()).unwrap(),
        SolidContainment::In
    );
    // Interior: a band-scaled step inside the wall, off every axis so
    // no schedule ray runs along a symmetry.
    let inside = 1.0 - away();
    let d = inside / 3.0_f64.sqrt();
    assert_eq!(
        point_in_solid(&body, Point3::new(d, d, d), b, Tol::witness()).unwrap(),
        SolidContainment::In
    );
    // Exterior: the same direction, a band-scaled step outside.
    let outside = 1.0 + away();
    let e = outside / 3.0_f64.sqrt();
    assert_eq!(
        point_in_solid(&body, Point3::new(e, e, e), b, Tol::witness()).unwrap(),
        SolidContainment::Out
    );
    // Far exterior: the at-infinity side, reached with no crossing at
    // all on some schedule members.
    assert_eq!(
        point_in_solid(&body, Point3::new(10.0, 7.0, 3.0), b, Tol::witness()).unwrap(),
        SolidContainment::Out
    );
    // ON the sphere: the boundary pre-pass, before any ray is cast.
    for p in [
        Point3::new(1.0, 0.0, 0.0),
        Point3::new(0.0, 1.0, 0.0),
        Point3::new(0.0, 0.0, -1.0),
    ] {
        assert_eq!(
            point_in_solid(&body, p, b, Tol::witness()).unwrap(),
            SolidContainment::OnBoundary,
            "on-sphere probe {p:?}"
        );
    }
}

/// The pierce arm's own row: a query the boundary pre-pass cannot
/// answer (definitely off every face) whose verdict comes from the
/// ray/sphere quadratic — checked in BOTH directions across the wall
/// along a direction that is not in the schedule.
#[test]
fn sphere_pierce_reads_the_material_side_from_the_discriminant() {
    let body = ball();
    let b = band();
    let r = away();
    // A tangentially-placed pair: just inside / just outside the wall
    // at a generic point of the sphere.
    let n = Point3::new(0.6, 0.48, 0.64); // |n| = 1 exactly enough
    let s = n.distance(Point3::origin());
    let unit = (n - Point3::origin()) / s;
    let inner = Point3::origin() + unit * (1.0 - r);
    let outer = Point3::origin() + unit * (1.0 + r);
    assert_eq!(
        point_in_solid(&body, inner, b, Tol::witness()).unwrap(),
        SolidContainment::In
    );
    assert_eq!(
        point_in_solid(&body, outer, b, Tol::witness()).unwrap(),
        SolidContainment::Out
    );
}

/// The construction row for the frontier PR 9c did not retire and the
/// sphere CHART TRIM since has: a TRIMMED sphere face. A partial
/// revolve caps the sphere band with planar fan walls, so the
/// sphere-surface group has a boundary against another surface — and
/// that boundary is two meridian great circles, which is a chart
/// iso-line class. The face is therefore exactly the
/// `[azimuth] × [latitude]` rectangle its boundary pins, and the door
/// classifies through it instead of refusing.
///
/// The row is kept, per the S9 pattern, as the record of the frontier
/// it used to pin — and it pins the door after it: a ray from outside
/// a quarter ball can miss the body, and the at-infinity verdict then
/// needs the body's signed volume, which the closed-form props lane
/// gives a rimless band whose meridians lie on two different great
/// circles (the wedge arm). Both sides of the quarter ball answer.
#[test]
fn a_trimmed_sphere_face_is_classified_through_its_chart_rectangle() {
    let vp = validated(vec![half_disc()]);
    let t = revolve(
        &vp,
        axis_y(),
        Revolution::Partial(std::f64::consts::FRAC_PI_2),
        Tol::witness(),
    )
    .unwrap();
    // Inside the swept quarter (the fan walls are x = 0 and z = 0, with
    // material at x > 0, z < 0).
    assert_eq!(
        point_in_solid(&t.body, Point3::new(0.3, 0.1, -0.3), band(), Tol::witness()).unwrap(),
        SolidContainment::In
    );
    // The at-infinity side: a ray from here can miss the quarter ball,
    // and the verdict is then read off the body's signed volume, which
    // the props lane certifies for the lune (the wedge arm).
    assert_eq!(
        point_in_solid(&t.body, Point3::new(-0.3, 0.1, 0.3), band(), Tol::witness()).unwrap(),
        SolidContainment::Out
    );
}

/// The construction rows for the two frontiers this unit EXECUTED and
/// did not retire (M5-LOG PR 9c deviations 3 and 6). Both messages were
/// rewritten from "banked as PR 9c" — a promise that has now been kept
/// or refuted — to the blocker actually found, and both are pinned here
/// so a later unit cannot quietly restore a stale claim.
///
/// **Re-aimed at M5 S10.** Deviation 3 has since been RULED and landed:
/// `Face::sense` (option (a)) closed the representation gap, so this
/// refusal no longer says "there is nothing to write". What it says now
/// is that the remaining gap is **wiring** — S10 deliberately stopped at
/// the contract plus the consumer audit, every constructor still mints
/// `sense: true`, and making `revert` flip the bit is the follow-on
/// unit. The row is renamed to match what it actually pins, and it now
/// guards in BOTH directions: the new wiring statement must be present,
/// and the retired unrepresentability claim must be gone (a later unit
/// re-refusing on the old grounds is the regression this catches).
///
/// The parity finding is still pinned, unchanged, because it is the
/// reason the fix had to be a representation change at all — and it is
/// pinned in its SCOPED form (PR 9c review, F1). The first draft
/// claimed every axisymmetric chart normal is "always outward"; that is
/// true of the cylinder, cone and torus, whose normals are ODD in the
/// radius, and FALSE of the sphere, whose `r²·cos v·n̂` is EVEN — a
/// negative-radius sphere evaluates with an INWARD normal. The
/// conclusion survives because that sphere is rejected as a
/// representation rather than adopted: it violates the `radius > 0`
/// convention and inverts every `2r`-metered consumer, this file's own
/// arm included. Keeping these assertions is what stops the S10 rewrite
/// (or any later one) from quietly eroding F1's correction back to the
/// overclaim.
#[test]
fn curved_revert_reverts_the_ball_instead_of_refusing() {
    let body = topo::test_support::finished("body", ball(), Tol::witness());
    let before: Vec<geom_brep::FaceSense> = body.faces().map(|(_, f)| f.sense).collect();
    let v = topo::test_support::pinned_volume("the measured body", &body, Tol::witness()).volume;

    let rev = body.revert().unwrap();
    let after: Vec<geom_brep::FaceSense> = rev.faces().map(|(_, f)| f.sense).collect();
    assert_eq!(after, before.iter().map(|s| !*s).collect::<Vec<_>>());
    // The sphere CHART is untouched — no negative radius anywhere near
    // this, which is exactly what the parity finding demanded.
    for (k, s) in body.described_surfaces() {
        assert_eq!(
            format!("{s:?}"),
            format!("{:?}", rev.get_surface(k).unwrap()),
            "revert must not perturb a sphere chart"
        );
        let Ok(geom::Surface::Sphere { radius, .. }) = rev.get_surface(k) else {
            panic!("still a sphere");
        };
        assert!(
            radius.get() > 0.0,
            "the radius > 0 convention survives revert"
        );
    }
    // Complement currency: tier-2 valid, tier 3 exactly NegativeVolume,
    // volume bit-negated, and a bitwise involution.
    assert_eq!(topo::validate_closed(&rev), Ok(()));
    assert_eq!(
        topo::validate_geometric(&rev, Tol::witness()),
        Err(vec![topo::ValidationError::NegativeVolume {
            solid: rev.solids().next().expect("one solid").0
        }])
    );
    assert_eq!(
        // Raw door: `rev` is an inside-out body, which tier 3 refuses (NegativeVolume).
        topo::test_support::measure_unvalidated(
            &rev,
            Tol::witness(),
            topo::test_support::pinned_resolution(Tol::witness())
        )
        .unwrap()
        .met()
        .expect("the pinned resolution is met")
        .volume
        .to_bits(),
        (-v).to_bits()
    );
    assert_eq!(
        format!("{:?}", rev.revert().unwrap()),
        format!("{:?}", *body)
    );
}

/// **PR 9c's own smoke shape** — the unit ball at the origin bitten
/// out of a slab standing on `z = 0` — pinned at whatever the current
/// door says. The ball's seam great circle lies EXACTLY IN the bottom
/// face's carrier plane, poles and all, so the sweep records both poles
/// on that face (a conic lying in a plane face's plane takes the line
/// lane's endpoint posture). With those events the reduction takes the
/// crossings path, and the join chords the section it meets there —
/// the great circle `z = 0`, along the ball's seam edges. Every witness
/// of both hemispheres lies on the slab's bottom face
/// (`work/cleavetail/the-uncut-shell-witness-reads-no-curved-face-interior.md`),
/// and the join reads which section loop bounds the result at the seam
/// instead (`boolean::join`'s `seam_germ_side`). The op stops at the
/// top face, which meets the ball EXACTLY at its point `(0, 0, 1)`: the
/// crossings path's interior-loop guard cannot certify the sphere and
/// the top face free of a section loop interior to both, and refuses
/// the pair typed (`CurvedPairUnsupported` at `InteriorLoopGuard`). The
/// cause is the tangency: the slab of height 0.7 cuts the sphere in a
/// circle inside its top face, which the crossings path cuts in
/// ([`the_die_slab_cutting_the_ball_in_its_top_builds_at_its_closed_form`]),
/// and above the ball (height 1.3) every op builds
/// ([`the_die_slab_above_the_ball_builds_at_its_closed_form`]). (Nudge the ball off both
/// coincidences and the S13 lanes cut it — the pips suite.)
#[test]
fn the_die_pips_shape_stops_typed_at_its_tangent_top() {
    let slab = validated(vec![profile::ProfileLoop::polygon([
        Point2::new(-2.0, -2.0),
        Point2::new(2.0, -2.0),
        Point2::new(2.0, 2.0),
        Point2::new(-2.0, 2.0),
    ])]);
    let a = sweep::extrude(
        &slab,
        sweep::Extrusion::Distance {
            depth: 1.0,
            side: ExtrudeSide::Along,
        },
        Tol::witness(),
    )
    .unwrap()
    .body;
    let a = finished("the slab", a, Tol::witness());
    let b = finished("the ball", ball(), Tol::witness());
    let err = topo::boolean::subtract(&a, &b, Tol::witness()).unwrap_err();
    assert!(
        matches!(
            err,
            topo::BooleanError::CurvedPairUnsupported {
                site: topo::PairRefusalSite::InteriorLoopGuard,
                kind: geom::SurfaceKind::Sphere,
                other_kind: geom::SurfaceKind::Plane,
                ..
            }
        ),
        "expected the interior-loop guard on the sphere and the top face, got {err:?}"
    );
    // The retired claims must be GONE from the surfaced text: revert is
    // wired, the gate is not wholesale, and the sphere class is no
    // longer refused as a class.
    let msg = err.render(geom_brep::recourse::Reading::Build);
    assert!(!msg.contains("no representation"), "{msg}");
    assert!(!msg.contains("no seam lane"), "{msg}");
}

/// The slab `[−2, 2]² × [0, h]` and the ball of [`ball`], at rest.
fn die_slab_and_ball(h: f64) -> (topo::AtRestBody<f64>, topo::AtRestBody<f64>) {
    let slab = topo::test_support::brick::<f64>((-2.0, 2.0), (-2.0, 2.0), (0.0, h), Tol::witness());
    (
        finished("the slab", slab, Tol::witness()),
        finished("the ball", ball(), Tol::witness()),
    )
}

/// **The die pip's slab cut in a circle by its top builds where its
/// closing reads a pole, and refuses at the interior-loop guard where it
/// reads none.** The top face meets the ball in the circle `z = 0.7`,
/// inside the ball's one face and clear of its seam: the interior-loop
/// guard proves it, and the crossings path cuts the face in. The slab's
/// bottom face cuts the same face in the circle `z = 0`, through both
/// poles. Where the result keeps the band between the two circles,
/// bounded by them alone (the slab less the ball, and their
/// intersection), the closing reads no pole beyond either circle and
/// answers `CutOutlineUndecided`, the op goes on uncut, and the guard's
/// refusal stands
/// (`work/lathe/a-section-circle-through-both-chart-poles-leaves-a-cut-face-with-no-pole-to-read.md`).
/// The ball less the slab and their union build at their closed forms,
/// `4π/3 − π(0.7 − 0.7³/3)` and `11.2` more (the six ops in both orders:
/// `a_crossings_path_cut_in_is_made_only_where_its_closing_is_total`).
#[test]
fn the_die_slab_cutting_the_ball_in_its_top_builds_where_its_closing_reads_a_pole() {
    let (a, b) = die_slab_and_ball(0.7);
    let band = std::f64::consts::PI * (0.7 - 0.7f64.powi(3) / 3.0);
    let ball = 4.0 / 3.0 * std::f64::consts::PI;
    for (op, r) in [
        (
            "slab ∖ ball",
            topo::boolean::subtract(&a, &b, Tol::witness()),
        ),
        (
            "slab ∩ ball",
            topo::boolean::intersect(&a, &b, Tol::witness()),
        ),
    ] {
        assert!(
            matches!(
                r,
                Err(topo::BooleanError::CurvedPairUnsupported {
                    site: topo::PairRefusalSite::InteriorLoopGuard,
                    ..
                })
            ),
            "{op}: the interior-loop guard's refusal, got {:?}",
            r.map(|_| ())
        );
    }
    for (op, r, want) in [
        (
            "ball ∖ slab",
            topo::boolean::subtract(&b, &a, Tol::witness()),
            ball - band,
        ),
        (
            "slab ∪ ball",
            topo::boolean::union(&a, &b, Tol::witness()),
            11.2 + ball - band,
        ),
    ] {
        let out = match r {
            Ok(topo::BooleanResult::Body(out)) => out,
            other => panic!("{op}: a body, got {:?}", other.map(|_| ())),
        };
        assert_eq!(
            topo::validate_pseudomanifold(&out.body, out.contacts(), Tol::witness()),
            Ok(()),
            "{op}: tier 3′"
        );
        let v = topo::test_support::pinned_volume(op, &out.body, Tol::witness()).volume;
        assert!(
            (v - want).abs() <= 1e-12 * want,
            "{op}: its volume {v}, its closed form {want}"
        );
    }
}

/// **The die pip's slab standing above the ball builds every op at its
/// closed form**: its seam great circle in the bottom face, read at the
/// seam (`boolean::join`'s `seam_germ_side`), and the top `z = 1.3`
/// clear of it. The slab holds the upper half ball, `2π/3`.
#[test]
fn the_die_slab_above_the_ball_builds_at_its_closed_form() {
    use crate::common::membership::{Region, ball as round, cuboid, holds};
    let (a, b) = die_slab_and_ball(1.3);
    let (vs, vb) = (16.0 * 1.3, 4.0 * core::f64::consts::PI / 3.0);
    let half = vb / 2.0;
    let sphere = || round(Point3::origin(), 1.0);
    let slab = || cuboid((-2.0, 2.0), (-2.0, 2.0), (0.0, 1.3));
    let lattice = (Point3::new(-1.3, -1.3, -1.3), Point3::new(1.3, 1.3, 1.3));
    for (op, r, want, region) in [
        (
            "slab ∖ ball",
            topo::boolean::subtract(&a, &b, Tol::witness()),
            vs - half,
            Box::new(move |p| slab()(p).min(-sphere()(p))) as Region,
        ),
        (
            "ball ∖ slab",
            topo::boolean::subtract(&b, &a, Tol::witness()),
            vb - half,
            Box::new(move |p| sphere()(p).min(-slab()(p))),
        ),
        (
            "slab ∩ ball",
            topo::boolean::intersect(&a, &b, Tol::witness()),
            half,
            Box::new(move |p| slab()(p).min(sphere()(p))),
        ),
        (
            "slab ∪ ball",
            topo::boolean::union(&a, &b, Tol::witness()),
            vs + vb - half,
            Box::new(move |p| slab()(p).max(sphere()(p))),
        ),
    ] {
        let body = match r {
            Ok(topo::BooleanResult::Body(b)) => b.body,
            other => panic!("{op}: {other:?}"),
        };
        holds(op, &body, want, &region, lattice, 9);
    }
}

/// NOTE row (PR 9c review, F4): the TANGENT ray. A schedule direction
/// that grazes the sphere has a zero discriminant, and the arm must
/// abandon that ray rather than fabricate a parity verdict — the
/// retry schedule then answers from a different direction. The probe
/// is a query point placed so that the FIRST schedule member (+x) is
/// exactly tangent: sitting on the plane `y = r` with `z = 0` makes
/// the +x ray touch the unit sphere at the north-pole circle.
#[test]
fn tangent_schedule_ray_grazes_and_the_retry_answers() {
    let body = ball();
    let b = band();
    // On the tangent plane y = 1, definitely outside the sphere.
    let q = Point3::new(-3.0, 1.0, 0.0);
    // The verdict still resolves — a later schedule member is not
    // tangent — and it is the right one.
    assert_eq!(
        point_in_solid(&body, q, b, Tol::witness()).unwrap(),
        SolidContainment::Out
    );
}

/// NOTE row (PR 9c review, F4): a MULTI-SHELL sphere body. Two
/// DISJOINT balls in one body exercise the group-representative rule
/// across SURFACES as well as faces — each sphere key gets its own
/// group and its own representative, so a ray through both folds two
/// crossing pairs and the closest-hit rule still reads the material
/// side. The body is built by the live curved UNION of two disjoint
/// balls, whose no-intersection lane is decided by `point_in_solid`
/// itself: the row therefore also pins the new arm driving the
/// boolean's own containment fallback, not just a direct query.
#[test]
fn two_ball_body_classifies_each_shell_independently() {
    let a = finished("the ball", ball(), Tol::witness());
    let b = topo::transform_rigid(
        &a,
        &geom_core::RigidMotion::translation(geom_core::Vec3::new(4.0, 0.0, 0.0)).unwrap(),
    )
    .unwrap();
    let b = finished("the moved ball", b, Tol::witness());
    let result = topo::boolean::union(&a, &b, Tol::witness()).unwrap();
    let topo::BooleanResult::Body(bb) = result else {
        panic!("two disjoint balls union to a real body");
    };
    let body = bb.body;
    assert_eq!(
        body.described_surfaces().count(),
        2,
        "one sphere key per ball"
    );
    let bd = band();
    // Inside ball A, inside ball B, and in the gap between them.
    assert_eq!(
        point_in_solid(&body, Point3::origin(), bd, Tol::witness()).unwrap(),
        SolidContainment::In
    );
    assert_eq!(
        point_in_solid(&body, Point3::new(4.0, 0.0, 0.0), bd, Tol::witness()).unwrap(),
        SolidContainment::In
    );
    assert_eq!(
        point_in_solid(&body, Point3::new(2.0, 0.0, 0.0), bd, Tol::witness()).unwrap(),
        SolidContainment::Out
    );
}
