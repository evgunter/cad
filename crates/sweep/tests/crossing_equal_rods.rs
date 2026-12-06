//! **Two radius-1 rods on crossing axes, one mitred by their bisector
//! plane.**
//!
//! - `A`: a rod about `z` over `z ∈ [−3, 3]` less the half-space under
//!   `z = x`, so its bottom rim is the ellipse `z = x` on its wall;
//! - `B`: a rod about `x` over `x ∈ [x0, 3]`. Its wall holds `A`'s rim,
//!   since `z = x` is a bisector plane of the two walls; its end cap at
//!   `x0 > 0` keeps the second ellipse `z = −x` and the walls' tangent
//!   points `(0, ±1, 0)` out of both solids.
//!
//! Each rod is spun about its own axis, which moves its seam rulings.
//! The closed forms: `vol A = 3π`, `vol B = (3 − x0)π`, and over
//! `x ∈ [x0, 1]` the two share the part of `B`'s disc above `z = x`,
//! `acos x − x√(1 − x²)`, whose integral is
//! `[x·acos x − √(1 − x²) + (1 − x²)^{3/2}/3]` from `x0` to `1`
//! ([`shared`]).
//!
//! The germ runs along `A`'s ellipse edge inside `B`'s wall, so the join
//! reads the walls' axes, finds them apart, and hands the germ to the
//! edge-plane lane rather than the parallel pair's radical plane. That
//! lane copies its edge on the edge's own side, the ellipse's own curve.
//! Past the copy, at every spin pinned, every op builds a sound body at
//! its closed form, the walls' own section riding the carried lane. Above
//! ε = 1e-12 the certified enclosure is wider than `differential`'s
//! budget (to `1.1e-5` m³ at ε = 1e-9, `5.7e-5` at 1e-6), so it is
//! judged against [`PAD_CEILING`]. An op that refuses `UnpairedLooseEnds`
//! (`honejoin/the-edge-plane-lane-copies-no-ellipse-edge`), as every op
//! off spins `(0, 0)` did under the retired bisector lane, moves the
//! pins.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{FRAC_PI_2, PI};

use crate::common::differential::{VOLUME_PAD_BUDGET, Verdict, judged_within, outcome};
use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
use sweep::test_support::{brick, finished};
use topo::{AtRestBody, BooleanError, BooleanResult, JoinError};

/// A rod of radius 1 about `z` over `z ∈ [z0, z1]`, spun `spin` about
/// `z`.
fn rod(spin: f64, (z0, z1): (f64, f64)) -> AtRestBody<f64> {
    let tol = Tol::witness();
    let rod = sweep::test_support::prism_at(
        vec![(Point2::new(-1.0, 0.0), 1.0), (Point2::new(1.0, 0.0), 1.0)],
        z0,
        z1 - z0,
        tol,
    );
    let rod = finished("the rod", rod, tol);
    let m = Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_z(), spin);
    finished(
        "the spun rod",
        topo::transform_rigid(&rod, &geom_core::test_support::rigid(&m, tol)).unwrap(),
        tol,
    )
}

/// `A`: [`rod`] over `z ∈ [−3, 3]` less the half-space under `z = x`.
fn mitred(spin: f64) -> AtRestBody<f64> {
    mitred_off(spin, 0.0, 0.0)
}

/// [`mitred`] with its cutting plane turned `eta` about the `y` axis off
/// `z = x` and moved `shift` along its own normal.
fn mitred_off(spin: f64, eta: f64, shift: f64) -> AtRestBody<f64> {
    let tol = Tol::witness();
    let tilt = Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_y(), -PI / 4.0 + eta);
    let slab = brick((-50.0, 50.0), (-50.0, 50.0), (-100.0, shift), tol);
    let under = finished(
        "the half-space under z = x",
        topo::transform_rigid(&slab, &geom_core::test_support::rigid(&tilt, tol)).unwrap(),
        tol,
    );
    match topo::subtract(&rod(spin, (-3.0, 3.0)), &under, tol) {
        Ok(BooleanResult::Body(b)) => b.body,
        other => panic!("the mitred rod builds: {other:?}"),
    }
}

