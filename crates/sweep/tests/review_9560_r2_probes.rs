//! Review 9560 r2 probes (a reviewer's probe branch, never merged).
//!
//! Every test here ends in a `REVIEW9560 REPORT` panic carrying what it
//! measured, so the probe's log shows it; a `DEFECT` line in a report is
//! the finding, not the panic itself.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::FRAC_PI_2;
use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
use profile::{Profile, ProfileLoop, RawLoop, SketchPlane, test_support::bulge_loop};
use std::sync::atomic::Ordering;
use sweep::test_support::{ball_poled_z, finished};
use sweep::{Revolution, revolve};
use topo::AtRestBody;

use crate::revolve_common::{axis_y, validated};

fn k_apex() -> Point3<f64> {
    Point3::new(0.0, 2.0, 0.0)
}

/// The cone `K` (base radius 1 at y = 0, apex (0, 2, 0), seams on ±z), moved by `pose`.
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

/// The pose taking `K`'s apex to `apex` and its axis (`−y`) to `axis`.
fn cone_pose(apex: Point3<f64>, axis: Vec3<f64>) -> Affine3<f64> {
    let from = Vec3::new(0.0, -1.0, 0.0);
    let to = axis.normalize();
    let k = from.cross(to);
    let turn = if k.norm() < 1e-12 {
        Affine3::identity()
    } else {
        Affine3::rotation_about_axis(
            k_apex(),
            k.normalize(),
            from.dot(to).clamp(-1.0, 1.0).acos(),
        )
    };
    Affine3::translation(apex - k_apex()) * turn
}

/// A ball of radius `r` whose sphere runs through `K`'s apex (moved by
/// `pose`), its outward normal there `n` in `K`'s rest frame.
fn ball_on_the_apex(pose: Affine3<f64>, n: Vec3<f64>, r: f64, tol: Tol) -> AtRestBody<f64> {
    let apex = pose.transform_point(k_apex());
    let centre = apex - pose.transform_vec(n).normalize() * r;
    finished(
        "the ball",
        ball_poled_z(r, centre - Point3::origin(), tol),
        tol,
    )
}

/// `n̂ · â` for a normal `n` at `K`'s apex (`â = −y`): a node where its
/// size is below `sin α = 1/√5`.
fn form(n: Vec3<f64>) -> f64 {
    n.normalize().dot(Vec3::new(0.0, -1.0, 0.0))
}

fn rod_through_apex(phi: f64, rho: f64, motion: Affine3<f64>, tol: Tol) -> AtRestBody<f64> {
    let body = crate::common::cavity::rod(
        Point2::new(rho * phi.cos(), 2.0 + rho * phi.sin()),
        rho,
        -1.5,
        1.5,
    );
    finished(
        "the rod",
        topo::transform_rigid(&body, &geom_core::test_support::rigid(&motion, tol)).unwrap(),
        tol,
    )
}

/// The torus `R`, `r` about `y`, moved so its point at tube angle `beta`
/// and azimuth `phi`, turned by `turn` about the origin, lands on the apex.
/// Returns the body and its normal at the apex.
fn torus_through_apex(
    (big, small): (f64, f64),
    (beta, phi): (f64, f64),
    turn: Affine3<f64>,
    tol: Tol,
) -> (AtRestBody<f64>, Vec3<f64>) {
    let lp = bulge_loop(vec![
        (Point2::new(big, -small), 1.0),
        (Point2::new(big, small), 1.0),
    ]);
    let vp = Profile::new(SketchPlane::xy(), vec![lp])
        .validate(tol)
        .unwrap();
    let body = revolve(&vp, axis_y(), Revolution::Full, tol)
        .expect("the torus revolves")
        .body;
    let rho = big + small * beta.cos();
    let p0 = Point3::new(rho * phi.cos(), small * beta.sin(), rho * phi.sin());
    let n0 = Vec3::new(beta.cos() * phi.cos(), beta.sin(), beta.cos() * phi.sin());
    let p1 = turn.transform_point(p0);
    let motion = Affine3::translation(k_apex() - p1) * turn;
    let n = turn.transform_vec(n0);
    (
        finished(
            "the torus",
            topo::transform_rigid(&body, &geom_core::test_support::rigid(&motion, tol)).unwrap(),
            tol,
        ),
        n,
    )
}

