//! **The analytic chart of a curved surface** — a point's `(u, v)`,
//! and the lever arms that convert a chart-coordinate discrepancy into
//! metres.
//!
//! `shell`'s rim nesting reads it, generic over its scalar, and `mesh`
//! reads a chart's singular points off it ([`Chart::poles`], through its
//! `chart_table::AnalyticRow::new`). The
//! CLASSIFICATION built on top of it — which boundary edge is a rim and
//! which a meridian, which of them carry one iso side — is next door in
//! [`crate::chart_iso`].
//!
//! **The coordinates are geom's reading** ([`geom::ChartInverse`]):
//! [`Chart::u_of`], [`Chart::v_of`] and [`Chart::rim_v`] read it and
//! spell no inversion of their own. So a point's angles are named in the
//! windows every placed pcurve image is named in (C4): the azimuth and a
//! torus's tube angle in `(−1, τ − 1]`, a sphere's latitude and a
//! spindle sheet's tube angle in the latitude's.
//! They read it at [`Band::least`]: every decision the reading takes
//! for them is a choice between names of one point — the side of a
//! window's cut, which formula names the angle, and the nappe a point
//! on a cone's axis is read on, where both name it — and none of them
//! reads [`geom::ChartPoint::singular`].
//!
//! What is NOT here is each consumer's DISPOSITION of an answer: the
//! typed refusal `mesh` turns an unclassifiable carrier into, the band
//! spelling it reads a separation at, its rotation, its pole fan and
//! its emission. A disposition belongs to the crate that disposes, and
//! `chart_iso`'s items say which half is theirs.

use geom::{ChartArm, ChartInverse, Surface};
use geom_core::predicate::Band;
use geom_core::{Decide, Point2, Point3, Real};

/// A curved surface's chart (everything but the plane, which takes the
/// planar path): geom's inversion, and the kind data its levers and
/// poles read.
pub struct Chart<T: Real = f64> {
    /// Kind-specific data.
    pub kind: ChartKind<T>,
    inverse: ChartInverse<T>,
    /// The analytic surface the chart is of, which its singular points
    /// are read off ([`Self::poles`]).
    surface: Surface<T>,
}

/// The kind payload of a [`Chart`].
pub enum ChartKind<T: Real = f64> {
    /// Cylinder of radius `r`; v = axial meters.
    Cylinder {
        /// The radius.
        r: T,
    },
    /// Cone; v = slant meters from the circle it is held at.
    Cone {
        /// The slope `tan α`.
        slope: geom::ConeSlope<T>,
    },
    /// Sphere of radius `r`; v = latitude.
    Sphere {
        /// The radius.
        r: T,
    },
    /// Elliptic cylinder; u = the section's eccentric anomaly, v = metres
    /// along the axis.
    EllipticCylinder,
    /// Spheroid; v = parametric latitude.
    Spheroid,
    /// Torus; v = minor angle (periodic).
    Torus {
        /// The major radius R.
        major: T,
        /// The minor radius r.
        minor: T,
    },
    /// Spindle sheet; v = minor angle, closed on `[−v*, v*]` between
    /// its apexes.
    Spindle {
        /// The signed major radius R.
        major: T,
        /// The minor radius r.
        minor: T,
    },
}

impl<T: Real> Chart<T> {
    /// The chart of a curved surface. `None` for the plane, and for a
    /// kind with no closed inversion ([`geom::NoClosedInverse`]): the
    /// tessellator meshes a spline through its own net, not through an
    /// analytic chart.
    pub fn of(surface: &Surface<T>) -> Option<Self> {
        let inverse = ChartInverse::of(surface).ok()?;
        let kind = match inverse.arm() {
            ChartArm::Plane => return None,
            ChartArm::Cylinder { radius } => ChartKind::Cylinder { r: radius },
            ChartArm::Cone(cone) => ChartKind::Cone {
                slope: cone.slope(),
            },
            ChartArm::Sphere { radius } => ChartKind::Sphere { r: radius },
            ChartArm::EllipticCylinder { .. } => ChartKind::EllipticCylinder,
            ChartArm::Spheroid { .. } => ChartKind::Spheroid,
            ChartArm::Torus { major, minor } => ChartKind::Torus { major, minor },
            ChartArm::Spindle { major, minor } => ChartKind::Spindle { major, minor },
        };
        Some(Self {
            kind,
            inverse,
            surface: surface.clone(),
        })
    }

