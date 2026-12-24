//! **An implicit partner of a spline wall**: a plane, cylinder, cone,
//! sphere or torus read through its canonical form `f` in its own chart frame,
//! the one exact description it has (C3's per-side rule), so the section
//! of it and a wall `S` is the zero set of `φ = f∘S` over the wall's knot
//! rectangle (C5).
//!
//! The forms are the curve × face table's
//! ([`geom_core::canonical_form::CanonicalSurface`]): `z`,
//! `x² + y² − R²`, `cos²α·(x² + y²) − sin²α·z²`, `x² + y² + z² − r²` and
//! `(x² + y² + z² + R² − r²)² − 4R²(x² + y²)`, in metres, metres² three
//! times and metres⁴. The plane's divisor is 1: its form is the
//! distance itself. Every enclosure here is of `f` itself
//! over a box of the frame, and a distance in metres is read from it
//! through the form's divisor ([`Meters`]) in the direction its decision
//! needs:
//!
//! - **a floor** ([`ImplicitForm::floor_metres`]): `f` over an upper bound on
//!   the divisor, whose magnitude bounds the distance from the surface
//!   from below and whose sign is `f`'s. A reading past the band on it is
//!   a box definitely apart from the surface;
//! - **a ceiling** ([`ImplicitForm::ceiling_metres`]): an upper bound on that
//!   distance from an upper bound on `|f|` and a lower bound on the
//!   radial reach, through a lower bound on the divisor. A reading within
//!   the band on it is a box definitely within the band of the surface.
//!   On the torus the divisor's lower bound is `(ρ + R)² − r²`, positive
//!   only where `R > r`, which [`ImplicitForm::of`] decides of the operand
//!   before anything reads it. On the cone it is `ρ cos α + |z| sin α`,
//!   zero at the apex alone, so the ceiling there is the lesser of that
//!   quotient and `√|f|` ([`Meters::certified`]).
//!
//! **The cone's zero set is the double cone**, both nappes through the
//! apex, as every section of carriers reads it (C5). Its form is a
//! polynomial, so at the apex, where `∇f` vanishes, `φ` is as smooth as
//! anywhere and a wall through the apex has a critical point there, whose
//! Hessian is `f`'s own quadratic form on the wall's tangent plane.
//!
//! A slope of `φ` is a sine only over the gradient's length: the sine of
//! the angle between a direction `d` of the wall and the partner's
//! tangent plane is `|∇f·d| / (‖∇f‖·‖d‖)` at a point of the zero set, so
//! every slope read against the band is divided by an upper bound on
//! `‖∇f‖` over the region it is read on ([`ImplicitForm::gradient_sup`]).

use geom::{Surface, SurfaceKind};
use geom_core::canonical_form::CanonicalSurface;
use geom_core::interval::certification::Certification;
use geom_core::interval::{certified_hi, certified_lo};
use geom_core::k_stats::Magnitude;
use geom_core::{Band, Bounds, Ends, Indeterminate, Interval, Margin, Point3, Vec3};

use super::compensated::{self, ErrorBounded};
use super::enclose::Box3;
use crate::dihedral::decide_magnitude;
use crate::pcurve_cache::projected::{Locus, Meters};

/// **A plane, cylinder, cone, sphere or torus as a wall's partner**
/// (module docs).
#[derive(Clone, Debug)]
pub(crate) struct ImplicitForm {
    surface: Surface<f64>,
    /// The frame's origin: the plane's origin, the axis point, the
    /// apex, or the centre.
    origin: Vec3<Interval>,
    /// The frame, enclosing an exactly orthonormal one: the polar factor
    /// of the stored columns ([`certified_frame`]), `e₀` the reference
    /// direction's, `e₂` the axis's (the plane's normal's). A sphere's is
    /// the coordinate axes, whatever is stored: no reading of a sphere
    /// turns on its axes, and one taken through them would keep their
    /// rounding.
    frame: [Vec3<Interval>; 3],
    /// The same frame, by its columns, past an `f64`'s resolution
    /// ([`ImplicitForm::value_at`]), where it is a stored `f64` one's.
    fine: Option<[[ErrorBounded; 3]; 3]>,
    form: Form,
    /// The stored surface's `f` at the frame's origin: zero, except on a
    /// plane read at a pivot ([`ImplicitForm::lifted`]).
    lift: Interval,
}

geom_core::decisions! {
    /// Where a point of a wall stands to its partner's singular point.
    pub(crate) enum SingularPointRead {
        /// The point is a cone's apex ([`ImplicitForm::off_apex`]).
        AtApex,
    }
}

/// **The five forms**, their scalars as certification enclosures: the
/// plane `z`, the cylinder `x² + y² − R²`, the cone
/// `cos²α·(x² + y²) − sin²α·z²`, the sphere `x² + y² + z² − r²`, the torus
/// `(x² + y² + z² + R² − r²)² − 4R²(x² + y²)`.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Form {
    /// The plane through the frame's origin, normal to its third axis.
    Plane,
    /// The cylinder of `radius` about the frame's third axis.
    Cylinder {
        /// Its radius.
        radius: Interval,
    },
    /// The double cone about the frame's third axis, its apex the
    /// frame's origin.
    Cone {
        /// `sin α`, `α` its half-angle.
        sin: Interval,
        /// `cos α`.
        cos: Interval,
    },
    /// The sphere of `radius` about the frame's origin.
    Sphere {
        /// Its radius.
        radius: Interval,
    },
    /// The ring torus about the frame's third axis.
    Torus {
        /// Its major radius `R`.
        major: Interval,
        /// Its minor radius `r`.
        minor: Interval,
    },
}

/// What of a curved partner turns with it ([`ImplicitForm::turns_with`]).
#[derive(Clone, Copy, Debug)]
pub(crate) struct Turns {
    /// The partner's origin: a sphere's or a torus's centre, a cone's
    /// apex, a point of a cylinder's axis.
    pub(crate) centre: [Interval; 3],
    /// Its axis, a unit vector; `None` for a sphere, which has none.
    pub(crate) axis: Option<[Interval; 3]>,
}

impl Form {
    /// The form as the composites take it.
    pub(crate) fn canonical(self) -> CanonicalSurface {
        match self {
            Self::Plane => CanonicalSurface::Plane,
            Self::Cylinder { radius } => CanonicalSurface::Cylinder { radius },
            Self::Cone { sin, cos } => CanonicalSurface::Cone {
                cos2: cos.sqr(),
                sin2: sin.sqr(),
            },
            Self::Sphere { radius } => CanonicalSurface::Sphere { radius },
            Self::Torus { major, minor } => CanonicalSurface::Torus { major, minor },
        }
    }

    /// Its conversion between `|f|` and metres.
    fn meters(self) -> Meters<Interval> {
        match self {
            Self::Plane => Meters::Plane,
            Self::Cylinder { radius } => Meters::Cylinder { radius },
            Self::Cone { sin, cos } => Meters::Cone {
                sin,
                cos,
                locus: Locus::Carrier,
            },
            Self::Sphere { radius } => Meters::Sphere { radius },
            Self::Torus { major, minor } => Meters::Torus { major, minor },
        }
    }
}

/// The plane's kind ([`ImplicitForm::kind`]).
pub(crate) const PLANE: &str = "plane";

/// The refusal of a surface that is no implicit partner.
const NOT_A_PARTNER: &str = concat!(
    "only ",
    implicit_partners!(),
    " is an implicit partner here"
);

/// **A stored `f64` frame as every certified partner read takes it**: its
/// origin, and the columns `u_ref`, `v_ref`, `axis` of the enclosure of
/// its polar factor (`Frame`'s walk to [`Interval`], decision
/// 1 of PR 7131), the rotation the `Interval` lift reads the carrier on.
/// Never the stored entries lifted as points and squared at the scalar,
/// which is a second carrier a rounding of turn away, and near a graze of
/// a far partner more than the band apart.
pub(crate) fn certified_frame(frame: &geom::Frame<f64>) -> (Vec3<Interval>, [Vec3<Interval>; 3]) {
    let motion = geom_core::scalar_map::Included::included::<geom_core::Interval>(frame).motion();
    let o = motion.origin();
    (
        Vec3::new(o.x, o.y, o.z),
        [motion.u().get(), motion.v().get(), motion.w().get()],
    )
}