/// Whether `r` is the cone chart's missing image (the PR's pin).
fn pcurve_wall(r: &Result<topo::BooleanResult<f64>, topo::BooleanError>) -> bool {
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

fn short(s: String) -> String {
    if s.len() > 420 {
        let mut cut = 420;
        while !s.is_char_boundary(cut) {
            cut -= 1;
        }
        format!("{}…", &s[..cut])
    } else {
        s
    }
}

fn volume(body: &AtRestBody<f64>, tol: Tol) -> Result<(f64, f64), String> {
    topo::mass_properties(body, tol, topo::test_support::pinned_resolution(tol))
        .map(|m| (m.enclosure.volume, m.enclosure.volume_pad))
        .map_err(|e| short(format!("{e:?}")))
}

/// One run's outcome line, and its volume where it built.
fn classify(
    r: Result<topo::BooleanResult<f64>, topo::BooleanError>,
    tol: Tol,
) -> (String, Option<(f64, f64)>) {
    if pcurve_wall(&r) {
        return ("PCURVE-WALL (the PR's pin)".to_owned(), None);
    }
    match r {
        Ok(got) => match got.body() {
            None => ("BUILT empty".to_owned(), Some((0.0, 0.0))),
            Some(b) => match topo::validate_geometric(&b.body, tol) {
                Err(e) => (short(format!("DEFECT built an invalid body: {e:?}")), None),
                Ok(()) => {
                    let cert = topo::validate_geometric_certificate(&b.body, tol).is_ok();
                    match volume(&b.body, tol) {
                        Ok((v, p)) => (
                            format!("BUILT valid, certificate {cert}, volume {v:.9} ± {p:.2e}"),
                            Some((v, p)),
                        ),
                        Err(e) => (format!("BUILT valid, volume refused: {e}"), None),
                    }
                }
            },
        },
        Err(
            e @ (topo::BooleanError::JoinDesync { .. }
            | topo::BooleanError::ClassificationInvariant { .. }),
        ) => (short(format!("DEFECT {e:?}")), None),
        Err(e) => (short(format!("refused {e:?}")), None),
    }
}

fn run(
    op: &str,
    a: &AtRestBody<f64>,
    b: &AtRestBody<f64>,
    tol: Tol,
) -> Result<topo::BooleanResult<f64>, topo::BooleanError> {
    match op {
        "∪" => topo::union(a, b, tol),
        "∩" => topo::intersect(a, b, tol),
        _ => topo::subtract(a, b, tol),
    }
}

fn take_notes() -> Vec<String> {
    std::mem::take(&mut *topo::review_9560::NOTES.lock().unwrap())
}

/// Every op in both orders; the lines, `true` where a line is a DEFECT.
fn every_order(
    what: &str,
    (k, other): (&AtRestBody<f64>, &AtRestBody<f64>),
    tol: Tol,
    out: &mut Vec<String>,
) {
    topo::review_9560::RECORD.store(1, Ordering::SeqCst);
    let vk = volume(k, tol).ok();
    let vo = volume(other, tol).ok();
    for (name, a, b, va, vb) in [
        ("the cone first", k, other, vk, vo),
        ("the other first", other, k, vo, vk),
    ] {
        let mut got = Vec::new();
        for op in ["∪", "∩", "∖"] {
            take_notes();
            let (line, v) = classify(run(op, a, b, tol), tol);
            let notes: Vec<String> = take_notes()
                .into_iter()
                .filter(|n| n.starts_with("gate body") || n.contains("smooth=false"))
                .collect();
            out.push(format!("  {what}, {name}, {op}: {line}"));
            for n in notes.iter().take(4) {
                out.push(format!("      note: {n}"));
            }
            got.push(v);
        }
        if let ([Some((vu, pu)), Some((vi, pi)), Some((vd, pd))], Some((va, pa)), Some((vb, pb))) =
            ([got[0], got[1], got[2]], va, vb)
        {
            let pads = pu + pi + pa + pb + 1e-7;
            let union_ok = (vu + vi - va - vb).abs() <= pads;
            let diff_ok = (vd - (va - vi)).abs() <= pd + pa + pi + 1e-7;
            out.push(format!(
                "  {what}, {name}: closures {} (∪+∩ {:.9} vs |A|+|B| {:.9}; ∖ {:.9} vs {:.9})",
                if union_ok && diff_ok {
                    "hold"
                } else {
                    "DEFECT: broken"
                },
                vu + vi,
                va + vb,
                vd,
                va - vi
            ));
        }
    }
}

fn report(name: &str, out: &[String]) -> ! {
    let defects = out.iter().filter(|l| l.contains("DEFECT")).count();
    panic!(
        "REVIEW9560 REPORT {name}: {defects} defect line(s)\n{}\nREVIEW9560 END {name}",
        out.join("\n")
    );
}

/// Claim 5: poses beyond the PR's 30 runs.
#[test]
fn r2_poses_balls() {
    let tol = Tol::witness();
    let mut out = Vec::new();
    let id = Affine3::identity();
    let moved = Affine3::translation(Vec3::new(-0.4, 0.3, 0.2))
        * Affine3::rotation_about_axis(k_apex(), Vec3::new(-0.3, 1.0, 0.8).normalize(), 1.3);
    let cases: Vec<(&str, Affine3<f64>, Vec3<f64>, f64)> = vec![
        (
            "tilted toward the solid (1,−0.3,0.5)",
            id,
            Vec3::new(1.0, -0.3, 0.5),
            0.4,
        ),
        (
            "tilted toward the solid (−1,−0.35,0.2)",
            id,
            Vec3::new(-1.0, -0.35, 0.2),
            0.4,
        ),
        (
            "one seam tangent (1,0.5,1)",
            id,
            Vec3::new(1.0, 0.5, 1.0),
            0.4,
        ),
        (
            "one seam tangent (1,0.5,−1)",
            id,
            Vec3::new(1.0, 0.5, -1.0),
            0.4,
        ),
        (
            "a ray 1e-4 off a seam (1,0.5,1.0005)",
            id,
            Vec3::new(1.0, 0.5, 1.0005),
            0.4,
        ),
        (
            "a ray 1e-7 off a seam (1,0.5,1+5e-7)",
            id,
            Vec3::new(1.0, 0.5, 1.0 + 5e-7),
            0.4,
        ),
        (
            "near critical, node side (1,0.548,0.5)",
            id,
            Vec3::new(1.0, 0.548, 0.5),
            0.4,
        ),
        (
            "near critical, node side toward (1,−0.548,0.5)",
            id,
            Vec3::new(1.0, -0.548, 0.5),
            0.4,
        ),
        (
            "past critical, touch (1,0.58,0.5)",
            id,
            Vec3::new(1.0, 0.58, 0.5),
            0.4,
        ),
        (
            "big ball r 1.5 (1,0.3,0.5)",
            id,
            Vec3::new(1.0, 0.3, 0.5),
            1.5,
        ),
        (
            "small ball r 0.05 (1,0.3,0.5)",
            id,
            Vec3::new(1.0, 0.3, 0.5),
            0.05,
        ),
        (
            "moved (another turn), (0.2,0.1,−1)",
            moved,
            Vec3::new(0.2, 0.1, -1.0),
            0.4,
        ),
        (
            "resting on top, touch (0,1,0)",
            id,
            Vec3::new(0.0, 1.0, 0.0),
            0.4,
        ),
    ];
    for (what, pose, n, r) in cases {
        out.push(format!(
            "{what}: n̂·â {:.4} (node below {:.4})",
            form(n),
            0.2f64.sqrt()
        ));
        every_order(
            what,
            (&cone(pose, tol), &ball_on_the_apex(pose, n, r, tol)),
            tol,
            &mut out,
        );
    }
    report("balls", &out);
}

/// Claim 5: the apex on the ball's pole, on its seam meridian, or beside it.
#[test]
fn r2_poses_ball_edges() {
    let tol = Tol::witness();
    let mut out = Vec::new();
    let id = Affine3::identity();
    for (what, n) in [
        (
            "the ball's pole on the apex (0,0,−1)",
            Vec3::new(0.0, 0.0, -1.0),
        ),
        (
            "the ball's +x meridian on the apex (−1,0,0.3)",
            Vec3::new(-1.0, 0.0, 0.3),
        ),
        (
            "the ball's −x meridian on the apex (1,0,0.3)",
            Vec3::new(1.0, 0.0, 0.3),
        ),
        (
            "the ball's +y meridian on the apex (0,−1,0.3)?",
            Vec3::new(0.0, -1.0, 0.3),
        ),
    ] {
        out.push(format!("{what}: n̂·â {:.4}", form(n)));
        every_order(
            what,
            (&cone(id, tol), &ball_on_the_apex(id, n, 0.4, tol)),
            tol,
            &mut out,
        );
    }
    report("ball edges", &out);
}

/// Claim 5: a rod through the apex, tilted, and resting on it.
#[test]
fn r2_poses_rods() {
    let tol = Tol::witness();
    let mut out = Vec::new();
    let id = Affine3::identity();
    let tilt = Affine3::rotation_about_axis(k_apex(), Vec3::new(1.0, 0.3, 0.0).normalize(), 0.6);
    let tilt2 = Affine3::rotation_about_axis(k_apex(), Vec3::new(0.2, 1.0, 0.4).normalize(), 0.9);
    for (what, phi, rho, motion) in [
        ("rod φ 0.2 ρ 0.4 tilted 0.6 about (1,0.3,0)", 0.2, 0.4, tilt),
        (
            "rod φ −0.3 ρ 0.25 tilted 0.9 about (0.2,1,0.4)",
            -0.3,
            0.25,
            tilt2,
        ),
        ("rod φ 0.2 ρ 1.2 (a wide rod)", 0.2, 1.2, id),
        (
            "rod φ π−0.2 ρ 0.4 (wall from the other side)",
            core::f64::consts::PI - 0.2,
            0.4,
            id,
        ),
        ("rod resting on top φ π/2 ρ 0.5 (touch)", FRAC_PI_2, 0.5, id),
    ] {
        let n = motion.transform_vec(Vec3::new(-phi.cos(), -phi.sin(), 0.0));
        out.push(format!("{what}: n̂·â {:.4}", form(n)));
        every_order(
            what,
            (&cone(id, tol), &rod_through_apex(phi, rho, motion, tol)),
            tol,
            &mut out,
        );
    }
    report("rods", &out);
}

/// Claim 5: a torus through the apex.
#[test]
fn r2_poses_torus() {
    let tol = Tol::witness();
    let mut out = Vec::new();
    for (what, beta, phi, turn) in [
        (
            "torus (0.6, 0.25) β 0.3 φ 0.8 turned 0.2 about x",
            0.3,
            0.8,
            Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_x(), 0.2),
        ),
        (
            "torus (0.6, 0.25) inner wall β π−0.4 φ 2.0",
            core::f64::consts::PI - 0.4,
            2.0,
            Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_z(), 0.1),
        ),
    ] {
        let (t, n) = torus_through_apex((0.6, 0.25), (beta, phi), turn, tol);
        out.push(format!("{what}: n̂·â {:.4}", form(n)));
        every_order(what, (&cone(Affine3::identity(), tol), &t), tol, &mut out);
    }
    report("torus", &out);
}

