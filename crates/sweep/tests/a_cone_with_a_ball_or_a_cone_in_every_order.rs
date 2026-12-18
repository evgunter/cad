//! **A cone against a ball, and against another cone, in general pose,
//! in every operation and order.** The cone `K` of base radius `1` at
//! `y = 0` and apex `(0, 2, 0)` (half-angle `atan ½`), its seam
//! meridians on `±z`, against:
//!
//! - the ball of radius `0.4` about `(0.9, 0.6, 0)`, its poles along
//!   `z` (at `(0.9, 0.6, ±0.4)`, off `K`, whose radius is `0.7` there),
//!   off the cone's axis, `0.18` outside its side's meridian line, clear
//!   of its base plane and of its apex: one null loop on the cone's side,
//!   the section value's general cone × sphere pose, marched;
//! - `K` turned a quarter about `z`, its apex moved to `(0.3, 0.8, 0)`
//!   inside `K` and its axis along `+x`: its side leaves `K`'s side in
//!   one loop about its own axis, both apexes clear of the other cone,
//!   the general cone × cone pose, marched.
//!
//! Each run's outcome is pinned at the default ε, `built` or the refusal
//! whole (its operand, face and kind), so the row goes red the day either
//! changes; the nightly reads the same pins at 1e-6 and 1e-12. Every run
//! of the two cones builds, the section loop a ring on `K`'s face that
//! the carried chords close, each body valid at tier 3. Every run of the
//! ball builds too: the ball's one wrap edge reads no point of the loop,
//! so it is interior to both faces, and the ball's face is cut in along a
//! meridian the loop crosses (`topo::boolean::ops::interior_cuts`, the
//! march's one loop), each body valid at tier 3, at tier 3′ and under the
//! certificate. Its intersection is held to the volume the two
//! cross-sections give, slice by slice (`sweep::test_support::lens`). Where an order's
//! three runs all build, the volumes close as the operations must:
//! `|A ∪ B| + |A ∩ B| = |A| + |B|` and `|A ∖ B| = |A| − |A ∩ B|`, within
//! the measured pads. A desync or a broken invariant is red whatever the
//! pin says.
//!
//! Four rows put the partner's surface through `K`'s apex. Where the
//! section is noded there, in general pose the apex corner reads the node
//! and the runs stop at the cone chart's image of the arc leaving it; with
//! the node's rays on `K`'s seams the seam refuses first, at its touch;
//! with `K` moved and the rod's axis off its own, the section's ruling
//! read escalates before any pierce. A ball centred on `K`'s axis meets
//! it in circles the section value reads elsewhere, and the apex corner
//! refuses typed.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{FRAC_PI_2, PI};
use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
use profile::{ProfileLoop, RawLoop};
use sweep::test_support::{ball_poled_z, finished};
use sweep::{Revolution, revolve};
use topo::AtRestBody;

use crate::revolve_common::{axis_y, validated};

/// The cone `K`, moved by `pose`.
fn cone(pose: Affine3<f64>, tol: Tol) -> AtRestBody<f64> {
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
        topo::transform_rigid(&body, &geom_core::test_support::rigid(&(pose * spin), tol)).unwrap(),
        tol,
    )
}

fn ball(tol: Tol) -> AtRestBody<f64> {
    finished(
        "the ball",
        ball_poled_z(0.4, Vec3::new(0.9, 0.6, 0.0), tol),
        tol,
    )
}

/// `K` turned a quarter about `z` (its apex onto `(−2, 0, 0)`), then
/// moved so the apex stands at `(0.3, 0.8, 0)`.
fn crossing_cone(tol: Tol) -> AtRestBody<f64> {
    let turn = Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_z(), FRAC_PI_2);
    let to = Affine3::translation(Vec3::new(2.3, 0.8, 0.0));
    cone(to * turn, tol)
}

/// Each run's outcome, ∪, ∩, ∖ with the cone first, then with the other
/// first.
const PINNED: [&str; 6] = ["built"; 6];

