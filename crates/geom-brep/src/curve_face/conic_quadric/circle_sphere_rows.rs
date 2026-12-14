//! **The circle × sphere rows** of the one conic × quadric door: its
//! `A₂ ≡ 0` case, read in the factored form.
//!
//! Each pose is one of the door's classifications, checked against
//! the geometry rather than against the door's own algebra: a root
//! must put the carrier ON the sphere, and a miss must leave every
//! sample of the carrier on one side of it.

#![allow(clippy::unwrap_used, clippy::panic)]

use super::*;
use geom_core::{Bounds, Interval, Point3, Real, Tol, Vec3};

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

fn sphere<T: Real>(c: [f64; 3], r: f64) -> geom::Surface<T> {
    geom::Surface::Sphere {
        frame: geom::Frame::new(
            Point3::new(T::from_f64(c[0]), T::from_f64(c[1]), T::from_f64(c[2])),
            Vec3::new(T::zero(), T::one(), T::zero()),
            Vec3::new(T::one(), T::zero(), T::zero()),
        ),
        radius: geom::Radius::fixture_at(r, geom_core::Tol::witness()),
    }
}

/// The circle of radius `rho` in the `xy` plane about the origin,
/// `û = x̂`.
fn circle<T: Real>(rho: f64) -> geom::Curve3<T> {
    geom::Curve3::circle(
        Point3::origin(),
        Vec3::new(T::zero(), T::zero(), T::one()),
        geom_core::Size::fixture(T::from_f64(rho)),
        Vec3::new(T::one(), T::zero(), T::zero()),
    )
}

fn roots(c: [f64; 3], r: f64, t0: f64, t1: f64) -> Result<CircleRoots<f64>, Unsettled> {
    conic_quadric_roots(&circle(1.0), t0, t1, &sphere(c, r), band()).unwrap()
}

fn on_circle(theta: f64) -> Point3<f64> {
    Point3::new(theta.cos(), theta.sin(), 0.0)
}

