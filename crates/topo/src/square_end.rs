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
//! a cone between. Along a slanted plane's cut of a cylinder or a cone it is a
//! rational patch ([`Swept`]). Along any other edge the end is a ruled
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
        /// Which side of a cone's apex an edge or a plane is on.
        Nappe,
        /// Which way round a cone's axis an edge runs.
        WaysRound,
        /// An edge comes back to where it starts.
        Closes,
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
    /// What the end is a patch of, where it is one.
    pub(crate) swept: Option<Swept<T>>,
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
    if let (Curve3::Ellipse(ellipse), Surface::Cone { frame, half_angle }) = (edge.carrier, surface)
    {
        let leans = half_angle.get().sin_cos();
        return cone_patch(ellipse, (frame, leans), sense, edge, thickness, band)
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
        swept: None,
    }
}

/// What a patch end was made of.
#[derive(Clone, Debug)]
pub(crate) enum Swept<T: Real> {
    /// Along a cylinder's cut.
    Cylinder(SweptCylinder<T>),
    /// Along a cone's cut, with the edge's curve carried to the wall's inner
    /// side, over the edge's own interval but not at its parameters.
    Cone(Curve3<T>),
}

impl<T: Decide> Swept<T> {
    /// The edge's curve carried to the wall's inner side.
    pub(crate) fn inner(&self) -> &Curve3<T> {
        match self {
            Self::Cylinder(of) => &of.inner,
            Self::Cone(inner) => inner,
        }
    }
}

/// **The end along a slanted plane's cut of a cylinder**: the points of the
/// ellipse each carried square to the cylinder's axis, toward it or away.
/// That is one affine map of the ellipse, so the end between the ellipse
/// and its image is a rational patch with the ellipse's own arcs for one
/// row and their images for the other, and it is exact.
#[derive(Clone, Debug)]
pub(crate) struct SweptCylinder<T: Real> {
    /// The ellipse, as the edge carries it.
    outer: Curve3<T>,
    /// The ellipse's centre and its plane's normal.
    cut: (Point3<T>, Vec3<T>),
    /// The cylinder's frame and radius.
    frame: Frame<T>,
    radius: T,
    /// How much of a point's distance from the axis is left on the wall's
    /// inner side.
    kept: T,
    /// `outer` carried to that side, at its own parameters.
    inner: Curve3<T>,
}

fn patch<T: Decide>(
    ellipse: &geom::Ellipse<T>,
    (frame, radius): (&Frame<T>, T),
    sense: FaceSense,
    edge: &EndEdge<'_, T>,
    thickness: T,
    band: Band,
) -> Option<SquareEnd<T>> {
    let (centre, axis) = (ellipse.frame().origin(), frame.axis());
    let kept = (radius - sense.signed(thickness)) / radius;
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
        let at = framed(
            frame.origin() + carry(start - frame.origin()),
            UnitVec3::squared(u.cross(v)),
            u,
        );
        Curve3::Ellipse(geom::Ellipse::anchored_at(at, sizes, phase))
    };
    let swept = SweptCylinder {
        outer: edge.carrier.clone(),
        cut: (centre, ellipse.frame().axis()),
        frame: frame.clone(),
        radius,
        kept,
        inner,
    };
    Some(SquareEnd {
        surface: swept.surface(edge.span, band)?,
        // The chart's normal is `forward × −normal`.
        sense: FaceSense::of_same_sense(!edge.along),
        swept: Some(Swept::Cylinder(swept)),
    })
}

impl<T: Decide> SweptCylinder<T> {
    /// `p`, a point of the wall's face, on the wall's inner side.
    pub(crate) fn inward(&self, p: Point3<T>) -> Point3<T> {
        let axis = self.frame.axis();
        let from = p - self.frame.origin();
        let along = axis * from.dot(axis);
        self.frame.origin() + along + (from - along) * self.kept
    }

