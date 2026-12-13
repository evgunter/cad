//! **The ellipse × sphere and ellipse × wall rows** of the one conic ×
//! quadric door.
//!
//! Each pose is checked against the geometry, not the door's own
//! algebra: a certified root must put the carrier ON the surface, and
//! its count must be the count of sign changes of the true distance
//! along the carrier, each bisected to the bit.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{PI, TAU};

use super::*;
use crate::curve_face::conic_oracle::{self, distance, ellipse, oracle};
use geom_core::{Point3, Tol, Vec3};

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

fn sphere(c: [f64; 3], r: f64) -> geom::Surface<f64> {
    geom::Surface::Sphere {
        frame: geom::Frame::new(
            Point3::from_array(c),
            Vec3::new(0.0, 0.0, 1.0),
            Vec3::new(1.0, 0.0, 0.0),
        ),
        radius: geom::Radius::fixture(r, geom_core::Tol::witness()),
    }
}

fn wall(o: [f64; 3], axis: [f64; 3], r: f64) -> geom::Surface<f64> {
    let axis = Vec3::from_array(axis).normalize();
    let x = Vec3::new(1.0, 0.0, 0.0);
    geom::Surface::Cylinder {
        frame: geom::Frame::new(
            Point3::from_array(o),
            axis,
            (x - axis * x.dot(axis)).normalize(),
        ),
        radius: geom::Radius::fixture(r, geom_core::Tol::witness()),
    }
}

fn door(
    e: &geom::Curve3<f64>,
    s: &geom::Surface<f64>,
    t0: f64,
    t1: f64,
) -> Result<CircleRoots<f64>, Unsettled> {
    conic_quadric_roots(e, t0, t1, s, band()).unwrap()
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

/// Crossings of a sphere and of a wall, two and four per turn, at
/// several arcs (the roots are reported about each arc's midpoint).
#[test]
fn crossings_match_the_true_distance() {
    let thin = ellipse([0.0, 0.0, 0.0], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0], 1.0, 0.3);
    let tilted = ellipse([0.1, 0.2, 0.0], [0.3, -0.2, 1.0], [1.0, 1.0, 0.0], 0.8, 0.5);
    for t0 in [0.0, 1.7, -2.9] {
        // A sphere through both ends of the major axis' span: the
        // ellipse leaves it near each vertex and comes back.
        assert_matches_oracle("thin × sphere", &thin, &sphere([0.0, 0.0, 0.1], 0.6), t0, 4);
        assert_matches_oracle(
            "thin × off-centre sphere",
            &thin,
            &sphere([0.9, 0.0, 0.0], 0.4),
            t0,
            2,
        );
        assert_matches_oracle(
            "tilted × sphere",
            &tilted,
            &sphere([0.0, 0.0, 0.3], 0.7),
            t0,
            2,
        );
        assert_matches_oracle(
            "thin × upright wall",
            &thin,
            &wall([0.0, 0.0, 0.0], [0.0, 0.0, 1.0], 0.6),
            t0,
            4,
        );
        assert_matches_oracle(
            "tilted × leaning wall",
            &tilted,
            &wall([0.5, 0.0, 0.0], [0.2, 1.0, 0.4], 0.3),
            t0,
            2,
        );
    }
}

#[test]
fn a_clear_carrier_is_a_miss() {
    let thin = ellipse([0.0, 0.0, 0.0], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0], 1.0, 0.3);
    for (label, s) in [
        ("inside a sphere", sphere([0.0, 0.0, 0.0], 1.4)),
        ("beside a sphere", sphere([0.0, 2.0, 0.0], 0.5)),
        ("inside a wall", wall([0.0, 0.0, 0.0], [0.0, 0.0, 1.0], 1.2)),
    ] {
        assert!(
            matches!(door(&thin, &s, 0.0, TAU), Ok(CircleRoots::Miss)),
            "{label}: got {:?}",
            door(&thin, &s, 0.0, TAU)
        );
        assert!(
            oracle(&thin, &s, 0.0, TAU).is_empty(),
            "{label}: the oracle agrees"
        );
    }
}

