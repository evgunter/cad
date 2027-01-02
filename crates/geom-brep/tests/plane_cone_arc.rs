//! **The plane×cone parabola and hyperbola, minted exactly** (C1): the
//! section's arc over a window is one rational quadratic held as a `C¹`
//! `Curve3::Nurbs` on simple knots, on both surfaces to rounding, its
//! weights the closed form's, and limb 2 certifies it on the cone through
//! the analytic rung-3 lane, where the pair's section states the bounds
//! that retire the tube (C2).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom::{Curve3, NurbsCurve3, Surface};
use geom_brep::intersect::{OpenConic, PlaneConeSection, SPAN_WEIGHT_MAX, plane_cone_section};
use geom_brep::{ExtentBall, Reach};
use geom_core::test_support::RawEnds as _;
use geom_core::{Interval, Point3, Real as _, Vec3};

use crate::shared::tol::band;

/// The cone of half-angle `alpha` about `z` with its apex at `(0, 0, 1)`.
fn cone(alpha: f64) -> Surface<f64> {
    Surface::Cone(geom::Cone::at_apex(
        geom::Frame::new(Point3::new(0.0, 0.0, 1.0), Vec3::unit_z(), Vec3::unit_x()),
        geom::ConeSlope::fixture_half_angle(alpha),
    ))
}

/// The plane through `q` with unit normal `n`.
fn plane(q: Point3<f64>, n: Vec3<f64>) -> Surface<f64> {
    let u = if n.x.abs() < 0.9 {
        Vec3::unit_x()
    } else {
        Vec3::unit_y()
    };
    Surface::Plane {
        frame: geom::Frame::new(q, n, (u - n * u.dot(n)).normalize()),
    }
}

/// A reach of `lever` metres about the apex.
fn reach(lever: f64) -> Reach<f64> {
    Reach::fixture(Point3::new(0.0, 0.0, 1.0), lever)
}

/// A point's distance from the double cone `cone(alpha)`: exact for a
/// point whose foot lies on its own nappe.
fn off_cone(alpha: f64, p: Point3<f64>) -> f64 {
    let h = p.z - 1.0;
    let rho = p.x.hypot(p.y);
    (rho * alpha.cos() - h.abs() * alpha.sin()).abs()
}

/// The arc's NURBS payload.
fn nurbs(arc: &Curve3<f64>) -> &NurbsCurve3<f64> {
    let Curve3::Nurbs(n) = arc else {
        panic!("the arc is a NURBS carrier, got {arc:?}")
    };
    n
}

/// The arc's worst distance from the plane `(q, n)` and from the cone
/// over `samples` points of its domain.
fn worst_residual(arc: &NurbsCurve3<f64>, alpha: f64, (q, n): (Point3<f64>, Vec3<f64>)) -> f64 {
    let (lo, hi) = arc.domain();
    (0..=4096)
        .map(|i| {
            let p = arc.eval(lo + (hi - lo) * f64::from(i) / 4096.0);
            ((p - q).dot(n)).abs().max(off_cone(alpha, p))
        })
        .fold(0.0, f64::max)
}

/// The section of `plane(q, n)` and `cone(alpha)`, as an open conic.
fn open(alpha: f64, q: Point3<f64>, n: Vec3<f64>) -> geom_brep::OpenConicSection<f64> {
    match plane_cone_section(&plane(q, n), &cone(alpha), &reach(4.0), band()) {
        Ok(PlaneConeSection::OpenConic(s)) => s,
        other => panic!("expected an open conic, got {other:?}"),
    }
}

/// The point of the plane `x = d`'s hyperbola on `cone(alpha)` at
/// height `y`, on the nappe `side`.
fn vertical_point(alpha: f64, d: f64, y: f64, side: f64) -> Point3<f64> {
    Point3::new(d, y, 1.0 + side * d.hypot(y) / alpha.tan())
}