/// Claim 5 and claim 1: cone × cone, either apex on the other's face.
#[test]
fn r2_poses_cones() {
    let tol = Tol::witness();
    let mut out = Vec::new();
    let half = 0.5f64.atan();
    // K's apex on K2's side: K2's apex q, axis d, the ruling r̂ through K's apex.
    for (what, d, side, len) in [
        (
            "K's apex on K2's side, d (0.3,−1,0.6), ruling turned 0.7",
            Vec3::new(0.3, -1.0, 0.6),
            0.7f64,
            1.0,
        ),
        (
            "K's apex on K2's side, d (1,0.2,−0.3), ruling turned 2.1",
            Vec3::new(1.0, 0.2, -0.3),
            2.1,
            0.8,
        ),
    ] {
        let d = d.normalize();
        let p = if d.x.abs() < 0.9 {
            Vec3::unit_x()
        } else {
            Vec3::unit_y()
        };
        let e1 = (p - d * d.dot(p)).normalize();
        let e2 = d.cross(e1);
        let ruling =
            (d * half.cos() + (e1 * side.cos() + e2 * side.sin()) * half.sin()).normalize();
        let q = k_apex() - ruling * len;
        // K2's outward normal at K's apex.
        let w = d - ruling * half.cos();
        let n = -w.normalize();
        out.push(format!(
            "{what}: K's form on K2's plane n̂·â {:.4}; K2 apex ({:.3},{:.3},{:.3})",
            form(n),
            q.x,
            q.y,
            q.z
        ));
        let k2 = cone(cone_pose(q, d), tol);
        every_order(what, (&cone(Affine3::identity(), tol), &k2), tol, &mut out);
    }
    // K2's apex on K's face.
    for (what, az, y, lean) in [
        (
            "K2's apex on K's face at azimuth 0.4, y 1, lean 0.2",
            0.4f64,
            1.0f64,
            0.2f64,
        ),
        (
            "K2's apex on K's face at azimuth 2.5, y 1.4, lean −0.25",
            2.5,
            1.4,
            -0.25,
        ),
    ] {
        let rad = (2.0 - y) / 2.0;
        let p = Point3::new(rad * az.cos(), y, rad * az.sin());
        let n = Vec3::new(az.cos(), 0.5, az.sin()).normalize();
        let t = Vec3::new(-az.sin(), 0.0, az.cos());
        let d = (t + n * lean).normalize();
        out.push(format!(
            "{what}: K2's form on K's plane n̂·d̂ {:.4}",
            n.dot(d)
        ));
        let k2 = cone(cone_pose(p, d), tol);
        every_order(what, (&cone(Affine3::identity(), tol), &k2), tol, &mut out);
    }
    report("cones", &out);
}

