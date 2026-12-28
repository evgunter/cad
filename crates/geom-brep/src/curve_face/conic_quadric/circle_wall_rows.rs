//! **The circle × wall rows** of the one conic × quadric door.
//!
//! Each pose is checked against the geometry, not the door's own
//! algebra: a certified root must put the carrier ON the wall, and
//! its count must be the count of sign changes of the direct
//! residual along the carrier.

#![allow(clippy::unwrap_used, clippy::panic)]

use core::f64::consts::TAU;

use super::*;
use crate::curve_face::conic_oracle::{crossings, exact, extremes, settled};
use geom_core::test_support::RawEnds as _;
use geom_core::{Interval, Point3, Real, Tol, Vec3};

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

/// The default band, for the rows whose poses are sized to it.
fn default_band() -> bool {
    if Tol::witness().get().eps == 1e-9 {
        return true;
    }
    test_utils::vacuity::stood_down(
        "non-default eps",
        "the meter poses are sized to the default band's escalation threshold",
    );
    false
}

/// The wall of radius `r` about the `z` axis through `(x, y, 0)`.
fn wall<T: Real>(x: f64, y: f64, r: f64) -> geom::Surface<T> {
    geom::Surface::Cylinder {
        frame: geom::Frame::new(
            Point3::new(T::from_f64(x), T::from_f64(y), T::zero()),
            Vec3::new(T::zero(), T::zero(), T::one()),
            Vec3::new(T::one(), T::zero(), T::zero()),
        ),
        radius: geom::Radius::fixture_at(r, geom_core::Tol::witness()),
    }
}

/// A circle of radius `rho` about `c`, its axis `n` (unit) and its
/// `û` the unit `u` (orthogonal to `n`).
#[derive(Clone, Copy)]
struct Pose {
    c: [f64; 3],
    n: [f64; 3],
    u: [f64; 3],
    rho: f64,
}

impl Pose {
    fn carrier<T: Real>(self) -> geom::Curve3<T> {
        let v = |a: [f64; 3]| Vec3::new(T::from_f64(a[0]), T::from_f64(a[1]), T::from_f64(a[2]));
        geom::Curve3::circle(
            Point3::new(
                T::from_f64(self.c[0]),
                T::from_f64(self.c[1]),
                T::from_f64(self.c[2]),
            ),
            v(self.n),
            geom_core::Size::fixture(T::from_f64(self.rho)),
            v(self.u),
        )
    }

    fn at(self, theta: f64) -> Point3<f64> {
        let n = Vec3::from_array(self.n);
        let u = Vec3::from_array(self.u);
        let (s, c) = theta.sin_cos();
        Point3::from_array(self.c) + (u * c + n.cross(u) * s) * self.rho
    }
}

/// Square to the axis: a circle in the plane `z = h`.
fn flat(x: f64, y: f64, h: f64, rho: f64) -> Pose {
    Pose {
        c: [x, y, h],
        n: [0.0, 0.0, 1.0],
        u: [1.0, 0.0, 0.0],
        rho,
    }
}

/// The direct residual of the carrier against the wall `(x, y, r)`.
fn off_wall(pose: Pose, theta: f64, x: f64, y: f64, r: f64) -> f64 {
    let p = pose.at(theta);
    (p.x - x).hypot(p.y - y) - r
}

/// The oracle: the crossings of the direct residual on `[t0, t1]`
/// (`conic_oracle::crossings`).
fn oracle(pose: Pose, t0: f64, t1: f64, w: [f64; 3]) -> Vec<f64> {
    crossings(|t| off_wall(pose, t, w[0], w[1], w[2]), t0, t1)
}

fn door(pose: Pose, t0: f64, t1: f64, w: [f64; 3]) -> Result<CircleRoots<f64>, Unsettled> {
    conic_quadric_roots(&pose.carrier(), t0, t1, &wall(w[0], w[1], w[2]), band()).unwrap()
}

