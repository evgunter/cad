//! **A cone less a small ball beside its apex builds, and its cone face
//! answers membership.** The cone of base radius `1.2` at `y = 0` and
//! half-angle 30° about `y`, and a ball of radius `0.05` centred on the
//! cone's side `0.05 + d` down a meridian turned `0.7` off the seam, so
//! the section passes about `d` from the apex. The section is fitted (a
//! cone × sphere pair off the axis), so the cone face left by the cut has
//! a spline edge, and the shell probe of `cone ∖ ball` reads its region.
//!
//! **The oracle reads no kernel code**: each operand's membership is its
//! closed form, and `|cone ∩ ball|` is the ball's vertical chords clipped
//! by the cone's side, by a midpoint rule over the ball's shadow.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{FRAC_PI_6, PI, TAU};
use geom_core::{Band, Point2, Point3, Tol, Vec3};
use profile::{ProfileLoop, RawLoop};
use sweep::test_support::{ball_poled_y, finished};
use sweep::{Revolution, revolve};
use topo::{AtRestBody, BooleanError, PointInSolidError, SolidContainment};

use crate::revolve_common::{axis_y, validated};

/// The cone's base radius and the ball's radius.
const BASE: f64 = 1.2;
const R: f64 = 0.05;

/// The cone's height.
fn height() -> f64 {
    BASE / FRAC_PI_6.tan()
}

/// The unit direction down the cone's side at azimuth `az`, measured as a
/// revolve sweeps it, from `+x` toward `−z`.
fn down(az: f64) -> Vec3<f64> {
    let (s, c) = FRAC_PI_6.sin_cos();
    Vec3::new(s * az.cos(), -c, -s * az.sin())
}

fn apex() -> Point3<f64> {
    Point3::new(0.0, height(), 0.0)
}

/// The ball's centre at `d`.
fn centre(d: f64) -> Point3<f64> {
    apex() + down(0.7) * (R + d)
}

/// How deep `p` lies in the solid cone, negative outside.
fn cone_depth(p: Point3<f64>) -> f64 {
    let rho = p.x.hypot(p.z);
    ((height() - p.y) * FRAC_PI_6.sin() - rho * FRAC_PI_6.cos()).min(p.y)
}

/// How deep `p` lies in `cone ∖ ball`, negative outside.
fn depth(d: f64, p: Point3<f64>) -> f64 {
    cone_depth(p).min((p - centre(d)).norm() - R)
}

/// `|cone ∩ ball|`: over the ball's shadow on `y = 0`, the part of each
/// vertical chord under the cone's side. The ball clears the base.
fn overlap(d: f64, n: u32) -> f64 {
    let c = centre(d);
    let mut sum = 0.0;
    for i in 0..n {
        let s = R * (f64::from(i) + 0.5) / f64::from(n);
        let half = (R * R - s * s).sqrt();
        for j in 0..2 * n {
            let a = TAU * (f64::from(j) + 0.5) / f64::from(2 * n);
            let rho = (c.x + s * a.cos()).hypot(c.z + s * a.sin());
            let side = height() - rho / FRAC_PI_6.tan();
            sum += (side - (c.y - half)).clamp(0.0, 2.0 * half) * s;
        }
    }
    sum * R / f64::from(n) * TAU / f64::from(2 * n)
}

fn cut(d: f64, tol: Tol) -> Result<AtRestBody<f64>, BooleanError> {
    let tri = ProfileLoop::polygon([
        Point2::new(0.0, 0.0),
        Point2::new(BASE, 0.0),
        Point2::new(0.0, height()),
    ]);
    let cone = revolve(&validated(vec![tri]), axis_y(), Revolution::Full, tol)
        .unwrap()
        .body;
    let ball = finished(
        "the ball",
        ball_poled_y(R, centre(d) - Point3::origin(), tol),
        tol,
    );
    let got = topo::subtract(&cone, &ball, tol)?;
    Ok(got.body().expect("a body").body.clone())
}

/// The points read at `d`: on the cone's side from a tenth of `d` from
/// the apex to well past the ball, round it from the ball's own meridian,
/// each at `offs` off it along its normal; and each carried through the
/// apex onto the mirror nappe.
fn points(d: f64, offs: &[f64]) -> Vec<Point3<f64>> {
    let mut out = Vec::new();
    for i in 0..3 {
        let az = 0.7 + TAU * f64::from(i) / 3.0 + 0.031;
        let along = down(az);
        let (s, c) = FRAC_PI_6.sin_cos();
        let normal = Vec3::new(c * az.cos(), s, -c * az.sin());
        for v in [0.1 * d, 0.6 * d, 1.7 * d, 0.02, 2.0 * R + 3.0 * d, 0.4] {
            for off in offs {
                for side in [1.0, -1.0] {
                    out.push(apex() + along * (side * v) + normal * *off);
                }
            }
        }
    }
    out
}

/// How far from the apex a ray leaves a point whose crossings of the cone
/// can all stay in band: `√(K·ε·slant)`, the law `bool2_cone_doors`
/// measures as the apex escalation shell, doubled for the cut cone's own
/// ray aims.
fn apex_shell(band: Band) -> f64 {
    2.0 * (band.escalate() * BASE / FRAC_PI_6.sin()).sqrt()
}