    /// The plane the inner side of the end is in.
    pub(crate) fn inner_plane(&self) -> Surface<T> {
        let Curve3::Ellipse(inner) = &self.inner else {
            unreachable!("an ellipse's affine image is one")
        };
        Surface::Plane {
            frame: inner.frame().clone(),
        }
    }

    /// The patch over the ellipse's `span`. `None` where the arc has no
    /// patch of one span.
    pub(crate) fn surface(&self, (from, to): (T, T), band: Band) -> Option<Surface<T>> {
        let centre = self.cut.0;
        let turn = to - from;
        let first = self.outer.eval(from) - centre;
        // A quarter turn on, the way the edge runs.
        let second = self.outer.eval(from + T::pi() * T::from_f64(0.5)) - centre;
        let row = unit_arc(turn, self.radius, band)
            .into_iter()
            .map(|(x, y, w)| (centre + (first * x + second * y) / w, w));
        let (along, across) = (bezier(row.len() - 1)?, bezier(1)?);
        let (control, weights) = row.flat_map(|(p, w)| [(p, w), (self.inward(p), w)]).unzip();
        let net = geom::NurbsSurface::new(along, across, control, weights).ok()?;
        Some(Surface::Nurbs(std::sync::Arc::new(net)))
    }

    /// **The patch cut along the cylinder's axis** by the plane through
    /// `from` and `to`, two points of it, from the one to the other.
    ///
    /// Where the outward normal is `n`, the end stands at the height `h(n)`,
    /// affine in `n`, and the plane `m·p = e` meets the end's ruling at the
    /// distance `e / m·n` from the axis. With `n` on its arc's rational
    /// quadratic the curve is a rational quartic, and exact.
    pub(crate) fn cut_upright(&self, from: Point3<T>, to: Point3<T>) -> Option<Curve3<T>> {
        let f = T::from_f64;
        let (o, axis) = (self.frame.origin(), self.frame.axis());
        let radial = |p: Point3<T>| {
            let d = p - o;
            d - axis * d.dot(axis)
        };
        let (a, b) = (radial(from), radial(to));
        let across = axis.cross(b - a).normalize();
        let reach = across.dot(a);
        let (m, e) = (across * reach, reach * reach);
        let (n0, n1) = (a.normalize(), b.normalize());
        let half = (n0 + n1) * f(0.5);
        let cos = half.norm();
        let normals = [n0, half / cos, n1];
        let sizes = [T::one(), cos, T::one()];
        // `m·N`, and the height over the axis's origin, `W·h`.
        let lean = normals.map(|n| m.dot(n));
        let (centre, square) = self.cut;
        let rise = square.dot(axis);
        let heights: [T; 3] = core::array::from_fn(|i| {
            (square.dot(centre - o) * sizes[i] - self.radius * square.dot(normals[i])) / rise
        });
        let two = [T::one(), f(2.0), T::one()];
        let four = [1.0, 4.0, 6.0, 4.0, 1.0].map(f);
        let (control, weights) = (0..5_usize)
            .map(|k| {
                let mut at = Vec3::new(T::zero(), T::zero(), T::zero());
                let mut weight = T::zero();
                for i in k.saturating_sub(2)..=k.min(2) {
                    let j = k - i;
                    let share = two[i] * two[j] / four[k];
                    at = at + (normals[i] * (e * sizes[j]) + axis * (lean[i] * heights[j])) * share;
                    weight = weight + lean[i] * sizes[j] * share;
                }
                (o + at / weight, weight)
            })
            .unzip();
        let curve = geom::NurbsCurve3::new(bezier(4)?, control, weights).ok()?;
        Some(Curve3::Nurbs(std::sync::Arc::new(curve)))
    }
}

