//! **Geom's readings of the region an entity can occupy**: a bounded
//! carrier whole ([`Surface::cover`], [`Curve3::cover`]), a carrier over
//! a chart rectangle ([`Surface::cover_over`]), a carrier at its level
//! about a site over another region ([`Surface::level_over`]) and a
//! curve over a span ([`Curve3::cover_over`]). Each is one exhaustive match over its kind,
//! and the only kind matches a cover has: a kind added to either enum
//! does not compile until its arm says what region it occupies.
//!
//! A carrier's data enters a piece as given: each piece reads its own
//! radii's signs, once, and holds any frame its carrier hands it. Data
//! that is not a finite number names no bounded region, and refuses
//! [`Unknown::NonFinite`]; a net that is not finite refuses
//! [`Unknown::PoisonedNet`], and [`Surface::net_holds_poison`] says
//! whether it holds poison or only infinities.

use geom_core::{Point3, Real};

use geom_core::spline::SpanLocate;

use super::{
    Around, Core, Cover, CoverSpan, Covered, Entity, Lattice, ParamWindow, Pieced, Site, Uncovered,
    Unknown,
};
use crate::{Conic, Curve3, Frame, Line, Surface};

impl<T: Real> Surface<T> {
    /// **The region the whole carrier occupies**: a sphere's, a torus's or
    /// a spindle sheet's surface, as its tube's shell (the sphere's with
    /// no spine, the sheet's about the spine `|R|`, which holds its whole
    /// revolved circle; along a unit `e` in a unit orthogonal frame the
    /// support is `c·e + R·|e⊥| + r`), which lies at its level about its
    /// centre or core ([`Cover::about`], [`Cover::range_about`]); a
    /// spheroid's lies in the solid cylinder about its axis of its
    /// equatorial radius between its poles, a bound that states no level; a spline's control net (the
    /// fit's, for an approximating surface).
    ///
    /// # Errors
    ///
    /// [`Uncovered`] naming the kind: [`Unknown::Unbounded`] for a plane,
    /// a cylinder of either kind or a cone, [`Unknown::PoisonedNet`] for a net that is
    /// not finite (NaN or `±∞` alike: a spline never reads
    /// `NonFinite`), and [`Unknown::NonFinite`] for an analytic datum
    /// that is not a finite number.
    pub fn cover(&self) -> Covered<T> {
        let entity = Entity::Surface(self.kind());
        let refuse = |what| Uncovered::new(entity, what);
        match self {
            Surface::Plane { .. }
            | Surface::Cylinder { .. }
            | Surface::EllipticCylinder { .. }
            | Surface::Cone(_) => Err(refuse(Unknown::Unbounded)),
            Surface::Sphere { frame, radius } => {
                Cover::sphere(frame, radius.get()).ok_or_else(|| refuse(Unknown::NonFinite))
            }
            Surface::Spheroid { frame, radii } => {
                let c = radii.polar_radius();
                Cover::slab(
                    frame.origin(),
                    frame.axis_unit(),
                    radii.equatorial_radius(),
                    ParamWindow::new(-c, c),
                )
                .ok_or_else(|| refuse(Unknown::NonFinite))
            }
            Surface::Torus { frame, ring } => {
                let major_radius = ring.major_radius();
                let minor_radius = ring.minor_radius();
                Cover::torus(frame, major_radius, minor_radius)
                    .ok_or_else(|| refuse(Unknown::NonFinite))
            }
            // The sheet lies on its whole revolved circle, which is the
            // tube about the circle of radius `|R|`: the signed centre
            // and its mirror across the axis sweep the same set.
            Surface::Spindle { frame, sheet } => {
                Cover::torus(frame, sheet.major_magnitude().get(), sheet.minor_radius())
                    .ok_or_else(|| refuse(Unknown::NonFinite))
            }
            Surface::Nurbs(patch) => net(entity, patch.control()),
            Surface::Approx(approx) => net(entity, approx.fit().control()),
        }
    }