/// The widest pad a measured volume may carry, relative to the volume:
/// the closures below are read within the pads, so a pad past it would
/// let a degrading enclosure pass them. `1e-6` at ε 1e-9 and 1e-12, where
/// every pad clears it (the ball's part of the cone, the smallest body,
/// carries `4.1e-11` on `0.043` at ε 1e-9, `9.5e-10` of it). At ε 1e-6 the
/// measurement's resolution (`1024ε` of boundary displacement over the
/// body's area) sets a small body's pad wider: the ball's part of the cone
/// carries `9.98e-8` on `0.0434`, `2.3e-6` of it, so that leg's ceiling is
/// `5e-6`.
fn pad_ceiling(tol: Tol) -> f64 {
    if tol.eps() >= 1e-6 { 5e-6 } else { 1e-6 }
}

/// A body's measured volume and pad, the pad within [`pad_ceiling`].
fn volume(body: &AtRestBody<f64>, tol: Tol) -> (f64, f64) {
    let m = topo::mass_properties(body, tol, topo::test_support::pinned_resolution(tol))
        .unwrap_or_else(|e| panic!("the body does not measure: {e:?}"))
        .enclosure;
    assert!(
        m.volume_pad <= pad_ceiling(tol) * m.volume.abs(),
        "the volume {} carries a pad {} past its ceiling",
        m.volume,
        m.volume_pad
    );
    (m.volume, m.volume_pad)
}

/// A run's outcome: its measured volume and pad (zero for an empty
/// result) and `built`, the body valid at tier 3, or the refusal whole
/// (its operand, face and kind). A desync, a broken invariant or an
/// invalid body is a defect, and red.
fn outcome(
    label: &str,
    got: Result<topo::BooleanResult<f64>, topo::BooleanError>,
    tol: Tol,
) -> (Option<(f64, f64)>, String) {
    match got {
        Ok(got) => (
            Some(got.body().map_or((0.0, 0.0), |b| {
                topo::validate_geometric(&b.body, tol)
                    .unwrap_or_else(|e| panic!("{label}: the built body is invalid: {e:?}"));
                volume(&b.body, tol)
            })),
            "built".to_owned(),
        ),
        Err(
            e @ (topo::BooleanError::JoinDesync { .. }
            | topo::BooleanError::ClassificationInvariant { .. }),
        ) => panic!("{label}: a defect: {e:?}"),
        Err(e) => {
            let shown = format!("{e:?}");
            println!("{label}: refused: {shown}");
            (None, shown)
        }
    }
}

/// Every op in both orders of `k` and `other`, each run's outcome against
/// `pinned` (∪, ∩, ∖ with the cone first, then with the other first), the
/// volumes closed where an order builds, `∩` a part of each.
fn every_order(
    what: &str,
    (k, other): (&AtRestBody<f64>, &AtRestBody<f64>),
    v_other: f64,
    pinned: [&str; 6],
    tol: Tol,
) {
    let v_cone = 2.0 * PI / 3.0;
    let (vk, pk) = volume(k, tol);
    let (vo, po) = volume(other, tol);
    assert!(
        (vk - v_cone).abs() <= pk + 1e-9 && (vo - v_other).abs() <= po + 1e-9,
        "{what}: the operands measure as their closed forms: {vk} ± {pk}, {vo} ± {po}"
    );
    let mut got = Vec::new();
    for (name, a, b, va, pa) in [
        ("the cone first", k, other, vk, pk),
        ("the other first", other, k, vo, po),
    ] {
        let (u, ou) = outcome(&format!("{what}, {name}: ∪"), topo::union(a, b, tol), tol);
        let (i, oi) = outcome(
            &format!("{what}, {name}: ∩"),
            topo::intersect(a, b, tol),
            tol,
        );
        let (d, od) = outcome(
            &format!("{what}, {name}: ∖"),
            topo::subtract(a, b, tol),
            tol,
        );
        got.extend([ou, oi, od]);
        let (Some((vu, pu)), Some((vi, pi)), Some((vd, pd))) = (u, i, d) else {
            continue;
        };
        assert!(
            vi > 0.0 && vi < vk.min(vo),
            "{what}, {name}: the two cross, so ∩ is a part of each ({vi})"
        );
        assert!(
            (vu + vi - vk - vo).abs() <= pu + pi + pk + po + 1e-9,
            "{what}, {name}: |A ∪ B| + |A ∩ B| = {} misses |A| + |B| = {}",
            vu + vi,
            vk + vo
        );
        assert!(
            (vd - (va - vi)).abs() <= pd + pa + pi + 1e-9,
            "{what}, {name}: |A ∖ B| = {vd} misses |A| − |A ∩ B| = {}",
            va - vi
        );
    }
    assert_eq!(got, pinned, "{what}: each run's outcome");
}