/// **A hyperbolic arc lies on both surfaces to rounding, on either
/// branch and either way round, and its ends are the window's.** The
/// plane `x = 0.3` along the axis of the cone `α = π/6`, read on the
/// upper nappe's branch and the lower's, over a short window, one that
/// crosses the vertex, and one long enough to be halved; and a plane
/// tilted past the generator (`φ = 1.2`).
#[test]
fn a_hyperbolic_arc_lies_on_both_surfaces() {
    let alpha = core::f64::consts::FRAC_PI_6;
    let d = 0.3;
    let n = Vec3::unit_x();
    let q = Point3::new(d, 0.0, 0.0);
    let section = open(alpha, q, n);
    assert_eq!(section.conic(), OpenConic::Hyperbola);
    for side in [1.0, -1.0] {
        let branch = section
            .branch_at(Point3::new(d, 0.0, 1.0 + side), band())
            .expect("the seed names a branch");
        for (y0, y1) in [(0.1, 0.2), (-0.5, 0.8), (2.5, -3.0), (-0.01, 6.0)] {
            let (from, to) = (
                vertical_point(alpha, d, y0, side),
                vertical_point(alpha, d, y1, side),
            );
            let arc = branch
                .arc(from, to, band())
                .expect("the window is on the branch");
            let curve = nurbs(&arc);
            let (lo, hi) = curve.domain();
            let ends = curve
                .eval(lo)
                .distance(from)
                .max(curve.eval(hi).distance(to));
            let scale = (from - Point3::origin())
                .norm()
                .max((to - Point3::origin()).norm());
            let worst = worst_residual(curve, alpha, (q, n));
            println!(
                "[measured] hyperbola side {side} window ({y0}, {y1}): {} spans, worst \
                 residual {worst:e} at scale {scale}, ends {ends:e}",
                curve.weights().len() - 2
            );
            assert!(
                worst <= 32.0 * f64::EPSILON * scale && ends <= 8.0 * f64::EPSILON * scale,
                "side {side} window ({y0}, {y1}): worst {worst:e}, ends {ends:e}"
            );
        }
    }
    let phi = 1.2_f64;
    let n = Vec3::new(phi.sin(), 0.0, phi.cos());
    let q = Point3::new(0.0, 0.0, 4.0);
    let section = open(alpha, q, n);
    assert_eq!(section.conic(), OpenConic::Hyperbola);
    // Two points of the tilted plane's section on the upper nappe: its
    // trace on the cone at azimuths about the plane's lowest generator.
    let on_section = |azimuth: f64| {
        let g = Vec3::new(
            alpha.sin() * azimuth.cos(),
            alpha.sin() * azimuth.sin(),
            alpha.cos(),
        );
        let apex = Point3::new(0.0, 0.0, 1.0);
        let t = (q - apex).dot(n) / g.dot(n);
        apex + g * t
    };
    let (from, to) = (on_section(-2.1), on_section(1.5));
    let branch = section.branch_at(from, band()).expect("a branch");
    let arc = branch
        .arc(from, to, band())
        .expect("the window is on the branch");
    let worst = worst_residual(nurbs(&arc), alpha, (q, n));
    let scale = (from - Point3::origin())
        .norm()
        .max((to - Point3::origin()).norm());
    println!("[measured] tilted hyperbola: worst residual {worst:e} at scale {scale}");
    assert!(worst <= 32.0 * f64::EPSILON * scale, "tilted: {worst:e}");
}

/// **A seed names the branch on its own nappe whichever way the plane
/// leans across the axis.** The section's near and far branches swap
/// labels as `c = a·n` changes sign, and `branch_at` reads its side by
/// the same sign, so the branch a seed gets must not swap: the plane
/// `x = d` leaned by `ε` about `y` (`c = sin ε`, `ε` small of either
/// sign, and zero), with a seed above the apex and one below, gives each
/// the branch whose vertex is on the plane, on the cone and on the
/// seed's nappe, and the arc of it between two of the section's points
/// on that nappe (traced down the cone's generators) lies on both
/// surfaces.
#[test]
fn a_seed_names_its_own_nappes_branch_on_either_lean() {
    let alpha = core::f64::consts::FRAC_PI_6;
    let d = 0.3;
    let q = Point3::new(d, 0.0, 0.0);
    let apex = Point3::new(0.0, 0.0, 1.0);
    for lean in [1e-3, 1e-12, 0.0, -0.0, -1e-12, -1e-3] {
        let n = Vec3::new(f64::cos(lean), 0.0, f64::sin(lean));
        let section = open(alpha, q, n);
        assert_eq!(section.conic(), OpenConic::Hyperbola, "lean {lean:e}");
        // The plane's trace on the generator at `azimuth`: above the
        // apex where the generator's `x` is positive, below it where
        // negative.
        let on_section = |azimuth: f64| {
            let g = Vec3::new(
                alpha.sin() * azimuth.cos(),
                alpha.sin() * azimuth.sin(),
                alpha.cos(),
            );
            apex + g * ((q - apex).dot(n) / g.dot(n))
        };
        for (side, azimuths) in [(1.0, (-0.9, 0.6)), (-1.0, (2.2, -2.5))] {
            let branch = section
                .branch_at(Point3::new(d, 0.0, 1.0 + side), band())
                .expect("the seed names a branch");
            let v = branch.vertex();
            let (on_plane, on_cone) = ((v - q).dot(n).abs(), off_cone(alpha, v));
            assert!(
                on_plane <= 1e-14 && on_cone <= 1e-14 && (v.z - 1.0) * side > 0.1,
                "lean {lean:e} side {side}: the branch's vertex {v:?} is not on the seed's \
                 nappe's branch (plane {on_plane:e}, cone {on_cone:e})"
            );
            let (from, to) = (on_section(azimuths.0), on_section(azimuths.1));
            let arc = branch
                .arc(from, to, band())
                .expect("the window is on the seed's branch");
            let worst = worst_residual(nurbs(&arc), alpha, (q, n));
            assert!(
                worst <= 64.0 * f64::EPSILON,
                "lean {lean:e} side {side}: worst residual {worst:e}"
            );
        }
    }
}