/// The door's roots on `[t0, t1]` match the oracle's, in number and
/// to well inside the band, and every one lies on the wall.
fn assert_matches_oracle(label: &str, pose: Pose, t0: f64, t1: f64, w: [f64; 3], want: usize) {
    let Ok(CircleRoots::Certified(found)) = door(pose, t0, t1, w) else {
        panic!(
            "{label}: expected certified roots, got {:?}",
            door(pose, t0, t1, w)
        );
    };
    let (count, thetas) = (found.count(), found.roots());
    assert_eq!(count, want, "{label}: the certified count");
    let mid = (t0 + t1) / 2.0;
    let mut got: Vec<f64> = thetas[..count].to_vec();
    for &t in &got {
        assert!(
            (t - mid).abs() <= core::f64::consts::PI,
            "{label}: {t} within π of {mid}"
        );
        let off = off_wall(pose, t, w[0], w[1], w[2]).abs();
        assert!(off < 1e-12, "{label}: root {t} lies {off} off the wall");
    }
    got.sort_by(f64::total_cmp);
    let truth = oracle(
        pose,
        mid - core::f64::consts::PI,
        mid + core::f64::consts::PI,
        w,
    );
    assert_eq!(
        got.len(),
        truth.len(),
        "{label}: {got:?} vs the oracle {truth:?}"
    );
    for (a, b) in got.iter().zip(&truth) {
        assert!(
            (a - b).abs() < 1e-9,
            "{label}: root {a} vs the oracle's {b}"
        );
    }
}

/// **A graze is read by its depth, in the band's own metres.** A
/// circle of the wall's own radius, its plane tilted 0.3 rad about the
/// `x` axis, lies inside the wall and touches it at `θ = 0` and `π`;
/// moved `depth` along `x`, it crosses the wall by `|depth|` on one
/// side. At the default band: a depth inside the zero band is no
/// certified answer either way, but a miss of the arc where the arc
/// stands the escalation band off the wall, and a definite depth is two
/// certified crossings that hold the settled standard against the exact
/// oracle ([`settled`]): which root each stands for and its point's
/// distance, not where along the arc it stands (the `f64` residual's
/// rounding places the shallow roots on the 50 m and 500 m walls 2e-10
/// to 4.6e-10 m along the arc from the true ones, which a slack meter
/// refused). The half-angle ladder alone certified a `Miss` at depth
/// 1e-9 m on a 50 m wall and at 1e-8 m on a 500 m wall, and answered
/// `CountDisagrees` at −1e-8 m.
#[test]
fn a_graze_is_read_by_its_depth() {
    let band = Band::new(1e-9, 1e-8).unwrap();
    let tilt = 0.3_f64;
    for (r, depth) in [
        (50.0, 1e-9),
        (500.0, 1e-8),
        (500.0, -1e-8),
        (500.0, 5e-6),
        (50.0, 2e-8),
        (5.0, -2e-8),
    ] {
        let label = format!("wall r {r}, depth {depth}");
        let pose = Pose {
            c: [depth, 0.0, 0.0],
            n: [0.0, -tilt.sin(), tilt.cos()],
            u: [1.0, 0.0, 0.0],
            rho: r,
        };
        let got = conic_quadric_roots(&pose.carrier(), -1.0, 1.0, &wall(0.0, 0.0, r), band);
        if f64::abs(depth) <= band.zero() * 10.0 {
            // Moved inward, the arc stands `|depth|` off the wall (its
            // crossings are about `π`, off the arc): a miss of the arc is
            // true where that is the escalation band's width.
            let clear = -depth >= band.escalate() && matches!(got, Ok(Ok(CircleRoots::Miss)));
            assert!(
                clear || matches!(got, Ok(Err(_)) | Err(_)),
                "{label}: a graze in the band, got {got:?}"
            );
            continue;
        }
        let Ok(Ok(CircleRoots::Certified(found))) = got else {
            panic!("{label}: two certified crossings, got {got:?}");
        };
        assert_eq!(found.count(), 2, "{label}");
        let truth = exact::truth(&pose.carrier(), &wall(0.0, 0.0, r));
        if let Err(why) = settled(found.roots(), &truth, (-1.0, 1.0), band.zero()) {
            panic!("{label}: {why}");
        }
    }
}