    /// **The region the carrier occupies over the chart rectangle
    /// `u × v`**: the carrier read in its own frame, so the region, and
    /// every bound read off it, is the same in every rigid pose of the
    /// carrier, to rounding. Read along a box of directions at
    /// `Interval`, its support holds every member's and is loose by
    /// about the box's width times the rectangle's reach.
    ///
    /// - A plane's rectangle is the parallelogram its four corners span
    ///   ([`Cover::net`], their convex hull).
    /// - A cylinder's or a cone's is its ruled rectangle
    ///   ([`Cover::ruled`]): the convex hull of its two iso-`v` arcs,
    ///   the cone's apex an arc of radius zero.
    /// - An elliptic cylinder's is the convex hull of its two iso-`v`
    ///   arcs, which its rulings span.
    /// - A sphere's, a torus's or a spindle sheet's is its patch
    ///   ([`Cover::patch`]), whose support holds at either sign of the
    ///   radial factor: across a pole, or across a sheet's apex.
    /// - A spheroid's is its bands' ([`Cover::spheroid_patch`]).
    /// - A spline's is its whole control net, as [`Self::cover`]: a
    ///   restricted net is its chart's own reading
    ///   (`NurbsSurface::rect_net`).
    ///
    /// # Errors
    ///
    /// As [`Self::cover`] for a spline; [`Unknown::NonFinite`] for an
    /// analytic datum or a window end that is not a finite number.
    pub fn cover_over(&self, u: ParamWindow<T>, v: ParamWindow<T>) -> Covered<T> {
        let entity = Entity::Surface(self.kind());
        let finite = |cover: Option<Cover<T>>| {
            cover.ok_or_else(|| Uncovered::new(entity, Unknown::NonFinite))
        };
        let ruled = |frame: &crate::Frame<T>, at: &dyn Fn(T) -> (T, T)| {
            Cover::ruled(frame, [at(v.lo), at(v.hi)], u)
        };
        match self {
            Surface::Plane { frame } => {
                let corner = |a: T, b: T| frame.origin() + frame.u_ref() * a + frame.v_ref() * b;
                finite(Cover::net(vec![
                    corner(u.lo, v.lo),
                    corner(u.hi, v.lo),
                    corner(u.hi, v.hi),
                    corner(u.lo, v.hi),
                ]))
            }
            Surface::Cylinder { frame, radius } => finite(ruled(frame, &|v| (v, radius.get()))),
            Surface::EllipticCylinder { frame, section } => {
                let arc = |v: T| {
                    let at = frame.with_origin(frame.origin() + frame.axis() * v);
                    section.ellipse(&at).cover_over(CoverSpan::Window(u))
                };
                finite(
                    arc(v.lo)
                        .zip(arc(v.hi))
                        .map(|(lo, hi)| lo.hull(hi).convex()),
                )
            }
            Surface::Cone(cone) => {
                let cos = cone.slope().cos();
                finite(ruled(&cone.held_frame(), &|v| {
                    (v * cos, cone.radius_along(v))
                }))
            }
            Surface::Sphere { frame, radius } => {
                finite(Cover::patch(frame, (T::zero(), radius.get()), u, v))
            }
            Surface::Torus { frame, ring } => finite(Cover::patch(
                frame,
                (ring.major_radius(), ring.minor_radius()),
                u,
                v,
            )),
            Surface::Spindle { frame, sheet } => finite(Cover::patch(
                frame,
                (sheet.major_radius(), sheet.minor_radius()),
                u,
                v,
            )),
            Surface::Spheroid { frame, radii } => {
                finite(Cover::spheroid_patch(frame, *radii, u, v))
            }
            Surface::Nurbs(_) | Surface::Approx(_) => self.cover(),
        }
    }

    /// **Whether the carrier lies at a level about a site**
    /// ([`Self::level_over`] answers for it): a cylinder, a sphere, a
    /// torus or a spindle sheet.
    #[must_use]
    pub fn lies_at_a_level(&self) -> bool {
        self.level().is_some()
    }

