//! **A chart's partials read along a direction, in the carrier's frame**
//! ([`Surface::jet_along`]).

use geom_core::{Bounds, Interval, Real, Vec3};

use super::Surface;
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
    /// rectangle `u × v`**, read in the carrier's frame. Each arm is
    /// [`Surface::jet`]'s (a torus's and a spindle's, its revolved jet's)
    /// with every frame leg dotted with `n` before any function of the
    /// parameters multiplies it, so the reading depends on the carrier and
    /// `n` only through those dots: a rigid motion of both moves it by
    /// their rounding alone.
    ///
    /// With `(p, q) = (n·u_ref, n·v_ref)` and `z = n·axis`, the radial
    /// leg reads `R(u) = p·cos u + q·sin u` and the tangential
    /// `T(u) = q·cos u − p·sin u`. Then:
    ///
    /// - plane: `n·u_ref`, `n·v_ref`, and no second partial;
    /// - cylinder of radius `r`: `T·r`, `z`, `−R·r`, `0`, `0`;
    /// - cone of half-angle `α`: `T·v·sin α`, `z·cos α + R·sin α`,
    ///   `−R·v·sin α`, `T·sin α`, `0`, polynomial in `v`, so the apex
    ///   (`v = 0`) is read as any other point;
    /// - a revolved circle of radius `b` whose centre is `a` off the axis
    ///   (torus, spindle; and the sphere, `a = 0`, which [`Surface::jet`]
    ///   writes apart with the same closed form), with reach
    ///   `ρ(v) = a + b·cos v`: `T·ρ`, `b·(z·cos v − R·sin v)`, `−R·ρ`,
    ///   `−T·b·sin v`, `−b·(R·cos v + z·sin v)`. A spindle's reach is
    ///   zero at its two apexes, where `n·S_u` and `n·S_uu` reach `0`.
    ///
    /// Each harmonic's range over the azimuth window is
    /// [`ArcWindow::extent`]'s, `v`'s functions are read at the `v`
    /// interval, and a product of the two encloses the partial because
    /// each factor's enclosure holds its value at every point of the
    /// rectangle: the true value at a point is a product of members.
    /// Where `n` lies along the axis (`p`, `q` a rounding) the `u` window
    /// costs only that rounding, however wide; the same partials enclosed
    /// per world component and then dotted keep each component's
    /// `cos u`/`sin u` swing.
    ///
    /// The rectangle is given by its `f64` ends, as a cell holds it: the
    /// azimuth window runs from `u.0` to `u.1` either way, and `v` is
    /// read between its two ends.
    ///
    /// The harmonic's range is re-minted by [`Interval::from_bounds`]
    /// once it certifies, so a reading carries only the certified cut of
    /// its inputs, not their decoration. `None` on a spline or
    /// approximated chart, which has no frame, and where a reading does
    /// not certify (a poisoned datum or window).
    #[must_use]
    pub fn jet_along(&self, n: Vec3<Interval>, u: (f64, f64), v: (f64, f64)) -> Option<JetAlong> {
        let zero = Interval::zero();
        let v = Interval::from_bounds(v.0.min(v.1), v.0.max(v.1));
        let harmonic = |p: Interval, q: Interval| harmonic(u, p, q);
        // `(R(u), T(u), z)` over the window.
        let legs = |frame: &Frame<Interval>| {
            let (r, t) = radial_legs(frame, n, u)?;
            Some((r, t, n.dot(frame.axis())))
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
                duv: -(t * (minor * s_v)),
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
            Surface::EllipticCylinder { frame, section } => {
                let along = (
                    n.dot(frame.u_ref()) * section.semi_u(),
                    n.dot(frame.v_ref()) * section.semi_v(),
                );
                JetAlong {
                    du: harmonic(along.1, -along.0)?,
                    dv: n.dot(frame.axis()),
                    duu: -harmonic(along.0, along.1)?,
                    duv: zero,
                    dvv: zero,
                }
            }
            Surface::Cone(cone) => {
                let (r, t, z) = legs(&cone.held_frame())?;
                let (s_a, c_a) = cone.slope().sin_cos();
                let rho = cone.radius_along(v);
                JetAlong {
                    du: t * rho,
                    dv: z * c_a + r * s_a,
                    duu: -(r * rho),
                    duv: t * s_a,
                    dvv: zero,
                }
            }
            Surface::Sphere { frame, radius } => revolved(frame, zero, radius.get())?,
            Surface::Spheroid { frame, radii } => {
                let (r, t, z) = legs(frame)?;
                let (s_v, c_v) = v.sin_cos();
                let (a, c) = (radii.equatorial_radius(), radii.polar_radius());
                JetAlong {
                    du: t * (a * c_v),
                    dv: z * (c * c_v) - r * (a * s_v),
                    duu: -(r * (a * c_v)),
                    duv: -(t * (a * s_v)),
                    dvv: -(r * (a * c_v) + z * (c * s_v)),
                }
            }
            Surface::Torus { frame, ring } => {
                revolved(frame, ring.major_radius(), ring.minor_radius())?
            }
            Surface::Spindle { frame, sheet } => {
                revolved(frame, sheet.major_radius(), sheet.minor_radius())?
            }
            Surface::Nurbs(_) | Surface::Approx(_) => return None,
        };
        [out.du, out.dv, out.duu, out.duv, out.dvv]
            .iter()
            .all(|x| x.is_certified())
            .then_some(out)
    }

    /// **The radial and the tangential direction of a chart about an axis,
    /// dotted with `n`** over the azimuth window `u`: `(R(u), T(u))`, the
    /// two harmonics [`Self::jet_along`] multiplies by functions of `v`,
    /// without them. What is left of its partials where such a factor,
    /// zero in the window, is cancelled. `None` on a chart with no azimuth,
    /// and where a reading does not certify.
    #[must_use]
    pub fn radial_along(&self, n: Vec3<Interval>, u: (f64, f64)) -> Option<(Interval, Interval)> {
        match self {
            Surface::Cylinder { frame, .. }
            | Surface::Sphere { frame, .. }
            | Surface::Spheroid { frame, .. }
            | Surface::Torus { frame, .. }
            | Surface::Spindle { frame, .. } => radial_legs(frame, n, u),
            Surface::Cone(cone) => radial_legs(&cone.held_frame(), n, u),
            // An elliptic cylinder's `u` is no azimuth.
            Surface::EllipticCylinder { .. }
            | Surface::Plane { .. }
            | Surface::Nurbs(_)
            | Surface::Approx(_) => None,
        }
    }
}

