//! **An elliptic cylinder's wall read in closed form**: how far a line or
//! a conic runs from it, and what a plane cuts from it.
//!
//! With `x` and `y` a point's components along the section's axes, the
//! wall is the zero set of `Q = x²/a² + y²/b² − 1`. A line's `Q` is a
//! quadratic of its parameter and a conic's a trigonometric polynomial of
//! degree two, so each one's range over a span is closed-form, and with it
//! a range of its signed distance (`distance_range`).
//!
//! `√(1 + Q)` is the factor by which a point's offset from the axis
//! overshoots the wall along its own ray. A point at the factor `s` is at
//! most `(s − 1)·max(a, b)` from the wall, the ray's own step, and at
//! least `(s − 1)·min(a, b)`, since the factor turns no faster than
//! `1/min(a, b)` per metre.
//!
//! Those two agree only near round. On a flat section the ray leaves the
//! wall almost along it, and `(s − 1)·max(a, b)` overshoots a miss across
//! the flat side by up to the ratio of the semi-axes. So each range is cut
//! to the carrier's distance from one curve of the wall, a ruling or a
//! section wound with it, taken on the image ([`RoundWall`]) and mapped
//! back: the miss a chart image is certified by, and the miss itself to
//! first order. That curve is on the wall, so both bounds hold.
//!
//! A plane cuts the wall in an ellipse, a circle where the two semi-axes
//! of that ellipse read equal, or its rulings ([`plane_elliptic_section`]).
//! No reading here divides by the difference of a section's semi-axes.
//!
//! [`RoundWall`] is the other way to read the wall: the circular cylinder
//! it is the stretch of.

use geom::{Curve3, Frame, SectionAxes, Surface};
use geom_core::k_stats::decide_reported;
use geom_core::{Band, Decide, Indeterminate, Margin, MarginDiag, Point3, Real, Sign, Size, Vec3};

use crate::extent::Reach;
use crate::intersect::{
    DecidingRow, PlaneCylinder, SectionError, SectionPlane, SectionPoseRead, closed_form_shown,
    ruled_gap, ruled_parallel, section_size,
};

/// **A wall's data at one scalar**: the axis point, the section's two unit
/// directions, and its semi-axes along them.
pub(crate) struct Wall<S: Real> {
    origin: Point3<S>,
    axes: [Vec3<S>; 2],
    semi_axes: [S; 2],
}

/// An elliptic cylinder's frame and section, `None` off the kind: the one
/// place this crate's readers of the wall take it apart.
pub(crate) fn elliptic_section<T: Real>(
    surface: &Surface<T>,
) -> Option<(Frame<T>, SectionAxes<T>)> {
    match *surface {
        Surface::EllipticCylinder { frame, section } => Some((frame, section)),
        _ => None,
    }
}

impl<S: Real> Wall<S> {
    /// [`Self::of`] a cylinder of either kind, `None` off one.
    pub(crate) fn of_surface<T: Real>(
        surface: &Surface<T>,
        cross: impl Fn(T) -> S,
    ) -> Option<Self> {
        match surface {
            Surface::Cylinder { frame, radius } => Some(Self::of(frame, [radius.get(); 2], cross)),
            Surface::EllipticCylinder { frame, section } => {
                Some(Self::of(frame, [section.semi_u(), section.semi_v()], cross))
            }
            _ => None,
        }
    }

    /// The wall of `frame` and the semi-axes `semi_axes`, every scalar
    /// through `cross`.
    pub(crate) fn of<T: Real>(frame: &Frame<T>, semi_axes: [T; 2], cross: impl Fn(T) -> S) -> Self {
        let o = frame.origin();
        Self {
            origin: Point3::new(cross(o.x), cross(o.y), cross(o.z)),
            axes: [frame.u_ref(), frame.v_ref()]
                .map(|v| Vec3::new(cross(v.x), cross(v.y), cross(v.z))),
            semi_axes: semi_axes.map(&cross),
        }
    }