/// The coordinate axes, as a frame's columns.
fn coordinate_axes() -> [Vec3<Interval>; 3] {
    let (o, i) = (Interval::point(0.0), Interval::point(1.0));
    [Vec3::new(i, o, o), Vec3::new(o, i, o), Vec3::new(o, o, i)]
}

impl ImplicitForm {
    /// **The name of a kind an implicit form is minted from**: the one test of the partner kinds (`implicit_partners!`
    /// names them), for a refusal's text; `None` for a spheroid, a spindle or a
    /// spline.
    pub(crate) fn kind(kind: SurfaceKind) -> Option<&'static str> {
        match kind {
            SurfaceKind::Plane => Some(PLANE),
            SurfaceKind::Cylinder => Some("cylinder"),
            SurfaceKind::Cone => Some("cone"),
            SurfaceKind::Sphere => Some("sphere"),
            SurfaceKind::Torus => Some("torus"),
            SurfaceKind::EllipticCylinder
            | SurfaceKind::Spheroid
            | SurfaceKind::Spindle
            | SurfaceKind::Nurbs
            | SurfaceKind::Approx => None,
        }
    }

    /// The partner `surface`, or why it is none: a surface of no partner
    /// kind ([`Self::kind`]) is none; a frame that does not certify
    /// refuses. A cylinder's or a sphere's radius is its witness
    /// ([`geom::Radius`]), a cone's half-angle its own
    /// ([`geom::HalfAngle`]), its sine and cosine enclosed about the
    /// stored angle's, and a torus's radii its ring
    /// ([`geom::RingTorus`]), and none is read again.
    pub(crate) fn of(surface: &Surface<f64>) -> Result<Self, &'static str> {
        if Self::kind(surface.kind()).is_none() {
            return Err(NOT_A_PARTNER);
        }
        let form = match *surface {
            Surface::Plane { .. } => Form::Plane,
            Surface::Cylinder { radius, .. } => Form::Cylinder {
                radius: Interval::point(radius.get()),
            },
            Surface::Cone { half_angle, .. } => {
                let (sin, cos) = crate::implicit::cone_sin_cos(half_angle.get(), Interval::point);
                Form::Cone { sin, cos }
            }
            Surface::Sphere { radius, .. } => Form::Sphere {
                radius: Interval::point(radius.get()),
            },
            Surface::Torus { ring, .. } => Form::Torus {
                major: Interval::point(ring.major_radius()),
                minor: Interval::point(ring.minor_radius()),
            },
            _ => return Err(NOT_A_PARTNER),
        };
        let stored = surface
            .frame()
            .ok_or("only an analytic surface has a chart frame")?;
        let (origin, frame) = certified_frame(&stored);
        if !frame
            .iter()
            .all(|v| v.x.is_certified() && v.y.is_certified() && v.z.is_certified())
        {
            return Err("the partner's chart frame does not certify");
        }
        if let Form::Sphere { .. } = form {
            return Ok(Self {
                surface: surface.clone(),
                origin,
                frame: coordinate_axes(),
                fine: None,
                form,
                lift: Interval::point(0.0),
            });
        }
        let motion = stored.motion();
        let columns = [motion.u(), motion.v(), motion.w()].map(|c| c.get().to_array());
        Ok(Self {
            surface: surface.clone(),
            origin,
            frame,
            fine: compensated::rotation(&columns),
            form,
            lift: Interval::point(0.0),
        })
    }

    /// **This form read through a frame enclosure**: `frame` (`e₀`, `e₁`,
    /// `e₂`) in place of the one squared from the stored surface's axes,
    /// for a partner whose `f64` surface stands on its frame's midpoints
    /// ([`crate::ssi::certify::chart_partner_form`]): an enclosure of the
    /// partner's own rotation, so every value and gradient the form reads
    /// encloses the partner's. A sphere's axes are none of its own, and it
    /// keeps the coordinate ones.
    pub(crate) fn with_frame(self, frame: [Vec3<Interval>; 3]) -> Self {
        if let Form::Sphere { .. } = self.form {
            return self;
        }
        Self {
            frame,
            fine: None,
            ..self
        }
    }

    /// **The plane read at a pivot, lifted onto its stored plane**: the
    /// same form, with `lift` the stored plane's `f` at this one's
    /// origin, so that `f + lift` is the stored plane's `f`
    /// ([`ImplicitForm::plus_lift`]).
    pub(crate) fn lifted(self, lift: Interval) -> Self {
        Self { lift, ..self }
    }

    /// The stored surface's `f`, from this form's `f`: the value an
    /// exact empty answer reads the sign of. A distance read against the
    /// band reads this form's own `f`, its band padded by the lift.
    pub(crate) fn plus_lift(&self, f: Interval) -> Interval {
        f + self.lift
    }

    /// `lift` ([`ImplicitForm::lifted`]).
    pub(crate) fn lift(&self) -> Interval {
        self.lift
    }

    /// **What of this partner turns with it**, which the frame a wall is
    /// read against it in stands on ([`super::enclose::Seat`]): a
    /// cylinder's, a cone's or a torus's axis, and of a sphere its centre
    /// alone: its three stored axes are a choice, as the others' reference
    /// direction is. `None` for a plane, whose readings are the world's.
    pub(crate) fn turns_with(&self) -> Option<Turns> {
        let [_, _, axis] = self.frame.map(|v| [v.x, v.y, v.z]);
        let axis = match self.form {
            Form::Plane => return None,
            Form::Sphere { .. } => None,
            Form::Cylinder { .. } | Form::Cone { .. } | Form::Torus { .. } => Some(axis),
        };
        Some(Turns {
            centre: [self.origin.x, self.origin.y, self.origin.z],
            axis,
        })
    }

    /// **What a reading over the window `w` seats the wall by**
    /// ([`super::enclose::NurbsBoxes::seated_at`]), the one home of that
    /// choice: a reading over a box is taken in the seat of what
    /// [`Self::turns_with`] names, and a reading at a point in the world's
    /// frame. A seat tightens a box that sits askew to the axes. A point
    /// has no box to tighten, so the seat's turn would only add its
    /// rounding, which a Newton step to a node can carry past ε.
    pub(crate) fn seated_over(&self, w: super::enclose::UvWindow) -> Option<Turns> {
        let point = w.u.start() == w.u.end() && w.v.start() == w.v.end();
        self.turns_with().filter(|_| !point)
    }

    /// **This partner written in `seat`**, a frame that stands on what
    /// [`Self::turns_with`] names: the canonical form on the coordinate
    /// axes, which a wall written there is read against.
    pub(crate) fn in_seat(&self, seat: &super::enclose::Seat) -> Self {
        let [x, y, z] = seat.point([self.origin.x, self.origin.y, self.origin.z]);
        Self {
            surface: self.surface.clone(),
            origin: Vec3::new(x, y, z),
            frame: coordinate_axes(),
            fine: None,
            form: self.form,
            lift: self.lift,
        }
    }

    /// The form.
    pub(crate) fn form(&self) -> Form {
        self.form
    }

    /// The partner's kind, for a refusal's text.
    pub(crate) fn name(&self) -> &'static str {
        match self.form {
            Form::Plane => PLANE,
            Form::Cylinder { .. } => "cylinder",
            Form::Cone { .. } => "cone",
            Form::Sphere { .. } => "sphere",
            Form::Torus { .. } => "torus",
        }
    }

    /// A world box written in the frame.
    pub(crate) fn framed(&self, b: Box3) -> Vec3<Interval> {
        let g = Vec3::new(b.x, b.y, b.z) - self.origin;
        Vec3::new(
            g.dot(self.frame[0]),
            g.dot(self.frame[1]),
            g.dot(self.frame[2]),
        )
    }

    /// A world point written in the frame.
    pub(crate) fn framed_point(&self, p: Point3<f64>) -> Vec3<Interval> {
        let x = |c: f64| Interval::point(c);
        self.framed(Box3 {
            x: x(p.x),
            y: x(p.y),
            z: x(p.z),
        })
    }

    /// `f` over the frame box `q`.
    pub(crate) fn value(&self, q: Vec3<Interval>) -> Interval {
        let radial = q.x.sqr() + q.y.sqr();
        match self.form {
            Form::Plane => q.z,
            Form::Cylinder { radius } => radial - radius.sqr(),
            Form::Cone { sin, cos } => cos.sqr() * radial - sin.sqr() * q.z.sqr(),
            Form::Sphere { radius } => radial + q.z.sqr() - radius.sqr(),
            Form::Torus { major, minor } => {
                let shifted = radial + q.z.sqr() + major.sqr() - minor.sqr();
                let expanded = shifted.sqr() - Interval::point(4.0) * major.sqr() * radial;
                // The same quartic as `(D² − r²)(D′² − r²)`, `D` and `D′`
                // the distances to the core circle's near and far points
                // in the box's meridian plane. The expanded form cancels
                // two terms of size `4R⁴`, so over a box of width `w` it
                // spreads by about `16R³w` where the quartic varies by
                // `8R²r·w`; the near factor reads its variation at the
                // tube's own scale. Each spelling encloses the quartic, so
                // their meet does, and the expanded one is the tighter
                // over a box thin across the meridian. Over a box with an
                // uncertified component the meet refuses.
                let rho = radial.sqrt();
                let cross = q.z.sqr() - minor.sqr();
                let near = (rho - major).sqr() + cross;
                let far = (rho + major).sqr() + cross;
                expanded.meet(near * far)
            }
        }
    }

    /// **`f` at the world point `p`, past an `f64`'s resolution**: the
    /// canonical form in error-bounded double-double arithmetic
    /// ([`super::compensated`]). [`Self::value`] rounds at the size of the
    /// terms that cancel, a sphere's `r²`, so on a wall that crosses the
    /// partner at a shallow angle it holds zero over a stretch the two
    /// surfaces' own numbers resolve. `None` where a bound is not trusted.
    ///
    /// Re-posing it does not narrow it in plain intervals. As a signed
    /// distance times a factor that keeps its sign, `(|d| − r)(|d| + r)`,
    /// where nothing of size `r²` cancels, the form is as wide: what
    /// rounds is the point less the partner's own centre and radius, at
    /// their size. A change from a nearby point needs that point's value,
    /// which is the same subtraction. At a metre that is 1e-15 to 4e-15
    /// (a torus's quartic, 5e-14 to 1.2e-13), and some arcs' ends at ε
    /// 1e-12 are placed only below it.
    ///
    /// A cone's sine and cosine, and a frame that is no stored `f64` one's,
    /// enter as their intervals, so there it is as wide as those make it.
    pub(crate) fn value_at(&self, p: &[ErrorBounded; 3]) -> Option<Interval> {
        let within = ErrorBounded::within;
        let of = |v: Vec3<Interval>| v.to_array().map(within);
        let o = of(self.origin);
        let g: [ErrorBounded; 3] = core::array::from_fn(|k| p[k].sub(o[k]));
        let frame = self.fine.unwrap_or_else(|| self.frame.map(of));
        let [x, y, z] = frame.each_ref().map(|e| compensated::dot(&g, e));
        let sqr = |a: ErrorBounded| a.mul(a);
        let radial = || sqr(x).add(sqr(y));
        let f = match self.form {
            Form::Plane => z,
            Form::Cylinder { radius } => radial().sub(sqr(within(radius))),
            Form::Cone { sin, cos } => sqr(within(cos))
                .mul(radial())
                .sub(sqr(within(sin)).mul(sqr(z))),
            // The frame is orthonormal: the distance needs no turn.
            Form::Sphere { radius } => compensated::dot(&g, &g).sub(sqr(within(radius))),
            Form::Torus { major, minor } => {
                let (major, radial) = (sqr(within(major)), radial());
                let shifted = radial.add(sqr(z)).add(major).sub(sqr(within(minor)));
                let four = ErrorBounded::exact(4.0);
                sqr(shifted).sub(four.mul(major).mul(radial))
            }
        };
        f.enclosure()
    }

    /// `∇f` over the frame box `q`, in the frame's coordinates.
    pub(crate) fn frame_gradient(&self, q: Vec3<Interval>) -> Vec3<Interval> {
        let two = Interval::point(2.0);
        match self.form {
            Form::Plane => Vec3::new(
                Interval::point(0.0),
                Interval::point(0.0),
                Interval::point(1.0),
            ),
            Form::Cylinder { .. } => Vec3::new(two * q.x, two * q.y, Interval::point(0.0)),
            Form::Cone { sin, cos } => {
                let (across, along) = (two * cos.sqr(), two * sin.sqr());
                Vec3::new(
                    across * q.x,
                    across * q.y,
                    Interval::point(0.0) - along * q.z,
                )
            }
            Form::Sphere { .. } => Vec3::new(two * q.x, two * q.y, two * q.z),
            Form::Torus { major, minor } => {
                let shifted = q.x.sqr() + q.y.sqr() + q.z.sqr() + major.sqr() - minor.sqr();
                let four = Interval::point(4.0) * shifted;
                // One factor times `x`: `4s·x − 8R²·x` read as two terms
                // spreads three times as wide, both of size `8R³`.
                let radial = four - Interval::point(8.0) * major.sqr();
                Vec3::new(radial * q.x, radial * q.y, four * q.z)
            }
        }
    }

    /// A world vector written in the frame.
    pub(crate) fn frame_vector(&self, d: Vec3<Interval>) -> Vec3<Interval> {
        Vec3::new(
            d.dot(self.frame[0]),
            d.dot(self.frame[1]),
            d.dot(self.frame[2]),
        )
    }

    /// `∇²f` over the frame box `q`, in the frame's coordinates, by rows.
    pub(crate) fn frame_hessian(&self, q: Vec3<Interval>) -> [[Interval; 3]; 3] {
        let (o, two) = (Interval::point(0.0), Interval::point(2.0));
        match self.form {
            Form::Plane => [[o; 3]; 3],
            Form::Cylinder { .. } => [[two, o, o], [o, two, o], [o, o, o]],
            Form::Cone { sin, cos } => {
                let (across, along) = (two * cos.sqr(), o - two * sin.sqr());
                [[across, o, o], [o, across, o], [o, o, along]]
            }
            Form::Sphere { .. } => [[two, o, o], [o, two, o], [o, o, two]],
            Form::Torus { major, minor } => {
                // f = s² − 4R²(x² + y²), s = |q|² + R² − r²: ∇²f is
                // 4s·I + 8·q qᵀ − 8R²·diag(1, 1, 0).
                let shifted = q.x.sqr() + q.y.sqr() + q.z.sqr() + major.sqr() - minor.sqr();
                let (four, eight) = (Interval::point(4.0) * shifted, Interval::point(8.0));
                let r2 = eight * major.sqr();
                let c = [q.x, q.y, q.z];
                let mut h = [[o; 3]; 3];
                for (i, row) in h.iter_mut().enumerate() {
                    for (j, e) in row.iter_mut().enumerate() {
                        *e = eight * c[i] * c[j];
                        if i == j {
                            *e = *e + four - if i < 2 { r2 } else { o };
                        }
                    }
                }
                h
            }
        }
    }

    /// `∇f` over the frame box `q`, in world coordinates.
    pub(crate) fn gradient(&self, q: Vec3<Interval>) -> Vec3<Interval> {
        let g = self.frame_gradient(q);
        self.frame[0] * g.x + self.frame[1] * g.y + self.frame[2] * g.z
    }

    /// `∇f` in world coordinates where it is the same at every point: the
    /// plane's, the frame's third axis (its unit normal). `None` for a
    /// curved form, whose gradient turns with the point.
    pub(crate) fn constant_gradient(&self) -> Option<Vec3<Interval>> {
        match self.form {
            Form::Plane => Some(self.frame[2]),
            Form::Cylinder { .. }
            | Form::Cone { .. }
            | Form::Sphere { .. }
            | Form::Torus { .. } => None,
        }
    }

    /// An upper bound on `‖∇f‖` over the frame box `q`; `NaN` where it
    /// does not certify. The frame encloses an exactly orthonormal one,
    /// so the frame's coordinates carry the world length.
    pub(crate) fn gradient_sup(&self, q: Vec3<Interval>) -> f64 {
        let g = self.frame_gradient(q);
        certified_hi((g.x.sqr() + g.y.sqr() + g.z.sqr()).sqrt())
    }

    /// **How far the frame box `q` stands from the partner's singular
    /// point**, a cone's apex, decided against the band ([`SingularPointRead::AtApex`]) over
    /// the whole box: at the apex where its farthest point is, past the band
    /// only where its nearest point is (a box holding the apex never), and
    /// escalated between; past the band for a form with no such point.
    /// `∇f` is zero at the apex and has no direction there, so nothing
    /// read off its sign within the band of it says which side of the
    /// cone a wall is on.
    ///
    /// # Errors
    ///
    /// The band's escalation.
    pub(crate) fn off_apex(
        &self,
        q: Vec3<Interval>,
        band: Band,
    ) -> Result<Magnitude, Indeterminate> {
        let Form::Cone { .. } = self.form else {
            return Ok(Magnitude::Positive);
        };
        let distance = (q.x.sqr() + q.y.sqr() + q.z.sqr()).sqrt();
        decide_magnitude(SingularPointRead::AtApex, Margin::of(distance), band)
            .map_err(geom_core::Escalation::erased)
    }

    /// **A floor in metres** (module docs): `f`'s enclosure over the
    /// upper bound of the form's divisor over the frame box `q`, a signed
    /// enclosure whose magnitude bounds the distance of `q`'s points from
    /// the surface from below. Refused where the divisor has no positive
    /// finite upper bound.
    pub(crate) fn floor_metres(&self, f: Interval, q: Vec3<Interval>) -> Interval {
        let divisor = self.form.meters().divisor(q);
        let sup = divisor.ends().map_or(f64::NAN, Ends::mag);
        if !(sup > 0.0 && sup.is_finite()) {
            return Interval::refused();
        }
        f / Interval::point(sup)
    }

    /// **A ceiling in metres** (module docs): an upper bound on the
    /// distance from the surface of a point of the frame box `q` where
    /// `|f| ≤ mag`, through [`Meters::certified`] at `q`'s least radial
    /// reach (from the axis on the cylinder, the cone and the torus, from
    /// the centre on the sphere) and its height along the axis, which the
    /// cone reads. `+∞` where it does not certify.
    pub(crate) fn ceiling_metres(&self, mag: f64, q: Vec3<Interval>) -> f64 {
        let reach = match self.form {
            Form::Sphere { .. } => q.x.sqr() + q.y.sqr() + q.z.sqr(),
            _ => q.x.sqr() + q.y.sqr(),
        }
        .sqrt();
        let (Some(reach), Some(z), true) =
            (reach.ends(), q.z.ends(), mag.is_finite() && mag >= 0.0)
        else {
            return f64::INFINITY;
        };
        let rho = (
            Interval::point(reach.lo().max(0.0)),
            Interval::point(reach.hi()),
        );
        self.form
            .meters()
            .certified(Interval::point(mag), rho, z.pair(), |lever| {
                certified_lo(lever) > 0.0
            })
            .and_then(|d| d.ends())
            .map(Ends::hi)
            .filter(|d| d.is_finite())
            .map_or(f64::INFINITY, |d| d.max(0.0))
    }

    /// The partner's residual at `p` in metres
    /// ([`crate::implicit_residual`], the kernel's linearized form), the
    /// value a settled point is held to.
    pub(crate) fn residual(&self, p: Point3<f64>) -> f64 {
        crate::implicit_residual(&self.surface, p)
    }

    /// The residual's rate along `d` at `p`.
    pub(crate) fn residual_rate(&self, p: Point3<f64>, d: Vec3<f64>) -> f64 {
        crate::implicit_gradient(&self.surface, p).dot(d)
    }
}

