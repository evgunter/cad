//! **The ellipse × torus root door**: the certified crossings of an
//! ELLIPSE carrier with a torus. Like the conic × quadric door
//! ([`super::conic_quadric`]) it
//! owns no root machinery: it reads the
//! residual's polynomial along the conic from its one home and hands it
//! to the shared
//! certified subdivision ([`super::circle_roots`]), whose answer it gives.
//!
//! # Against a torus, the residual is of degree four
//!
//! The torus's implicit `F = (S + R² − r²)² − 4R²(S − h²)` has
//! `S = |C − c|²` of degree two along an ellipse (on a circle its second
//! harmonic vanishes) and `h = (C − c)·â` of degree one, so `F` is a
//! polynomial of degree FOUR along the conic, formed by the polynomial's
//! products about the point the conic stores — an octic in the tangent
//! half-angle, up to eight crossings per turn
//! ([`crate::ConicTorusForm`]). No half-angle ladder runs: its
//! octic has no certified solver, and the quartic ladder's only part in
//! the degree-2 doors is its escalations. The shared certified
//! subdivision answers alone ([`crate::half_angle::certified_subdivision`],
//! at degree four), under the `ellipse_torus_sub_*` rows, with the
//! circle × torus door's metering: `F` and its derivatives read at the
//! carrier point with the bound that holds there
//! ([`crate::conic_torus_jet`]), `|F⁗|` bounded by the form over the turn,
//! read in residual metres through the floor
//! `2r(R² − r²)` on `|F|` per metre of residual. Its answers are
//! `Certified` or `Miss`, or a refusal: an [`Unsettled`](crate::roots::Unsettled) limit,
//! or an escalation where a sign the walk reads is in the band's gap (at
//! an enclosure scalar, the residual's sign at a root's bisection under
//! `ellipse_torus_sub_side`, its enclosure wider than the zero band).
//!
//! **Every root's slack is charged from the computation's own running
//! bound** (`ellipse_torus_root_slack`): the residual at the root,
//! evaluated with a first-order bound on its rounding
//! ([`crate::conic_torus_residual`]), plus its own magnitude, over
//! the residual's least slope near the root — `F`'s least slope over the
//! smaller of the carrier's and the surface's ceilings on `|F|` per
//! metre of residual — at the carrier's top speed, must be definitely
//! inside the band ([`crate::half_angle::RootSlack`]). A shallow
//! crossing whose root the representation cannot place refuses
//! [`Unsettled::Meter`](crate::roots::Unsettled::Meter) there.
//!
//! A piece is read CLEAR in residual metres through the surface's
//! ceiling `2r((2R + 2r)² + 3r²)`, capped at `r/2` — the bound
//! `|res| ≥ min(r/2, |F| / f_surface)` holds everywhere — so a carrier
//! within the band of the torus never reads clear.

use geom_core::{Band, Decide};

#[cfg(test)]
use super::circle_roots::{CircleRoots, DoorRefusal};
use crate::half_angle::{
    Local, RootSlack, SubdivisionFrame, SubdivisionRows, Terms, certified_subdivision_past,
};
#[cfg(test)]
use crate::roots::Unsettled;
/// The torus arm's subdivision rows (module docs).
const TORUS_ROWS: SubdivisionRows = crate::rows::ELLIPSE_TORUS;

/// The certified crossings of the `carrier` ellipse with the `surface`
/// torus, reported within `π` of the midpoint of `[t0, t1]` (module
/// docs): the door rows' reading, a test reader since the sweep reads
/// [`super::cross()`].
///
/// # Errors
///
/// [`DoorRefusal::Invariant`] when `carrier` is not an
/// ellipse or `surface` not a torus — the caller dispatched on those
/// kinds, so a mismatch is a desync, never an answer.
/// The subdivision's sign in band is [`DoorRefusal::Escalated`], its
/// fault is the kernel's, and its limit is the inner [`Unsettled`].
#[cfg(test)]
pub fn ellipse_torus_roots<T: crate::ScalarLanes>(
    carrier: &geom::Curve3<T>,
    t0: T,
    t1: T,
    surface: &geom::Surface<T>,
    band: Band,
) -> Result<Result<CircleRoots<T>, Unsettled>, DoorRefusal> {
    if !matches!(
        (carrier, surface),
        (geom::Curve3::Ellipse(..), geom::Surface::Torus { .. })
    ) {
        return Err(DoorRefusal::Invariant(
            "the ellipse × torus root door was handed a carrier that is not an ellipse or \
                   a surface that is not a torus",
        ));
    }
    super::circle_torus::torus_wrapper(carrier, (t0, t1), surface, band)
}

/// The torus arm's root-slack row.
const TORUS_ROOT_SLACK: &str = "ellipse_torus_root_slack";

/// The ellipse's walk (module docs), its clear margin read through the
/// ring's `floor` on `|F|` per metre, its root-slack meter under
/// [`TORUS_ROOT_SLACK`].
/// The meter's ceiling on `|F| / |res|` is the smaller of the carrier's
/// and the surface's ([`crate::ConicTorusForm`]): a root it
/// meters reads ON the surface.
pub(super) fn torus_walk<T: Decide>(
    conic: &dyn geom::Conic<T>,
    torus: (geom_core::Point3<T>, geom_core::UnitVec3<T>, T, T),
    (t0, t1): (T, T),
    surface: &geom::Surface<T>,
    floor: T,
    band: Band,
) -> Result<super::cross::Walked<T>, &'static str> {
    torus_walk_metered(
        conic,
        torus,
        (t0, t1),
        surface,
        floor,
        Some(TORUS_ROOT_SLACK),
        band,
    )
}