    /// The ruling whose outward normal is `n`, square to the axis: how it
    /// stands off the axis, and the section's radius of curvature there.
    pub(crate) fn ruling_facing(&self, n: Vec3<S>) -> (Vec3<S>, S) {
        let ([u, v], [a, b]) = (self.axes, self.semi_axes);
        let (p, r) = (a * u.dot(n), b * v.dot(n));
        let support = (p.powi(2) + r.powi(2)).sqrt();
        let off = (u * (a * p) + v * (b * r)) / support;
        (off, (a * b).powi(2) / support.powi(3))
    }

    /// The range of `Q` on the line `origin + dir·t` over `(t0, t1)`,
    /// `(lo, hi)` holding every value: read from the span's middle `m`,
    /// `Q(m) + 2Bs + As²` with `A ≥ 0`, so at most its greater end's and
    /// at least `Q(m) − 2|B|h`.
    fn line_form(&self, (origin, dir): (Point3<S>, Vec3<S>), (t0, t1): (S, S)) -> (S, S) {
        let two = S::from_f64(2.0);
        let mid = geom::mid_param(t0, t1);
        let half = (t1 - t0).abs() / two;
        let q = origin + dir * mid - self.origin;
        let [x, y] = [0, 1].map(|i| q.dot(self.axes[i]) / self.semi_axes[i]);
        let [dx, dy] = [0, 1].map(|i| dir.dot(self.axes[i]) / self.semi_axes[i]);
        let at_mid = x.powi(2) + y.powi(2) - S::one();
        let slope = two * (x * dx + y * dy).abs() * half;
        let bend = (dx.powi(2) + dy.powi(2)) * half.powi(2);
        (at_mid - slope, at_mid + slope + bend)
    }

    /// The range of signed distances from the wall, positive outside, that
    /// a range of `Q` holds (module docs).
    fn distances(&self, (lo, hi): (S, S)) -> (S, S) {
        // `s − 1 = Q/(1 + √(1 + Q))`, which cancels nothing beside the wall.
        let over = |q: S| q / (S::one() + (S::one() + q).max(S::zero()).sqrt());
        let [a, b] = self.semi_axes;
        let (near, far) = (a.min(b), a.max(b));
        let (lo, hi) = (over(lo), over(hi));
        ((lo * far).min(lo * near), (hi * far).max(hi * near))
    }

    /// **A range holding the signed distance of every point of a line over
    /// a span from the wall**.
    pub(crate) fn line_range(&self, line: (Point3<S>, Vec3<S>), span: (S, S)) -> (S, S) {
        let range = self.distances(self.line_form(line, span));
        cut_to(range, self.line_miss(line, span))
    }

    /// At least the distance of every point of a line over a span from the
    /// ruling nearest its middle: the middle's own, and what the line drifts
    /// off the rulings' direction either way.
    fn line_miss(&self, (origin, dir): (Point3<S>, Vec3<S>), (t0, t1): (S, S)) -> S {
        let half = (t1 - t0).abs() / S::from_f64(2.0);
        let q = origin + dir * geom::mid_param(t0, t1) - self.origin;
        let [a, b] = self.semi_axes;
        let radius = a.max(b);
        let image = Image {
            along: (radius / a, radius / b),
            radius,
        };
        let w = (
            q.dot(self.axes[0]) * image.along.0,
            q.dot(self.axes[1]) * image.along.1,
        );
        let drift = (dir.dot(self.axes[0]).powi(2) + dir.dot(self.axes[1]).powi(2)).sqrt();
        image.ruling_miss(w) + drift * half
    }
}

/// A range of signed distances, none of them longer than `miss`.
fn cut_to<S: Real>((lo, hi): (S, S), miss: S) -> (S, S) {
    (lo.max(-miss), hi.min(miss))
}

/// The section's image: the factors it grows by along its two axes, and the
/// radius of the circle it grows to.
struct Image<S> {
    along: (S, S),
    radius: S,
}