/// **The tilted section of a wall lies on it.** The plane through the
/// wall's axis point at tilt `φ` cuts the wall of radius `r` in the
/// ellipse of semi-axes `r/cos φ` and `r`, whose residual against
/// that wall is identically zero: the first-harmonic arm reads it
/// `On` (the ladder could not read a constant). Against a
/// coaxial wall of another radius the residual is a definite constant,
/// a `Miss`.
#[test]
fn a_wall_s_own_tilted_section_is_on_it() {
    let phi = 0.3_f64;
    let section = ellipse(
        [0.0, 0.0, 0.5],
        [phi.sin(), 0.0, phi.cos()],
        [1.0, 0.0, 0.0],
        0.5 / phi.cos(),
        0.5,
    );
    let on = wall([0.0, 0.0, 0.0], [0.0, 0.0, 1.0], 0.5);
    assert!(
        matches!(door(&section, &on, 0.0, PI), Ok(CircleRoots::On(_))),
        "its own wall: got {:?}",
        door(&section, &on, 0.0, PI)
    );
    let wider = wall([0.0, 0.0, 0.0], [0.0, 0.0, 1.0], 0.7);
    assert!(
        matches!(door(&section, &wider, 0.0, PI), Ok(CircleRoots::Miss)),
        "a coaxial wider wall: got {:?}",
        door(&section, &wider, 0.0, PI)
    );
}

/// **An ellipse whose projection off a wall's axis is a circle takes the
/// first-harmonic arm.** The section of a wall of radius `ρ` by a plane
/// tilted `φ = 0.3` (semi-axes `ρ/cos φ` and `ρ`) projects onto the
/// circle of radius `ρ` about that wall's axis, so against any wall
/// parallel to it the second harmonic vanishes and the residual is the
/// first harmonic of two circles in the cross-section — which no tilt
/// predicate sees: the plane's tilt to the axis is definite, and read on
/// it the coaxial poses below took the ladder and refused `Unsettled`.
/// Against a
/// wall of radius `r` whose axis is `offset` off the section's, by the
/// true distance:
///
/// - crossing (`|r − ρ| < offset < r + ρ`): two certified roots, at the
///   oracle's crossings;
/// - tangent inside (`offset = r − ρ`): not a crossing at any order the
///   door sees, and neither a `Miss` nor certified roots over the whole
///   turn; over an arc clear of the touch, the arc's `Miss`;
/// - coaxial (`offset = 0`): its own wall `On` (a constant zero
///   residual, which the ladder cannot read), a wider one a `Miss`.
#[test]
fn a_section_whose_projection_is_a_circle_is_a_first_harmonic() {
    let band = band();
    let phi = 0.3_f64;
    let rho = 0.5;
    let section = ellipse(
        [0.0, 0.0, 0.5],
        [phi.sin(), 0.0, phi.cos()],
        [1.0, 0.0, 0.0],
        rho / phi.cos(),
        rho,
    );
    let wall_at = |offset: f64, r: f64| wall([offset, 0.0, 0.0], [0.0, 0.0, 1.0], r);
    for (offset, r) in [(0.3, 0.5), (0.9, 0.6), (0.7, 0.3)] {
        assert_matches_oracle(
            &format!("crossing at offset {offset}, r {r}"),
            &section,
            &wall_at(offset, r),
            -0.5,
            2,
        );
    }
    for (offset, r) in [(0.2, 0.7), (0.0, 0.5)] {
        let w = wall_at(offset, r);
        let label = format!("offset {offset}, r {r}");
        let got = conic_quadric_roots(&section, -0.5, 0.5, &w, band);
        // The section lies inside the wall, so its distance nearest zero
        // is its greatest.
        let (lo, hi) = conic_oracle::extremes(|t| distance(&w, section.eval(t)), 0.0, TAU);
        assert!(hi.abs() <= band.zero(), "{label}: touches the wall, {hi:e}");
        if offset == 0.0 {
            assert!(lo.abs() <= band.zero(), "{label}: on its own wall, {lo:e}");
            assert!(
                matches!(got, Ok(Ok(CircleRoots::On(_)))),
                "{label}: on its own wall, got {got:?}"
            );
            assert!(
                matches!(
                    conic_quadric_roots(&section, -0.5, 0.5, &wall_at(0.0, 0.7), band),
                    Ok(Ok(CircleRoots::Miss))
                ),
                "{label}: inside a coaxial wider wall"
            );
        } else {
            // Over the whole turn the touch is on the span; over
            // `[-0.5, 0.5]` the span stands clear of it, its distance
            // one-signed past the band's escalation, and is apart.
            let whole = conic_quadric_roots(&section, 0.0, TAU, &w, band);
            assert!(
                matches!(whole, Ok(Err(Unsettled::Tangency))),
                "{label}: a tangency is no certified answer, got {whole:?}"
            );
            let (_, near) = conic_oracle::extremes(|t| distance(&w, section.eval(t)), -0.5, 0.5);
            assert!(
                near < -band.escalate(),
                "{label}: the span clears the wall, {near:e}"
            );
            assert!(
                matches!(got, Ok(Ok(CircleRoots::Miss))),
                "{label}: the span clear of the touch is apart, got {got:?}"
            );
        }
    }
}