/// **An arc of any length is one `C¹` carrier whose spans each weigh at
/// most [`SPAN_WEIGHT_MAX`] and turn through at most a right angle, on
/// knots no pose moves.**
/// On the plane `x = d` the hyperbola is `y = d·sinh t`, so a window's
/// ends stand `ρ = exp|asinh(y₁/d) − asinh(y₀/d)|` apart in `e^t`: the arc
/// has the least `n` spans with `ρ < 4ⁿ`, on the knots `0, 1, 5, 21, …`,
/// each inner one simple, and one whose ends' tangents, along
/// `(sinh t, cosh t·tan α)`, stand past a right angle is halved at the
/// middle of its knots. The ends' own weights and each span's are read
/// against that closed form: the whole arc's end weights stand `ρ`
/// apart, and a span's three homogeneous Bézier weights `(a, m, b)` give
/// `m/√(ab)`, over 1 on a hyperbola. A window and its reverse take one
/// form.
#[test]
fn an_arc_of_any_length_is_smooth_and_evenly_weighted() {
    let alpha = core::f64::consts::FRAC_PI_6;
    let mut halved = 0;
    for (d, (y0, y1)) in [
        (0.3, (0.1, 0.2)),
        (0.3, (-0.5, 0.8)),
        (0.3, (6.0, -0.01)),
        (0.3, (-40.0, 30.0)),
        (0.3, (700.0, -400.0)),
        (1e-3, (-1.0, 1.0)),
        (1e-6, (-1.0, 1.0)),
        (1e-6, (1.0, 0.25)),
    ] {
        if d < 1e2 * band().zero() {
            println!("SKIPPED d {d:e}: in reach of the band at the apex");
            continue;
        }
        let (q, n) = (Point3::new(d, 0.0, 0.0), Vec3::unit_x());
        let (from, to) = (
            vertical_point(alpha, d, y0, 1.0),
            vertical_point(alpha, d, y1, 1.0),
        );
        let arc = open(alpha, q, n)
            .branch_at(from, band())
            .expect("a branch")
            .arc(from, to, band())
            .expect("an arc");
        let curve = nurbs(&arc);
        let label = format!("d {d:e} ({y0}, {y1})");
        let t = |y: f64| (y / d).asinh();
        let rho = (t(y1) - t(y0)).abs().exp();
        let mut spans = 1;
        while rho >= 4.0_f64.powi(spans) {
            spans += 1;
        }
        let mut ladder = vec![0.0];
        for i in 0..spans as usize {
            ladder.push(4.0 * ladder[i] + 1.0);
        }
        let last = ladder[ladder.len() - 1];
        // The tangent at a knot, `e^t` running from one end's to the other's.
        let up = t(y1) > t(y0);
        let tangent = |k: f64| {
            let grown = (1.0 + k * (rho - 1.0) / last).ln();
            let t = t(y0) + if up { grown } else { -grown };
            (t.sinh(), t.cosh() * alpha.tan())
        };
        let mut breaks = vec![0.0];
        let mut due: Vec<f64> = ladder[1..].iter().rev().copied().collect();
        while let Some(&to) = due.last() {
            let from = breaks[breaks.len() - 1];
            let (p, q) = (tangent(from), tangent(to));
            if p.0 * q.0 + p.1 * q.1 < 0.0 {
                due.push(f64::midpoint(from, to));
            } else {
                breaks.push(to);
                due.pop();
            }
        }
        halved += usize::from(breaks.len() > ladder.len());
        let spans = breaks.len() - 1;
        let flat: Vec<f64> = [0.0; 2]
            .into_iter()
            .chain(breaks.iter().copied())
            .chain([breaks[spans]; 2])
            .collect();
        assert_eq!(
            curve.knot_values().values(),
            &flat[..],
            "{label}: the knots"
        );
        let w = curve.weights();
        assert_eq!(w.len(), spans + 2, "{label}: one control a span and two");
        assert!(
            (w[spans + 1] / w[0] - rho).abs() <= 1e-12 * rho,
            "{label}: the ends' weights {} and {} against ρ {rho}",
            w[0],
            w[spans + 1]
        );
        // A quadratic's weight at a knot is the weight function's own
        // value there, linear on the hyperbola in the knot.
        let at = |k: f64| 1.0 + k * (rho - 1.0) / breaks[spans];
        for i in 0..spans {
            let shared = w[i + 1] / (at(breaks[i]) * at(breaks[i + 1])).sqrt();
            assert!(
                shared > 1.0 && shared <= SPAN_WEIGHT_MAX * (1.0 + 1e-12),
                "{label} span {i}: weight {shared}"
            );
        }
        let scale = (from - Point3::origin())
            .norm()
            .max((to - Point3::origin()).norm());
        let worst = breaks
            .windows(2)
            .flat_map(|b| (0..=16).map(move |i| b[0] + (b[1] - b[0]) * f64::from(i) / 16.0))
            .map(|u| {
                let p = curve.eval(u);
                off_cone(alpha, p).max((p - q).dot(n).abs())
            })
            .fold(0.0, f64::max);
        println!("[measured] {label}: {spans} spans, ρ {rho:e}, worst residual {worst:e}");
        assert!(
            worst <= 32.0 * f64::EPSILON * scale,
            "{label}: worst residual {worst:e} at scale {scale}"
        );
    }
    assert!(halved > 0, "no window has a span past a right angle");
}