    /// **The carrier whole at its level about a site, over what `within`
    /// holds**, for a reader that meets it with a piece of the carrier's
    /// own region (a cell's cover over its chart rectangle). Each answer
    /// holds every point of the carrier that `within` holds:
    ///
    /// - a cylinder's wall over the heights `within` spans
    ///   ([`Cover::wall`]), at its radius about its axis line: the one
    ///   carrier here unbounded, so the one `within` bounds;
    /// - a sphere's or a torus's whole surface ([`Self::cover`]), at its
    ///   radius about its centre or its minor radius about its core
    ///   circle, whatever `within` holds;
    /// - a spindle sheet's whole surface, whatever `within` holds, which
    ///   lies within its minor radius of its core circle and not at it:
    ///   the cover reads it `[0, r]` about the core, since the sheet's
    ///   points reach it.
    ///
    /// `None` where [`Self::lies_at_a_level`] does not hold (a plane, an
    /// elliptic cylinder, whose distance from its axis varies round its
    /// section, a cone, whose distance from its axis grows along each
    /// generator, a
    /// spheroid, whose distance from its centre does along its meridian,
    /// and a spline), and for a datum that is not a finite number.
    #[must_use]
    pub fn level_over(&self, within: &Cover<T>) -> Option<Cover<T>> {
        match self.level()? {
            Level::Wall(frame, radius) => Cover::wall(frame, radius, within),
            Level::Shell => self.cover().ok(),
        }
    }

    /// The one kind match [`Self::lies_at_a_level`] and
    /// [`Self::level_over`] read.
    fn level(&self) -> Option<Level<'_, T>> {
        match self {
            Surface::Cylinder { frame, radius } => Some(Level::Wall(frame, radius.get())),
            Surface::Sphere { .. } | Surface::Torus { .. } | Surface::Spindle { .. } => {
                Some(Level::Shell)
            }
            Surface::Plane { .. }
            | Surface::EllipticCylinder { .. }
            | Surface::Cone(_)
            | Surface::Spheroid { .. }
            | Surface::Nurbs(_)
            | Surface::Approx(_) => None,
        }
    }

    /// **Whether the control net [`Self::cover`] refuses holds poison**,
    /// as against only infinities. The cover reads the two alike
    /// ([`Unknown::PoisonedNet`]); a reader that names the refusal tells
    /// them apart here. `false` for a carrier with no net, and for a net
    /// whose every coordinate is a number (finite or `±∞`).
    #[must_use]
    pub fn net_holds_poison(&self) -> bool {
        let control = match self {
            Surface::Nurbs(patch) => patch.control(),
            Surface::Approx(approx) => approx.fit().control(),
            Surface::Plane { .. }
            | Surface::Cylinder { .. }
            | Surface::EllipticCylinder { .. }
            | Surface::Cone(_)
            | Surface::Sphere { .. }
            | Surface::Spheroid { .. }
            | Surface::Torus { .. }
            | Surface::Spindle { .. } => return false,
        };
        control
            .iter()
            .any(|p| p.x.is_poison() || p.y.is_poison() || p.z.is_poison())
    }

    /// **The region a face of this carrier occupies, given its boundary's
    /// region `boundary`**, for a reader that has the face's boundary
    /// (an import before its body exists, and `topo`'s face cover before
    /// it meets in what it proves). A bound, never narrower than the
    /// face: a plane's face, or that of a cylinder of either kind, lies in
    /// its boundary's convex hull (a plane's region is that hull; a cylinder's face is swept by
    /// rulings between boundary points); a cone's is swept by rulings
    /// through its apex, and a face that reaches the apex (a cap stated by
    /// its rim alone) has no boundary there, so the apex joins the hull
    /// unless the reader has shown it need not ([`Apex::Off`]); any other
    /// carrier's face can bulge past its boundary and is held with the
    /// carrier's whole region ([`Surface::cover`]). This is the one
    /// statement of the ruled rule. A built face's tighter region is
    /// `topo`'s to meet in (its sphere and torus face regions, from the
    /// face's own chart walk).
    ///
    /// # Errors
    ///
    /// As [`Surface::cover`] for a carrier whose whole region bounds its
    /// faces, and [`Unknown::NonFinite`] for a cone apex that is not a
    /// finite point or a cylinder axis that is no direction.
    pub fn face_region(&self, boundary: Cover<T>, apex: Apex) -> Covered<T> {
        let non_finite = || Uncovered::new(Entity::Surface(self.kind()), Unknown::NonFinite);
        match self {
            // Rulings sweep a cylinder's face only along a direction: an
            // axis that is none bounds no face.
            Surface::Cylinder { frame, .. } | Surface::EllipticCylinder { frame, .. }
                if !is_direction(frame.axis()) =>
            {
                Err(non_finite())
            }
            Surface::Plane { .. } | Surface::Cylinder { .. } | Surface::EllipticCylinder { .. } => {
                Ok(boundary.convex())
            }
            Surface::Cone(cone) => Ok(apex.with(cone, boundary).ok_or_else(non_finite)?.convex()),
            Surface::Sphere { .. }
            | Surface::Spheroid { .. }
            | Surface::Torus { .. }
            | Surface::Spindle { .. }
            | Surface::Nurbs(_)
            | Surface::Approx(_) => Ok(boundary.hull(self.cover()?).convex()),
        }
    }
}

