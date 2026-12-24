//! **The surface that ends a wall square along one edge.**
//!
//! A wall is a face thickened inward, and at an edge that only that face
//! has it ends on the face's own normals (`docs/DESIGN.md`, O4). Its end
//! there is the surface those normals sweep along the edge: the point of
//! the edge at `s`, carried any distance along the normal at `s`.
//!
//! Along a straight edge of a plane, a cylinder or a cone the normal is
//! one direction, so the end is a plane. Along a circle that turns about
//! an axis of the face's surface, the normal keeps one angle to that axis
//! as it goes round, so the end turns about it too: a plane where the
//! normal points at the axis, a cylinder where it runs along the axis, and
//! a cone between. Along a slanted plane's cut of a cylinder it is a
//! rational patch ([`patch`]). Along any other edge the end is a ruled
//! surface that no [`Surface`] kind states, and the edge is refused by its
//! kind.

use geom::{Circle, Curve3, Frame, HalfAngle, Radius, RadiusMint, Surface};
use geom_brep::{FaceSense, implicit_outward_normal};
use geom_core::k_stats::decide;
use geom_core::{
    Band, Decide, Indeterminate, Margin, Point3, Real, RigidMotion, Sign, SizeRole, UnitVec3, Vec3,
};

geom_core::decisions! {
    /// What a wall's square end reads of the edge it stands on.
    pub enum SquareEndRead {
        /// The face's normal leans off the circle's plane.
        LeansOffPlane,
        /// The face's normal leans off the circle's axis.
        LeansOffAxis,
        /// A torus's circle runs round the torus's axis.
        TorusParallel,
        /// A torus's circle runs round its tube.
        TorusMeridian,
        /// Which side of the end the wall is not on.
        OutwardSide,
        /// An arc turns by less than a third of a full turn.
        ShortArc,
    }
}

/// **A wall's end along one edge**: its surface, and the side of that
/// surface's chart normal that points away from the wall.
#[derive(Clone, Debug)]
pub(crate) struct SquareEnd<T: Real> {
    /// The surface the face's normals sweep along the edge.
    pub(crate) surface: Surface<T>,
    /// The end face's material side: its outward normal points across the
    /// edge, away from the face.
    pub(crate) sense: FaceSense,
    /// The edge's curve carried to the wall's inner side, at its own
    /// parameters, where the end is a patch ([`patch`]).
    pub(crate) inner: Option<Curve3<T>>,
}

/// Why an edge has no square end that a [`Surface`] kind states.
#[derive(Clone, Debug)]
pub(crate) enum NoSquareEnd {
    /// The normals along this edge sweep a surface of no kind we have.
    NoKind,
    /// A reading fell in the band.
    Undecided(Indeterminate),
}

/// **The edge a wall ends along**, as its face walks it.
pub(crate) struct EndEdge<'a, T: Real> {
    /// The edge's curve.
    pub(crate) carrier: &'a Curve3<T>,
    /// A parameter inside its span.
    pub(crate) at: T,
    /// Its span.
    pub(crate) span: (T, T),
    /// Whether the face's loop runs the way the curve does.
    pub(crate) along: bool,
}