/// **The first-harmonic arm**: a circle square to the axis crossing the
/// wall twice — the parallel equal-radius cylinders' rim, at the
/// pose of #347 — with the arc past the branch cut.
#[test]
fn a_circle_square_to_the_axis_crosses_the_wall_twice() {
    let w = [1.2, 0.0, 1.0];
    assert_matches_oracle("rim", flat(0.0, 0.0, 2.0, 1.0), -1.0, 4.0, w, 2);
    assert_matches_oracle("wrapped", flat(0.0, 0.0, 2.0, 1.0), 5.0, 7.5, w, 2);
}

/// **The ladder**: tilted circles crossing the wall twice and
/// four times. A circle in a plane through the axis, centred on it,
/// meets the wall at four points (`|cos θ| = r/ρ`).
#[test]
fn a_tilted_circle_matches_the_oracle_at_two_and_four_roots() {
    let s = core::f64::consts::FRAC_1_SQRT_2;
    let meridian = Pose {
        c: [0.0, 0.0, 0.3],
        n: [0.0, 1.0, 0.0],
        u: [1.0, 0.0, 0.0],
        rho: 1.0,
    };
    assert_matches_oracle("meridian", meridian, 0.0, 6.0, [0.0, 0.0, 0.5], 4);
    let tilted = Pose {
        c: [0.1, -0.2, 0.0],
        n: [0.0, s, s],
        u: [1.0, 0.0, 0.0],
        rho: 1.0,
    };
    assert_matches_oracle("tilted", tilted, -2.0, 3.0, [1.2, 0.0, 1.0], 2);
}

/// **The arm is decided on the second harmonic, not on the tilt.** On a
/// circle `A₂ = (ρ·sin α)²/4r`, so the second harmonic is in the zero band
/// for every tilt `ρ·sin α` up to `2√(r·zero)`, orders past the zero band
/// a tilt read as a length would allow. A circle of a unit wall's own
/// radius, centred on its axis and tilted by `tilt` — at most
/// `tilt²/2r` inside the wall anywhere — at a tenth of that reach (`A₂` a
/// hundredth of the zero band, the tilt definitely past the escalation
/// threshold) lies on the wall to within the band, and is `On`;
/// read on its tilt it took the ladder, which cannot read a constant
/// residual and refused `Unsettled`. At ten times that reach (`A₂`
/// definite) it touches the wall from inside at `θ = 0` and `π`: the
/// ladder's, and never `On` nor a `Miss`.
#[test]
fn the_second_harmonic_band_reaches_past_the_tilt_band() {
    let band = band();
    for r in [1.0, 100.0] {
        let reach = 2.0 * (r * band.zero()).sqrt();
        for (scale, on) in [(0.1, true), (10.0, false)] {
            let tilt = scale * reach;
            let label = format!("wall r {r}, tilt {tilt:e}");
            let pose = Pose {
                c: [0.0; 3],
                n: [0.0, -tilt / r, (1.0 - (tilt / r).powi(2)).sqrt()],
                u: [1.0, 0.0, 0.0],
                rho: r,
            };
            assert!(tilt > band.escalate(), "{label}: the tilt is definite");
            let h = crate::conic_cylinder_form(
                pose.carrier::<f64>().conic().unwrap(),
                geom::Line {
                    origin: Point3::origin(),
                    dir: geom::stated_direction(Vec3::new(0.0, 0.0, 1.0)),
                },
                r,
            );
            let a2 = h.f.split_second().1;
            let closed = tilt.powi(2) / (4.0 * r);
            assert!(
                (a2 - closed).abs() <= 1e-3 * closed + h.f.noise(),
                "{label}: A₂ {a2:e} is (ρ·sin α)²/4r = {closed:e}, to within its rounding"
            );
            let (lo, hi) = extremes(|t| off_wall(pose, t, 0.0, 0.0, r), 0.0, TAU);
            let deepest = lo.abs().max(hi.abs());
            let got = conic_quadric_roots(&pose.carrier(), -0.5, 0.5, &wall(0.0, 0.0, r), band);
            if on {
                assert!(
                    deepest <= band.zero(),
                    "{label}: on the wall, {deepest:e} at most"
                );
                assert!(
                    matches!(got, Ok(Ok(CircleRoots::On(_)))),
                    "{label}: on the wall to within the band, got {got:?}"
                );
            } else {
                assert!(
                    deepest > band.escalate(),
                    "{label}: {deepest:e} inside at most"
                );
                assert!(
                    !matches!(
                        got,
                        Ok(Ok(CircleRoots::On(_))
                            | Ok(CircleRoots::Miss)
                            | Ok(CircleRoots::Certified(_)))
                    ),
                    "{label}: a tangency from inside, got {got:?}"
                );
            }
        }
    }
}

