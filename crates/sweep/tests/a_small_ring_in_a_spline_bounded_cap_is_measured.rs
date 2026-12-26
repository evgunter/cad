//! **A Boolean that leaves a small ring in a sphere face is measured**, where
//! round 0 of the quadrature leaves the way that ring winds undecided and where
//! it leaves open how many whole spheres the ring's area is read with. A face
//! is first read at the round that decides both
//! (`geom_brep::props::quad::RoundWindow::first_enclosure`).
//!
//! Two bodies, each with rings of several sizes at several places:
//!
//! - **a core**: what a cylinder off the ball's centre keeps of the unit ball,
//!   whose sphere face one spline bounds, against small balls in that face;
//! - **a drilled ball**: the unit ball less a blind bore off its centre, whose
//!   rim is a spline, less the small cap past a plane elsewhere.
//!
//! Each result is sound and holds its volume. The volumes are closed forms, but
//! the core's and the bore's, which are their slices, two discs' common area
//! each.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{FRAC_PI_2, PI};

use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
use sweep::test_support::{ball_poled_y, finished, revolved_about_y};
use topo::AtRestBody;

use crate::common::differential::{every_op_both_orders, finest_pad, judged_within};
use crate::common::oracles::{ball_volume, cap_volume, lens_volume, simpson};

/// The core's radius, how far its axis passes from the ball's centre, and
/// where along `−x` it starts.
const RADIUS: f64 = 0.5;
const OFF: (f64, f64) = (0.1, 0.05);
const START: f64 = 0.3;

fn tol() -> Tol {
    Tol::witness()
}

/// The area two discs of radii `a` and `b` share, their centres `d` apart.
fn discs(a: f64, b: f64, d: f64) -> f64 {
    if a <= 0.0 || b <= 0.0 || d >= a + b {
        return 0.0;
    }
    if d <= (a - b).abs() {
        return PI * a.min(b).powi(2);
    }
    let x = (d * d + a * a - b * b) / (2.0 * d);
    let segment = |r: f64, h: f64| {
        r * r * (h / r).clamp(-1.0, 1.0).acos() - h * (r * r - h * h).max(0.0).sqrt()
    };
    segment(a, x) + segment(b, d - x)
}

/// The volume that the unit ball shares with the cylinder of radius `r` from
/// `start` out along `−x`, its axis `off` from the ball's centre: its slices. A
/// slice is smooth but where a disc comes to hold the other, or first meets it,
/// so the panels end there.
fn in_the_ball(r: f64, start: f64, off: f64) -> f64 {
    let slice = |s: f64| discs((1.0 - s * s).max(0.0).sqrt(), r, off);
    let at_disc = |r: f64| (1.0 - r * r).sqrt();
    let ends = [start, at_disc(r + off), at_disc((r - off).abs()), 1.0];
    ends.windows(2)
        .map(|w| {
            let at = |i: i32| w[0] + (w[1] - w[0]) * f64::from(i) / 8.0;
            (0..8)
                .map(|i| simpson(&slice, at(i), at(i + 1)))
                .sum::<f64>()
        })
        .sum()
}

fn core_volume() -> f64 {
    in_the_ball(RADIUS, START, OFF.0.hypot(OFF.1))
}

/// `y`-up revolve turned so that its axis points along `−x` and its seam along
/// `+z`, then moved by `at`.
fn along_minus_x(body: &topo::Body<f64>, at: Vec3<f64>) -> topo::Body<f64> {
    let about = |axis, angle| Affine3::rotation_about_axis(Point3::origin(), axis, angle);
    let turn = about(Vec3::unit_z(), FRAC_PI_2) * about(Vec3::unit_y(), -FRAC_PI_2);
    let turned = topo::transform_rigid(body, &geom_core::test_support::rigid(&turn, tol()));
    let shift = geom_core::RigidMotion::translation(at).unwrap();
    topo::transform_rigid(&turned.unwrap(), &shift).unwrap()
}

/// A cylinder of radius `r` between two heights.
fn rod(r: f64, (lo, hi): (f64, f64)) -> topo::Body<f64> {
    let p = |x, y| (Point2::new(x, y), 0.0);
    revolved_about_y(
        vec![p(0.0, lo), p(r, lo), p(r, hi), p(0.0, hi)],
        sweep::Revolution::Full,
        tol(),
    )
}

fn ball() -> AtRestBody<f64> {
    finished("the ball", ball_poled_y(1.0, Vec3::zero(), tol()), tol())
}