/// Whether `e` is a ray refusal the apex shell explains: the cone's own
/// depth row in band, or no ray left.
fn at_the_apex(e: &PointInSolidError) -> bool {
    match e {
        PointInSolidError::Escalated { diag, .. } => {
            diag.predicate == Some(geom_brep::EdgeFacePose::ConeDepth.erased())
        }
        PointInSolidError::RayExhausted => true,
        _ => false,
    }
}

/// **What the cut must do at `d`.**
enum Want {
    /// Build, hold the closed form and answer membership.
    Builds,
    /// Refuse as the predicate reads.
    Refuses(fn(&BooleanError) -> bool),
}

/// **`cone ∖ ball` at `d`**: a build holds its closed-form volume and
/// passes tier 3, and `point_in_solid` answers every point of
/// [`points`] as the operands' forms do. A point in the band of the
/// body's boundary never reads the wrong side; one in the band of the
/// cone's side where the ball took it away, or past the apex on the
/// mirror nappe, may escalate on the carrier's own row, which the door
/// reads before the face (`topo::SolidPointRead::OnPlane`,
/// `work/hone/point-in-solid-curved-arms-read-the-band-before-the-face.md`);
/// one within [`apex_shell`] of the apex may refuse as the uncut cone
/// does there; and every other point answers.
fn cut_answers(d: f64, want: &Want) {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let body = match (cut(d, tol), want) {
        (Ok(body), Want::Builds) => body,
        (Err(e), Want::Refuses(as_pinned)) => {
            assert!(as_pinned(&e), "d {d:e}: another refusal: {e:?}");
            return;
        }
        (got, _) => panic!(
            "d {d:e}: not the outcome wanted: {:?}",
            got.map(|_| "a body")
        ),
    };
    let volume = PI * BASE * BASE * height() / 3.0 - overlap(d, 300);
    let got = topo::test_support::pinned_volume("the cut cone", &body, tol).volume;
    assert!(
        (got - volume).abs() <= 1e-8,
        "d {d:e}: volume {got} against {volume}"
    );
    topo::validate_geometric(&body, tol).unwrap_or_else(|e| panic!("d {d:e}: tier 3: {e:?}"));
    let (z, x) = (band.zero(), band.escalate());
    let offs = [
        0.0,
        0.3 * z,
        -0.3 * z,
        4.0 * z,
        -4.0 * z,
        3.0 * x,
        -3.0 * x,
        1e-3,
        -1e-3,
    ];
    let (mut inside, mut outside) = (0, 0);
    for p in points(d, &offs) {
        let truth = depth(d, p);
        match topo::point_in_solid(&body, p, band, tol) {
            Ok(SolidContainment::In) if truth > 0.0 => inside += 1,
            Ok(SolidContainment::Out) if truth < 0.0 => outside += 1,
            Ok(SolidContainment::OnBoundary) if truth.abs() <= x => {}
            Err(PointInSolidError::Escalated { diag, .. })
                if truth.abs() <= 2.0 * x
                    || diag.predicate == Some(topo::SolidPointRead::OnPlane.erased()) => {}
            Err(e) if (p - apex()).norm() <= apex_shell(band) && at_the_apex(&e) => {}
            got => panic!("d {d:e} at {p:?}, depth {truth:e}: {got:?}"),
        }
    }
    assert!(
        inside >= 12 && outside >= 36,
        "d {d:e}: {inside} points answered in, {outside} out"
    );
}

/// `1e-6` to `widest`, `1e-9` to `middle`, the least ε to a build: the pin
/// this run's band reads.
fn at_the_row(
    widest: fn(&BooleanError) -> bool,
    middle: Option<fn(&BooleanError) -> bool>,
) -> Want {
    match (Tol::witness().eps(), middle) {
        (eps, _) if eps >= 1e-6 => Want::Refuses(widest),
        (eps, Some(middle)) if eps >= 1e-9 => Want::Refuses(middle),
        _ => Want::Builds,
    }
}

/// Whether `e` is the shell probe refused by the cone's apex shell.
fn probe_at_the_apex(e: &BooleanError) -> bool {
    matches!(e, BooleanError::Pieces(topo::PieceSortError::Probe { source, .. }) if at_the_apex(source))
}

/// `d = 3·10⁻³`; at ε `1e-6` the join escalates a minted edge's tube.
#[test]
fn a_cone_less_a_ball_three_millimetres_from_its_apex() {
    cut_answers(
        3e-3,
        &at_the_row(|e| matches!(e, BooleanError::Join(_)), None),
    );
}

/// `d = 10⁻³`; at ε `1e-6` the severed tip lies in the apex shell.
#[test]
fn a_cone_less_a_ball_a_millimetre_from_its_apex() {
    cut_answers(1e-3, &at_the_row(probe_at_the_apex, None));
}

/// `d = 10⁻⁴`; at ε `1e-6` the pair's section is not built.
#[test]
fn a_cone_less_a_ball_a_tenth_of_a_millimetre_from_its_apex() {
    cut_answers(
        1e-4,
        &at_the_row(
            |e| matches!(e, BooleanError::GermSectionUnbuilt { .. }),
            None,
        ),
    );
}

/// `d = 10⁻⁵`; at ε `1e-6` a vertex of the section lies in the band of
/// the cone's axis, and at `1e-9` the severed tip lies in the apex shell,
/// so no ray from it is read against the other piece.
#[test]
fn a_cone_less_a_ball_ten_microns_from_its_apex() {
    cut_answers(
        1e-5,
        &at_the_row(
            |e| matches!(e, BooleanError::VertexNearConeAxis { .. }),
            Some(probe_at_the_apex),
        ),
    );
}