/// **A graze is read by its depth, in the band's own metres.** An
/// ellipse whose `y` semi-axis is the wall's radius plus `depth`, its
/// plane tilted `tilt` about `x` (the semi-axis lengthened to match),
/// crosses a wall about `z` near `θ = ±π/2` by `depth` (four roots)
/// or, at a depth inside the band, grazes it. At the default band: a
/// graze in the band is no certified answer either way, a definite
/// depth is four certified crossings, each on the wall — or, at 2e-8 m
/// on the 50 m and 500 m walls, `Unsettled`: there the `f64`
/// residual's rounding places the shallow roots up to 3.1e-10 and
/// 4.5e-9 m from the true ones (the exact oracle), and the root slack,
/// which must read inside the zero band, refuses them; on the 500 m one
/// the half-angle ladder, its discriminant read exactly, escalates first. The half-angle
/// ladder alone certified a `Miss` at −1e-9 m on a 5 m wall and
/// answered `CountDisagrees` at 1e-8 m on a 50 m wall and at 2e-8 m on
/// a 500 m one.
#[test]
fn a_graze_is_read_by_its_depth() {
    let band = Band::new(1e-9, 1e-8).unwrap();
    // `ladder_in_band`: the half-angle ladder's quartic reads its exact
    // `Δ/L¹¹` (3.89e-9 on the 500 m wall) in the band's gap of its own
    // root variable `τ`, so the door escalates before the slack refuses.
    // HONE's `half-angle-ladder-escalates-in-its-own-metric` holds it; the
    // field goes when that row closes.
    for (r, depth, tilt, placed, ladder_in_band) in [
        (5.0, -1e-9, 0.0_f64, false, false),
        (50.0, 1e-8, 0.0, false, false),
        (500.0, 2e-8, 0.0, false, true),
        (50.0, 2e-8, 0.3, false, false),
        (5.0, 5e-6, 0.3, true, false),
    ] {
        let label = format!("wall r {r}, depth {depth}, tilt {tilt}");
        let e = ellipse(
            [0.0; 3],
            [0.0, -tilt.sin(), tilt.cos()],
            [1.0, 0.0, 0.0],
            0.6 * r,
            (r + depth) / tilt.cos(),
        );
        let w = wall([0.0; 3], [0.0, 0.0, 1.0], r);
        let got = conic_quadric_roots(&e, 0.0, PI, &w, band);
        if f64::abs(depth) <= band.zero() * 10.0 {
            assert!(
                matches!(got, Ok(Err(_)) | Err(_)),
                "{label}: a graze in the band, got {got:?}"
            );
            continue;
        }
        if !placed {
            let ladder_escalates = ladder_in_band
                && matches!(
                    &got,
                    Err(ConicQuadricRefusal::Cylinder(diag))
                        if diag.predicate == Some("conic_quadric_disc")
                );
            assert!(
                matches!(got, Ok(Err(_))) || ladder_escalates,
                "{label}: roots the band cannot place refuse on their slack, got {got:?}"
            );
            continue;
        }
        let Ok(Ok(CircleRoots::Certified(found))) = got else {
            panic!("{label}: four certified crossings, got {got:?}");
        };
        let count = found.count();
        assert_eq!(count, 4, "{label}");
        for &t in found.roots() {
            let p = e.eval(t);
            let off = (p.x.hypot(p.y) - r).abs();
            assert!(
                off <= band.zero(),
                "{label}: root {t} lies {off} off the wall"
            );
        }
    }
}

