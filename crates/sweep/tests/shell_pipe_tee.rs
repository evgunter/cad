//! **Two crossing walls shell, the edge between them following the moved
//! walls' section**: a rod united with a curved body, then shelled with
//! `topo::shell` and `topo::shell_open`.
//!
//! A tee's volume is a closed form or an integral over the thin rod's
//! disc ([`tee_volume`]); its cavity is the same tee with every radius
//! and every free end inset by the thickness, so the wall's volume is a
//! difference of two such numbers and reads nothing off the kernel. A
//! rod on a cone or a ball has no such number here, and its cavity is
//! held to the union of the two inset operands, which the boolean builds
//! and the offset lane has no part in.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{FRAC_PI_2, PI};

use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
use sweep::test_support::{ball_poled_z, finished, prism_at, revolved_about_y};
use topo::{AtRestBody, Body, BooleanResult, FaceKey};

/// `body` turned `by` about `axis` through the origin, then moved.
fn placed(body: &Body<f64>, axis: Vec3<f64>, by: f64, shift: Vec3<f64>) -> AtRestBody<f64> {
    let tol = Tol::witness();
    let m = Affine3::translation(shift) * Affine3::rotation_about_axis(Point3::origin(), axis, by);
    let m = geom_core::test_support::rigid(&m, tol);
    finished(
        "a placed operand",
        topo::transform_rigid(body, &m).unwrap(),
        tol,
    )
}

/// A rod of radius `r` about `x` over `[x0, x1]`, its two seams spun
/// `spin` about it, its axis moved by `shift`.
fn rod_x(r: f64, (x0, x1): (f64, f64), spin: f64, shift: Vec3<f64>) -> AtRestBody<f64> {
    let still = Vec3::new(0.0, 0.0, 0.0);
    let spun = placed(&rod_z(r, (x0, x1)), Vec3::unit_z(), spin, still);
    placed(&spun, Vec3::unit_y(), FRAC_PI_2, shift)
}

/// A rod of radius `r` about `z` over `[z0, z1]`.
fn rod_z(r: f64, (z0, z1): (f64, f64)) -> Body<f64> {
    let half = vec![(Point2::new(-r, 0.0), 1.0), (Point2::new(r, 0.0), 1.0)];
    prism_at(half, z0, z1 - z0, Tol::witness())
}

fn united(a: &AtRestBody<f64>, b: &AtRestBody<f64>) -> AtRestBody<f64> {
    match topo::union(a, b, Tol::witness()) {
        Ok(BooleanResult::Body(u)) => u.body,
        other => panic!("the union builds: {other:?}"),
    }
}

fn volume(body: &Body<f64>) -> f64 {
    let tol = Tol::witness();
    topo::mass_properties(body, tol, topo::test_support::pinned_resolution(tol))
        .unwrap()
        .volume
}

/// `body` shelled by `t` with `open` left open: valid at rest, and of
/// volume `want` within a relative `rel`.
fn shells(label: &str, body: &AtRestBody<f64>, t: f64, open: &[FaceKey], want: f64, rel: f64) {
    let tol = Tol::witness();
    let out = topo::shell_open(body, t, open, tol)
        .unwrap_or_else(|e| panic!("{label}: it shells, got {e:?}"))
        .body;
    assert_eq!(topo::validate_geometric(&out, tol), Ok(()), "{label}");
    let got = volume(&out);
    assert!(
        (got - want).abs() <= rel * want,
        "{label}: volume {got}, want {want}"
    );
}

/// The plane faces of `body`: a tee's pipe ends.
fn flat_ends(body: &Body<f64>) -> Vec<FaceKey> {
    body.faces()
        .filter(|(k, _)| matches!(body.face_surface(*k), Ok(geom::Surface::Plane { .. })))
        .map(|(k, _)| k)
        .collect()
}

/// **A tee's volume**: the rod `big` about `z` over `|z| ≤ half`, and
/// `arms` rods `thin` about `x`, their axes at `y = off`, from inside it
/// out to `|x| = reach`. An arm adds the prism between the big wall and
/// its end over the thin disc, `∫ 2h(y)·(reach − √(big² − y²)) dy` with
/// `y = off + thin·cos θ` and `h = thin·sin θ`: the midpoint sum, whose
/// integrand is smooth and periodic in `θ` for `off + thin < big`, so it
/// converges faster than any power of its count.
fn tee_volume(big: f64, half: f64, thin: f64, off: f64, reach: f64, arms: f64) -> f64 {
    let n = 4000;
    let step = PI / f64::from(n);
    let arm: f64 = (0..n)
        .map(|i| {
            let (sin, cos) = ((f64::from(i) + 0.5) * step).sin_cos();
            let y = off + thin * cos;
            2.0 * (thin * sin).powi(2) * (reach - (big * big - y * y).sqrt()) * step
        })
        .sum();
    PI * big * big * 2.0 * half + arms * arm
}

/// A tee in metres: the rod of radius 10 mm about `z`, 60 mm long, and
/// one of radius `thin` about `x` out to 30 mm.
struct Tee {
    label: &'static str,
    thin: f64,
    /// The thin axis' height off the big one.
    off: f64,
    /// The turn of the thin rod's seams about its axis.
    spin: f64,
    /// Whether the thin rod runs through the big one, out the other side.
    through: bool,
}