impl<T: Real> Cover<T> {
    /// **The range of a point's signed distance from `carrier` over the
    /// region**: a lower bound on the least, an upper bound on the
    /// greatest, read from this cover's own readings with each kind's
    /// closed form. A plane's distance along its frame's axis
    /// ([`Cover::range_along`], exact on a polygon's convex hull); a
    /// sphere's, a cylinder's and a ring torus's from its centre, axis or
    /// core, positive outside ([`Cover::range_about`]); a cone's
    /// `(ρ − |r|)·cos α`, `ρ` the distance from its axis and `r` the
    /// cone's signed radius at the point's height, positive off the axis
    /// past either nappe. Exact on a point. `None` for an elliptic
    /// cylinder, a spheroid, a spindle sheet and a spline, whose distance
    /// is no function of these readings.
    pub fn stand_off_range(&self, carrier: &Surface<T>) -> Option<(T, T)> {
        let less = |(lo, hi): (T, T), by: T| (lo - by, hi - by);
        let along =
            |frame: &crate::Frame<T>| self.range_along(frame.origin(), frame.axis_unit().get());
        let axis = |frame: &crate::Frame<T>| Line {
            origin: frame.origin(),
            dir: frame.axis_unit(),
        };
        Some(match carrier {
            Surface::Plane { frame } => along(frame),
            Surface::Sphere { frame, radius } => less(
                self.range_about(&Around::Point(frame.origin())),
                radius.get(),
            ),
            Surface::Cylinder { frame, radius } => {
                less(self.range_about(&Around::Line(axis(frame))), radius.get())
            }
            Surface::Torus { frame, ring } => less(
                self.range_about(&Around::Circle(Core {
                    axis: axis(frame),
                    radius: ring.major_radius(),
                })),
                ring.minor_radius(),
            ),
            Surface::Cone(cone) => {
                let (rho_lo, rho_hi) = self.range_about(&Around::Line(cone.axis_line()));
                let (h_lo, h_hi) = along(&cone.held_frame());
                let (r_lo, r_hi) = (cone.radius_at(h_lo), cone.radius_at(h_hi));
                let r_least = geom_core::nearest_to_zero(r_lo, r_hi).abs();
                let r_most = r_lo.abs().max(r_hi.abs());
                let cos = cone.slope().cos();
                ((rho_lo - r_most) * cos, (rho_hi - r_least) * cos)
            }
            Surface::EllipticCylinder { .. }
            | Surface::Spheroid { .. }
            | Surface::Spindle { .. }
            | Surface::Nurbs(_)
            | Surface::Approx(_) => return None,
        })
    }
}

