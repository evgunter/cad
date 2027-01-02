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

use crate::curve_face::carrier_distance::Nearest;
use crate::extent::Reach;
use crate::intersect::{
    DecidingRow, PlaneCylinder, SectionError, SectionPlane, SectionPoseRead, closed_form_shown,
    held_level, ruled_gap, ruled_parallel, section_size,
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

    /// **A lower bound on `p`'s distance from the wall**
    /// ([`crate::implicit::elliptic_distance_floor`]).
    pub(crate) fn point_floor(&self, p: Point3<S>) -> S {
        let w = p - self.origin;
        let [a, b] = self.semi_axes;
        let [x, y] = [0, 1].map(|i| w.dot(self.axes[i]) / self.semi_axes[i]);
        crate::implicit::elliptic_reach(
            (x.powi(2) + y.powi(2) - S::one()).abs(),
            (x / a).powi(2) + (y / b).powi(2),
            a.min(b),
        )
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

/// **A length `L` that bounds the wall's bend about its point `p`**: no
/// point of its sheet through `p` that stands within `L/2` of `p` across the
/// tangent plane bends tighter than `L`. A reader that goes no farther than
/// half its own lever takes it for the wall's sharpest radius, which it is
/// never under and may be far over.
///
/// With `k = a/b − b/a`, `a` the longer semi-axis, a section's radius of
/// curvature changes by at most `3k/2` a metre along it. While the bend stays
/// at `L` or over, an arc that reaches `L/2` out is no longer than `πL/6`, so
/// from the radius `R` at `p` the bend stays at `R − πkL/4` or over, which is
/// `L` at `L = R/(1 + πk/4)`.
pub fn bend_radius_about<T: Real>(frame: &Frame<T>, section: SectionAxes<T>, p: Point3<T>) -> T {
    let wall = Surface::EllipticCylinder {
        frame: *frame,
        section,
    };
    let here = T::one() / crate::implicit_max_normal_curvature(&wall, p);
    let (long, short) = (section.greatest(), section.least());
    let k = long / short - short / long;
    (here / (T::one() + k * T::from_f64(core::f64::consts::FRAC_PI_4))).max(section.sharpest())
}

/// **The wall's point about `length` round the section from its point `p`,
/// the way that the unit tangent `toward` runs**: the arc that the
/// section's speed at `p` covers. For a length up to half the section's
/// sharpest radius of curvature ([`SectionAxes::sharpest`]) that speed grows
/// by an eighth at most over the arc, so the chord to it is under `9/8` of
/// the length.
pub fn round_section<T: Real>(
    frame: &Frame<T>,
    section: SectionAxes<T>,
    p: Point3<T>,
    (toward, length): (Vec3<T>, T),
) -> Point3<T> {
    let (a, b) = (section.semi_u(), section.semi_v());
    let (x, y) = section.unit_of(frame, p - frame.origin());
    let speed = toward.dot(frame.v_ref() * (b * x) - frame.u_ref() * (a * y));
    let turn = length / speed;
    // The step as a difference, which the coordinates' size is not in.
    let (sin, sink) = (
        turn.sin(),
        (turn * T::from_f64(0.5)).sin().powi(2) * T::from_f64(2.0),
    );
    p - frame.u_ref() * (a * (x * sink + y * sin)) + frame.v_ref() * (b * (x * sin - y * sink))
}

/// **The depth inside an elliptic wall to which [`nearest`] finds the nearest
/// point to rounding**: half the radius that the section bends at at its
/// sharpest, which is the least distance from the wall to its medial axis.
/// The moves slow down toward the axis. On a section twenty times as long as
/// it is wide the distance is right to 1e-10 at 0.8 of that radius, and to a
/// hundredth of it at 0.95.
pub fn found_within<T: Real>(section: SectionAxes<T>) -> T {
    section.sharpest() * T::from_f64(0.5)
}

/// How many times [`nearest`] moves its wall point. Within the depth
/// [`found_within`] each move takes the miss to about its cube, and three
/// leave rounding; a move more or fewer costs no enclosure its truth, only its
/// width.
// work-bound: unspendable — always run in full: a move more or fewer costs an enclosure width alone
const NEAREST_MOVES: usize = 4;

/// **What the wall has nearest a point** ([`Nearest`]), its signed distance
/// positive outside.
///
/// The nearest point is a root of a quartic and is not solved for. It is
/// moved to from the wall point on the axis's own ray, each time along the
/// circle that the section bends as there, to the foot on that circle.
/// Whatever wall point `e` that ends at, `|q − e|` is no less than the
/// distance and [`crate::implicit::elliptic_distance_floor`] no more, so at
/// an enclosure the distance is their hull. A move that is undefined
/// somewhere in the enclosure is not made, which leaves the last wall point
/// good. At a point scalar the distance is `q − e` along the normal, which
/// is the distance to rounding for a point no deeper inside than
/// [`found_within`], and for one as near outside. Farther off either way `e`
/// may not be the nearest, so `|q − e|` is only the greater length, and the
/// lesser is the floor.
///
/// On the axis no ray names a side, so the wall point and the normal are
/// poison. The distance is there the floor, which is the shorter semi-axis,
/// and at an enclosure the hull of the floor and the point's ray with the
/// longer semi-axis, which no wall point is beyond.
pub(crate) fn nearest<T: Decide>(
    frame: &Frame<T>,
    section: SectionAxes<T>,
    q: Point3<T>,
) -> Nearest<T> {
    let (a, b) = (section.semi_u(), section.semi_v());
    let from = q - frame.origin();
    let (x, y) = (from.dot(frame.u_ref()), from.dot(frame.v_ref()));
    let divides = |by: T| (T::one() / by).is_bounded();
    // A wall point as its direction in the section's unit coordinates, and
    // whether it is one all over an enclosure.
    let unit = |(s, t): (T, T)| {
        let len = (s.powi(2) + t.powi(2)).sqrt();
        ((s / len, t / len), divides(len))
    };
    let normal = |(s, t): (T, T)| {
        let (n, m) = (s / a, t / b);
        let len = (n.powi(2) + m.powi(2)).sqrt();
        ((n / len, m / len), len)
    };
    let (mut at, off_axis) = unit((x / a, y / b));
    for _ in 0..NEAREST_MOVES {
        let ((n, m), len) = normal(at);
        let bend = (a * b).powi(2) * len.powi(3);
        // From the wall point to the point, along the normal and the
        // tangent `(−m, n)`.
        let (dx, dy) = (x - at.0 * a, y - at.1 * b);
        let (out, along) = (dx * n + dy * m, dy * n - dx * m);
        let step = bend * along / (bend + out);
        let (next, is_one) = unit((at.0 - m * step / a, at.1 + n * step / b));
        if !(divides(bend + out) && is_one && divides(normal(next).1)) {
            break;
        }
        at = next;
    }
    let ((n, m), _) = normal(at);
    let (dx, dy) = (x - at.0 * a, y - at.1 * b);
    let foot = q - (frame.u_ref() * dx + frame.v_ref() * dy);
    let far = if off_axis {
        (dx.powi(2) + dy.powi(2)).sqrt()
    } else {
        (x.powi(2) + y.powi(2)).sqrt() + a.max(b)
    };
    let side = (x / a).powi(2) + (y / b).powi(2) - T::one();
    let signed = |miss: T| side.select_le_zero(-miss, miss);
    let floor = crate::implicit::elliptic_distance_floor(*frame, section, q);
    let held = signed(floor).enclosure_hull(signed(far.max(floor)));
    let least = if !held.is_poison() {
        held
    } else if off_axis {
        // Past the depth that the wall point is found to, it may be far from
        // the nearest and its normal may face away from the point: the side is
        // the wall form's and the length its floor.
        let past = dx.powi(2) + dy.powi(2) - found_within(section).powi(2);
        past.select_le_zero(dx * n + dy * m, signed(floor))
    } else {
        signed(floor)
    };
    Nearest {
        least,
        most: far.max(floor),
        foot,
        normal: frame.u_ref() * n + frame.v_ref() * m,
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
    let range = wall.distances(conic_form(carrier.conic()?, frame, section));
    let round = RoundWall::elliptic(*frame, section);
    Some(cut_to(
        range,
        crate::pcurve_cache::conic_miss(carrier, &round)?,
    ))
}

/// The range of `Q` (module docs) along a conic over its whole turn.
pub(crate) fn conic_form<T: Real>(
    conic: &dyn geom::Conic<T>,
    frame: &Frame<T>,
    section: SectionAxes<T>,
) -> (T, T) {
    let position = conic.position();
    let square = |axis, semi_axis| {
        position
            .height(frame.origin(), axis)
            .divided(semi_axis)
            .square()
    };
    let (x, y) = (
        square(frame.u_ref(), section.semi_u()),
        square(frame.v_ref(), section.semi_v()),
    );
    x.sum(&y).shifted(-T::one()).range_over_turn()
}

/// **What a plane that leaves the axis cuts from a cylinder's wall** of the
/// semi-axes `(a, b)`: the centre, and the wall's two semi-axes carried along
/// its rulings into the plane, a conjugate pair, so that the point at the
/// chart angle `u` is `centre + A·cos u + B·sin u`. The plane is square to `n`,
/// and `gap` the signed distance along it from the plane to the axis point `o`.
///
/// **The caller has first decided that the axis leaves the plane.** Every
/// number here is a quotient by `n·axis`. Where the plane runs along the wall
/// that is nothing, or a rounding of nothing, and so is what it gives.
pub fn oblique_section<T: Real>(
    frame: &Frame<T>,
    (a, b): (T, T),
    n: Vec3<T>,
    (o, gap): (Point3<T>, T),
) -> (Point3<T>, [Vec3<T>; 2]) {
    let (e_u, e_v, axis) = (frame.u_ref(), frame.v_ref(), frame.axis_unit().get());
    let (p, r) = (a * e_u.dot(n), b * e_v.dot(n));
    let c = axis.dot(n);
    (
        o - axis * (gap / c),
        [e_u * a - axis * (p / c), e_v * b - axis * (r / c)],
    )
}

/// **What a plane cuts from an elliptic cylinder**.
#[derive(Clone, Debug)]
pub enum PlaneEllipticSection<T: Real> {
    /// The axis leaves the plane: the section ellipse, held on its arc
    /// level with the reach's pivot, as a round wall's is
    /// ([`crate::plane_cylinder_section`]), and wound about the plane's
    /// normal, its first semi-axis along the principal direction nearest
    /// the wall's own `u_ref` through the cut.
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
/// `A·cos θ + B·sin θ` and `B·cos θ − A·sin θ`. Whether the section is
/// round is read before `θ` is, off the semi-axes' sum and difference
/// alone, and a round one takes its frame along `A`: its `θ` is the angle
/// of a zero vector, which an enclosure scalar cannot read. Where the
/// section is nearly round `θ` means little, and any `θ` gives the same
/// curve to the pair's own rounding, since turning a conjugate pair only
/// moves the parameter; at an enclosure scalar its width there widens the
/// ellipse's, whose certificate then refuses.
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
    let (centre, [semi_a, semi_b]) = oblique_section(&frame, (a, b), n, (o, pivot.gap_signed));
    let two = T::from_f64(2.0);
    let PrincipalAxes {
        apart,
        skew,
        sum,
        difference,
    } = PrincipalAxes::of([semi_a, semi_b]);
    let round = closed_form_shown(
        SectionPoseRead::PlaneEllipticRound,
        Margin::of(difference),
        band,
    )
    .map_err(SectionError::undecided)?;
    let section = match round {
        Some(margin) => PlaneEllipticSection::Circle(geom_core::scalar_map::resting_on(
            &Curve3::Circle(geom::Circle::new(
                section_frame(centre, n, semi_a),
                section_size(sum / two, "nearly round section's radius")?,
            )),
            margin,
        )),
        None => {
            let theta = principal_turn(apart, skew);
            let (sin, cos) = theta.sin_cos();
            // The longer semi-axis off the sum and the difference, and the
            // other off the section's area, `ab/|c|` of a turn: at a plane
            // nearly along the wall it is the difference of two long
            // vectors.
            let long = (sum + difference) / two;
            let short = a * b / (c.abs() * long);
            let nearer_long = T::zero() - apart;
            let x = nearer_long.select_le_zero(long, short);
            let y = nearer_long.select_le_zero(short, long);
            // Held on its arc, at the wall's point at the chart angle `u`.
            // At a plane along the wall that is the point level with the
            // pivot, as the round wall's section is held, since the centre
            // is `1/|c|` away. Past thirty degrees off it, it is the seam's
            // own vertex, `u = θ`: the centre is near, and square to the
            // wall no ruling is the farthest along `n`.
            let ((c0, s0), level) = held_level(pivot.gap_signed, support, c);
            let steep =
                |along: T, across: T| (c.abs() - T::from_f64(0.5)).select_le_zero(along, across);
            let cos_u = steep((p * c0 - r * s0) / support, cos);
            let sin_u = steep((r * c0 + p * s0) / support, sin);
            let step = steep(
                level,
                T::zero() - (pivot.gap_signed + p * cos + r * sin) / c,
            );
            let anchor = o + e_u * (a * cos_u) + e_v * (b * sin_u) + axis.get() * step;
            // Its anomaly is `u − θ`, which runs about the plane's normal
            // where the axis does, and against it where the normal is
            // turned away.
            // copysign-mint: asked — the sense of the wall's chart angle about the plane's normal
            let phase = (
                steep(cos_u * cos + sin_u * sin, T::one()),
                steep((sin_u * cos - cos_u * sin) * c.unit_sign(), T::zero()),
            );
            // The first principal direction. The two vectors of the pair can
            // each be as long as the section and nearly along each other:
            // the longer principal direction is then their sum, and the
            // shorter a small difference, which keeps few of its figures. So
            // the longer is formed from the pair, and where the first is the
            // shorter it is read square to it in the plane. Where the pair is
            // equally long the choice turns over, and `θ` jumps with it. The
            // two readings are one direction, so there either serves.
            let own = semi_a * cos + semi_b * sin;
            // copysign-mint: asked — the sense of the wall's chart angle about the plane's normal
            let square = (semi_b * cos - semi_a * sin).cross(n) * c.unit_sign();
            let first = Vec3::select(nearer_long, own, square);
            PlaneEllipticSection::Ellipse(Curve3::ellipse_anchored_at(
                anchor,
                n,
                first,
                (
                    section_size(x, "elliptic section's first semi-axis")?,
                    section_size(y, "elliptic section's second semi-axis")?,
                ),
                phase,
            )?)
        }
    };
    Ok((section, None))
}

/// **How far a conjugate pair `(A, B)` is from its conic's principal axes**.
struct PrincipalAxes<T> {
    /// `|A|² − |B|²`.
    apart: T,
    /// `2A·B`.
    skew: T,
    /// The semi-axes' sum.
    sum: T,
    /// Their difference, not negative.
    difference: T,
}

impl<T: Real> PrincipalAxes<T> {
    /// The semi-axes `x ≥ y` by their sum and their difference,
    /// `(x ± y)² = |A|² + |B|² ± 2|A × B|`, the difference off
    /// `x² − y² = √((|A|² − |B|²)² + (2A·B)²)`: neither asks a direction,
    /// which a round section has none of.
    fn of([a, b]: [Vec3<T>; 2]) -> Self {
        let two = T::from_f64(2.0);
        let (aa, bb) = (a.norm_squared(), b.norm_squared());
        let (apart, skew) = (aa - bb, two * a.dot(b));
        let sum = (aa + bb + two * a.cross(b).norm()).sqrt();
        Self {
            apart,
            skew,
            sum,
            difference: (apart.powi(2) + skew.powi(2)).sqrt() / sum,
        }
    }
}

/// **The turn `θ` to the principal pair `A·cos θ + B·sin θ` and
/// `B·cos θ − A·sin θ`**, `|θ| ≤ π/4`: the pair nearest `(A, B)` itself.
fn principal_turn<T: Real>(apart: T, skew: T) -> T {
    // copysign-mint: asked — the lesser of the two turns to the principal pair
    // atan2: turn — twice the first principal direction's angle from `A`
    (skew * apart.unit_sign()).atan2(apart.abs()) / T::from_f64(2.0)
}

/// **The conic `centre + A·cos t + B·sin t` of a conjugate pair**, its
/// parameter that `t`: an ellipse held at its point `centre + A`, or, where
/// `SectionPoseRead::PlaneEllipticRound` reads its semi-axes equal, the circle of
/// their mean radius with its reference along `A`. Wound about `A × B`, which
/// the caller has decided is no zero vector.
///
/// # Errors
///
/// [`SectionError`]: the shape's row in band, or a carrier that refuses.
pub(crate) fn conjugate_conic<T: Decide>(
    centre: Point3<T>,
    [a, b]: [Vec3<T>; 2],
    band: Band,
) -> Result<Curve3<T>, SectionError> {
    let two = T::from_f64(2.0);
    let across = a.cross(b);
    let PrincipalAxes {
        apart,
        skew,
        sum,
        difference,
    } = PrincipalAxes::of([a, b]);
    if let Some(margin) = closed_form_shown(
        SectionPoseRead::PlaneEllipticRound,
        Margin::of(difference),
        band,
    )
    .map_err(SectionError::undecided)?
    {
        let circle = geom::Circle::new(
            section_frame(centre, across.normalize(), a),
            section_size(sum / two, "nearly round section's radius")?,
        );
        return Ok(geom_core::scalar_map::resting_on(
            &Curve3::Circle(circle),
            margin,
        ));
    }
    let (sin, cos) = principal_turn(apart, skew).sin_cos();
    let long = (sum + difference) / two;
    let short = across.norm() / long;
    let nearer_long = T::zero() - apart;
    Ok(Curve3::ellipse_anchored_at(
        centre + a,
        across,
        a * cos + b * sin,
        (
            section_size(
                nearer_long.select_le_zero(long, short),
                "elliptic section's first semi-axis",
            )?,
            section_size(
                nearer_long.select_le_zero(short, long),
                "elliptic section's second semi-axis",
            )?,
        ),
        (cos, T::zero() - sin),
    )?)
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
/// so the circular wall's radius is the longer semi-axis
/// ([`Self::of`]; [`Self::shrunk`] is the same map to the shorter).
///
/// An elliptic wall's image stands on the world's axes, in the
/// coordinates of the wall's own frame: stretched where it stands, the
/// rounding of the coordinate that grows would enter the other two.
///
/// The map keeps the chart: `(u, v)` names one point and its image. It
/// keeps incidence, which side of a curve a point is on, rulings and plane
/// sections, and neither distance nor angle. The inverse of [`Self::of`]
/// shrinks, so **no distance is longer on the wall than on that image**, and may be shorter by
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
        Self::at(surface, SectionAxes::greatest_radius)
    }

    /// **The image at the section's shorter semi-axis**, the wall's longer
    /// one shrunk to it: no distance is longer on the image than on the
    /// wall, so a reading decided off zero there is decided on the wall.
    /// It may be shorter by the ratio of the semi-axes, so a zero there
    /// says nothing of the wall. `None` off a cylinder of either kind.
    pub fn shrunk(surface: &Surface<T>) -> Option<Self> {
        Self::at(surface, SectionAxes::least_radius)
    }

    /// The image whose radius is the semi-axis that `size` picks.
    fn at(
        surface: &Surface<T>,
        size: impl FnOnce(SectionAxes<T>) -> geom::Radius<T>,
    ) -> Option<Self> {
        match *surface {
            Surface::Cylinder { frame, radius } => Some(Self {
                frame,
                radius: radius.get(),
                stretch: None,
                size: radius,
            }),
            Surface::EllipticCylinder { frame, section } => {
                Some(Self::elliptic_at(frame, section, size(section)))
            }
            _ => None,
        }
    }

    /// An elliptic cylinder's.
    fn elliptic(own: Frame<T>, section: SectionAxes<T>) -> Self {
        Self::elliptic_at(own, section, section.greatest_radius())
    }

    /// An elliptic cylinder's at the semi-axis `size`.
    fn elliptic_at(own: Frame<T>, section: SectionAxes<T>, size: geom::Radius<T>) -> Self {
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

    /// **The most that a unit of a radial miss on the image is on the wall
    /// itself**, over the points of the hull of `points`, their images off
    /// the axis: at a point of radial direction `(cos θ, sin θ)` it is
    /// `√((cos θ/k_u)² + (sin θ/k_v)²)`, `k` the factors the section grew by.
    ///
    /// A point's foot on the image is along its radius, and that foot's own
    /// point is the wall's on the ray from the axis, so a miss read on the
    /// image over a stretch of a curve, times this over the stretch, bounds
    /// the curve's distance from the wall there. It is `1` where the stretch
    /// meets the longer semi-axis and falls to the ratio of the semi-axes at
    /// the shorter: along the flat side of a slender section, where most of
    /// its curves lie, a miss on the image is that much shorter on the wall.
    ///
    /// It is read off the hull's box: the least offset along each axis over
    /// the greatest radius is the least that each component of a direction
    /// is, and only the shrunk one enters.
    pub fn own_share(&self, points: impl IntoIterator<Item = Vec3<T>>) -> T {
        self.stretch
            .map_or_else(T::one, |s| share_of(s.along, points))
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

    /// The origin and the three vectors whose dot products with a point's
    /// offset from it are the coordinates of the point's image in the
    /// image's own frame: `None` on a round wall, whose frame they are.
    pub(crate) fn axes(&self) -> Option<(Point3<T>, [Vec3<T>; 3])> {
        self.stretch.map(|Stretch { own, along }| {
            let axes = [own.u_ref() * along.0, own.v_ref() * along.1, own.axis()];
            (own.origin(), axes)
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

/// [`RoundWall::own_share`] on a section grown by `along`.
pub(crate) fn share_of<T: Real>(along: (T, T), points: impl IntoIterator<Item = Vec3<T>>) -> T {
    let mut hull: Option<[T; 5]> = None;
    for w in points {
        let far = w.x.powi(2) + w.y.powi(2);
        hull = Some(
            hull.map_or([w.x, w.x, w.y, w.y, far], |[x0, x1, y0, y1, r]| {
                [
                    x0.min(w.x),
                    x1.max(w.x),
                    y0.min(w.y),
                    y1.max(w.y),
                    r.max(far),
                ]
            }),
        );
    }
    let Some([x0, x1, y0, y1, far]) = hull else {
        return T::one();
    };
    let least = |lo: T, hi: T| lo.max(-hi).max(T::zero()).powi(2) / far;
    let lost = |k: T| T::one() - T::one() / k.powi(2);
    (T::one() - lost(along.0) * least(x0, x1) - lost(along.1) * least(y0, y1))
        .max(T::zero())
        .sqrt()
}

impl<T: Decide> RoundWall<T> {
    /// **A curve of the wall, mapped**, each point at its own parameter: a
    /// ruling to a ruling, and a plane section to the section of the image
    /// plane, held as the circular cylinder's own section is
    /// ([`crate::plane_cylinder_section`]): the circle where its plane
    /// reads square to the axis (`SectionPoseRead::PlaneCylinderRim`), else
    /// the ellipse, whose principal axes the tilt gives and no difference of
    /// semi-axes. A spline goes to the spline of its controls' images, the
    /// map being affine. `None` for a curve this map has no image for (a
    /// spiric, a periodic spline), or a section whose image refuses.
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
        if let Curve3::Nurbs(net) = curve {
            return Some(Curve3::Nurbs(std::sync::Arc::new(
                net.map_points(|p| self.point(p)),
            )));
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