/// **The first-harmonic arm charges the second harmonic it drops.** A
/// circle of the wall's own radius, centred on its axis and tilted, has
/// the residual `−A₂(1 − cos 2θ)`: it touches the wall at `θ = 0` and `π`
/// and lies `2A₂` inside it at `±π/2`. With `A₂` at seven tenths of the
/// zero band the arm takes it, and its true greatest distance from the
/// wall, `1.4·zero`, is past the zero band: no `On`. Read with
/// the dropped harmonic uncharged, the residual's constant part `−A₂` sits
/// inside the band and the arm answered `On`.
#[test]
fn a_near_square_circle_inside_the_band_by_its_second_harmonic_is_not_on_the_wall() {
    let band = band();
    for r in [1.0, 100.0] {
        let a2 = 0.7 * band.zero();
        let tilt = (4.0 * r * a2).sqrt();
        let label = format!("wall r {r}, A₂ {a2:e}");
        let pose = Pose {
            c: [0.0; 3],
            n: [0.0, -tilt / r, (1.0 - (tilt / r).powi(2)).sqrt()],
            u: [1.0, 0.0, 0.0],
            rho: r,
        };
        let h = crate::conic_cylinder_form(
            pose.carrier::<f64>().conic().unwrap(),
            geom::Line {
                origin: Point3::origin(),
                dir: geom::stated_direction(Vec3::new(0.0, 0.0, 1.0)),
            },
            r,
        );
        assert!(
            h.f.split_second().1 < band.zero(),
            "{label}: the second harmonic is in the zero band, so the arm decides"
        );
        let (lo, hi) = extremes(|t| off_wall(pose, t, 0.0, 0.0, r), 0.0, TAU);
        assert!(
            lo < -band.zero() && hi.abs() <= band.zero(),
            "{label}: the true distance runs over [{lo:e}, {hi:e}], `2A₂` deep"
        );
        let got = conic_quadric_roots(&pose.carrier(), -0.5, 0.5, &wall(0.0, 0.0, r), band);
        assert!(
            !matches!(got, Ok(Ok(CircleRoots::On(_)))),
            "{label}: {:e} off the wall, got {got:?}",
            -lo
        );
    }
}

/// Clear of the wall on either side, in both arms. The first-harmonic arm
/// decides a near miss — 1e-4 m clear — on its exact extremes.
#[test]
fn a_circle_clear_of_the_wall_is_a_miss_in_either_arm() {
    let s = core::f64::consts::FRAC_1_SQRT_2;
    for (label, pose, w) in [
        ("outside", flat(0.0, 0.0, 0.0, 1.0), [3.0, 0.0, 1.0]),
        ("inside", flat(0.1, 0.0, 0.0, 0.5), [0.0, 0.0, 1.0]),
        ("just clear", flat(0.0, 0.0, 0.0, 1.0), [2.0001, 0.0, 1.0]),
        (
            "tilted outside",
            Pose {
                c: [0.0, 0.0, 0.0],
                n: [0.0, s, s],
                u: [1.0, 0.0, 0.0],
                rho: 1.0,
            },
            [3.0, 0.0, 1.0],
        ),
    ] {
        assert!(
            matches!(door(pose, 0.0, 6.0, w), Ok(CircleRoots::Miss)),
            "{label}: {:?}",
            door(pose, 0.0, 6.0, w)
        );
    }
}