impl<T: Real> Surface<T> {
    /// **A bound from below on a point's distance from a carrier whose
    /// distance [`Cover::stand_off_range`] does not read**, unsigned: a
    /// spindle sheet's, the point's distance from its meridian arc
    /// ([`crate::sheet_distance`]); an elliptic cylinder's and a
    /// spheroid's, `b·|n − 1|`, `n` the point's distance from the axis or
    /// the centre with each coordinate over its semi-axis and `b` the
    /// least of those: `n` is 1 on the carrier and its rate is at most
    /// `1/b`; a spline's, the point's distance from the carrier's cover. `None` for the kinds that range reads, and
    /// for a spline with no cover.
    pub fn distance_floor(&self, p: Point3<T>) -> Option<T> {
        match self {
            Surface::Spindle { frame, sheet } => {
                let (h, rho) = Line {
                    origin: frame.origin(),
                    dir: frame.axis_unit(),
                }
                .height_and_distance(p);
                let (major, minor) = sheet.radii();
                Some(crate::sheet_distance(major, minor, rho, h))
            }
            Surface::EllipticCylinder { frame, section } => {
                let (x, y) = section.unit_of(frame, p - frame.origin());
                let n = (x.powi(2) + y.powi(2)).sqrt();
                Some((n - T::one()).abs() * section.least())
            }
            Surface::Spheroid { frame, radii } => {
                let (h, rho) = Line {
                    origin: frame.origin(),
                    dir: frame.axis_unit(),
                }
                .height_and_distance(p);
                let (x, y) = (rho / radii.equatorial_radius(), h / radii.polar_radius());
                let n = (x.powi(2) + y.powi(2)).sqrt();
                Some((n - T::one()).abs() * radii.least())
            }
            Surface::Nurbs(_) | Surface::Approx(_) => {
                Some(self.cover().ok()?.distance_range(&super::Site::Point(p)).0)
            }
            Surface::Plane { .. }
            | Surface::Sphere { .. }
            | Surface::Cylinder { .. }
            | Surface::Cone(_)
            | Surface::Torus { .. } => None,
        }
    }
}

/// **Whether a cone face may hold its apex past its boundary's hull**
/// ([`Surface::face_region`]); every other kind reads nothing of it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Apex {
    /// The apex joins the hull: nothing shows the face clear of it.
    MayHold,
    /// The face is shown to hold its apex nowhere past its boundary's
    /// hull, so the hull alone bounds it.
    Off,
}

impl Apex {
    /// A face of `cone`'s `boundary`, with the apex where the face may hold
    /// it: what the face's rulings run between. `None` for an
    /// apex that is not a finite point.
    pub fn with<T: Real>(self, cone: &crate::Cone<T>, boundary: Cover<T>) -> Option<Cover<T>> {
        let tip = Cover::points(vec![cone.apex()])?;
        Some(match self {
            Self::MayHold => boundary.hull(tip),
            Self::Off => boundary,
        })
    }
}

impl<T: SpanLocate> Curve3<T> {
    /// **The region the whole carrier occupies**: a circle's or an
    /// ellipse's whole turn, a spiric's whole period, a spline's control
    /// net over its domain. The whole-carrier sibling of
    /// [`Curve3::cover_over`], and of [`Surface::cover`].
    ///
    /// # Errors
    ///
    /// As [`Curve3::cover_over`], and [`Unknown::Unbounded`] for a line.
    pub fn cover(&self) -> Covered<T> {
        let entity = Entity::Curve(self.kind());
        match self {
            Curve3::Nurbs(spline) => net(entity, spline.control()),
            // The base opening's net holds the whole loop.
            Curve3::Periodic(p) => net(entity, p.whole_loop().control()),
            Curve3::Line(_) => Err(Uncovered::new(entity, Unknown::Unbounded)),
            Curve3::Circle(_) | Curve3::Ellipse(_) | Curve3::Spiric { .. } => {
                self.cover_over(CoverSpan::Whole)
            }
        }
    }

    /// **The curve in pieces over `windows`, read for each piece's
    /// nearest from a point** ([`Pieced`]): each piece as
    /// [`Self::cover_over`] covers it, a piece it refuses left with no
    /// cover.
    pub fn pieces_over(&self, windows: &[ParamWindow<T>]) -> Pieced<T> {
        match self {
            Curve3::Circle(circle) => circle.pieces_over(windows),
            Curve3::Ellipse(ellipse) => ellipse.pieces_over(windows),
            // A spiric's pieces are its tube met with each window's
            // rectangle, and a spline's its whole net met with each
            // window's pieces: the tube and the net are every piece's.
            Curve3::Spiric {
                frame,
                ring,
                offset,
            } => {
                let (major_radius, minor_radius) = (ring.major_radius(), ring.minor_radius());
                Pieced::met(
                    Cover::tube(frame, major_radius, minor_radius),
                    windows.iter().map(|&window| {
                        crate::curves::spiric_rectangle(
                            frame.origin(),
                            frame.axis(),
                            frame.u_ref(),
                            (major_radius, minor_radius),
                            *offset,
                            window.into(),
                        )
                        .map(Some)
                    }),
                )
            }
            Curve3::Nurbs(spline) => {
                let entity = Entity::Curve(self.kind());
                Pieced::met(
                    net(entity, spline.control()).ok(),
                    windows
                        .iter()
                        .map(|&window| Some(spline_pieces(spline, window, entity).ok())),
                )
            }
            Curve3::Line(_) | Curve3::Periodic(_) => {
                Pieced::covers(windows.iter().map(|&w| self.cover_over(w).ok()))
            }
        }
    }