/// [`torus_walk`], its root-slack meter under `slack` (`None` only in
/// this module's rows, which show the meter is what decides).
fn torus_walk_metered<T: Decide>(
    conic: &dyn geom::Conic<T>,
    torus: (geom_core::Point3<T>, geom_core::UnitVec3<T>, T, T),
    (t0, t1): (T, T),
    surface: &geom::Surface<T>,
    floor: T,
    slack: Option<&'static str>,
    band: Band,
) -> Result<super::cross::Walked<T>, &'static str> {
    let (center, axis, major_radius, minor_radius) = torus;
    let line = geom::Line {
        origin: center,
        dir: axis,
    };
    let h = crate::conic_torus_form(conic, line, major_radius, minor_radius);
    let placed =
        |theta: T| crate::conic_torus_residual(conic, line, major_radius, minor_radius, theta);
    let meter = slack.map(|row| RootSlack {
        row,
        residual: &placed,
        f_per_metre_hi: h.f_per_metre_hi.min(h.f_per_metre_surface),
    });
    // `F` read at the point (the circle × torus door's module docs, "The
    // harmonics' noise, and the jet"), its `|F⁗|` the form's over the turn.
    let jet = |theta| crate::conic_torus_jet(conic, line, major_radius, minor_radius, theta);
    super::cross::Walked::of_walk(
        (t0, t1),
        certified_subdivision_past(
            Terms::Local(Local {
                at: &jet,
                fourth: h.f.fourth_bound(),
                degree: 4,
            }),
            &|theta| crate::implicit_residual(surface, conic.point_at(theta)),
            &SubdivisionFrame {
                t0,
                t1,
                speed_hi: conic.speed_hi(),
                f_per_metre: floor,
                f_per_metre_hi: h.f_per_metre_surface,
                residual_reach: Some(minor_radius / T::from_f64(2.0)),
            },
            &TORUS_ROWS,
            meter.as_ref(),
            band,
        ),
    )
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    //! Each pose is checked against the geometry, not the door's own
    //! algebra: a certified root must put the carrier ON the surface, and
    //! its count must be the count of sign changes of the true distance
    //! along the carrier, each bisected to the bit.

    use core::f64::consts::{PI, TAU};

    use super::*;
    use crate::curve_face::conic_oracle::{self, distance, ellipse, oracle};
    use geom_core::{Point3, Tol, Vec3};

    fn band() -> Band {
        Band::linear(Tol::witness()).unwrap()
    }

    fn torus(c: [f64; 3], axis: [f64; 3], big: f64, small: f64) -> geom::Surface<f64> {
        crate::curve_face::conic_oracle::torus(
            Point3::from_array(c),
            Vec3::from_array(axis),
            big,
            small,
            geom_core::Tol::witness(),
        )
    }

    fn door(
        e: &geom::Curve3<f64>,
        s: &geom::Surface<f64>,
        t0: f64,
        t1: f64,
    ) -> Result<CircleRoots<f64>, Unsettled> {
        ellipse_torus_roots(e, t0, t1, s, band()).unwrap()
    }

    fn assert_matches_oracle(
        label: &str,
        e: &geom::Curve3<f64>,
        s: &geom::Surface<f64>,
        t0: f64,
        want: usize,
    ) {
        conic_oracle::assert_matches_oracle(label, (e, s), t0, want, door);
    }

    /// **Against a torus, up to eight crossings, certified wherever the
    /// band can place them.** The residual is of degree four: an ellipse
    /// in the torus's equatorial plane, centred on its axis, with
    /// semi-axes `0.53` and `0.5` against a tube of radius `0.01` about
    /// the core circle of radius `0.515`, enters and leaves the tube in
    /// each quadrant — eight crossings, which no degree-2 residual has.
    /// Moved off the axis it crosses six or four times; tilted and offset,
    /// two or four. At several arcs, against the true distance:
    ///
    /// - the answer is never a `Miss`, and a certified one has the true
    ///   count, every root on the torus and at its true crossing;
    /// - it MUST be certified where the band resolves the pose: where the
    ///   door's own noise in metres of residual (its form's rounding
    ///   charge over the floor on `|F|/|res|`), carried along the arc at
    ///   the least true crossing slope, is two orders inside the zero
    ///   band. Past that (the off-axis pose at ε 1e-12, whose noise places
    ///   a root only to ~5e-12 m) an `Unsettled` refusal is the honest answer.
    #[test]
    fn torus_crossings_match_the_true_distance() {
        let flat = ellipse([0.0; 3], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0], 0.53, 0.5);
        let tilted = ellipse([0.1, 0.2, 0.0], [0.3, -0.2, 1.0], [1.0, 1.0, 0.0], 0.8, 0.5);
        let poses = [
            (
                "flat × ring",
                &flat,
                torus([0.0; 3], [0.0, 0.0, 1.0], 0.515, 0.01),
                8,
            ),
            (
                "flat × ring, off the axis",
                &flat,
                torus([0.012, 0.0, 0.0], [0.0, 0.0, 1.0], 0.515, 0.01),
                6,
            ),
            (
                "flat × ring, raised",
                &flat,
                torus([0.0, 0.0, 0.007], [0.0, 0.0, 1.0], 0.515, 0.01),
                8,
            ),
            (
                "tilted × a torus through it",
                &tilted,
                torus([0.9, 0.2, 0.0], [0.0, 1.0, 0.2], 0.3, 0.1),
                2,
            ),
            (
                "tilted × a fat torus about it",
                &tilted,
                torus([0.1, 0.2, 0.0], [0.0, 0.0, 1.0], 0.6, 0.12),
                4,
            ),
        ];
        let band = band();
        for t0 in [0.0, 1.7, -2.9] {
            for (label, e, s, want) in &poses {
                let mid = t0 + 0.5;
                let truth = oracle(e, s, mid - PI, mid + PI);
                assert_eq!(truth.len(), *want, "{label}: the pose's own crossings");
                // The door's noise in residual metres, and the least slope
                // of the true distance per metre of arc at a crossing.
                let geom::Surface::Torus { frame, ring, .. } = *s else {
                    unreachable!("a torus")
                };
                let major_radius = ring.major_radius();
                let minor_radius = ring.minor_radius();
                let (center, axis) = (frame.origin(), frame.axis());
                let conic = e.conic().unwrap();
                let h = crate::conic_torus_form(
                    &conic,
                    geom::Line {
                        origin: center,
                        dir: geom::stated_direction(axis),
                    },
                    major_radius,
                    minor_radius,
                );
                let noise = h.f.noise()
                    / crate::ring_floor(
                        geom::RingTorus::new(major_radius, minor_radius, band).unwrap(),
                    );
                let slope = truth
                    .iter()
                    .map(|&r| {
                        let d = 1e-7;
                        let rise = distance(s, e.eval(r + d)) - distance(s, e.eval(r - d));
                        (rise / (2.0 * d * geom::carrier_speed::speed_at_any(e, r))).abs()
                    })
                    .fold(f64::INFINITY, f64::min);
                let resolvable = 100.0 * noise / slope <= band.zero();
                match ellipse_torus_roots(e, t0, t0 + 1.0, s, band).unwrap() {
                    Ok(CircleRoots::Certified(_)) => {
                        assert_matches_oracle(label, e, s, t0, *want);
                    }
                    Err(_) if !resolvable => {}
                    other => panic!(
                        "{label} at {t0}: {other:?} where the band places a root to {:e} m",
                        noise / slope
                    ),
                }
            }
        }
    }

    /// An ellipse clear of a torus — inside its tube, through its hole,
    /// beside it — is a certified `Miss`.
    #[test]
    fn a_carrier_clear_of_a_torus_is_a_miss() {
        let flat = ellipse([0.0; 3], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0], 0.53, 0.5);
        for (label, s) in [
            (
                "inside the tube",
                torus([0.0; 3], [0.0, 0.0, 1.0], 0.515, 0.03),
            ),
            (
                "through the hole",
                torus([0.0, 0.0, 0.2], [0.0, 0.0, 1.0], 0.25, 0.1),
            ),
            (
                "beside it",
                torus([2.0, 0.0, 0.0], [0.0, 1.0, 0.0], 0.4, 0.2),
            ),
            (
                "round it",
                torus([0.0, 0.0, 0.1], [0.1, 0.0, 1.0], 1.0, 0.3),
            ),
        ] {
            assert!(
                matches!(door(&flat, &s, 0.0, TAU), Ok(CircleRoots::Miss)),
                "{label}: got {:?}",
                door(&flat, &s, 0.0, TAU)
            );
            assert!(
                oracle(&flat, &s, 0.0, TAU).is_empty(),
                "{label}: the oracle agrees"
            );
        }
    }

    /// A carrier that is not an ellipse, or a surface that is not a
    /// torus, is a dispatch desync.
    #[test]
    fn a_wrong_kind_is_a_desync() {
        let circle = geom::Curve3::circle(
            Point3::new(0.0, 0.0, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
            geom_core::Size::fixture(1.0),
            Vec3::new(1.0, 0.0, 0.0),
        );
        let ring = torus([0.0; 3], [0.0, 0.0, 1.0], 0.515, 0.01);
        let e = ellipse([0.0; 3], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0], 1.0, 0.5);
        let ball = geom::Surface::Sphere {
            frame: geom::Frame::new(
                Point3::new(0.0, 0.0, 0.0),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
            radius: geom::Radius::fixture(0.5, geom_core::Tol::witness()),
        };
        for (carrier, surface) in [(&circle, &ring), (&e, &ball)] {
            let got = ellipse_torus_roots(carrier, 0.0, 1.0, surface, band());
            assert!(
                matches!(got, Err(DoorRefusal::Invariant(_))),
                "a wrong kind refuses as a kernel invariant, got {got:?}"
            );
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod torus_rows {
    //! The torus arm against the geometry: random ellipses against random
    //! tori in four families — posed through the carrier (crossings),
    //! grazing it by a few bands either side of zero (near-tangent), the
    //! same carried a kilometre out (far-out), and at millimetre scale.

    use core::f64::consts::{PI, TAU};
    use std::fmt::Write as _;

    use super::*;
    use crate::curve_face::circle_roots::door_answer;
    use crate::curve_face::conic_oracle::{distance, exact, unit};
    use geom_core::{Point3, Vec3};
    use test_utils::fuzz;

    /// A door's answer for a row ([`door_answer`]).
    type Answer = Result<CircleRoots<f64>, Option<Unsettled>>;

    /// The families a pose is drawn from.
    const FAMILIES: [&str; 4] = ["crossing", "graze", "far-out", "millimetre"];

    /// One pose of family `family` at band zero `eps`: the carrier, the
    /// torus and the arc.
    fn pose(
        rng: &mut fuzz::Rng,
        family: usize,
        eps: f64,
    ) -> (geom::Curve3<f64>, geom::Surface<f64>, f64, f64) {
        let scale = if family == 3 { 1e-3 } else { 1.0 };
        let out = if family == 2 {
            Vec3::new(
                rng.range(-1e3, 1e3),
                rng.range(-1e3, 1e3),
                rng.range(-1e3, 1e3),
            )
        } else {
            Vec3::new(0.0, 0.0, 0.0)
        };
        let n = unit(|lo, hi| rng.range(lo, hi));
        let u = unit(|lo, hi| rng.range(lo, hi));
        let big = scale * rng.range(0.1, 2.0);
        let small = big / rng.range(1.0, 20.0);
        let (major, minor) = if rng.below(2) == 0 {
            (big, small)
        } else {
            (small, big)
        };
        let center = Point3::new(0.0, 0.0, 0.0) + out;
        let e = geom::Curve3::Ellipse(geom::Ellipse::new(
            geom::Frame::new(center, n, (u - n * u.dot(n)).normalize()),
            geom_core::Size::fixture(major),
            geom_core::Size::fixture(minor),
        ));
        let theta = rng.range(0.0, TAU);
        let p = e.eval(theta);
        let tangent = e.deriv(theta).normalize();
        let tube = scale * rng.range(0.02, 0.5);
        let ring = tube * rng.range(1.2, 6.0);
        // A direction off the carrier at `p`, square to its tangent: the
        // tube's near point lies along it, `gap` from `p` — a few bands
        // either side of zero on a graze, a crossing's depth otherwise.
        let off = {
            let w = unit(|lo, hi| rng.range(lo, hi));
            (w - tangent * w.dot(tangent)).normalize()
        };
        let gap = if family == 1 {
            eps * rng.range(-40.0, 40.0)
        } else {
            -tube * rng.range(0.0, 1.0)
        };
        let core = p + off * (tube + gap);
        // The core circle passes through `core` square to `off` there.
        let along = {
            let w = unit(|lo, hi| rng.range(lo, hi));
            (w - off * w.dot(off)).normalize()
        };
        let axis = {
            let w = unit(|lo, hi| rng.range(lo, hi));
            let w = w - along * w.dot(along);
            w.normalize()
        };
        let to_hub = axis.cross(along).normalize();
        let s = crate::curve_face::conic_oracle::torus(
            core + to_hub * ring,
            axis,
            ring,
            tube,
            geom_core::Tol::witness(),
        );
        let t0 = rng.range(0.0, TAU);
        let t1 = t0 + rng.range(0.1, TAU);
        (e, s, t0, t1)
    }

    /// The arc length along `e` from `t` to the nearest of the true
    /// `roots`, round the turn.
    fn arc_off(e: &geom::Curve3<f64>, t: f64, roots: &[f64]) -> f64 {
        roots
            .iter()
            .map(|&r| {
                ((t - r + PI).rem_euclid(TAU) - PI).abs() * geom::carrier_speed::speed_at_any(e, r)
            })
            .fold(f64::INFINITY, f64::min)
    }

    /// **Every certified answer is exactly true of the geometry**, at
    /// three bands, over every family, against the exact oracle
    /// ([`exact::truth`]), which places every true crossing round the turn,
    /// a graze pair however close included:
    ///
    /// - a certified count is the TRUE count on the drawn arc (each pose
    ///   is judged on its arc alone, one whose end stands in band set
    ///   aside: `conic_oracle::arc_truth`);
    /// - every certified root lies on the torus (its true distance inside
    ///   the zero band) and, as arc length, within the zero band of a true
    ///   crossing;
    /// - a `Miss` has no true crossing on the arc and comes no nearer than
    ///   `Kε` there in the residual the band classifies.
    ///
    /// The counts per answer are printed. The 40-digit check of the same
    /// families is [`dump_for_the_mpmath_oracle`]; the slack meter's
    /// calibration is pinned by [`the_slack_meter_charges_every_term`].
    #[test]
    fn certified_torus_answers_hold_against_the_true_distance() {
        let mut rng = fuzz::start("ellipse_torus::certified_torus_answers_hold");
        for eps in [1e-6, 1e-9, 1e-12] {
            let band = Band::new(eps, 10.0 * eps).unwrap();
            for (family, name) in FAMILIES.iter().enumerate() {
                let (mut certified, mut misses, mut uncertain) = (0, 0, 0);
                for i in 0..fuzz::scaled(120) {
                    let (e, s, t0, t1) = pose(&mut rng, family, eps);
                    // The door's test reader, and beside it the production
                    // reading (`cross`), each judged the same way.
                    let read = [
                        door_answer(ellipse_torus_roots(&e, t0, t1, &s, band)),
                        crate::curve_face::conic_oracle::cross_reading(&e, (t0, t1), &s, band)
                            .as_door()
                            .map_err(Some),
                    ];
                    let truth = exact::truth(&e, &s);
                    let label = format!(
                        "ε {eps}, {name} {i}: {e:?} against {s:?} on [{t0}, {t1}] — {}",
                        fuzz::replay()
                    );
                    // Judged on the arc alone; an arc whose end stands in
                    // band is the end's to read, and is set aside.
                    let on_arc = crate::curve_face::conic_oracle::arc_truth(
                        |t| crate::implicit_residual(&s, e.eval(t)),
                        (t0, t1),
                        &truth.roots,
                        10.0 * eps,
                    );
                    if on_arc.at_an_end {
                        continue;
                    }
                    for found in read {
                        match found {
                            Ok(CircleRoots::Certified(found)) => {
                                let (count, thetas) = (found.count(), found.roots());
                                certified += 1;
                                let placed = thetas[..count]
                                    .iter()
                                    .filter(|&&t| {
                                        crate::curve_face::conic_oracle::on_arc((t0, t1), t)
                                    })
                                    .count();
                                assert_eq!(
                                    placed,
                                    on_arc.roots.len(),
                                    "{label}: certified {count}, {:?} on the arc",
                                    on_arc.roots
                                );
                                for &t in &thetas[..count] {
                                    let off = distance(&s, e.eval(t)).abs();
                                    assert!(
                                        off <= eps,
                                        "{label}: root {t} lies {off} off the torus"
                                    );
                                    let arc = arc_off(&e, t, &truth.roots);
                                    assert!(
                                        arc <= eps,
                                        "{label}: root {t} is {arc:e} m of arc from a true crossing \
                                     ({:?})",
                                        truth.roots
                                    );
                                }
                            }
                            Ok(CircleRoots::Miss) => {
                                misses += 1;
                                assert!(
                                    on_arc.roots.is_empty() && on_arc.least >= 10.0 * eps,
                                    "{label}: a Miss {} from the torus, crossings {:?}",
                                    on_arc.least,
                                    on_arc.roots
                                );
                            }
                            Err(_) => uncertain += 1,
                            other => panic!("{label}: {other:?}"),
                        }
                    }
                }
                println!(
                    "ε {eps}, {name}: {certified} certified, {misses} misses, {uncertain} uncertain"
                );
            }
        }
    }

    /// An ellipse centred at the origin (normal `n`, `u_ref` `u`,
    /// semi-axes `semi`), a torus (`hub`, `t_axis`, radii `R` and `r`),
    /// and an arc.
    struct Pose {
        n: [f64; 3],
        u: [f64; 3],
        semi: [f64; 2],
        hub: [f64; 3],
        t_axis: [f64; 3],
        radii: [f64; 2],
        arc: [f64; 2],
    }

    impl Pose {
        fn build(&self) -> (geom::Curve3<f64>, geom::Surface<f64>) {
            // The pose's stated bits where they are a frame already, which
            // its oracle reads; squared where not.
            let (o, n, u) = (
                Point3::new(0.0, 0.0, 0.0),
                Vec3::from_array(self.n),
                Vec3::from_array(self.u),
            );
            let e = geom::Curve3::Ellipse(geom::Ellipse::new(
                geom::Frame::admitted(o, n, u).unwrap_or_else(|| geom::Frame::new(o, n, u)),
                geom_core::Size::fixture(self.semi[0]),
                geom_core::Size::fixture(self.semi[1]),
            ));
            let s = crate::curve_face::conic_oracle::torus(
                Point3::from_array(self.hub),
                Vec3::from_array(self.t_axis),
                self.radii[0],
                self.radii[1],
                geom_core::Tol::witness(),
            );
            (e, s)
        }

        /// The door's answer, and the walk's with no slack meter.
        fn answers(&self, band: Band) -> (Answer, Answer) {
            let (e, s) = self.build();
            let conic = e.conic().unwrap();
            let torus = (
                Point3::from_array(self.hub),
                geom_core::UnitVec3::squared(Vec3::from_array(self.t_axis)),
                self.radii[0],
                self.radii[1],
            );
            let [t0, t1] = self.arc;
            (
                door_answer(ellipse_torus_roots(&e, t0, t1, &s, band)),
                door_answer(
                    torus_walk_metered(
                        &conic,
                        torus,
                        (t0, t1),
                        &s,
                        crate::implicit::ring_floor_of(torus.2, torus.3),
                        None,
                        band,
                    )
                    .map_err(DoorRefusal::Invariant)
                    .and_then(|walked| {
                        crate::curve_face::circle_roots::door_shape(
                            &crate::curve_pair::Span::new(&e, (t0, t1)),
                            &walked,
                            band,
                        )
                    }),
                ),
            )
        }
    }

    /// **A root the representation cannot place is refused, not
    /// certified.** Two grazes the fuzz drew at ε = 1e-12, each crossing
    /// the torus twice within 1e-4 rad: there the residual's slope along
    /// the carrier is about 1e-5, so its `f64` rounding moves the bisected
    /// root by tens of zero bands. The true roots are the 70-digit ones
    /// mpmath finds on the stored frames' polar factor (decision 1, PR
    /// 7131), as the exact oracle reads them. The door refuses both, and never a `Miss`
    /// (they cross); any root it certified would have to lie within the
    /// zero band, as arc length, of a true one. On the first the meter is
    /// what decides: with no slack meter the walk certifies all four of its
    /// roots, the graze pair tens of bands off, which the row checks too so
    /// it cannot pass on a pose the meter does not decide. On the second
    /// the walk itself declines: its clear margin reads the CEILING on
    /// `|F|/|res|`, and the graze's pieces stop clearing before a root
    /// reaches the meter.
    #[test]
    fn a_root_the_band_cannot_place_is_not_certified() {
        let band = Band::new(1e-12, 1e-11).unwrap();
        let cases = [
            (
                Pose {
                    n: [
                        0.203_297_924_652_609_5,
                        -0.849_258_597_911_928_6,
                        -0.487_267_675_620_502_5,
                    ],
                    u: [
                        -0.947_599_164_518_603_8,
                        -0.295_910_810_043_571_84,
                        0.120_385_281_089_513_89,
                    ],
                    semi: [0.468_167_765_509_919_23, 0.029_302_888_415_728_03],
                    hub: [
                        0.555_302_572_861_934_7,
                        -0.432_052_166_574_670_16,
                        -1.582_439_375_116_944_3,
                    ],
                    t_axis: [
                        0.631_422_079_152_858_2,
                        -0.720_417_358_371_581_6,
                        0.286_888_458_665_025_5,
                    ],
                    radii: [1.962_544_801_084_216_4, 0.349_075_956_625_705_34],
                    arc: [1.226_257_671_700_713_4, 6.066_069_630_592_406_4],
                },
                [
                    1.655_031_910_575_077_3,
                    1.655_125_629_742_988_8,
                    2.047_503_220_344_303,
                    5.772_456_607_894_866,
                ],
            ),
            (
                Pose {
                    n: [
                        0.585_210_592_572_929_7,
                        0.025_848_412_147_504_423,
                        -0.810_469_260_323_852_8,
                    ],
                    u: [
                        0.351_512_957_155_989_74,
                        0.892_611_310_206_308_1,
                        0.282_282_996_022_129_2,
                    ],
                    semi: [1.622_886_978_643_085_3, 0.116_744_224_570_161_3],
                    hub: [
                        -0.396_557_758_150_929_8,
                        -0.550_975_344_440_982_3,
                        -1.626_369_091_986_125_1,
                    ],
                    t_axis: [
                        0.970_926_661_587_580_1,
                        0.209_414_540_512_199_7,
                        0.115_961_062_604_914_39,
                    ],
                    radii: [1.632_177_296_965_134, 0.289_732_944_160_409_07],
                    arc: [2.866_752_917_421_971, 4.963_815_025_747_772],
                },
                [
                    2.204_785_365_190_526,
                    3.334_730_708_216_815,
                    3.689_491_881_650_904,
                    3.689_517_963_443_929,
                ],
            ),
        ];
        let worst = |pose: &Pose, roots: &[f64], truth: &[f64; 4]| {
            let [major, minor] = pose.semi;
            roots
                .iter()
                .map(|&t| {
                    truth
                        .iter()
                        .map(|&r| {
                            let (sr, cr) = r.sin_cos();
                            (t - r).abs() * (major * sr).hypot(minor * cr)
                        })
                        .fold(f64::INFINITY, f64::min)
                })
                .fold(0.0, f64::max)
        };
        for (k, (pose, truth)) in cases.iter().enumerate() {
            let (door, bare) = pose.answers(band);
            let meter_decides = k == 0;
            match door {
                Err(_) => {}
                Ok(CircleRoots::Certified(found)) => {
                    let (count, thetas) = (found.count(), found.roots());
                    let off = worst(pose, &thetas[..count], truth);
                    assert!(off <= band.zero(), "case {k}: a root {off:e} m of arc off");
                }
                other => panic!("case {k}: {other:?} for a carrier crossing four times"),
            }
            if !meter_decides {
                assert!(
                    bare.is_err(),
                    "case {k}: the walk declines on its own, got {bare:?}"
                );
                continue;
            }
            let Ok(CircleRoots::Certified(found)) = bare else {
                panic!("case {k}: the unmetered walk certifies, got {bare:?}");
            };
            let (count, thetas) = (found.count(), found.roots());
            let off = worst(pose, &thetas[..count], truth);
            assert!(
                off > 10.0 * band.zero(),
                "case {k}: the unmetered walk's worst root is {off:e} m of arc off — not a pose \
                 the meter decides"
            );
        }
    }

    /// **A graze pair at the turn's seam is two crossings.** A graze the
    /// fuzz drew at ε = 1e-9 crosses the torus six times, two of them
    /// 5.6e-4 rad apart about a bump 3.5e-8 m high, and its arc (the first
    /// below) puts the turn's seam 3e-5 rad past that pair. The six true
    /// roots are the 70-digit ones mpmath finds on the stored frames' polar
    /// factor (decision 1, PR 7131; the stored entries read as reals put
    /// the pair 1.1e-13 rad off), and
    /// the exact oracle and the sampled one find the same six. With the arc
    /// moved so the seam falls before, inside and past the pair, a radian
    /// off and two away: at ε 1e-9 the door certifies all six, each within
    /// the band of a true one; at 1e-6, where the bump lies inside the
    /// band, and at 1e-12 it may refuse, but a certified answer is the six
    /// and a `Miss` is never one.
    #[test]
    fn a_graze_pair_at_the_seam_is_two_crossings() {
        let truth = [
            5.069_940_181_296_205,
            7.565_772_021_816_14,
            8.086_537_994_185_642,
            9.791_087_935_253_971,
            10.389_850_001_893_45,
            10.390_414_854_663_204,
        ];
        let t0 = 4.282_277_677_218_393;
        let drawn = 10.215_426_389_017_1;
        let seams = [
            (t0 + drawn) / 2.0 + PI,
            truth[4] - 1e-3,
            truth[4] - 1e-6,
            (truth[4] + truth[5]) / 2.0,
            truth[5] + 1e-6,
            truth[5] + 1e-3,
            truth[4] - 1.0,
            truth[5] + 2.0,
        ];
        for (k, seam) in seams.into_iter().enumerate() {
            let t1 = if k == 0 {
                drawn
            } else {
                2.0 * (seam - PI) - t0
            };
            let pose = Pose {
                n: [
                    -0.906_035_145_130_820_1,
                    0.419_523_425_518_279_87,
                    -0.055_681_336_452_911_27,
                ],
                u: [
                    -0.327_005_875_686_901_6,
                    -0.777_520_351_402_234,
                    -0.537_149_197_543_465_7,
                ],
                semi: [1.593_124_451_262_541_3, 0.143_376_854_313_980_62],
                hub: [
                    1.309_119_664_549_826_2,
                    0.386_252_372_131_654_53,
                    0.057_250_998_729_955_48,
                ],
                t_axis: [
                    0.005_461_167_552_722_65,
                    -0.396_058_940_744_004,
                    0.918_208_849_394_133_6,
                ],
                radii: [1.392_996_354_452_136_4, 0.337_805_154_507_221_5],
                arc: [t0, t1],
            };
            let (e, s) = pose.build();
            let mid = (t0 + t1) / 2.0;
            let exact = exact::truth(&e, &s);
            let sampled = crate::curve_face::conic_oracle::oracle(&e, &s, mid - PI, mid + PI);
            // The sampled oracle's `f64` distance places the graze pair only
            // to its own rounding over the pair's shallow slope.
            for (name, roots, reach) in
                [("exact", &exact.roots, 1e-13), ("sampled", &sampled, 1e-9)]
            {
                let worst = roots
                    .iter()
                    .map(|&t| arc_off(&e, t, &truth))
                    .fold(0.0, f64::max);
                assert!(
                    roots.len() == 6 && worst < reach,
                    "seam {seam}: the {name} oracle reads {roots:?}"
                );
            }
            for eps in [1e-6, 1e-9, 1e-12] {
                let band = Band::new(eps, 10.0 * eps).unwrap();
                let label = format!("seam {seam}, ε {eps}");
                match pose.answers(band).0 {
                    Ok(CircleRoots::Certified(found)) => {
                        let (count, thetas) = (found.count(), found.roots());
                        // Every root certified is a true one, and every true
                        // one on the arc is certified: off it, a refusal the
                        // walk set aside leaves its roots unread.
                        for &t in &thetas[..count] {
                            let arc = arc_off(&e, t, &truth);
                            assert!(arc <= eps, "{label}: root {t} is {arc:e} m of arc off");
                        }
                        let (mid, half) = ((t0 + t1) / 2.0, (t1 - t0) / 2.0);
                        for &want in &truth {
                            let turn = (mid - want).rem_euclid(TAU);
                            if turn.min(TAU - turn) <= half {
                                assert!(
                                    arc_off(&e, want, &thetas[..count]) <= eps,
                                    "{label}: the crossing {want} on the arc is not certified: \
                                     {:?}",
                                    &thetas[..count]
                                );
                            }
                        }
                        assert!(count == 6 || count == 4, "{label}: {:?}", &thetas[..count]);
                    }
                    Err(_) => {
                        assert!(
                            eps != 1e-9,
                            "{label}: the door resolves the pose, yet refused"
                        );
                    }
                    other => panic!("{label}: {other:?} for a carrier crossing six times"),
                }
            }
        }
    }

    /// **The slack meter charges every term of its slack.** Each pose is a
    /// graze at ε = 1e-12 that the unmetered walk certifies and the door
    /// refuses on the slack alone, chosen (from 5,594 such draws) where
    /// one term of `speed_hi · f_hi · (|res| + δres) / L` is a share of the
    /// slack the decision turns on — so each of these leaves its pose
    /// certified, and this row red:
    ///
    /// - **the running error `δres`**: the residual at the root reads
    ///   exactly zero, so the slack is the error alone (56 bands);
    /// - **the top speed**: 1.90 m/rad, the slack 1.13 bands — 0.59
    ///   without it;
    /// - **the ceiling `f_hi`**: the near-surface one, at least four times
    ///   the floor `2r(R² − r²)`, the slack 3.30 bands;
    /// - **the `sin`/`cos` ulp** in the running error: the slack 1.21
    ///   bands, under one without it;
    /// - **the scale**: 344 bands, refused by a meter even a thousand times
    ///   too lenient would still refuse at the band, and certified by one
    ///   lenient past that.
    #[test]
    fn the_slack_meter_charges_every_term() {
        let band = Band::new(1e-12, 1e-11).unwrap();
        let poses = [
            (
                "the running error",
                Pose {
                    n: [
                        0.608_777_588_456_305_7,
                        0.792_806_880_226_369_2,
                        -0.029_104_955_919_164_444,
                    ],
                    u: [
                        0.485_919_165_157_832_5,
                        -0.401_623_333_475_385_6,
                        -0.776_261_079_109_621_6,
                    ],
                    semi: [0.166_107_129_471_099, 0.072_460_761_202_133_53],
                    hub: [
                        -0.606_935_995_556_665,
                        0.445_634_111_326_365_6,
                        0.772_244_692_466_632_6,
                    ],
                    t_axis: [
                        0.047_166_878_093_737_43,
                        0.983_794_528_737_532_9,
                        -0.172_984_423_683_134_33,
                    ],
                    radii: [0.787_695_745_846_768, 0.249_148_700_815_951_58],
                    arc: [1.826_098_935_850_065_4, 3.826_098_935_850_065_4],
                },
            ),
            (
                "the top speed",
                Pose {
                    n: [
                        0.796_180_890_523_230_3,
                        -0.312_126_739_000_469_4,
                        -0.518_336_655_434_061_3,
                    ],
                    u: [
                        0.108_199_663_945_675_26,
                        0.916_309_872_538_711_2,
                        -0.385_576_257_321_601_4,
                    ],
                    semi: [1.897_792_441_002_41, 0.176_052_613_311_962_4],
                    hub: [
                        0.522_791_742_813_101_9,
                        2.950_837_667_185_968_6,
                        0.911_037_986_622_844_4,
                    ],
                    t_axis: [
                        0.008_176_122_043_039_566,
                        -0.781_740_634_607_516_3,
                        0.623_550_103_224_893_3,
                    ],
                    radii: [2.492_090_926_110_979, 0.447_393_809_566_632_05],
                    arc: [-0.777_699_639_108_853, 1.222_300_360_891_147_1],
                },
            ),
            (
                "the ceiling",
                Pose {
                    n: [
                        -0.794_255_938_990_818_1,
                        -0.522_864_951_735_142_1,
                        -0.309_466_873_226_879_1,
                    ],
                    u: [
                        -0.365_255_625_124_564_2,
                        0.817_927_303_931_229,
                        -0.444_503_378_838_288_2,
                    ],
                    semi: [1.096_570_959_622_172, 0.131_313_893_207_345_3],
                    hub: [
                        1.990_766_843_786_235_1,
                        -0.138_859_359_694_686_77,
                        0.048_045_398_969_543_296,
                    ],
                    t_axis: [
                        0.056_391_572_931_986_225,
                        0.569_510_769_104_171_2,
                        0.820_047_239_112_864_7,
                    ],
                    radii: [1.460_867_728_698_105_8, 0.386_776_223_321_915_6],
                    arc: [2.468_826_743_661_549, 4.468_826_743_661_549],
                },
            ),
            (
                "the sin and cos ulp",
                Pose {
                    n: [
                        -0.510_488_158_461_255_3,
                        0.779_906_099_752_252_2,
                        0.362_144_053_777_058_05,
                    ],
                    u: [
                        -0.859_838_578_391_589_4,
                        -0.458_616_410_292_053_24,
                        -0.224_384_953_417_918_9,
                    ],
                    semi: [1.014_843_470_380_15, 0.073_807_684_612_035_13],
                    hub: [
                        -0.152_651_666_856_109_65,
                        1.090_960_847_224_618_6,
                        0.005_360_826_971_560_123,
                    ],
                    t_axis: [
                        0.265_715_657_987_361_74,
                        0.859_541_037_651_336_7,
                        0.436_559_725_230_817_5,
                    ],
                    radii: [0.933_095_683_392_288_8, 0.325_506_321_029_914_4],
                    arc: [1.898_796_207_743_798_5, 3.898_796_207_743_798_5],
                },
            ),
            (
                "the scale",
                Pose {
                    n: [
                        -0.021_747_478_926_737_597,
                        -0.481_401_999_515_005_95,
                        0.876_230_085_093_684_4,
                    ],
                    u: [
                        -0.998_103_641_670_022_3,
                        0.060_936_986_391_912_46,
                        0.008_706_559_280_888_903,
                    ],
                    semi: [0.529_248_978_353_020_8, 0.034_569_611_120_486_406],
                    hub: [
                        -1.132_901_132_950_861_1,
                        1.129_724_772_975_331,
                        -1.359_293_926_047_994_8,
                    ],
                    t_axis: [
                        -0.741_673_070_558_528_5,
                        -0.669_752_596_305_118_5,
                        0.036_776_570_678_042_624,
                    ],
                    radii: [1.626_295_145_063_405_8, 0.390_029_589_115_468_9],
                    arc: [-0.900_470_601_956_637, 1.099_529_398_043_363_1],
                },
            ),
        ];
        for (term, pose) in &poses {
            let (door, bare) = pose.answers(band);
            assert!(
                matches!(bare, Ok(CircleRoots::Certified(_))),
                "{term}: the unmetered walk certifies the pose, got {bare:?}"
            );
            assert!(
                door.is_err(),
                "{term}: the meter refuses the root it cannot place, got {door:?}"
            );
        }
    }

    /// **The draws, for the high-precision oracle.** Prints one JSON
    /// line per pose, tagged `ETDUMP` — the carrier, the torus, the arc,
    /// the band, the door's answer, and the residual with its running
    /// rounding bound at every certified root
    /// ([`crate::conic_torus_residual`]).
    /// `scripts/oracles/ellipse_torus_mpmath.py` then re-solves each pose
    /// at 40 digits and checks the count, every root's place along the
    /// arc, every `Miss` and every bound. Run:
    /// `cargo nextest run -p geom-brep --lib --run-ignored only
    /// dump_for_the_mpmath_oracle --no-capture | sed -n 's/^ETDUMP //p' >
    /// /tmp/et.jsonl`, then
    /// `python3 scripts/oracles/ellipse_torus_mpmath.py /tmp/et.jsonl`.
    #[test]
    #[ignore = "an oracle dump; run command in the docs"]
    fn dump_for_the_mpmath_oracle() {
        let mut rng = fuzz::start("ellipse_torus::dump_for_the_mpmath_oracle");
        let mut out = String::new();
        for eps in [1e-6, 1e-9, 1e-12] {
            let band = Band::new(eps, 10.0 * eps).unwrap();
            for (family, name) in FAMILIES.iter().enumerate() {
                for _ in 0..fuzz::scaled(250) {
                    let (e, s, t0, t1) = pose(&mut rng, family, eps);
                    let (
                        geom::Curve3::Ellipse(ellipse),
                        geom::Surface::Torus {
                            frame,
                            ring: torus_ring,
                            ..
                        },
                    ) = (&e, &s)
                    else {
                        unreachable!("the pose is an ellipse and a torus")
                    };
                    let (center, axis, u_ref) = (
                        ellipse.frame().origin(),
                        ellipse.frame().axis(),
                        ellipse.frame().u_ref(),
                    );
                    let (hub, t_axis) = (frame.origin(), frame.axis());
                    let (semi_u, semi_v) = (ellipse.semi_u(), ellipse.semi_v());
                    let (answer, roots) = match ellipse_torus_roots(&e, t0, t1, &s, band) {
                        Ok(Ok(CircleRoots::Certified(found))) => {
                            ("certified", found.roots().to_vec())
                        }
                        Ok(Ok(CircleRoots::Miss)) => ("miss", vec![]),
                        Ok(Err(_)) | Err(DoorRefusal::Escalated(_)) => ("uncertain", vec![]),
                        other => panic!("{other:?}"),
                    };
                    let conic = e.conic().expect("an ellipse");
                    let bounds: Vec<[f64; 2]> = roots
                        .iter()
                        .map(|&t| {
                            let r = crate::conic_torus_residual(
                                &conic,
                                geom::Line {
                                    origin: hub,
                                    dir: geom::stated_direction(t_axis),
                                },
                                torus_ring.major_radius(),
                                torus_ring.minor_radius(),
                                t,
                            );
                            [r.value, r.error]
                        })
                        .collect();
                    let v = |p: Vec3<f64>| format!("[{:?}, {:?}, {:?}]", p.x, p.y, p.z);
                    let pt = |p: Point3<f64>| format!("[{:?}, {:?}, {:?}]", p.x, p.y, p.z);
                    writeln!(
                        out,
                        "ETDUMP {{\"family\": \"{name}\", \"eps\": {eps:?}, \"center\": {}, \"axis\": {}, \
                         \"u_ref\": {}, \"major\": {semi_u:?}, \"minor\": {semi_v:?}, \"hub\": {}, \
                         \"t_axis\": {}, \"R\": {:?}, \"r\": {:?}, \
                         \"t0\": {t0:?}, \"t1\": {t1:?}, \"answer\": \"{answer}\", \"roots\": {roots:?}, \
                         \"residuals\": {bounds:?}}}",
                        pt(center),
                        v(axis),
                        v(u_ref),
                        pt(hub),
                        v(t_axis),
                        torus_ring.major_radius(),
                        torus_ring.minor_radius(),
                    )
                    .unwrap();
                }
            }
        }
        print!("{out}");
    }

    /// **Both torus doors read the ring the torus holds**: every carrier
    /// pose certifies against it, the circle door's coaxial and parallel
    /// poses and its ladder, and the ellipse door's walk. A torus outside
    /// the convention is no torus at all: its refusal is the ring's mint's
    /// (`geom`'s `surfaces::ring` table).
    #[test]
    fn the_torus_doors_read_the_ring_the_torus_holds() {
        use core::f64::consts::TAU;
        use geom_core::{Band, Point3, Tol, Vec3};
        let band = Band::linear(Tol::witness()).unwrap();
        let axis = Vec3::new(0.0, 0.0, 1.0);
        let c = Point3::new(0.0, 0.0, 0.0);
        let (n, u) = (Vec3::new(0.0, 1.0, 0.0), Vec3::new(1.0, 0.0, 0.0));
        let circles = [
            (
                "across",
                geom::Curve3::circle(
                    Point3::new(2.3, 0.0, 0.0),
                    n,
                    geom_core::Size::fixture(0.5),
                    u,
                ),
            ),
            (
                "coaxial",
                geom::Curve3::circle(
                    Point3::new(0.0, 0.0, 0.1),
                    axis,
                    geom_core::Size::fixture(2.4),
                    u,
                ),
            ),
            (
                "parallel",
                geom::Curve3::circle(
                    Point3::new(0.2, 0.1, 0.1),
                    axis,
                    geom_core::Size::fixture(2.4),
                    u,
                ),
            ),
        ];
        let ellipse = geom::Curve3::ellipse(
            Point3::new(2.0, 0.0, 0.0),
            n,
            geom_core::Size::fixture(0.6),
            geom_core::Size::fixture(0.4),
            u,
        )
        .unwrap();
        let read = |big: f64, small: f64| {
            let s = crate::curve_face::conic_oracle::torus(
                c,
                axis,
                big,
                small,
                geom_core::Tol::witness(),
            );
            let mut got: Vec<(&str, _)> = circles
                .iter()
                .map(|(pose, circle)| {
                    let r = crate::curve_face::circle_torus::circle_torus_roots(
                        circle, 0.0, TAU, &s, band,
                    );
                    (*pose, r)
                })
                .collect();
            got.push(("ellipse", ellipse_torus_roots(&ellipse, 0.0, TAU, &s, band)));
            got
        };
        // The ring: the coaxial circle runs inside the tube (0.41 from the
        // core circle), and every other carrier crosses it.
        for (pose, got) in read(2.0, 0.5) {
            let crossing = pose != "coaxial";
            assert!(
                match got {
                    Ok(Ok(crate::roots::Roots::Certified(_))) => crossing,
                    Ok(Ok(crate::roots::Roots::Miss)) => !crossing,
                    _ => false,
                },
                "a ring, {pose}: {got:?}"
            );
        }
    }

    /// One pose of [`beside_the_vertex`]: the ellipse, the torus, and the
    /// torus's centre and axis.
    type VertexPose = (
        geom::Curve3<f64>,
        geom::Surface<f64>,
        Point3<f64>,
        Vec3<f64>,
    );

    /// The poses of [`a_large_ellipse_beside_its_stored_point_is_answered_truly`]
    /// and [`a_torus_form_held_on_its_arc_reads_to_the_stored_points_scale`]:
    /// an ellipse of semi-axes `a` and `ratio·a` with its vertex at the point
    /// `(3, −2, 1)`, held there (on its arc) or at its centre, against a
    /// torus `R = 1`, `r = 0.2` whose tube it crosses beside the vertex,
    /// its axis tilted two ways.
    fn beside_the_vertex(a: f64, ratio: f64, arc_held: bool) -> Vec<VertexPose> {
        let anchor = Point3::new(3.0, -2.0, 1.0);
        let (n, u) = (Vec3::new(0.0, 0.0, 1.0), Vec3::new(1.0, 0.0, 0.0));
        let size = geom_core::Size::fixture;
        let e = if arc_held {
            geom::Curve3::ellipse_anchored(anchor, n, u, (size(a), size(ratio * a))).unwrap()
        } else {
            geom::Curve3::ellipse(anchor - u * a, n, size(a), size(ratio * a), u).unwrap()
        };
        [Vec3::new(0.1, 1.0, 0.2), Vec3::new(-0.3, 1.0, 0.5)]
            .map(Vec3::normalize)
            .into_iter()
            .map(|w| {
                let radial = (u - w * u.dot(w)).normalize();
                let c = anchor - radial * 1.0 - w * 0.1;
                let s = crate::curve_face::conic_oracle::torus(
                    c,
                    w,
                    1.0,
                    0.2,
                    geom_core::Tol::witness(),
                );
                (e.clone(), s, c, w)
            })
            .collect()
    }

    /// **A large ellipse crossing a torus beside its stored point is
    /// answered truly**, at semi-axes `1e4` to the edge certificate's size
    /// limit (`b = 0.3a`, and `b = a` held on its arc: the circle's shape,
    /// which a circle, held at its centre, cannot be held as) and at ε
    /// `1e-9` and `1e-12`, against the exact oracle's
    /// crossings on the arc `±4(R + r)/b` about the vertex
    /// ([`conic_oracle::exact::truth`], [`conic_oracle::holds_on_arc`]).
    /// Held on its arc, every pose is certified. Held at its centre, it is
    /// certified at `1e4` and `1e5` at ε `1e-9`; elsewhere the root slack
    /// refuses, its point read at `u·a`, and nothing else does. The door
    /// reads `F` at the point through the conic's position
    /// ([`crate::conic_torus_jet`]): read from the derived centre, every
    /// arc-held pose exhausted the walk's budget, and read off the form's
    /// coefficients, every centre-held one did. Red where either
    /// placement's jet is read about the centre or off the coefficients.
    #[test]
    fn a_large_ellipse_beside_its_stored_point_is_answered_truly() {
        use crate::curve_face::conic_oracle::{arc_truth, exact, holds_on_arc};
        for eps in [1e-9, 1e-12] {
            let band = Band::new(eps, 10.0 * eps).unwrap();
            for a in [1e4, 1e5, 1e6, 1.7e6] {
                for (ratio, arc_held) in [(0.3, true), (1.0, true), (0.3, false)] {
                    for (e, s, _, _) in beside_the_vertex(a, ratio, arc_held) {
                        let wa = 4.0 * 1.2 / (ratio * a);
                        let truth = exact::truth(&e, &s);
                        let conic = e.conic().unwrap();
                        let res = |t: f64| crate::implicit_residual(&s, conic.point_at(t));
                        let on_arc = arc_truth(res, (-wa, wa), &truth.roots, band.escalate());
                        let what =
                            format!("a {a:e}, b/a {ratio}, held on its arc {arc_held}, ε {eps:e}");
                        let got = ellipse_torus_roots(&e, -wa, wa, &s, band);
                        // Held at its centre, its point rounds at `u·a`:
                        // past `1e5` or at the fine band, the root slack
                        // refuses ([`TORUS_ROOT_SLACK`]).
                        let must = arc_held || (a <= 1e5 && eps == 1e-9);
                        let found = match got {
                            Ok(Ok(CircleRoots::Certified(found))) => found,
                            Ok(Err(Unsettled::Meter {
                                row: TORUS_ROOT_SLACK,
                            })) if !must => {
                                continue;
                            }
                            other => panic!("{what}: {other:?}"),
                        };
                        assert_eq!(
                            holds_on_arc(found.roots(), &on_arc, (-wa, wa), band.zero()),
                            Some(true),
                            "{what}: {:?} against the oracle's {:?}",
                            found.roots(),
                            on_arc.roots
                        );
                    }
                }
            }
        }
    }

    /// **An arc-held torus form and its jet read to the stored point's
    /// scale**: for an ellipse held at its vertex, at semi-axes `1e2` to
    /// `1.7e6` (`b = 0.3a`, and `b = a`, the circle's shape), the form's value ([`geom::ConicPoly::value_at`]) and the
    /// jet's ([`crate::conic_torus_jet`]) at nine parameters beside the
    /// vertex differ from the exact `F` of the stored numbers by at most
    /// their own bounds and by at most `2e-13` m of residual (over the
    /// floor `2r(R² − r²)`; measured at most `1.2e-13`, at `b = a`), their
    /// bounds at most `1e-11` m, at every size: neither grows with `a`.
    /// The exact
    /// `F` reads the scalar's `sin θ` and `cos θ − 1 = −2·sin²(θ/2)` as
    /// exact on the evaluator's own `u`, `v`. Red where either is read
    /// about the derived centre, whose rounding grows with `a`.
    #[test]
    fn a_torus_form_held_on_its_arc_reads_to_the_stored_points_scale() {
        use crate::exact_q::Q;
        let q3 = |v: Vec3<f64>| [Q::of(v.x), Q::of(v.y), Q::of(v.z)];
        let dot =
            |x: &[Q; 3], y: &[Q; 3]| x[0].mul(&y[0]).add(&x[1].mul(&y[1])).add(&x[2].mul(&y[2]));
        let (big, small) = (1.0, 0.2);
        let floor = 2.0 * small * (big * big - small * small);
        let sizes = [1e2, 1e4, 1e6, 1.7e6].into_iter();
        for (a, ratio) in sizes.flat_map(|a| [(a, 0.3), (a, 1.0)]) {
            let b = ratio * a;
            for (e, _, c, w) in beside_the_vertex(a, ratio, true) {
                let conic = e.conic().unwrap();
                let line = geom::Line {
                    origin: c,
                    dir: geom::stated_direction(w),
                };
                let form = crate::conic_torus_form(conic, line, big, small);
                let (uq, vq, wq) = (q3(conic.plane_basis().0), q3(conic.plane_basis().1), q3(w));
                let anchor = q3(Point3::new(3.0, -2.0, 1.0) - c);
                let (rr, k) = (
                    Q::of(big).mul(&Q::of(big)),
                    Q::of(big)
                        .mul(&Q::of(big))
                        .sub(&Q::of(small).mul(&Q::of(small))),
                );
                for j in -4i32..=4 {
                    let t = f64::from(j) * (big + small) / b / 2.0;
                    let half = Q::of((0.5 * t).sin());
                    let kappa = Q::of(-2.0).mul(&half).mul(&half);
                    let sigma = Q::of(t.sin());
                    let q: [Q; 3] = core::array::from_fn(|i| {
                        anchor[i]
                            .add(&Q::of(a).mul(&uq[i]).mul(&kappa))
                            .add(&Q::of(b).mul(&vq[i]).mul(&sigma))
                    });
                    let (sq, hq) = (dot(&q, &q), dot(&q, &wq));
                    let p = sq.add(&k);
                    let exact = p
                        .mul(&p)
                        .sub(&Q::of(4.0).mul(&rr).mul(&sq.sub(&hq.mul(&hq))));
                    let jet = crate::conic_torus_jet(conic, line, big, small, t);
                    for (what, got) in [("form", form.f.value_at(t)), ("jet", jet[0])] {
                        let off = Q::of(got.value).sub(&exact).abs();
                        assert!(
                            off.le(&Q::of(got.error)),
                            "a {a:e}, {what} at {t:e}: off by {:e} past its bound {:e}",
                            off.ratio(&Q::of(1.0)),
                            got.error
                        );
                        assert!(
                            off.ratio(&Q::of(floor)) <= 2e-13 && got.error / floor <= 1e-11,
                            "a {a:e}, {what} at {t:e}: off by {:e} m, bound {:e} m",
                            off.ratio(&Q::of(floor)),
                            got.error / floor
                        );
                    }
                }
            }
        }
    }
}