/// The PR's row's poses (a copy), for the mutants.
fn the_rows_poses(tol: Tol) -> Vec<(String, AtRestBody<f64>, AtRestBody<f64>)> {
    let moved = Affine3::translation(Vec3::new(0.3, -0.2, 0.5))
        * Affine3::rotation_about_axis(k_apex(), Vec3::new(1.0, 0.4, -0.7).normalize(), 0.9);
    let (one_face, across) = (Vec3::new(1.0, 0.3, 0.5), Vec3::new(0.3, 0.2, 1.0));
    let mut poses = Vec::new();
    for (where_, pose) in [("in place", Affine3::identity()), ("moved", moved)] {
        for (what, n) in [("within one face", one_face), ("across a seam", across)] {
            poses.push((
                format!("the ball {what}, {where_}"),
                cone(pose, tol),
                ball_on_the_apex(pose, n, 0.4, tol),
            ));
        }
    }
    poses.push((
        "the rod".to_owned(),
        cone(Affine3::identity(), tol),
        rod_through_apex(0.2, 0.4, Affine3::identity(), tol),
    ));
    poses
}

fn mutant(m: u8) -> ! {
    let tol = Tol::witness();
    topo::review_9560::MUTANT.store(m, Ordering::SeqCst);
    let mut out = Vec::new();
    let mut off_pin = 0;
    for (what, k, other) in &the_rows_poses(tol) {
        for (name, a, b) in [("the cone first", k, other), ("the other first", other, k)] {
            for op in ["∪", "∩", "∖"] {
                take_notes();
                let r = run(op, a, b, tol);
                let pinned = pcurve_wall(&r);
                let (line, _) = classify(r, tol);
                if !pinned {
                    off_pin += 1;
                }
                out.push(format!("  {what}, {name}, {op}: {line}"));
                if m == 0 {
                    let notes = take_notes();
                    let kinked = notes.iter().filter(|n| n.contains("smooth=false")).count();
                    let smooth = notes.iter().filter(|n| n.contains("smooth=true")).count();
                    out.push(format!(
                        "      zip one-vertex reads: kinked {kinked}, smooth {smooth}"
                    ));
                    for n in notes.iter().filter(|n| n.contains("smooth=false")).take(2) {
                        out.push(format!("      note: {n}"));
                    }
                }
            }
        }
    }
    // The touch poses the gate must still refuse (M6's row).
    let id = Affine3::identity();
    let touches = [
        (
            "rod resting on the apex",
            cone(id, tol),
            rod_through_apex(FRAC_PI_2, 0.5, id, tol),
        ),
        (
            "ball resting on the apex",
            cone(id, tol),
            ball_on_the_apex(id, Vec3::new(0.0, 1.0, 0.0), 0.4, tol),
        ),
    ];
    let mut touch_off = 0;
    for (what, k, other) in &touches {
        for (op, r) in [
            ("k ∪ o", topo::union(k, other, tol)),
            ("k ∩ o", topo::intersect(k, other, tol)),
            ("k ∖ o", topo::subtract(k, other, tol)),
            ("o ∖ k", topo::subtract(other, k, tol)),
        ] {
            let named = matches!(r, Err(topo::BooleanError::CurvedBooleanUnsupported { .. }));
            if !named {
                touch_off += 1;
            }
            let (line, _) = classify(r, tol);
            out.push(format!("  touch: {what}, {op}: {line}"));
        }
    }
    out.insert(
        0,
        format!(
            "mutant {m}: {off_pin} of 30 row runs off the PR's pin (row {}); {touch_off} of 8 touch runs not CurvedBooleanUnsupported",
            if off_pin > 0 { "RED" } else { "green" }
        ),
    );
    report(&format!("mutant {m}"), &out);
}

