//! **A chart's partials read along a direction, in the carrier's frame**
//! ([`Surface::jet_along`]).

use geom_core::{Bounds, Interval, Real, Vec3};

use super::Surface;

/// Reviewer mutant switch (PR 9652 review): `CAD_REVIEW_MUTANT`.
#[doc(hidden)]
pub fn review_mutant(name: &str) -> bool {
    static M: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    M.get_or_init(|| std::env::var("CAD_REVIEW_MUTANT").unwrap_or_default()) == name
}
use crate::curves::boxes::ArcWindow;
use crate::frame::Frame;

/// **A chart's first and second partials dotted with a direction `n`**
/// over a chart rectangle: `n·S_u`, `n·S_v`, `n·S_uu`, `n·S_uv`, `n·S_vv`,
/// each enclosed over the rectangle ([`Surface::jet_along`]).
#[derive(Clone, Copy, Debug)]
pub struct JetAlong {
    /// `n·S_u`.
    pub du: Interval,
    /// `n·S_v`.
    pub dv: Interval,
    /// `n·S_uu`.
    pub duu: Interval,
    /// `n·S_uv`.
    pub duv: Interval,
    /// `n·S_vv`.
    pub dvv: Interval,
}

impl Surface<Interval> {
    /// **[`Surface::jet`]'s partials dotted with `n`, over the chart
    /// rectangle `u × v`**, read in the carrier's frame: each frame leg is
    /// dotted with `n` before any function of the parameters multiplies
    /// it, so the result is a rigid invariant of the carrier and `n`
    /// together.
    ///
    /// On a revolved carrier every partial is `R(u)·f(v) + z·g(v)` or
    /// `T(u)·f(v)`, with `z = n·axis`, `R(u) = p·cos u + q·sin u` the
    /// radial direction's and `T(u) = q·cos u − p·sin u` the
    /// tangential's, `(p, q) = (n·u_ref, n·v_ref)`. Each harmonic's range
    /// over the azimuth window is [`ArcWindow::extent`]'s, so where `n`
    /// lies along the axis (`p`, `q` a rounding) the `u` window costs only
    /// that rounding, however wide. The same partials enclosed per world
    /// component and then dotted with `n` keep each component's
    /// `cos u`/`sin u` swing, which cancels only where the frame lies along
    /// the world's axes.
    ///
    /// `None` on a spline or approximated chart, which has no frame, and
    /// where a reading is not certified (a poisoned datum or window).
    #[must_use]
    pub fn jet_along(&self, n: Vec3<Interval>, u: (f64, f64), v: (f64, f64)) -> Option<JetAlong> {
        let zero = Interval::zero();
        let v = Interval::from_bounds(v.0.min(v.1), v.0.max(v.1));
        let window = ArcWindow::new(
            Interval::from_bounds(u.0, u.0),
            Interval::from_bounds(u.1, u.1),
        );
        let harmonic = |p: Interval, q: Interval| {
            let (lo, hi) = window.extent(zero, p, q);
            if review_mutant("ends") {
                let at = |t: f64| {
                    let (s, c) = Interval::from_f64(t).sin_cos();
                    p * c + q * s
                };
                let (a, b) = (at(u.0), at(u.1));
                return Some(Interval::from_bounds(a.lo().min(b.lo()), a.hi().max(b.hi())));
            }
            (lo.is_certified() && hi.is_certified())
                .then(|| Interval::from_bounds(lo.lo(), hi.hi()))
        };
        // `(R(u), T(u), z)` over the window.
        let legs = |frame: &Frame<Interval>| {
            let (p, q) = (n.dot(frame.u_ref()), n.dot(frame.v_ref()));
            if review_mutant("leg_sign") {
                return Some((harmonic(p, q)?, harmonic(-q, p)?, n.dot(frame.axis())));
            }
            if review_mutant("leg_sign_q") {
                return Some((harmonic(p, -q)?, harmonic(-q, -p)?, n.dot(frame.axis())));
            }
            if review_mutant("cos_sin") {
                return Some((harmonic(q, p)?, harmonic(q, -p)?, n.dot(frame.axis())));
            }
            Some((harmonic(p, q)?, harmonic(q, -p)?, n.dot(frame.axis())))
        };
        // A revolved circle of radius `minor` about a centre `major` off
        // the axis: the sphere is `major = 0`.
        let revolved = |frame: &Frame<Interval>, major: Interval, minor: Interval| {
            let (r, t, z) = legs(frame)?;
            let (s_v, c_v) = v.sin_cos();
            let reach = major + minor * c_v;
            Some(JetAlong {
                du: t * reach,
                dv: (z * c_v - r * s_v) * minor,
                duu: -(r * reach),
                duv: if review_mutant("no_cross") { zero } else { -(t * (minor * s_v)) },
                dvv: -((r * c_v + z * s_v) * minor),
            })
        };
        let out = match self {
            Surface::Plane { frame } => JetAlong {
                du: n.dot(frame.u_ref()),
                dv: n.dot(frame.v_ref()),
                duu: zero,
                duv: zero,
                dvv: zero,
            },
            Surface::Cylinder { frame, radius } => {
                let (r, t, z) = legs(frame)?;
                JetAlong {
                    du: t * radius.get(),
                    dv: z,
                    duu: -(r * radius.get()),
                    duv: zero,
                    dvv: zero,
                }
            }
            Surface::Cone { frame, half_angle } => {
                let (r, t, z) = legs(frame)?;
                let (s_a, c_a) = half_angle.sin_cos();
                JetAlong {
                    du: t * (v * s_a),
                    dv: z * c_a + r * s_a,
                    duu: -(r * (v * s_a)),
                    duv: if review_mutant("no_cross") { zero } else { t * s_a },
                    dvv: zero,
                }
            }
            Surface::Sphere { frame, radius } => revolved(frame, zero, radius.get())?,
            Surface::Torus { frame, ring } => {
                revolved(frame, ring.major_radius(), ring.minor_radius())?
            }
            Surface::Spindle { frame, sheet } => {
                revolved(frame, sheet.major_radius(), sheet.minor_radius())?
            }
            Surface::Nurbs(_) | Surface::Approx(_) => {
                if review_mutant("spline_zero") {
                    return Some(JetAlong { du: zero, dv: zero, duu: zero, duv: zero, dvv: zero });
                }
                return None;
            }
        };
        [out.du, out.dv, out.duu, out.duv, out.dvv]
            .iter()
            .all(|x| x.is_certified())
            .then_some(out)
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::panic)]

    use core::f64::consts::TAU;

    use geom_core::{Bounds, Interval, Point3, Real, Tol, Vec3};
    use test_utils::fuzz::{self, Rng};

    use crate::{Frame, HalfAngle, Radius, RingTorus, SpindleSheet, Surface};

    test_utils::gated_to!["crates/geom/src/curves/boxes.rs"];

    fn iv(x: f64) -> Interval {
        Interval::from_f64(x)
    }

    fn unit(rng: &mut Rng) -> Vec3<f64> {
        loop {
            let v = Vec3::new(
                rng.range(-1.0, 1.0),
                rng.range(-1.0, 1.0),
                rng.range(-1.0, 1.0),
            );
            if v.norm() > 0.2 {
                return v.normalize();
            }
        }
    }

    /// One of each framed kind on the frame `(origin, axis, u_ref)`, with
    /// the latitude window each chart's `v` is drawn from.
    fn kinds(o: Point3<f64>, axis: Vec3<f64>, u_ref: Vec3<f64>) -> Vec<(Surface<f64>, (f64, f64))> {
        let frame = Frame::new(o, axis, u_ref);
        let tol = Tol::witness();
        vec![
            (Surface::Plane { frame }, (-2.0, 2.0)),
            (
                Surface::Cylinder {
                    frame,
                    radius: Radius::fixture(0.7, tol),
                },
                (-2.0, 2.0),
            ),
            (
                Surface::Cone {
                    frame,
                    half_angle: HalfAngle::fixture(0.4),
                },
                (0.0, 2.0),
            ),
            (
                Surface::Sphere {
                    frame,
                    radius: Radius::fixture(0.9, tol),
                },
                (-1.5, 1.5),
            ),
            (
                Surface::Torus {
                    frame,
                    ring: RingTorus::fixture(1.3, 0.4, tol),
                },
                (0.0, TAU),
            ),
            (
                Surface::Spindle {
                    frame,
                    sheet: SpindleSheet::fixture(0.3, 0.8, tol),
                },
                (-1.0, 1.0),
            ),
        ]
    }

    /// **The framed jet encloses the chart's own jet dotted with `n`**, on
    /// every framed kind, at a random frame, direction and cell, the cell
    /// from a point to more than a turn wide in `u`. The truth is
    /// [`Surface::jet`] at `f64` at a grid of the cell's points, dotted with
    /// `n`, read within a rounding of the enclosure. A spline has no frame
    /// and answers `None`. Red if a frame leg's sign or a harmonic's
    /// `cos`/`sin` is wrong, or a spline is read as though it had a frame.
    #[test]
    fn the_framed_jet_encloses_the_charts_jet_along_a_direction() {
        let mut rng = fuzz::start("surfaces::along::the_framed_jet_encloses_the_charts_jet");
        const GRID: u32 = 6;
        for case in 0..fuzz::scaled(40) {
            let o = Point3::new(
                rng.range(-3.0, 3.0),
                rng.range(-3.0, 3.0),
                rng.range(-3.0, 3.0),
            );
            let axis = unit(&mut rng);
            let u_ref = loop {
                let v = unit(&mut rng).cross(axis);
                if v.norm() > 0.2 {
                    break v.normalize();
                }
            };
            let n = unit(&mut rng);
            for (surface, (v_lo, v_hi)) in kinds(o, axis, u_ref) {
                let width = [0.0, 1e-3, 0.3, 2.0, TAU + 0.5][rng.below(5)];
                let u0 = rng.range(-7.0, 7.0);
                let v0 = rng.range(v_lo, v_hi);
                let (u, v) = ((u0, u0 + width), (v0, v0 + rng.unit() * (v_hi - v0)));
                let lifted = surface.map_scalar(geom_core::lift::Stated(&iv));
                let j = lifted
                    .jet_along(n.map(iv), u, v)
                    .unwrap_or_else(|| panic!("case {case}: {surface:?} reads along {n:?}"));
                for a in 0..=GRID {
                    for b in 0..=GRID {
                        let at = |w: (f64, f64), k: u32| {
                            w.0 + (w.1 - w.0) * f64::from(k) / f64::from(GRID)
                        };
                        let t = surface.jet(at(u, a), at(v, b));
                        for (name, read, truth) in [
                            ("du", j.du, n.dot(t.du)),
                            ("dv", j.dv, n.dot(t.dv)),
                            ("duu", j.duu, n.dot(t.duu)),
                            ("duv", j.duv, n.dot(t.duv)),
                            ("dvv", j.dvv, n.dot(t.dvv)),
                        ] {
                            let slack = 1e-12;
                            assert!(
                                read.lo() - slack <= truth && truth <= read.hi() + slack,
                                "case {case}: {surface:?} over u {u:?} v {v:?} along {n:?}: \
                                 {name} reads {read:?}, and is {truth} at ({}, {})",
                                at(u, a),
                                at(v, b)
                            );
                        }
                    }
                }
            }
        }
        let spline = crate::test_support::unit_patch().map_scalar(geom_core::lift::Stated(&iv));
        assert!(
            spline
                .jet_along(Vec3::new(iv(0.0), iv(0.0), iv(1.0)), (0.0, 1.0), (0.0, 1.0))
                .is_none(),
            "a spline chart has no frame to read along"
        );
    }

    /// **Along its own axis a turned carrier's partials cost the azimuth
    /// window a rounding**: a flat cone (half-angle near a right angle)
    /// whose axis is turned off the world's, read along that axis over a
    /// whole turn. `n·S_u` is zero and `n·S_v` the cone's slope, `cos α`,
    /// each to within `1e-15`, where the same partials enclosed per world
    /// component swing by the radial direction's components, about `1`.
    #[test]
    fn a_turned_carrier_read_along_its_axis_is_tight_over_a_whole_turn() {
        let (s, c) = (0.3f64.sin(), 0.3f64.cos());
        let axis = Vec3::new(-s, c, 0.0);
        let u_ref = Vec3::new(c, s, 0.0);
        let alpha = core::f64::consts::FRAC_PI_2 - 2.5e-8;
        let cone = Surface::Cone {
            frame: Frame::new(Point3::new(0.0, 2.5e-8, 0.0), axis, u_ref),
            half_angle: HalfAngle::fixture(alpha),
        }
        .map_scalar(geom_core::lift::Stated(&iv));
        let j = cone
            .jet_along(axis.map(iv), (0.0, TAU), (0.0, 1.0))
            .unwrap();
        let world = cone.jet(
            Interval::from_bounds(0.0, TAU),
            Interval::from_bounds(0.0, 1.0),
        );
        let boxed = axis.map(iv).dot(world.dv);
        let slope = alpha.cos();
        assert!(
            boxed.hi() - boxed.lo() > 0.1,
            "the turn is one the world-component reading loses: {boxed:?}"
        );
        assert!(
            j.du.lo() >= -1e-15 && j.du.hi() <= 1e-15,
            "n·S_u is zero to a rounding: {:?}",
            j.du
        );
        assert!(
            j.dv.lo() >= slope - 1e-15 && j.dv.hi() <= slope + 1e-15,
            "n·S_v is the slope {slope:e} to a rounding: {:?} (per world component it reads {boxed:?})",
            j.dv
        );
    }
    /// **Reviewer probe (PR 9652): the framed jet holds a dense sample of
    /// the chart's jet along a direction**, drawn apart from
    /// `the_framed_jet_encloses_the_charts_jet_along_a_direction`: random
    /// kind data (a lemon sheet too), a direction of any length, along or
    /// square to the axis or generic, windows reversed, a turn wide to a
    /// rounding either side, far from zero, and with a harmonic's crest
    /// set on a window's end; latitudes past the poles and across the
    /// apex. The truth is `Surface::jet` at `f64` on a 24 × 8 grid plus
    /// each harmonic's crests inside the window, within `1e-12` of the
    /// enclosure relative to the reading's scale; and `Surface::jet` at
    /// `Interval` at each sample, which must share a point with the
    /// reading with no slack.
    #[test]
    fn reviewer_probe_the_framed_jet_holds_a_dense_sample() {
        let mut rng = fuzz::start("surfaces::along::reviewer_probe_dense_sample");
        let tol = Tol::witness();
        let mut checked = 0u64;
        for case in 0..fuzz::scaled(400) {
            let o = Point3::new(
                rng.range(-3.0, 3.0),
                rng.range(-3.0, 3.0),
                rng.range(-3.0, 3.0),
            );
            let axis = unit(&mut rng);
            let u_ref = loop {
                let v = unit(&mut rng).cross(axis);
                if v.norm() > 0.2 {
                    break v.normalize();
                }
            };
            let frame = Frame::new(o, axis, u_ref);
            let v_ref = frame.v_ref();
            let dir = match rng.below(5) {
                0 => axis,
                1 => u_ref,
                2 => (u_ref * rng.range(-1.0, 1.0) + v_ref * rng.range(-1.0, 1.0)
                    + axis * 1e-9)
                    .normalize(),
                _ => unit(&mut rng),
            };
            let n = dir * rng.log_uniform(1e-3, 1e3) * if rng.below(2) == 0 { 1.0 } else { -1.0 };
            let (p, q) = (n.dot(u_ref), n.dot(v_ref));
            let big = rng.range(0.5, 3.0);
            let small = rng.range(0.05, 0.45);
            let surfaces: Vec<(Surface<f64>, (f64, f64))> = vec![
                (Surface::Plane { frame }, (-2.0, 2.0)),
                (
                    Surface::Cylinder {
                        frame,
                        radius: Radius::fixture(big, tol),
                    },
                    (-2.0, 2.0),
                ),
                (
                    Surface::Cone {
                        frame,
                        half_angle: HalfAngle::fixture(
                            [0.01, 0.4, 1.2, core::f64::consts::FRAC_PI_2 - 2.5e-8][rng.below(4)],
                        ),
                    },
                    (-2.0, 2.0),
                ),
                (
                    Surface::Sphere {
                        frame,
                        radius: Radius::fixture(big, tol),
                    },
                    (-2.0, 2.0),
                ),
                (
                    Surface::Torus {
                        frame,
                        ring: RingTorus::fixture(big, small, tol),
                    },
                    (-7.0, 7.0),
                ),
                (
                    Surface::Spindle {
                        frame,
                        sheet: SpindleSheet::fixture(small, big, tol),
                    },
                    (-4.0, 4.0),
                ),
                (
                    Surface::Spindle {
                        frame,
                        sheet: SpindleSheet::fixture(-small, big, tol),
                    },
                    (-4.0, 4.0),
                ),
            ];
            for (surface, (v_lo, v_hi)) in surfaces {
                let width = [
                    0.0,
                    1e-12,
                    1e-6,
                    1e-3,
                    0.3,
                    2.0,
                    core::f64::consts::PI,
                    TAU - 1e-9,
                    TAU,
                    TAU + 1e-9,
                    7.0,
                    13.0,
                ][rng.below(12)];
                // A harmonic's crest: R's at atan2(q, p), T's a quarter turn on.
                let crest = q.atan2(p) + [0.0, core::f64::consts::FRAC_PI_2][rng.below(2)];
                let u0 = match rng.below(4) {
                    0 => crest + [0.0, 1e-15, -1e-15, 1e-9, -1e-9][rng.below(5)],
                    1 => crest - width + [0.0, 1e-15, -1e-15, 1e-9, -1e-9][rng.below(5)],
                    2 => rng.range(-200.0, 200.0),
                    _ => rng.range(-7.0, 7.0),
                };
                let (va, vb) = (rng.range(v_lo, v_hi), rng.range(v_lo, v_hi));
                let v = if rng.below(4) == 0 { (va, va) } else { (va, vb) };
                let u = if rng.below(3) == 0 {
                    (u0 + width, u0)
                } else {
                    (u0, u0 + width)
                };
                let lifted = surface.map_scalar(geom_core::lift::Stated(&iv));
                let j = lifted
                    .jet_along(n.map(iv), u, v)
                    .unwrap_or_else(|| panic!("case {case}: {surface:?} reads along {n:?}"));
                let (ulo, uhi) = (u.0.min(u.1), u.0.max(u.1));
                let mut us: Vec<f64> = (0..=24)
                    .map(|k| ulo + (uhi - ulo) * f64::from(k) / 24.0)
                    .collect();
                us.push(uhi);
                for base in [crest, crest + core::f64::consts::FRAC_PI_2] {
                    let mut k = ((ulo - base) / core::f64::consts::PI).ceil();
                    while base + k * core::f64::consts::PI <= uhi && us.len() < 200 {
                        let c = base + k * core::f64::consts::PI;
                        if c >= ulo {
                            us.push(c);
                        }
                        k += 1.0;
                    }
                }
                let (vlo, vhi) = (v.0.min(v.1), v.0.max(v.1));
                let mut vs: Vec<f64> = (0..=8)
                    .map(|k| vlo + (vhi - vlo) * f64::from(k) / 8.0)
                    .collect();
                vs.push(vhi);
                for &su in &us {
                    for &sv in &vs {
                        let t = surface.jet(su, sv);
                        let ti = lifted.jet(iv(su), iv(sv));
                        let ni = n.map(iv);
                        for (name, read, truth, point) in [
                            ("du", j.du, n.dot(t.du), ni.dot(ti.du)),
                            ("dv", j.dv, n.dot(t.dv), ni.dot(ti.dv)),
                            ("duu", j.duu, n.dot(t.duu), ni.dot(ti.duu)),
                            ("duv", j.duv, n.dot(t.duv), ni.dot(ti.duv)),
                            ("dvv", j.dvv, n.dot(t.dvv), ni.dot(ti.dvv)),
                        ] {
                            let scale = n.norm() * (1.0 + big) * (1.0 + sv.abs());
                            let slack = 1e-12 * scale;
                            checked += 1;
                            assert!(
                                read.lo() - slack <= truth && truth <= read.hi() + slack,
                                "case {case}: {surface:?} over u {u:?} v {v:?} along {n:?}: \
                                 {name} reads {read:?}, and is {truth} at ({su}, {sv})"
                            );
                            assert!(
                                read.lo() <= point.hi() && point.lo() <= read.hi(),
                                "case {case}: {surface:?} over u {u:?} v {v:?} along {n:?}: \
                                 {name} reads {read:?}, disjoint from its point enclosure \
                                 {point:?} at ({su}, {sv})"
                            );
                        }
                    }
                }
            }
        }
        assert!(checked > 100_000, "the probe sampled: {checked}");
    }

    /// **Reviewer probe (PR 9652): a direction held as a box**. Every
    /// member of `n`'s enclosure reads inside the framed jet: the box's
    /// corners and middle, on a grid of the cell.
    #[test]
    fn reviewer_probe_the_framed_jet_holds_every_member_of_a_boxed_direction() {
        let mut rng = fuzz::start("surfaces::along::reviewer_probe_boxed_direction");
        for case in 0..fuzz::scaled(200) {
            let o = Point3::new(rng.range(-3.0, 3.0), rng.range(-3.0, 3.0), rng.range(-3.0, 3.0));
            let axis = unit(&mut rng);
            let u_ref = loop {
                let v = unit(&mut rng).cross(axis);
                if v.norm() > 0.2 {
                    break v.normalize();
                }
            };
            let mid = if rng.below(3) == 0 { axis } else { unit(&mut rng) };
            let w = [1e-12, 1e-6, 1e-2, 0.5][rng.below(4)];
            let n = Vec3::new(
                Interval::from_bounds(mid.x - w, mid.x + w),
                Interval::from_bounds(mid.y - w, mid.y + w),
                Interval::from_bounds(mid.z - w, mid.z + w),
            );
            for (surface, (v_lo, v_hi)) in kinds(o, axis, u_ref) {
                let width = [1e-3, 0.3, 2.0, TAU + 0.5][rng.below(4)];
                let u0 = rng.range(-7.0, 7.0);
                let (u, v) = ((u0, u0 + width), (rng.range(v_lo, v_hi), rng.range(v_lo, v_hi)));
                let lifted = surface.map_scalar(geom_core::lift::Stated(&iv));
                let j = lifted.jet_along(n, u, v).unwrap();
                for corner in 0..9u32 {
                    let pick = |k: u32, x: Interval| match (corner >> k) & 1 {
                        _ if corner == 8 => 0.5 * (x.lo() + x.hi()),
                        0 => x.lo(),
                        _ => x.hi(),
                    };
                    let m = Vec3::new(pick(0, n.x), pick(1, n.y), pick(2, n.z));
                    for a in 0..=12u32 {
                        for b in 0..=4u32 {
                            let su = u.0 + (u.1 - u.0) * f64::from(a) / 12.0;
                            let sv = v.0 + (v.1 - v.0) * f64::from(b) / 4.0;
                            let t = surface.jet(su, sv);
                            for (name, read, truth) in [
                                ("du", j.du, m.dot(t.du)),
                                ("dv", j.dv, m.dot(t.dv)),
                                ("duu", j.duu, m.dot(t.duu)),
                                ("duv", j.duv, m.dot(t.duv)),
                                ("dvv", j.dvv, m.dot(t.dvv)),
                            ] {
                                assert!(
                                    read.lo() - 1e-11 <= truth && truth <= read.hi() + 1e-11,
                                    "case {case}: {surface:?} over u {u:?} v {v:?} along {m:?} \
                                     of {n:?}: {name} reads {read:?}, and is {truth} at ({su}, {sv})"
                                );
                            }
                        }
                    }
                }
            }
        }
    }
}