/// **The subdivision reads its pieces at the carrier's top speed.** A
/// millimetre ellipse (semi-axes 1.16 mm and 0.18 mm) against a
/// sphere of radius 0.21 mm, at ε = 1e-6: two crossings, certified,
/// each on the sphere. Read at the semi-minor axis, the subdivision
/// takes its pieces' arc lengths for six times shorter than they are,
/// calls a piece down to the band before it has isolated the roots,
/// and declines — the pose the counterexample search found to tell the
/// two apart.
#[test]
fn the_subdivision_reads_its_pieces_at_the_top_speed() {
    let band = Band::new(1e-6, 1e-5).expect("a band");
    let e = geom::Curve3::Ellipse(geom::Ellipse::new(
        geom::Frame::new(
            Point3::new(0.0, 0.0, 0.0),
            Vec3::new(
                -0.02690652087259189,
                -0.6904757134714763,
                0.7228549842399846,
            ),
            Vec3::new(-0.8791819779574158, 0.360475481131658, 0.3116030762649587),
        ),
        geom_core::Size::fixture(0.0011565902894188694),
        geom_core::Size::fixture(0.00017995811133866398),
    ));
    let center = Point3::new(
        -0.0007969769311573957,
        9.88085673337834e-6,
        0.00019172775206061993,
    );
    let radius = 0.00021405666180469222;
    let s = geom::Surface::Sphere {
        frame: geom::Frame::new(
            center,
            Vec3::new(
                -0.018144408265784995,
                0.9651190040905697,
                -0.2611820981459323,
            ),
            Vec3::new(
                0.9998353766739225,
                0.017514396513495407,
                -0.004739774897982686,
            ),
        ),
        radius: geom::Radius::fixture(radius, geom_core::Tol::witness()),
    };
    let got = conic_quadric_roots(&e, 3.511343352233997, 7.298353179068743, &s, band);
    let Ok(Ok(CircleRoots::Certified(found))) = got else {
        panic!("certified crossings, got {got:?}");
    };
    let count = found.count();
    assert!(count > 0, "crossings");
    for &t in found.roots() {
        let off = ((e.eval(t) - center).norm() - radius).abs();
        assert!(off <= band.zero(), "root {t} lies {off} off the sphere");
    }
}