/// **A parabola pose gives unit weights, its spans halved to a right
/// angle's turn.** The plane tilted to the generator, `φ = π/2 − α`, on
/// cones from a needle to a flat one. In the slope `μ` the tangent runs
/// along `(2μ, 1)`, so `[−3/2, 2]` turns through more than a right angle
/// and so does its first half, `[−3/2, 1/4]`; the pieces left do not.
#[test]
fn a_parabola_has_unit_weights() {
    for alpha in [0.05, core::f64::consts::FRAC_PI_6, 1.3] {
        let phi = core::f64::consts::FRAC_PI_2 - alpha;
        let n = Vec3::new(phi.sin(), 0.0, phi.cos());
        let q = Point3::new(0.0, 0.0, 3.0);
        let section = open(alpha, q, n);
        assert_eq!(section.conic(), OpenConic::Parabola, "α {alpha}");
        let branch = section
            .branch_at(q, band())
            .expect("the parabola's one branch");
        let vertex = branch.vertex();
        // Two section points: the vertex's own generator plane is `y = 0`,
        // so step off it along `v̂ = n × û = ±y` and read the branch's
        // own point there, then check it against the cone independently.
        let (from, to) = (branch.point(-1.5), branch.point(2.0));
        let arc = branch.arc(from, to, band()).expect("an arc");
        let curve = nurbs(&arc);
        assert_eq!(
            (curve.weights(), curve.knot_values().values()),
            (
                &[1.0; 5][..],
                &[0.0, 0.0, 0.0, 0.25, 0.5, 1.0, 1.0, 1.0][..]
            ),
            "α {alpha}: three spans, unit weights"
        );
        let scale = (from - Point3::origin())
            .norm()
            .max((to - Point3::origin()).norm())
            .max((vertex - Point3::origin()).norm());
        let worst = worst_residual(curve, alpha, (q, n));
        println!("[measured] parabola α {alpha}: worst residual {worst:e} at scale {scale}");
        assert!(worst <= 32.0 * f64::EPSILON * scale, "α {alpha}: {worst:e}");
    }
}