impl<S: Real> Image<S> {
    /// [`RoundWall::toward_foot`], in the image's two coordinates.
    fn toward_foot(&self, (x, y): (S, S)) -> (S, S) {
        let (p, q) = (self.along.0.powi(2), self.along.1.powi(2));
        let form = x.powi(2) + y.powi(2) - self.radius.powi(2);
        let slope = x.powi(2) * p + y.powi(2) * q;
        let step = form / (slope + slope);
        (x - x * (p * step), y - y * (q * step))
    }

    /// [`RoundWall::ruling_miss`], in the image's two coordinates.
    fn ruling_miss(&self, (x, y): (S, S)) -> S {
        let foot = self.toward_foot((x, y));
        let foot = geom_core::Vec2::new(foot.0, foot.1).normalize() * self.radius;
        geom_core::Vec2::new((x - foot.x) / self.along.0, (y - foot.y) / self.along.1).norm()
    }
}

/// **A range holding the signed distance of every point of `carrier` over
/// `span` from the wall**: a line's, and a conic's over its whole turn,
/// which holds the span's. `None` for a carrier with no closed form here
/// (a spline, a spiric).
pub(crate) fn distance_range<T: Real>(
    carrier: &Curve3<T>,
    span: (T, T),
    frame: &Frame<T>,
    section: SectionAxes<T>,
) -> Option<(T, T)> {
    let wall = Wall::of(frame, [section.semi_u(), section.semi_v()], |x| x);
    if let Some(line) = carrier.as_line() {
        return Some(wall.line_range((line.origin, line.dir.get()), span));
    }
    let position = carrier.conic()?.position();
    let [x, y] = [0, 1].map(|i| {
        position
            .height(wall.origin, wall.axes[i])
            .divided(wall.semi_axes[i])
            .square()
    });
    let range = wall.distances(x.sum(&y).shifted(-T::one()).range_over_turn());
    let round = RoundWall::elliptic(*frame, section);
    Some(cut_to(
        range,
        crate::pcurve_cache::conic_miss(carrier, &round)?,
    ))
}

/// **What a plane cuts from an elliptic cylinder**.
#[derive(Clone, Debug)]
pub enum PlaneEllipticSection<T: Real> {
    /// The axis leaves the plane: the section ellipse, held at its centre
    /// and wound about the plane's normal, its first semi-axis along the
    /// principal direction nearest the wall's own `u_ref` through the
    /// cut.
    Ellipse(Curve3<T>),
    /// The same, its semi-axes reading equal: the circle of their mean
    /// radius, within half their difference of the section.
    Circle(Curve3<T>),
    /// The axis lies in the plane, inside the wall: two rulings, along
    /// the wall's axis.
    ParallelLines {
        /// The ruling on the `axis × normal` side.
        l1: Curve3<T>,
        /// The other.
        l2: Curve3<T>,
    },
    /// The axis lies in the plane, level with the wall: the ruling the
    /// plane touches along. Classification data, not an edge.
    TangentLine(Curve3<T>),
    /// The axis lies in the plane, clear of the wall.
    Empty,
}

