//! **Two cylinder walls with parallel axes crossing**: they meet in two
//! rulings, and the join's germ-pair dispatch splits each wall along its
//! own ruling — the plane × cylinder ruling arm on both sides
//! (`parallel-cylinder-germ-pair-has-no-join-arm`, JOIN, closed by PR 4031).
//!
//! Every pose runs ∪, ∩ and both differences in both operand orders,
//! and every run is held to a body that is SOUND by
//! `common::differential::outcome` (tiers 2 and 3′, the certificate, a
//! legal operand, the volume). The volumes are closed form: the solids
//! meet over the lens of their two discs, and a slab's height over it is
//! constant or linear, whose integral is the lens's area and first
//! moment ([`lens`]). At ε 1e-6 ten runs tipped inside the zero band
//! build a body that misses that volume, and their two rows are pinned
//! there.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::PI;

use crate::common::crossed_cylinders::{self as crossed, Cylinder, Op};
use crate::common::differential::{judged_at_resolution, outcome};
use crate::conic_edge_curved_face::{DRUM_RADIUS, TILT, drum_lower};
use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
use sweep::test_support::finished;
use topo::{AtRestBody, BooleanError, BooleanErrorKind, BooleanResult};

/// **A regression guard, not a soundness claim**: four times the widest
/// volume half-width the turned pose's six runs measured at ε `1e-9`
/// (`2.26e-6`, PR 6478), under the resolution's sound ceiling
/// (`1.61e-5` there, [`judged_at_resolution`]). Read at that ε only.
const TURNED_PAD_GUARD: f64 = 9.1e-6;

/// **The turned pose's stopped-short ceiling, a regression guard**: four
/// times the widest volume half-width its six runs measured at ε `1e-12`
/// (`4.02e-8`; every run stops at the budget there, short of the
/// pinned resolution,
/// `work/quad/chorded-walls-reach-the-work-wall-short-of-the-pinned-resolution-at-1e-12.md`).
/// The resolution's ceiling (`1.6e-8` at 1e-12) does not bound a
/// measurement that stopped short; this does ([`judged_at_resolution`]).
const TURNED_WALL_GUARD: f64 = 1.7e-7;

/// A vertical rod of radius `r` about `(x, y)` over `z ∈ [z0, z1]`.
fn rod(r: f64, (x, y): (f64, f64), (z0, z1): (f64, f64)) -> AtRestBody<f64> {
    let rod = sweep::test_support::prism_at(
        vec![(Point2::new(x - r, y), 1.0), (Point2::new(x + r, y), 1.0)],
        z0,
        z1 - z0,
        Tol::witness(),
    );
    finished("the rod", rod, Tol::witness())
}

/// The lens of the discs `(c1, r1)` and `(c2, r2)`: its area and its
/// first moment `∫ x dA`. Each disc contributes the segment beyond the
/// radical line, at signed distance `h` from its centre toward the
/// other: area `r² acos(h/r) − h √(r² − h²)`, centroid offset
/// `⅔ (r² − h²)^{3/2} / area` along the centre line.
fn lens(c1: (f64, f64), r1: f64, c2: (f64, f64), r2: f64) -> (f64, f64) {
    let (dx, dy) = (c2.0 - c1.0, c2.1 - c1.1);
    let d = dx.hypot(dy);
    let ux = dx / d;
    let h1 = (d * d + r1 * r1 - r2 * r2) / (2.0 * d);
    let h2 = d - h1;
    let seg = |r: f64, h: f64| {
        let s = (r * r - h * h).sqrt();
        (r * r * (h / r).acos() - h * s, 2.0 / 3.0 * s.powi(3))
    };
    let (a1, m1) = seg(r1, h1);
    let (a2, m2) = seg(r2, h2);
    (a1 + a2, a1 * c1.0 + m1 * ux + a2 * c2.0 - m2 * ux)
}