/// **The cone and the ball off its axis build every op in either
/// order.** Each body passes tier 3, tier 3′ and the certificate, the
/// volumes close as the ops must, and the intersection, in either order,
/// the slice-by-slice integral of the ball's part within its pad and ten
/// times the integral's error estimate (`sweep::test_support::lens`). Main before the one
/// band built this pose on the ball's two lune seams; the one-band ball
/// cuts its face in instead
/// (`work/lathe/a-cone-and-a-one-band-ball-meet-in-a-loop-inside-both-faces-and-refuse-its-cut-in.md`).
#[test]
fn a_cone_and_a_ball_off_its_axis_build_in_every_order() {
    let tol = Tol::witness();
    let (k, ball) = (cone(Affine3::identity(), tol), ball(tol));
    every_order(
        "the ball",
        (&k, &ball),
        4.0 * PI * 0.4f64.powi(3) / 3.0,
        PINNED,
        tol,
    );
    // The ball's part of the cone, slice by slice across the cone's axis:
    // the ball's slice a disc about a centre `0.9` off the axis at height
    // `0.6`, the cone's the disc of radius `(2 − y)/2`, their overlap a lens
    // in closed form (`sweep::test_support::lens`), an oracle that reads
    // neither body.
    let (want, error) = sweep::test_support::lens::ball_in_revolved(
        0.4,
        (0.9, 0.6),
        (
            |y: f64| (0.0..=2.0).contains(&y).then_some((0.0, (2.0 - y) / 2.0)),
            &[],
        ),
        2000,
    );
    for (name, a, b) in [("the cone first", &k, &ball), ("the ball first", &ball, &k)] {
        for (op, r) in [
            ("∪", topo::union(a, b, tol)),
            ("∩", topo::intersect(a, b, tol)),
            ("∖", topo::subtract(a, b, tol)),
        ] {
            let r = r.unwrap_or_else(|e| panic!("{name}, {op}: builds: {e:?}"));
            let out = r.body().unwrap_or_else(|| panic!("{name}, {op}: a body"));
            assert_eq!(
                topo::validate_pseudomanifold(&out.body, out.contacts(), tol),
                Ok(()),
                "{name}, {op}: tier 3′"
            );
            assert!(
                topo::validate_geometric_certificate(&out.body, tol).is_ok(),
                "{name}, {op}: the certificate"
            );
            if op == "∩" {
                let (v, pad) = volume(&out.body, tol);
                println!(
                    "[oracle] {name}: |K ∩ ball| = {v} ± {pad:e}, slices {want} ± {error:e}, off {:e}",
                    v - want
                );
                assert!(
                    (v - want).abs() <= pad + 10.0 * error,
                    "{name}: |K ∩ ball| = {v} ± {pad:e}, the slices give {want}"
                );
            }
        }
    }
}

#[test]
fn two_cones_in_general_pose_build_in_every_order() {
    let tol = Tol::witness();
    every_order(
        "the crossing cone",
        (&cone(Affine3::identity(), tol), &crossing_cone(tol)),
        2.0 * PI / 3.0,
        PINNED,
        tol,
    );
}