    /// **The region the curve occupies over `span`**, the whole carrier's
    /// ([`Curve3::cover`]) or a window's: a line's segment
    /// between its points at the two ends, a circle's or an ellipse's arc
    /// over the span, a spiric's tube met with the window's rectangle
    /// (the range of `f` and of the axial channel over the window), a
    /// spline's control net met with the hull of its pieces' nets over
    /// the window cut in [`SPLINE_PIECES`] (`piece_nets`, the scalar's
    /// own restriction).
    /// Each narrows with the window.
    ///
    /// # Errors
    ///
    /// [`Uncovered`] naming the kind: [`Unknown::PoisonedNet`] for a
    /// spline whose net carries poison anywhere, and
    /// [`Unknown::NonFinite`] for data, a window end or a computed point
    /// that is not a finite number (a spiric off its regime among them);
    /// over the whole carrier, as [`Curve3::cover`].
    pub fn cover_over(&self, span: impl Into<CoverSpan<T>>) -> Covered<T> {
        let span = span.into();
        let entity = Entity::Curve(self.kind());
        let non_finite = || Uncovered::new(entity, Unknown::NonFinite);
        match (self, span) {
            (Curve3::Line(_) | Curve3::Nurbs(_) | Curve3::Periodic(_), CoverSpan::Whole) => {
                self.cover()
            }
            (Curve3::Line(Line { origin, dir }), CoverSpan::Window(window)) => Cover::segment(
                *origin + dir.get() * window.lo,
                *origin + dir.get() * window.hi,
            )
            .ok_or_else(non_finite),
            (Curve3::Circle(circle), span) => circle.cover_over(span).ok_or_else(non_finite),
            (Curve3::Ellipse(ellipse), span) => ellipse.cover_over(span).ok_or_else(non_finite),
            (
                Curve3::Spiric {
                    frame,
                    ring,
                    offset,
                },
                span,
            ) => {
                let major_radius = ring.major_radius();
                let minor_radius = ring.minor_radius();
                let (center, axis, u_ref) = (frame.origin(), frame.axis(), frame.u_ref());
                let tube = Cover::tube(frame, major_radius, minor_radius);
                let rectangle = crate::curves::spiric_rectangle(
                    center,
                    axis,
                    u_ref,
                    (major_radius, minor_radius),
                    *offset,
                    span,
                );
                tube.zip(rectangle)
                    .map(|(tube, rectangle)| tube.meet(rectangle))
                    .ok_or_else(non_finite)
            }
            (Curve3::Nurbs(spline), CoverSpan::Window(window)) => {
                let whole = net(entity, spline.control())?;
                Ok(whole).meet(spline_pieces(spline, window, entity))
            }
            // The whole loop's net, met with the clamped view's cover
            // over the window where the window has one.
            (Curve3::Periodic(p), CoverSpan::Window(window)) => {
                let whole = net(entity, p.whole_loop().control())?;
                match p.clamped_view((window.lo, window.hi)) {
                    Ok(view) => {
                        Ok(whole).meet(Curve3::Nurbs(std::sync::Arc::new(view)).cover_over(window))
                    }
                    Err(_) => Ok(whole),
                }
            }
        }
    }
}

impl<T: SpanLocate> Curve3<T> {
    /// **A spline's own nets over `window`, from its low end to its high
    /// one**, over the pieces [`Self::cover_over`] reads: each a control net
    /// whose first and last points are the piece's ends and whose hull holds
    /// it. A reader of the curve at one of its ends, which the hull of them
    /// all holds, finds the net that leaves that end first or last.
    ///
    /// `None` for a carrier that is no spline, and where a piece has no net.
    pub fn spline_nets(&self, window: ParamWindow<T>) -> Option<Vec<Vec<Point3<T>>>> {
        match self {
            Curve3::Nurbs(spline) => nets_over(spline, window),
            Curve3::Periodic(p) => nets_over(&p.clamped_view((window.lo, window.hi)).ok()?, window),
            Curve3::Line(_) | Curve3::Circle(_) | Curve3::Ellipse(_) | Curve3::Spiric { .. } => {
                None
            }
        }
    }
}