/// **The plane × elliptic cylinder section**, on the rows of the plane ×
/// circular cylinder's ([`crate::plane_cylinder_section`]):
///
/// 1. `SectionPoseRead::PlaneCylinderParallel`: whether the axis lies in
///    the plane, read over `reach`.
/// 2. In it, `SectionPoseRead::PlaneCylinderGap`: the plane's distance from
///    the axis against the wall's support in the plane's normal direction,
///    `h = √(a²(û·n)² + b²(v̂·n)²)`, the distance of the parallel plane
///    that touches the wall.
/// 3. Off it, `SectionPoseRead::PlaneEllipticRound`: the difference of the
///    section's semi-axes, a choice of form: Zero
///    takes the circle, and in band and definite the ellipse, which is
///    exact however nearly round.
///
/// **The section's semi-axes.** The cut is `c + A·cos u + B·sin u`, `u` the
/// wall's chart angle, with `A` and `B` the wall's own semi-axes carried
/// along its rulings into the plane: conjugate, and turned by
/// `θ = ½·atan2(2A·B, |A|² − |B|²)` onto the principal pair
/// `A·cos θ + B·sin θ` and `B·cos θ − A·sin θ`. Where the section is nearly
/// round `θ` means little, and any `θ` gives the same curve to the pair's
/// own rounding, since turning a conjugate pair only moves the parameter;
/// at an enclosure scalar its width there widens the ellipse's, whose
/// certificate then refuses.
///
/// # Errors
///
/// [`SectionError`]: a surface of another kind, or a row in band but the
/// third.
pub fn plane_elliptic_section<T: Decide>(
    plane: &impl SectionPlane<T>,
    wall: &Surface<T>,
    reach: &Reach<T>,
    band: Band,
) -> Result<PlaneEllipticSection<T>, SectionError> {
    plane_elliptic_classified(plane, wall, reach, band).map(|(section, _)| section)
}

/// [`plane_elliptic_section`], with the row that decided it tangent and
/// the margin it read Zero on, where the plane touches the wall.
pub(crate) fn plane_elliptic_classified<T: Decide>(
    plane: &impl SectionPlane<T>,
    wall: &Surface<T>,
    reach: &Reach<T>,
    band: Band,
) -> Result<(PlaneEllipticSection<T>, Option<DecidingRow>), SectionError> {
    let wrong = || SectionError::WrongLane {
        expected: "plane×elliptic cylinder",
    };
    let site = plane.site().ok_or_else(wrong)?;
    let (frame, section) = elliptic_section(wall).ok_or_else(wrong)?;
    let (q, n) = (site.origin(), site.normal());
    let (e_u, e_v, axis) = (frame.u_ref(), frame.v_ref(), frame.axis_unit());
    let (a, b) = (section.semi_u(), section.semi_v());
    let (p, r) = (a * e_u.dot(n), b * e_v.dot(n));
    let support = (p.powi(2) + r.powi(2)).sqrt();
    let level = |r: Size<T>| PlaneCylinder {
        q,
        n,
        o: frame.origin(),
        a: axis,
        r,
    };
    // The tilt row reads no size.
    let pivot = reach.ruled_pivot_lever(&level(section.radii().0.size()));
    let parallel = ruled_parallel(&pivot, band).map_err(SectionError::undecided_on)?;
    if parallel.sign == Sign::Zero {
        let level = level(section_size(support, "elliptic wall's support")?);
        let gap = ruled_gap(&level, &pivot, band).map_err(SectionError::undecided_on)?;
        let foot = pivot.o;
        // The wall point at the chart angle whose cosine and sine are
        // `(c, s)`, in the pivot's cross-section.
        let at = |c: T, s: T| foot + e_u * (a * c) + e_v * (b * s);
        let ruling = |p: Point3<T>, margin: MarginDiag| {
            geom_core::scalar_map::resting_on(&Curve3::line(p, axis), margin)
        };
        // The plane cuts the section where `cos u·p + sin u·r = −g`: at
        // `±acos(−g/h)` either side of the direction `(p, r)/h`.
        let (cos0, sin0) = (p / support, r / support);
        let level = T::zero() - pivot.gap_signed / support;
        return Ok(match gap {
            (Sign::Positive, _) => {
                let off = ((T::one() - level) * (T::one() + level))
                    .max(T::zero())
                    .sqrt();
                let side = |s: T| at(cos0 * level - sin0 * s, sin0 * level + cos0 * s);
                let lines = PlaneEllipticSection::ParallelLines {
                    l1: ruling(side(-off), parallel.margin),
                    l2: ruling(side(off), parallel.margin),
                };
                (lines, None)
            }
            (Sign::Zero, margin) => {
                // copysign-mint: asked — the side of the wall a touching plane is on
                let toward = level.unit_sign();
                let line = ruling(
                    at(cos0 * toward, sin0 * toward),
                    parallel.margin.jointly(margin),
                );
                (
                    PlaneEllipticSection::TangentLine(line),
                    Some((SectionPoseRead::PlaneCylinderGap.erased(), margin)),
                )
            }
            (Sign::Negative, _) => (PlaneEllipticSection::Empty, None),
        });
    }
    let c = axis.get().dot(n);
    let o = pivot.o;
    let centre = o - axis.get() * (pivot.gap_signed / c);
    let (semi_a, semi_b) = (
        e_u * a - axis.get() * (p / c),
        e_v * b - axis.get() * (r / c),
    );
    let two = T::from_f64(2.0);
    let (aa, bb) = (semi_a.norm_squared(), semi_b.norm_squared());
    // `|θ| ≤ π/4`: the principal pair nearest the wall's own.
    let apart = aa - bb;
    // copysign-mint: asked — the lesser of the two turns to the principal pair
    // atan2: turn — twice the first principal direction's angle from `semi_a`
    let theta = (two * semi_a.dot(semi_b) * apart.unit_sign()).atan2(apart.abs()) / two;
    let (sin, cos) = theta.sin_cos();
    let first = semi_a * cos + semi_b * sin;
    let second = semi_b * cos - semi_a * sin;
    let (x, y) = (first.norm(), second.norm());
    let round = closed_form_shown(SectionPoseRead::PlaneEllipticRound, Margin::of(x - y), band)
        .map_err(SectionError::undecided)?;
    let seat = section_frame(centre, n, first);
    let section = match round {
        Some(margin) => PlaneEllipticSection::Circle(geom_core::scalar_map::resting_on(
            &Curve3::Circle(geom::Circle::new(
                seat,
                section_size((x + y) / two, "nearly round section's radius")?,
            )),
            margin,
        )),
        None => PlaneEllipticSection::Ellipse(Curve3::Ellipse(geom::Ellipse::new(
            seat,
            section_size(x, "elliptic section's first semi-axis")?,
            section_size(y, "elliptic section's second semi-axis")?,
        ))),
    };
    Ok((section, None))
}