/// **A ball whose sphere runs through the cone's apex with both seam
/// meridians tangent to it** (the ball of radius `0.4` about
/// `(0.4, 2, 0)`, its normal at the apex square to `K`'s axis and to
/// its seams on `±z`): the section is noded at the apex, its two
/// rulings in the sphere's tangent plane `x = 0` the cone's two seam
/// meridians. Each run refuses `CurvedPierceUnsupported` with the cone as
/// the piercing operand, never a desync or a misbuilt body; the face
/// and edge it names are arena keys, not asserted. Read in a run, the
/// edge is a seam of the cone, which leaves the apex along a node ray
/// tangent to the ball's face: the sweep reads that as a touch at its
/// span's end on a curved face and does not settle it. The general pose
/// reads the apex's node
/// (`a_ball_or_a_rod_through_the_cones_apex_reads_its_node_in_every_order`);
/// this pose waits on the seam's touch
/// (`work/sectcone/a-cone-seam-along-a-node-ray-on-a-curved-face-is-an-unsettled-touch.md`).
#[test]
fn a_ball_through_the_cones_apex_refuses_typed_in_every_order() {
    let tol = Tol::witness();
    let k = cone(Affine3::identity(), tol);
    let ball = finished(
        "the ball",
        ball_poled_z(0.4, Vec3::new(0.4, 2.0, 0.0), tol),
        tol,
    );
    // The refusal by its variant and the operand whose edge pierces, the
    // cone's: its face and edge keys are the arenas', not the geometry's.
    for (name, a, b, seam) in [
        ("the cone first", &k, &ball, topo::Operand::A),
        ("the ball first", &ball, &k, topo::Operand::B),
    ] {
        for (op, r) in [
            ("∪", topo::union(a, b, tol)),
            ("∩", topo::intersect(a, b, tol)),
            ("∖", topo::subtract(a, b, tol)),
        ] {
            let label = format!("{name}, {op}");
            match r {
                Err(topo::BooleanError::CurvedPierceUnsupported { operand, .. }) => assert_eq!(
                    operand, seam,
                    "{label}: the cone's seam pierces the ball's face"
                ),
                other => {
                    let (_, shown) = outcome(&label, other, tol);
                    panic!("{label}: {shown}, not the cone's pierce of the ball's face");
                }
            }
        }
    }
}

/// The ball of radius `0.4` whose sphere runs through `K`'s apex, moved
/// by `pose`, its centre along `n` from the apex (in `K`'s rest frame):
/// the sphere's outward normal there is `−n`.
fn ball_on_the_apex(pose: Affine3<f64>, n: Vec3<f64>, tol: Tol) -> AtRestBody<f64> {
    let apex = pose.transform_point(Point3::new(0.0, 2.0, 0.0));
    let centre = apex + pose.transform_vec(n).normalize() * 0.4;
    finished(
        "the ball",
        ball_poled_z(0.4, centre - Point3::origin(), tol),
        tol,
    )
}

/// Whether `r` is the refusal the apex poses below reach: the result
/// does not finish, and every finding is a half-edge the cone's chart
/// images no piece of, at the wall of a piece ending at the apex, where
/// the chart's azimuth has no lever. The wall reads one of two ways,
/// whichever piece and carrier it names: no general lane for the azimuth
/// channel's pose, or the projected image's sector check escalated
/// (`pcurve_projected_sector`).
fn the_cone_chart_has_no_image(r: &Result<topo::BooleanResult<f64>, topo::BooleanError>) -> bool {
    let Err(topo::BooleanError::ResultInvalid { findings }) = r else {
        return false;
    };
    !findings.as_slice().is_empty()
        && findings.as_slice().iter().all(|f| {
            let topo::ValidationError::Pcurve {
                finding: topo::pcurves::PcurveMintError::Certify { error, .. },
            } = f
            else {
                return false;
            };
            match error {
                geom_brep::PcurveCertifyError::NoGeneralLane {
                    chart: geom::SurfaceKind::Cone,
                    gap:
                        geom_brep::LaneGap::Pose {
                            channel: geom_brep::SectorChannel::Azimuth,
                            ..
                        },
                    ..
                } => true,
                geom_brep::PcurveCertifyError::Escalated {
                    check: geom_brep::PcurveCheck::GeneralLane,
                    cause,
                    ..
                } => cause.predicate == Some("pcurve_projected_sector"),
                _ => false,
            }
        })
}