/// `B`: [`rod`] over `[x0, 3]` turned onto `x`.
fn crossing(spin: f64, x0: f64) -> AtRestBody<f64> {
    let tol = Tol::witness();
    let m = Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_y(), FRAC_PI_2);
    finished(
        "the crossing rod",
        topo::transform_rigid(
            &rod(spin, (x0, 3.0)),
            &geom_core::test_support::rigid(&m, tol),
        )
        .unwrap(),
        tol,
    )
}

/// The volume `A` and `B` share for `B` from `x0`.
fn shared(x0: f64) -> f64 {
    let f = |x: f64| x * x.acos() - (1.0 - x * x).sqrt() + (1.0 - x * x).powf(1.5) / 3.0;
    f(1.0) - f(x0)
}

/// How one op ends past the edge-plane lane's copy of `A`'s ellipse
/// edge.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Ending {
    /// A body `differential` judges `SOUND` against an enclosure no
    /// wider than [`PAD_CEILING`].
    Builds,
    /// The join's loose ends left unpaired.
    LooseEnds,
}

/// The lines of the six ops at `(spin A, spin B, x0)` that do not end
/// as `want`, each with what it did against its closed form.
fn not_ending((sa, sb, x0): (f64, f64, f64), want: Ending) -> Vec<String> {
    let tol = Tol::witness();
    let (a, b) = (mitred(sa), crossing(sb, x0));
    let (va, vb, s) = (3.0 * PI, (3.0 - x0) * PI, shared(x0));
    let mut lines = Vec::new();
    for (op, r, volume) in [
        ("A ∪ B", topo::union(&a, &b, tol), va + vb - s),
        ("B ∪ A", topo::union(&b, &a, tol), va + vb - s),
        ("A ∩ B", topo::intersect(&a, &b, tol), s),
        ("B ∩ A", topo::intersect(&b, &a, tol), s),
        ("A ∖ B", topo::subtract(&a, &b, tol), va - s),
        ("B ∖ A", topo::subtract(&b, &a, tol), vb - s),
    ] {
        let loose = matches!(
            &r,
            Err(BooleanError::Join(j)) if matches!(j.error(), JoinError::UnpairedLooseEnds { .. })
        );
        let (ending, line) = if loose {
            (Some(Ending::LooseEnds), outcome(r, volume, tol))
        } else {
            let j = judged_within(r, Some(volume), tol, PAD_CEILING);
            (
                (j.verdict == Verdict::Sound).then_some(Ending::Builds),
                j.line,
            )
        };
        if ending != Some(want) {
            lines.push(format!(
                "spins ({sa}, {sb}), B from x = {x0} | {op} | {line}"
            ));
        }
    }
    lines
}

/// **The crossing pair is not read as parallel**: at the row's pose
/// every op in both orders gets past the edge-plane lane's copy of the
/// ellipse edge and builds a sound body at its closed form, and none
/// refuses at the parallel pair's radical plane (`JoinDesync`). An op
/// that refuses moves this pin.
#[test]
fn crossing_rods_build_past_the_ellipse_edge_copy() {
    let moved = not_ending((0.4, 0.3, 0.2), Ending::Builds);
    assert!(
        moved.is_empty(),
        "every op builds at its closed form\n{}",
        moved.join("\n")
    );
}

/// [`crossing_rods_build_past_the_ellipse_edge_copy`] at two more spin
/// pairs, both seam rulings at `±x` among them, and with `B` from
/// `x = 0.5`: every op builds.
#[test]
fn crossing_rods_build_past_the_ellipse_edge_copy_at_every_spin() {
    let moved: Vec<String> = [
        ((1.0, -0.7, 0.2), Ending::Builds),
        ((0.0, 0.0, 0.2), Ending::Builds),
        ((0.4, 0.3, 0.5), Ending::Builds),
    ]
    .into_iter()
    .flat_map(|(pose, want)| not_ending(pose, want))
    .collect();
    assert!(
        moved.is_empty(),
        "each pose builds at its closed form\n{}",
        moved.join("\n")
    );
}

