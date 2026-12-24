//! R1 review probes for SHELL-6 (PR #2178). Print-first, assert where
//! the answer is already known. Lane-private.
//!
//! Rows kept here: the consumer's-seat end-to-end (both frustums
//! through `topo::shell`, then the per-chart door on the same faces),
//! and an adversarial reachability attack on the per-chart door — a
//! cone whose two rims stand on spheres chosen so that the transported
//! rims land exactly on their carriers, which is the one neighbour a
//! single-chart cone offset does not push its rim off.
//!
//! **Two rows moved into the acceptance suite** at the fix pass, with
//! their fixtures and their authorship: `r1_sum_positive_with_negative_
//! corners` is `shell6_nappe_home::a_face_whose_corners_reach_its_apex_
//! refuses_at_both_doors`'s second operand, and `r1_a_chart_on_both_
//! nappes` is `a_chart_whose_faces_disagree_refuses_at_both_doors` —
//! which is why they are not duplicated here. Both now refuse where
//! they used to reach the window gate: the premise is enforced at the
//! home.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, dead_code)]

use core::f64::consts::PI;
use topo::construction::Construct;

use crate::common::approx::band;
use geom::Surface;
use geom_brep::Nappe;
use geom_core::{Point2, Point3, Tol, Vec2};
use profile::{
    ArcSweep, Profile, ProfileLoop, SketchPlane, bulge_from_center, test_support::bulge_loop,
};
use sweep::test_support::finished;
use sweep::{Revolution, RevolveAxis, revolve};
use topo::{Body, FaceKey, ReplaceFaceError};

const T: f64 = 1.0 / 128.0;
const H: f64 = 8.0 / 64.0;
const R_WIDE: f64 = 4.0 / 64.0;
const R_NARROW: f64 = 2.0 / 64.0;

fn revolved(lp: ProfileLoop<f64>) -> Body<f64> {
    let profile = Profile::new(SketchPlane::xy(), vec![lp])
        .validate(Tol::witness())
        .expect("the meridian validates");
    revolve(
        &profile,
        RevolveAxis {
            origin: Point2::new(0.0, 0.0),
            dir: Vec2::new(0.0, 1.0),
        },
        Revolution::Full,
        Tol::witness(),
    )
    .expect("the meridian revolves")
    .body
    .into_body()
}

fn frustum(r0: f64, r1: f64) -> Body<f64> {
    revolved(bulge_loop(vec![
        (Point2::new(0.0, 0.0), 0.0),
        (Point2::new(r0, 0.0), 0.0),
        (Point2::new(r1, H), 0.0),
        (Point2::new(0.0, H), 0.0),
    ]))
}

fn cone_faces(body: &Body<f64>) -> Vec<FaceKey> {
    body.faces()
        .filter(|(fk, _)| matches!(body.face_surface(*fk), Ok(Surface::Cone { .. })))
        .map(|(k, _)| k)
        .collect()
}

fn cone_of(body: &Body<f64>, face: FaceKey) -> Surface<f64> {
    body.face_surface(face).unwrap().clone()
}

fn corners(body: &Body<f64>, face: FaceKey) -> Vec<Point3<f64>> {
    let mut out = Vec::new();
    for (lk, _, _) in body.face(face).unwrap().loops() {
        let topo::LoopBoundary::Cycle { first } = body.get_loop(lk).unwrap().boundary else {
            continue;
        };
        for he in body.loop_cycle(first).unwrap() {
            let v = body.get_half_edge(he).unwrap().start;
            out.push(*body.get_point(body.get_vertex(v).unwrap().point).unwrap());
        }
    }
    out
}

fn volume(body: &(impl topo::test_support::Finishing<Scalar = f64> + Clone)) -> f64 {
    topo::test_support::pinned_volume(
        "props",
        &topo::test_support::finished("the measured body", body.clone(), Tol::witness()),
        Tol::witness(),
    )
    .volume
}