/// **A window off the branch, or of one point, refuses.**
#[test]
fn a_window_off_the_branch_refuses() {
    let alpha = core::f64::consts::FRAC_PI_6;
    let d = 0.3;
    let section = open(alpha, Point3::new(d, 0.0, 0.0), Vec3::unit_x());
    let branch = section
        .branch_at(Point3::new(d, 0.0, 2.0), band())
        .expect("a branch");
    let on = vertical_point(alpha, d, 0.5, 1.0);
    let off = on + Vec3::new(0.0, 0.0, 1e-3);
    assert!(
        matches!(
            branch.arc(on, off, band()),
            Err(geom_brep::ConicArcError::WindowOffSection {
                end: geom_brep::intersect::WindowEnd::To,
                ..
            })
        ),
        "a window end a millimetre off the branch refuses"
    );
    // The lower branch's point read on the upper branch.
    let below = vertical_point(alpha, d, 0.5, -1.0);
    assert!(
        matches!(
            branch.arc(below, on, band()),
            Err(geom_brep::ConicArcError::WindowOffSection { .. })
        ),
        "the other branch's point refuses"
    );
    assert!(
        matches!(
            branch.arc(on, on, band()),
            Err(geom_brep::ConicArcError::EmptyWindow)
        ),
        "a one-point window refuses"
    );
}

/// **Limb 2 certifies the arc on the cone and on the plane, and the
/// section's bounds retire the tube** (C2): the plane×cone section states
/// the crossing angle's floor over each window and the clearance of the
/// tube it buys, so the analytic rung-3 lane owes no tube, which has no
/// cone enclosure.
#[test]
fn limb_two_certifies_the_arc_and_the_sections_bounds_retire_the_tube() {
    let alpha = core::f64::consts::FRAC_PI_6;
    let d = 0.3;
    let n = Vec3::unit_x();
    let q = Point3::new(d, 0.0, 0.0);
    let section = open(alpha, q, n);
    let branch = section
        .branch_at(Point3::new(d, 0.0, 2.0), band())
        .expect("a branch");
    for (y0, y1) in [(-0.5, 0.8), (-0.01, 6.0)] {
        let arc = branch
            .arc(
                vertical_point(alpha, d, y0, 1.0),
                vertical_point(alpha, d, y1, 1.0),
                band(),
            )
            .expect("an arc");
        let curve = nurbs(&arc);
        let got =
            geom_brep::analytic_rung3(curve, curve.domain(), &plane(q, n), &cone(alpha), band());
        assert_eq!(
            got.map(|_| ()),
            Ok(()),
            "({y0}, {y1}): limb 2 holds and the tube is retired"
        );
    }
}

/// **The extent of a steep arc, bracketed.** On a hyperbolic arc of a
/// needle cone, symmetric about its vertex and turning nearly a half
/// turn, the farthest pair of points is the vertex and an end, not the
/// two ends: the chord is under a fifth of the diameter. The bound from
/// below (`edge_extent_inf`) reads sixteen even steps of the parameter,
/// which runs evenly along the far limb, so its first step stands at most
/// a sixteenth of that limb from the vertex and it comes within a
/// sixteenth of the diameter; the bound from above
/// (`edge_extent_sup`, the control net's farthest pair) stays over it. A lever from below that
/// stopped at the chord would let a margin Positive at the diameter
/// read a definite Zero.
#[test]
fn the_extent_on_a_steep_arc() {
    for (alpha, (y0, y1), steep) in [
        (core::f64::consts::FRAC_PI_6, (-2.0, 2.0), false),
        (0.1, (-2.0, 2.0), true),
        (0.05, (-6.0, 6.0), true),
        (0.1, (-1.0, 4.0), false),
    ] {
        let d = 0.3;
        let section = open(alpha, Point3::new(d, 0.0, 0.0), Vec3::unit_x());
        let branch = section
            .branch_at(Point3::new(d, 0.0, 2.0), band())
            .expect("a branch");
        let (from, to) = (
            vertical_point(alpha, d, y0, 1.0),
            vertical_point(alpha, d, y1, 1.0),
        );
        let arc = branch.arc(from, to, band()).expect("an arc");
        let curve = nurbs(&arc);
        let (lo, hi) = curve.domain();
        let pts: Vec<Point3<f64>> = (0..=256)
            .map(|i| curve.eval(lo + (hi - lo) * f64::from(i) / 256.0))
            .collect();
        let diameter = pts
            .iter()
            .flat_map(|a| pts.iter().map(move |b| a.distance(*b)))
            .fold(0.0, f64::max);
        let chord = from.distance(to);
        let inf = geom_brep::edge_extent_inf(&arc, lo, hi).length();
        let sup = geom_brep::edge_extent_sup(&arc, lo, hi).length();
        println!(
            "[measured] steep arc α {alpha}, y {y0}..{y1}: chord {chord}, diameter {diameter}, \
             inf {inf}, sup {sup}, chord/D {}, inf/D {}, sup/D {}",
            chord / diameter,
            inf / diameter,
            sup / diameter
        );
        assert_eq!(
            chord < 0.25 * diameter,
            steep,
            "α {alpha}: the chord reads {} of the diameter",
            chord / diameter
        );
        assert!(
            inf <= diameter * (1.0 + 1e-12),
            "α {alpha}: the bound from below {inf} exceeds the diameter {diameter}"
        );
        assert!(
            inf >= diameter * (15.0 / 16.0),
            "α {alpha}: the bound from below {inf} is short of the diameter {diameter} \
             (the chord is {chord})"
        );
        assert!(
            sup >= diameter,
            "α {alpha}: the bound from above {sup} is short of the diameter {diameter}"
        );
    }
}