#[test]
fn r2_mutant_0_baseline() {
    mutant(0);
}
#[test]
fn r2_mutant_1_old_gate() {
    mutant(1);
}
#[test]
fn r2_mutant_2_other_nappe_sense() {
    mutant(2);
}
#[test]
fn r2_mutant_3_no_ray_at_chord_start() {
    mutant(3);
}
#[test]
fn r2_mutant_4_old_zip_cosine() {
    mutant(4);
}
#[test]
fn r2_mutant_5_no_ray_at_chord_end() {
    mutant(5);
}
#[test]
fn r2_mutant_6_no_touch_check() {
    mutant(6);
}
#[test]
fn r2_mutant_7_opposite_rays_arc() {
    mutant(7);
}
#[test]
fn r2_mutant_8_other_lines_arc_same_dir() {
    mutant(8);
}
#[test]
fn r2_mutant_9_other_lines_arc_and_ray() {
    mutant(9);
}

/// Claim 3: smooth one-vertex seams the general poses build, counted, each
/// compared old vs new in the kernel (a smooth change panics there).
#[test]
fn r2_zip_smooth_census() {
    let tol = Tol::witness();
    let mut out = Vec::new();
    let k = cone(Affine3::identity(), tol);
    let ball = finished(
        "ball",
        ball_poled_z(0.4, Vec3::new(0.9, 0.6, 0.0), tol),
        tol,
    );
    let ball2 = finished(
        "ball",
        ball_poled_z(0.5, Vec3::new(0.2, 0.9, 0.1), tol),
        tol,
    );
    let rod = finished(
        "rod",
        crate::common::cavity::rod(Point2::new(0.1, 0.5), 0.2, -1.5, 1.5),
        tol,
    );
    for (what, a, b) in [
        ("cone × off-axis ball", &k, &ball),
        ("cone × ball inside-ish", &k, &ball2),
        ("cone × rod through", &k, &rod),
        ("ball × rod", &ball2, &rod),
    ] {
        for (op, r) in [
            ("∪", topo::union(a, b, tol)),
            ("∩", topo::intersect(a, b, tol)),
            ("∖", topo::subtract(a, b, tol)),
            ("∖ rev", topo::subtract(b, a, tol)),
        ] {
            let (line, _) = classify(r, tol);
            out.push(format!("  {what} {op}: {line}"));
        }
    }
    let notes = take_notes();
    let mut kinds: std::collections::BTreeMap<String, usize> = std::collections::BTreeMap::new();
    for n in notes.iter().filter(|n| n.starts_with("zip")) {
        *kinds.entry(n.clone()).or_default() += 1;
    }
    out.push(format!(
        "  smooth {}, kinked {}; {kinds:?}",
        topo::review_9560::ZIP_SMOOTH.load(Ordering::SeqCst),
        topo::review_9560::ZIP_KINKED.load(Ordering::SeqCst)
    ));
    report("zip census", &out);
}