    /// The surface's placement: its axis point (a cone's held point, a
    /// centre or an origin), axis and seam ([`geom::Surface::frame`]).
    pub fn frame(&self) -> &geom::Frame<T> {
        self.inverse.frame()
    }

    /// Distance of a point from the chart axis — the lever arm that
    /// converts an angular u-discrepancy into a spatial one (arc
    /// length `r·δu`). `(u_ref, v_ref, axis)` is orthonormal by
    /// construction, so this is the in-plane component's length.
    ///
    /// Kind-free on purpose: it reads the POINT, not the surface
    /// parameters, so the cone — whose radius varies along the loop as
    /// `r + v·sin α` rather than sitting in `ChartKind` — needs no special
    /// case, and a point on the axis correctly reports 0.
    pub fn radial(&self, p: Point3<T>) -> T {
        let (x, y) = self.frame().in_plane(p);
        (x.powi(2) + y.powi(2)).sqrt()
    }

    /// The v counterpart of [`Self::radial`]: `|∂S/∂v|`, the length
    /// one unit of the chart's v coordinate displaces a point by.
    ///
    /// One length for the whole chart where v is already a length
    /// (cylinder — axial metres; cone — slant metres, both
    /// `|∂S/∂v| = 1`) or an angle turning on a fixed radius (sphere —
    /// latitude on `r`; torus, spindle — minor angle on `r`), so this
    /// takes no point, as u's lever does: that is the *distance from
    /// the axis*, which varies over a cone and a sphere. `None` on a
    /// spheroid, whose `|∂S/∂v|` runs between its two radii with the
    /// latitude, so no one length levers its `v`.
    ///
    /// Together `(radial(p), v_lever())` convert a UV discrepancy into
    /// metres, which is the only honest unit to compare against ε.
    pub fn v_lever(&self) -> Option<T> {
        match self.kind {
            ChartKind::Cylinder { .. } | ChartKind::EllipticCylinder | ChartKind::Cone { .. } => {
                Some(T::one())
            }
            ChartKind::Sphere { r } => Some(r),
            ChartKind::Spheroid => None,
            ChartKind::Torus { minor, .. } | ChartKind::Spindle { minor, .. } => Some(minor),
        }
    }

    /// **Whether the chart's domain wraps in `v`**: the torus's minor
    /// angle does; a spindle sheet's is closed between its apexes, and a
    /// sphere's or a spheroid's latitude spans `[−π/2, π/2]` without
    /// wrapping. This is not whether `S` is periodic in `v`
    /// (`geom::Surface::angle_periods`, which answers `τ` for a sphere's
    /// latitude too, as a lifted copy reads it): the two questions differ
    /// on the sphere and the spindle.
    pub fn v_domain_wraps(&self) -> bool {
        match self.kind {
            ChartKind::Torus { .. } => true,
            ChartKind::Cylinder { .. }
            | ChartKind::Cone { .. }
            | ChartKind::Sphere { .. }
            | ChartKind::EllipticCylinder
            | ChartKind::Spheroid
            | ChartKind::Spindle { .. } => false,
        }
    }
}

impl<T: Decide> Chart<T> {
    /// The chart coordinates of a point ([`geom::ChartInverse::point`]).
    pub fn uv_of(&self, p: Point3<T>) -> Point2<T> {
        self.inverse.point(p, Band::least()).uv
    }

    /// The chart u of a point: [`Self::uv_of`]'s first coordinate.
    pub fn u_of(&self, p: Point3<T>) -> T {
        self.uv_of(p).x
    }