/// The point of the section of the plane `(q, n)`, `n` square to `y`,
/// with `cone(alpha)` at height `y` along `ŷ`, on the branch that stays
/// finite as the plane tilts to a generator: solved in the world frame,
/// apart from the mint's own frame, as the quadratic
/// `A·x² + B·x + C = 0` in the plane coordinate `x` along `n × ŷ`, its
/// grazing coefficient `A = (n_z·cos α − n_x·sin α)(n_z·cos α +
/// n_x·sin α)` read with its cancellation compensated.
fn section_at_height(alpha: f64, (q, n): (Point3<f64>, Vec3<f64>), y: f64) -> Point3<f64> {
    let (sa, ca) = alpha.sin_cos();
    let p = n.x * sa;
    let grazing = n.z.mul_add(ca, -p) - n.x.mul_add(sa, -p);
    let a = grazing * n.z.mul_add(ca, p);
    let h0 = q.z - 1.0;
    let b = 2.0 * (q.x * n.z * ca * ca + h0 * n.x * sa * sa);
    let c = (q.x * q.x + y * y) * ca * ca - h0 * h0 * sa * sa;
    let x = -2.0 * c / (b + (b * b - 4.0 * a * c).sqrt().copysign(b));
    Point3::new(q.x + x * n.z, y, q.z - x * n.x)
}