/// **The shared volume's closed form agrees with a slicing**: Simpson
/// over `x` of the area of `B`'s unit disc above `z = x`, itself
/// integrated by Simpson over `z`.
#[test]
fn the_shared_closed_form_agrees_with_a_slicing() {
    let simpson = |f: &dyn Fn(f64) -> f64, lo: f64, hi: f64| {
        let n = 2000;
        let h = (hi - lo) / f64::from(n);
        let sum: f64 = (0..=n)
            .map(|i| {
                let w = if i == 0 || i == n {
                    1.0
                } else if i % 2 == 1 {
                    4.0
                } else {
                    2.0
                };
                w * f(lo + h * f64::from(i))
            })
            .sum();
        sum * h / 3.0
    };
    for x0 in [0.2, 0.5] {
        let area = |x: f64| simpson(&|z: f64| 2.0 * (1.0 - z * z).max(0.0).sqrt(), x, 1.0);
        let sliced = simpson(&area, x0, 1.0);
        assert!(
            (sliced - shared(x0)).abs() < 1e-5,
            "x0 {x0}: sliced {sliced}, closed form {}",
            shared(x0)
        );
    }
}

/// The widest certified volume enclosure (`volume_pad`, m³) these
/// bodies are judged against at any ε the suite runs, in place of
/// `differential::VOLUME_PAD_BUDGET`, which they do not meet above
/// ε = 1e-12: measured at review of PR 5940 (2026-10-28) at most
/// `5.7e-5` for the rods and `4.3e-4` for the halves (ε = 1e-6),
/// `1.1e-5` and `6.6e-6` at 1e-9.
const PAD_CEILING: f64 = 1e-3;

/// How far the enclosure's midpoint may sit from the closed form, m³:
/// measured at review at most `1.4e-6` (the rods' intersection, ε =
/// 1e-6) and under `1e-7` everywhere else.
const MIDPOINT: f64 = 1e-5;

/// `r` judged `SOUND` against [`PAD_CEILING`], its enclosure's midpoint
/// within [`MIDPOINT`] of `want`, and at ε ≤ 1e-12 its enclosure within
/// `differential`'s own budget. The failing line otherwise.
fn held(
    what: &str,
    r: Result<BooleanResult<f64>, BooleanError>,
    want: f64,
    tol: Tol,
) -> Option<String> {
    let j = judged_within(r, Some(want), tol, PAD_CEILING);
    let midpoint = j.volume.is_some_and(|v| (v - want).abs() <= MIDPOINT);
    let tight = tol.eps() > 1e-12 || j.pad.is_some_and(|pad| pad <= VOLUME_PAD_BUDGET);
    (!(j.verdict == Verdict::Sound && midpoint && tight)).then(|| format!("{what} | {}", j.line))
}