    /// The chart v of a point: [`Self::uv_of`]'s second coordinate.
    pub fn v_of(&self, p: Point3<T>) -> T {
        self.uv_of(p).y
    }

    /// The v of a rim from its carrier circle's center and radius: the
    /// v of the point at that radius from the axis, along `u_ref`, at
    /// the center's height — the circle read as the coaxial one its
    /// height and radius state, wherever its center lies. One value per
    /// EDGE, which two sub-edges of ONE carrier circle already agreed on
    /// bitwise (same center, same radius) but two DISTINCT `Circle`
    /// carriers stating the same analytic circle (what an exporter emits
    /// for a split rim) did not (issue #653); the iso-side run rule
    /// closes it by giving the whole run the first edge's value, which
    /// is what makes the row bitwise straight whatever carries it —
    /// `mesh`'s walk is what discards the value.
    pub fn rim_v(&self, center: Point3<T>, radius: T) -> T {
        let f = self.frame();
        let h = f.height(center);
        self.v_of(f.origin() + f.axis() * h + f.u_ref() * radius)
    }
}

impl Chart<f64> {
    /// The chart's singular points with their v values: the list
    /// [`geom_brep::chart_singularity::singular_points`] states (a sphere's
    /// or a spheroid's poles, a cone's apex ([`geom::Cone::apex_v`]), a spindle sheet's apexes at `v =
    /// ±v*`; empty otherwise). A horn's apexes are one cusp at `v = ±π`,
    /// listed at both copies: which one a face reaches is its lift's `v`
    /// there.
    pub fn poles(&self) -> Vec<(Point3<f64>, f64)> {
        use geom_brep::chart_singularity::Singularity;
        let v_star = || match self.kind {
            ChartKind::Spindle { major, minor } => geom::sheet_apex(major, minor).v,
            ChartKind::Cylinder { .. }
            | ChartKind::Cone { .. }
            | ChartKind::Sphere { .. }
            | ChartKind::EllipticCylinder
            | ChartKind::Spheroid
            | ChartKind::Torus { .. } => {
                unreachable!("Chart::poles: only a spindle sheet has sheet apexes")
            }
        };
        geom_brep::chart_singularity::singular_points(&self.surface)
            .into_iter()
            .map(|(which, p)| {
                let v = match which {
                    Singularity::North => core::f64::consts::FRAC_PI_2,
                    Singularity::South => -core::f64::consts::FRAC_PI_2,
                    Singularity::Apex => match self.surface {
                        Surface::Cone(cone) => cone.apex_v(),
                        _ => unreachable!("Chart::poles: only a cone has an apex"),
                    },
                    Singularity::SheetApexUp => v_star(),
                    Singularity::SheetApexDown => -v_star(),
                    // `Chart::of` admits the analytic kinds alone.
                    Singularity::Side(_) => {
                        unreachable!("Chart::poles: an analytic chart has no spline side")
                    }
                };
                (p, v)
            })
            .collect()
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;
    use geom_core::Vec3;

    /// A chart about +z, anchored at the origin.
    fn z_chart(surface: impl FnOnce(Point3<f64>, Vec3<f64>, Vec3<f64>) -> Surface<f64>) -> Chart {
        let surface = surface(
            Point3::new(0.0, 0.0, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
            Vec3::new(1.0, 0.0, 0.0),
        );
        Chart::of(&surface).unwrap()
    }

    #[test]
    fn a_cones_u_of_is_the_azimuth_about_its_axis() {
        let chart = Chart::of(&Surface::Cone(geom::Cone::at_apex(
            geom::Frame::new(
                Point3::new(0.0, 1.0, 0.0),
                Vec3::new(0.0, -1.0, 0.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
            geom::ConeSlope::fixture_half_angle(core::f64::consts::FRAC_PI_4),
        )))
        .unwrap();
        let u = chart.u_of(Point3::new(-0.5, 0.5, 0.0));
        assert!(
            (u - core::f64::consts::PI).abs() < 1e-12,
            "expected pi, got {u}"
        );
    }

    /// **A cone's pole is its apex, at the `v` the chart has there**,
    /// wherever the cone is held: that `v` evaluates to the apex at every
    /// `u`.
    #[test]
    fn a_cones_pole_is_its_apex_wherever_it_is_held() {
        for k in [0.4_f64, 1e-3, 1.2e-7] {
            let slope = geom::ConeSlope::fixture(k);
            let frame =
                |h: f64| geom::Frame::new(Point3::new(0.0, 0.0, h), Vec3::unit_z(), Vec3::unit_x());
            let circle = |h: f64| {
                let radius = geom::Radius::fixture(1.0 + k * h, geom_core::Tol::witness());
                geom::Cone::at_circle(frame(h), radius, slope)
            };
            let far = 4.0 * f64::EPSILON / k;
            for cone in [
                geom::Cone::at_apex(frame(-1.0 / k), slope),
                circle(0.0),
                circle(0.5),
            ] {
                let surface = Surface::Cone(cone);
                let poles = Chart::of(&surface).unwrap().poles();
                let [(p, v)] = poles[..] else {
                    panic!("one apex: {poles:?}")
                };
                for u in [0.0, 2.0] {
                    let off = surface.eval(u, v).distance(p);
                    assert!(off <= far, "k = {k:e}, {:?}: {off:e} off", cone.hold());
                }
            }
        }
    }

    /// **A sheet's poles are its own apexes**: each pole's `v` evaluates,
    /// at every `u`, to the pole's point, on the axis, for a lemon, an
    /// apple and a horn. The other sheet of the same torus shares the
    /// points but not the angles (`π − v*`), so a pole read off the other
    /// sheet evaluates off the axis, and this goes red. A horn lists its
    /// one cusp at both copies, `v = ±π`.
    #[test]
    fn a_sheets_poles_are_its_own_apexes() {
        for (major, minor) in [(-0.5, 1.0), (0.4, 1.0), (0.3, 0.7), (1.0, 1.0)] {
            let sheet = z_chart(|center, axis, u_ref| Surface::Spindle {
                frame: geom::Frame::new(center, axis, u_ref),
                sheet: geom::SpindleSheet::fixture(major, minor, geom_core::Tol::witness()),
            });
            let surface = Surface::Spindle {
                frame: geom::Frame::new(
                    Point3::new(0.0, 0.0, 0.0),
                    Vec3::new(0.0, 0.0, 1.0),
                    Vec3::new(1.0, 0.0, 0.0),
                ),
                sheet: geom::SpindleSheet::fixture(major, minor, geom_core::Tol::witness()),
            };
            let poles = sheet.poles();
            assert_eq!(poles.len(), 2, "R {major}: {poles:?}");
            assert_eq!(poles[0].1, -poles[1].1, "R {major}: {poles:?}");
            for (p, v) in poles {
                assert!(
                    p.x.hypot(p.y) <= 1e-15,
                    "R {major}: pole {p:?} off the axis"
                );
                for u in [0.0, 1.0, 2.5, -2.0] {
                    let q = surface.eval(u, v);
                    assert!(
                        (q - p).norm() <= 1e-12,
                        "R {major}: v {v} at u {u} is {q:?}, not the pole {p:?}"
                    );
                }
            }
        }
    }

    /// The lever arm is the distance from the axis, and sliding a point
    /// ALONG the axis does not change it.
    #[test]
    fn radial_is_the_distance_from_the_axis() {
        let c = z_chart(|origin, axis, u_ref| Surface::Cylinder {
            frame: geom::Frame::new(origin, axis, u_ref),
            radius: geom::Radius::fixture(2.0, geom_core::Tol::witness()),
        });
        for z in [-10.0, 0.0, 7.5] {
            let d = c.radial(Point3::new(3.0, 4.0, z));
            assert!((d - 5.0).abs() < 1e-15, "expected 5, got {d} at z = {z}");
        }
    }

    /// `radial` reads the POINT, not `ChartKind` — which is what makes
    /// the cone work without a special case. A cone's radius is not in
    /// its kind payload at all (only the slope is); it varies along
    /// the loop, so one chart must yield different lever arms at
    /// different points. On a 45° cone from the origin, radius = height.
    #[test]
    fn radial_varies_along_a_cone_whose_kind_carries_no_radius() {
        let c = z_chart(|apex, axis, u_ref| {
            Surface::Cone(geom::Cone::at_apex(
                geom::Frame::new(apex, axis, u_ref),
                geom::ConeSlope::fixture_half_angle(core::f64::consts::FRAC_PI_4),
            ))
        });
        for h in [3.0, 9.0] {
            let d = c.radial(Point3::new(0.0, h, h));
            assert!((d - h).abs() < 1e-15, "expected {h}, got {d}");
        }
    }

    /// A rim's v is the v of its circle's points: on a sphere and a
    /// torus, a circle about the axis reads the latitude (tube angle) its
    /// points read.
    #[test]
    fn a_rim_reads_the_v_of_its_points() {
        let sphere = z_chart(|center, axis, u_ref| Surface::Sphere {
            frame: geom::Frame::new(center, axis, u_ref),
            radius: geom::Radius::fixture(2.0, geom_core::Tol::witness()),
        });
        let torus = z_chart(|center, axis, u_ref| Surface::Torus {
            frame: geom::Frame::new(center, axis, u_ref),
            ring: geom::RingTorus::fixture(3.0, 1.0, geom_core::Tol::witness()),
        });
        for (chart, center, radius, on) in [
            (
                &sphere,
                Point3::new(0.0, 0.0, 1.2),
                1.6,
                Point3::new(0.0, -1.6, 1.2),
            ),
            (
                &torus,
                Point3::new(0.0, 0.0, 0.6),
                2.2,
                Point3::new(-2.2, 0.0, 0.6),
            ),
        ] {
            let (rim, point) = (chart.rim_v(center, radius), chart.v_of(on));
            assert!(
                (rim - point).abs() < 1e-15,
                "rim v {rim} against its point's {point}"
            );
        }
    }

    /// The lever arms are the chart's own, and the two axes take
    /// different ones for a reason the type carries: u's varies over a
    /// cone and a sphere because it is the point's distance from the
    /// axis, and v's is one length for the chart, or none: a spheroid's
    /// changes with the latitude.
    #[test]
    fn the_two_axes_take_the_levers_their_charts_state() {
        let sphere = z_chart(|center, axis, u_ref| Surface::Sphere {
            frame: geom::Frame::new(center, axis, u_ref),
            radius: geom::Radius::fixture(3.0, geom_core::Tol::witness()),
        });
        assert!((sphere.v_lever().unwrap() - 3.0).abs() < 1e-15);
        assert!((sphere.radial(Point3::new(3.0, 0.0, 0.0)) - 3.0).abs() < 1e-15);
        assert!(
            sphere.radial(Point3::new(0.0, 0.0, 3.0)).abs() < 1e-15,
            "a pole"
        );
        let spheroid = z_chart(|center, axis, u_ref| Surface::Spheroid {
            frame: geom::Frame::new(center, axis, u_ref),
            radii: geom::SpheroidRadii::fixture(3.0, 1.0, geom_core::Tol::witness()),
        });
        assert!(spheroid.v_lever().is_none(), "{:?}", spheroid.v_lever());
        assert!((spheroid.radial(Point3::new(3.0, 0.0, 0.0)) - 3.0).abs() < 1e-15);
    }

    /// A plane is out of the chart's domain: it carries no chart, so
    /// [`Chart::of`] answers `None` for it.
    #[test]
    fn a_plane_has_no_chart() {
        assert!(
            Chart::of(&Surface::Plane {
                frame: geom::Frame::new(
                    Point3::new(0.0, 0.0, 0.0),
                    Vec3::new(0.0, 0.0, 1.0),
                    Vec3::new(1.0, 0.0, 0.0),
                ),
            })
            .is_none()
        );
    }
}