/// **A hyperbolic arc's points are the section's own, near the
/// parabola too.** The residual against the two surfaces cannot see an
/// arc that slides along its own curve, so the window's ends and every
/// sampled point of the arc are held to the section's point at the same
/// height, solved apart from the mint ([`section_at_height`]). The
/// planes tilt past the generator by `tilt`, from a plain hyperbola to
/// grazing ones whose far branch stands kilometres off, over windows
/// reaching tens of metres down the near branch.
#[test]
fn an_arc_is_the_sections_own_points_near_the_parabola() {
    let pi6 = core::f64::consts::FRAC_PI_6;
    for (alpha, tilt, reach) in [
        (pi6, 0.3, 2.0),
        (pi6, 1e-2, 20.0),
        (pi6, 1e-3, 20.0),
        (pi6, 1e-4, 60.0),
        (pi6, 1e-5, 60.0),
        (0.05, 1e-3, 5.0),
        (1.3, 1e-3, 20.0),
    ] {
        let phi = core::f64::consts::FRAC_PI_2 - alpha + tilt;
        let n = Vec3::new(phi.sin(), 0.0, phi.cos());
        let q = Point3::new(0.0, 0.0, 3.0);
        let section = open(alpha, q, n);
        assert_eq!(
            section.conic(),
            OpenConic::Hyperbola,
            "α {alpha} tilt {tilt}"
        );
        let at = |y: f64| section_at_height(alpha, (q, n), y);
        let (from, to) = (at(-reach), at(0.8 * reach));
        let branch = section.branch_at(from, band()).expect("a branch");
        let scale = (from - Point3::origin())
            .norm()
            .max((to - Point3::origin()).norm());
        // The budget: the closed form's rounding, plus what the conic-type
        // discriminant's own rounding moves a point at `X` from the vertex
        // along the curve, at most `X²·δK/|L|` with `δK ≤ ε·M²` (`D` is a
        // difference of two products whose sum is `M`, each rounded to
        // half an ulp): a grazing plane's far section is ill-conditioned
        // in the plane, and that rounding of `D` is all it may cost.
        let (sa, ca) = alpha.sin_cos();
        let m = sa * n.x.hypot(n.y) + ca * n.z.abs();
        let l = 2.0 * (Point3::new(0.0, 0.0, 1.0) - q).dot(n).abs() * sa * ca;
        let vertex = branch.vertex();
        let budget = |p: Point3<f64>| {
            let x = p.distance(vertex);
            f64::EPSILON * (4.0 * scale + m * m * x * x / l)
        };
        // The end meter reads an absolute gap, so where the budget at an
        // end reaches the band the window may refuse on that rounding
        // alone (module docs, "The window"); then only the refusal's
        // grounds are checked.
        let arc = match branch.arc(from, to, band()) {
            Ok(arc) => arc,
            Err(
                e @ (geom_brep::ConicArcError::Escalated(_)
                | geom_brep::ConicArcError::WindowOffSection { .. }),
            ) => {
                let reach_of_rounding = budget(from).max(budget(to));
                println!(
                    "SKIPPED α {alpha} tilt {tilt}: the end meter refused ({e}) where the ends' \
                     rounding budget {reach_of_rounding:e} m meets the band {:e} m",
                    band().zero()
                );
                assert!(
                    reach_of_rounding >= band().zero(),
                    "α {alpha} tilt {tilt}: refused ({e}) with an end budget of \
                     {reach_of_rounding:e} m, under the band"
                );
                continue;
            }
            Err(e) => panic!("α {alpha} tilt {tilt}: the window is on the branch, got {e}"),
        };
        let curve = nurbs(&arc);
        let (lo, hi) = curve.domain();
        let worst = |p: Point3<f64>, truth: Point3<f64>| p.distance(truth) / budget(truth);
        let ends = worst(curve.eval(lo), from).max(worst(curve.eval(hi), to));
        let points = (0..=4096)
            .map(|i| {
                let p = curve.eval(lo + (hi - lo) * f64::from(i) / 4096.0);
                worst(p, at(p.y))
            })
            .fold(0.0, f64::max);
        println!(
            "[measured] α {alpha} tilt {tilt} window y ({}, {}): {} spans at scale {scale}, \
             ends {ends:.3} of the budget, points {points:.3}",
            -reach,
            0.8 * reach,
            curve.weights().len() - 2
        );
        assert!(
            ends <= 1.0 && points <= 1.0,
            "α {alpha} tilt {tilt}: ends {ends:.3} of the budget, points {points:.3}"
        );
    }
}

/// **A branch in reach of the region is listed, one clear of it is not,
/// and an arc runs past the region.** The plane `x = 0.3`'s upper branch,
/// and a ball under its vertex by a gap counted in the band's escalation
/// widths: it is listed at any gap up to the pad's, so at one in band too,
/// and dropped past it. A ball whose widest point stands on the branch
/// has the arc's end that far off it as the pad is wide. Red where the
/// region is read with no pad.
#[test]
fn an_arc_over_a_region_is_read_to_the_regions_pad() {
    let alpha = core::f64::consts::FRAC_PI_6;
    let d = 0.3;
    let section = open(alpha, Point3::new(d, 0.0, 0.0), Vec3::unit_x());
    let vertex = vertical_point(alpha, d, 0.0, 1.0);
    let branch = section.branch_at(vertex, band()).expect("a branch");
    let width = band().escalate();
    for (gap, listed) in [
        (-4.0, true),
        (-0.5, true),
        (0.0, true),
        (0.5, true),
        (1.5, true),
        (6.0, false),
        (1e3, false),
    ] {
        let ball = ExtentBall::fixture(vertex - Vec3::unit_z() * (0.2 + gap * width), 0.2);
        let arc = branch.arc_over(ball, band());
        assert_eq!(arc.is_some(), listed, "{gap} widths off: {arc:?}");
        if let Some(arc) = arc {
            arc.expect("an arc");
        }
    }
    let widest = vertical_point(alpha, d, 0.5, 1.0);
    let ball = ExtentBall::fixture(Point3::new(d, 0.0, widest.z), 0.5);
    let arc = branch.arc_over(ball, band()).expect("listed");
    let curve = arc.expect("an arc");
    let (lo, hi) = nurbs(&curve).domain();
    for t in [lo, hi] {
        let off = ball.stand_off(curve.eval(t));
        assert!(off > 2.0 * width, "the arc's end stands {off:e} off");
    }
}