/// **A ball or a rod whose surface runs through the cone's apex reads
/// the apex's section node, in every op and order.** The ball of radius
/// `0.4` on `K`'s apex, its normal there off the seams: within one face
/// (`(1, 0.3, 0.5)`) and across a seam meridian (`(0.3, 0.2, 1)`), with
/// `K` in place and moved off every axis (turned `0.9` about
/// `(1, 0.4, −0.7)` through its apex, then moved by `(0.3, −0.2, 0.5)`),
/// each ball's centre along that normal from the apex; and the rod of
/// radius `0.4` along `z` whose wall runs through the apex, its axis
/// `0.4` from the apex along `(cos 0.2, sin 0.2, 0)`. In each the sphere's
/// (or the wall's) tangent plane at the apex cuts the cone in two
/// rulings, the section's node (C5), and the cone's corner at the apex
/// is pierced: each germ leaving the apex is minted from the node's arc
/// end along its ray (`topo::boolean::node::apex_arc`), the join reads
/// the arc by the end its chord leaves along, and the zip reads the
/// apex's one-vertex seam as an arc's two ends at one node. The result
/// then stops at the finish: the arc's fitted carrier, ending at the
/// apex, has no image on the cone's chart, whose azimuth has no lever
/// there, read either way the wall reads
/// ([`the_cone_chart_has_no_image`],
/// `work/sectcone/a-fitted-section-arc-ending-at-a-cones-apex-has-no-image-on-the-cone-chart.md`).
/// These poses stop there; not every pose through the apex does (the
/// rows below). The pin goes red the day that image is minted; a desync,
/// a broken invariant or a misbuilt body is red whatever it says.
#[test]
fn a_ball_or_a_rod_through_the_cones_apex_reads_its_node_in_every_order() {
    let tol = Tol::witness();
    let apex = Point3::new(0.0, 2.0, 0.0);
    let moved = Affine3::translation(Vec3::new(0.3, -0.2, 0.5))
        * Affine3::rotation_about_axis(apex, Vec3::new(1.0, 0.4, -0.7).normalize(), 0.9);
    let (one_face, across) = (Vec3::new(1.0, 0.3, 0.5), Vec3::new(0.3, 0.2, 1.0));
    let (phi, rho) = (0.2_f64, 0.4);
    let mut poses = Vec::new();
    for (where_, pose) in [("in place", Affine3::identity()), ("moved", moved)] {
        for (what, n) in [("within one face", one_face), ("across a seam", across)] {
            poses.push((
                format!("the ball {what}, {where_}"),
                cone(pose, tol),
                ball_on_the_apex(pose, n, tol),
            ));
        }
    }
    poses.push((
        "the rod".to_owned(),
        cone(Affine3::identity(), tol),
        finished(
            "the rod",
            crate::common::cavity::rod(
                Point2::new(rho * phi.cos(), 2.0 + rho * phi.sin()),
                rho,
                -1.5,
                1.5,
            ),
            tol,
        ),
    ));
    for (what, k, other) in &poses {
        for (name, a, b) in [("the cone first", k, other), ("the other first", other, k)] {
            for (op, r) in [
                ("∪", topo::union(a, b, tol)),
                ("∩", topo::intersect(a, b, tol)),
                ("∖", topo::subtract(a, b, tol)),
            ] {
                let label = format!("{what}, {name}, {op}");
                if !the_cone_chart_has_no_image(&r) {
                    let (_, shown) = outcome(&label, r, tol);
                    panic!("{label}: {shown}, not the cone chart's missing image");
                }
            }
        }
    }
}

/// **A rod through the moved cone's apex escalates its section's ruling
/// read, in every op and order.** `K` moved as above (its apex at
/// `(0.3, 1.8, 0.5)`), and the rod of radius `0.4` along `z` whose wall
/// runs through that apex, its axis `0.4` from it along
/// `(cos −0.5, sin −0.5, 0)`: the wall's tangent plane there cuts `K` in
/// two rulings, a node, as in the rod above. Every run stops before any
/// pierce, on the section: whether the ruling's branch straddles the
/// cut is read in band (`ruling_branch_cut_straddle`), so the apex's node
/// is never reached. A desync, a broken invariant or a misbuilt body is
/// red; so is a run that gets past that read, which this row then no
/// longer describes.
#[test]
fn a_rod_through_the_moved_cones_apex_escalates_its_ruling_read_in_every_order() {
    let tol = Tol::witness();
    let apex = Point3::new(0.0, 2.0, 0.0);
    let moved = Affine3::translation(Vec3::new(0.3, -0.2, 0.5))
        * Affine3::rotation_about_axis(apex, Vec3::new(1.0, 0.4, -0.7).normalize(), 0.9);
    let at = moved.transform_point(apex);
    let (phi, rho) = (-0.5_f64, 0.4);
    let k = cone(moved, tol);
    let rod = finished(
        "the rod",
        crate::common::cavity::rod(
            Point2::new(at.x + rho * phi.cos(), at.y + rho * phi.sin()),
            rho,
            at.z - 1.5,
            at.z + 1.5,
        ),
        tol,
    );
    for (name, a, b) in [("the cone first", &k, &rod), ("the rod first", &rod, &k)] {
        for (op, r) in [
            ("∪", topo::union(a, b, tol)),
            ("∩", topo::intersect(a, b, tol)),
            ("∖", topo::subtract(a, b, tol)),
        ] {
            let label = format!("{name}, {op}");
            match r {
                Err(topo::BooleanError::Escalated { diag, .. })
                    if diag.predicate == Some("ruling_branch_cut_straddle") => {}
                other => {
                    let (_, shown) = outcome(&label, other, tol);
                    panic!("{label}: {shown}, not the ruling's straddle read in band");
                }
            }
        }
    }
}