/// The frame about `n` at `centre` with its reference along `along`.
fn section_frame<T: Real>(centre: Point3<T>, n: Vec3<T>, along: Vec3<T>) -> Frame<T> {
    Frame::of_motion(&geom_core::RigidMotion::squared_about_stated(
        centre,
        geom_core::UnitVec3::along(n),
        along.normalize(),
    ))
}

/// **The within-band reader's stages on an elliptic cylinder**
/// ([`crate::within_band`]): the carrier's whole distance range
/// ([`distance_range`]) read within the band, and the greatest of
/// `points`' distance floors read past it. `None` where neither answers,
/// and that floor's own reading where it does not decide: a distance
/// measured in the band's gap.
pub(crate) enum WallReading {
    /// Every point is within the band, at this margin.
    Within(MarginDiag),
    /// A point is past it.
    Off(MarginDiag),
}

/// See [`WallReading`].
pub(crate) fn wall_reading<T: Decide>(
    carrier: &Curve3<T>,
    span: (T, T),
    points: impl IntoIterator<Item = Point3<T>>,
    (frame, section): (&Frame<T>, SectionAxes<T>),
    band: Band,
) -> Result<Option<WallReading>, Indeterminate> {
    use crate::within_band::WithinBandRead;
    let within = distance_range(carrier, span, frame, section).and_then(|(lo, hi)| {
        let farthest = Margin::of(hi.abs().max(lo.abs()));
        closed_form_shown(WithinBandRead::EllipticRange, farthest, band)
            .ok()
            .flatten()
    });
    if let Some(margin) = within {
        return Ok(Some(WallReading::Within(margin)));
    }
    let off = points
        .into_iter()
        .map(|p| crate::implicit::elliptic_distance_floor(*frame, section, p))
        .fold(T::zero(), T::max);
    let read = decide_reported(WithinBandRead::Miss, Margin::of(off), band)
        .map_err(geom_core::decision::Escalation::erased)?;
    Ok((read.sign == Sign::Positive).then_some(WallReading::Off(read.margin)))
}