/// **A wall read against an implicit partner before any march**: its
/// chart speeds, its accounting floor over its knot rectangle and the
/// settling tolerance of its boundary pass and march, minted once, as
/// the NURBS × NURBS lane mints its own ([`super::Section`]), with no
/// plane chart and no ℝ⁴ system: a crossing is settled on the wall
/// alone. The residual a state settles to is read at the wall's point
/// written in the partner's frame (about the plane's origin, or a curved
/// partner's centre or axis), so the tolerance reads
/// the louder of the wall's coordinates and those.
pub(crate) struct ImplicitWall<'a> {
    charted: super::ChartedNurbs<'a, f64>,
    floor: super::exhaust::SweepFloor<super::exhaust::UvRect>,
    tol: super::march::MarchTol,
    domain: super::SsiDomain,
    band: geom_core::Band,
}

impl<'a> ImplicitWall<'a> {
    /// The wall `wall` over `domain` at `band`.
    ///
    /// # Errors
    ///
    /// [`super::SsiError::OperandNotFinite`] for a wall that is not
    /// finite, [`super::SsiError::DomainUnusable`],
    /// [`super::SsiError::ChartSpeed`], the floor's refusal
    /// ([`super::SsiError::FloorUnresolvable`]) and the boundary pass's
    /// settling tolerance's.
    pub(crate) fn of(
        wall: &'a geom::NurbsSurface<f64>,
        domain: super::SsiDomain,
        band: geom_core::Band,
    ) -> Result<Self, super::SsiError> {
        Self::of_charted((wall, super::ChartedNurbs::mint), domain, band)
    }

