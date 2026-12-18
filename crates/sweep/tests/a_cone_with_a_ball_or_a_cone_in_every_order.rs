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
//! Two rows put the partner's surface through `K`'s apex, where the
//! section is noded: in general pose the apex corner reads the node and
//! the runs stop at the cone chart's image of the arc leaving it; with
//! the node's rays on `K`'s seams the seam refuses first, at its touch.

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
/// meridians. Each seam leaves the apex along a node ray, tangent to the
/// ball's face, which the sweep reads as a touch at its span's end on a
/// curved face and does not settle: each run refuses that pierce, typed,
/// never a desync or a misbuilt body. The general pose reads the apex's
/// node (`a_ball_or_a_rod_through_the_cones_apex_reads_its_node_in_every_order`);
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
/// by `pose`, its outward normal there `n` (in `K`'s rest frame).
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
/// does not finish, every finding a half-edge with no image on the
/// cone's chart, its first piece's azimuth unposed (the piece ends at
/// the apex, where the chart's azimuth has no lever).
fn the_cone_chart_has_no_image(r: &Result<topo::BooleanResult<f64>, topo::BooleanError>) -> bool {
    let Err(topo::BooleanError::ResultInvalid { findings }) = r else {
        return false;
    };
    !findings.as_slice().is_empty()
        && findings.as_slice().iter().all(|f| {
            matches!(
                f,
                topo::ValidationError::Pcurve {
                    finding: topo::pcurves::PcurveMintError::Certify {
                        error: geom_brep::PcurveCertifyError::NoGeneralLane {
                            chart: geom::SurfaceKind::Cone,
                            gap: geom_brep::LaneGap::Pose {
                                channel: geom_brep::SectorChannel::Azimuth,
                                ..
                            },
                            ..
                        },
                        ..
                    },
                }
            )
        })
}

/// **A ball or a rod whose surface runs through the cone's apex reads
/// the apex's section node, in every op and order.** The ball of radius
/// `0.4` on `K`'s apex, its normal there off the seams: within one face
/// (`(1, 0.3, 0.5)`) and across a seam meridian (`(0.3, 0.2, 1)`), with
/// `K` in place and moved off every axis (turned `0.9` about
/// `(1, 0.4, −0.7)` through its apex, then moved by `(0.3, −0.2, 0.5)`);
/// and the rod of radius `0.4` along `z` whose wall runs through the
/// apex, its normal there `(cos 0.2, sin 0.2, 0)`. In each the sphere's
/// (or the wall's) tangent plane at the apex cuts the cone in two
/// rulings, the section's node (C5), and the cone's corner at the apex
/// is pierced: each germ leaving the apex is minted from the node's arc
/// end along its ray (`topo::boolean::node::apex_arc`), the join reads
/// the arc by the end its chord leaves along, and the zip reads the
/// apex's one-vertex seam as an arc's two ends at one node. The result
/// then stops at the finish: the arc's fitted carrier, ending at the
/// apex, has no image on the cone's chart, whose azimuth has no lever
/// there (`work/sectcone/a-fitted-section-arc-ending-at-a-cones-apex-has-no-image-on-the-cone-chart.md`).
/// The pin goes red the day that image is minted; a desync, a broken
/// invariant or a misbuilt body is red whatever it says.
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

// ---------------------------------------------------------------------
// Review probes (9560 r1). Each row prints what every run reaches and
// then fails, so the hosted log carries the lines.
// ---------------------------------------------------------------------

fn r1_show(
    label: &str,
    r: Result<topo::BooleanResult<f64>, topo::BooleanError>,
    tol: Tol,
) -> (Option<f64>, String) {
    match r {
        Ok(got) => match got.body() {
            None => (Some(0.0), format!("R1| {label} => BUILT empty")),
            Some(b) => {
                let valid = topo::validate_geometric(&b.body, tol);
                let m =
                    topo::mass_properties(&b.body, tol, topo::test_support::pinned_resolution(tol));
                match (&valid, &m) {
                    (Ok(_), Ok(m)) => (
                        Some(m.enclosure.volume),
                        format!(
                            "R1| {label} => BUILT valid vol {} pad {:e}",
                            m.enclosure.volume, m.enclosure.volume_pad
                        ),
                    ),
                    _ => (
                        None,
                        format!(
                            "R1| {label} => BUILT-BAD valid_ok={} mass_ok={} {}",
                            valid.is_ok(),
                            m.is_ok(),
                            format!("{:?}", valid.as_ref().err())
                                .chars()
                                .take(300)
                                .collect::<String>()
                        ),
                    ),
                }
            }
        },
        Err(e) => {
            let lane = the_cone_chart_has_no_image(&Err(e.clone()));
            let shown: String = format!("{e:?}").chars().take(420).collect();
            (
                None,
                format!(
                    "R1| {label} => {}{shown}",
                    if lane { "[NOLANE-CONE-AZIMUTH] " } else { "" }
                ),
            )
        }
    }
}