/// Shells `tee` by 1 mm, closed and with every pipe end open, against
/// [`tee_volume`].
fn tee_shells(tee: &Tee) {
    let (big, reach, t) = (0.010, 0.030, 0.001);
    let from = if tee.through { -reach } else { 0.0 };
    let arms = if tee.through { 2.0 } else { 1.0 };
    let tol = Tol::witness();
    let run = finished("the run", rod_z(big, (-reach, reach)), tol);
    let branch = rod_x(
        tee.thin,
        (from, reach),
        tee.spin,
        Vec3::new(0.0, tee.off, 0.0),
    );
    let body = united(&run, &branch);
    let ends = flat_ends(&body);
    assert_eq!(ends.len(), if tee.through { 4 } else { 3 }, "{}", tee.label);
    let of = |inset: f64, ends: f64| {
        tee_volume(
            big - inset,
            reach - ends,
            tee.thin - inset,
            tee.off,
            reach - ends,
            arms,
        )
    };
    // The tee's section is a fit, within ε of its walls: the volume it
    // bounds is off by at most ε over the walls' area, 6e-3 m².
    let whole = of(0.0, 0.0);
    let rel = |want: f64| 1e-9 + 6e-3 * tol.eps() / want;
    for (how, open, want) in [
        ("closed", &[][..], whole - of(t, t)),
        ("open", &ends[..], whole - of(t, 0.0)),
    ] {
        let label = format!("{}, {how}", tee.label);
        shells(&label, &body, t, open, want, rel(want));
    }
}

/// **A pipe tee shells**, closed and with its pipe ends open. The branch's
/// loop on the run is a marched one, cut by both rods' seams.
#[test]
fn a_pipe_tee_shells_closed_and_open() {
    tee_shells(&Tee {
        label: "a tee",
        thin: 0.006,
        off: 0.0,
        spin: 0.0,
        through: false,
    });
}

/// **A cross shells, each loop following its own**: a branch through the
/// run, its axis off the run's and its seams turned off the run's, has
/// two loops on the run's wall, and each edge must take the loop on its
/// own side.
#[test]
fn a_cross_with_offset_axes_shells_closed_and_open() {
    tee_shells(&Tee {
        label: "a cross off its axis",
        thin: 0.006,
        off: 0.002,
        spin: 0.4,
        through: true,
    });
}

/// **A tee whose branch is nearly the run's radius shells**: the two
/// loops the moved walls meet in pass each other 2.7 mm apart across the
/// run at their closest, where the edge runs between the two.
#[test]
fn a_near_pinched_tee_shells_closed_and_open() {
    tee_shells(&Tee {
        label: "a near-pinched tee",
        thin: 0.0099,
        off: 0.0,
        spin: 0.4,
        through: false,
    });
}

/// **A mitre of two equal pipes shells**: the walls meet in two ellipses
/// crossing at the two points where the walls are tangent, which are
/// vertices of the tee and of its cavity. Its volume is the two rods'
/// less the half of Steinmetz's solid they share, `8R³/3`.
#[test]
fn an_equal_tee_shells_closed_and_open() {
    let (big, half, t) = (1.0, 3.0, 0.1);
    let run = finished("the run", rod_z(big, (-half, half)), Tol::witness());
    let branch = rod_x(big, (0.0, half), 0.0, Vec3::new(0.0, 0.0, 0.0));
    let body = united(&run, &branch);
    let of = |r: f64, l: f64| PI * r * r * 3.0 * l - 8.0 * r.powi(3) / 3.0;
    let ends = flat_ends(&body);
    assert_eq!(ends.len(), 3);
    let (closed, open) = (
        of(big, half) - of(big - t, half - t),
        of(big, half) - of(big - t, half),
    );
    shells("an equal tee, closed", &body, t, &[], closed, 1e-7);
    shells("an equal tee, open", &body, t, &ends, open, 1e-7);
}

/// A frustum about `y` over `|y| ≤ 2`, its radius `1 − y/10`, with every
/// face inset by `t`.
fn frustum(t: f64) -> AtRestBody<f64> {
    let r = |y: f64| 1.0 - 0.1 * y - t * 1.01_f64.sqrt();
    let (a, b) = (t - 2.0, 2.0 - t);
    let turn = [(0.0, a), (r(a), a), (r(b), b), (0.0, b)];
    let turn = turn.map(|(x, y)| (Point2::new(x, y), 0.0)).to_vec();
    let tol = Tol::witness();
    let body = revolved_about_y(turn, sweep::Revolution::Full, tol);
    finished("the frustum", body, tol)
}

/// **A rod on a cone and a rod on a ball shell**: the lane reads what the
/// section value carries, and asks no kind.
#[test]
fn a_rod_on_a_cone_and_on_a_ball_shells() {
    let t = 0.1;
    let tol = Tol::witness();
    let ball = |t: f64| {
        let ball = ball_poled_z(1.0 - t, Vec3::new(0.0, 0.0, 0.0), tol);
        finished("the ball", ball, tol)
    };
    let rod = |t: f64, y: f64| rod_x(0.4 - t, (0.0, 2.5 - t), 0.3, Vec3::new(0.0, y, 0.0));
    for (label, of) in [
        ("a cone", &frustum as &dyn Fn(f64) -> AtRestBody<f64>),
        ("a ball", &ball),
    ] {
        let joined = |t: f64| united(&of(t), &rod(t, 0.2));
        let body = joined(0.0);
        let want = volume(&body) - volume(&joined(t));
        shells(label, &body, t, &[], want, 1e-7);
    }
}