fn frustum_volume(r0: f64, r1: f64, h: f64) -> f64 {
    PI * h * (r0 * r0 + r0 * r1 + r1 * r1) / 3.0
}

/// The cavity a frustum hollowed by `t` encloses, re-derived: the caps
/// move in by `t`, and at each moved cap station the cavity's radius is
/// the operand's radius there pulled in by `t / cos α` (the horizontal
/// width of a wall of perpendicular thickness `t`).
fn cavity_closed_form(r0: f64, r1: f64, h: f64, t: f64) -> f64 {
    let alpha = ((r0 - r1).abs() / h).atan();
    let at = |y: f64| r0 + (r1 - r0) * y / h;
    let c0 = at(t) - t / alpha.cos();
    let c1 = at(h - t) - t / alpha.cos();
    frustum_volume(c0, c1, h - 2.0 * t)
}

fn name(e: &ReplaceFaceError<f64>) -> String {
    let s = format!("{e:?}");
    s.split(|c: char| !c.is_alphanumeric())
        .next()
        .unwrap()
        .to_string()
}

/// **E2E, the consumer's seat.** Build a frustum below its apex and one
/// above it, hollow each with `topo::shell`, read the cavity against
/// the closed form; then ask the per-chart door for the same faces.
#[test]
fn r1_e2e_hollow_both_frustums_from_the_consumers_seat() {
    for (what, r0, r1, want_nappe) in [
        (
            "narrowing upward (below apex)",
            R_WIDE,
            R_NARROW,
            Nappe::Mirror,
        ),
        (
            "widening upward (above apex)",
            R_NARROW,
            R_WIDE,
            Nappe::Opening,
        ),
    ] {
        let body = frustum(r0, r1);
        let group = cone_faces(&body);
        for &f in &group {
            assert_eq!(
                topo::face_nappe(&body, f, band()).unwrap(),
                want_nappe,
                "{what}"
            );
        }
        let v0 = volume(&body);
        assert!(
            (v0 - frustum_volume(r0, r1, H)).abs() <= 1e-15,
            "{what}: operand volume"
        );
        let hollow = topo::shell(
            &finished("the operand", body.clone(), Tol::witness()),
            T,
            Tol::witness(),
            geom_core::WorkAllowance::ONE,
        )
        .unwrap_or_else(|e| {
            panic!(
                "{what}: shell refused: {e_at}",
                e_at = e.render(geom_brep::recourse::Reading::Build)
            )
        })
        .body;
        assert_eq!(
            topo::validate_geometric(&hollow, Tol::witness()),
            Ok(()),
            "{what}: tier 3"
        );
        let cavity = v0 - volume(&hollow);
        let want = cavity_closed_form(r0, r1, H, T);
        println!(
            "[r1] {what}: operand {v0}, cavity {cavity}, closed form {want}, delta {}",
            cavity - want
        );
        assert!(
            (cavity - want).abs() <= 1e-12,
            "{what}: cavity {cavity} vs {want}"
        );

        // A thick request: what does a user get when the wall would
        // reach its own apex?
        for t in [0.03, 0.04] {
            match topo::shell(
                &finished("the operand", body.clone(), Tol::witness()),
                t,
                Tol::witness(),
                geom_core::WorkAllowance::ONE,
            ) {
                Ok(s) => println!(
                    "[r1] {what} t={t}: shell BUILT, cavity {} (closed form {})",
                    v0 - volume(&s.body),
                    cavity_closed_form(r0, r1, H, t)
                ),
                Err(e) => println!(
                    "[r1] {what} t={t}: shell refused: {e_at}",
                    e_at = e.render(geom_brep::recourse::Reading::Build)
                ),
            }
        }

        // The per-chart door on the same faces, both signs.
        for d in [-T, T] {
            let mut work = body.clone();
            let got = topo::replace_faces_offset(
                &mut work,
                &group,
                d,
                Tol::witness(),
                geom_core::WorkAllowance::ONE,
            );
            match &got {
                Ok(_) => println!(
                    "[r1] {what} per-chart d={d}: BUILT, volume {}",
                    volume(&work)
                ),
                Err(e) => println!(
                    "[r1] {what} per-chart d={d}: {}: {e_at}",
                    name(e),
                    e_at = e.render(geom_brep::recourse::Reading::Build)
                ),
            }
            assert!(
                got.is_ok(),
                "{what} d={d}: the per-chart door builds: {got:?}"
            );
        }
        // The cone wall is one face, the whole chart: the single-face
        // door builds what the per-chart door builds.
        assert_eq!(
            group.len(),
            1,
            "{what}: a full revolve's cone wall is one face"
        );
        let mut single = body.clone();
        topo::replace_face_offset(
            &mut single,
            group[0],
            -T,
            Tol::witness(),
            geom_core::WorkAllowance::ONE,
        )
        .unwrap_or_else(|e| panic!("{what}: the one wall face offsets: {}", name(&e)));
        let mut chart = body.clone();
        topo::replace_faces_offset(
            &mut chart,
            &group,
            -T,
            Tol::witness(),
            geom_core::WorkAllowance::ONE,
        )
        .expect("the per-chart door builds");
        assert_eq!(
            volume(&single).to_bits(),
            volume(&chart).to_bits(),
            "{what}: one face is its whole chart"
        );
    }
}