/// **The first-harmonic arm places its roots within the band along
/// the arc.** The section of a unit wall by a plane tilted
/// `acos(1/20)` (semi-axes 20 and 1), its `y` semi-axis lengthened by
/// `8e-11` so the second harmonic against the test wall is about
/// 2e-11 m (in the zero band: this arm drops it and charges it to the
/// noise), crosses a wall of radius `2 − h` centred at `(0, −1)` by
/// `h`, its roots nearest `θ = π/2` where the carrier runs at
/// 20 m/rad. Over depths from grazing to deep, every certified root
/// lies within the escalation threshold, as arc length, of the TRUE
/// crossing. The dropped harmonic moves a root by `A₂/|R′|` radians,
/// so the arm's root slack must charge it and read it at the
/// carrier's top speed: uncharged, or read at the semi-minor axis
/// (`a/b` past the band's `escalate/zero`), it certifies shallow roots
/// up to twice the threshold off.
#[test]
fn the_first_harmonic_arm_places_its_roots_along_the_arc() {
    let band = Band::new(1e-9, 1e-8).expect("a band");
    let phi = (1.0_f64 / 20.0).acos();
    let section = ellipse(
        [0.0; 3],
        [phi.sin(), 0.0, phi.cos()],
        [1.0, 0.0, 0.0],
        1.0 / phi.cos(),
        1.0 + 8e-11,
    );
    let mut certified = 0;
    for k in 0..=80 {
        let h = 10f64.powf(-6.0 + 5.7 * f64::from(k) / 80.0);
        let w = wall([0.0, -1.0, 0.0], [0.0, 0.0, 1.0], 2.0 - h);
        let (t0, t1) = (-0.2, PI + 0.2);
        let Ok(Ok(CircleRoots::Certified(found))) = conic_quadric_roots(&section, t0, t1, &w, band)
        else {
            continue;
        };
        certified += 1;
        let truth = oracle(&section, &w, t0, t1);
        for &t in found.roots() {
            let nearest = truth
                .iter()
                .copied()
                .min_by(|a, b| (a - t).abs().total_cmp(&(b - t).abs()))
                .expect("a true crossing on the arc");
            let speed = {
                let (s, c) = nearest.sin_cos();
                ((s / phi.cos()).powi(2) + c.powi(2)).sqrt()
            };
            let off = (t - nearest).abs() * speed;
            assert!(
                off <= band.escalate(),
                "depth {h}: root {t} is {off} m of arc from the crossing {nearest}"
            );
        }
    }
    assert!(
        certified >= 5,
        "the sweep certifies its deep crossings: {certified}"
    );
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod fuzz_rows {
    //! A counterexample search at millimetre scale and high eccentricity,
    //! the configurations where the ladder's root variable distorts arc
    //! length most, checked against the TRUE distance, at three bands.

    use core::f64::consts::TAU;

    use super::*;
    use crate::curve_face::conic_oracle::{distance, exact, unit};
    use geom_core::{Point3, Vec3};
    use test_utils::fuzz;

    /// **Every certified answer is true of the geometry.** For random
    /// ellipses (semi-axes 0.5–5 mm, eccentricity up to 25, either stored
    /// order) against random walls and spheres posed to cross
    /// them:
    ///
    /// - every certified root lies on the surface, its TRUE distance
    ///   inside the zero band;
    /// - a certified count is the true count of crossings, which the
    ///   exact oracle ([`exact::truth`]) places round the turn, a graze
    ///   pair however close included;
    /// - a `Miss` is never certified for a carrier that comes within `Kε`
    ///   of the surface in the residual the band classifies, or crosses it.
    ///
    /// At ε = 1e-6 the ladder alone certified roots up to 1.9e-5 m of arc
    /// off, 15 zero bands off the wall. The `Unsettled` count is printed.
    #[test]
    fn certified_answers_hold_against_the_true_distance() {
        hold_against_the_true_distance(&mut fuzz::start("conic_quadric::certified_answers_hold"));
    }

    /// **The pinned counterexample.** This seed reproduces the ladder's
    /// certified roots off the surface at ε = 1e-6 (an eccentric
    /// millimetre ellipse, its root several zero bands off the wall), the
    /// defect [`certified_answers_hold_against_the_true_distance`] found;
    /// the draws are too many to write out as a literal.
    #[test]
    fn the_ladders_off_surface_roots_stay_answered_truly() {
        hold_against_the_true_distance(&mut fuzz::pinned(
            "conic_quadric::the_ladders_off_surface_roots",
            0xdd46_6c66_b273_5249,
        ));
    }

    fn hold_against_the_true_distance(rng: &mut fuzz::Rng) {
        for eps in [1e-6, 1e-9, 1e-12] {
            let band = Band::new(eps, 10.0 * eps).unwrap();
            let (mut certified, mut misses, mut uncertain, mut escalated) = (0, 0, 0, 0);
            for i in 0..fuzz::scaled(600) {
                let n = unit(|lo, hi| rng.range(lo, hi));
                let u = unit(|lo, hi| rng.range(lo, hi));
                let big = rng.range(5e-4, 5e-3);
                let small = big / rng.range(1.0, 25.0);
                let (major, minor) = if rng.below(2) == 0 {
                    (big, small)
                } else {
                    (small, big)
                };
                let e = geom::Curve3::Ellipse(geom::Ellipse::new(
                    geom::Frame::new(
                        Point3::new(0.0, 0.0, 0.0),
                        n,
                        (u - n * u.dot(n)).normalize(),
                    ),
                    geom_core::Size::fixture(major),
                    geom_core::Size::fixture(minor),
                ));
                // A surface through a random point of the carrier, so the
                // pose crosses or grazes it more often than not.
                let through = e.eval(rng.range(0.0, TAU));
                let r = rng.range(2e-4, 3e-3);
                let w = unit(|lo, hi| rng.range(lo, hi));
                let x = Vec3::new(1.0, 0.0, 0.0);
                let s = if i % 2 == 0 {
                    geom::Surface::Cylinder {
                        frame: geom::Frame::new(
                            through + unit(|lo, hi| rng.range(lo, hi)).cross(w).normalize() * r,
                            w,
                            (x - w * x.dot(w)).normalize(),
                        ),
                        radius: geom::Radius::fixture(r, geom_core::Tol::witness()),
                    }
                } else {
                    geom::Surface::Sphere {
                        frame: geom::Frame::new(
                            through + unit(|lo, hi| rng.range(lo, hi)) * r,
                            w,
                            (x - w * x.dot(w)).normalize(),
                        ),
                        radius: geom::Radius::fixture(r, geom_core::Tol::witness()),
                    }
                };
                let t0 = rng.range(0.0, TAU);
                let t1 = t0 + rng.range(0.1, TAU);
                let Ok(found) = conic_quadric_roots(&e, t0, t1, &s, band) else {
                    escalated += 1;
                    continue;
                };
                // Judged on the arc alone; an arc whose end stands in band
                // is the end's to read, and is set aside.
                let truth = exact::truth(&e, &s);
                let on_arc = crate::curve_face::conic_oracle::arc_truth(
                    |t| crate::implicit_residual(&s, e.eval(t)),
                    (t0, t1),
                    &truth.roots,
                    10.0 * eps,
                );
                if on_arc.at_an_end {
                    continue;
                }
                let placed = |roots: &[f64]| {
                    roots
                        .iter()
                        .filter(|&&t| crate::curve_face::conic_oracle::on_arc((t0, t1), t))
                        .count()
                };
                let label = format!(
                    "ε {eps}, case {i}: {e:?} against {s:?} on [{t0}, {t1}] — {}",
                    fuzz::replay()
                );
                match found {
                    Ok(CircleRoots::Certified(found)) => {
                        let count = found.count();
                        certified += 1;
                        for &t in found.roots() {
                            let off = distance(&s, e.eval(t)).abs();
                            assert!(off <= eps, "{label}: root {t} lies {off} off the surface");
                        }
                        assert_eq!(
                            placed(found.roots()),
                            on_arc.roots.len(),
                            "{label}: certified {count}, {:?} on the arc",
                            on_arc.roots
                        );
                    }
                    Ok(CircleRoots::Miss) => {
                        misses += 1;
                        assert!(
                            on_arc.roots.is_empty() && on_arc.least >= 10.0 * eps,
                            "{label}: a Miss {} from the surface, true crossings {:?}",
                            on_arc.least,
                            on_arc.roots
                        );
                    }
                    Err(Unsettled::AtApex) => panic!("{label}: no apex on a sphere or a wall"),
                    Err(_) | Ok(CircleRoots::On(_)) => uncertain += 1,
                }
            }
            println!(
                "ε {eps}: {certified} certified, {misses} misses, {uncertain} uncertain, \
                 {escalated} escalated"
            );
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod graze_rows {
    //! Grazes at a vertex, by depths of a few bands either side of zero —
    //! the poses where a certified `Miss` is wrong if it is ever wrong —
    //! on circles and ellipses in either stored order, through the
    //! degree-2 doors' certified subdivision.

    use core::f64::consts::FRAC_PI_2;

    use super::*;
    use crate::curve_face::conic_oracle::{distance, unit};
    use geom_core::{Point3, Vec3};
    use test_utils::fuzz;

    #[test]
    fn no_certified_miss_on_a_graze() {
        let mut rng = fuzz::start("conic_quadric::no_certified_miss_on_a_graze");
        for eps in [1e-12, 1e-9] {
            let band = Band::new(eps, 10.0 * eps).unwrap();
            let (mut certified, mut misses, mut declined) = (0, 0, 0);
            for i in 0..fuzz::scaled(800) {
                let n = unit(|lo, hi| rng.range(lo, hi));
                let u = unit(|lo, hi| rng.range(lo, hi));
                let u_ref = (u - n * u.dot(n)).normalize();
                let big = rng.range(0.5, 5.0);
                let circle = i % 4 == 0;
                let small = if circle {
                    big
                } else {
                    big / rng.range(1.0, 40.0)
                };
                let (major, minor) = if rng.below(2) == 0 {
                    (big, small)
                } else {
                    (small, big)
                };
                let far = if rng.below(3) == 0 { 1000.0 } else { 1.0 };
                let center = Point3::new(
                    rng.range(-far, far),
                    rng.range(-far, far),
                    rng.range(-far, far),
                );
                let e = if circle {
                    geom::Curve3::circle(center, n, geom_core::Size::fixture(major), u_ref)
                } else {
                    geom::Curve3::Ellipse(geom::Ellipse::new(
                        geom::Frame::new(center, n, u_ref),
                        geom_core::Size::fixture(major),
                        geom_core::Size::fixture(minor),
                    ))
                };
                // A vertex: the ends of the stored axes.
                let k = rng.below(4);
                let vertex = FRAC_PI_2 * f64::from(u32::try_from(k).unwrap());
                let vertex_on_major = k.is_multiple_of(2);
                let p = e.eval(vertex);
                let outward = (p - center).normalize();
                let tangent = n.cross(outward);
                let gap = eps * rng.range(-40.0, 40.0);
                // Either a small sphere or wall just outside the vertex,
                // the carrier's distance from it least there; or the
                // vertex's OSCULATING sphere or wall, which meets the
                // carrier to fourth order (`F″ = 0` at the vertex), held
                // off by `gap` — the carrier's distance from it is
                // extreme at the vertex, least at the sharp vertex (the
                // osculating circle inside the carrier) and greatest at
                // the flat one.
                let osculating = !circle && rng.below(2) == 0;
                let (hub, r, wall_axis, least) = if osculating {
                    let this = if vertex_on_major {
                        major.abs()
                    } else {
                        minor.abs()
                    };
                    let other = if vertex_on_major {
                        minor.abs()
                    } else {
                        major.abs()
                    };
                    let rho = other * other / this;
                    let sharp = this >= other;
                    let shift = if sharp { gap } else { -gap };
                    (p - outward * (rho - shift), rho, n, sharp)
                } else {
                    let r = 10f64.powf(rng.range(-6.0, -4.0));
                    (p + outward * (r + gap), r, tangent, true)
                };
                let x = Vec3::new(1.0, 0.0, 0.0);
                let s = if rng.below(2) == 0 {
                    geom::Surface::Sphere {
                        frame: geom::Frame::new(hub, n, (x - n * x.dot(n)).normalize()),
                        radius: geom::Radius::fixture(r, geom_core::Tol::witness()),
                    }
                } else {
                    geom::Surface::Cylinder {
                        frame: geom::Frame::new(hub, wall_axis, outward),
                        radius: geom::Radius::fixture(r, geom_core::Tol::witness()),
                    }
                };
                let (t0, t1) = (vertex - 0.5, vertex + 0.5);
                let got = conic_quadric_roots(&e, t0, t1, &s, band);
                let distance = |q: Point3<f64>| distance(&s, q);
                let label = format!(
                    "ε {eps}, case {i}: gap {gap:e}, osculating {osculating}, {e:?} against {s:?} — {}",
                    fuzz::replay()
                );
                match got {
                    Ok(Ok(CircleRoots::Miss)) => {
                        misses += 1;
                        // Clear only when the extreme distance, at the
                        // vertex, is past the band on the far side.
                        let at = distance(p);
                        let clear = if least { at > eps } else { at < -eps };
                        assert!(clear, "{label}: a certified Miss ({at:e} at the vertex)");
                    }
                    Ok(Ok(CircleRoots::Certified(found))) => {
                        certified += 1;
                        for &t in found.roots() {
                            let off = distance(e.eval(t)).abs();
                            assert!(off <= eps, "{label}: root {t} lies {off} off");
                        }
                    }
                    _ => declined += 1,
                }
            }
            println!("ε {eps}: {certified} certified, {misses} misses, {declined} declined");
        }
    }
}