fn r1_runs(
    what: &str,
    k: &AtRestBody<f64>,
    other: &AtRestBody<f64>,
    which: &[usize],
    tol: Tol,
    out: &mut Vec<String>,
) {
    let (vk, vo) = (
        topo::mass_properties(k, tol, topo::test_support::pinned_resolution(tol))
            .map(|m| m.enclosure.volume)
            .ok(),
        topo::mass_properties(other, tol, topo::test_support::pinned_resolution(tol))
            .map(|m| m.enclosure.volume)
            .ok(),
    );
    out.push(format!("R1| {what}: |K| = {vk:?}, |other| = {vo:?}"));
    let mut vols = [None; 6];
    for &i in which {
        let (a, b, name) = if i < 3 {
            (k, other, "K first")
        } else {
            (other, k, "other first")
        };
        let (op, r) = match i % 3 {
            0 => ("u", topo::union(a, b, tol)),
            1 => ("n", topo::intersect(a, b, tol)),
            _ => ("-", topo::subtract(a, b, tol)),
        };
        let (v, line) = r1_show(&format!("{what}, {name}, {op}"), r, tol);
        vols[i] = v;
        println!("{line}");
        out.push(line);
    }
    for base in [0, 3] {
        if let (Some(u), Some(n), Some(d), Some(vk), Some(vo)) =
            (vols[base], vols[base + 1], vols[base + 2], vk, vo)
        {
            let va = if base == 0 { vk } else { vo };
            out.push(format!(
                "R1| {what}, order {base}: closure u+n-(a+b) = {:e}, d-(a-n) = {:e}",
                u + n - vk - vo,
                d - (va - n)
            ));
        }
    }
}

const R1_ALL: [usize; 6] = [0, 1, 2, 3, 4, 5];

fn r1_ball(r: f64, apex: Point3<f64>, n: Vec3<f64>, tol: Tol) -> AtRestBody<f64> {
    let centre = apex + n.normalize() * r;
    finished(
        "the ball",
        ball_poled_z(r, centre - Point3::origin(), tol),
        tol,
    )
}

fn r1_apex() -> Point3<f64> {
    Point3::new(0.0, 2.0, 0.0)
}

/// A: the apex a touch (the tangent plane meets the cone at the apex alone).
#[test]
fn r1p_a_touch_poses() {
    let tol = Tol::witness();
    let k = cone(Affine3::identity(), tol);
    let mut out = Vec::new();
    for (what, n) in [
        (
            "A touch, ball above (0.1,1,0.05)",
            Vec3::new(0.1, 1.0, 0.05),
        ),
        (
            "A touch, ball below, crossing elsewhere (0.1,-1,0.05)",
            Vec3::new(0.1, -1.0, 0.05),
        ),
    ] {
        r1_runs(
            what,
            &k,
            &r1_ball(0.4, r1_apex(), n, tol),
            &R1_ALL,
            tol,
            &mut out,
        );
    }
    panic!("PROBE-REPORT\n{}", out.join("\n"));
}

/// B: the two rulings close to each other (the tangent plane near the cone's own).
#[test]
fn r1p_b_near_critical_tilt() {
    let tol = Tol::witness();
    let k = cone(Affine3::identity(), tol);
    let mut out = Vec::new();
    for delta in [0.3_f64, 0.03, 3e-3, 3e-4, 3e-5, 3e-6] {
        let t = (0.5 * delta.cos()).atan();
        let n = Vec3::new(-t.cos(), -t.sin(), 0.0);
        r1_runs(
            &format!("B near-critical delta {delta:e}"),
            &k,
            &r1_ball(0.4, r1_apex(), n, tol),
            &[0, 1],
            tol,
            &mut out,
        );
    }
    panic!("PROBE-REPORT\n{}", out.join("\n"));
}