/// Re-attach a body's cone chart to the same cone with its apex moved
/// to `apex_y` on the axis; every face of the old chart shares the key.
fn reanchor_cone(body: &mut Body<f64>, group: &[FaceKey], apex_y: f64) -> Surface<f64> {
    let Surface::Cone {
        frame: carrier_frame,
        half_angle,
        ..
    } = cone_of(body, group[0])
    else {
        panic!("a cone chart");
    };
    let (axis, u_ref) = (carrier_frame.axis(), carrier_frame.u_ref());
    let surface = Surface::Cone {
        frame: geom::Frame::new(Point3::new(0.0, apex_y, 0.0), axis, u_ref),
        half_angle,
    };
    let key = body
        .set_face_surface(
            group[0],
            topo::construction::FaceSurface::New {
                surface: surface.clone(),
                sense: geom_brep::FaceSense::ALONG,
            },
        )
        .expect("re-anchor");
    for &f in &group[1..] {
        body.set_face_surface(
            f,
            topo::construction::FaceSurface::Shared {
                key,
                sense: geom_brep::FaceSense::ALONG,
            },
        )
        .expect("share");
    }
    surface
}

/// A cone from `(r0, z0)` to `(r1, z1)` whose two rims stand on spheres
/// centred on the axis, each chosen so that the rim's image under the
/// cone's offset action at MINT distance `d_mint` lies on the same
/// sphere — the one unmoved neighbour the per-chart door's re-anchor
/// gate cannot refuse. Returns the body and the cone's apex height.
fn sphere_capped_cone(r0: f64, z0: f64, r1: f64, z1: f64, d_mint: f64) -> (Body<f64>, f64) {
    let tan_a = (r1 - r0) / (z1 - z0);
    let apex_y = z0 - r0 / tan_a;
    let alpha = tan_a.abs().atan();
    let (sin_a, cos_a) = alpha.sin_cos();
    let image = |r: f64, z: f64| {
        let v = (z - apex_y) / cos_a;
        let v2 = v + d_mint * cos_a / sin_a;
        let apex2 = apex_y - d_mint / sin_a;
        (v2.abs() * sin_a, apex2 + v2 * cos_a, r)
    };
    let center = |r: f64, z: f64| {
        let (r2, z2, _) = image(r, z);
        (r2 * r2 + z2 * z2 - r * r - z * z) / (2.0 * (z2 - z))
    };
    let (c0, c1) = (center(r0, z0), center(r1, z1));
    let big0 = (r0 * r0 + (z0 - c0).powi(2)).sqrt();
    let big1 = (r1 * r1 + (z1 - c1).powi(2)).sqrt();
    let bottom = Point2::new(0.0, c0 - big0);
    let top = Point2::new(0.0, c1 + big1);
    println!(
        "[r1] sphere-capped cone: apex_y {apex_y}, images {:?} {:?}, spheres c0={c0} R0={big0} c1={c1} R1={big1}",
        image(r0, z0),
        image(r1, z1)
    );
    let body = revolved(bulge_loop(vec![
        (
            bottom,
            bulge_from_center(
                bottom,
                Point2::new(r0, z0),
                Point2::new(0.0, c0),
                ArcSweep::Ccw,
            ),
        ),
        (Point2::new(r0, z0), 0.0),
        (
            Point2::new(r1, z1),
            bulge_from_center(
                Point2::new(r1, z1),
                top,
                Point2::new(0.0, c1),
                ArcSweep::Ccw,
            ),
        ),
        (top, 0.0),
    ]));
    (body, apex_y)
}