/// **A section decided a parabola is minted as the conic it is.** The
/// plane tilted off the generator by a fifth of what the band reads as
/// parallel across the reach, either way: the arc is on the cone and the
/// plane to rounding over a window that runs metres along it, where a
/// parabola through the same vertex stands orders further off. Red
/// where the section's `K` is dropped.
#[test]
fn a_near_parabola_is_on_the_cone_to_rounding() {
    let alpha = core::f64::consts::FRAC_PI_6;
    let phi = core::f64::consts::FRAC_PI_2 - alpha;
    for side in [-1.0, 1.0] {
        let lean = side * 0.2 * band().zero() / 4.0;
        let n = Vec3::new((phi + lean).sin(), 0.0, (phi + lean).cos());
        let q = Point3::new(0.0, 0.0, 1.5);
        let section = open(alpha, q, n);
        assert_eq!(section.conic(), OpenConic::Parabola, "lean {lean:e}");
        let branch = section.branch_at(q, band()).expect("one branch");
        let arc = branch
            .arc(branch.point(-9.0), branch.point(8.0), band())
            .expect("an arc");
        let ends = nurbs(&arc).control().iter();
        let scale = ends
            .map(|p| (*p - Point3::origin()).norm())
            .fold(0.0, f64::max);
        let worst = worst_residual(nurbs(&arc), alpha, (q, n));
        println!("[measured] lean {lean:e}: worst residual {worst:e} at scale {scale}");
        assert!(
            worst <= 32.0 * f64::EPSILON * scale,
            "lean {lean:e}: {worst:e}"
        );
    }
}

/// **At an enclosure the hyperbola's arc is minted with the weights it
/// reads off its window's ends, held as the intervals they are, and the
/// parabola's with weights of one**: every point of the hyperbola's lies on
/// the plane and the cone.
#[test]
fn an_enclosure_mints_the_parabola_and_the_hyperbola() {
    let at = Interval::from_f64;
    let up = Vec3::unit_z();
    let alpha = core::f64::consts::FRAC_PI_6;
    let apex = Point3::new(at(0.0), at(0.0), at(1.0));
    let cone = Surface::Cone(geom::Cone::at_apex(
        geom::Frame::new(apex, up, Vec3::unit_x()),
        geom::ConeSlope::fixture_half_angle(at(alpha)),
    ));
    let reach = Reach::fixture(apex, at(4.0));
    let arc = |q: Point3<Interval>, n: Vec3<Interval>| {
        let plane = Surface::Plane {
            frame: geom::Frame::new(q, n, Vec3::unit_y()),
        };
        let Ok(PlaneConeSection::OpenConic(s)) = plane_cone_section(&plane, &cone, &reach, band())
        else {
            panic!("an open conic")
        };
        let branch = s.branch_at(s.vertices()[0], band()).expect("a branch");
        (
            s.conic(),
            branch.arc_over(reach.ball(), band()).expect("listed"),
        )
    };
    // Leaning off the axis, so that which vertex is the near one is settled.
    let lean = at(0.2);
    let (conic, got) = arc(
        Point3::new(at(0.3), at(0.0), at(0.0)),
        Vec3::new(lean.cos(), at(0.0), lean.sin()),
    );
    assert_eq!(conic, OpenConic::Hyperbola);
    let Ok(Curve3::Nurbs(curve)) = got else {
        panic!("the hyperbola's arc: {got:?}")
    };
    assert!(
        curve.point_weights().is_none(),
        "{:?}",
        curve.held_weights()
    );
    let (t0, t1) = curve.knot_values().domain();
    for k in 0..=16 {
        let p = curve.eval(t0 + (t1 - t0) * at(f64::from(k) / 16.0));
        let off_plane = (p.x - at(0.3)) * lean.cos() + p.z * lean.sin();
        let (r, h) = ((p.x.powi(2) + p.y.powi(2)).sqrt(), p.z - at(1.0));
        let off_cone = r - h.abs() * at(alpha).tan();
        for off in [off_plane, off_cone] {
            assert!(
                off.lo() <= 0.0 && 0.0 <= off.hi() && off.hi() - off.lo() < 1e-10,
                "{k}/16 of the way: {off:?} off"
            );
        }
    }
    let phi = at(core::f64::consts::FRAC_PI_2) - at(alpha);
    let (conic, got) = arc(
        Point3::new(at(0.0), at(0.0), at(1.5)),
        Vec3::new(phi.sin(), at(0.0), phi.cos()),
    );
    assert_eq!(conic, OpenConic::Parabola);
    let Ok(Curve3::Nurbs(curve)) = got else {
        panic!("the parabola's arc: {got:?}")
    };
    assert_eq!(curve.constant_weight(), Some(1.0));
}