/// `p·cos + q·sin` over the azimuth window `u`: one harmonic, its range the
/// window's.
fn harmonic(u: (f64, f64), p: Interval, q: Interval) -> Option<Interval> {
    let window = ArcWindow::new(
        Interval::from_bounds(u.0, u.0),
        Interval::from_bounds(u.1, u.1),
    );
    let (lo, hi) = window.extent(Interval::zero(), p, q);
    Some(Interval::from_bounds(lo.ends()?.lo(), hi.ends()?.hi()))
}

/// `(R(u), T(u))` of a frame over the azimuth window `u`
/// ([`Surface::jet_along`]).
fn radial_legs(
    frame: &Frame<Interval>,
    n: Vec3<Interval>,
    u: (f64, f64),
) -> Option<(Interval, Interval)> {
    let (p, q) = (n.dot(frame.u_ref()), n.dot(frame.v_ref()));
    Some((harmonic(u, p, q)?, harmonic(u, q, -p)?))
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::panic)]

    use core::f64::consts::TAU;

    use geom_core::test_support::RawEnds as _;
    use geom_core::{Interval, Point3, Real, Tol, Vec3};
    use test_utils::fuzz::{self, Rng};

    use crate::{ConeSlope, Frame, Radius, RingTorus, SpindleSheet, Surface};

    test_utils::gated_to![
        "crates/geom/src/curves/boxes.rs",
        "crates/geom/src/surfaces.rs",
        "crates/geom/src/azimuth.rs",
        "crates/geom/src/frame.rs",
    ];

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
                Surface::Cone(crate::Cone::at_apex(
                    frame,
                    ConeSlope::fixture_half_angle(0.4),
                )),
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
                Surface::EllipticCylinder {
                    frame,
                    section: crate::SectionAxes::fixture(0.8, 1.7, tol),
                },
                (-1.5, 1.5),
            ),
            (
                Surface::Spheroid {
                    frame,
                    radii: crate::SpheroidRadii::fixture(0.8, 1.7, tol),
                },
                (-1.5, 1.5),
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
    /// [`Surface::jet`] at `Interval` at a grid of the cell's points,
    /// dotted with `n`: an enclosure of each point's value, which the
    /// framed reading must meet, with no slack. A spline has no frame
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
                let lifted = geom_core::scalar_map::MapScalar::walked(
                    &surface,
                    &geom_core::lift::Stated(&iv),
                );
                let j = lifted
                    .jet_along(n.map(iv), u, v)
                    .unwrap_or_else(|| panic!("case {case}: {surface:?} reads along {n:?}"));
                for a in 0..=GRID {
                    for b in 0..=GRID {
                        // On the rectangle: the last point is its end,
                        // which the rounded step may pass.
                        let at = |w: (f64, f64), k: u32| {
                            (w.0 + (w.1 - w.0) * f64::from(k) / f64::from(GRID))
                                .clamp(w.0.min(w.1), w.0.max(w.1))
                        };
                        let t = lifted.jet(iv(at(u, a)), iv(at(v, b)));
                        let n = n.map(iv);
                        for (name, read, truth) in [
                            ("du", j.du, n.dot(t.du)),
                            ("dv", j.dv, n.dot(t.dv)),
                            ("duu", j.duu, n.dot(t.duu)),
                            ("duv", j.duv, n.dot(t.duv)),
                            ("dvv", j.dvv, n.dot(t.dvv)),
                        ] {
                            assert!(
                                read.lo() <= truth.hi() && truth.lo() <= read.hi(),
                                "case {case}: {surface:?} over u {u:?} v {v:?} along {n:?}: \
                                 {name} reads {read:?}, missing {truth:?} at ({}, {})",
                                at(u, a),
                                at(v, b)
                            );
                        }
                    }
                }
            }
        }
        let spline = geom_core::scalar_map::MapScalar::walked(
            &crate::test_support::unit_patch(),
            &geom_core::lift::Stated(&iv),
        );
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
    /// each to within `1e-15`: a reading whose width took any of the
    /// radial direction's swing over the turn, about `1`, is red.
    #[test]
    fn a_turned_carrier_read_along_its_axis_is_tight_over_a_whole_turn() {
        let (s, c) = (0.3f64.sin(), 0.3f64.cos());
        let axis = Vec3::new(-s, c, 0.0);
        let u_ref = Vec3::new(c, s, 0.0);
        let alpha = core::f64::consts::FRAC_PI_2 - 2.5e-8;
        let cone = geom_core::scalar_map::MapScalar::walked(
            &Surface::Cone(crate::Cone::at_apex(
                Frame::new(Point3::new(0.0, 2.5e-8, 0.0), axis, u_ref),
                ConeSlope::fixture_half_angle(alpha),
            )),
            &geom_core::lift::Stated(&iv),
        );
        let j = cone
            .jet_along(axis.map(iv), (0.0, TAU), (0.0, 1.0))
            .unwrap();
        let slope = alpha.cos();
        assert!(
            j.du.lo() >= -1e-15 && j.du.hi() <= 1e-15,
            "n·S_u is zero to a rounding: {:?}",
            j.du
        );
        assert!(
            j.dv.lo() >= slope - 1e-15 && j.dv.hi() <= slope + 1e-15,
            "n·S_v is the slope {slope:e} to a rounding: {:?}",
            j.dv
        );
    }
}