/// **Coaxial, on the first-harmonic arm**: a rim circle of the wall itself
/// has a zero constant residual, and a coaxial circle of another
/// radius a definite one.
#[test]
fn a_coaxial_circle_is_on_the_wall_or_a_miss_off_it() {
    let w = [0.3, -0.4, 1.0];
    assert!(matches!(
        door(flat(0.3, -0.4, 5.0, 1.0), 0.0, 6.0, w),
        Ok(CircleRoots::On(_))
    ));
    assert!(matches!(
        door(flat(0.3, -0.4, 5.0, 0.6), 0.0, 6.0, w),
        Ok(CircleRoots::Miss)
    ));
}

/// **The first-harmonic arm escalates a tangency** — a circle square to the
/// axis touching the wall from outside puts an extreme in the zero
/// band, and that is not a crossing at any order this lane sees. A tilted
/// tangency is the subdivision's
/// (`in_band_sweep::an_exact_tangency_is_escalated_at_every_tilt`).
#[test]
fn a_tangent_circle_square_to_the_axis_is_uncertain() {
    assert!(door(flat(0.0, 0.0, 0.0, 1.0), 0.0, 6.0, [2.0, 0.0, 1.0]).is_err());
}

/// **The first-harmonic arm's meter refuses an unreadable reading.** A
/// circle of radius 2000 m square to a unit wall whose axis stands
/// `2000 − 3` m off its centre: a definite miss (the circle passes 2 m
/// outside the wall) the ball cull hands on (its ball holds the wall's
/// axis there), whose harmonics are built from terms of order 2000², whose
/// rounding lies in the default band's escalation gap. A unit circle
/// 2000 m off a unit wall is as noisy in closed form, and the cull
/// answers it first: a `Miss` (`EdgeFacePose::Clearance`).
#[test]
fn the_first_harmonic_noise_meter_refuses_a_reading_in_the_band_gap() {
    if !default_band() {
        return;
    }
    let got = door(flat(0.0, 0.0, 0.0, 2000.0), -1.0, 1.0, [1997.0, 0.0, 1.0]);
    assert!(got.is_err(), "the noise meter refuses, got {got:?}");
    let got = door(flat(0.0, 0.0, 0.0, 1.0), -1.0, 1.0, [2001.0, 0.0, 1.0]);
    assert!(
        matches!(got, Ok(CircleRoots::Miss)),
        "the cull's miss, got {got:?}"
    );
}

/// The interval lane, in both arms: every certified root enclosure
/// is tight and contains the oracle's root.
#[test]
fn the_interval_lane_encloses_the_oracle_roots() {
    let s = core::f64::consts::FRAC_1_SQRT_2;
    let tilted = Pose {
        c: [0.1, -0.2, 0.0],
        n: [0.0, s, s],
        u: [1.0, 0.0, 0.0],
        rho: 1.0,
    };
    let w = [1.2, 0.0, 1.0];
    for (label, pose, t0, t1) in [
        ("square", flat(0.0, 0.0, 2.0, 1.0), -1.0, 4.0),
        ("tilted", tilted, -2.0, 3.0),
    ] {
        let got = conic_quadric_roots::<Interval>(
            &pose.carrier(),
            Interval::from_f64(t0),
            Interval::from_f64(t1),
            &wall(w[0], w[1], w[2]),
            band(),
        )
        .unwrap();
        let Ok(CircleRoots::Certified(found)) = got else {
            panic!("{label}: expected certified roots, got {got:?}");
        };
        let (count, thetas) = (found.count(), found.roots());
        let mid = (t0 + t1) / 2.0;
        let want = oracle(
            pose,
            mid - core::f64::consts::PI,
            mid + core::f64::consts::PI,
            w,
        );
        assert_eq!(count, want.len(), "{label}: the count");
        for w in want {
            assert!(
                thetas[..count].iter().any(|t| {
                    t.lo() - 1e-12 <= w && w <= t.hi() + 1e-12 && t.hi() - t.lo() < 1e-9
                }),
                "{label}: oracle root {w} in no tight enclosure {thetas:?}"
            );
        }
    }
}