/// **Where a cylinder or a cone leans farthest toward `up`** along its cut
/// by the plane through `on` square to `up`: the point of the cut whose
/// outward normal is nearest `up`. `None` for any other surface.
pub(crate) fn steepest<T: Real>(
    (surface, sense): (&Surface<T>, FaceSense),
    on: Point3<T>,
    up: Vec3<T>,
) -> Option<Point3<T>> {
    let level = |frame: &Frame<T>| {
        let axis = frame.axis();
        let toward = (up - axis * up.dot(axis)).normalize();
        (axis, sense.signed(toward))
    };
    let (from, along) = match surface {
        Surface::Cylinder { frame, radius } => {
            let (axis, n) = level(frame);
            (frame.origin() + n * radius.get(), axis)
        }
        Surface::Cone { frame, half_angle } => {
            let (axis, n) = level(frame);
            let nappe = axis * (on - frame.origin()).dot(axis);
            let (sin, cos) = half_angle.get().sin_cos();
            (frame.origin(), nappe.normalize() * cos + n * sin)
        }
        _ => return None,
    };
    Some(from + along * ((on - from).dot(up) / along.dot(up)))
}

/// The knots of one polynomial piece over the unit interval.
fn bezier<T: Decide>(degree: usize) -> Option<geom_core::spline::Knots<T>> {
    let all = core::num::NonZeroUsize::MIN.saturating_add(degree);
    let ends = vec![(T::zero(), all), (T::one(), all)];
    geom_core::spline::Knots::new(ends, degree).ok()
}