/// C: a second cone whose side runs through K's apex.
#[test]
fn r1p_c_cone_on_cone() {
    let tol = Tol::witness();
    let k = cone(Affine3::identity(), tol);
    let rot =
        Affine3::rotation_about_axis(Point3::origin(), Vec3::new(1.0, 0.4, -0.7).normalize(), 0.9);
    let q = Point3::new(0.5 * 0.4_f64.cos(), 1.0, 0.5 * 0.4_f64.sin());
    let to = Affine3::translation(r1_apex() - rot.transform_point(q));
    let k2 = cone(to * rot, tol);
    let mut out = Vec::new();
    r1_runs("C cone on cone", &k, &k2, &R1_ALL, tol, &mut out);
    panic!("PROBE-REPORT\n{}", out.join("\n"));
}

/// D: K's apex on a torus (R 2, r 1 about y), K turned about its apex.
#[test]
fn r1p_d_torus() {
    use profile::{Profile, SketchPlane, test_support::bulge_loop};
    let tol = Tol::witness();
    let lp = bulge_loop(vec![
        (Point2::new(2.0, -1.0), 1.0),
        (Point2::new(2.0, 1.0), 1.0),
    ]);
    let vp = Profile::new(SketchPlane::xy(), vec![lp])
        .validate(tol)
        .unwrap();
    let torus: AtRestBody<f64> = revolve(&vp, axis_y(), Revolution::Full, tol).unwrap().body;
    let (psi, theta) = (0.3_f64, 0.5_f64);
    let p = Point3::new(
        (2.0 + psi.cos()) * theta.cos(),
        psi.sin(),
        (2.0 + psi.cos()) * theta.sin(),
    );
    let pose = Affine3::translation(p - r1_apex())
        * Affine3::rotation_about_axis(r1_apex(), Vec3::new(1.0, 0.4, -0.7).normalize(), 0.2);
    let k = cone(pose, tol);
    let mut out = Vec::new();
    r1_runs("D torus", &k, &torus, &R1_ALL, tol, &mut out);
    panic!("PROBE-REPORT\n{}", out.join("\n"));
}

/// F: the rulings close to K's seams (near the pinned tangent-seam pose), and that pose itself.
#[test]
fn r1p_f_near_the_seams() {
    let tol = Tol::witness();
    let k = cone(Affine3::identity(), tol);
    let mut out = Vec::new();
    for t in [1e-2_f64, 1e-4, 1e-6, 0.0] {
        let n = Vec3::new(t.cos(), t.sin(), 0.0);
        r1_runs(
            &format!("F near seams t {t:e}"),
            &k,
            &r1_ball(0.4, r1_apex(), n, tol),
            &[1, 4],
            tol,
            &mut out,
        );
    }
    panic!("PROBE-REPORT\n{}", out.join("\n"));
}

/// G: other radii.
#[test]
fn r1p_g_radii() {
    let tol = Tol::witness();
    let k = cone(Affine3::identity(), tol);
    let mut out = Vec::new();
    for r in [3.0, 0.05] {
        r1_runs(
            &format!("G radius {r}"),
            &k,
            &r1_ball(r, r1_apex(), Vec3::new(1.0, 0.3, 0.5), tol),
            &[0, 1, 2],
            tol,
            &mut out,
        );
    }
    panic!("PROBE-REPORT\n{}", out.join("\n"));
}

/// H: the apex at the ball's four equator points on x and y (one may be on the ball's own seam), K turned about its apex.
#[test]
fn r1p_h_ball_equator_points() {
    let tol = Tol::witness();
    let turn = Affine3::rotation_about_axis(r1_apex(), Vec3::new(1.0, 0.4, -0.7).normalize(), 0.9);
    let k = cone(turn, tol);
    let mut out = Vec::new();
    for (what, n) in [
        ("H +x", Vec3::new(1.0, 0.0, 0.0)),
        ("H -x", Vec3::new(-1.0, 0.0, 0.0)),
        ("H +y", Vec3::new(0.0, 1.0, 0.0)),
        ("H -y", Vec3::new(0.0, -1.0, 0.0)),
        ("H +z (a pole)", Vec3::new(0.0, 0.0, 1.0)),
    ] {
        r1_runs(
            what,
            &k,
            &r1_ball(0.4, r1_apex(), n, tol),
            &[1, 4],
            tol,
            &mut out,
        );
    }
    panic!("PROBE-REPORT\n{}", out.join("\n"));
}