/// The door's answer over the whole turn about `middle`, at `T`, and its record:
/// a circle of radius `rho` about `(x, 0.17)`, its seam at the angle `seam` and its
/// plane tilted by `tilt` about the x axis, against the unit wall.
fn beside<T: Real + Decide>(
    x: T,
    (rho, seam, tilt): (f64, f64, f64),
    middle: f64,
) -> (
    Result<CircleRoots<T>, Unsettled>,
    geom_core::k_stats::Recorded,
)
where
    T: crate::ScalarLanes,
{
    let k = T::from_f64;
    let v = |a: [f64; 3]| Vec3::new(k(a[0]), k(a[1]), k(a[2]));
    let ((st, ct), (ss, cs)) = (tilt.sin_cos(), seam.sin_cos());
    let circle = geom::Curve3::circle(
        Point3::new(x, k(0.17), k(0.0)),
        v([0.0, -st, ct]),
        geom_core::Size::fixture(k(rho)),
        v([cs, ss * ct, ss * st]),
    );
    let pi = core::f64::consts::PI;
    let log = geom_core::k_stats::Bracket::open();
    let got = conic_quadric_roots(
        &circle,
        k(middle - pi),
        k(middle + pi),
        &wall(0.0, 0.0, 1.0),
        band(),
    );
    let log = log.finish();
    (got.unwrap_or(Err(Unsettled::Tangency)), log)
}

/// The shift's readings on a record, decided.
fn shifts(log: &geom_core::k_stats::Recorded) -> Vec<geom_core::Sign> {
    let row = ConicQuadricRead::HarmonicShift.erased();
    let read = log.verdicts.iter().filter(|v| v.predicate == row);
    read.map(|v| v.sign).collect()
}

/// **A circle square to the wall has its crossings in closed form, over a box as at
/// a member.** Its centre moves by `1e-3` either way, a million bands, and the box
/// encloses each member's own roots and leaves their record. The seam stands where
/// a root falls beside `±π`, and at a turn far from zero. Red where the roots are
/// searched for, since one number is no member's root but its own.
#[test]
fn a_square_circles_crossings_over_a_box_enclose_each_members() {
    let half = 1e-3;
    // The seam opposite a crossing: that root is half a turn from it.
    let crossing = {
        let (got, _) = beside(1.2, (1.0, 0.0, 0.0), 0.0);
        let Ok(CircleRoots::Certified(found)) = got else {
            panic!("the member crosses")
        };
        found.roots()[0]
    };
    for (seam, middle) in [
        (0.0, 0.0),
        (0.3, 0.0),
        (crossing + core::f64::consts::PI, 0.0),
        (crossing + core::f64::consts::PI, 40.0),
    ] {
        let how = (1.0, seam, 0.0);
        let at = format!("seam {seam}, about {middle}");
        let (got, said) = beside(Interval::from_bounds(1.2 - half, 1.2 + half), how, middle);
        let Ok(CircleRoots::Certified(boxed)) = got else {
            panic!("{at}: {got:?}")
        };
        assert!(said.escalations.is_empty(), "{at}: {:?}", said.escalations);
        assert_eq!(shifts(&said), [geom_core::Sign::Zero], "{at}");
        for x in [1.2 - half, 1.2 - 0.3 * half, 1.2, 1.2 + half] {
            let (got, log) = beside(x, how, middle);
            let Ok(CircleRoots::Certified(own)) = got else {
                panic!("{at}, {x}: {got:?}")
            };
            assert_eq!(own.count(), boxed.count(), "{at}, {x}");
            // A root beside the cut may be named a turn away: the point is one.
            for &t in own.roots() {
                let held = boxed.roots().iter().any(|b| {
                    [-TAU, 0.0, TAU]
                        .iter()
                        .any(|turn| b.lo() - 1e-14 <= t + turn && t + turn <= b.hi() + 1e-14)
                });
                assert!(held, "{at}, {x}: {t} is in none of {:?}", boxed.roots());
            }
            assert_eq!(log.verdicts, said.verdicts, "{at}, {x}");
            assert!(log.escalations.is_empty(), "{at}, {x}");
        }
    }
}