/// **A spline's pieces over `window`, hulled**: what
/// [`Curve3::cover_over`] meets a spline's whole net with. The window
/// is cut in [`SPLINE_PIECES`], each piece's nets over it: a refusal
/// here (an end the knots cannot locate, a net point that is not
/// finite) leaves the whole net, which holds the curve already.
///
/// The cuts are points the cover chooses: each interior one computed
/// from the window's ends and entered as the constant it is, so the
/// pieces meet end to end at every scalar. A window end that is no
/// single point leaves the whole net.
fn spline_pieces<T: SpanLocate>(
    spline: &crate::NurbsCurve3<T>,
    window: ParamWindow<T>,
    entity: Entity,
) -> Covered<T> {
    nets_over(spline, window)
        .and_then(|nets| {
            nets.into_iter()
                .map(Cover::net)
                .reduce(|a, b| Some(a?.hull(b?)))
                .flatten()
        })
        .ok_or_else(|| Uncovered::new(entity, Unknown::NonFinite))
}

/// The nets [`spline_pieces`] hulls, in the window's order.
fn nets_over<T: SpanLocate>(
    spline: &crate::NurbsCurve3<T>,
    window: ParamWindow<T>,
) -> Option<Vec<Vec<Point3<T>>>> {
    let ends = window.lo.point_value().zip(window.hi.point_value());
    let end = |k: u32| {
        let (lo, hi) = ends?;
        Some(match k {
            0 => (lo, window.lo),
            k if k == SPLINE_PIECES => (hi, window.hi),
            k => {
                let cut = lo + (hi - lo) * f64::from(k) / f64::from(SPLINE_PIECES);
                // from_f64: owed(a-place-entered-through-from-f64-reads-as-a-constant-at-sym) — a
                //   place: a spline window's interior cut, a point the cover chooses from the
                //   window's point ends (geom-brep `net_param`'s posture)
                (cut, T::from_f64(cut))
            }
        })
    };
    let pieces = (0..SPLINE_PIECES)
        .map(|k| piece_nets(spline, (end(k)?, end(k + 1)?)))
        .collect::<Option<Vec<_>>>()?;
    Some(pieces.into_iter().flatten().collect())
}

/// **A spline's pieces over the window between `a` and `b`** (either
/// order), each end its `f64` point and its value in the scalar, as
/// control nets: for each knot span the window meets, the
/// dehomogenized Bernstein net of the piece over the meet, each
/// homogeneous channel `(w·P, w)` restricted by the scalar's own door
/// ([`SpanLocate::restrict_window`]: de Boor's recurrence at `f64`, the
/// certified restriction at `Interval`). A meet end that is a knot is
/// that knot's held value, and a window end is the window's own. With
/// positive weights each piece lies in its net's hull.
///
/// `None`, which leaves the whole net, for a held knot that is not a
/// single point, a meet the door refuses, and a restricted weight not
/// positive for every value it stands for.
fn piece_nets<T: SpanLocate>(
    spline: &crate::NurbsCurve3<T>,
    (a, b): ((f64, T), (f64, T)),
) -> Option<Vec<Vec<Point3<T>>>> {
    let ((lo, lo_t), (hi, hi_t)) = if a.0 <= b.0 { (a, b) } else { (b, a) };
    let knots = spline.knot_values();
    let (first, _) = knots.locate(lo_t)?;
    let (_, last) = knots.locate(hi_t)?;
    let held = knots.values();
    let held_at = |x: f64, own: T| match knots.value_at(x) {
        Ok(Some(k)) => k,
        _ => own,
    };
    let mut nets = Vec::new();
    for index in first.span().index()..=last.span().index() {
        let Some(span) = knots.span(index).map(|s| s.span()) else {
            continue;
        };
        let (k0, k1) = (held[index].point_value()?, held[index + 1].point_value()?);
        let ends = (lo.max(k0), hi.min(k1));
        let held_ends = (held_at(ends.0, lo_t), held_at(ends.1, hi_t));
        let homogeneous: Vec<[T; 4]> = span
            .window()
            .map(|i| {
                let (w, c) = (spline.held_weights()[i], spline.control()[i]);
                [c.x * w, c.y * w, c.z * w, w]
            })
            .collect();
        let lines: [Vec<T>; 4] =
            core::array::from_fn(|c| homogeneous.iter().map(|h| h[c]).collect());
        let [x, y, z, w] = T::restrict_windows(
            lines.each_ref().map(Vec::as_slice),
            span,
            held,
            ends,
            held_ends,
        );
        if !w.iter().all(|&w| w.structure_positive()) {
            return None;
        }
        nets.push(
            (0..w.len())
                .map(|k| Point3::new(x[k] / w[k], y[k] / w[k], z[k] / w[k]))
                .collect(),
        );
    }
    (!nets.is_empty()).then_some(nets)
}