/// The new row's five poses.
fn r1_row_poses(tol: Tol) -> Vec<(String, AtRestBody<f64>, AtRestBody<f64>)> {
    let apex = r1_apex();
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
    poses
}

fn r1_mutant(m: u8) {
    topo::R1_MUT.store(m, core::sync::atomic::Ordering::Relaxed);
    let tol = Tol::witness();
    let mut kinds: std::collections::BTreeMap<String, usize> = std::collections::BTreeMap::new();
    let (mut pass, mut total) = (0, 0);
    for (_what, k, other) in &r1_row_poses(tol) {
        for (a, b) in [(k, other), (other, k)] {
            for r in [
                topo::union(a, b, tol),
                topo::intersect(a, b, tol),
                topo::subtract(a, b, tol),
            ] {
                total += 1;
                if the_cone_chart_has_no_image(&r) {
                    pass += 1;
                    *kinds.entry("[NOLANE-CONE-AZIMUTH]".to_owned()).or_default() += 1;
                } else {
                    let shown: String = match &r {
                        Ok(_) => "BUILT".to_owned(),
                        Err(e) => format!("{e:?}").chars().take(200).collect(),
                    };
                    *kinds.entry(shown).or_default() += 1;
                }
            }
        }
    }
    // The resting cylinder, on K: the rod's lowest ruling through the apex.
    let k = cone(Affine3::identity(), tol);
    let rod = finished(
        "the rod",
        crate::common::cavity::rod(Point2::new(0.0, 2.5), 0.5, -1.0, 1.0),
        tol,
    );
    let rest: Vec<String> = [
        topo::union(&k, &rod, tol),
        topo::intersect(&k, &rod, tol),
        topo::subtract(&k, &rod, tol),
        topo::subtract(&rod, &k, tol),
    ]
    .into_iter()
    .map(|r| match r {
        Ok(_) => "BUILT".to_owned(),
        Err(e) => format!("{e:?}").chars().take(160).collect(),
    })
    .collect();
    panic!(
        "PROBE-REPORT\nR1| mutant M{m}: the new row's predicate held on {pass} of {total}\nR1| M{m} outcomes: {kinds:#?}\nR1| M{m} resting rod on K: {rest:#?}"
    );
}

#[test]
fn r1m_0_control() {
    r1_mutant(0);
}
#[test]
fn r1m_1_old_gate() {
    r1_mutant(1);
}
#[test]
fn r1m_2_other_nappe() {
    r1_mutant(2);
}
#[test]
fn r1m_3_no_ray_at_start() {
    r1_mutant(3);
}
#[test]
fn r1m_4_old_zip() {
    r1_mutant(4);
}
#[test]
fn r1m_5_no_ray_at_end() {
    r1_mutant(5);
}
#[test]
fn r1m_6_no_touch_check() {
    r1_mutant(6);
}
#[test]
fn r1m_9_the_arcs_other_ray_as_the_germ() {
    r1_mutant(9);
}

/// D2: K's apex on the torus where its tangent plane cuts K in two rulings.
#[test]
fn r2p_d_torus_node() {
    use profile::{Profile, SketchPlane, test_support::bulge_loop};
    let tol = Tol::witness();
    let lp = bulge_loop(vec![
        (Point2::new(2.0, -1.0), 1.0),
        (Point2::new(2.0, 1.0), 1.0),
    ]);
    let vp = Profile::new(SketchPlane::xy(), vec![lp])
        .validate(tol)
        .unwrap();
    let torus: AtRestBody<f64> = revolve(&vp, axis_y(), Revolution::Full, tol).unwrap().body;
    let (psi, theta) = (0.3_f64, 0.5_f64);
    let p = Point3::new(
        (2.0 + psi.cos()) * theta.cos(),
        psi.sin(),
        (2.0 + psi.cos()) * theta.sin(),
    );
    let pose = Affine3::translation(p - r1_apex())
        * Affine3::rotation_about_axis(r1_apex(), Vec3::new(1.0, 0.4, -0.7).normalize(), -0.2);
    let k = cone(pose, tol);
    let mut out = Vec::new();
    r1_runs("D2 torus node", &k, &torus, &R1_ALL, tol, &mut out);
    panic!("PROBE-REPORT\n{}", out.join("\n"));
}