fn off_sphere(theta: f64, c: [f64; 3], r: f64) -> f64 {
    (on_circle(theta) - Point3::from_array(c)).norm() - r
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

#[test]
fn a_crossing_sphere_meets_the_carrier_at_two_points_on_it() {
    let (c, r) = ([0.8, 0.6, 0.3], 0.5);
    let (t0, t1) = (-1.0, 4.0);
    let Ok(CircleRoots::Certified(found)) = roots(c, r, t0, t1) else {
        panic!("a sphere through the circle crosses it twice");
    };
    let ts: [_; 2] = found.roots().try_into().unwrap();
    let mid = (t0 + t1) / 2.0;
    for t in ts {
        let off = off_sphere(t, c, r).abs();
        assert!(off < 1e-12, "root {t} lies {off} off the sphere");
        assert!(
            (t - mid).abs() <= core::f64::consts::PI,
            "root {t} is within π of {mid}"
        );
    }
    assert!(
        (ts[0] - ts[1]).abs() > 1e-3,
        "the two roots are distinct: {ts:?}"
    );
}

/// **The window wraps.** An arc whose span straddles `θ = 0` from
/// above `π` — `[5, 7.5]` — gets its roots reported inside that span
/// rather than at their principal angles, so the caller's span test
/// compares like with like.
#[test]
fn roots_are_reported_within_pi_of_an_arc_past_the_branch_cut() {
    let (c, r) = ([1.0, -0.1, 0.0], 0.3);
    let (t0, t1) = (5.0, 7.5);
    let Ok(CircleRoots::Certified(found)) = roots(c, r, t0, t1) else {
        panic!("the sphere straddles the circle at θ ≈ 0");
    };
    let ts: [_; 2] = found.roots().try_into().unwrap();
    for t in ts {
        assert!(
            t0 < t && t < t1,
            "root {t} reported inside the arc [{t0}, {t1}]"
        );
        assert!(off_sphere(t, c, r).abs() < 1e-12, "root {t} on the sphere");
    }
}

#[test]
fn a_sphere_clear_of_the_carrier_is_a_miss_on_either_side() {
    // Wholly outside: centre far off. Wholly inside: a big sphere
    // about the origin swallows the circle.
    for (c, r) in [([3.0, 0.0, 0.0], 0.5), ([0.1, 0.0, 0.2], 2.0)] {
        assert!(
            matches!(roots(c, r, 0.0, 6.0), Ok(CircleRoots::Miss)),
            "sphere {c:?} r {r} misses the circle"
        );
        let first = off_sphere(0.0, c, r) > 0.0;
        assert!(
            (0..64).all(|k| (off_sphere(f64::from(k) * 0.1, c, r) > 0.0) == first),
            "the oracle agrees the carrier is one-sided against {c:?} r {r}"
        );
    }
}

/// **A coaxial carrier is decided by its one residual.** Centred on
/// the circle's axis the residual is constant: definitely off the
/// sphere is a miss, on it is `On`.
#[test]
fn a_coaxial_carrier_is_a_miss_off_the_sphere_and_coaxial_on_it() {
    assert!(matches!(
        roots([0.0, 0.0, 0.7], 1.6, 0.0, 6.0),
        Ok(CircleRoots::Miss)
    ));
    assert!(matches!(
        roots([0.0, 0.0, 0.7], 0.5, 0.0, 6.0),
        Ok(CircleRoots::Miss)
    ));
    assert!(matches!(
        roots([0.0, 0.0, 0.5], 1.25_f64.sqrt(), 0.0, 6.0),
        Ok(CircleRoots::On(_))
    ));
}

/// **A near-coaxial carrier that comes within the zero band is not a
/// miss**, at any admissible `K`. The sphere's centre is `0.99·zero`
/// off the carrier's axis, so the swing `A₁` is in the zero band, and
/// its mean residual `−1.6e-9` is past the escalation threshold at
/// `K = 1.5`; the swing carries the residual's top to `−7e-10`, inside
/// the zero band, where the extremes read a tangency.
#[test]
fn a_near_coaxial_carrier_reaching_the_zero_band_is_not_a_miss() {
    let zero = 1e-9;
    let r = (1.25_f64 + 3.2e-9 * 1.25_f64.sqrt()).sqrt();
    let c = [0.99 * zero, 0.0, 0.5];
    let top = off_sphere(core::f64::consts::PI, c, r);
    let bottom = off_sphere(0.0, c, r);
    assert!(
        top > -zero && bottom < -1.5 * zero,
        "the pose's premise: the residual spans {bottom} .. {top}"
    );
    for k in [1.5, 1.2, 2.0, 3.0, 10.0] {
        let got = conic_quadric_roots(
            &circle(1.0),
            0.0,
            6.0,
            &sphere(c, r),
            Band::new(zero, k * zero).unwrap(),
        );
        assert!(
            !matches!(got, Ok(Ok(CircleRoots::Miss))),
            "K = {k}: a residual reaching the zero band certified a miss"
        );
    }
}

#[test]
fn a_tangent_sphere_is_uncertain() {
    // Externally tangent at (1, 0, 0): a touch, not a crossing.
    assert!(roots([1.5, 0.0, 0.0], 0.5, 0.0, 6.0).is_err());
}

/// **The noise meter, isolated.** On a crossing the slack reads at
/// least the noise (`|R′| ≤ ρ` there, so `ρ·noise/|R′| ≥ noise`), so a
/// crossing pose cannot tell the two meters apart. A MISS can: it
/// returns before the slack is read. A circle of radius `far` about the
/// origin passing 2 m outside a unit sphere centred `far − 3` along `x`
/// is a definite miss the ball cull hands on (the conic's ball, radius
/// `far`, holds the sphere), and whose far extreme is evaluated as a
/// product of lengths of order `far` over `2r`: at 2·10⁵ m its rounding
/// is definitely past the band (`Positive`), at 2000 m it lies in the
/// band's escalation gap (`Err`). Either reading refuses; without its
/// arm, each pose answers `Miss`.
///
/// **The cull ahead of it** (`curve_face_pose_clearance`): a unit circle
/// against a unit sphere that far off, whose closed form is as noisy, is
/// culled `Apart` first, from lengths read off the circle's own points:
/// a `Miss`, not the meter's refusal.
#[test]
fn the_noise_meter_refuses_a_definite_and_an_unreadable_reading() {
    if !default_band() {
        return;
    }
    for far in [2e5, 2000.0] {
        let got = conic_quadric_roots(
            &circle(far),
            -1.0,
            1.0,
            &sphere([far - 3.0, 0.0, 0.0], 1.0),
            band(),
        )
        .unwrap();
        assert!(
            got.is_err(),
            "a sphere the cull hands on, {far} m off: the noise meter refuses, got {got:?}"
        );
        let got = conic_quadric_roots(
            &circle(1.0),
            -1.0,
            1.0,
            &sphere([far, 0.0, 0.0], 1.0),
            band(),
        )
        .unwrap();
        assert!(
            matches!(got, Ok(CircleRoots::Miss)),
            "a unit sphere {far} m off: the cull's miss, got {got:?}"
        );
    }
}

/// The finest band the suite runs at, named here so the near-tangent
/// rows read the same at every ε row.
fn fine_band() -> Band {
    Band::new(1e-12, 1e-11).unwrap()
}

/// The near-tangent pose: the unit circle and a sphere of radius
/// `R` centred at `(1 + R − δ, 0, 0)`, its nearest point `δ` inside
/// the sphere. Every number is dyadic, so `δ` is the pose's own and
/// not its rounding.
const R: f64 = 0.75;

fn near_tangent(delta: f64, band: Band) -> Result<CircleRoots<f64>, Unsettled> {
    conic_quadric_roots(
        &circle(1.0),
        -1.0,
        1.0,
        &sphere([1.0 + R - delta, 0.0, 0.0], R),
        band,
    )
    .unwrap()
}

/// **A shallow crossing is placed to within the finest band.** The
/// residual's slope at the roots shrinks as `√δ`, so the roots' arc
/// slack is the extremes' rounding over it. Down to `δ = 2⁻²⁰`
/// (`≈ 9.5e-7`) both roots are certified, and each lies within the
/// band of the closed-form crossing of the circle with the sphere's
/// great circle in its plane: `1 − cos θ = δ(2R − δ)/2dρ`, every
/// factor free of cancellation.
#[test]
fn a_near_tangent_crossing_is_placed_within_the_finest_band() {
    for delta in [2f64.powi(-14), 2f64.powi(-17), 2f64.powi(-20)] {
        let d = 1.0 + R - delta;
        let want = 2.0 * (delta * (2.0 * R - delta) / (4.0 * d)).sqrt().asin();
        let Ok(CircleRoots::Certified(found)) = near_tangent(delta, fine_band()) else {
            panic!("δ = {delta:e}: the extremes straddle, so two roots");
        };
        let ts: [_; 2] = found.roots().try_into().unwrap();
        let mut got = ts.map(f64::abs);
        got.sort_by(f64::total_cmp);
        for t in got {
            let off = (t - want).abs();
            assert!(
                off <= 1e-12,
                "δ = {delta:e}: root ±{t} is {off:e} off the closed form {want}"
            );
        }
        assert!(
            ts[0] * ts[1] < 0.0,
            "δ = {delta:e}: the roots straddle θ = 0, got {ts:?}"
        );
    }
}

/// **The root-slack meter refuses a root it cannot place.** The same
/// pose at `δ = 2⁻³³` (`≈ 1.2e-10`): both extremes are definite, so
/// the roots exist, but the slope at them is so shallow that the
/// extremes' rounding moves each by more than the band's escalation
/// threshold. Without the meter this pose answers two roots.
#[test]
fn the_root_slack_meter_refuses_a_shallow_crossing() {
    let got = near_tangent(2f64.powi(-33), fine_band());
    assert!(got.is_err(), "the root-slack meter refuses: {got:?}");
}

/// **The root-slack meter refuses an unreadable reading — and that
/// is where the near-tangent family stops at the finest band.** At
/// `δ = 2⁻²³` (`≈ 1.2e-7`) the slack, about twice the band, lies in
/// its escalation gap while the noise is in its zero band: the
/// `f64` evaluation of the near extreme cannot place the root to
/// within `1e-12`
/// (`work/germ/f64-cannot-place-a-shallow-crossing-within-the-finest-band.md`).
/// Without the `Err` arm this pose answers two roots.
#[test]
fn the_root_slack_meter_refuses_a_reading_in_the_band_gap() {
    let got = near_tangent(2f64.powi(-23), fine_band());
    assert!(got.is_err(), "the root-slack meter refuses: {got:?}");
}

/// **The half-chord is read from the extreme nearer zero.** A sphere
/// of radius 2 dipping `δ` from `2.3e-6` to `2.9e-5` into a circle of
/// radius 4096, on a band of `1e-7`: the far extreme is `≈ 1.7e7` m
/// of residual against a near one of `≈ −δ`, so `hi/(hi − lo)` and
/// `c₀/A₁` sit within `≈ 1e-12` of `1`, where `asin` and `acos`
/// amplify their argument's rounding by `≈ 1e6`: read off either,
/// a half-chord is up to `≈ 1e-6` m of arc out. (The depths are not
/// dyadic, since on a dyadic pose those ratios can come out exact
/// and hide it; `δ = (ρ + r) − d` is still exact, by Sterbenz.)
/// Read from the near extreme, both roots lie within the band of
/// the closed form `1 − cos θ = δ(2r − δ)/2dρ`.
#[test]
fn a_small_sphere_grazing_a_large_circle_is_placed_from_its_near_extreme() {
    let (rho, r) = (4096.0, 2.0);
    let band = Band::new(1e-7, 1e-6).unwrap();
    for nominal in [2.3e-6, 3.7e-6, 5.1e-6, 7.9e-6, 1.3e-5, 2.9e-5] {
        let d = rho + r - nominal;
        let delta = (rho + r) - d;
        let want = 2.0 * (delta * (2.0 * r - delta) / (4.0 * d * rho)).sqrt().asin();
        let Ok(CircleRoots::Certified(found)) =
            conic_quadric_roots(&circle(rho), -1.0, 1.0, &sphere([d, 0.0, 0.0], r), band).unwrap()
        else {
            panic!("δ = {delta:e}: the small sphere crosses the circle twice");
        };
        let ts: [_; 2] = found.roots().try_into().unwrap();
        for t in ts {
            let off = rho * (t.abs() - want).abs();
            assert!(
                off <= band.zero(),
                "δ = {delta:e}: root ±{t} is {off:e} of arc off the closed form ±{want}"
            );
        }
    }
}

/// A circle of radius `rho` about `c` in the frame `(n, u)`, as
/// stored — orthonormal or not.
fn framed(c: [f64; 3], n: [f64; 3], u: [f64; 3], rho: f64) -> geom::Curve3<f64> {
    geom::Curve3::circle(
        Point3::from_array(c),
        Vec3::new(n[0], n[1], n[2]),
        geom_core::Size::fixture(rho),
        Vec3::new(u[0], u[1], u[2]),
    )
}

/// The root slack's terms as the door charges them (module docs of
/// `circle_roots`, "root slack"), each in metres of arc: the near
/// extreme's error over the slope, the far extreme's share, the
/// phase's error, the angle arithmetic's. Restated here only to pose
/// the pin rows below, each of which sets its band between the slack
/// with and without one term.
struct SlackTerms {
    near: f64,
    far_share: f64,
    phase: f64,
    angle: f64,
    noise: f64,
    lo: f64,
    hi: f64,
}

impl SlackTerms {
    fn of(c: [f64; 3], n: [f64; 3], u: [f64; 3], rho: f64, sc: [f64; 3], r: f64) -> Self {
        let h = crate::circle_sphere_harmonic(
            &geom::Circle::new(
                geom::Frame::new(
                    Point3::from_array(c),
                    Vec3::new(n[0], n[1], n[2]),
                    Vec3::new(u[0], u[1], u[2]),
                ),
                geom_core::Size::fixture(rho),
            ),
            Point3::from_array(sc),
            r,
        );
        let (lo, hi) = (
            h.lo.with_charge(h.frame_error),
            h.hi.with_charge(h.frame_error),
        );
        let (lo_n, hi_n) = (lo.error, hi.error);
        let (swing, slope) = (hi.value - lo.value, (-lo.value * hi.value).max(0.0).sqrt());
        let (near, far) = if lo.value.abs() <= hi.value.abs() {
            (hi.value * lo_n, -lo.value * hi_n)
        } else {
            (-lo.value * hi_n, hi.value * lo_n)
        };
        Self {
            near: rho * near / swing / slope,
            far_share: rho * far / swing / slope,
            phase: rho * h.phase_error / h.e_u.hypot(h.e_v),
            angle: rho * geom_core::rounding_charge(core::f64::consts::TAU),
            noise: lo_n.max(hi_n),
            lo: lo.value,
            hi: hi.value,
        }
    }

    fn full(&self) -> f64 {
        self.near + self.far_share + self.phase + self.angle
    }
}

/// **Each term of the root slack decides a pose.** For each term,
/// a pose where it is a real share of the slack, and a band whose
/// zero sits just above the slack WITHOUT it: the full slack then
/// lies in the band's gap and the door refuses, where a slack that
/// dropped the term would read zero and certify. Each term is a
/// first-order error the root really carries (`circle_roots` module
/// docs): the far extreme's share of the residual's error at the
/// root, the phase's error, and the angle arithmetic's own rounding,
/// which a review measured exceeding the rest of the slack on one
/// generic pose in three thousand. The premises are asserted, so a
/// pose that stops isolating its term fails as itself.
#[test]
fn each_term_of_the_root_slack_decides_a_pose() {
    let tilted = Vec3::new(1.0, 2.0, 2.0).normalize();
    let tilted_u = tilted.cross(Vec3::new(1.0, 0.0, 0.0)).normalize();
    let (tn, tu) = (
        [tilted.x, tilted.y, tilted.z],
        [tilted_u.x, tilted_u.y, tilted_u.z],
    );
    let at = |o: [f64; 3], s: f64, a: [f64; 3], b: f64, c: [f64; 3]| -> [f64; 3] {
        core::array::from_fn(|i| o[i] + s * a[i] + b * c[i])
    };
    let v = tilted.cross(tilted_u);
    let tv = [v.x, v.y, v.z];
    type Pose = ([f64; 3], [f64; 3], [f64; 3], f64, [f64; 3], f64);
    type Term = fn(&SlackTerms) -> f64;
    let poses: [(&str, Pose, Term); 3] = [
        (
            "the angle arithmetic",
            (
                [0.0; 3],
                [0.0, 0.0, 1.0],
                [1.0, 0.0, 0.0],
                1.0,
                [1.0 + R - 2f64.powi(-10), 0.0, 0.0],
                R,
            ),
            |t| t.angle,
        ),
        (
            "the far extreme's share",
            (
                [0.2, -0.1, 0.3],
                tn,
                tu,
                1.0,
                at([0.2, -0.1, 0.3], -1.2, tu, 0.3, tn),
                1.59,
            ),
            |t| t.far_share,
        ),
        (
            "the phase",
            (
                [0.2, -0.1, 0.3],
                tn,
                tu,
                10.0,
                at(at([0.2, -0.1, 0.3], -0.4, tu, 0.0, tv), 0.0, tu, -5.0, tn),
                11.0,
            ),
            |t| t.phase,
        ),
    ];
    for (label, (c, n, u, rho, sc, r), term) in poses {
        let t = SlackTerms::of(c, n, u, rho, sc, r);
        let (full, share) = (t.full(), term(&t));
        let zero = (full - share) * (1.0 + 1e-9);
        assert!(
            share > 1e-3 * full && full <= 10.0 * zero,
            "{label}: the term is a share of the slack: {share:e} of {full:e}"
        );
        assert!(
            t.noise <= zero && t.lo.abs() >= 10.0 * zero && t.hi.abs() >= 10.0 * zero,
            "{label}: the pose reaches the slack (noise {:e}, extremes {:e}, {:e}, zero {zero:e})",
            t.noise,
            t.lo,
            t.hi
        );
        let got = conic_quadric_roots(
            &framed(c, n, u, rho),
            -4.0,
            4.0,
            &sphere(sc, r),
            Band::new(zero, 10.0 * zero).unwrap(),
        )
        .unwrap();
        assert!(
            got.is_err(),
            "{label}: the slack with this term lies in the gap, so the door refuses, got {got:?}"
        );
    }
}

/// The interval lane: every root enclosure contains the oracle's
/// root, found by bisecting the distance to the sphere.
#[test]
fn the_interval_lane_encloses_the_oracle_roots() {
    let (c, r) = ([0.8, 0.6, 0.3], 0.5);
    let got = conic_quadric_roots::<Interval>(
        &circle(1.0),
        Interval::from_f64(-1.0),
        Interval::from_f64(4.0),
        &sphere(c, r),
        band(),
    )
    .unwrap();
    let Ok(CircleRoots::Certified(found)) = got else {
        panic!("interval lane: expected two roots, got {got:?}");
    };
    let ts: [_; 2] = found.roots().try_into().unwrap();
    // The f64 sign changes over the arc, each bisected to the bit.
    let f = |t: f64| off_sphere(t, c, r);
    let mut want = Vec::new();
    let steps = 4000;
    for k in 0..steps {
        let (mut a, mut b) = (
            -1.0 + 5.0 * f64::from(k) / f64::from(steps),
            -1.0 + 5.0 * f64::from(k + 1) / f64::from(steps),
        );
        if f(a).signum() == f(b).signum() {
            continue;
        }
        for _ in 0..80 {
            let m = (a + b) / 2.0;
            if f(m).signum() == f(a).signum() {
                a = m;
            } else {
                b = m;
            }
        }
        want.push((a + b) / 2.0);
    }
    assert_eq!(want.len(), 2, "the oracle finds two roots");
    for w in want {
        assert!(
            ts.iter()
                .any(|t| t.lo() - 1e-12 <= w && w <= t.hi() + 1e-12 && t.hi() - t.lo() < 1e-9),
            "oracle root {w} in no tight enclosure {ts:?}"
        );
    }
}

/// The line sibling, through the same door the ray lane uses, its
/// roots in metres along the unit direction. (A non-unit direction, whose
/// roots were in its own parameter, is no line's since a line's
/// direction became a `UnitVec3`.)
#[test]
fn a_line_through_a_sphere_has_two_roots_on_it_and_a_clear_one_misses() {
    use crate::curve_face::line_quadric::{About, WallRoots, line_sphere_roots};
    let (c, r) = (Point3::new(0.0, 0.0, -0.5), 0.3);
    let q = Point3::new(0.06, 0.0, -0.92);
    for d in [Vec3::new(0.0, 0.0, 1.0)] {
        let WallRoots::Two(ts, _) = line_sphere_roots(
            geom::Line {
                origin: q,
                dir: geom::stated_direction(d),
            },
            c,
            r,
            band(),
            About::Start,
        )
        .unwrap() else {
            panic!("the line along {d:?} crosses the sphere");
        };
        for t in ts {
            assert!(
                (((q + d * t) - c).norm() - r).abs() < 1e-12,
                "root {t} along {d:?} on the sphere"
            );
        }
        assert!(matches!(
            line_sphere_roots(
                geom::Line {
                    origin: Point3::new(0.5, 0.0, 0.0),
                    dir: geom::stated_direction(d)
                },
                c,
                r,
                band(),
                About::Start
            )
            .unwrap(),
            WallRoots::Miss
        ));
        assert!(matches!(
            line_sphere_roots(
                geom::Line {
                    origin: Point3::new(0.3, 0.0, 0.0),
                    dir: geom::stated_direction(d)
                },
                c,
                r,
                band(),
                About::Start
            )
            .unwrap(),
            WallRoots::Tangent
        ));
    }
}

/// **A round ellipse grazing a sphere is answered, its roots the
/// truth's.** A centre-held ellipse of equal semi-axes `8.58` m whose
/// arc dips `6.8e-8` m into a unit sphere (a review's witness, at
/// ε 1e-9): its second harmonic is zero to rounding, so the door reads
/// the first-harmonic lane, whose meter reads the first degree's
/// extremes with their own propagated bounds and the remainder. Red
/// where the extremes are charged a flat chain beside the coefficients'
/// bounds that already hold it (the meter then refuses): two roots, each
/// within the zero band of the exact oracle's.
#[test]
fn a_round_ellipse_grazing_a_sphere_is_answered_at_the_truths_roots() {
    let band = Band::new(1e-9, 1e-8).unwrap();
    let (rho, depth) = (8.579_311_315_937_524, -6.848_492_762_902_455e-8);
    let (g, b) = (5.903_539_080_508_739_5_f64, 4.437_973_931_556_781_f64);
    let (on, normal) = (Point3::new(1.0, 0.0, 0.0), Vec3::new(1.0, 0.0, 0.0));
    let ((gs, gc), (bs, bc)) = (Real::sin_cos(g), Real::sin_cos(b));
    let tangent = Vec3::new(0.0, gc, gs);
    let toward = (normal * bc + normal.cross(tangent) * bs).normalize();
    let (at, axis) = (on + normal * depth, toward.cross(tangent).normalize());
    let size = geom_core::Size::fixture(rho);
    let c = geom::Curve3::Ellipse(geom::Ellipse::new(
        geom::Frame::new(at - toward * rho, axis, toward),
        size,
        size,
    ));
    let s = sphere([0.0; 3], 1.0);
    let truth = crate::curve_face::conic_oracle::exact::truth(&c, &s);
    let got = conic_quadric_roots(&c, -1.0, 1.0, &s, band);
    let Ok(Ok(CircleRoots::Certified(found))) = got else {
        panic!("the graze is answered: {got:?}");
    };
    assert_eq!(found.count(), 2, "two roots: {:?}", found.roots());
    for &t in found.roots() {
        let near = truth
            .roots
            .iter()
            .map(|&r| geom::separation(r, t) * rho)
            .fold(f64::INFINITY, f64::min);
        assert!(
            near <= band.zero(),
            "root {t} stands {near:e} m from the truth's {:?}",
            truth.roots
        );
    }
}

/// **A round ellipse held at its arc places its zero-lane roots at the
/// truth's to the arc's own scale.** Held at its seam vertex on an
/// axis-aligned frame, `a = 30` and `1e3`, against spheres beside the
/// anchor (five depths and radii, ε 1e-9, 1e-12): every certified root
/// lies within `1e-14 m` of the exact oracle's, which reads its roots
/// about the derived centre and so to about `7e-15 m` at `a = 30` (a
/// 70-digit oracle puts them `1e-17` to `1e-15 m` from the truth). Red
/// where the zero lane's first degree is re-based through the semi-axes'
/// squares (the roots then land `2.6e-14` to `1.1e-13 m` off at `a = 30`).
#[test]
fn an_arc_held_round_ellipses_roots_land_at_the_truths() {
    let s0 = Point3::new(0.5, -0.25, 0.125);
    let (xh, zh) = (Vec3::new(1.0, 0.0, 0.0), Vec3::new(0.0, 0.0, 1.0));
    let mut certified = 0;
    for a in [30.0, 1e3] {
        let size = geom_core::Size::fixture(a);
        let c = geom::Curve3::Ellipse(geom::Ellipse::anchored(s0, zh, xh, size, size));
        for (delta, r) in [
            (0.3, 1.0),
            (1e-3, 1.0),
            (0.05, 0.25),
            (1e-6, 1.0),
            (0.7, 2.0),
        ] {
            let o = s0 + Vec3::new(-(r - delta), 0.2 * r, 0.1 * r);
            let s = sphere([o.x, o.y, o.z], r);
            let truth = crate::curve_face::conic_oracle::exact::truth(&c, &s);
            let w = (4.0 * r / a).min(1.0);
            for eps in [1e-9, 1e-12] {
                let band = Band::new(eps, 10.0 * eps).unwrap();
                let Ok(Ok(CircleRoots::Certified(found))) =
                    conic_quadric_roots(&c, -w, w, &s, band)
                else {
                    continue;
                };
                for &t in found.roots() {
                    let near = truth
                        .roots
                        .iter()
                        .map(|&q| geom::separation(q, t) * a)
                        .fold(f64::INFINITY, f64::min);
                    assert!(
                        near <= 1e-14,
                        "a {a}, δ {delta}, r {r}, ε {eps}: root {t} stands {near:e} m off the truth's"
                    );
                    certified += 1;
                }
            }
        }
    }
    assert!(certified >= 4, "the poses certify ({certified} roots)");
}