/// **The square end of a face on `surface` along `edge`** (module docs).
///
/// `thickness` is the wall's, the length the end runs from the edge: a
/// lean is decided by how far it carries the end over that length, so an
/// end told flat is flat to the band as far as it goes.
///
/// # Errors
///
/// [`NoSquareEnd`].
pub(crate) fn square_end<T: Decide>(
    (surface, sense): (&Surface<T>, FaceSense),
    edge: &EndEdge<'_, T>,
    thickness: T,
    band: Band,
) -> Result<SquareEnd<T>, NoSquareEnd> {
    let q = edge.carrier.eval(edge.at);
    let normal = implicit_outward_normal(surface, sense, q).vec();
    let forward = edge.carrier.deriv(edge.at).normalize();
    // The face lies to its loop's left, so the way out is to its right.
    let ahead = if edge.along { forward } else { -forward };
    let outward = ahead.cross(normal);
    let no_kind = || NoSquareEnd::NoKind;
    if edge.carrier.as_line().is_some() {
        return match surface {
            Surface::Plane { .. } | Surface::Cylinder { .. } | Surface::Cone { .. } => {
                Ok(flat(q, outward, normal))
            }
            Surface::Sphere { .. }
            | Surface::Torus { .. }
            | Surface::Spindle { .. }
            | Surface::Nurbs(_)
            | Surface::Approx(_) => Err(no_kind()),
        };
    }
    if let (Curve3::Ellipse(ellipse), Surface::Cylinder { frame, radius }) = (edge.carrier, surface)
    {
        return patch(ellipse, (frame, radius.get()), sense, edge, thickness, band)
            .ok_or_else(no_kind);
    }
    let circle = edge.carrier.as_circle().ok_or_else(no_kind)?;
    let turn = Turn {
        circle,
        q,
        // A circle bends straight at its axis.
        radial: -edge.carrier.deriv2(edge.at).normalize(),
        normal,
        outward,
        thickness,
        band,
    };
    match surface {
        // Every circle on these turns about an axis of the surface: a
        // plane's normal, a cylinder's or a cone's own axis, and any line
        // through a sphere's centre.
        Surface::Plane { .. }
        | Surface::Cylinder { .. }
        | Surface::Cone { .. }
        | Surface::Sphere { .. } => turn.end(),
        // A torus carries slanted circles as well (Villarceau's), along
        // which the normal keeps no angle.
        Surface::Torus { frame, .. } => {
            let (a, b) = (frame.axis_unit().get(), circle.axis_unit().get());
            let r = circle.radius();
            if turn.zero(SquareEndRead::TorusParallel, a.cross(b).norm() * r)?
                || turn.zero(SquareEndRead::TorusMeridian, a.dot(b) * r)?
            {
                turn.end()
            } else {
                Err(no_kind())
            }
        }
        Surface::Spindle { .. } | Surface::Nurbs(_) | Surface::Approx(_) => Err(no_kind()),
    }
}

/// The plane through `q` whose outward normal is `outward`; `within` is a
/// direction in it.
pub(crate) fn flat<T: Real>(q: Point3<T>, outward: Vec3<T>, within: Vec3<T>) -> SquareEnd<T> {
    SquareEnd {
        surface: Surface::Plane {
            frame: framed(q, UnitVec3::squared(outward), within),
        },
        sense: FaceSense::ALONG,
        inner: None,
    }
}

/// **The end along a slanted cut of a cylinder**: the points of the ellipse
/// each carried square to the cylinder's axis, toward it or away. That is
/// one affine map of the ellipse, so the end between the ellipse and its
/// image is a rational patch with the ellipse's own arcs for one row and
/// their images for the other, and it is exact.
fn patch<T: Decide>(
    ellipse: &geom::Ellipse<T>,
    (frame, radius): (&Frame<T>, T),
    sense: FaceSense,
    edge: &EndEdge<'_, T>,
    thickness: T,
    band: Band,
) -> Option<SquareEnd<T>> {
    let (centre, axis) = (ellipse.frame().origin(), frame.axis());
    // How much of a point's distance from the axis is left inside.
    let kept = (radius - sense.signed(thickness)) / radius;
    let inward = |p: Point3<T>| {
        let from = p - frame.origin();
        let along = axis * from.dot(axis);
        frame.origin() + along + (from - along) * kept
    };
    let (from, to) = edge.span;
    let turn = to - from;
    let first = edge.carrier.eval(from) - centre;
    // A quarter turn on, the way the edge runs.
    let second = edge.carrier.eval(from + T::pi() * T::from_f64(0.5)) - centre;
    let third = T::pi() * T::from_f64(2.0 / 3.0);
    let short = decide(
        SquareEndRead::ShortArc,
        Margin::of((third - turn) * radius),
        band,
    );
    let row = if matches!(short, Ok(Sign::Positive)) {
        short_arc_row(centre, first, second, turn)
    } else {
        arc_row(centre, first, second, turn)
    };
    let one = |n: usize| core::num::NonZeroUsize::MIN.saturating_add(n - 1);
    let bezier = |degree: usize| {
        let ends = vec![(T::zero(), one(degree + 1)), (T::one(), one(degree + 1))];
        geom_core::spline::Knots::new(ends, degree).ok()
    };
    let (along, across) = (bezier(row.len() - 1)?, bezier(1)?);
    let (control, weights) = row
        .into_iter()
        .flat_map(|(p, w)| [(p, w), (inward(p), w)])
        .unzip();
    let net = geom::NurbsSurface::new(along, across, control, weights).ok()?;
    // The ellipse's principal directions stay square under the map, so
    // their images are the image's.
    let inner = {
        let carry = |d: Vec3<T>| {
            let along = axis * d.dot(axis);
            along + (d - along) * kept
        };
        let ((u, v), (a, b)) = (ellipse.plane_basis(), ellipse.semi_axes());
        let start = edge.carrier.eval(T::zero());
        let phase = ((start - centre).dot(u) / a, (start - centre).dot(v) / b);
        let (u, v) = (carry(u * a), carry(v * b));
        let sizes = (
            geom_core::Size::new(u.norm()).ok()?,
            geom_core::Size::new(v.norm()).ok()?,
        );
        let at = framed(inward(start), UnitVec3::squared(u.cross(v)), u);
        Curve3::Ellipse(geom::Ellipse::anchored_at(at, sizes, phase))
    };
    Some(SquareEnd {
        surface: Surface::Nurbs(std::sync::Arc::new(net)),
        // The chart's normal is `forward × −normal`.
        sense: FaceSense::of_same_sense(!edge.along),
        inner: Some(inner),
    })
}