/// **A circle square within the band alone is searched where it crosses shallowly.**
/// Tilted so that its second harmonic is most of `ε`, and `30ε` deep, the harmonic's
/// own roots stand hundreds of bands along the arc from the circle's: the shift says
/// so, and the residual's are placed on it. Deep, the same circle's are the
/// harmonic's to within the band. A box that holds both is left open, and a split may
/// decide it. Red where the pick is made by the second harmonic alone.
#[test]
fn a_circle_nearly_square_is_searched_where_it_is_shallow() {
    let eps = band().zero();
    // `A₂ = (ρ·sin α)²/4r`.
    let tilt = (4.0 * 0.8 * eps).sqrt().asin();
    // The farthest centre at which the two cross, less a depth.
    let reach = (4.0 - 0.17f64 * 0.17).sqrt();
    let how = (1.0, 0.3, tilt);
    for (x, want) in [
        (reach - 30.0 * eps, geom_core::Sign::Positive),
        (1.2, geom_core::Sign::Zero),
    ] {
        let (got, log) = beside(x, how, 0.0);
        let Ok(CircleRoots::Certified(found)) = got else {
            panic!("{x}: {got:?}")
        };
        assert_eq!(found.count(), 2, "{x}");
        assert_eq!(shifts(&log), [want], "{x}");
        assert!(log.escalations.is_empty(), "{x}: {:?}", log.escalations);
    }
    let (_, log) = beside(Interval::from_bounds(1.2, reach - 30.0 * eps), how, 0.0);
    let row = ConicQuadricRead::HarmonicShift.erased();
    let open = log.escalations.iter().find(|e| e.predicate() == row);
    assert!(
        open.is_some_and(|e| !e.source.terminal_sliver),
        "{:?}",
        log.escalations
    );
}

/// **A box that holds a graze is left open**, and no root is certified of it: some
/// members cross and some miss. Red where a half-chord clamped at the graze is read
/// for a root.
#[test]
fn a_box_that_holds_a_graze_certifies_no_root() {
    let reach = (4.0 - 0.17f64 * 0.17).sqrt();
    for half in [1e-6, 1e-3] {
        let x = Interval::from_bounds(reach - half, reach + half);
        let (got, log) = beside(x, (1.0, 0.3, 0.0), 0.0);
        assert!(got.is_err(), "{half:e}: {got:?}");
        assert!(!log.escalations.is_empty(), "{half:e}: nothing is open");
    }
}

/// **The shallowest crossings that the pose reads have their closed roots within the
/// band**, at a band a thousand times the default: the nearer extreme just past `Kε`
/// has its roots against the exact oracle's. One a hundred-millionth as deep, whose
/// root a rounding could move by the root of itself, is a graze to the pose and
/// certifies none. Red where a shallow root is admitted on its slope alone.
#[test]
fn a_closed_root_is_within_the_band_as_shallow_as_the_pose_reads() {
    let band = Band::new(1e-6, 1e-5).unwrap();
    let pi = core::f64::consts::PI;
    for rho in [1e-2, 1.0, 40.0] {
        let read = |depth: f64| {
            let pose = flat(1.0 + rho - depth, 0.0, 0.0, rho);
            let circle = pose.carrier::<f64>();
            let log = geom_core::k_stats::Bracket::open();
            let got = conic_quadric_roots(&circle, -pi, pi, &wall(0.0, 0.0, 1.0), band);
            (circle, got, log.finish())
        };
        let (circle, got, log) = read(1.2e-5);
        let Ok(Ok(CircleRoots::Certified(found))) = got else {
            panic!("radius {rho}: {got:?}")
        };
        assert_eq!(shifts(&log), [geom_core::Sign::Zero], "radius {rho}");
        let truth = exact::truth(&circle, &wall(0.0, 0.0, 1.0));
        assert_eq!((found.count(), truth.roots.len()), (2, 2), "radius {rho}");
        for &t in found.roots() {
            let near = (truth.roots.iter())
                .map(|&r| geom::separation(r, t) * rho)
                .fold(f64::INFINITY, f64::min);
            assert!(
                near <= band.zero(),
                "radius {rho}: {near:e} m along the arc"
            );
        }
        let (_, got, log) = read(1e-13);
        assert!(
            !matches!(got, Ok(Ok(CircleRoots::Certified(_)))),
            "radius {rho}: {got:?}"
        );
        assert!(shifts(&log).is_empty(), "radius {rho}: no root to ask of");
    }
}