    /// [`ImplicitWall::of`] with the wall's chart had from `chart`, called
    /// where [`ImplicitWall::of`] mints it (after the wall and the domain
    /// are checked, so the refusals come in the same order): the mint
    /// itself, or a chart a caller minted once for the operation. **The
    /// chart must be of `wall`**: the door checks that it is the very
    /// surface, in every build, and refuses otherwise.
    ///
    /// # Errors
    ///
    /// As [`ImplicitWall::of`], with the chart's own refusals, and
    /// [`super::SsiError::WrongLane`] where the chart is of another
    /// surface.
    pub(crate) fn of_charted(
        (wall, chart): (
            &'a geom::NurbsSurface<f64>,
            impl FnOnce(
                &'a geom::NurbsSurface<f64>,
            ) -> Result<super::ChartedNurbs<'a, f64>, super::SsiError>,
        ),
        domain: super::SsiDomain,
        band: geom_core::Band,
    ) -> Result<Self, super::SsiError> {
        super::finite_net("NURBS wall", wall)?;
        domain.check()?;
        let charted = chart(wall)?;
        if !core::ptr::eq(charted.surface(), wall) {
            return Err(super::SsiError::WrongLane {
                expected: "the wall paired with a chart minted from it",
            });
        }
        let (ud, vd) = (wall.knot_values_u().domain(), wall.knot_values_v().domain());
        let root = super::exhaust::UvRect { u: ud, v: vd };
        let speed = charted.speeds().max();
        let floor = super::exhaust::SweepFloor::chart(
            root,
            domain.floor(band),
            speed,
            super::exhaust::FloorKind::Accounting,
        )?;
        let tol = super::march::MarchTol::from_band(band, Self::readout(wall, root, speed)?)?;
        Ok(Self {
            charted,
            floor,
            tol,
            domain,
            band,
        })
    }

    /// The wall's control hull, which holds every point of it.
    fn hull(wall: &geom::NurbsSurface<f64>) -> Result<Box3, super::SsiError> {
        wall.control()
            .iter()
            .map(|&p| Box3::between(p, p))
            .reduce(Box3::hull)
            .ok_or(super::SsiError::UnsupportedCertificate {
                what: "a NURBS wall with no control point",
            })
    }

    /// The wall's own readout: its coordinates, which bound the states
    /// (they are the wall's points), and its chart's.
    fn readout(
        wall: &geom::NurbsSurface<f64>,
        root: super::exhaust::UvRect,
        speed: geom_core::SupSpeed<f64>,
    ) -> Result<super::march::Readout, super::SsiError> {
        Ok(
            super::march::Readout::on_operands(Self::hull(wall)?, super::SSI_SPLINE_NOISE_ULPS)
                .or_chart(root, speed, super::SSI_SPLINE_NOISE_ULPS),
        )
    }

    /// **The tolerance a march against `curved` settles to**: the louder
    /// of the wall's own readout and the wall written about the partner's
    /// centre or axis, where the residual a state settles to is read.
    /// Minted only where a march runs, so a pose the classification
    /// decides without one never meets it.
    ///
    /// # Errors
    ///
    /// The tolerance's refusal ([`super::SsiError::SettlingUnresolvable`],
    /// naming the partner's reach where that binds).
    pub(crate) fn march_tol(
        &self,
        form: &ImplicitForm,
    ) -> Result<super::march::MarchTol, super::SsiError> {
        super::march::MarchTol::from_band(self.band, self.march_readout(form)?)
    }