/// **The volume of [`sphere_capped_cone`]'s body with its cone offset by
/// `d`** (in the fixture's own convention, the `d_mint` it takes), its
/// spheres unmoved: the closed form the row holds the door to. The
/// offset moves the cone's apex along the axis by `−d / sin α`, and the
/// offset generator meets each sphere where the nearer root of the
/// quadratic in height lies; the solid is the bottom sphere's cap below
/// that height, the frustum between the two, and the top sphere's cap
/// above, each `π∫r² dz` in closed form. Independent of the kernel's
/// quadrature.
fn offset_volume(r0: f64, z0: f64, r1: f64, z1: f64, d_mint: f64, d: f64) -> f64 {
    let tan_a = (r1 - r0) / (z1 - z0);
    let apex_y = z0 - r0 / tan_a;
    let sin_a = tan_a.abs().atan().sin();
    // The fixture's spheres, as it builds them.
    let cos_a = tan_a.abs().atan().cos();
    let image = |z: f64| {
        let v = (z - apex_y) / cos_a;
        let v2 = v + d_mint * cos_a / sin_a;
        let apex2 = apex_y - d_mint / sin_a;
        (v2.abs() * sin_a, apex2 + v2 * cos_a)
    };
    let center = |r: f64, z: f64| {
        let (r2, z2) = image(z);
        (r2 * r2 + z2 * z2 - r * r - z * z) / (2.0 * (z2 - z))
    };
    let (c0, c1) = (center(r0, z0), center(r1, z1));
    let big0 = (r0 * r0 + (z0 - c0).powi(2)).sqrt();
    let big1 = (r1 * r1 + (z1 - c1).powi(2)).sqrt();
    // The offset generator: r = (z − apex)·tan α about the moved apex.
    let apex = apex_y - d / sin_a;
    let meet = |c: f64, big: f64, near: f64| {
        // ((z − apex)·t)² + (z − c)² = R²
        let t2 = tan_a * tan_a;
        let (qa, qb, qc) = (
            t2 + 1.0,
            -2.0 * (t2 * apex + c),
            t2 * apex * apex + c * c - big * big,
        );
        let disc = (qb * qb - 4.0 * qa * qc).sqrt();
        let roots = [(-qb - disc) / (2.0 * qa), (-qb + disc) / (2.0 * qa)];
        if (roots[0] - near).abs() < (roots[1] - near).abs() {
            roots[0]
        } else {
            roots[1]
        }
    };
    let (za, zb) = (meet(c0, big0, z0), meet(c1, big1, z1));
    let radius = |z: f64| ((z - apex) * tan_a).abs();
    let cap = |c: f64, big: f64, a: f64, b: f64| {
        core::f64::consts::PI * (big * big * (b - a) - ((b - c).powi(3) - (a - c).powi(3)) / 3.0)
    };
    let (ra, rb) = (radius(za), radius(zb));
    cap(c0, big0, c0 - big0, za)
        + core::f64::consts::PI * (zb - za) * (ra * ra + ra * rb + rb * rb) / 3.0
        + cap(c1, big1, zb, c1 + big1)
}