fn core() -> AtRestBody<f64> {
    let rod = along_minus_x(&rod(RADIUS, (START, 2.0)), Vec3::new(0.0, OFF.0, OFF.1));
    let core = topo::intersect(&ball(), &finished("the rod", rod, tol()), tol()).unwrap();
    core.body().unwrap().body.clone()
}

/// The ball of radius `r` about the `place`th of twelve places on the unit
/// sphere, inside the core's cap.
fn bead(r: f64, place: usize) -> AtRestBody<f64> {
    #[allow(clippy::cast_precision_loss)]
    let turn = core::f64::consts::TAU * place as f64 / 12.0 + 0.1;
    let out = [0.1, 0.2, 0.27][place % 3];
    let middle = Vec3::new(-1.0, OFF.0 + out * turn.cos(), OFF.1 + out * turn.sin()).normalize();
    finished("the small ball", ball_poled_y(r, middle, tol()), tol())
}

/// **Sound, and within the pad that its ε pays for.** At the least ε a cut
/// sphere face stops at the quadrature's work limit short of the finest pad,
/// up to 3.5e-7 wide where it was read
/// (`work/quad/chorded-walls-reach-the-work-wall-short-of-the-pinned-resolution-at-1e-12.md`),
/// so a wider one is admitted there.
fn sound(label: &str, built: Result<topo::BooleanResult<f64>, topo::BooleanError>, want: f64) {
    let pad = finest_pad(tol(), 14.0);
    let pad = if tol().eps() < 1e-10 {
        pad.max(1e-6)
    } else {
        pad
    };
    let line = judged_within(built, Some(want), tol(), pad).line;
    assert!(line.starts_with("OK SOUND"), "{label}: {line}");
}

/// Every op in both orders, with a ball whose ring takes more than round 0 to
/// be decided and with one whose count of spheres does.
#[test]
fn every_op_with_a_small_ball_in_the_cap_measures() {
    let core = core();
    for (small, place) in [(0.12, 1), (0.05, 4)] {
        let volumes = (
            core_volume(),
            ball_volume(small),
            lens_volume(1.0, small, 1.0),
        );
        for (op, built, want) in every_op_both_orders(&core, &bead(small, place), volumes, tol()) {
            sound(&format!("radius {small} at {place}, {op}"), built, want);
        }
    }
}

/// A ball of radius 0.05 cut from the core at each of twelve places. At a
/// coarse ε, 0.12: a smaller one's join reads a ring's turn in band there, at
/// two of the places
/// (`work/germ/a-small-ball-in-a-cap-escalates-its-ring-winding-in-the-join-at-1e-6.md`).
#[test]
fn a_small_ball_is_cut_from_the_cap_wherever_it_stands() {
    let (core, volume, small) = (
        core(),
        core_volume(),
        if tol().eps() > 1e-7 { 0.12 } else { 0.05 },
    );
    let want = volume - lens_volume(1.0, small, 1.0);
    for place in 0..12 {
        let cut = topo::subtract(&core, &bead(small, place), tol());
        sound(&format!("at {place}"), cut, want);
    }
}

/// A cap of half angle 0.06 and of 0.10 cut off a drilled ball at five spots,
/// each across the ball's seam, where a section crosses an edge of its own.
#[test]
fn a_small_cap_is_cut_off_a_drilled_ball_wherever_it_stands() {
    let (bore, start, off) = (0.3, 0.2, 0.4);
    let tool = along_minus_x(&rod(bore, (start, 2.0)), Vec3::new(0.0, -off, 0.0));
    let tool = finished("the bore", tool, tol());
    let drilled = topo::subtract(&ball(), &tool, tol()).unwrap();
    let drilled = drilled.body().unwrap().body.clone();
    let volume = ball_volume(1.0) - in_the_ball(bore, start, off);
    for half in [0.06_f64, 0.10] {
        for latitude in [0.0_f64, 0.5, -0.6, 0.9, -0.95] {
            // The brick past the plane `p·d = cos half`, `d` on the seam.
            let brick = sweep::test_support::brick::<f64>(
                (-2.0, 2.0),
                (half.cos(), 2.0),
                (-2.0, 2.0),
                tol(),
            );
            let turn = Affine3::rotation_about_axis(
                Point3::origin(),
                Vec3::unit_z(),
                latitude - FRAC_PI_2,
            );
            let past = topo::transform_rigid(&brick, &geom_core::test_support::rigid(&turn, tol()));
            let past = finished("past the plane", past.unwrap(), tol());
            let want = volume - cap_volume(1.0, 1.0 - half.cos());
            let cut = topo::subtract(&drilled, &past, tol());
            sound(&format!("half angle {half} at {latitude}"), cut, want);
        }
    }
}