/// **A cylinder's wall as the circular cylinder it is the stretch of**,
/// and the map onto it: the identity on a circular one, and on an
/// elliptic one the stretch of its section's shorter axis to the longer,
/// so the circular wall's radius is the longer semi-axis.
///
/// An elliptic wall's image stands on the world's axes, in the
/// coordinates of the wall's own frame: stretched where it stands, the
/// rounding of the coordinate that grows would enter the other two.
///
/// The map keeps the chart: `(u, v)` names one point and its image. It
/// keeps incidence, which side of a curve a point is on, rulings and plane
/// sections, and neither distance nor angle. Its inverse shrinks, so **no
/// distance is longer on the wall than on its image**, and may be shorter by
/// the ratio of the semi-axes: a miss is mapped back before it is read
/// ([`RoundWall::own_radial`]), and a coincidence is read on the wall itself.
#[derive(Clone, Copy, Debug)]
pub struct RoundWall<T: Real> {
    /// The image's frame.
    pub(crate) frame: Frame<T>,
    pub(crate) radius: T,
    /// `None` on a circular cylinder, whose forms are read as they stand.
    pub(crate) stretch: Option<Stretch<T>>,
    /// The radius's witness, the image cylinder's own.
    size: geom::Radius<T>,
}

/// An elliptic wall's own frame, and the factors that its section grows by
/// along `u_ref` and `v_ref`.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Stretch<T: Real> {
    own: Frame<T>,
    along: (T, T),
}

impl<T: Real> RoundWall<T> {
    /// `None` off a cylinder of either kind.
    pub fn of(surface: &Surface<T>) -> Option<Self> {
        match *surface {
            Surface::Cylinder { frame, radius } => Some(Self {
                frame,
                radius: radius.get(),
                stretch: None,
                size: radius,
            }),
            Surface::EllipticCylinder { frame, section } => Some(Self::elliptic(frame, section)),
            _ => None,
        }
    }

    /// An elliptic cylinder's.
    fn elliptic(own: Frame<T>, section: SectionAxes<T>) -> Self {
        let size = section.greatest_radius();
        let radius = size.get();
        Self {
            frame: Frame::of_motion(&geom_core::RigidMotion::world()),
            radius,
            stretch: Some(Stretch {
                own,
                along: (radius / section.semi_u(), radius / section.semi_v()),
            }),
            size,
        }
    }

    /// The image cylinder.
    pub fn cylinder(&self) -> Surface<T> {
        Surface::Cylinder {
            frame: self.frame,
            radius: self.size,
        }
    }

    /// A displacement, mapped.
    pub fn vector(&self, v: Vec3<T>) -> Vec3<T> {
        let Some(Stretch { own, along }) = self.stretch else {
            return v;
        };
        Vec3::new(
            v.dot(own.u_ref()) * along.0,
            v.dot(own.v_ref()) * along.1,
            v.dot(own.axis()),
        )
    }

    /// A point, mapped.
    pub fn point(&self, p: Point3<T>) -> Point3<T> {
        match self.stretch {
            None => p,
            Some(Stretch { own, .. }) => Point3::origin() + self.vector(p - own.origin()),
        }
    }

    /// The displacement whose image is `v`, a radial one of the image's:
    /// what a miss read on the image is on the wall itself.
    pub(crate) fn own_radial(&self, v: Vec3<T>) -> Vec3<T> {
        match self.stretch {
            None => v,
            Some(Stretch { own, along }) => {
                own.u_ref() * (v.x / along.0) + own.v_ref() * (v.y / along.1)
            }
        }
    }