/// One run: the op and order, what it returned, and the volume it must
/// have.
type Run = (&'static str, Result<BooleanResult<f64>, BooleanError>, f64);

/// One pose: the two operands, their volumes and the volume they share.
struct Pose {
    label: String,
    a: AtRestBody<f64>,
    b: AtRestBody<f64>,
    va: f64,
    vb: f64,
    shared: f64,
}

impl Pose {
    /// The pose's six runs and the volume each must have.
    fn runs(&self) -> [Run; 6] {
        let tol = Tol::witness();
        let (a, b) = (&self.a, &self.b);
        let (va, vb, s) = (self.va, self.vb, self.shared);
        [
            ("U ab", topo::union(a, b, tol), va + vb - s),
            ("U ba", topo::union(b, a, tol), va + vb - s),
            ("I ab", topo::intersect(a, b, tol), s),
            ("I ba", topo::intersect(b, a, tol), s),
            ("S ab", topo::subtract(a, b, tol), va - s),
            ("S ba", topo::subtract(b, a, tol), vb - s),
        ]
    }
}

/// A drum of radius `R` about `z` over `z ∈ [−1, 1]` against a rod
/// `(r, centre, span)`: they share the lens times the spans' overlap.
fn upright(r: f64, c: (f64, f64), span: (f64, f64)) -> Pose {
    const R: f64 = 0.5;
    let (area, _) = lens((0.0, 0.0), R, c, r);
    let overlap = span.1.min(1.0) - span.0.max(-1.0);
    Pose {
        label: format!("drum R {R} × rod r {r} at {c:?}, z ∈ {span:?}"),
        a: rod(R, (0.0, 0.0), (-1.0, 1.0)),
        b: rod(r, c, span),
        va: PI * R * R * 2.0,
        vb: PI * r * r * (span.1 - span.0),
        shared: area * overlap,
    }
}

/// [`upright`] with both operands turned by `angle` about `axis`
/// through the origin: the axes stay parallel, off every coordinate
/// direction.
fn turned(mut pose: Pose, axis: Vec3<f64>, angle: f64) -> Pose {
    let m = Affine3::rotation_about_axis(Point3::new(0.0, 0.0, 0.0), axis, angle);
    let turn = |b: &AtRestBody<f64>| {
        finished(
            "the turned operand",
            topo::transform_rigid(b, &geom_core::test_support::rigid(&m, Tol::witness())).unwrap(),
            Tol::witness(),
        )
    };
    pose.a = turn(&pose.a);
    pose.b = turn(&pose.b);
    pose.label = format!("{} turned {angle} about {axis:?}", pose.label);
    pose
}

/// The row's poses: the tilted drum cut's lower part against a rod
/// standing across its rim. Over the lens the rod's span is clipped
/// below by `z0` and above by the cut, `0.5 − x tan(TILT)`, which every
/// pose here keeps inside the span; so the shared height is linear in
/// `x` and its integral is the lens's area and moment.
fn across_the_rim(r: f64, c: (f64, f64), (z0, z1): (f64, f64)) -> Pose {
    let (area, moment) = lens((0.0, 0.0), DRUM_RADIUS, c, r);
    let t = TILT.tan();
    Pose {
        label: format!("drum cut × rod r {r} at {c:?}, z ∈ [{z0}, {z1}]"),
        a: drum_lower(),
        b: rod(r, c, (z0, z1)),
        va: PI * DRUM_RADIUS.powi(2) * 0.5,
        vb: PI * r * r * (z1 - z0),
        shared: (0.5 - z0) * area - t * moment,
    }
}

/// The `k`th of the eight poses that build: a drum against a rod across
/// its wall — rod caps inside it, one through a cap, both through, equal
/// radii, a rod fatter than the drum, a rod axis inside the drum, a rod
/// whose section is an island in the drum's wall face, which a ruling's
/// chord closes as a ring — and one pose turned off the coordinate axes.
fn pose(k: usize) -> Pose {
    match k {
        0 => upright(0.2, (0.5, 0.0), (-0.5, 0.5)),
        1 => upright(0.2, (0.5, 0.0), (-0.5, 1.5)),
        2 => upright(0.3, (0.6, 0.1), (-1.5, 1.5)),
        3 => upright(0.5, (0.7, 0.0), (-0.3, 0.4)),
        4 => upright(0.8, (0.9, 0.0), (-0.5, 0.5)),
        5 => upright(0.2, (0.4, 0.0), (-0.5, 0.5)),
        6 => upright(0.15, (0.0, 0.5), (-0.5, 0.5)),
        7 => turned(
            upright(0.25, (0.5, 0.15), (-0.6, 0.7)),
            Vec3::new(1.0, 2.0, 0.5),
            0.7,
        ),
        _ => panic!("there are eight poses"),
    }
}

/// The row's poses (`conic_edge_curved_face`'s
/// `a_rim_crossing_builds_in_every_op`).
fn rim_poses() -> Vec<Pose> {
    vec![
        across_the_rim(0.2, (0.5, 0.0), (0.2, 0.45)),
        across_the_rim(0.1, (-0.45, 0.0), (0.5, 0.8)),
        across_the_rim(0.1, (0.0, 0.48), (0.3, 0.7)),
    ]
}

/// The lines of the runs of `poses` that are not SOUND.
fn unsound(poses: &[Pose]) -> Vec<String> {
    let tol = Tol::witness();
    let mut lines = Vec::new();
    for pose in poses {
        for (op, r, want) in pose.runs() {
            let line = outcome(r, want, tol);
            if !line.starts_with("OK SOUND") {
                lines.push(format!("{} | {op} | {line}", pose.label));
            }
        }
    }
    lines
}

/// **Every pose builds SOUND in every op and order**: tiers 2 and 3′,
/// the certificate, a legal operand, and the closed-form volume. Split
/// in three to keep each test short.
#[test]
fn rods_across_the_wall_join_along_their_rulings() {
    let bad = unsound(&(0..3).map(pose).collect::<Vec<_>>());
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// [`rods_across_the_wall_join_along_their_rulings`] for equal radii, a
/// rod fatter than the drum, and a rod axis inside the drum.
#[test]
fn equal_wider_and_nested_rods_join_along_their_rulings() {
    let bad = unsound(&(3..6).map(pose).collect::<Vec<_>>());
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// [`rods_across_the_wall_join_along_their_rulings`] for the island a
/// ruling closes as a ring, and the turned pose.
#[test]
fn an_island_and_a_turned_pose_join_along_their_rulings() {
    let bad = unsound(&(6..8).map(pose).collect::<Vec<_>>());
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// **The walls join along their carried rulings**: in every op and
/// order of the rod with its caps inside the drum, upright and turned
/// off the coordinate axes, the result's edges between the two walls
/// are the section value's two rulings, each a straight carrier
/// described as the two walls' own intersection, citing the two faces
/// it lies between, both cylinders, and no plane: the chords are cut
/// from the pair's carried components, not from a plane both walls are
/// cut by.
#[test]
fn the_walls_join_along_their_carried_rulings() {
    for pose in [
        upright(0.2, (0.5, 0.0), (-0.5, 0.5)),
        turned(
            upright(0.2, (0.5, 0.0), (-0.5, 0.5)),
            Vec3::new(1.0, 2.0, 0.5),
            0.7,
        ),
    ] {
        for (op, got, _) in pose.runs() {
            let what = format!("{} | {op}", pose.label);
            let out = got.unwrap_or_else(|e| panic!("{what}: {e:?}"));
            // Neither rod holds the other, so no op here is empty.
            let body = &out
                .body()
                .unwrap_or_else(|| panic!("{what}: a body, not empty"))
                .body;
            let mut rulings = 0;
            for (_, e) in body.edges() {
                let Some(c) = body.get_curve_geom(e.curve).and_then(|g| g.certified()) else {
                    continue;
                };
                let geom_brep::EdgeDescription::Intersection { pair, .. } = *c.description() else {
                    continue;
                };
                let cylinders = pair
                    .keys()
                    .iter()
                    .all(|&k| matches!(body.get_surface(k), Ok(geom::Surface::Cylinder { .. })));
                if !cylinders {
                    continue;
                }
                assert!(
                    matches!(c.carrier(), geom::Curve3::Line(_)),
                    "{what}: an edge between the walls is a ruling, not {:?}",
                    c.carrier()
                );
                rulings += 1;
            }
            assert_eq!(rulings, 2, "{what}: the two rulings, between the walls");
        }
    }
}

/// **A rod's seam lying on the other rod's wall joins along the pair's
/// carried ruling**: the unit rod about the origin, its seams at
/// `(±1, 0)`, against a radius-0.3 rod about `(1, 0.3)` over
/// `z ∈ [−0.5, 0.5]`, whose wall holds the unit rod's seam at `(1, 0)`.
/// The germ there runs along that seam, an edge of one solid inside the
/// other's wall, which is one of the pair's two rulings; it rides the
/// carried lane on that ruling as the germs inside both walls do, and
/// every op and order builds SOUND at its closed-form volume. (The
/// rulings lane served this germ until it retired; a reviewer's probe.)
#[test]
fn a_seam_lying_on_the_other_wall_joins_along_the_carried_ruling() {
    let (c, r) = ((1.0, 0.3), 0.3);
    let (area, _) = lens((0.0, 0.0), 1.0, c, r);
    let pose = Pose {
        label: format!("unit rod × rod r {r} at {c:?} on its seam"),
        a: rod(1.0, (0.0, 0.0), (-1.0, 1.0)),
        b: rod(r, c, (-0.5, 0.5)),
        va: PI * 2.0,
        vb: PI * r * r,
        shared: area,
    };
    let bad = unsound(&[pose]);
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// **The row's rods build in every op and order.** Their walls join
/// along the rulings like the poses above. Each build passes tiers 2 and
/// 3′, the certificate and its closed-form volume, and is a legal
/// operand: its union with a brick far away adds the brick. The
/// closed-form volume cannot side the drum's cut wall, trimmed by an
/// ellipse, for a ray from the far brick that meets nothing; a ray aimed
/// at a planar face does.
#[test]
fn the_rim_crossing_rods_build_in_every_op() {
    let tol = Tol::witness();
    let far = finished(
        "a brick far away",
        sweep::test_support::brick::<f64>((50.0, 51.0), (50.0, 51.0), (50.0, 51.0), tol),
        tol,
    );
    for pose in rim_poses() {
        assert!(
            pose.shared > 0.0 && pose.shared < pose.vb,
            "{}: the rod is part in, part out",
            pose.label
        );
        for (op, r, want) in pose.runs() {
            let label = format!("{} | {op}", pose.label);
            match r {
                Ok(r) => {
                    let bb = r
                        .body()
                        .unwrap_or_else(|| panic!("{label}: a body is owed"));
                    assert!(topo::validate_closed(&bb.body).is_ok(), "{label}: tier 2");
                    assert!(
                        topo::validate_pseudomanifold(&bb.body, bb.contacts(), tol).is_ok(),
                        "{label}: tier 3′"
                    );
                    assert!(
                        topo::validate_geometric_certificate(&bb.body, tol).is_ok(),
                        "{label}: the certificate"
                    );
                    // The cut wall's flux is a certified quadrature: the
                    // slack is its enclosure's own half-width.
                    let m = topo::mass_properties(
                        &bb.body,
                        tol,
                        topo::test_support::pinned_resolution(tol),
                    )
                    .unwrap_or_else(|e| panic!("{label}: measures, got {e:?}"));
                    assert!(
                        (m.enclosure.volume - want).abs() <= m.enclosure.volume_pad + 1e-12,
                        "{label}: volume {} ± {} vs {want}",
                        m.enclosure.volume,
                        m.enclosure.volume_pad
                    );
                    let joined = topo::union(&bb.body, &far, tol)
                        .unwrap_or_else(|e| panic!("{label}: ∪ a far brick builds, got {e:?}"));
                    let j = topo::mass_properties(
                        &joined.body().expect("not empty").body,
                        tol,
                        topo::test_support::pinned_resolution(tol),
                    )
                    .unwrap_or_else(|e| panic!("{label}: ∪ a far brick measures, got {e:?}"));
                    assert!(
                        (j.enclosure.volume - (want + 1.0)).abs() <= j.enclosure.volume_pad + 1e-12,
                        "{label}: ∪ a far brick: volume {} ± {} vs {}",
                        j.enclosure.volume,
                        j.enclosure.volume_pad,
                        want + 1.0
                    );
                }
                other => panic!("{label}: {:?}", other.map(|_| "a body")),
            }
        }
    }
}

/// **The lens oracle agrees with a second slicing**: equal discs, whose
/// lens is the symmetric closed form, and every pose's discs against
/// the lens sliced across the centre line, each slice the overlap of
/// two chords, by the midpoint rule.
#[test]
fn the_lens_oracle_agrees_with_a_second_slicing() {
    let (r, d) = (0.5_f64, 0.7_f64);
    let (area, moment) = lens((0.0, 0.0), r, (d, 0.0), r);
    let half = d / 2.0;
    let want = 2.0 * r * r * (half / r).acos() - d * (r * r - half * half).sqrt();
    assert!(
        (area - want).abs() < 1e-14,
        "equal discs: {area} against {want}"
    );
    assert!(
        (moment / area - half).abs() < 1e-14,
        "equal discs: centroid"
    );
    for (r1, c2, r2) in [
        (0.5, (0.5, 0.0), 0.2),
        (0.5, (0.6, 0.1), 0.3),
        (0.5, (0.9, 0.0), 0.8),
        (0.5, (0.4, 0.0), 0.2),
        (0.5, (-0.45, 0.0), 0.1),
        (0.5, (0.0, 0.48), 0.1),
    ] {
        let (area, moment) = lens((0.0, 0.0), r1, c2, r2);
        // Sliced along y: at each y, the two discs' x-chords overlap.
        let n = 400_000;
        let (lo, hi) = (-r1, r1);
        let dy = (hi - lo) / f64::from(n);
        let (mut a, mut m) = (0.0, 0.0);
        for k in 0..n {
            let y = lo + (f64::from(k) + 0.5) * dy;
            let w1 = (r1 * r1 - y * y).max(0.0).sqrt();
            let w2 = (r2 * r2 - (y - c2.1).powi(2)).max(0.0).sqrt();
            let (x0, x1) = ((-w1).max(c2.0 - w2), w1.min(c2.0 + w2));
            if x1 > x0 {
                a += (x1 - x0) * dy;
                m += (x1 * x1 - x0 * x0) / 2.0 * dy;
            }
        }
        assert!((area - a).abs() < 1e-8, "{c2:?}: area {area} against {a}");
        assert!(
            (moment - m).abs() < 1e-8,
            "{c2:?}: moment {moment} against {m}"
        );
    }
}

/// A drum of radius 0.5 over `z ∈ [−half − 1, half + 1]` against a rod
/// of radius `r` about `(c, 0)` over `z ∈ [−half, half]`, tipped `theta`
/// about the `x` axis through its centre.
fn tipped(r: f64, c: f64, half: f64, theta: f64) -> Pose {
    try_tipped(r, c, half, theta)
        .unwrap_or_else(|e| panic!("the tipped rod is not a finished body: {e:?}"))
}

/// [`tipped`], or the tipped rod's own finish refusal.
fn try_tipped(r: f64, c: f64, half: f64, theta: f64) -> Result<Pose, topo::NotFinished> {
    let tol = Tol::witness();
    let m = Affine3::rotation_about_axis(Point3::new(c, 0.0, 0.0), Vec3::new(1.0, 0.0, 0.0), theta);
    let rod_b = rod(r, (c, 0.0), (-half, half));
    let b = topo::finish(
        topo::Built::of(
            topo::transform_rigid(&rod_b, &geom_core::test_support::rigid(&m, tol)).unwrap(),
        ),
        tol,
    )?;
    Ok(Pose {
        label: format!("drum × rod r {r} at {c}, half-length {half}, tipped {theta:e}"),
        a: rod(0.5, (0.0, 0.0), (-half - 1.0, half + 1.0)),
        b,
        va: PI * 0.25 * (2.0 * half + 2.0),
        vb: PI * r * r * 2.0 * half,
        shared: lens((0.0, 0.0), 0.5, (c, 0.0), r).0 * 2.0 * half,
    })
}

/// The tipped poses [`a_rod_tipped_off_parallel_over_a_long_wall_is_read_as_skew`]
/// and [`a_tipped_rod_reads_alike_in_both_operand_orders`] read: the
/// half-lengths 50 and 200, drifts of 2 and 20 escalations over the
/// rod's length, and two rods. The r 0.2 rod stands at `x = 0.55`, off
/// the drum's seam: at `x = 0.5` its axis runs within the tip's drift of
/// the drum's seam line, which is a reading of its own
/// ([`a_tipped_rod_on_the_drums_seam_escalates_its_census_in_band`]).
/// Every rod finishes at every ε, the half-length 200 ones at 1e-12
/// because their walls' rims are read against the axis origin as stored
/// ([`a_rod_tipped_off_the_coordinate_axes_whose_origin_is_stored_far_measures`]).
fn tipped_poses() -> Vec<(f64, f64, Pose)> {
    let band = geom_core::Band::linear(Tol::witness()).unwrap();
    let mut poses = Vec::new();
    for half in [50.0, 200.0] {
        for k in [2.0, 20.0] {
            for (r, c) in [(0.2, 0.55), (0.3, 0.6)] {
                let drift = k * band.escalate();
                poses.push((half, k, tipped(r, c, half, drift / (2.0 * half))));
            }
        }
    }
    poses
}

/// **Where a tipped pose builds at ε `1e-6`, the widest certified
/// volume half-width its runs admit**: twice the widest each pose
/// measured there (`1.3e-6`, `2.5e-5`, `2.2e-3` at main `032c2f9f5`).
/// These are the certified enclosures' widths at that band, of a
/// section traced over a 100 m or 400 m wall, not a volume missed:
/// every body holds the closed form inside its own. The larger tip over
/// the half-length 50 refused there (`Coincidence(SectorSide, Moot)`)
/// until PR 10478; since, its runs build with enclosures of half-width
/// `1e-6`, each holding the closed form (GREEN, round 13), and take the
/// smaller tip's ceiling. `None` where a pose refuses at that ε.
fn built_at_coarse(half: f64, k: f64) -> Option<f64> {
    match (half, k) {
        (50.0, 2.0 | 20.0) => Some(3e-6),
        (200.0, 2.0) => Some(5e-5),
        (200.0, 20.0) => Some(5e-3),
        _ => None,
    }
}

/// **A rod tipped off parallel over a long wall is read as skew.** The
/// frame levers the axes' parallelism by the walls' reach, so a tip
/// whose drift over the walls is past the band reads as a skew pair:
/// no op reaches the rulings arm and fails at the result's pcurve pass,
/// as it did with the parallelism levered by the radius alone. A tip
/// whose drift stays inside the zero band is parallel, and builds. The
/// tips are set from the band, so the row asks the same question at
/// every tolerance, and each ε answers it:
/// - at the default ε every tip past the band escalates
///   (`Coincidence(Section, Moot)` or `Coincidence(SectorSide, Moot)`);
/// - at `1e-6` the skew pair's section is traced by the general march
///   (each section edge a `Nurbs` carrier, no ruling), and every op of
///   every pose past the band builds a SOUND body within the widths
///   [`built_at_coarse`] admits; the larger tip over the half-length 50
///   escalated until PR 10478 (a corner is cut clear of what it is read
///   against), and builds sound since;
/// - at `1e-12` every pose refuses at `CurvedPierceUnsupported`. The
///   half-length 200 rod finishes there, its rims read against the axis
///   origin as stored, 200 m off.
///
/// At `1e-6` these tips refused every op until PR 7112, with
/// `JoinDesync { "the march found one loop of the section twice" }`:
/// the march's distinct-loop check read a branch's witness on the other
/// branch through a foot seeded at the span's start, and 7112 reads it
/// over the pieces the point lies in.
#[test]
fn a_rod_tipped_off_parallel_over_a_long_wall_is_read_as_skew() {
    let tol = Tol::witness();
    let band = geom_core::Band::linear(tol).unwrap();
    let parallel = tipped(0.3, 0.6, 5.0, band.zero() / 10.0 / 10.0);
    let bad = unsound(&[parallel]);
    assert!(bad.is_empty(), "{}", bad.join("\n"));
    let coarse = tol.eps() == 1e-6;
    for (half, k, pose) in tipped_poses() {
        for (op, res, want) in pose.runs() {
            match built_at_coarse(half, k).filter(|_| coarse) {
                Some(ceiling) => {
                    let j =
                        crate::common::differential::judged_within(res, Some(want), tol, ceiling);
                    assert_eq!(
                        j.verdict,
                        crate::common::differential::Verdict::Sound,
                        "{} | {op}: {}",
                        pose.label,
                        j.line
                    );
                }
                None => assert!(
                    matches!(&res, Err(e) if !matches!(
                        e,
                        BooleanError::ResultInvalid { findings }
                            if findings
                                .as_slice()
                                .iter()
                                .any(|f| matches!(f, topo::ValidationError::Pcurve { .. }))
                    )),
                    "{} | {op}: {:?}",
                    pose.label,
                    res.map(|_| "a body")
                ),
            }
        }
    }
}

/// **A tipped rod on the drum's seam escalates its census in band.**
/// The r 0.2 rod at `x = 0.5`, over the half-length 50 and tipped two
/// escalations: its axis lies on the drum's seam line (`x = 0.5`,
/// `y = 0`), and tipped, the seam runs within the tip's drift (to
/// `1e-5` at the caps) of the axis of the rod's cap circles, a line in
/// band of coaxial with a circle. At ε `1e-6` every op builds a body that
/// is closed, certified, a legal operand, and holds the closed form
/// inside its enclosure, and tier 3′ escalates: the census cannot decide
/// the seam against the caps' carriers (`geom::CarrierRead::PieceClear`,
/// `geom::CarrierRead::Gap`, margins `9.28e-6` to `9.9999e-6` against the
/// `1e-5` escalation), an honest in-band reading. Since PR 7414 the
/// census reads two spans' meetings with each end on a shared stored
/// vertex named that vertex (`topo`'s `census::curved::joined`, over
/// `geom_brep::curve_pair::Span::joined`), and the seam's end against a
/// cap reads its side in band too (`geom_brep::SpanRead::EndSide`, margin
/// `-9.99999e-6` against the same `1e-5`): the same seam against the same
/// caps, read at the vertex the two edges share. Off the seam, at
/// `x = 0.45` or `0.55`, tier 3′ passes. At the other ε every op refuses
/// (escalated at the default, `CurvedPierceUnsupported` at `1e-12`).
#[test]
fn a_tipped_rod_on_the_drums_seam_escalates_its_census_in_band() {
    let tol = Tol::witness();
    let band = geom_core::Band::linear(tol).unwrap();
    let pose = tipped(0.2, 0.5, 50.0, 2.0 * band.escalate() / 100.0);
    for (op, res, want) in pose.runs() {
        if tol.eps() != 1e-6 {
            assert!(
                matches!(&res, Err(e) if !matches!(
                    e,
                    BooleanError::ResultInvalid { findings }
                        if findings
                            .as_slice()
                            .iter()
                            .any(|f| matches!(f, topo::ValidationError::Pcurve { .. }))
                )),
                "{} | {op}: {:?}",
                pose.label,
                res.map(|_| "a body")
            );
            continue;
        }
        let Ok(BooleanResult::Body(bb)) = &res else {
            panic!(
                "{} | {op}: builds at 1e-6: {:?}",
                pose.label,
                res.map(|_| ())
            );
        };
        let escalated = topo::validate_pseudomanifold(&bb.body, bb.contacts(), tol)
            .expect_err("tier 3′ escalates on the seam");
        assert!(
            escalated.iter().all(|e| {
                let said = format!("{e:?}");
                matches!(e, topo::ValidationError::CensusEscalated { .. })
                    && (said.contains(geom::CarrierRead::PieceClear.key())
                        || said.contains(geom::CarrierRead::Gap.key())
                        || said.contains(geom_brep::SpanRead::EndSide.key()))
            }),
            "{} | {op}: tier 3′ escalates the seam against the caps alone: {escalated:?}",
            pose.label
        );
        let j = crate::common::differential::judged_within(res, Some(want), tol, 1.0);
        assert!(
            j.line.contains("t2=true t3p=false cert=true operand=true"),
            "{} | {op}: {}",
            pose.label,
            j.line
        );
        let (v, pad) = (j.volume.unwrap(), j.pad.unwrap());
        assert!(
            (v - want).abs() <= pad + crate::common::differential::VOLUME_CLAIM,
            "{} | {op}: {v} ± {pad} holds {want}",
            pose.label
        );
    }
}

/// A rod of radius `r` about `(x, y)`, extruded over `z ∈ [−far, far]`
/// so its wall's origin is stored on the profile at `z = −far`, cut to
/// `[z0, z1]` by a box (the wall keeps that origin, now `far` off its
/// faces), then tipped `theta` about `x` through its own centre.
fn cut_and_tipped(
    r: f64,
    (x, y): (f64, f64),
    (z0, z1): (f64, f64),
    far: f64,
    theta: f64,
) -> AtRestBody<f64> {
    let m = Affine3::rotation_about_axis(
        Point3::new(x, y, 0.5 * (z0 + z1)),
        Vec3::new(1.0, 0.0, 0.0),
        theta,
    );
    cut_and_moved(r, (x, y), (z0, z1), far, &[m])
}

/// [`cut_and_tipped`]'s rod under the rigid motions `by`, one after
/// another, in place of its tip.
fn cut_and_moved(
    r: f64,
    (x, y): (f64, f64),
    (z0, z1): (f64, f64),
    far: f64,
    by: &[Affine3<f64>],
) -> AtRestBody<f64> {
    let tol = Tol::witness();
    let cutter = finished(
        "the cutter",
        sweep::test_support::brick::<f64>((x - 1.0, x + 1.0), (y - 1.0, y + 1.0), (z0, z1), tol),
        tol,
    );
    let cut = topo::intersect(&rod(r, (x, y), (-far, far)), &cutter, tol).expect("the cut rod");
    let cut = cut.body().expect("the cut is a body");
    let moved = by.iter().fold(topo::Body::clone(&cut.body), |body, m| {
        topo::transform_rigid(&body, &geom_core::test_support::rigid(m, tol)).unwrap()
    });
    finished("the tipped rod", moved, tol)
}

/// **The rulings are read at the germ sites, wherever a wall's origin is
/// stored.** Pose 0's rod cut from a long one, so its wall's origin is
/// stored up to 1 km off its faces, the session box's own extent
/// (`[tolerance.units]`), and tipped a fifth of the zero band: every op
/// builds SOUND at the closed-form volume, in both orders. A long rod
/// past the box is refused at its extrude
/// ([`a_long_rod_past_the_session_box_is_refused_by_it`]).
///
/// A pose runs only inside D4 ¶4's size range at the run's ε: the long
/// rod reaches `|z| = far`, where f64 spaces coordinates
/// `ulp(far) ≈ far·2⁻⁵²`, so a residual between two points evaluated
/// there can read a whole ulp of rounding, and past `far ≈ 2⁵²·zero` no
/// stored datum certifies within the zero band. At 1 km that ceiling is
/// `2.2e-13` m, below the least ε a run admits
/// (`geom_core::tolerance::EPS_MIN`, ≈ 1.37e-12 at K = 10), so every
/// admitted ε runs the 1 km pose; the filter stands a pose down only past
/// that ceiling.
#[test]
fn a_tipped_rod_whose_origin_is_stored_far_joins_along_its_rulings() {
    const R: f64 = 0.5;
    let zero = geom_core::Band::linear(Tol::witness()).unwrap().zero();
    let (r, c, span) = (0.2, (0.5, 0.0), (-0.5, 0.5));
    let (area, _) = lens((0.0, 0.0), R, c, r);
    let poses: Vec<Pose> = [2.0, geom_core::tolerance::SESSION_BOX_EXTENT]
        .into_iter()
        .filter(|&far| {
            let in_range = far * f64::EPSILON <= zero;
            if !in_range {
                test_utils::vacuity::stood_down(
                    &format!("rod cut from ±{far} m"),
                    &format!(
                        "f64 spaces coordinates {:e} m apart at |z| = {far}, past the zero band \
                         {zero:e}: no pose this far certifies at this ε",
                        far * f64::EPSILON
                    ),
                );
            }
            in_range
        })
        .map(|far| Pose {
            label: format!("rod cut from ±{far} m, tipped 0.2·zero"),
            a: rod(R, (0.0, 0.0), (-1.0, 1.0)),
            b: cut_and_tipped(r, c, span, far, 0.2 * zero),
            va: PI * R * R * 2.0,
            vb: PI * r * r * (span.1 - span.0),
            shared: area * (span.1 - span.0),
        })
        .collect();
    assert!(
        !poses.is_empty(),
        "every pose stood down at zero band {zero:e}"
    );
    let bad = unsound(&poses);
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// **A rod tipped off the coordinate axes, its wall's origin stored
/// 1 km off, measures**: [`cut_and_tipped`]'s rod turned 30°, or laid
/// along `(1, 2, 3)`, there and again turned 1.3 rad about `(1, 2, 3)`
/// and moved 600 m. Its wall's rims are read against the stored origin,
/// whose kilometre charges only the axis's direction; read against an
/// origin slid to the face, whose width along the axis a box keeps in
/// every coordinate of an oblique one, the wall read up to `2.2e-12`
/// (turned 30°) and `3.8e-12` (along `(1, 2, 3)`) off it once turned and
/// moved, so both rods refused in band at the least ε.
#[test]
fn a_rod_tipped_off_the_coordinate_axes_whose_origin_is_stored_far_measures() {
    let tol = Tol::witness();
    let (r, (x, y), span) = (0.2, (0.5, 0.0), (-0.5, 0.5));
    let centre = Point3::new(x, y, 0.0);
    let about = |axis, angle| Affine3::rotation_about_axis(centre, axis, angle);
    let along = Vec3::new(1.0, 2.0, 3.0);
    let up = Vec3::new(0.0, 0.0, 1.0);
    let want = PI * r * r * (span.1 - span.0);
    for (name, tip) in [
        ("tipped 30°", about(Vec3::new(1.0, 0.0, 0.0), PI / 6.0)),
        (
            "along (1, 2, 3)",
            about(up.cross(along), (3.0 / along.norm()).acos()),
        ),
    ] {
        let placed = [
            tip,
            about(along, 1.3),
            Affine3::translation(Vec3::new(600.0, 0.0, 0.0)),
        ];
        for (place, by) in [("at home", &placed[..1]), ("turned and moved", &placed[..])] {
            let far = geom_core::tolerance::SESSION_BOX_EXTENT;
            let rod = cut_and_moved(r, (x, y), span, far, by);
            let m = topo::mass_properties(&rod, tol, topo::test_support::pinned_resolution(tol))
                .unwrap_or_else(|e| panic!("the rod {name}, {place}, measures, got {e:?}"));
            assert!(
                m.enclosure.volume_pad <= 1e-12
                    && (m.enclosure.volume - want).abs() <= m.enclosure.volume_pad + 1e-12,
                "the rod {name}, {place}: volume {} ± {} vs {want}",
                m.enclosure.volume,
                m.enclosure.volume_pad
            );
        }
    }
}

/// **A long rod past the session box is refused by it**: the rod
/// [`a_tipped_rod_whose_origin_is_stored_far_joins_along_its_rulings`]
/// cuts from, a metre longer at each end than the box's 1 km reach.
#[test]
fn a_long_rod_past_the_session_box_is_refused_by_it() {
    let tol = Tol::witness();
    let far = geom_core::tolerance::SESSION_BOX_EXTENT + 1.0;
    let profile = profile::Profile::new(
        profile::SketchPlane::xy_at(Point3::new(0.0, 0.0, -far)),
        vec![profile::test_support::bulge_loop(vec![
            (Point2::new(0.3, 0.0), 1.0),
            (Point2::new(0.7, 0.0), 1.0),
        ])],
    )
    .validate(tol)
    .expect("the rod's disc is a valid profile");
    crate::common::refused_by_the_session_box(
        &format!("the rod over z ∈ [−{far}, {far}]"),
        far,
        sweep::extrude(
            &profile,
            sweep::Extrusion::straight(2.0 * far, sweep::ExtrudeSide::Along),
            tol,
        ),
    );
}

/// The lever of an in-band reading of a cylinder pair's axes.
const AXES_LEVER: &str = "Recourse: turn one part so the two cylinders' axes are clearly parallel";

/// The unit rod about `(1, 1)` over `z ∈ [−0.5, 0.5]` tipped `theta`
/// about `axis` through its centre, against the unit rod about the
/// origin over `z ∈ [−1, 1]`. Their walls cross along the rulings at
/// `(1, 0)` and `(0, 1)`, which are a seam ruling of each rod
/// ([`rod`]'s seams stand at `x ± r`): each germ runs along one
/// solid's edge inside the other's wall face, so no germ's frame reads
/// the axes, and the join reads them first.
fn seams_on_the_walls(axis: Vec3<f64>, theta: f64) -> Pose {
    let tol = Tol::witness();
    let m = Affine3::rotation_about_axis(Point3::new(1.0, 1.0, 0.0), axis, theta);
    let b = rod(1.0, (1.0, 1.0), (-0.5, 0.5));
    Pose {
        label: format!("seams on the walls, tipped {theta:e} about {axis:?}"),
        a: rod(1.0, (0.0, 0.0), (-1.0, 1.0)),
        b: finished(
            "the tipped rod",
            topo::transform_rigid(&b, &geom_core::test_support::rigid(&m, tol)).unwrap(),
            tol,
        ),
        va: 2.0 * PI,
        vb: PI,
        shared: lens((0.0, 0.0), 1.0, (1.0, 1.0), 1.0).0,
    }
}

/// **The join reads the axes of a pair no frame read on the section
/// value, levered across the region the pair's own faces can share (C3),
/// and refuses an in-band reading as their angle.** [`seams_on_the_walls`]
/// upright builds SOUND in every op and order. The walls' region is where
/// their covers meet, widened by the band, held as a cover, and the tip is
/// levered from the middle of the cover's window along each axis, at the
/// cover's farthest point from it (`geom_brep::Reach::lever_between`):
/// about `1.12`. Read so, a tip of `3·zero / 3.2` about `y` reads
/// `1.05·zero`, in the band, and every op escalates
/// `geom_brep::CcDecision::Parallel` as the axes' own decision, whose
/// lever is a turn. Tipped `0.5`, `1.5` and `2.15·zero / 3.2` the walls
/// read parallel and every op builds SOUND (`0.75·zero` at the last). The
/// cover's own ball levers the tip as the operation's ball about the
/// boxes' overlap (`[0, 1]² × [−0.5, 0.5]`) did, at about
/// `√2/2 + √3/2 ≈ 1.57`: read across either ball, `2.15·zero / 3.2` reads
/// `1.06·zero` and escalates. So what builds that pose is reading the cover
/// by its window, not a narrower region.
///
/// **About `x` the row pins the seams' corners, not the axes**: the
/// corners move by the tip times `√2`, past the walls' lever, so no tip
/// about `x` reaches the axes' reading. At `3·zero / 3.2` (`1.33·zero` at
/// the corners) their overlap escalates first, at the join's section end
/// (`topo::JoinError::SectionEndEscalated`), in every op.
///
/// Turned clearly apart, a fifth of a radian, every op
/// ends at a frontier at the witness band (elsewhere an escalation may
/// come first, which the row admits): about `x` the join
/// carries the skew walls' marched section and every op builds SOUND
/// against the crossed cylinders' sliced volume
/// (`common::crossed_cylinders`), its spline-chorded walls measured by
/// the rotational lane (off the witness band UNMET where the measurement
/// stops at the budget, every run at 1e-12, under
/// [`TURNED_WALL_GUARD`]), and about `y` an edge pierces a curved face the
/// Boolean cannot yet read (`CurvedPierceUnsupported`).
#[test]
fn seams_lying_on_the_walls_read_the_axes_across_the_region() {
    let tol = Tol::witness();
    let zero = geom_core::Band::linear(tol).unwrap().zero();
    let axes = [Vec3::new(1.0, 0.0, 0.0), Vec3::new(0.0, 1.0, 0.0)];
    let mut building = vec![seams_on_the_walls(axes[0], 0.0)];
    building.extend(axes.map(|axis| seams_on_the_walls(axis, 0.5 * zero / 3.2)));
    building.extend(axes.map(|axis| seams_on_the_walls(axis, 1.5 * zero / 3.2)));
    building.extend(axes.map(|axis| seams_on_the_walls(axis, 2.15 * zero / 3.2)));
    let bad = unsound(&building);
    assert!(
        bad.is_empty(),
        "{} of the runs are not SOUND:\n{}",
        bad.len(),
        bad.join("\n")
    );
    // Pinned exactly at the witness band. At 1e-6 the turned pose about
    // `x` escalates the join's end pairing first, and at 1e-12 the tipped
    // pose about `y` the corners' overlap: each row there escalates or
    // meets its frontier, and never builds or desyncs.
    let witness = (zero - 1e-9).abs() < 1e-12;
    for (axis, frontier) in axes
        .into_iter()
        .zip([None, Some(BooleanErrorKind::CurvedPierceUnsupported)])
    {
        let tipped = seams_on_the_walls(axis, 3.0 * zero / 3.2);
        for (op, r, _) in tipped.runs() {
            let axes_angle = matches!(
                r.as_ref().err().and_then(|e| Some((e, e.escalated()?))),
                Some((e, (topo::BooleanDecision::CylinderAxes, diag)))
                    if diag.predicate == geom_brep::CcDecision::Parallel.erased()
                        && e.render(geom_brep::recourse::Reading::Build).ends_with(AXES_LEVER)
            );
            // About `x` the seams' corners escalate first, at the join's
            // section end; about `y` the axes' angle.
            let corners = matches!(
                &r,
                Err(BooleanError::Join(j))
                    if matches!(j.error(), topo::JoinError::SectionEndEscalated { .. })
            );
            let pinned = if frontier.is_none() {
                corners
            } else {
                axes_angle
            };
            assert!(
                pinned || !witness && matches!(&r, Err(BooleanError::Escalated(..))),
                "{} | {op}: {:?}",
                tipped.label,
                r.map(|_| "a body")
                    .map_err(|e| e.render(geom_brep::recourse::Reading::Build))
            );
        }
        let turned = seams_on_the_walls(axis, 0.2);
        let (ca, cb) = (
            Cylinder::upright(0.0, 0.0, 1.0, (-1.0, 1.0)),
            Cylinder::upright(1.0, 1.0, 1.0, (-0.5, 0.5)).under(Affine3::rotation_about_axis(
                Point3::new(1.0, 1.0, 0.0),
                axis,
                0.2,
            )),
        );
        for (op, r, _) in turned.runs() {
            let escalated = !witness && matches!(&r, Err(BooleanError::Escalated(..)));
            match frontier {
                Some(frontier) => assert!(
                    matches!(&r, Err(e) if e.kind() == frontier) || escalated,
                    "{} | {op}: want {frontier:?}, got {:?}",
                    turned.label,
                    r.map(|_| "a body")
                        .map_err(|e| e.render(geom_brep::recourse::Reading::Build))
                ),
                None => {
                    let want = match op {
                        "U ab" | "U ba" => crossed::volume(ca, cb, Op::Union),
                        "I ab" | "I ba" => crossed::volume(ca, cb, Op::Intersect),
                        "S ab" => crossed::volume(ca, cb, Op::Subtract),
                        _ => crossed::volume(cb, ca, Op::Subtract),
                    };
                    // The two rods' area together, `6π + 4π`: their chorded
                    // walls accept a round that only just meets the
                    // resolution ([`judged_at_resolution`]).
                    let line = if escalated {
                        String::from("escalated")
                    } else {
                        let read =
                            judged_at_resolution(r, Some(want), tol, 10.0 * PI, TURNED_WALL_GUARD);
                        assert!(
                            tol.eps() != 1e-9 || read.pad.is_none_or(|pad| pad <= TURNED_PAD_GUARD),
                            "{} | {op}: the half-width {:?} past the regression guard",
                            turned.label,
                            read.pad
                        );
                        read.line
                    };
                    // Off the witness band the chorded walls may reach the
                    // budget short of the pinned resolution (at 1e-12,
                    // all six runs), as an escalation may come first: the
                    // enclosure still holds the closed form, under
                    // `TURNED_WALL_GUARD`.
                    let unmet = !witness && line.starts_with("OK UNMET");
                    assert!(
                        escalated || unmet || line.starts_with("OK SOUND"),
                        "{} | {op}: {line}",
                        turned.label
                    );
                }
            }
        }
    }
}

/// `b` moved by `m`, finished.
fn moved(b: &AtRestBody<f64>, m: &Affine3<f64>) -> AtRestBody<f64> {
    let tol = Tol::witness();
    finished(
        "the moved operand",
        topo::transform_rigid(b, &geom_core::test_support::rigid(m, tol)).unwrap(),
        tol,
    )
}

/// The unit drum about `z` over `z ∈ [−1, 1]`, against the unit rod
/// about `(1.6, 0)` over `z ∈ [−3, 3]` tipped `theta` about `y` through
/// `(1.6, 0, 0)`, both turned 0.3 about `(1, 2, 3)` through the origin
/// and moved by `(0.2, −0.1, 0.3)`, so no face, axis or box is aligned
/// with the world's. They share the lens of their discs over the drum's
/// height.
fn a_drum_against_a_long_rod(theta: f64) -> Pose {
    let tip = Affine3::rotation_about_axis(Point3::new(1.6, 0.0, 0.0), Vec3::unit_y(), theta);
    let turn = Affine3::rotation_about_axis(Point3::origin(), Vec3::new(1.0, 2.0, 3.0), 0.3);
    let shift = Affine3::translation(Vec3::new(0.2, -0.1, 0.3));
    let placed = |b: &AtRestBody<f64>| moved(&moved(b, &turn), &shift);
    Pose {
        label: format!("a drum against a long rod, tipped {theta:e}"),
        a: placed(&rod(1.0, (0.0, 0.0), (-1.0, 1.0))),
        b: placed(&moved(&rod(1.0, (1.6, 0.0), (-3.0, 3.0)), &tip)),
        va: 2.0 * PI,
        vb: 6.0 * PI,
        shared: 2.0 * lens((0.0, 0.0), 1.0, (1.6, 0.0), 1.0).0,
    }
}

/// **Two near-parallel walls are levered by their cover's window along
/// each axis, not by the cover's ball** (C3, `geom_brep::pair_section_over`,
/// `geom_brep::Reach::foot_on` and `lever_between`).
/// [`a_drum_against_a_long_rod`] tipped `0.5·zero` builds SOUND in every op
/// and order, at every ε: the walls' cover runs along the drum's height,
/// and its farthest point from the middle of its window on either axis
/// levers the tip into the zero band. Across the cover's ball, and across
/// the operation's region, the same tip escalates
/// `topo::BooleanDecision::CylinderAxes`. Red where two cylinders read
/// their cover by its ball (`geom_brep::Reach::Ball` of it).
#[test]
fn near_parallel_walls_read_their_cover_by_its_window() {
    let tol = Tol::witness();
    let zero = geom_core::Band::linear(tol).unwrap().zero();
    let bad = unsound(&[a_drum_against_a_long_rod(0.5 * zero)]);
    assert!(
        bad.is_empty(),
        "{} of the runs are not SOUND:\n{}",
        bad.len(),
        bad.join("\n")
    );
}

/// A one-face wall: the circle of radius `r` about `c` with its one
/// vertex at azimuth `az`, extruded over `z ∈ [z0, z1]`, its seam the
/// wall's wrap edge.
fn one_face_rod(c: (f64, f64), r: f64, az: f64, (z0, z1): (f64, f64)) -> AtRestBody<f64> {
    use profile::{Profile, RawLoop, Segment, SketchPlane};
    let tol = Tol::witness();
    let circle = RawLoop::new([(
        Point2::new(c.0 + r * az.cos(), c.1 + r * az.sin()),
        Segment::Arc(geom_core::Arc2 {
            centre: Point2::new(c.0, c.1),
            radius: r,
            sweep: 2.0 * PI,
        }),
    )]);
    let profile = Profile::new(SketchPlane::<f64>::xy(), vec![circle])
        .validate(tol)
        .unwrap();
    let depth = sweep::Extrusion::straight(z1 - z0, sweep::ExtrudeSide::Along);
    let body = sweep::extrude(&profile, depth, tol).unwrap().body;
    let up = Affine3::translation(Vec3::new(0.0, 0.0, z0));
    finished(
        "the one-face rod",
        topo::transform_rigid(&body, &geom_core::test_support::rigid(&up, tol)).unwrap(),
        tol,
    )
}

/// The one-face unit rod about `(1.2, 0)` over `z ∈ [−0.3, 0.3]`,
/// its seam at azimuth `az`, tipped `theta` about `x` through its
/// centre, against the one-face unit rod about the origin over
/// `z ∈ [−1, 1]` with its seam at the same azimuth. Every germ lies
/// inside a wall face of both, so the frame reads the axes as the
/// segments are matched.
fn one_face_walls(az: f64, theta: f64) -> Pose {
    let tol = Tol::witness();
    let m =
        Affine3::rotation_about_axis(Point3::new(1.2, 0.0, 0.0), Vec3::new(1.0, 0.0, 0.0), theta);
    let b = topo::transform_rigid(
        &one_face_rod((1.2, 0.0), 1.0, az, (-0.3, 0.3)),
        &geom_core::test_support::rigid(&m, tol),
    )
    .unwrap();
    Pose {
        label: format!("one-face walls, seams at {az}, tipped {theta:e}"),
        a: one_face_rod((0.0, 0.0), 1.0, az, (-1.0, 1.0)),
        b: finished("the tipped rod", b, tol),
        va: 2.0 * PI,
        vb: 0.6 * PI,
        shared: 0.6 * lens((0.0, 0.0), 1.0, (1.2, 0.0), 1.0).0,
    }
}

/// **The join reads one-face walls' axes as an angle too.**
/// [`one_face_walls`] tipped `0.2·zero` and `0.6·zero` builds SOUND in
/// every op and order; tipped `zero`, read across the region the walls'
/// own faces can share (C3: where their covers meet, widened by the band,
/// held as a cover and read by its window along each axis, which levers it
/// by about `1.04`), the tip reads `1.04·zero`, in the band, and every op
/// escalates `geom_brep::CcDecision::Parallel` as the axes' own decision,
/// its lever a turn. At `0.6·zero` the operation's region (the ball about
/// the boxes' overlap, `[0.2, 1] × [−1, 1] × [−0.3, 0.3]`, which levered
/// it by `0.6 + √1.25 ≈ 1.72`) read the tip at `1.03·zero` and escalated.
/// Read across the cover's ball instead of its window the four poses
/// decide alike, so this row does not tell the two apart;
/// [`near_parallel_walls_read_their_cover_by_its_window`] does.
#[test]
fn one_face_walls_read_their_axes_as_an_angle() {
    let tol = Tol::witness();
    let zero = geom_core::Band::linear(tol).unwrap().zero();
    let seams = [0.0, PI];
    let building: Vec<Pose> = [0.2, 0.6]
        .into_iter()
        .flat_map(|k| seams.map(|az| one_face_walls(az, k * zero)))
        .collect();
    let bad = unsound(&building);
    assert!(
        bad.is_empty(),
        "{} of the runs are not SOUND:\n{}",
        bad.len(),
        bad.join("\n")
    );
    for az in seams {
        let tipped = one_face_walls(az, zero);
        for (op, r, _) in tipped.runs() {
            assert!(
                matches!(
                    r.as_ref().err().and_then(|e| Some((e, e.escalated()?))),
                    Some((e, (topo::BooleanDecision::CylinderAxes, diag)))
                        if diag.predicate == geom_brep::CcDecision::Parallel.erased()
                            && e.render(geom_brep::recourse::Reading::Build).ends_with(AXES_LEVER)
                ),
                "{} | {op}: {:?}",
                tipped.label,
                r.map(|_| "a body")
                    .map_err(|e| e.render(geom_brep::recourse::Reading::Build))
            );
        }
    }
}

/// **A tipped rod's reading does not hang on the operand order.** At
/// the half-length 50 and the larger tip, the drum's seam vertex lies on
/// the rod's tipped cap with its ruling a tip off the cap's plane, an
/// honest in-band reading, while the rod's own rim vertex on the drum's
/// wall reads the pair's definite skew frame. Whichever operand's
/// vertices are read first, the definite reading is the answer: every
/// op of each pose ([`tipped_poses`]), in both orders, refuses alike, or,
/// where the pose builds ([`built_at_coarse`], at ε `1e-6`), every op
/// builds.
#[test]
fn a_tipped_rod_reads_alike_in_both_operand_orders() {
    for (_, _, pose) in tipped_poses() {
        let read: Vec<_> = pose
            .runs()
            .into_iter()
            .map(|(op, res, _)| (op, res.map(|_| ()).map_err(|e| e.kind())))
            .collect();
        assert!(
            read.iter().all(|(_, r)| *r == read[0].1),
            "{}: every op in both orders reads alike: {read:?}",
            pose.label
        );
    }
}

// ---------------------------------------------------------------------
// Reviewer's probes (review 12050 r2; never merged).
// ---------------------------------------------------------------------

/// Runs `test` of this binary in a child process under mutant `mutant`.
fn review_child(mutant: &str, test: &str) -> (bool, String) {
    let out = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", test, "--nocapture", "--test-threads", "1"])
        .env("REVIEW_MUT", mutant)
        .env("REVIEW_CHILD", "1")
        .output()
        .unwrap();
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    (out.status.success(), text)
}

/// The rows of `tests` under each of `mutants`, as a report.
fn review_table(mutants: &[&str], tests: &[&str]) -> String {
    let mut report = String::new();
    for mutant in mutants {
        for test in tests {
            let (green, text) = review_child(mutant, test);
            let ran = text.contains("1 passed") || text.contains("1 failed");
            report.push_str(&format!(
                "REVIEW mutant [{mutant}] row {test}: {} (ran {ran})\n",
                if green { "GREEN" } else { "RED" }
            ));
            if !green {
                for line in text.lines().filter(|l| !l.trim().is_empty()).take(40) {
                    let cut: String = line.chars().take(600).collect();
                    report.push_str(&format!("    | {cut}\n"));
                }
            }
        }
    }
    report
}

#[test]
fn review_mutants_cylinder_rows() {
    let report = review_table(
        &["", "cyl-pair-ball", "cyl-pair-operation"],
        &[
            "parallel_cylinder_join::near_parallel_walls_read_their_cover_by_its_window",
            "parallel_cylinder_join::seams_lying_on_the_walls_read_the_axes_across_the_region",
            "parallel_cylinder_join::one_face_walls_read_their_axes_as_an_angle",
        ],
    );
    panic!("the report:\n{report}");
}

#[test]
fn review_mutants_plane_cylinder_rows() {
    let report = review_table(
        &["", "plane-cyl-own"],
        &[
            "two_curved_rims_tangent_at_a_vertex_alone::two_bosses_crossing_from_a_common_vertex_are_not_embedded",
            "section_end_poses::a_section_end_at_the_band_edge_refuses_as_the_inputs_at_the_boolean_and_its_lever_builds",
        ],
    );
    panic!("the report:\n{report}");
}

#[test]
fn review_mutants_cone_rows() {
    let report = review_table(
        &["", "cone-pairs-own"],
        &[
            "a_cone_apex_on_a_plane_through_it::a_cylinder_resting_on_a_cone_apex_refuses_its_curved_wall",
            "a_cone_apex_on_a_plane_through_it::a_cylinder_resting_on_a_turned_cone_apex_refuses_its_curved_wall",
            "a_closed_conic_in_the_partners_face::a_closed_edge_in_a_cylinder_or_cone_face_holds_every_op",
        ],
    );
    panic!("the report:\n{report}");
}

/// The lens of discs of radii `r1` and `r2` whose centres stand `d(z)`
/// apart, integrated over `z ∈ [z0, z1]` (Simpson).
fn review_shared(d: impl Fn(f64) -> f64, (r1, r2): (f64, f64), (z0, z1): (f64, f64)) -> f64 {
    let n = 64;
    let h = (z1 - z0) / f64::from(n);
    let f = |z: f64| lens((0.0, 0.0), r1, (d(z), 0.0), r2).0;
    let mut sum = f(z0) + f(z1);
    for i in 1..n {
        let w = if i % 2 == 1 { 4.0 } else { 2.0 };
        sum += w * f(z0 + f64::from(i) * h);
    }
    sum * h / 3.0
}

/// `a ∘ b` as a finished body.
fn review_body(what: &'static str, r: Result<BooleanResult<f64>, BooleanError>) -> AtRestBody<f64> {
    let r =
        r.unwrap_or_else(|e| panic!("{what}: {}", e.render(geom_brep::recourse::Reading::Build)));
    let part = r.body().unwrap_or_else(|| panic!("{what}: empty"));
    part.body.clone()
}

/// The poses the review reads, each named and built on demand.
fn review_pose_list(zero: f64) -> Vec<(String, Box<dyn Fn() -> Pose>)> {
    let mut list: Vec<(String, Box<dyn Fn() -> Pose>)> = Vec::new();
    let turn = Affine3::rotation_about_axis(Point3::origin(), Vec3::new(1.0, 2.0, 3.0), 0.3);
    // P1: the row's drum and long rod, tipped about `y` through the rod's middle.
    for k in [0.25, 0.5, 0.8, 0.9, 1.0, 1.5, 3.0, 10.0] {
        list.push((
            format!("P1 drum × long rod, tip {k}·zero about y"),
            Box::new(move || a_drum_against_a_long_rod(k * zero)),
        ));
    }
    // P2..P3, P7: the same solids, tipped about another axis or pivot, placed by `place`.
    let general = move |name: &'static str,
                        k: f64,
                        half: f64,
                        pivot: Point3<f64>,
                        axis: Vec3<f64>,
                        shift: Vec3<f64>,
                        lean: f64|
          -> (String, Box<dyn Fn() -> Pose>) {
        (
            format!("{name}, tip {k}·zero, rod half {half}"),
            Box::new(move || {
                let theta = k * zero;
                let tip = Affine3::rotation_about_axis(pivot, axis, theta);
                let shift = Affine3::translation(shift);
                let placed = |b: &AtRestBody<f64>| moved(&moved(b, &turn), &shift);
                // `lean`: how far along `z` from the pivot the lens's distance moves per radian.
                let d = move |z: f64| 1.6 + lean * theta * (z - pivot.z);
                Pose {
                    label: format!("{name}, tip {k}·zero, rod half {half}"),
                    a: placed(&rod(1.0, (0.0, 0.0), (-1.0, 1.0))),
                    b: placed(&moved(&rod(1.0, (1.6, 0.0), (-half, half)), &tip)),
                    va: 2.0 * PI,
                    vb: 2.0 * half * PI,
                    shared: review_shared(d, (1.0, 1.0), (-1.0, 1.0)),
                }
            }),
        )
    };
    let near = Vec3::new(0.2, -0.1, 0.3);
    let far = Vec3::new(300.0, -200.0, 100.0);
    let mid = Point3::new(1.6, 0.0, 0.0);
    for k in [0.5, 0.9, 1.5, 3.0] {
        list.push(general(
            "P2 tipped about x",
            k,
            3.0,
            mid,
            Vec3::unit_x(),
            near,
            0.0,
        ));
    }
    for k in [0.1, 0.3, 0.5, 1.0] {
        list.push(general(
            "P3 tipped about y at the rod's foot",
            k,
            3.0,
            Point3::new(1.6, 0.0, -3.0),
            Vec3::unit_y(),
            near,
            1.0,
        ));
    }
    for k in [0.02, 0.05, 0.2] {
        list.push(general(
            "P3b tipped about y at a long rod's foot",
            k,
            20.0,
            Point3::new(1.6, 0.0, -20.0),
            Vec3::unit_y(),
            near,
            1.0,
        ));
    }
    for k in [0.5, 0.9] {
        list.push(general(
            "P7 placed far, tipped about y",
            k,
            3.0,
            mid,
            Vec3::unit_y(),
            far,
            0.0,
        ));
    }
    // P4: two faces of one carrier far apart. A long rod about the origin tipped
    // about `y` through the origin, against a dumbbell about (1.6, 0): unit drums
    // over z ∈ [−10, −8] and [8, 10], joined by a thin core about (2.2, 0).
    for (kind, k) in [
        ("two walls", 0.0),
        ("two walls", 0.05),
        ("two walls", 0.5),
        ("two walls", 2.0),
        ("one wall cut", 0.0),
        ("one wall cut", 0.05),
        ("one wall cut", 0.5),
    ] {
        list.push((
            format!("P4 long rod × dumbbell ({kind}), tip {k}·zero"),
            Box::new(move || {
                let tol = Tol::witness();
                let theta = k * zero;
                let core = rod(0.25, (2.2, 0.0), (-9.0, 9.0));
                let bell = if kind == "two walls" {
                    let low = rod(1.0, (1.6, 0.0), (-10.0, -8.0));
                    let high = rod(1.0, (1.6, 0.0), (8.0, 10.0));
                    let half = review_body("low ∪ core", topo::union(&low, &core, tol));
                    review_body("(low ∪ core) ∪ high", topo::union(&half, &high, tol))
                } else {
                    let long = rod(1.0, (1.6, 0.0), (-10.0, 10.0));
                    let fat = rod(3.0, (1.6, 0.0), (-8.0, 8.0));
                    let collar = review_body("fat ∖ core", topo::subtract(&fat, &core, tol));
                    review_body("long ∖ collar", topo::subtract(&long, &collar, tol))
                };
                let tip = Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_y(), theta);
                let shift = Affine3::translation(Vec3::new(0.2, -0.1, 0.3));
                let placed = |b: &AtRestBody<f64>| moved(&moved(b, &turn), &shift);
                let d = move |z: f64| 1.6 - theta * z;
                Pose {
                    label: format!("P4 long rod × dumbbell ({kind}), tip {k}·zero"),
                    a: placed(&moved(&rod(1.0, (0.0, 0.0), (-12.0, 12.0)), &tip)),
                    b: placed(&bell),
                    va: 24.0 * PI,
                    vb: 5.0 * PI,
                    shared: review_shared(d, (1.0, 1.0), (-10.0, -8.0))
                        + review_shared(d, (1.0, 1.0), (8.0, 10.0)),
                }
            }),
        ));
    }
    list
}

/// The review's poses, every op and order, as lines; and, run by the
/// harness itself, the same under two mutants.
#[test]
fn review_poses() {
    let tol = Tol::witness();
    let zero = geom_core::Band::linear(tol).unwrap().zero();
    let mutant = std::env::var("REVIEW_MUT").unwrap_or_default();
    println!("REVIEWPOSE [{mutant}] eps {:e} zero {zero:e}", tol.eps());
    for (name, build) in review_pose_list(zero) {
        let read = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let pose = build();
            pose.runs()
                .into_iter()
                .map(|(op, r, want)| {
                    let line: String = outcome(r, want, tol).chars().take(330).collect();
                    format!("REVIEWPOSE [{mutant}] {} | {op} | {line}", pose.label)
                })
                .collect::<Vec<_>>()
        }));
        match read {
            Ok(lines) => lines.iter().for_each(|l| println!("{l}")),
            Err(_) => println!("REVIEWPOSE [{mutant}] {name} | PANICKED"),
        }
    }
    if std::env::var_os("REVIEW_CHILD").is_none() {
        for mutant in ["cyl-pair-ball", "cyl-pair-operation"] {
            let (_, text) = review_child(mutant, "parallel_cylinder_join::review_poses");
            for line in text
                .lines()
                .filter(|l| l.contains("REVIEWPOSE") || l.contains("panicked"))
            {
                let cut: String = line.chars().take(420).collect();
                println!("{cut}");
            }
        }
    }
    panic!("the report is above");
}

/// The seams pose tipped about each axis over a range of tips: which
/// reading each run ends at.
#[test]
fn review_seams_scan() {
    let tol = Tol::witness();
    let zero = geom_core::Band::linear(tol).unwrap().zero();
    for (which, axis) in [
        ("x", Vec3::new(1.0, 0.0, 0.0)),
        ("y", Vec3::new(0.0, 1.0, 0.0)),
    ] {
        for k in [
            0.6, 0.8, 0.9375, 2.0, 5.0, 6.5, 7.3, 7.8, 8.3, 8.8, 9.5, 12.0,
        ] {
            let pose = seams_on_the_walls(axis, k * zero);
            for (op, r, want) in pose.runs() {
                let axes_angle = matches!(
                    r.as_ref().err().and_then(|e| Some((e, e.escalated()?))),
                    Some((_, (topo::BooleanDecision::CylinderAxes, _)))
                );
                let line: String = outcome(r, want, tol).chars().take(260).collect();
                println!(
                    "REVIEWSEAM about {which} tip {k}·zero | {op} | axes {axes_angle} | {line}"
                );
            }
        }
    }
    panic!("the report is above");
}