/// **At spins `(0, 0)` the six ops hold their closed forms to a
/// bounded enclosure** (review of PR 5940): what
/// [`crossing_rods_build_past_the_ellipse_edge_copy_at_every_spin`] reads
/// as `Builds`, held here to [`MIDPOINT`] as well.
#[test]
fn crossing_rods_at_rest_spins_hold_a_bounded_enclosure() {
    let tol = Tol::witness();
    let x0 = 0.2;
    let (a, b) = (mitred(0.0), crossing(0.0, x0));
    let (va, vb, s) = (3.0 * PI, (3.0 - x0) * PI, shared(x0));
    let bad: Vec<String> = [
        ("A ∪ B", topo::union(&a, &b, tol), va + vb - s),
        ("B ∪ A", topo::union(&b, &a, tol), va + vb - s),
        ("A ∩ B", topo::intersect(&a, &b, tol), s),
        ("B ∩ A", topo::intersect(&b, &a, tol), s),
        ("A ∖ B", topo::subtract(&a, &b, tol), va - s),
        ("B ∖ A", topo::subtract(&b, &a, tol), vb - s),
    ]
    .into_iter()
    .filter_map(|(op, r, want)| held(op, r, want, tol))
    .collect();
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// **The rod cut by `z = x` and glued back is the rod** (review of PR
/// 5940): the two halves' rims are one plane section of one cylinder,
/// so the germ join reads them as one segment
/// (`sectors::same_construction`), at two spins and in both orders
/// (six unions at three spins took about 240 s in debug at review).
/// The halves' intersection and differences are not this row's: they
/// refuse `FallbackExtentUnsupported` upstream of the join.
#[test]
fn a_rod_cut_obliquely_and_glued_back_is_the_rod() {
    let tol = Tol::witness();
    let tilt = Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_y(), -PI / 4.0);
    let slab = brick((-50.0, 50.0), (-50.0, 50.0), (-100.0, 0.0), tol);
    let under = finished(
        "the half-space under z = x",
        topo::transform_rigid(&slab, &geom_core::test_support::rigid(&tilt, tol)).unwrap(),
        tol,
    );
    let mut bad = Vec::new();
    for spin in [0.0, 1.0] {
        let upper = mitred(spin);
        let lower = match topo::intersect(&rod(spin, (-3.0, 3.0)), &under, tol) {
            Ok(BooleanResult::Body(b)) => b.body,
            other => panic!("the lower half builds: {other:?}"),
        };
        for (op, r) in [
            ("U ∪ L", topo::union(&upper, &lower, tol)),
            ("L ∪ U", topo::union(&lower, &upper, tol)),
        ] {
            bad.extend(held(&format!("spin {spin}, {op}"), r, 6.0 * PI, tol));
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// **Offsetting the mitred wall refuses typed**: `A ∪ B` at spins
/// `(0, 0)` holds the ellipse edge between the two walls; moving `A`'s
/// wall out by 0.05 asks the section of a radius-1.05 and a radius-1
/// cylinder on meeting axes, which the C5 pose question serves (every
/// cylinder pose is on the section value). Past that gate the offset
/// door refuses at the moved vertex
/// (`shelf/an-offset-wall-against-a-crossing-cylinder-refuses-as-a-vertex-disagreement`);
/// the row moves when that is built.
#[test]
fn offsetting_the_mitred_wall_refuses_typed() {
    let tol = Tol::witness();
    let (a, b) = (mitred(0.0), crossing(0.0, 0.5));
    let Ok(BooleanResult::Body(u)) = topo::union(&a, &b, tol) else {
        panic!("A ∪ B builds at spins (0, 0)");
    };
    let mut body = u.body.into_body();
    // `A`'s wall, every face that wears its surface.
    let walls: Vec<_> = body
        .faces()
        .filter(|(fk, _)| {
            matches!(
                body.face_surface(*fk),
                Ok(geom::Surface::Cylinder { frame, .. }) if frame.axis().z.abs() > 0.9
            )
        })
        .map(|(k, _)| k)
        .collect();
    assert!(!walls.is_empty(), "A's wall");
    let got = topo::replace_faces_offset(&mut body, &walls, 0.05, tol);
    assert!(
        matches!(got, Err(topo::ReplaceFaceError::VertexDisagreement { .. })),
        "{got:?}"
    );
}

/// **The mitred rim lies on the crossing rod's wall, read through the
/// bisector plane** (C5): `A`'s rim is the ellipse `z = x`, which lies in
/// a bisector plane of the two walls, so on `B`'s wall. The factored read
/// answers it as lying on that wall, as the curved lane answers an arc
/// lying on a face's carrier, and `A ∪ B` at spins `(0, 0)` builds. Both
/// routes build here, so the row reads the decisions the op took: the
/// bisector plane's offset (`curve_face_pose_plane_offset`), and none of
/// the conic × cylinder pose's rungs (`curve_face_pose_coaxial`), which
/// only the quadric door reads.
///
/// Red where the read hands a conic lying in a bisector plane back to the
/// quadric door: `curve_face_pose_coaxial` is decided.
#[test]
fn the_mitred_rim_lies_on_the_crossing_wall_through_its_bisector_plane() {
    let tol = Tol::witness();
    let (a, b) = (mitred(0.0), crossing(0.0, 0.5));
    let (r, rec) = geom_core::k_stats::detached(|| topo::union(&a, &b, tol));
    assert!(
        matches!(r, Ok(BooleanResult::Body(_))),
        "A ∪ B builds: {r:?}"
    );
    let decided = |name: &str| rec.recorded().verdicts.iter().any(|v| v.predicate == name);
    assert!(
        decided("curve_face_pose_plane_offset"),
        "the bisector plane's offset is decided"
    );
    assert!(
        !decided("curve_face_pose_coaxial"),
        "no conic × cylinder pose is read: the rim is not handed to the quadric door"
    );
}

/// The run's band.
fn zero() -> f64 {
    geom_core::Band::linear(Tol::witness()).unwrap().zero()
}

/// **A rim whose plane stands in the band's gap off the bisector plane
/// escalates** (C5): `A`'s cutting plane moved `3ζ` off `z = x` along its
/// normal. The factored read cannot tell whether the rim lies in the
/// bisector plane, so on the partner wall: its pose's offset rung reads in
/// the gap, and the op escalates on the edge's coincidence with the
/// partner's face, neither handing the rim back to the quadric door nor
/// refusing it as a node.
///
/// Red where the gap is read as the rim lying in the plane, or handed
/// back to the quadric door.
#[test]
fn a_rim_in_the_gap_off_the_bisector_plane_escalates() {
    let tol = Tol::witness();
    let (a, b) = (mitred_off(0.0, 0.0, 3.0 * zero()), crossing(0.0, 0.5));
    let r = topo::union(&a, &b, tol);
    assert!(
        matches!(
            r,
            Err(BooleanError::Escalated {
                decision: topo::BooleanDecision::Coincidence(
                    topo::Coincide::EdgeOnCurvedFace | topo::Coincide::VertexOnCurvedFace,
                    _
                ),
                ..
            })
        ),
        "A ∪ B: the rim's coincidence with the partner's face escalates, got {r:?}"
    );
    // The other order asks a containment of the rim's neighbourhood first;
    // it escalates too, never building or refusing as a node.
    let r = topo::union(&b, &a, tol);
    assert!(
        matches!(r, Err(BooleanError::Escalated { .. })),
        "B ∪ A escalates, got {r:?}"
    );
}

/// **A rim lying in the bisector plane within the band of the partner wall
/// builds** (C5; the ends taken from the span's verdict): `A`'s cutting
/// plane moved `0.3ζ` off `z = x` and turned so its tilt over the rim's
/// reach is `0.3ζ` more. The rim's farthest point stands `0.6ζ` off the
/// plane, `0.85ζ` off the partner wall (the plane's lever at a right angle
/// between the axes, `2cos 45° = √2`): in the zero band. The read answers
/// the rim lying on the partner wall, its ends on the plane by that
/// verdict, and `A ∪ B` builds.
#[test]
fn a_rim_lying_in_the_bisector_plane_within_the_band_of_the_partner_builds() {
    let tol = Tol::witness();
    let z = zero();
    let (a, b) = (
        mitred_off(0.0, 0.3 * z / 2f64.sqrt(), 0.3 * z),
        crossing(0.0, 0.5),
    );
    let r = topo::union(&a, &b, tol);
    assert!(
        matches!(r, Ok(BooleanResult::Body(_))),
        "A ∪ B builds: {r:?}"
    );
}

/// **A rim within the band of the bisector plane but in the gap off the
/// partner wall escalates** (the lever): `A`'s cutting plane moved `0.45ζ`
/// off `z = x` and turned `0.45ζ` more over the rim's reach. The plane's own
/// pose reads the rim lying in the plane (its farthest point `0.9ζ` off),
/// but that point stands `√2 · 0.9ζ = 1.27ζ` off the partner wall, in the
/// gap: the read decides "in the plane" on the partner, in metres
/// (`bool_factored_in_bisector`), and escalates the edge's coincidence with
/// the partner's face.
///
/// Red where "in the plane" is the plane's pose alone, unlevered: the rim
/// is answered lying on the partner wall with ends `1.27ζ` off it, and the
/// arc's own reading refuses those points on the face's carrier.
#[test]
fn a_rim_in_the_band_of_the_bisector_plane_but_off_the_partner_escalates() {
    let tol = Tol::witness();
    let z = zero();
    let (a, b) = (
        mitred_off(0.0, 0.45 * z / 2f64.sqrt(), 0.45 * z),
        crossing(0.0, 0.5),
    );
    let r = topo::union(&a, &b, tol);
    assert!(
        matches!(
            r,
            Err(BooleanError::Escalated {
                decision: topo::BooleanDecision::Coincidence(topo::Coincide::EdgeOnCurvedFace, _),
                diag,
            }) if diag.predicate == Some("bool_factored_in_bisector")
        ),
        "A ∪ B: the rim off the partner wall escalates on the lever, got {r:?}"
    );
}

/// **A rim lying on the partner wall that ends at a node refuses at the
/// node** (C5): `A` spun a quarter turn, so its seams, and the rim's
/// vertices, stand at `(0, ±1, 0)`, the section's nodes, where the walls are
/// tangent; `B` reaching back to `x = −½` holds them. The read answers the
/// rim lying on the partner wall, but an end on both bisector planes is a
/// node, which the node pass reads: `NodeUnbuilt`, the rim an edge of
/// `A` leaving the node along one of the section's ellipses
/// (`EdgeAlongBranch`).
///
/// Red where a lying span's ends are taken on the plane with no reading
/// of the other plane: the rim is recorded through the node.
#[test]
fn a_rim_lying_on_the_partner_that_ends_at_a_node_refuses_at_the_node() {
    let tol = Tol::witness();
    let (a, b) = (mitred(FRAC_PI_2), crossing(0.0, -0.5));
    let r = topo::union(&a, &b, tol);
    assert!(
        matches!(
            r,
            Err(BooleanError::NodeUnbuilt {
                why: topo::NodeWhy::EdgeAlongBranch(topo::Operand::A),
                ..
            })
        ),
        "the rim's end at the node refuses there, got {r:?}"
    );
}

/// `A` and `B` with their axes `theta` apart: [`rod`] about `z` over
/// `z ∈ [−3, 3]` less the half-space under the bisector plane of normal
/// `â₁ − â₂` (`(−cos(θ/2), 0, sin(θ/2))`), turned `eta` more about `y` and
/// moved `shift` along its normal, and [`rod`] over `[0.5, 3]` turned
/// `theta` about `y`, its axis `â₂ = (sin θ, 0, cos θ)`. At `theta = π/2`
/// they are [`mitred_off`] and [`crossing`] (unspun) at `x0 = ½`.
fn pair_tilted(theta: f64, eta: f64, shift: f64) -> (AtRestBody<f64>, AtRestBody<f64>) {
    let tol = Tol::witness();
    let tilt = Affine3::rotation_about_axis(
        Point3::origin(),
        Vec3::unit_y(),
        0.5 * theta - FRAC_PI_2 + eta,
    );
    let slab = brick((-50.0, 50.0), (-50.0, 50.0), (-100.0, shift), tol);
    let under = finished(
        "the half-space under the bisector plane",
        topo::transform_rigid(&slab, &geom_core::test_support::rigid(&tilt, tol)).unwrap(),
        tol,
    );
    let a = match topo::subtract(&rod(0.0, (-3.0, 3.0)), &under, tol) {
        Ok(BooleanResult::Body(b)) => b.body,
        other => panic!("the mitred rod builds at θ = {theta}: {other:?}"),
    };
    let turn = Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_y(), theta);
    let b = finished(
        "the turned rod",
        topo::transform_rigid(
            &rod(0.0, (0.5, 3.0)),
            &geom_core::test_support::rigid(&turn, tol),
        )
        .unwrap(),
        tol,
    );
    (a, b)
}

/// Whether `r` is the lever's escalation: the edge's coincidence with
/// the partner's face, decided by `bool_factored_in_bisector`.
fn escalates_on_the_lever(r: &Result<BooleanResult<f64>, BooleanError>) -> bool {
    matches!(
        r,
        Err(BooleanError::Escalated {
            decision: topo::BooleanDecision::Coincidence(topo::Coincide::EdgeOnCurvedFace, _),
            diag,
        }) if diag.predicate == Some("bool_factored_in_bisector")
    )
}

/// **The lever is the other plane's factor, at every angle between the
/// axes** (C5): `A`'s cutting plane moved `sζ` off the `â₁ − â₂` bisector
/// plane and turned `sζ·sin(θ/2)` more about `y`, so the rim's near end lies
/// on the plane and its farthest point stands `2sζ` off it. That point
/// stands `2sζ · |â₁ + â₂| = 4sζ·cos(θ/2)` off the partner wall at most, not
/// `4sζ·sin(θ/2)` (the plane's own factor, `2|â₁·n̂|`); the two agree only at
/// `θ = 90°`.
///
/// - `θ = 40°` and `60°`, `s = 0.35`: `1.32ζ` and `1.21ζ` off the partner,
///   in the gap, so the edge's coincidence with the partner's face
///   escalates on the lever. The swapped lever reads `0.48ζ` and `0.70ζ`,
///   answers the rim lying on the partner, and the arc's own reading then
///   finds its ends off the partner's carrier.
/// - `θ = 120°` (the pair read through its other plane), `s = 0.4`: `0.8ζ`
///   off the partner, in the zero band, and `A ∪ B` builds. The swapped
///   lever reads `1.39ζ` and escalates.
///
/// Red where the lever is the plane's own factor (`2|â₁·n̂|`).
#[test]
fn the_bisector_lever_is_the_other_planes_factor_at_forty_sixty_and_a_hundred_and_twenty_degrees() {
    let tol = Tol::witness();
    let z = zero();
    let pair = |deg: f64, s: f64| {
        let th = deg.to_radians();
        pair_tilted(th, s * z * (0.5 * th).sin(), s * z)
    };
    for deg in [40.0_f64, 60.0] {
        let (a, b) = pair(deg, 0.35);
        let r = topo::union(&a, &b, tol);
        assert!(
            escalates_on_the_lever(&r),
            "θ = {deg}°, the rim's far point 0.7ζ off the plane, {:.2}ζ off the partner: \
             escalates on the lever, got {r:?}",
            1.4 * (0.5 * deg.to_radians()).cos()
        );
    }
    let (a, b) = pair(120.0, 0.4);
    let r = topo::union(&a, &b, tol);
    assert!(
        matches!(r, Ok(BooleanResult::Body(_))),
        "θ = 120°, the rim's far point 0.8ζ off the plane and off the partner: A ∪ B builds, \
         got {r:?}"
    );
}

/// [`rod`] about `z` over `z ∈ [−3, 3]` less the half-space under the plane
/// through `(1, 0, 1)` of slope `½` in `x` (`z = ½x + ½`), moved `shift`
/// along its normal.
fn sloped_off(shift: f64) -> AtRestBody<f64> {
    let tol = Tol::witness();
    let (nx, nz) = (-0.5, 1.0);
    let len = f64::hypot(nx, nz);
    let through = (nx * 1.0 + nz * 1.0) / len;
    let tilt = Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_y(), f64::atan2(nx, nz));
    let slab = brick((-50.0, 50.0), (-50.0, 50.0), (-100.0, through + shift), tol);
    let under = finished(
        "the half-space under z = x/2 + 1/2",
        topo::transform_rigid(&slab, &geom_core::test_support::rigid(&tilt, tol)).unwrap(),
        tol,
    );
    match topo::subtract(&rod(0.0, (-3.0, 3.0)), &under, tol) {
        Ok(BooleanResult::Body(b)) => b.body,
        other => panic!("the sloped rod builds at shift {shift:e}: {other:?}"),
    }
}

/// **A rim whose bisector-plane window `cross` refuses escalates on it**
/// (the factored read's refused window): `A`'s rim on the plane
/// `z = ½x + ½`, moved `±ζ` along its normal, against `B` from `x = ½`. The
/// rim's crossing of the `z = x` bisector plane falls within the band of its
/// end, where `cross` cannot place it against the end
/// (`curve_pair_span_end_chord`), and the factored read refuses as the
/// planar lane does: the crossing's interiority escalates.
///
/// Red where a refused bisector-plane window is read as no factored pair
/// (`Ok(None)`): the edge then reaches the curved lane's frontier,
/// `CurvedPierceUnsupported`.
#[test]
fn a_rim_whose_bisector_window_is_refused_escalates_on_it() {
    let tol = Tol::witness();
    for sign in [1.0, -1.0] {
        let shift = sign * zero();
        let (a, b) = (sloped_off(shift), crossing(0.0, 0.5));
        let r = topo::union(&a, &b, tol);
        assert!(
            matches!(
                &r,
                Err(BooleanError::Escalated {
                    decision: topo::BooleanDecision::Crossing(topo::CrossingDecision::OnEdge),
                    diag,
                }) if diag.predicate == Some("curve_pair_span_end_chord")
            ),
            "shift {shift:e}: A ∪ B escalates on the crossing's place at the rim's end, got {r:?}"
        );
    }
}