/// **An arc of an ellipse under a third of a turn, as one rational
/// quadratic**, as [`arc_row`]: its middle point is where the tangents at
/// its ends meet, and its weight is the cosine of half the turn, at least a
/// half here. What reads the patch costs more with each degree.
fn short_arc_row<T: Real>(
    centre: Point3<T>,
    first: Vec3<T>,
    second: Vec3<T>,
    turn: T,
) -> Vec<(Point3<T>, T)> {
    let at = |angle: T| {
        let (sin, cos) = angle.sin_cos();
        first * cos + second * sin
    };
    let half = turn * T::from_f64(0.5);
    let weight = half.cos();
    vec![
        (centre + first, T::one()),
        (centre + at(half) / weight, weight),
        (centre + at(turn), T::one()),
    ]
}

/// **An arc of an ellipse as one rational quintic**, `turn` of it from the
/// end `first` of a semi-diameter from `centre`, `second` the conjugate one:
/// its control points and their weights.
///
/// The unit circle's point at the angle `2·arg q` is `q² / |q|²`, and here
/// `q` is the quadratic with the control points `1`, `e^{iα/4}`, `e^{iα/2}`
/// for the turn `α`, so the point runs over the whole turn at once and the
/// weights, `|q|²`'s raised one degree, are positive up to a full one. One
/// span has no joint, and a face's surface may not have a crease.
fn arc_row<T: Real>(
    centre: Point3<T>,
    first: Vec3<T>,
    second: Vec3<T>,
    turn: T,
) -> Vec<(Point3<T>, T)> {
    let f = T::from_f64;
    let (sin, cos) = (turn * f(0.25)).sin_cos();
    let q = (cos, sin);
    let mul = |a: (T, T), b: (T, T)| (a.0 * b.0 - a.1 * b.1, a.0 * b.1 + a.1 * b.0);
    let q2 = mul(q, q);
    let q4 = mul(q2, q2);
    // `q²`, then `|q|²`, on the quartic's Bernstein basis.
    let middle = (q2.0, q2.1);
    let square = [(T::one(), T::zero()), q, middle, mul(q, q2), q4];
    let w2 = (q2.0 + f(2.0)) / f(3.0);
    let size = [T::one(), cos, w2, cos, T::one()];
    (0..=5_u8)
        .map(|i| {
            let k = usize::from(i);
            let up = f(f64::from(i)) / f(5.0);
            let blend = |g: &dyn Fn(usize) -> T| {
                let low = if k == 0 { T::zero() } else { g(k - 1) * up };
                let high = if k == 5 {
                    T::zero()
                } else {
                    g(k) * (T::one() - up)
                };
                low + high
            };
            let weight = blend(&|j| size[j]);
            let (x, y) = (blend(&|j| square[j].0), blend(&|j| square[j].1));
            (centre + (first * x + second * y) / weight, weight)
        })
        .collect()
}