/// **The end along a slanted plane's cut of a cone**, closed or not.
///
/// At the azimuth whose level direction is `n`, the cone's ruling runs from
/// the apex `a` along `d = w·cos β + n·sin β`, and its outward normal is
/// `n·cos β − w·sin β`. The plane `m·(p − c) = 0` meets the ruling at
/// `d·k / m·d` from the apex, `k = m·(c − a)`. With `n` rational of degree
/// `q` along its arc, the edge and its image are both rational of degree
/// `2q` over one weight, and the patch between them is exact.
fn cone_patch<T: Decide>(
    ellipse: &geom::Ellipse<T>,
    (frame, (sin, cos)): (&Frame<T>, (T, T)),
    sense: FaceSense,
    edge: &EndEdge<'_, T>,
    thickness: T,
    band: Band,
) -> Option<SquareEnd<T>> {
    let (apex, axis) = (frame.origin(), frame.axis());
    let (from, to) = edge.span;
    // The nappe the edge is on, as the side of the apex its axis points to.
    let height = (edge.carrier.eval(from) - apex).dot(axis);
    let axis = match decide(SquareEndRead::Nappe, Margin::of(height), band) {
        Ok(Sign::Positive) => axis,
        Ok(Sign::Negative) => -axis,
        _ => return None,
    };
    let level = |t: T| {
        let d = edge.carrier.eval(t) - apex;
        let d = d - axis * d.dot(axis);
        (d.normalize(), d.norm())
    };
    let ((first, radius), (last, _)) = (level(from), level(to));
    // The way round the axis the edge runs, and the quarter turn that way.
    let runs = axis.cross(first).dot(edge.carrier.deriv(from));
    let second = match decide(SquareEndRead::WaysRound, Margin::of(runs), band) {
        Ok(Sign::Positive) => axis.cross(first),
        Ok(Sign::Negative) => first.cross(axis),
        _ => return None,
    };
    let full = T::pi() * T::from_f64(2.0);
    let closes = (edge.carrier.eval(to) - edge.carrier.eval(from)).norm();
    let turn = if matches!(
        decide(SquareEndRead::Closes, Margin::of(closes), band),
        Ok(Sign::Zero)
    ) {
        full
    } else {
        // Half a turn from the arc's far side, so the cut is off the arc.
        let (x, y) = (-last.dot(first), -last.dot(second));
        T::pi() + y.atan2(x)
    };
    let (centre, square) = (ellipse.frame().origin(), ellipse.frame().axis());
    let k = square.dot(centre - apex);
    // The plane's normal turned so that it meets the edge's own rulings.
    let (square, k) = match decide(SquareEndRead::Nappe, Margin::of(k), band) {
        Ok(Sign::Positive) => (square, k),
        Ok(Sign::Negative) => (-square, -k),
        _ => return None,
    };
    let carry = sense.signed(thickness);
    let rows: Vec<_> = unit_arc(turn, radius, band)
        .into_iter()
        .map(|(x, y, w)| {
            let n = first * x + second * y;
            let ruling = axis * (cos * w) + n * sin;
            let normal = n * cos - axis * (sin * w);
            (w, ruling, normal, square.dot(ruling))
        })
        .collect();
    let q = rows.len() - 1;
    // The binomial coefficients of each degree.
    let choose = |n: usize| {
        let mut row = vec![1.0_f64];
        for _ in 0..n {
            let inside = row.windows(2).map(|pair| pair[0] + pair[1]);
            row = [1.0].into_iter().chain(inside).chain([1.0]).collect();
        }
        row
    };
    let (each, both) = (choose(q), choose(2 * q));
    let (mut outer, mut inner, mut weights) = (Vec::new(), Vec::new(), Vec::new());
    for at in 0..=2 * q {
        let zero = Vec3::new(T::zero(), T::zero(), T::zero());
        let (mut weight, mut out, mut back) = (T::zero(), zero, zero);
        for i in at.saturating_sub(q)..=at.min(q) {
            let j = at - i;
            let share = T::from_f64(each[i] * each[j] / both[at]);
            weight = weight + rows[i].0 * rows[j].3 * share;
            out = out + rows[i].1 * (rows[j].0 * k * share);
            back = back + rows[i].2 * (rows[j].3 * carry * share);
        }
        outer.push(apex + out / weight);
        inner.push(apex + (out - back) / weight);
        weights.push(weight);
    }
    let control = outer
        .into_iter()
        .zip(&inner)
        .flat_map(|(p, &back)| [p, back])
        .collect();
    let twice = weights.iter().flat_map(|&w| [w, w]).collect();
    let net = geom::NurbsSurface::new(bezier(2 * q)?, bezier(1)?, control, twice).ok()?;
    let all = core::num::NonZeroUsize::MIN.saturating_add(2 * q);
    let knots = geom_core::spline::Knots::new(vec![(from, all), (to, all)], 2 * q).ok()?;
    let inner = geom::NurbsCurve3::new(knots, inner, weights).ok()?;
    Some(SquareEnd {
        surface: Surface::Nurbs(std::sync::Arc::new(net)),
        sense: FaceSense::of_same_sense(!edge.along),
        swept: Some(Swept::Cone(Curve3::Nurbs(std::sync::Arc::new(inner)))),
    })
}

/// **The unit circle's arc from `(1, 0)` through `turn`, as one rational
/// piece**: its homogeneous control points `(x, y, w)`, every weight
/// positive. A quadratic under a third of a turn, whose middle point is
/// where the tangents at its ends meet, with a weight of at least a half;
/// a quintic to a full turn. What reads a patch costs more with each
/// degree. `radius` is the arc's size, which the third is decided at.
fn unit_arc<T: Decide>(turn: T, radius: T, band: Band) -> Vec<(T, T, T)> {
    let third = T::pi() * T::from_f64(2.0 / 3.0);
    let short = decide(
        SquareEndRead::ShortArc,
        Margin::of((third - turn) * radius),
        band,
    );
    if matches!(short, Ok(Sign::Positive)) {
        let (sin, cos) = turn.sin_cos();
        let (half_sin, half_cos) = (turn * T::from_f64(0.5)).sin_cos();
        return vec![
            (T::one(), T::zero(), T::one()),
            (half_cos, half_sin, half_cos),
            (cos, sin, T::one()),
        ];
    }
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
            (x, y, weight)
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
                swept: None,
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
            swept: None,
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