/// **A ball centred on the cone's axis, its sphere through the apex,
/// refuses typed in every op and order**; so does a second cone whose
/// side holds the apex, `K` moved up one of its own rulings. The ball of
/// radius `0.4` about `(0, 1.6, 0)`, with `K` in place and moved as
/// above: the sphere meets `K` in circles about the axis, which the
/// section value reads elsewhere (a closed form), so no node of a carried
/// section lists the apex, and its pierce refuses
/// `CurvedBooleanUnsupported` on the sphere, the face the apex stands on
/// (`topo::boolean::node::apex_node`). The second cone, `K` moved `0.5`
/// up its ruling at azimuth `0.7`, has `K`'s aperture on a parallel axis,
/// a pair the value leaves unclassified; it shares that ruling with `K`,
/// and every run refuses that ruling's pierce, `CurvedPierceUnsupported`,
/// before the apex. A desync, a broken invariant or a misbuilt body is red.
#[test]
fn a_ball_on_the_cones_axis_or_a_parallel_cone_through_its_apex_refuses_typed_in_every_order() {
    let tol = Tol::witness();
    let apex = Point3::new(0.0, 2.0, 0.0);
    let moved = Affine3::translation(Vec3::new(0.3, -0.2, 0.5))
        * Affine3::rotation_about_axis(apex, Vec3::new(1.0, 0.4, -0.7).normalize(), 0.9);
    let ruling = Vec3::new(0.7_f64.cos(), -2.0, 0.7_f64.sin()).normalize();
    for (where_, pose) in [("in place", Affine3::identity()), ("moved", moved)] {
        let k = cone(pose, tol);
        let centre = pose.transform_point(Point3::new(0.0, 1.6, 0.0));
        let ball = finished(
            "the ball",
            ball_poled_z(0.4, centre - Point3::origin(), tol),
            tol,
        );
        let up = Affine3::translation(pose.transform_vec(ruling * -0.5));
        let parallel = cone(up * pose, tol);
        for (what, other, sphere) in [
            ("the ball", &ball, true),
            ("the parallel cone", &parallel, false),
        ] {
            for (name, a, b, other_op) in [
                ("the cone first", &k, other, topo::Operand::B),
                ("the other first", other, &k, topo::Operand::A),
            ] {
                for (op, r) in [
                    ("∪", topo::union(a, b, tol)),
                    ("∩", topo::intersect(a, b, tol)),
                    ("∖", topo::subtract(a, b, tol)),
                ] {
                    let label = format!("{what} {where_}, {name}, {op}");
                    match r {
                        Err(topo::BooleanError::CurvedBooleanUnsupported {
                            operand,
                            kind: geom::SurfaceKind::Sphere,
                            ..
                        }) if sphere => assert_eq!(
                            operand, other_op,
                            "{label}: the apex stands on the ball's face"
                        ),
                        Err(topo::BooleanError::CurvedPierceUnsupported { .. }) if !sphere => {}
                        other => {
                            let (_, shown) = outcome(&label, other, tol);
                            panic!("{label}: {shown}, not the typed refusal");
                        }
                    }
                }
            }
        }
    }
}