    /// The readout a march against `curved` settles by: the louder of
    /// the wall's own and the wall written about the partner's centre or
    /// axis.
    pub(crate) fn march_readout(
        &self,
        form: &ImplicitForm,
    ) -> Result<super::march::Readout, super::SsiError> {
        let wall = self.charted.surface();
        let root = self.floor.root();
        let framed = form.framed(Self::hull(wall)?);
        let about = super::march::Readout::about_partner(
            Box3 {
                x: framed.x,
                y: framed.y,
                z: framed.z,
            },
            super::SSI_QUADRIC_NOISE_ULPS,
        );
        Ok(Self::readout(wall, root, self.charted.speeds().max())?.louder(about))
    }

    /// The wall's chart enclosures over its own cells.
    pub(crate) fn boxes(&self) -> &super::enclose::NurbsBoxes<'a, f64> {
        self.charted.own_boxes()
    }

    /// The accounting floor over the wall's rectangle.
    pub(crate) fn account_floor(&self) -> super::exhaust::SweepFloor<super::exhaust::UvRect> {
        self.floor
    }

    /// The wall's chart, its speeds minted.
    pub(crate) fn charted(&self) -> &super::ChartedNurbs<'a, f64> {
        &self.charted
    }

    /// The domain the wall is read over.
    pub(crate) fn domain(&self) -> super::SsiDomain {
        self.domain
    }

    /// The run band.
    pub(crate) fn band(&self) -> geom_core::Band {
        self.band
    }

    /// **The boundary pass against `curved`** (C3; [`super::boundary`]),
    /// at the domain's floor and extent.
    ///
    /// # Errors
    ///
    /// As [`super::boundary::Pass::run`].
    pub(crate) fn pass(
        &self,
        form: &ImplicitForm,
    ) -> Result<super::boundary::BoundaryPass<[f64; 2]>, super::SsiError> {
        super::boundary::Pass {
            wall: self.charted.surface(),
            boxes: self.charted.own_boxes(),
            speeds: self.charted.speeds(),
            partner: form,
            tol: self.tol,
            floor: self.domain.floor(self.band),
            extent: self.domain.extent,
            band: self.band,
        }
        .run()
    }
}

/// **The polar factor's truth, in double-double**, for the rows that pin
/// a certified partner read to the carrier decision 1 names: a stored
/// frame's polar factor `R = M(I − ½G + O(G²))`, `G = MᵀM − I`, its
/// columns in double-double (the `O(G²)` term is about `u²`, far below
/// a double-double's last place at these scales), and a point's height
/// over that plane. Independent of the `Interval` arithmetic it judges.
#[cfg(test)]
pub(crate) mod polar_truth {
    use geom_core::exact::Dd;
    use geom_core::{Interval, Point3};

    /// The stored motion's columns `u`, `v`, `w`.
    fn columns(frame: &geom::Frame<f64>) -> [[f64; 3]; 3] {
        let m = frame.motion();
        [m.u().get(), m.v().get(), m.w().get()].map(|c| [c.x, c.y, c.z])
    }

    /// The polar factor's column `j`, in double-double.
    pub(crate) fn column(frame: &geom::Frame<f64>, j: usize) -> [Dd; 3] {
        let c = columns(frame);
        let dot = |a: usize, b: usize| {
            (0..3).fold(Dd::ZERO, |acc, k| acc + Dd::of(c[a][k]) * Dd::of(c[b][k]))
        };
        let g = |a: usize, b: usize| {
            let d = dot(a, b);
            if a == b { d + Dd::of(-1.0) } else { d }
        };
        let half = Dd::of(-0.5);
        std::array::from_fn(|k| {
            (0..3).fold(Dd::of(c[j][k]), |acc, i| {
                acc + half * (Dd::of(c[i][k]) * g(i, j))
            })
        })
    }

    /// `p − origin` along the polar factor's column `j`: `p`'s height
    /// over the polar plane at `j = 2`.
    pub(crate) fn coordinate(frame: &geom::Frame<f64>, p: Point3<f64>, j: usize) -> Dd {
        let c = column(frame, j);
        let o = frame.origin();
        let d = [
            Dd::difference(p.x, o.x),
            Dd::difference(p.y, o.y),
            Dd::difference(p.z, o.z),
        ];
        (0..3).fold(Dd::ZERO, |acc, k| acc + d[k] * c[k])
    }

    /// `p`'s height over the polar plane through the stored origin.
    pub(crate) fn height(frame: &geom::Frame<f64>, p: Point3<f64>) -> Dd {
        coordinate(frame, p, 2)
    }

    /// Whether the enclosure holds the double-double, decided exactly:
    /// a double-double difference errs by less than itself, so its sign
    /// is the exact difference's.
    pub(crate) fn holds(i: Interval, x: Dd) -> bool {
        use geom_core::test_support::RawEnds as _;
        (x - Dd::of(i.lo())).hi() >= 0.0 && (x - Dd::of(i.hi())).hi() <= 0.0
    }