/// **Is the per-chart cone offset reachable?** On both nappes: a cone
/// between two spheres that hold its transported rims at exactly one
/// inward `d`. If the door BUILDS, the minted cone must be the home's
/// turn of the request and the body must shrink. The opposite sign, for
/// which the spheres were not chosen, builds too on the one-band
/// operand (no meridian the door cannot redraw): the body grows. Either
/// build leaves its rows for the finish to complete, and tier 3 reads
/// the finished body.
#[test]
fn r1_per_chart_cone_offset_reachability_attack() {
    for (what, r0, r1, want_nappe) in [
        (
            "widening upward (above apex)",
            R_NARROW,
            R_WIDE,
            Nappe::Opening,
        ),
        (
            "narrowing upward (below apex)",
            R_WIDE,
            R_NARROW,
            Nappe::Mirror,
        ),
    ] {
        let d_door = -T; // inward at the face
        let d_mint = want_nappe.turn(d_door);
        let (body, _apex_y) = sphere_capped_cone(r0, 0.0, r1, H, d_mint);
        assert_eq!(
            topo::validate_geometric(&body, Tol::witness()),
            Ok(()),
            "{what}: the operand validates"
        );
        let group = cone_faces(&body);
        assert!(!group.is_empty());
        for &f in &group {
            assert_eq!(
                topo::face_nappe(&body, f, band()).unwrap(),
                want_nappe,
                "{what}"
            );
        }
        let old = cone_of(&body, group[0]);
        let v0 = volume(&body);
        let kinds: Vec<String> = body
            .faces()
            .map(|(fk, _)| {
                format!("{:?}", body.face_surface(fk))
                    .split(|c: char| !c.is_alphanumeric())
                    .nth(1)
                    .unwrap_or("?")
                    .to_string()
            })
            .collect();
        println!("[r1] {what}: faces {kinds:?}");
        for (d, chosen) in [(d_door, true), (-d_door, false)] {
            let mut work = body.clone();
            let got = topo::replace_faces_offset(
                &mut work,
                &group,
                d,
                Tol::witness(),
                geom_core::WorkAllowance::ONE,
            );
            match &got {
                Ok(_) => {
                    let v1 = volume(&work);
                    let tier3 = match topo::finish(topo::Built::of(work.clone()), Tol::witness()) {
                        Ok(done) => topo::validate_geometric(&done, Tol::witness()),
                        Err(e) => panic!("{what} d={d}: the built body finishes: {e:?}"),
                    };
                    let minted = cone_of(&work, cone_faces(&work)[0]);
                    let want = geom_brep::offset_surface(&old, want_nappe.turn(d), band()).unwrap();
                    println!(
                        "[r1] {what} d={d} chosen={chosen}: BUILT volume {v0} -> {v1}, tier3 {tier3:?}"
                    );
                    println!("[r1]   minted {minted:?}\n[r1]   want   {want:?}");
                    if chosen {
                        assert_eq!(
                            format!("{minted:?}"),
                            format!("{want:?}"),
                            "{what}: the door's mint is the home's turn"
                        );
                        assert!(
                            v1 < v0,
                            "{what}: an inward per-chart offset must shrink the body"
                        );
                    } else {
                        assert!(
                            v1 > v0,
                            "{what}: the control's outward offset must grow the body"
                        );
                    }
                    let sign = if chosen { 1.0 } else { -1.0 };
                    let want_v = offset_volume(r0, 0.0, r1, H, d_mint, sign * d_mint);
                    println!("[r1]   closed form {want_v}");
                    assert!(
                        (v1 - want_v).abs() <= 1e-12 * want_v,
                        "{what} d={d}: volume {v1} against the closed form {want_v}"
                    );
                    assert_eq!(tier3, Ok(()), "{what}: tier 3");
                }
                Err(e) => panic!(
                    "{what} d={d} chosen={chosen}: the offset builds, got {}: {e_at}",
                    name(e),
                    e_at = e.render(geom_brep::recourse::Reading::Build)
                ),
            }
        }
    }
}