/// **How many equal pieces a spline's window is cut into**, each read
/// by its own pieces' nets. A piece's net stands off the curve by the
/// square of its width times the curve's bend, so cutting narrows the
/// region quadratically where the window's own net (a whole carrier's,
/// for a window over the whole domain) can stand off it by the net's
/// size: four pieces read a quadratic arc within a sixteenth of its
/// window's net's standoff.
// work-bound: unspendable — every piece is read, and how close the cover fits turns on how many
pub const SPLINE_PIECES: u32 = 4;

/// A control net's hull, where it bounds a region: every coordinate is
/// a finite number (`net::is_finite`, the question a box asks).
///
/// # Panics
///
/// On a net with no point: a spline's knots name `p + 1 ≥ 1` control
/// points (its constructor's count check), so an empty net is a kernel
/// bug, not a carrier.
fn net<T: Real>(entity: Entity, control: &[Point3<T>]) -> Covered<T> {
    assert!(
        !control.is_empty(),
        "a spline carrier's net has a point: its knots name p + 1 control points"
    );
    if !crate::net::is_finite(control) {
        return Err(Uncovered::new(entity, Unknown::PoisonedNet));
    }
    Cover::net(control.to_vec()).ok_or_else(|| Uncovered::new(entity, Unknown::NonFinite))
}

/// **Whether `v` is a direction**: finite, and not the zero vector at
/// its own rounding. A carrier whose axis is none names no ruling.
pub fn is_direction<T: Real>(v: geom_core::Vec3<T>) -> bool {
    use geom_core::is_finite_length as finite;
    let len = v.norm();
    finite(v.x)
        && finite(v.y)
        && finite(v.z)
        && !(finite(len) && geom_core::is_zero_length(len, v.norm_witness()))
}

/// **How a carrier lies at a level about a site** ([`Surface::level_over`]).
enum Level<'a, T: Real> {
    /// A cylinder's wall on its frame, at its radius: unbounded along
    /// the axis, so read over a region's heights.
    Wall(&'a Frame<T>, T),
    /// A closed shell, its whole surface ([`Surface::cover`]).
    Shell,
}

impl Curve3<geom_core::Interval> {
    /// **How near the curve over `window` comes to `q`, from below**: the
    /// [`Cover::nearest_from`] of [`Self::cover_over`]. A
    /// spline that keeps what it reads ([`Self::with_span_memo`]) takes its
    /// cover once per window, in the form whose nearest reads the same
    /// value ([`Pieced::nearest_from`]); every other kind, a periodic
    /// spline among them, takes it afresh. `None` where it has no cover.
    pub fn nearest_over(
        &self,
        window: ParamWindow<geom_core::Interval>,
        q: Point3<geom_core::Interval>,
    ) -> Option<geom_core::Interval> {
        let site = Site::Point(q);
        match self {
            Curve3::Nurbs(spline) => spline
                .held_cover(window, || self.pieces_over(&[window]))
                .nearest_from(&site)
                .into_iter()
                .next()
                .flatten(),
            _ => Some(self.cover_over(window).ok()?.nearest_from(&site)),
        }
    }
}