    /// **The image of a point's foot on the wall**, `w` the point's image
    /// off the axis: to first order in the point's distance from the wall,
    /// and `w` itself on a round wall, where the foot is along it.
    ///
    /// On the image the foot is not along `w`: a miss across the flat side
    /// of a section comes back stretched along the wall. With `Q = x²/a² +
    /// y²/b² − 1` the foot is `p − ∇Q·Q/|∇Q|²`, read here in the image's
    /// coordinates.
    pub(crate) fn toward_foot(&self, w: Vec3<T>) -> Vec3<T> {
        let Some(image) = self.image() else {
            return w;
        };
        let (x, y) = image.toward_foot((w.x, w.y));
        Vec3::new(x, y, w.z)
    }

    /// How far a ruling's image at `w` off the axis stands from the wall's
    /// ruling at [`Self::toward_foot`], on the wall.
    pub(crate) fn ruling_miss(&self, w: Vec3<T>) -> T {
        match self.image() {
            Some(image) => image.ruling_miss((w.x, w.y)),
            None => (w - w.normalize() * self.radius).norm(),
        }
    }

    /// The section's image, `None` on a circular cylinder.
    fn image(&self) -> Option<Image<T>> {
        let along = self.stretch?.along;
        Some(Image {
            along,
            radius: self.radius,
        })
    }

    /// The point whose image is `p`.
    pub fn preimage(&self, p: Point3<T>) -> Point3<T> {
        let Some(Stretch { own, along }) = self.stretch else {
            return p;
        };
        own.origin()
            + own.u_ref() * (p.x / along.0)
            + own.v_ref() * (p.y / along.1)
            + own.axis() * p.z
    }
}

impl<T: Decide> RoundWall<T> {
    /// **A curve of the wall, mapped**, each point at its own parameter: a
    /// ruling to a ruling, and a plane section to the section of the image
    /// plane, held as the circular cylinder's own section is
    /// ([`crate::plane_cylinder_section`]): the circle where its plane
    /// reads square to the axis (`SectionPoseRead::PlaneCylinderRim`), else
    /// the ellipse, whose principal axes the tilt gives and no difference of
    /// semi-axes. `None` for a curve this map has no image for (a spline, a
    /// spiric), or a section whose image refuses.
    ///
    /// The curve is one of the wall, as an edge of its face is at rest; off
    /// it the image is of no meaning.
    pub fn curve(&self, curve: &Curve3<T>, band: Band) -> Option<Curve3<T>> {
        if self.stretch.is_none() {
            return Some(curve.clone());
        }
        let axis = self.frame.axis();
        if let Curve3::Line(line) = curve {
            // A ruling keeps its own speed.
            let dir = geom_core::UnitVec3::along(self.vector(line.dir.get()));
            return Some(Curve3::line(self.point(line.origin), dir));
        }
        let (a, b) = curve.conic()?.semi_diameters();
        let (a, b) = (self.vector(a), self.vector(b));
        let start = self.point(curve.eval(T::zero()));
        let normal = geom_core::UnitVec3::along(a.cross(b));
        let n = normal.get();
        let c = axis.dot(n);
        let sin_vec = axis.cross(n);
        let square = closed_form_shown(
            SectionPoseRead::PlaneCylinderRim,
            Margin::levered(
                sin_vec.norm(),
                crate::uniform_curvature_arm(&self.cylinder()),
            ),
            band,
        )
        .ok()?;
        if square.is_some() {
            return Some(Curve3::Circle(geom::Circle::new(
                section_frame(start - a, n, a),
                self.size.size(),
            )));
        }
        let major = crate::intersect::tilted_section_major(n, sin_vec);
        let long = self.radius / c.abs();
        // The start's place on the principal pair: the first semi-diameter
        // read along it.
        let (x, y) = (a.dot(major) / long, a.dot(n.cross(major)) / self.radius);
        let r = (x.powi(2) + y.powi(2)).sqrt();
        Curve3::ellipse_anchored_at(
            start,
            n,
            major,
            (Size::new(long).ok()?, self.size.size()),
            (x / r, y / r),
        )
        .ok()
    }
}