/// H2: the apex on the ball's meridian in y = 0 (either side), K spun about its axis.
#[test]
fn r2p_h_ball_meridian() {
    let tol = Tol::witness();
    let spin = Affine3::rotation_about_axis(r1_apex(), Vec3::unit_y(), 0.7);
    let k = cone(spin, tol);
    let mut out = Vec::new();
    let (c, s) = (0.3_f64.cos(), 0.3_f64.sin());
    for (what, n) in [
        ("H2 apex at the ball's +x meridian", Vec3::new(-c, 0.0, -s)),
        ("H2 apex at the ball's -x meridian", Vec3::new(c, 0.0, s)),
    ] {
        r1_runs(
            what,
            &k,
            &r1_ball(0.4, r1_apex(), n, tol),
            &R1_ALL,
            tol,
            &mut out,
        );
    }
    panic!("PROBE-REPORT\n{}", out.join("\n"));
}

/// E2: a rod along z whose wall runs through the apex of K moved off every axis.
#[test]
fn r2p_e_rod_skew() {
    let tol = Tol::witness();
    let moved = Affine3::translation(Vec3::new(0.3, -0.2, 0.5))
        * Affine3::rotation_about_axis(r1_apex(), Vec3::new(1.0, 0.4, -0.7).normalize(), 0.9);
    let k = cone(moved, tol);
    let at = moved.transform_point(r1_apex());
    let (phi, rho) = (-0.5_f64, 0.4);
    let rod = finished(
        "the rod",
        crate::common::cavity::rod(
            Point2::new(at.x + rho * phi.cos(), at.y + rho * phi.sin()),
            rho,
            -1.5,
            2.5,
        ),
        tol,
    );
    let mut out = Vec::new();
    out.push(format!("R1| E2 apex at {at:?}"));
    r1_runs("E2 rod skew", &k, &rod, &R1_ALL, tol, &mut out);
    panic!("PROBE-REPORT\n{}", out.join("\n"));
}

/// C2: two cones, each apex on the other's side (they share a ruling's line).
#[test]
fn r2p_c_mutual_apexes() {
    let tol = Tol::witness();
    let k = cone(Affine3::identity(), tol);
    let s5 = 5.0_f64.sqrt();
    let u = Vec3::new(2.0 / s5, 1.0 / s5, 1.0).normalize();
    let half = Affine3::rotation_about_axis(Point3::new(0.25, 1.5, 0.0), u, PI);
    let k2 = cone(half, tol);
    let mut out = Vec::new();
    r1_runs("C2 mutual apexes", &k, &k2, &R1_ALL, tol, &mut out);
    panic!("PROBE-REPORT\n{}", out.join("\n"));
}

/// J: the apex in and near the band of the sphere (off it by `d` along the normal).
#[test]
fn r3p_j_apex_near_the_band() {
    let tol = Tol::witness();
    let k = cone(Affine3::identity(), tol);
    let mut out = Vec::new();
    let n = Vec3::new(1.0, 0.3, 0.5).normalize();
    for d in [3e-10_f64, 8e-10, 2e-9, 5e-9, 9e-9, 2e-8, 1e-7, 1e-5] {
        for sign in [1.0, -1.0] {
            let centre = r1_apex() + n * (0.4 + sign * d);
            let ball = finished(
                "the ball",
                ball_poled_z(0.4, centre - Point3::origin(), tol),
                tol,
            );
            r1_runs(
                &format!("J apex off the sphere by {:e}", sign * d),
                &k,
                &ball,
                &[1, 3],
                tol,
                &mut out,
            );
        }
    }
    panic!("PROBE-REPORT\n{}", out.join("\n"));
}