    /// `n` tilted frames placed out to `reach` metres and a point on
    /// each a near-graze `h` off the stored plane, `reach` out along its
    /// seam: a seeded LCG, so a red names its draw.
    pub(crate) fn poses(n: usize, reach: f64) -> Vec<(geom::Frame<f64>, Point3<f64>)> {
        use geom_core::Vec3;
        let mut state: u64 = 0x9e37_79b9_7f4a_7c15;
        let mut next = move || {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            (state >> 11) as f64 / (1u64 << 53) as f64 * 2.0 - 1.0
        };
        (0..n)
            .map(|_| {
                let axis = Vec3::new(next(), next(), next() + 2.0);
                let seam = Vec3::new(next() + 2.0, next(), next());
                let origin = Point3::new(next() * reach, next() * reach, next() * reach);
                let frame = geom::Frame::new(origin, axis, seam);
                let (a, b, h) = (reach * (1.0 + next()), reach * next(), 1e-12 * next());
                let p = origin + frame.u_ref() * a + frame.v_ref() * b + frame.axis() * h;
                (frame, p)
            })
            .collect()
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use geom::Surface;
    use geom_core::test_support::RawEnds as _;
    use geom_core::{Interval, Point3, Vec3};

    use super::ImplicitForm;

    fn torus(major: f64, minor: f64) -> Surface<f64> {
        Surface::Torus {
            frame: geom::Frame::new(
                Point3::new(0.0, 0.0, 0.0),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
            ring: geom::RingTorus::fixture(major, minor, geom_core::Tol::witness()),
        }
    }

    /// **A form at a point holds its exact value, past an `f64`'s
    /// resolution**: a sphere, a cylinder, a torus and a plane on the
    /// world's axes (a frame that is its own polar factor) at drawn points
    /// within `2⁻³⁰` of the first three, against the canonical form in
    /// exact dyadics. Each enclosure is a few ulps of the value wide, with
    /// a floor near `2⁻⁹⁰` where the terms cancel; [`ImplicitForm::value`]
    /// is as wide as its terms' rounding. Red against a dropped `r²` term
    /// in the torus's shift, and against the form read in intervals.
    #[test]
    fn a_form_at_a_point_holds_its_exact_value() {
        use crate::ssi::compensated::ErrorBounded;
        use core::cmp::Ordering;
        use geom_core::test_support::exact as dy;
        let tol = geom_core::Tol::witness();
        let mut rng = test_utils::fuzz::start("form-at-a-point");
        for _ in 0..test_utils::fuzz::scaled(500) {
            let c = [0.0; 3].map(|_| rng.range(-2.0, 2.0));
            let frame = geom::Frame::new(
                Point3::new(c[0], c[1], c[2]),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
            );
            let (big, small) = (rng.range(1.0, 2.0), rng.range(0.1, 0.9));
            let (t, h) = (rng.range(0.0, 6.2), rng.range(0.0, 6.2));
            let off = rng.range(-1.0, 1.0) * 2.0_f64.powi(-30);
            let round = |rho: f64, z: f64| [c[0] + rho * t.cos(), c[1] + rho * t.sin(), c[2] + z];
            let radius = geom::Radius::fixture(small, tol);
            let tube = small + off;
            let kinds = [
                (
                    Surface::Sphere { frame, radius },
                    round(tube * h.cos(), tube * h.sin()),
                ),
                (Surface::Cylinder { frame, radius }, round(tube, h)),
                (
                    Surface::Torus {
                        frame,
                        ring: geom::RingTorus::fixture(big, small, tol),
                    },
                    round(big + tube * h.cos(), tube * h.sin()),
                ),
                (Surface::Plane { frame }, round(1.0, off)),
            ];
            for (surface, p) in kinds {
                let form = ImplicitForm::of(&surface).expect("a partner");
                let q: [_; 3] = core::array::from_fn(|k| dy(p[k]).minus(&dy(c[k])));
                let [x, y, z] = q.each_ref().map(|a| a.times(a));
                let sqr = |x: f64| dy(x).times(&dy(x));
                let radial = x.plus(&y);
                let want = match surface {
                    Surface::Sphere { .. } => radial.plus(&z).minus(&sqr(small)),
                    Surface::Cylinder { .. } => radial.minus(&sqr(small)),
                    Surface::Torus { .. } => {
                        let s = radial.plus(&z).plus(&sqr(big)).minus(&sqr(small));
                        s.times(&s).minus(&sqr(big).times(&radial).scaled(2))
                    }
                    _ => q[2].clone(),
                };
                let got = form
                    .value_at(&p.map(ErrorBounded::exact))
                    .expect("a trusted bound");
                assert!(
                    want.minus(&dy(got.lo())).sign() != Ordering::Less
                        && dy(got.hi()).minus(&want).sign() != Ordering::Less,
                    "{surface:?} at {p:?}: {got:?} misses the value; {}",
                    test_utils::fuzz::replay()
                );
                let size = got.lo().abs().max(got.hi().abs());
                assert!(
                    got.hi() - got.lo() <= 8.0 * f64::EPSILON * size + 1e-27,
                    "{surface:?} at {p:?}: {got:?} is wide; {}",
                    test_utils::fuzz::replay()
                );
            }
        }
    }

    /// **A form on a turned frame holds its exact value at a point, whatever
    /// its trigonometry's enclosure holds**: a cylinder, a cone and a torus
    /// on drawn frames no axis of which is the world's, at points within
    /// `2⁻³⁰` of each. The frame is [`compensated::rotation`]'s middle, held to
    /// the stored axis and reference direction here and to the polar factor
    /// by its own row; the point's coordinates in it and the canonical form
    /// are taken in exact dyadics, a cone's at both ends of its sine and of
    /// its cosine.
    ///
    /// Red against the frame read by its rows (transposed), and against
    /// [`ErrorBounded::within`] dropping its half-width (the cone's four
    /// corners then lie outside).
    ///
    /// [`compensated::rotation`]: super::compensated::rotation
    /// [`ErrorBounded::within`]: super::compensated::ErrorBounded::within
    #[test]
    fn a_form_on_a_turned_frame_holds_its_exact_value_at_a_point() {
        use super::Form;
        use crate::ssi::compensated::ErrorBounded;
        use core::cmp::Ordering;
        use geom_core::exact::Dyadic;
        use geom_core::test_support::exact as dy;
        let tol = geom_core::Tol::witness();
        let mut rng = test_utils::fuzz::start("form-on-a-turned-frame");
        for _ in 0..test_utils::fuzz::scaled(300) {
            let c = [0.0; 3].map(|_| rng.range(-2.0, 2.0));
            let turn = geom_core::Affine3::rotation_about_axis(
                Point3::new(0.0, 0.0, 0.0),
                Vec3::new(
                    rng.range(0.3, 1.0),
                    rng.range(-1.0, -0.3),
                    rng.range(0.3, 1.0),
                )
                .normalize(),
                rng.range(0.5, 1.5),
            );
            let (axis, u_ref) = (
                turn.linear * Vec3::new(0.0, 0.0, 1.0),
                turn.linear * Vec3::new(1.0, 0.0, 0.0),
            );
            let frame = geom::Frame::new(Point3::new(c[0], c[1], c[2]), axis, u_ref);
            let (big, small) = (rng.range(1.0, 2.0), rng.range(0.1, 0.9));
            let (t, h) = (rng.range(0.0, 6.2), rng.range(0.0, 6.2));
            let tube = small + rng.range(-1.0, 1.0) * 2.0_f64.powi(-30);
            let round = |rho: f64, z: f64| {
                let p = turn.linear * Vec3::new(rho * t.cos(), rho * t.sin(), z);
                [c[0] + p.x, c[1] + p.y, c[2] + p.z]
            };
            let half = rng.range(0.2, 1.3);
            let kinds = [
                (
                    Surface::Cylinder {
                        frame,
                        radius: geom::Radius::fixture(small, tol),
                    },
                    round(tube, h),
                ),
                (
                    Surface::Cone {
                        frame,
                        half_angle: geom::HalfAngle::fixture(half),
                    },
                    round(tube, small / half.tan()),
                ),
                (
                    Surface::Torus {
                        frame,
                        ring: geom::RingTorus::fixture(big, small, tol),
                    },
                    round(big + tube * h.cos(), tube * h.sin()),
                ),
            ];
            for (surface, p) in kinds {
                let form = ImplicitForm::of(&surface).expect("a partner");
                let columns = form.fine.expect("a stored frame is read finely");
                for (column, want) in [(&columns[0], u_ref), (&columns[2], axis)] {
                    for (e, w) in column.iter().zip(want.to_array()) {
                        let e = e.enclosure().expect("a trusted bound");
                        assert!((e.lo() - w).abs() < 1e-14, "FIXTURE: {surface:?}");
                    }
                }
                let sum = |t: [Dyadic; 3]| t[0].plus(&t[1]).plus(&t[2]);
                let [x, y, z] = columns.each_ref().map(|e| {
                    let along: [Dyadic; 3] =
                        core::array::from_fn(|k| dy(p[k]).minus(&dy(c[k])).times(&e[k].middle()));
                    let at = sum(along);
                    at.times(&at)
                });
                let sqr = |x: f64| dy(x).times(&dy(x));
                let radial = x.plus(&y);
                let wants = match form.form {
                    Form::Cone { sin, cos } => [sin.lo(), sin.hi()]
                        .into_iter()
                        .flat_map(|s| [(s, cos.lo()), (s, cos.hi())])
                        .map(|(s, c)| sqr(c).times(&radial).minus(&sqr(s).times(&z)))
                        .collect(),
                    Form::Torus { .. } => {
                        let s = radial.plus(&z).plus(&sqr(big)).minus(&sqr(small));
                        vec![s.times(&s).minus(&sqr(big).times(&radial).scaled(2))]
                    }
                    _ => vec![radial.minus(&sqr(small))],
                };
                let got = form
                    .value_at(&p.map(ErrorBounded::exact))
                    .expect("a trusted bound");
                // The frame's middle stands within its bound of the frame,
                // which moves the form by less than this.
                let slack = dy(1e-28);
                for want in wants {
                    assert!(
                        want.minus(&dy(got.lo())).plus(&slack).sign() != Ordering::Less
                            && dy(got.hi()).minus(&want).plus(&slack).sign() != Ordering::Less,
                        "{surface:?} at {p:?}: {got:?} misses the value; {}",
                        test_utils::fuzz::replay()
                    );
                }
            }
        }
    }

    /// **The torus's metres are read only on a ring torus, and bound the
    /// distance both ways.** A spindle sheet is no partner kind and
    /// refuses at the door; a torus holds a ring (`geom::RingTorus`). On the
    /// ring torus `(1, 0.9)`, a point `1e-6` off its tube on the inner
    /// equator, read over the box that also holds the outer equator's
    /// point: the ceiling at the inner point's `|f|` bounds its distance
    /// from above, at the box's least radial reach, and the floor at the
    /// point bounds it from below. The divisor's upper bound over the box
    /// is the outer equator's, five times the inner's. Red against the
    /// ceiling read through the floor's
    /// divisor (it then reads a fifth of the distance).
    #[test]
    fn a_torus_reads_metres_only_as_a_ring() {
        let sheet = Surface::Spindle {
            frame: geom::Frame::new(
                Point3::new(0.0, 0.0, 0.0),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
            sheet: geom::SpindleSheet::fixture(0.2, 0.3, geom_core::Tol::witness()),
        };
        assert!(ImplicitForm::of(&sheet).is_err(), "a spindle sheet refuses");
        let ring = ImplicitForm::of(&torus(1.0, 0.9)).expect("a ring torus");
        let off = 1e-6;
        let inner = ring.framed_point(Point3::new(0.1 - off, 0.0, 0.0));
        let outer = ring.framed_point(Point3::new(1.9, 0.0, 0.0));
        let hull = |a: geom_core::Interval, b: geom_core::Interval| {
            geom_core::Interval::from_bounds(a.lo().min(b.lo()), a.hi().max(b.hi()))
        };
        let q = Vec3::new(
            hull(inner.x, outer.x),
            hull(inner.y, outer.y),
            hull(inner.z, outer.z),
        );
        let f = ring.value(inner);
        let ceiling = ring.ceiling_metres(f.lo().abs().max(f.hi().abs()), q);
        let floor = ring.floor_metres(f, inner);
        assert!(
            off * (1.0 - 1e-6) <= ceiling && ceiling <= 2.0 * off,
            "the ceiling {ceiling:e} against the distance {off:e}"
        );
        assert!(
            floor.hi() <= off * (1.0 + 1e-6) && floor.lo() > 0.0,
            "the floor {floor:?} against the distance {off:e}"
        );
    }

    /// **A box is off the apex only where all of it is.** Boxes about a
    /// cone's apex and beside it, in the band's units: one that holds the
    /// apex and reaches past the band in a corner escalates, as does one
    /// reaching past it from within the band's zero; one within the zero
    /// all round is at the apex; and one wholly past the band is off it. A
    /// cylinder's box is off every apex wherever it is. Red with the box
    /// read by its farthest point, which reads the first two past the band.
    #[test]
    fn a_box_reaching_past_the_band_from_the_apex_is_not_off_it() {
        use geom_core::k_stats::Magnitude;
        let band = geom_core::Band::linear(geom_core::Tol::witness()).expect("a band");
        let (zero, escalate) = (band.zero(), band.escalate());
        let frame = geom::Frame::new(
            Point3::new(0.0, 0.0, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
            Vec3::new(1.0, 0.0, 0.0),
        );
        let cone = ImplicitForm::of(&Surface::Cone {
            frame,
            half_angle: geom::HalfAngle::fixture(0.15),
        })
        .expect("a cone");
        let rod = ImplicitForm::of(&Surface::Cylinder {
            frame,
            radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
        })
        .expect("a cylinder");
        let span = Interval::from_bounds;
        let square = |x: Interval| {
            let near = span(-0.1 * zero, 0.1 * zero);
            Vec3::new(x, near, near)
        };
        let holding = square(span(-0.1 * zero, 3.0 * escalate));
        let beside = square(span(0.5 * zero, 3.0 * escalate));
        for (what, q) in [("holding the apex", holding), ("from beside it", beside)] {
            let got = cone.off_apex(q, band);
            assert!(got.is_err(), "a box {what} past the band reads {got:?}");
        }
        let within = square(span(-0.5 * zero, 0.5 * zero));
        assert!(matches!(cone.off_apex(within, band), Ok(Magnitude::Zero)));
        let clear = square(span(1.5 * escalate, 3.0 * escalate));
        assert!(matches!(
            cone.off_apex(clear, band),
            Ok(Magnitude::Positive)
        ));
        assert!(matches!(
            rod.off_apex(holding, band),
            Ok(Magnitude::Positive)
        ));
    }

    /// **The cone's form over a box holds its points, on both nappes and
    /// at the apex, and its metres bound the distance both ways.** Seeded
    /// frame boxes about cones of three half-angles, from a box `1e-9`
    /// wide to one 10 m wide, at a distance from the apex drawn over the
    /// same scales, many holding the apex itself. At points of each box:
    /// the value, gradient and Hessian enclosures hold the closed forms;
    /// the distance to the double cone, `|ρ cos α − |z| sin α|` in closed
    /// form, is at least the floor's magnitude and at most the ceiling at
    /// the point's `|f|`, itself at most `√|f|`. The ceiling at the box's
    /// own middle, read over the middle alone, is within twice the
    /// distance there, so it does not stay large where the quotient's
    /// divisor vanishes. Red against the axial term's sign flipped in any
    /// of the three, against the form read as the opening nappe's, and
    /// against a ceiling without its `√|f|`, which refuses over a box that
    /// holds the apex.
    #[test]
    fn a_cones_form_and_metres_hold_over_a_box_at_every_scale() {
        use geom_core::Interval;
        let mut state: u64 = 0x9e37_79b9_7f4a_7c15;
        let mut next = move || {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            (state >> 11) as f64 / (1u64 << 53) as f64 * 2.0 - 1.0
        };
        let mut at_apex = 0;
        for half in [0.1f64, 0.7, 1.4] {
            let cone = Surface::Cone {
                frame: geom::Frame::new(
                    Point3::new(0.0, 0.0, 0.0),
                    Vec3::new(0.0, 0.0, 1.0),
                    Vec3::new(1.0, 0.0, 0.0),
                ),
                half_angle: geom::HalfAngle::fixture(half),
            };
            let form = ImplicitForm::of(&cone).expect("a cone is a partner");
            let (sin, cos) = half.sin_cos();
            for case in 0..600 {
                let scale = 10f64.powf(5.0 * next() - 4.0);
                let far = 10f64.powf(5.0 * next() - 4.0);
                let mid = [next() * far, next() * far, next() * far];
                let w = [next(), next(), next()].map(|n| n.abs() * scale);
                let side = |i: usize| Interval::from_bounds(mid[i] - w[i], mid[i] + w[i]);
                let q = Vec3::new(side(0), side(1), side(2));
                if (0..3).all(|i| mid[i].abs() <= w[i]) {
                    at_apex += 1;
                }
                let (f, g, h) = (form.value(q), form.frame_gradient(q), form.frame_hessian(q));
                // Rounding of the closed forms below, on the box's reach.
                let reach = far + scale;
                let holds = |i: Interval, x: f64, unit: f64| {
                    i.lo() - 1e-14 * unit <= x && x <= i.hi() + 1e-14 * unit
                };
                for _ in 0..8 {
                    let p: [f64; 3] = core::array::from_fn(|i| mid[i] + next() * w[i]);
                    let [x, y, z] = p;
                    let rho2 = x * x + y * y;
                    let at = cos * cos * rho2 - sin * sin * z * z;
                    let slope = [
                        2.0 * cos * cos * x,
                        2.0 * cos * cos * y,
                        -2.0 * sin * sin * z,
                    ];
                    let what = format!("case {case}, half-angle {half}, {p:?} in {q:?}");
                    assert!(holds(f, at, reach * reach), "{what}: {at:e} outside {f:?}");
                    for (g, s) in [g.x, g.y, g.z].into_iter().zip(slope) {
                        assert!(holds(g, s, reach), "{what}: {s:e} outside {g:?}");
                    }
                    for (i, row) in h.iter().enumerate() {
                        for (j, &e) in row.iter().enumerate() {
                            let want = match (i == j, i) {
                                (false, _) => 0.0,
                                (true, 2) => -2.0 * sin * sin,
                                (true, _) => 2.0 * cos * cos,
                            };
                            assert!(holds(e, want, 1.0), "{what}: {want} outside {e:?}");
                        }
                    }
                    let d = (rho2.sqrt() * cos - z.abs() * sin).abs();
                    let slack = 1e-14 * reach;
                    let floor = form.floor_metres(f, q);
                    let least = if floor.lo() > 0.0 {
                        floor.lo()
                    } else if floor.hi() < 0.0 {
                        -floor.hi()
                    } else {
                        0.0
                    };
                    assert!(least <= d + slack, "{what}: floor {floor:?} past {d:e}");
                    let ceiling = form.ceiling_metres(at.abs() + 1e-14 * reach * reach, q);
                    assert!(
                        d <= ceiling + slack,
                        "{what}: ceiling {ceiling:e} below {d:e}"
                    );
                    let root = (at.abs() + 1e-14 * reach * reach).sqrt();
                    assert!(
                        ceiling <= root * (1.0 + 1e-9),
                        "{what}: ceiling {ceiling:e} past the root {root:e}"
                    );
                }
                let point = form.framed_point(Point3::new(mid[0], mid[1], mid[2]));
                let value = form.value(point);
                let d = (mid[0].hypot(mid[1]) * cos - mid[2].abs() * sin).abs();
                let ceiling = form.ceiling_metres(value.lo().abs().max(value.hi().abs()), point);
                assert!(
                    ceiling <= 2.0 * d + 1e-7 * far,
                    "case {case}, half-angle {half}: the ceiling {ceiling:e} at {mid:?}, {d:e} off"
                );
            }
        }
        assert!(at_apex > 50, "only {at_apex} boxes hold the apex");
    }

    /// **The torus's form over a box holds the quartic at the box's
    /// points, and certifies wherever the expanded quartic alone does.**
    /// Seeded frame boxes on four tori, from a box `1e-12` wide to one
    /// `1e150` wide, many straddling the axis (the radial enclosure's
    /// lower end exactly zero): each box's value meets both spellings'
    /// own point enclosures at its 27 corner, edge and centre points, so
    /// no slack enters. Red against either factor read without its `z²`,
    /// and against a meet that refuses or keeps a `Trv` root at the axis.
    #[test]
    fn a_torus_form_over_a_box_holds_its_points_at_every_scale() {
        use geom_core::Interval;
        use geom_core::interval::certification::Certification;
        let mut state: u64 = 0x2545_f491_4f6c_dd1d;
        let mut next = move || {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            (state >> 11) as f64 / (1u64 << 53) as f64 * 2.0 - 1.0
        };
        let expanded = |major: f64, minor: f64, q: Vec3<Interval>| {
            let (major, minor) = (Interval::point(major), Interval::point(minor));
            let radial = q.x.sqr() + q.y.sqr();
            let s = radial + q.z.sqr() + major.sqr() - minor.sqr();
            s.sqr() - Interval::point(4.0) * major.sqr() * radial
        };
        let overlaps = |a: Interval, b: Interval| a.lo() <= b.hi() && b.lo() <= a.hi();
        let mut axial = 0;
        let mut ran = 0usize;
        for (big, small) in [(5.0, 0.06), (1.0, 0.9), (1e-6, 1e-8), (1e3, 1.0)] {
            // Only a ring the run's band reads is a torus (`geom::RingTorus`):
            // the micro torus's tube is in the band at a coarse ε.
            let run = geom_core::Band::linear(geom_core::Tol::witness()).unwrap();
            if geom::RingTorus::new(big, small, run).is_err() {
                continue;
            }
            ran += 1;
            let form = ImplicitForm::of(&torus(big, small)).expect("a ring torus");
            for scale in [1e-12, 1e-3, 1.0, 1e3, 1e150] {
                for _ in 0..100 {
                    let side = |c: f64, w: f64| {
                        let w = w.abs() * scale;
                        Interval::from_bounds(c - w, c + w)
                    };
                    let reach = big + small;
                    let q = Vec3::new(
                        side(next() * reach * 1.5, next()),
                        side(next() * reach * 1.5, next()),
                        side(next() * small * 2.0, next()),
                    );
                    let f = form.value(q);
                    let e = expanded(big, small, q);
                    assert_eq!(f.is_certified(), e.is_certified(), "{q:?}: {f:?} vs {e:?}");
                    if !f.is_certified() {
                        continue;
                    }
                    if q.x.lo() <= 0.0 && 0.0 <= q.x.hi() && q.y.lo() <= 0.0 && 0.0 <= q.y.hi() {
                        axial += 1;
                    }
                    let ends = |i: Interval| [i.lo(), i.hi(), 0.5 * i.lo() + 0.5 * i.hi()];
                    for x in ends(q.x) {
                        for y in ends(q.y) {
                            for z in ends(q.z) {
                                let p = Vec3::new(
                                    Interval::point(x),
                                    Interval::point(y),
                                    Interval::point(z),
                                );
                                for at in [expanded(big, small, p), form.value(p)] {
                                    assert!(
                                        at.is_certified() && overlaps(f, at),
                                        "({x:e}, {y:e}, {z:e}) reads {at:?} outside {f:?}"
                                    );
                                }
                            }
                        }
                    }
                }
            }
        }
        assert!(
            ran >= 3,
            "only {ran} of the four tori are rings at this ε: only the micro torus may skip"
        );
        assert!(
            axial > 100,
            "only {axial} certified boxes straddle the axis"
        );
    }

    /// **A thin torus's form clears a box at the box's own distance.**
    /// Lily wall 8's stem, `R = 5`, `r = 0.06` (`R/r ≈ 83`): a cube of
    /// side `w` centred `d = 1 cm` outside the tube on the outer equator
    /// and one `d` inside it on the inner equator. Each excludes zero
    /// once `w` is a fifth of `d`, where the expanded quartic's spread of
    /// about `16R³w` swallows `8R²r·d` until `w ≲ d/170`. Each box's
    /// enclosure holds the quartic at a 9³ grid of its points. Red under
    /// the expanded quartic alone.
    #[test]
    fn a_thin_torus_form_clears_a_box_at_its_own_distance() {
        let (big, small) = (5.0, 0.06);
        let form = ImplicitForm::of(&torus(big, small)).expect("a ring torus");
        let quartic = |p: Point3<f64>| {
            let radial = p.x * p.x + p.y * p.y;
            let s = radial + p.z * p.z + big * big - small * small;
            s * s - 4.0 * big * big * radial
        };
        let (d, w) = (0.01, 0.01 / 5.0);
        for (centre, sign) in [
            (Point3::new(big + small + d, 0.0, 0.0), 1.0),
            (Point3::new(big - small + d, 0.0, 0.0), -1.0),
        ] {
            let side = |c: f64| geom_core::Interval::from_bounds(c - w / 2.0, c + w / 2.0);
            let b = super::Box3 {
                x: side(centre.x),
                y: side(centre.y),
                z: side(centre.z),
            };
            let f = form.value(form.framed(b));
            assert!(
                f.is_certified() && f.lo() * sign > 0.0 && f.hi() * sign > 0.0,
                "the box {d:e} off the tube at {centre:?} does not exclude zero: {f:?}"
            );
            for i in 0..9 {
                for j in 0..9 {
                    for k in 0..9 {
                        let at = |c: f64, n: usize| c - w / 2.0 + w * n as f64 / 8.0;
                        let p = Point3::new(at(centre.x, i), at(centre.y, j), at(centre.z, k));
                        let truth = quartic(p);
                        let slack = 1e-13 * 4.0 * big.powi(4);
                        assert!(
                            f.lo() - slack <= truth && truth <= f.hi() + slack,
                            "{truth:e} at {p:?} lies outside {f:?}"
                        );
                    }
                }
            }
        }
    }

    /// **A partner form reads a stored frame on its polar factor**
    /// (decision 1, PR 7131): the carrier the `Interval` lift reads, so
    /// one certification never reads two shapes of one partner. 4,096
    /// tilted frames placed out to 10 km, each with a point a near-graze
    /// `≤ 1e-12` off its stored plane 10 to 20 km out along the seam: each
    /// of the point's framed coordinates holds its double-double truth
    /// on the polar factor ([`super::polar_truth`]). Red under the stored
    /// entries lifted as points and squared at the scalar (the old
    /// `ImplicitForm::of`; first at draw 456), and under them read raw,
    /// unsquared (draw 36).
    #[test]
    fn a_partner_form_reads_a_stored_frame_on_its_polar_factor() {
        use super::polar_truth::{coordinate, holds, poses};
        for (n, (frame, p)) in poses(4096, 1e4).into_iter().enumerate() {
            for surface in [
                Surface::Plane { frame },
                Surface::Cylinder {
                    frame,
                    radius: geom::Radius::fixture(1e4, geom_core::Tol::witness()),
                },
            ] {
                let form = ImplicitForm::of(&surface).expect("a partner");
                let q = form.framed_point(p);
                for (j, x) in [q.x, q.y, q.z].into_iter().enumerate() {
                    assert!(
                        holds(x, coordinate(&frame, p, j)),
                        "draw {n}, column {j}: {x:?} misses the polar truth"
                    );
                }
            }
        }
    }
}