/// The frame at `origin` with axis `w`, its seam toward `u`.
fn framed<T: Real>(origin: Point3<T>, w: UnitVec3<T>, u: Vec3<T>) -> Frame<T> {
    Frame::of_motion(&RigidMotion::squared_about_stated(origin, w, u))
}

/// A circular edge of a face whose normal turns with it.
struct Turn<'a, T: Real> {
    circle: &'a Circle<T>,
    /// A point of the circle, the unit direction to it from the axis, and
    /// the face's outward normal there.
    q: Point3<T>,
    radial: Vec3<T>,
    normal: Vec3<T>,
    /// The direction out of the face across the edge at `q`.
    outward: Vec3<T>,
    thickness: T,
    band: Band,
}

impl<T: Decide> Turn<'_, T> {
    /// Whether `length` is decided zero.
    fn zero(&self, read: SquareEndRead, length: T) -> Result<bool, NoSquareEnd> {
        Ok(self.sign(read, length)? == Sign::Zero)
    }

    fn sign(&self, read: SquareEndRead, length: T) -> Result<Sign, NoSquareEnd> {
        decide(read, Margin::of(length), self.band)
            .map_err(|source| NoSquareEnd::Undecided(source.erased()))
    }

    /// The sense of an end whose chart normal at `q` is `chart`.
    fn sense(&self, chart: Vec3<T>) -> Result<FaceSense, NoSquareEnd> {
        let toward = self.outward.dot(chart) * self.thickness;
        Ok(FaceSense::of_same_sense(
            self.sign(SquareEndRead::OutwardSide, toward)? == Sign::Positive,
        ))
    }

    /// The end the circle's normals sweep: `normal = c·ρ + s·a` at `q`, for
    /// `ρ` the direction from the axis to `q` and `a` the axis.
    fn end(&self) -> Result<SquareEnd<T>, NoSquareEnd> {
        let axis = self.circle.axis_unit();
        let radius = self.circle.radius();
        let radial = self.radial;
        let (c, s) = (self.normal.dot(radial), self.normal.dot(axis.get()));
        let leans = self.sign(SquareEndRead::LeansOffPlane, s * self.thickness)?;
        if leans == Sign::Zero {
            return Ok(flat(self.q, self.outward, radial));
        }
        let across = self.sign(SquareEndRead::LeansOffAxis, c * self.thickness)?;
        if across == Sign::Zero {
            let held = Radius::of(
                radius,
                SizeRole::Computed,
                RadiusMint::Convention,
                self.band,
            )
            .map_err(|why| match why.refusal(self.band) {
                geom::RadiusRefusal::Band(source) => NoSquareEnd::Undecided(source),
                geom::RadiusRefusal::Size(_) => {
                    unreachable!("a circle's radius is finite by its type")
                }
            })?;
            return Ok(SquareEnd {
                surface: Surface::Cylinder {
                    frame: framed(self.q - radial * radius, axis, radial),
                    radius: held,
                },
                sense: self.sense(radial)?,
                inner: None,
            });
        }
        // The normal through `q` meets the axis at the apex, and the cone
        // opens from there toward the circle.
        let apex = self.q - self.normal * (radius / c);
        let opens = if leans == across { axis } else { -axis };
        // Neither lean decided zero, so the angle is strictly between a
        // line and a plane.
        // atan2: upper-half — both arguments are magnitudes
        let half_angle = HalfAngle::new(c.abs().atan2(s.abs())).unwrap_or_else(|why| {
            unreachable!("a lean decided off both its limits has no half-angle: {why}")
        });
        Ok(SquareEnd {
            surface: Surface::Cone {
                frame: framed(apex, opens, radial),
                half_angle,
            },
            sense: self.sense(radial * s.abs() - opens.get() * c.abs())?,
            inner: None,
        })
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod rows {
    use super::*;
    use geom::SurfaceKind;
    use geom_brep::{implicit_gradient, implicit_residual};
    use geom_core::{Size, Tol};

    const T: f64 = 0.2;

    fn band() -> Band {
        Band::linear(Tol::witness()).unwrap()
    }

    fn frame(o: [f64; 3], w: Vec3<f64>, u: Vec3<f64>) -> Frame<f64> {
        framed(Point3::new(o[0], o[1], o[2]), UnitVec3::squared(w), u)
    }

    fn z(o: [f64; 3]) -> Frame<f64> {
        frame(o, Vec3::unit_z(), Vec3::unit_x())
    }

    fn circle(at: Frame<f64>, r: f64) -> Curve3<f64> {
        Curve3::Circle(Circle::new(at, Size::given(r).unwrap()))
    }

    fn radius(r: f64) -> Radius<f64> {
        Radius::of(r, SizeRole::Given, RadiusMint::Convention, band()).unwrap()
    }

    fn cone(half: f64) -> Surface<f64> {
        Surface::Cone {
            frame: z([0.0; 3]),
            half_angle: HalfAngle::new(half).unwrap(),
        }
    }

    /// The end along `carrier`, held against its definition at points the
    /// constructor never read: it holds every point of the edge carried
    /// along the normal, square to the face, and faces out of it.
    fn checked(surface: &Surface<f64>, carrier: &Curve3<f64>, along: bool) -> SurfaceKind {
        let sense = FaceSense::ALONG;
        let edge = EndEdge {
            carrier,
            at: 0.3,
            span: (0.0, 0.6),
            along,
        };
        let end = square_end((surface, sense), &edge, T, band()).unwrap();
        for t in [-0.9, 0.1, 0.8, 2.0] {
            let q = carrier.eval(t);
            assert!(
                implicit_residual(surface, q).abs() < 1e-12,
                "the edge is on its face"
            );
            let n = implicit_outward_normal(surface, sense, q).vec();
            for d in [0.0, 0.5 * T, T] {
                let off = implicit_residual(&end.surface, q - n * d);
                assert!(off.abs() < 1e-12, "{off:e} off the end at {t}, {d} deep");
            }
            let ahead = carrier.deriv(t).normalize() * if along { 1.0 } else { -1.0 };
            let out = end
                .sense
                .signed(implicit_gradient(&end.surface, q))
                .normalize();
            assert!(
                (out - ahead.cross(n)).norm() < 1e-12,
                "the end faces out at {t}"
            );
        }
        end.surface.kind()
    }

    fn both_ways(surface: &Surface<f64>, carrier: &Curve3<f64>) -> SurfaceKind {
        let kind = checked(surface, carrier, true);
        assert_eq!(kind, checked(surface, carrier, false));
        kind
    }

    #[test]
    fn a_straight_edge_ends_in_a_plane() {
        let along_z = |x: f64, y: f64| {
            Curve3::line(Point3::new(x, y, 0.0), UnitVec3::squared(Vec3::unit_z()))
        };
        let plane = Surface::Plane {
            frame: frame([1.0, 0.0, 0.0], Vec3::unit_x(), Vec3::unit_z()),
        };
        assert_eq!(both_ways(&plane, &along_z(1.0, 2.0)), SurfaceKind::Plane);
        let cylinder = Surface::Cylinder {
            frame: z([0.0; 3]),
            radius: radius(2.0),
        };
        let at = along_z(2.0 * 0.7_f64.cos(), 2.0 * 0.7_f64.sin());
        assert_eq!(both_ways(&cylinder, &at), SurfaceKind::Plane);
        let ruling = Curve3::line(
            Point3::new(3.0 * 0.4_f64.sin(), 0.0, 3.0 * 0.4_f64.cos()),
            UnitVec3::squared(Vec3::new(0.4_f64.sin(), 0.0, 0.4_f64.cos())),
        );
        assert_eq!(both_ways(&cone(0.4), &ruling), SurfaceKind::Plane);
    }

    #[test]
    fn a_circle_ends_in_a_plane_a_cylinder_or_a_cone() {
        let plane = Surface::Plane {
            frame: z([0.0, 0.0, 1.0]),
        };
        assert_eq!(
            both_ways(&plane, &circle(z([0.0, 0.0, 1.0]), 2.0)),
            SurfaceKind::Cylinder
        );
        let cylinder = Surface::Cylinder {
            frame: z([0.0; 3]),
            radius: radius(2.0),
        };
        assert_eq!(
            both_ways(&cylinder, &circle(z([0.0, 0.0, 1.0]), 2.0)),
            SurfaceKind::Plane
        );
        // Both nappes, whose normals lean opposite ways to the axis.
        for v in [3.0_f64, -3.0] {
            let at = z([0.0, 0.0, v * 0.4_f64.cos()]);
            let rim = circle(at, (v * 0.4_f64.sin()).abs());
            assert_eq!(both_ways(&cone(0.4), &rim), SurfaceKind::Cone);
        }
        let sphere = Surface::Sphere {
            frame: z([0.0; 3]),
            radius: radius(2.0),
        };
        assert_eq!(
            both_ways(&sphere, &circle(z([0.0; 3]), 2.0)),
            SurfaceKind::Plane
        );
        for h in [1.2, -1.2] {
            assert_eq!(
                both_ways(&sphere, &circle(z([0.0, 0.0, h]), 1.6)),
                SurfaceKind::Cone
            );
        }
    }

    fn torus() -> Surface<f64> {
        Surface::Torus {
            frame: z([0.0; 3]),
            ring: geom::RingTorus::of(3.0, 1.0, SizeRole::Given, RadiusMint::TorusTube, band())
                .unwrap(),
        }
    }

    #[test]
    fn a_toruss_own_circles_end_in_every_kind() {
        let round = |r: f64, h: f64| circle(z([0.0, 0.0, h]), r);
        assert_eq!(both_ways(&torus(), &round(4.0, 0.0)), SurfaceKind::Plane);
        assert_eq!(both_ways(&torus(), &round(2.0, 0.0)), SurfaceKind::Plane);
        assert_eq!(both_ways(&torus(), &round(3.0, 1.0)), SurfaceKind::Cylinder);
        assert_eq!(both_ways(&torus(), &round(3.6, 0.8)), SurfaceKind::Cone);
        let tube = circle(frame([3.0, 0.0, 0.0], Vec3::unit_y(), Vec3::unit_x()), 1.0);
        assert_eq!(both_ways(&torus(), &tube), SurfaceKind::Plane);
    }

    /// Villarceau's circle, on the plane through the centre that touches
    /// the tube twice, has the torus's major radius and a normal that turns
    /// against it, so it has no end of our kinds.
    #[test]
    fn a_slanted_circle_of_a_torus_has_no_square_end() {
        let (sin, cos) = (1.0 / 3.0, (8.0_f64).sqrt() / 3.0);
        let carrier = circle(
            frame([0.0, 1.0, 0.0], Vec3::new(-sin, 0.0, cos), Vec3::unit_y()),
            3.0,
        );
        for t in [0.0, 0.7, 2.0, 4.0] {
            assert!(implicit_residual(&torus(), carrier.eval(t)).abs() < 1e-12);
        }
        let edge = EndEdge {
            carrier: &carrier,
            at: 0.3,
            span: (0.0, 1.0),
            along: true,
        };
        let refused = square_end((&torus(), FaceSense::ALONG), &edge, T, band());
        assert!(matches!(refused, Err(NoSquareEnd::NoKind)), "{refused:?}");
    }

    /// A lean is decided by how far it carries the end over the wall, so
    /// one inside the band is refused and not told flat.
    #[test]
    fn a_lean_in_the_band_is_undecided() {
        let sphere = Surface::Sphere {
            frame: z([0.0; 3]),
            radius: radius(2.0),
        };
        let lean = 3.0 * Tol::witness().eps() / T;
        let carrier = circle(z([0.0, 0.0, 2.0 * lean]), 2.0 * (1.0 - lean * lean).sqrt());
        let edge = EndEdge {
            carrier: &carrier,
            at: 0.3,
            span: (0.0, 1.0),
            along: true,
        };
        let refused = square_end((&sphere, FaceSense::ALONG), &edge, T, band());
        assert!(
            matches!(refused, Err(NoSquareEnd::Undecided(_))),
            "{refused:?}"
        );
    }
}
