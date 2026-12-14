//! **The consumed extent** — where a carrier verdict is consumed, and
//! the lever arm it gives an angular datum (D4 ¶1: an angle means the
//! displacement it induces at the extent over which the decision is
//! consumed): a ball enclosing the consumed points ([`ExtentBall`]), and
//! what a section classifier reads its axis rows across ([`Reach`]).
//!
//! A ladder that pins a carrier's position at a PIVOT and its
//! direction by an angle reads a relative tilt θ as a displacement of
//! at most `θ · |x − pivot|` at a consumed point `x`, ON TOP OF what
//! the position datum reads at the pivot. [`ExtentBall::lever_from`] is
//! the supremum of `|x − pivot|` over the ball, so the displacement at
//! every point the ball covers is at most the position datum plus the
//! tilt levered there: a reader that bridges a residue decides that
//! SUM, never the two terms one at a time (each just inside the band
//! would sum to nearly twice it). The section rows that serve a verdict
//! beside such a datum read that sum on each verdict's own side
//! (`decide_across` in `geom_core::k_stats`): `pc_parallel_gap`,
//! `cc_coaxial`, `cc_parallel_gap`, `tangent_locus_internal_gap`,
//! `coc_coaxial`, `pt_spiric_two_ovals` (`geom::spiric_regime`), `pt_cap_gap` and
//! `pn_apex_section`. The tightest lever reads the position
//! datum at the pivot nearest the ball's centre ([`ExtentBall::foot_on`]
//! for an axis), where the lever is little more than the ball's radius.
//!
//! An extent that UNDER-states the consumed region makes a tilt read
//! smaller than it is, which is the wrong-answer direction, so every
//! constructor here encloses the region it is handed. A ball says
//! nothing about where the consumed region actually reaches, so a
//! displacement read at its far side is an upper bound only, never
//! evidence that a consumed point stands that far off.
//!
//! **An OVER-stated extent is not safe either**, and that is what
//! [`Reach`] is for. On a one-sided row a lever past the consumed
//! extent only escalates more. On a two-sided row whose definite side
//! is a SERVED class (a tilt that names an ellipse, a sine that names
//! crossing axes) it decides a reading that is in the band at the
//! consumed extent, and serves a class the arm cannot tell from its
//! neighbour. The rule the section classifiers' callers hold: **a lever
//! is never shorter than the region it consumes, and no longer than the
//! caller's own measure of that region from the point it is read at.**
//! No ball chosen around the consumed region is a lever. An edge is
//! held as its region, its cover over its span ([`Reach::Region`]), and
//! levered by the cover's far distance ([`Reach::lever_from`]) from the
//! middle of its window along the axis read ([`Reach::foot_on`]), a
//! pivot derived from the region and never chosen per kind; a face is
//! levered at its own cover (`topo`'s `face_cover`), which holds what
//! bulges past its boundary. A germ frame handed without its faces
//! ([`Reach::of_frame`]) is levered at its wall's radius, which a pair
//! of lines floors ([`Reach::lever_between`]).
//! A plane×cylinder face's caller ([`Reach::Face`]) hands what it
//! measured of the face from `at`: how far it reaches either way along
//! the axis ([`Reach::range_along`] of each boundary span) and how far
//! it reaches at all. The plane×cylinder row reads them at the RULINGS'
//! HINGE, the point a face lever is read from: the axial reach from the
//! hinge's station (`hinge_lever`), and the reach across the
//! wall from the hinge, `at`'s own offset from it included
//! (`turn_lever`). The classifier adds no length of its own.
//! A plane×cone caller hands the same measures against the cone's axis,
//! read at the apex: the face's farthest distance from `at` is its
//! lever, and its window along the axis ([`Reach::range_along`]) bounds
//! how near the apex, and on which nappe, a consumed point stands.
//!
//! The tangent-locus witness reads a ball, [`Reach::Ball`]: the one its
//! callers, the carrier doors, hand it.
//!
//! Everything is comparison-free: `max` and `min` are the [`Real`]
//! lattice operations.

use geom::cover::{Around, BoxAxes, Core, Cover, ParamWindow, Pieced, Site, Uncovered};
use geom::{Conic, Curve3, Line};
use geom_core::UnitVec3;
use geom_core::spline::SpanLocate;
use geom_core::{CertifiedBounds, Lever, Point3, Real, Vec3, is_finite_length, poison};

/// **The farthest of the consumed `points` from `at`**: the largest
/// `|p − at|`, read as the root of the largest square (`norm_squared`
/// squares each coordinate, which an enclosure never reads below zero).
/// Zero for no points.
pub fn points_lever_from<T: Real>(
    at: Point3<T>,
    points: impl IntoIterator<Item = Point3<T>>,
) -> Lever<T> {
    let far = points
        .into_iter()
        .fold(T::zero(), |far, p| far.max((p - at).norm_squared()));
    Lever::of_consumed_extent(far.sqrt())
}

/// **The farthest two of the consumed `points` stand apart**: their
/// diameter ([`farthest_pair`]), zero for fewer than two.
pub fn points_diameter<T: Real>(points: &[Point3<T>]) -> Lever<T> {
    Lever::of_consumed_extent(farthest_pair(points))
}

/// **The farthest two points of the region `cover` holds stand apart,
/// from above**: the diagonal of the cover's box along the world axes
/// ([`Cover::box_in`]), which holds the region. The lever of a tilt
/// between two directions over the whole region, from any pivot in it.
#[must_use]
pub fn cover_diameter<T: Real>(cover: &Cover<T>) -> Lever<T> {
    let (lo, hi) = cover.box_in(&BoxAxes::World);
    Lever::of_consumed_extent((hi - lo).norm())
}

/// **What a stored datum's kind forgets**: the orbit its symmetry lets
/// the datum slide along without moving the carrier ([`anchored_at`]).
#[derive(Clone, Copy, Debug)]
pub enum Forgets<T: Real> {
    /// A point of a plane, anywhere in the plane of this normal.
    Plane(Vec3<T>),
    /// A point of an axis, anywhere along this direction.
    Axis(UnitVec3<T>),
}

/// **A datum re-anchored within an extent**: `datum` slid along the
/// orbit its kind forgets ([`Forgets`]) to the point of it nearest `at`
/// — a plane's origin to `at`'s foot on the plane, an axis point to
/// `at`'s foot on the axis. The carrier is unmoved; what moves is where
/// a reading that consumes the datum takes it from, so a reading over a
/// face or a verdict over an extent levers nothing past that extent
/// (`[tolerance.epsilon]`). The one re-anchoring: the coincidence
/// verdict passes the extent's centre, a face's measure a point of the
/// face ([`surface_anchored_at`]).
#[must_use]
pub fn anchored_at<T: Real>(datum: Point3<T>, forgets: Forgets<T>, at: Point3<T>) -> Point3<T> {
    match forgets {
        Forgets::Plane(normal) => at - normal * ((at - datum).dot(normal) / normal.norm_squared()),
        Forgets::Axis(dir) => Line { origin: datum, dir }.foot(at),
    }
}

/// **The door through which the slide reads its anchor's place**
/// ([`surface_anchored_at`], its one reader): a value's bracket, and the
/// step from a place back to the scalar. Its fields are private, so
/// nothing outside this module reads a bracket or steps a place through
/// it, and its one constructor is bounded on [`CertifiedBounds`], so a
/// scalar that carries a tangent has no value of it. Each scalar's
/// at-rest policy says whether it supplies one (`topo::AtRestPolicy::
/// anchor_place`); the `Bounds` ledger's `anchor_place` entry
/// (`geom_core::real::bounds_allowlist`) says why the read is needed and
/// what holds it to this one use. The constructor and the slide are
/// `clippy.toml` `disallowed-methods`: a production site says why in an
/// `#[expect]`, and the lint job's unforced gating clippy reds a use in a
/// scope with no such expect of its own. It does not see a use under an
/// expect written for another listed path, an arm under
/// `cfg(not(feature = …))`, or examples and `demos/tour`, which deny
/// nothing.
///
/// No scalar that carries a tangent has a door, at any nesting:
///
/// ```compile_fail,E0599
/// let _ = geom_brep::AnchorPlace::<geom_core::Dual64>::new();
/// ```
///
/// ```compile_fail,E0599
/// let _ = geom_brep::AnchorPlace::<geom_core::DualInterval>::new();
/// ```
///
/// ```compile_fail,E0599
/// let _ = geom_brep::AnchorPlace::<geom_core::Sym<geom_core::Dual64>>::new();
/// ```
///
/// ```compile_fail,E0599
/// type S = geom_core::Sym<geom_core::Interval>;
/// let _ = geom_brep::AnchorPlace::<geom_core::Dual<S>>::new();
/// ```
///
/// and none is made from another's fields:
///
/// ```compile_fail,E0451
/// let door = geom_brep::AnchorPlace::<geom_core::Interval>::new();
/// let _ = geom_brep::AnchorPlace::<geom_core::Interval> { ..door };
/// ```
///
/// ```
/// let _ = geom_brep::AnchorPlace::<geom_core::Interval>::new();
/// let _ = geom_brep::AnchorPlace::<geom_core::Sym<geom_core::Interval>>::new();
/// ```
#[derive(Clone, Copy)]
pub struct AnchorPlace<T> {
    bracket: fn(T) -> Option<(f64, f64)>,
    step: fn(f64) -> T,
}

// No `Default`: it would be a second spelling of the one constructor,
// which `clippy.toml` lists by this name.
#[allow(clippy::new_without_default)]
impl<T: CertifiedBounds> AnchorPlace<T> {
    /// The door at a scalar that certifies its enclosures.
    #[must_use]
    pub fn new() -> Self {
        Self {
            bracket: T::certified_bracket,
            step: anchor_step::<T>,
        }
    }
}

impl<T> core::fmt::Debug for AnchorPlace<T> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str("AnchorPlace")
    }
}

/// **The step from the anchor's place to the scalar**, private to the
/// slide's door. At `Interval` the point `[x, x]`; at `Sym` its own
/// unknown, so nothing re-values a reading at a place chosen at the
/// nominal values (`geom::places`).
fn anchor_step<T: CertifiedBounds>(x: f64) -> T {
    // from_computed: place-step — geom_brep::extent::anchor_step, the step of the slide's own
    //   place (surface_anchored_at)
    T::from_computed(x)
}

/// **`surface` with each datum its kind forgets re-anchored at `at`**
/// ([`anchored_at`]): a plane's origin and a cylinder's axis origin.
/// Every other datum is intrinsic (a sphere's or a torus's centre, a
/// cone's apex) and stays, as does a spline's net.
///
/// Through `place`, `at` is read at a place of itself: each coordinate
/// whose bracket is a finite enclosure wider than a point is taken at
/// its middle, stepped back to the scalar. Any point's foot on the plane
/// is a point of the same plane, and any point's foot on the axis a
/// point of the same axis, so the carrier is the same set whichever
/// place of `at`'s enclosure anchors it, and `at`'s width would only
/// widen the anchored datum by its lever along the orbit. The place is
/// chosen and used here and nowhere else (`geom_core`'s README, DL5.2's
/// place row). With no door (a point scalar, a scalar that carries a
/// tangent), the anchor is `at` itself.
#[must_use]
pub fn surface_anchored_at<T: Real>(
    surface: &geom::Surface<T>,
    at: Point3<T>,
    place: Option<AnchorPlace<T>>,
) -> geom::Surface<T> {
    let at = match place {
        None => at,
        Some(place) => at.map(|x| match (place.bracket)(x) {
            Some((lo, hi)) if lo.is_finite() && hi.is_finite() && lo.to_bits() != hi.to_bits() => {
                (place.step)(geom_core::mid_param(lo, hi))
            }
            _ => x,
        }),
    };
    let mut out = surface.clone();
    match &mut out {
        geom::Surface::Plane { frame, .. } => {
            *frame = frame.with_origin(anchored_at(
                frame.origin(),
                Forgets::Plane(frame.axis()),
                at,
            ));
        }
        geom::Surface::Cylinder { frame, .. } => {
            *frame = frame.with_origin(anchored_at(
                frame.origin(),
                Forgets::Axis(frame.axis_unit()),
                at,
            ));
        }
        _ => {}
    }
    out
}

/// A closed ball `|x − center| ≤ radius` enclosing a consumed region
/// (module docs).
#[derive(Clone, Copy, Debug)]
pub struct ExtentBall<T: Real> {
    center: Point3<T>,
    radius: T,
}

impl<T: Real> ExtentBall<T> {
    /// The ball of `radius` about `center`, `radius` read off the
    /// geometry it encloses by the constructors here.
    #[must_use]
    fn new(center: Point3<T>, radius: T) -> Self {
        Self { center, radius }
    }

    /// This ball on the value channel ([`Real::without_tangent`] of its
    /// centre and radius), for a reading that decides there.
    #[must_use]
    pub fn without_tangent(self) -> ExtentBall<T::Value> {
        ExtentBall {
            center: self.center.map(Real::without_tangent),
            radius: self.radius.without_tangent(),
        }
    }

    /// **A ball no geometry is named for**: `radius` about `center`, a
    /// length a call site vouches for. Each reference is pinned with its
    /// reason by `scripts/gates/lever-sources.sh`, a list that only
    /// shrinks.
    #[doc(hidden)]
    #[must_use]
    pub fn unsourced(center: Point3<T>, radius: T) -> Self {
        Self::new(center, radius)
    }

    /// The single point `p`.
    #[must_use]
    pub fn point(p: Point3<T>) -> Self {
        Self::new(p, T::zero())
    }

    /// A ball enclosing every ball of `parts`: about the mean of their
    /// centres, reaching the far side of each. `None` for no parts.
    #[must_use]
    pub fn enclosing(parts: &[Self]) -> Option<Self> {
        let first = parts.first()?;
        let n = T::integer(parts.len());
        let sum = parts
            .iter()
            .fold(Vec3::new(T::zero(), T::zero(), T::zero()), |acc, b| {
                acc + (b.center - first.center)
            });
        let center = first.center + sum / n;
        let radius = parts
            .iter()
            .fold(T::zero(), |r, b| r.max(b.reach_from(center)));
        Some(Self::new(center, radius))
    }

    /// The ball's centre.
    #[must_use]
    pub fn center(self) -> Point3<T> {
        self.center
    }

    /// **The ball read through a rigid motion**: its centre mapped, its
    /// radius kept, since a rigid motion keeps every distance it bounds.
    #[must_use]
    pub fn moved(self, motion: &geom_core::RigidMotion<T>) -> Self {
        Self::new(motion.transform_point(self.center), self.radius)
    }

    /// The ball's radius: its lever from its own centre.
    #[must_use]
    pub fn radius(self) -> T {
        self.radius
    }

    /// The ball's radius as a lever: its reach from its own centre.
    #[must_use]
    pub fn lever(self) -> Lever<T> {
        Lever::of_consumed_extent(self.radius)
    }

    /// The farthest the ball reaches from `pivot`: the lever arm at
    /// which an angular datum pinned at `pivot` is metered.
    #[must_use]
    pub fn lever_from(self, pivot: Point3<T>) -> Lever<T> {
        Lever::of_consumed_extent(self.reach_from(pivot))
    }

    fn reach_from(self, pivot: Point3<T>) -> T {
        (pivot - self.center).norm() + self.radius
    }

    /// **How far `q` stands outside the ball**: its distance from the
    /// centre less the radius, negative inside. A definite positive
    /// reading puts `q` off every point the ball holds.
    #[must_use]
    pub fn stand_off(self, q: Point3<T>) -> T {
        (q - self.center).norm() - self.radius
    }

    /// **How far the ball reaches from `pivot` along `dir`**, either
    /// way: the centre's reading `(centre − pivot)·dir`, less and plus
    /// the radius times `|dir|`. Along a line's unit direction from its
    /// origin it is the run of the line's parameter that can reach the
    /// ball: no point of the line off it stands in the ball.
    /// ([`Reach::range_along`]'s ball.)
    #[must_use]
    pub fn range_along(self, pivot: Point3<T>, dir: Vec3<T>) -> (T, T) {
        let (c, r) = ((self.center - pivot).dot(dir), self.radius * dir.norm());
        (c - r, c + r)
    }

    /// **The farthest the ball reaches from either of two pivots**: the
    /// larger of its reaches from `p` and from `q`. A reading whose
    /// position datum is the two pivots' separation (two cones' apexes;
    /// a point of one axis and its foot on the other) and whose tilt
    /// turns either carrier about its own pivot levers here: a consumed
    /// point of either carrier stands no farther from that carrier's
    /// pivot.
    ///
    /// The LARGER, where [`Reach::lever_between`] takes the lesser of two
    /// feet's levers: here the reading bounds how far a point of EACH
    /// carrier is displaced, each about its own pivot, so the arm must
    /// reach from both; there one tilt between two lines is bounded
    /// twice over, once about each foot, and either bound alone holds.
    #[must_use]
    pub(crate) fn lever_from_either(self, p: Point3<T>, q: Point3<T>) -> Lever<T> {
        Lever::of_consumed_extent(self.reach_from(p).max(self.reach_from(q)))
    }

    /// **The farthest the ball reaches from `pivot` and from the plane
    /// through `p0` with unit normal `n`, summed**: the lever of a reading
    /// pivoted at both at once (a cone's generator at its apex and a
    /// plane at its point nearest the ball's centre).
    #[must_use]
    pub fn lever_from_point_and_plane(
        self,
        pivot: Point3<T>,
        (p0, n): (Point3<T>, Vec3<T>),
    ) -> Lever<T> {
        Lever::of_consumed_extent(
            (self.center - pivot).norm()
                + (self.center - p0).dot(n).abs()
                + self.radius
                + self.radius,
        )
    }

    /// **The section certificate's tilt lever about `pivot`**: the
    /// ball's farthest distance from it, doubled, so a tilt decided Zero
    /// there moves the partner by at most half the band across the ball
    /// and leaves the other half to an offset (`topo`'s
    /// `boolean::section_cert` module docs, the lever and its pivot).
    #[must_use]
    pub fn twice_lever_from(self, pivot: Point3<T>) -> Lever<T> {
        Lever::of_consumed_extent(self.reach_from(pivot) * T::from_f64(2.0))
    }

    /// **The ball's pivot on `axis`**: the point of the axis nearest its
    /// centre, which is the middle of the ball's window along the axis
    /// and where a tilt's lever from the axis is least. [`Reach::foot_on`]
    /// reads a ball here.
    #[must_use]
    pub fn foot_on(self, axis: Line<T>) -> Point3<T> {
        axis.foot(self.center)
    }

    /// The ball, if it reads: `None` where its centre or radius is
    /// poison or infinite (a box with no claim to make), whose lever
    /// would meter nothing.
    #[must_use]
    pub fn readable(self) -> Option<Self> {
        let c = self.center;
        [c.x, c.y, c.z, self.radius]
            .into_iter()
            .all(is_finite_length)
            .then_some(self)
    }

    /// The ball enclosing the box `[lo, hi]`: its centre, out to a
    /// corner.
    #[must_use]
    pub fn of_box(lo: Point3<T>, hi: Point3<T>) -> Self {
        let half = (hi - lo) * T::from_f64(0.5);
        Self::new(lo + half, half.norm())
    }

    /// **The box `[lo, hi]`'s diagonal**: the farthest two of its points
    /// stand apart, the diameter of [`Self::of_box`]'s ball.
    #[must_use]
    pub fn box_diagonal(lo: Point3<T>, hi: Point3<T>) -> Lever<T> {
        Lever::of_consumed_extent((hi - lo).norm())
    }

    /// **The ball about `at` holding a region**: out to `cover`'s far
    /// distance from `at` ([`Cover::distance_range`]). A region with no
    /// cover (`None`) reads the poison ball ([`Self::of_covered`]), which
    /// a reading levered at it escalates.
    #[must_use]
    pub fn of_cover_from(cover: Option<&Cover<T>>, at: Point3<T>) -> Self {
        cover.map_or_else(
            || Self::of_covered(None),
            |c| Self::new(at, c.distance_range(&Site::Point(at)).1),
        )
    }

    /// **The ball a cover names** ([`Cover::ball`]): it holds the
    /// cover's region, and so the entity the cover was read of.
    #[must_use]
    pub fn of_cover(cover: &Cover<T>) -> Self {
        let (center, radius) = cover.ball();
        Self::new(center, radius)
    }

    /// **The ball holding a region and every point within `tolerance`
    /// of it**: the cover's ball ([`Self::of_cover`]) widened by a
    /// geometric tolerance, such as the band a point of two regions'
    /// section is read within.
    #[must_use]
    pub fn of_cover_within(cover: &Cover<T>, tolerance: T) -> Self {
        let (center, radius) = cover.ball();
        Self::new(center, radius + tolerance)
    }

    /// **The ball an entity's cover reading names** ([`Self::of_cover`]
    /// of `covered`, a carrier's [`geom::Surface::cover`] or
    /// [`Curve3::cover`], an edge's or a face's): poison where the entity
    /// has no cover (`None`), which a reading levered at it escalates.
    /// The one spelling of a ball with no cover.
    #[must_use]
    pub fn of_covered(covered: Option<&Cover<T>>) -> Self {
        covered.map_or_else(
            || {
                let p = poison();
                Self::new(Point3::new(p, p, p), p)
            },
            Self::of_cover,
        )
    }

    /// **A fixture's ball**: `radius` about `center`, a test's stated
    /// region with no geometry behind it. Counted by
    /// `scripts/gates/lever-sources.sh`; production builds a ball only
    /// from the geometry it holds.
    #[cfg(any(test, feature = "test-support"))]
    #[must_use]
    pub fn fixture(center: Point3<T>, radius: T) -> Self {
        Self::new(center, radius)
    }

    /// **The ball holding two cylinders' crossing, with the common
    /// perpendicular it is read off**: the meet of two walls about the
    /// axes `l1` and `l2` (each direction unit), decided to cross, with
    /// radii `r₁` and `r₂`. With the axes' sine `sin` and their common
    /// perpendicular `gap` long from `foot` along the unit `normal`
    /// ([`Reach::common_perpendicular`], read at `reach`'s pivots), a
    /// point within `r₁` of the first axis and `r₂` of the second stands
    /// within `(r₁ + r₂)/sin` of the perpendicular's midpoint across it,
    /// and within `min r + |gap|/2` along it.
    #[must_use]
    pub(crate) fn of_crossing_cylinders(
        [l1, l2]: [Line<T>; 2],
        [r1, r2]: [T; 2],
        reach: &Reach<T>,
    ) -> (CommonPerpendicular<T>, Self) {
        let perpendicular = reach.common_perpendicular(l1, l2);
        let CommonPerpendicular {
            foot,
            normal,
            sin,
            gap,
        } = perpendicular;
        let half = T::from_f64(0.5);
        let across = (r1 + r2) / sin;
        let along = r1.min(r2) + gap.abs() * half;
        let ball = Self::new(
            foot + normal * (gap * half),
            (across.powi(2) + along.powi(2)).sqrt(),
        );
        (perpendicular, ball)
    }
}

/// **A cone's reach along its generators**
/// ([`Reach::generator_lever`]).
#[derive(Clone, Copy, Debug)]
pub(crate) struct GeneratorReach<T: Real> {
    /// The reach's window along the cone's axis from its apex.
    pub(crate) window: (T, T),
    /// The half-angle's sine and cosine.
    pub(crate) sin_cos: (T, T),
    /// The farthest a consumed point stands from the apex along a
    /// generator.
    pub(crate) lever: Lever<T>,
}

/// **Two crossing lines' common perpendicular**
/// ([`Reach::common_perpendicular`]).
#[derive(Clone, Copy, Debug)]
pub(crate) struct CommonPerpendicular<T: Real> {
    /// The perpendicular's foot on the first line.
    pub(crate) foot: Point3<T>,
    /// Its unit direction, `a₁ × a₂` normalized.
    pub(crate) normal: Vec3<T>,
    /// The lines' sine, `|a₁ × a₂|`.
    pub(crate) sin: T,
    /// Its signed length along `normal`, from the first line to the
    /// second.
    pub(crate) gap: T,
}

impl ExtentBall<f64> {
    /// **The ball's diameter, read on the `Interval` lane**: the farthest
    /// two of its points stand apart, entering as a certified value.
    #[must_use]
    pub fn certified_diameter(self) -> Lever<geom_core::Interval> {
        Lever::of_consumed_extent(geom_core::Interval::from_certified(self.radius * 2.0))
    }
}

/// **The farthest an arc of `carrier` over `[t0, t1]` stands from
/// `pivot`**: its cover's far distance ([`Cover::distance_range`]),
/// poison where the carrier has no cover over the span.
fn cover_far<T: SpanLocate>(carrier: &Curve3<T>, (t0, t1): (T, T), pivot: Point3<T>) -> T {
    carrier
        .cover_over(ParamWindow::new(t0, t1))
        .map_or_else(|_| poison(), |c| c.distance_range(&Site::Point(pivot)).1)
}

/// How many pieces an edge's span is cut into where its extent is read
/// from points of it ([`edge_extent_inf`]'s sampled pairs, the
/// Lipschitz arms of [`edge_extent_sup`], and the samples' reach from
/// below of [`edge_reach_bounds`]).
const EXTENT_PIECES: u32 = 16;

/// How many pieces [`edge_extent_sup`]'s ellipse arm reads the arc over,
/// each from its middle ([`cover_far`] twice per piece).
const ELLIPSE_PIECES: u32 = 16;

/// The farthest distance between two of `points` (zero for fewer than
/// two). The one spelling of a point set's diameter: a control net's
/// (whose hull holds a positive-weight carrier) or a schedule's.
pub(crate) fn farthest_pair<T: Real>(points: &[Point3<T>]) -> T {
    points.iter().enumerate().fold(T::zero(), |far, (i, a)| {
        points[i + 1..]
            .iter()
            .fold(far, |far, b| far.max((*a - *b).norm()))
    })
}

/// The carrier's points at `t₀ + k·(t₁ − t₀)/n`, `k = 0..=n`, the ends
/// exact.
fn schedule<T: SpanLocate>(carrier: &Curve3<T>, (t0, t1): (T, T), n: u32) -> Vec<Point3<T>> {
    let step = (t1 - t0) / T::integer(n);
    (0..=n)
        .map(|k| match k {
            0 => carrier.eval(t0),
            k if k == n => carrier.eval(t1),
            k => carrier.eval(t0 + step * T::integer(k)),
        })
        .collect()
}

/// A certified upper bound on `|C′(t)|` over the whole carrier, in
/// metres per parameter: a line's `|dir|`, a circle's radius, an
/// ellipse's larger semi-axis, a spiric's rate bound over its period
/// ([`geom::curves::spiric_rate_bounds`], `ρ ∈ [R − r, R + r]`, the sine
/// held to 1), a spline's [`geom::NurbsCurve3::speed_upper_bound`].
///
/// Each is the closed-form bound in the scalar's own arithmetic
/// (`[simple.conditioned]`): the real bound computed as if exact at
/// `f64`, an enclosure of it at `Interval`. Nothing is charged for
/// rounding.
fn speed_sup<T: SpanLocate>(carrier: &Curve3<T>) -> T {
    match carrier {
        Curve3::Line(geom::Line { dir, .. }) => dir.get().norm(),
        Curve3::Circle(_) | Curve3::Ellipse(_) => match carrier.conic() {
            Some(k) => k.speed_hi(),
            None => unreachable!("a circle or an ellipse is a conic"),
        },
        Curve3::Spiric { ring, offset, .. } => {
            let major_radius = ring.major_radius();
            let minor_radius = ring.minor_radius();
            let (big, r) = (major_radius.abs(), minor_radius.abs());
            geom::curves::spiric_rate_bounds(r, *offset, (big - r, big + r), T::one()).0
        }
        Curve3::Nurbs(_) | Curve3::Periodic(_) => match carrier.whole_net() {
            Some(net) => net.speed_upper_bound().get(),
            None => unreachable!("a spline has a net"),
        },
    }
}

/// The extent of an edge's own point set bounded from below: no more
/// than its diameter `D`, the farthest distance between two of its
/// points, and so no more than its arc. The lever arm of a datum of the
/// whole edge (D4 ¶1), one with no point of its own whose claim is over
/// all of it (the edge's length, the tilt between two directions that
/// hold along it, a tube about the whole span), where the verdict acted
/// on is a definite sign and a Zero only refuses: an arm longer than `D`
/// would certify a reading the edge does not reach, and a shorter one
/// only refuses more. Being no longer than the arc, a point that far
/// along the edge lies on it ([`crate::conic_bend_side`]'s witness).
/// Never the wedge between the edge's two faces, which is levered at the
/// faces' extent ([`crate::folded_lever_arm`]'s `reach`).
///
/// A datum read at a point of the edge (a sine at a root or a sample, a
/// coefficient centred there) moves over the edge by at most the datum
/// times the edge's reach from that point, which can be half of `D`, so
/// `D` from below bounds nothing of it: such a datum reads
/// [`span_reach_bounds`] (or [`edge_reach_bounds`]) from its point.
/// The callers that still lever such a datum here are the spline lanes,
/// which make their read points from the one lever handed in
/// ([`crate::certify`]'s residual × NURBS lane and its tube,
/// `edge_nurbs`, and `topo`'s `replace_face::corner_arm` into the
/// spline section lane: `work/oneround/spline-lanes-lever-their-per-sample-reads-at-the-spans-diameter.md`),
/// and [`crate::conic_bend`]'s departure, whose bound packs a direction
/// with its lever
/// (`work/oneround/sector-bounds-pack-a-direction-and-its-lever-into-one-vector.md`).
///
/// A reading of a whole-edge datum that acts on its Zero and only
/// refuses on a definite sign levers at [`edge_extent_sup`]: an arm
/// short of `D` turns a reading that is Positive at `D` into a definite
/// Zero. One that acts on every sign reads at both bounds and acts only
/// where they agree ([`LeverBounds`]).
///
/// Per carrier kind, the max of the chord between the carrier's points
/// at the span's two ends and:
///
/// - **Line** — nothing more: the chord is `D`.
/// - **Circle** (radius r, span Δt = t₁ − t₀): `|r|·(1 − cos(Δt/2))`,
///   an even, branch-free function of Δt that never exceeds `D` (for
///   |Δt| ≤ π, `1 − cos(u) ≤ 2·sin(u)` on `u ∈ [0, π/2]`, i.e.
///   `tan(u/2) ≤ 2`, so it is below the chord's own `2r·sin(Δt/2)`; for
///   |Δt| ∈ (π, τ] it is ≤ 2r) and at closure (Δt → τ, chord → 0)
///   reaches the full carrier diameter `2r`. The winding bound
///   (|Δt| ≤ τ, [`crate::CertifyError::WindingExceeded`]) keeps the
///   cosine in its honest range.
/// - **Ellipse** (semi-axes a ≥ b): the circle fold at the MINOR
///   semi-axis, `b·(1 − cos(Δt/2))` — the ellipse is the image of the
///   radius-b circle (same parameter θ) under a one-axis expansion by
///   a/b ≥ 1, which never shrinks a distance, so its arc's `D`
///   dominates that circle arc's — and the sampled pairs below.
/// - **Spiric** (minor radius r, span Δv): the circle fold at the MINOR
///   radius, `r·(1 − cos(Δv/2))` — in the `(m, axis)` plane the spiric
///   is the image of the minor circle `(r cos v, r sin v)` under
///   `(x, y) ↦ (g(x), y)`, `g(x) = √((R + x)² − d²)`, whose derivative
///   `g′ = ρ/f ≥ 1` never shrinks a distance — and the sampled pairs.
/// - **Nurbs** — the sampled pairs.
///
/// **The sampled pairs** are the farthest pair among the carrier's
/// points at `t₀ + k·(t₁ − t₀)/16`, `k = 0..=16`: each is a distance
/// between two of the edge's points. Where the farthest pair is an end
/// and an interior point (a steep conic arc about its vertex, `D` four
/// to ten times its chord) they read it, and on a closed or nearly
/// closed edge, whose chord collapses, the middle stands across from
/// the ends.
///
/// Total and comparison-free (`max` is the [`Real`] lattice operation).
pub fn edge_extent_inf<T: SpanLocate>(carrier: &Curve3<T>, t0: T, t1: T) -> Lever<T> {
    Lever::of_consumed_extent(extent_inf(carrier, t0, t1, chord(carrier, t0, t1)))
}

/// The unit directions [`edges_extent_inf`] reads a point set's width
/// along: the three axes, the six face diagonals and the four body
/// diagonals of the world box. Some one of them stands within 27.6° of
/// any direction, so the widest of the thirteen widths is at least 0.886
/// of the set's diameter, at a cost linear in the points where the
/// farthest pair ([`farthest_pair`]) is quadratic.
fn width_directions<T: Real>() -> impl Iterator<Item = Vec3<T>> {
    let (o, l) = (T::zero(), T::one());
    let m = o - l;
    [
        [l, o, o],
        [o, l, o],
        [o, o, l],
        [l, l, o],
        [l, m, o],
        [l, o, l],
        [l, o, m],
        [o, l, l],
        [o, l, m],
        [l, l, l],
        [l, l, m],
        [l, m, l],
        [l, m, m],
    ]
    .into_iter()
    .map(|[x, y, z]| Vec3::new(x, y, z).normalize())
}

/// **The extent of several edges' point set, bounded from below**: no
/// more than the farthest two points of the edges stand apart. The lever
/// of a reading consumed over every edge at once (the boundaries of an
/// edge's two faces) whose definite sign is acted on and whose Zero only
/// refuses, as [`edge_extent_inf`] is one edge's. The measure never
/// over-states the edges' reach, the unsafe direction for such a lever.
///
/// It is the largest of each edge's own extent from below
/// ([`edge_extent_inf`]) and the set's width along each of thirteen
/// fixed directions, read off the edges' sampled points
/// (`t₀ + k·(t₁ − t₀)/16`): the two samples a width is read between are
/// points of the edges that far apart along it, so no farther apart than
/// the diameter. Zero for no edge.
///
/// Total and comparison-free (`min`/`max` are the [`Real`] lattice
/// operations).
pub fn edges_extent_inf<'a, T: SpanLocate + 'a>(
    edges: impl IntoIterator<Item = (&'a Curve3<T>, (T, T))>,
) -> Lever<T> {
    let mut own = T::zero();
    let mut samples = Vec::new();
    for (carrier, (t0, t1)) in edges {
        own = own.max(extent_inf(carrier, t0, t1, chord(carrier, t0, t1)));
        samples.extend(schedule(carrier, (t0, t1), EXTENT_PIECES));
    }
    let Some(first) = samples.first().copied() else {
        return Lever::of_consumed_extent(own);
    };
    let width = width_directions::<T>().fold(T::zero(), |widest, dir| {
        let along = |p: &Point3<T>| (*p - first).dot(dir);
        let (lo, hi) = samples.iter().fold((T::zero(), T::zero()), |(lo, hi), p| {
            (lo.min(along(p)), hi.max(along(p)))
        });
        widest.max(hi - lo)
    });
    Lever::of_consumed_extent(own.max(width))
}

/// The chord between the carrier's points at the span's two ends.
fn chord<T: SpanLocate>(carrier: &Curve3<T>, t0: T, t1: T) -> T {
    carrier.eval(t0).distance(carrier.eval(t1))
}

fn extent_inf<T: SpanLocate>(carrier: &Curve3<T>, t0: T, t1: T, chord: T) -> T {
    let half_span = (t1 - t0) * T::from_f64(0.5);
    let fold = |r: T| r * (T::one() - half_span.cos());
    let pairs = || farthest_pair(&schedule(carrier, (t0, t1), EXTENT_PIECES));
    match carrier {
        Curve3::Line(_) => chord,
        Curve3::Circle(circle) => {
            let radius = circle.radius();
            chord.max(fold(radius))
        }
        Curve3::Ellipse(e) => chord.max(fold(e.speed_lo())).max(pairs()),
        Curve3::Spiric { ring, .. } => {
            let minor_radius = ring.minor_radius();
            chord.max(fold(minor_radius)).max(pairs())
        }
        Curve3::Nurbs(_) | Curve3::Periodic(_) => chord.max(pairs()),
    }
}

/// The extent of an edge's own point set bounded from above: no two of
/// its points lie farther apart, at every carrier kind and scalar. The
/// lever arm of a datum of the whole edge (the edge's length, a tilt
/// that holds along all of it) whose Zero is acted on and whose definite
/// signs only refuse, where [`edge_extent_inf`]'s shorter arm would read
/// a definite Zero that the edge's own diameter reads Positive. A
/// reading that acts on its definite signs too reads at both bounds and
/// acts only where they agree ([`LeverBounds`]). A datum read at a point
/// of the edge is levered by the edge's reach from that point
/// ([`span_reach_bounds`]), which `D` bounds from above but loosely.
///
/// **Its tightness depends on the carrier.** It is the diameter on a
/// line and a circle arc, and within a few percent of it on an ellipse
/// arc. A spiric's and a spline's Lipschitz arm reads a whole-carrier
/// speed bound, so near a spiric's pinch and on a spline window whose
/// parameter runs unevenly it can pass the diameter many times over
/// (the spline's control net caps it at the whole carrier's diameter).
///
/// Per carrier kind, the max of the chord and the least of:
///
/// - **Line** — nothing more: the chord is the diameter.
/// - **Circle** (radius r, span Δt): `2|r|·sin(min(|Δt|, π)/2)`, the
///   arc's diameter exactly.
/// - **Ellipse** (semi-axes a ≥ b): `2a·sin(min(|Δt|, π)/2)` — the
///   ellipse is the image of the radius-a circle (same parameter θ)
///   under a one-axis contraction by b/a ≤ 1, which never lengthens a
///   distance — and, cutting the span into 16 pieces `Eₖ` about their
///   middles `mₖ`, `maxₖ [reach(E, mₖ) + reach(Eₖ, mₖ)]`, each reach the
///   arc's cover's far distance ([`cover_far`]): a point `x ∈ Eₖ` stands within
///   `reach(Eₖ, mₖ)` of `mₖ`, which stands within `reach(E, mₖ)` of every
///   point.
/// - **Spiric** (major radius R, minor r, stand-off d): the oval's
///   diagonal `√((g(r) − g(−r))² + (2r)²)`, `g(x) = √((R + x)² − d²)`
///   (it lies in `m ∈ [g(−r), g(r)]`, `|axis| ≤ r`); the minor circle's
///   arc stretched by `L = (R − r)/g(−r)`, `L·2r·sin(min(|Δv|, π)/2)`
///   (in the `(m, axis)` plane the spiric is the image of the minor
///   circle under `(x, y) ↦ (g(x), y)`, whose stretch `g′` is greatest at
///   `x = −r`); and the Lipschitz pairs below.
/// - **Nurbs** — the farthest pair of its control points (with positive
///   weights, a construction invariant of the curve, the whole carrier
///   lies in its net's convex hull, whose diameter is the farthest pair
///   of its vertices), and the Lipschitz pairs below, which read the
///   edge's own window where the net is the whole carrier's.
///
/// **The Lipschitz pairs**: the sampled pairs ([`edge_extent_inf`]) plus
/// `s·|Δt|/16`, `s` the carrier's speed bound (a spiric's
/// [`geom::curves::spiric_rate_bounds`] over its period, a spline's
/// [`geom::NurbsCurve3::speed_upper_bound`]): every point of the edge
/// lies within `s·|Δt|/32` of a sample, so no two lie farther apart than
/// two samples and twice that.
///
/// Total and comparison-free (`min`/`max` are the [`Real`] lattice
/// operations, which propagate poison: a spline whose speed bound or
/// control net is poison reads poison here, and the reading levered at
/// it escalates).
pub fn edge_extent_sup<T: SpanLocate>(carrier: &Curve3<T>, t0: T, t1: T) -> Lever<T> {
    Lever::of_consumed_extent(extent_sup(carrier, t0, t1, chord(carrier, t0, t1)))
}

/// **An edge's arc from above**: its length over `(t0, t1)`, no more
/// than the carrier's speed bound times the parameter span. The lever of
/// a bound that rests on the arc itself, a span's bulge off its chord
/// ([`crate::span_height`]).
pub fn edge_arc_sup<T: SpanLocate>(carrier: &Curve3<T>, t0: T, t1: T) -> Lever<T> {
    Lever::of_consumed_extent(speed_sup(carrier) * (t1 - t0).abs())
}

fn extent_sup<T: SpanLocate>(carrier: &Curve3<T>, t0: T, t1: T, chord: T) -> T {
    let two = T::from_f64(2.0);
    let span = (t1 - t0).abs();
    // `sin(min(|Δt|, π)/2)`: the half-span folded to a half turn, past
    // which an arc of a circle holds a diameter.
    let fold = (span.min(T::pi()) * T::from_f64(0.5)).sin();
    let lipschitz = || {
        farthest_pair(&schedule(carrier, (t0, t1), EXTENT_PIECES))
            + speed_sup(carrier) * span / T::integer(EXTENT_PIECES)
    };
    match carrier {
        Curve3::Line(_) => chord,
        Curve3::Circle(circle) => {
            let radius = circle.radius();
            chord.max(two * radius * fold)
        }
        Curve3::Ellipse(e) => {
            let step = (t1 - t0) / T::integer(ELLIPSE_PIECES);
            let pieces = (0..ELLIPSE_PIECES).fold(T::zero(), |far, k| {
                let s0 = t0 + step * T::integer(k);
                let x = carrier.eval(s0 + step * T::from_f64(0.5));
                far.max(cover_far(carrier, (t0, t1), x) + cover_far(carrier, (s0, s0 + step), x))
            });
            chord.max((two * e.speed_hi() * fold).min(pieces))
        }
        Curve3::Spiric { ring, offset, .. } => {
            let major_radius = ring.major_radius();
            let minor_radius = ring.minor_radius();
            let (big, r, d) = (major_radius.abs(), minor_radius.abs(), *offset);
            let g = |x: T| ((big + x).powi(2) - d.powi(2)).sqrt();
            let (inner, outer) = (g(-r), g(r));
            let stretch = (big - r) / inner;
            let diagonal = ((outer - inner).powi(2) + (two * r).powi(2)).sqrt();
            chord.max((stretch * two * r * fold).min(diagonal).min(lipschitz()))
        }
        // A poison speed bound (a rational degree past its ceiling) or a
        // poison net reaches the result: `min`/`max` propagate it, and the
        // reading levered at it escalates rather than taking the other arm.
        Curve3::Nurbs(_) | Curve3::Periodic(_) => match carrier.whole_net() {
            Some(net) => chord.max(farthest_pair(net.control()).min(lipschitz())),
            None => unreachable!("a spline has a net"),
        },
    }
}

/// The largest `measure` of the edge's points at `t₀ + k·(t₁ − t₀)/16`,
/// `k = 0..=16`: each a point of the edge, so the edge's largest
/// `measure` is never below it. [`sampled_along`] with one measure.
fn sampled_reach<T: SpanLocate>(
    carrier: &Curve3<T>,
    span: (T, T),
    measure: impl Fn(Point3<T>) -> T,
) -> T {
    let [far] = sampled_along(carrier, span, [&measure]);
    far
}

/// The largest of each of `measures` over the edge's points at
/// `t₀ + k·(t₁ − t₀)/16`, `k = 0..=16`, off one sampling, each never
/// below zero: each a point of the edge, so the edge's largest of each
/// is never below it.
fn sampled_along<T: SpanLocate, const N: usize>(
    carrier: &Curve3<T>,
    span: (T, T),
    measures: [&dyn Fn(Point3<T>) -> T; N],
) -> [T; N] {
    schedule(carrier, span, EXTENT_PIECES)
        .into_iter()
        .fold([T::zero(); N], |far, x| {
            core::array::from_fn(|i| far[i].max(measures[i](x)))
        })
}

/// **Whether the region an edge's cover holds is the edge's own**, so a
/// far distance or a coordinate range read off it is exact: on a line
/// and on a circle arc, on no other kind. The one home of that split,
/// which [`edge_reach_bounds`], [`edge_coordinate_along_below`] and
/// topo's arc distance floor (whether a piece walk follows the cover)
/// read.
#[must_use]
pub fn cover_is_exact<T: Real>(carrier: &Curve3<T>) -> bool {
    match carrier {
        Curve3::Line(_) | Curve3::Circle(..) => true,
        Curve3::Ellipse(..) | Curve3::Spiric { .. } | Curve3::Nurbs(_) | Curve3::Periodic(_) => {
            false
        }
    }
}

/// **An edge's farthest coordinate along each of `alongs`, bounded from
/// below**: the session box's measure (`[tolerance.units]`: no
/// coordinate of a model is larger in magnitude than the box), read
/// toward each face of the box, each `along` that face's signed
/// coordinate (`p.x`, `-p.x`, …). `world_box` is the box the region the
/// edge occupies spans along the world axes, which the caller reads off
/// that region (topo reads its edge's cover, `Cover::box_in` at
/// `BoxAxes::World`). Where the cover is the edge's own
/// ([`cover_is_exact`]) the box's corner is exact (a signed coordinate
/// is largest at one of its two corners); otherwise, and where there is
/// no box, the largest of the edge's sampled points, read off one
/// sampling, each a point of the edge. So a missing cover reads the
/// edge's own points, never poison. Never below zero.
pub fn edge_coordinate_along_below<T: SpanLocate, const N: usize>(
    carrier: &Curve3<T>,
    span: (T, T),
    world_box: Option<(Point3<T>, Point3<T>)>,
    alongs: [&dyn Fn(Point3<T>) -> T; N],
) -> [T; N] {
    match world_box.filter(|_| cover_is_exact(carrier)) {
        Some((lo, hi)) => alongs.map(|along| T::zero().max(along(lo)).max(along(hi))),
        None => sampled_along(carrier, span, alongs),
    }
}

/// **A lever known exactly, or only between two bounds.** A reading
/// that acts on every sign and is levered at a length known only from
/// both sides is read at each bound, and decides only where the two
/// readings agree: an arm short of the length turns a reading that is
/// Positive at it into a definite Zero, and an arm past it turns an
/// in-band reading Positive, so neither bound alone answers for it.
/// Where they disagree the reading is the bounds' straddle of the band
/// (`geom_core::k_stats::straddle`), refused as an in-band reading is.
#[derive(Clone, Copy, Debug)]
pub enum LeverBounds<T> {
    /// The length itself: one reading answers for it.
    Exact(Lever<T>),
    /// A length known to lie in `[below, above]`.
    Between {
        /// A length never past it.
        below: Lever<T>,
        /// A length never short of it.
        above: Lever<T>,
    },
}

impl<T: Real> LeverBounds<T> {
    /// The bound from below (the length itself where exact).
    pub fn below(self) -> Lever<T> {
        match self {
            Self::Exact(x) | Self::Between { below: x, .. } => x,
        }
    }

    /// The bound from above (the length itself where exact).
    pub fn above(self) -> Lever<T> {
        match self {
            Self::Exact(x) | Self::Between { above: x, .. } => x,
        }
    }

    /// Whether both bounds are finite lengths: an overflowed or poisoned
    /// bound is not, and a lesser one beside it would hide it.
    #[must_use]
    pub fn is_finite(self) -> bool {
        is_finite_length(self.below().length()) && is_finite_length(self.above().length())
    }

    /// The bounds on the lesser of two lengths: each bound the lesser of
    /// the two's, exact where both are.
    #[must_use]
    pub fn min(self, other: Self) -> Self {
        match (self, other) {
            (Self::Exact(a), Self::Exact(b)) => Self::Exact(a.min(b)),
            _ => Self::Between {
                below: self.below().min(other.below()),
                above: self.above().min(other.above()),
            },
        }
    }
}

/// **How far an edge reaches from the point it is read from** (any
/// point: a vertex of the edge, a foot on it, or a point off it),
/// bounded from both sides, with that point: a line's chord and a circle
/// arc's reach exact, an ellipse's, a spiric's or a spline's between its
/// samples' reach and its region's far distance ([`edge_reach_bounds`]),
/// the exactness decided once, at the mint, by the carrier's kind. Its
/// one mint is [`Self::of_edge`]. A ray out of that point: read for a ray
/// placed at another point it becomes a [`PlacedReach`], which gives no
/// bounds out. A corner's arm is built from these
/// ([`crate::sector_shape::CornerArm::of`]), a wedge's side from these
/// ([`SideLength`]); the bounds leave it otherwise only through
/// [`Self::outside_the_arm`].
#[derive(Clone, Copy, Debug)]
pub struct EdgeReach<T: Real> {
    bounds: LeverBounds<T>,
    from: Point3<T>,
    /// The edge's chord from the point it was minted at underflows the
    /// format: a nonzero vector whose plain norm reads zero, so its reach
    /// is no length a band can be set against
    /// ([`crate::sector_shape::SectorFault::UnderflowedChord`]).
    underflowed: bool,
}

impl<T: Real> EdgeReach<T> {
    /// **The reach's bounds for a reading that builds no corner's arm and
    /// no wedge side**, the one way out of an unplaced reach as a length
    /// (a [`PlacedReach`] has none). Its readers, each a reading at one
    /// edge's own reach:
    ///
    /// - `topo::splitting::neighborhood`'s section germs, at the
    ///   departure's reach;
    /// - `topo::boolean::fate::tip_wraps`, the least of a loop's half-turn
    ///   corners' levers from below, a corner's arm read at one bound
    ///   outside the door until part B
    ///   (`work/oneround/the-bound-side-reading-takes-the-departure-record.md`).
    #[must_use]
    pub fn outside_the_arm(self) -> LeverBounds<T> {
        self.bounds
    }

    /// The point the reach was read from.
    #[must_use]
    pub fn from(self) -> Point3<T> {
        self.from
    }

    /// **This edge's reach read for its ray placed at another point
    /// `at`**: its far distance from `at` lies within `g = |at − from|` of
    /// its far distance from the point it was read from, either way (the
    /// triangle inequality), so the bounds widen by `g`, from below and
    /// from above. The ray itself stays one out of `from`, so a reading of
    /// it against a ray out of `at` is off by up to `g` at every length:
    /// the [`PlacedReach`] keeps both points, and every decision between
    /// it and another side carries the gap between their rays' origins
    /// ([`SideLength`]). For a direction leaving one point read against a
    /// corner at another (two bodies' coincident vertices, a census point
    /// beside an edge's foot).
    #[must_use]
    pub fn placed_at(self, at: Point3<T>) -> PlacedReach<T> {
        let moved = points_lever_from(at, [self.from]).length();
        let (below, above) = (self.bounds.below(), self.bounds.above());
        PlacedReach {
            bounds: if same_point(self.from, at) {
                self.bounds
            } else {
                LeverBounds::Between {
                    below: Lever::of_consumed_extent((below.length() - moved).max(T::zero())),
                    above: Lever::of_consumed_extent(above.length() + moved),
                }
            },
            mint: self.from,
            at,
            underflowed: self.underflowed,
        }
    }

    /// A line's reach from `base`, the distance to `far`, for a row with
    /// no edge to read.
    #[cfg(any(test, feature = "test-support"))]
    #[must_use]
    pub fn of_chord(base: Point3<T>, far: Point3<T>) -> Self {
        Self {
            bounds: LeverBounds::Exact(Lever::of_consumed_extent(UnitVec3::chord(far - base).1)),
            from: base,
            underflowed: false,
        }
    }

    /// A reach stated outright, read from the origin, for a row with no
    /// edge to read.
    #[cfg(any(test, feature = "test-support"))]
    #[must_use]
    pub fn fixture(bounds: LeverBounds<T>) -> Self {
        Self::fixture_at(bounds, Point3::origin())
    }

    /// A reach stated outright, read from `from`.
    #[cfg(any(test, feature = "test-support"))]
    #[must_use]
    pub fn fixture_at(bounds: LeverBounds<T>, from: Point3<T>) -> Self {
        Self {
            bounds,
            from,
            underflowed: false,
        }
    }
}

/// **An edge's reach read for its ray placed at another point**
/// ([`EdgeReach::placed_at`]): the widened bounds, the point the ray
/// leaves (`mint`) and the point it is read at (`at`). It gives no bounds
/// out: it is read only as a side ([`SideLength`]) or in a corner's arm
/// ([`crate::sector_shape::CornerArm::of`]), each of which carries the
/// gap between its rays' origins into every decision.
#[derive(Clone, Copy, Debug)]
pub struct PlacedReach<T: Real> {
    bounds: LeverBounds<T>,
    mint: Point3<T>,
    at: Point3<T>,
    underflowed: bool,
}

impl<T: Real> PlacedReach<T> {
    /// The point the reach is read at.
    #[must_use]
    pub fn at(self) -> Point3<T> {
        self.at
    }
}

/// Where a side's ray leaves, against the point it is read at.
#[derive(Clone, Copy, Debug)]
enum Origin<T: Real> {
    /// Out of the point the side is read at, whatever it is: a side
    /// stated by its length alone.
    Here,
    /// Out of the point, and read there: an unplaced reach.
    At(Point3<T>),
    /// Out of `mint`, read at `at`: a placed reach.
    Placed { mint: Point3<T>, at: Point3<T> },
}

impl<T: Real> Origin<T> {
    /// The point the side is read at, where it says.
    fn read_at(self) -> Option<Point3<T>> {
        match self {
            Self::Here => None,
            Self::At(p) | Self::Placed { at: p, .. } => Some(p),
        }
    }

    /// The point the side's ray leaves, where it says.
    fn ray(self) -> Option<Point3<T>> {
        match self {
            Self::Here => None,
            Self::At(p) | Self::Placed { mint: p, .. } => Some(p),
        }
    }

    /// **The gap between two sides' rays, read at one point**: how far
    /// apart the two rays leave. A side stated by its length alone leaves
    /// the point the pair is read at. Two sides whose rays leave one point
    /// (two halves of one edge from one foot, placed together) have none,
    /// whatever either was placed by: a common shift moves neither against
    /// the other. `None` where the two leave one point.
    fn gap_to(self, other: Self) -> Option<T> {
        let read = self.read_at().or(other.read_at())?;
        let (a, b) = (self.ray().unwrap_or(read), other.ray().unwrap_or(read));
        (!same_point(a, b)).then(|| points_lever_from(a, [b]).length())
    }
}

/// **One side of a corner or a wedge, as a length a sign is levered at**:
/// the bounds on that length and where the side's ray leaves. Built from
/// an unplaced reach (its ray out of the point it was read from), a
/// placed reach (out of its mint, read at the corner's point), or a
/// length alone (out of the point it is read at). A sign between two
/// sides is decided with the gap between their rays' origins carried
/// ([`decide_at_lever_off`]): a definite sign only past the band by more
/// than the gap, a Zero only within it by more.
#[derive(Clone, Copy, Debug)]
pub struct SideLength<T: Real> {
    bounds: LeverBounds<T>,
    origin: Origin<T>,
    underflowed: bool,
}

impl<T: Real> SideLength<T> {
    /// A side stated by its length alone, its ray out of the point it is
    /// read at: a row's side.
    #[cfg(any(test, feature = "test-support"))]
    #[must_use]
    pub fn of_bounds(bounds: LeverBounds<T>) -> Self {
        Self {
            bounds,
            origin: Origin::Here,
            underflowed: false,
        }
    }

    /// **The same bounds for a ray out of the point the side is read
    /// at**, not out of where this side's own ray leaves: the census's
    /// line through a contact point, levered at its corner's first
    /// bound. Its gap to a side placed off that point is then the
    /// distance between the two rays' origins ([`Self::decide_levered`]),
    /// so the move is counted, never dropped; the bounds stay this side's
    /// (a placed reach's are widened by its move, which over-states the
    /// line's lever and can only refuse more).
    #[must_use]
    pub fn unplaced(self) -> Self {
        Self {
            origin: Origin::Here,
            ..self
        }
    }

    /// The point the side is read at, where it says.
    pub(crate) fn read_at(self) -> Option<Point3<T>> {
        self.origin.read_at()
    }

    /// The gap between this side's ray and `other`'s.
    pub(crate) fn gap_to(self, other: Self) -> Option<T> {
        self.origin.gap_to(other.origin)
    }

    pub(crate) fn bounds(self) -> LeverBounds<T> {
        self.bounds
    }

    pub(crate) fn underflowed(self) -> bool {
        self.underflowed
    }
}

impl<T: geom_core::Decide> SideLength<T> {
    /// **The dimensionless `x`, a reading between `other` and this side,
    /// levered at this side's length** through the both-bounds door, the
    /// gap between the two sides' rays carried.
    ///
    /// # Errors
    ///
    /// As [`decide_at_lever`].
    pub fn decide_levered(
        self,
        other: Self,
        names: (&'static str, &'static str),
        x: T,
        band: geom_core::Band,
    ) -> Result<geom_core::Sign, geom_core::Indeterminate> {
        decide_at_lever_off(
            names,
            self.bounds,
            self.gap_to(other),
            |arm| geom_core::Margin::levered(x, arm),
            band,
        )
        .map(|d| d.sign)
    }

    /// **The dimensionless `x` levered at the middle of a corner between
    /// sides `a` and `b`**, its bounds' unit difference `chord` long:
    /// `chord·ab/(a + b)`, the chord between the two bounds' points scaled
    /// to the harmonic mean of their reaches, both lengths read together
    /// at each bound ([`decide_at_levers`]); the middle leaves where `a`
    /// does, and the gap between it and `other` is carried.
    ///
    /// # Errors
    ///
    /// As [`decide_at_lever`].
    pub fn decide_middle(
        (a, b): (Self, Self),
        chord: T,
        other: Self,
        names: (&'static str, &'static str),
        x: T,
        band: geom_core::Band,
    ) -> Result<geom_core::Sign, geom_core::Indeterminate> {
        decide_at_levers(
            names,
            (a.bounds, b.bounds),
            a.gap_to(other),
            |la, lb| {
                let (a, b) = (la.length(), lb.length());
                geom_core::Margin::levered(x * chord * b / (a + b), la)
            },
            band,
        )
        .map(|d| d.sign)
    }
}

impl<T: Real> From<EdgeReach<T>> for SideLength<T> {
    fn from(r: EdgeReach<T>) -> Self {
        Self {
            bounds: r.bounds,
            origin: Origin::At(r.from),
            underflowed: r.underflowed,
        }
    }
}

impl<T: Real> From<PlacedReach<T>> for SideLength<T> {
    fn from(r: PlacedReach<T>) -> Self {
        Self {
            bounds: r.bounds,
            origin: Origin::Placed {
                mint: r.mint,
                at: r.at,
            },
            underflowed: r.underflowed,
        }
    }
}

/// Whether two points are the same, coordinate by coordinate, as their
/// scalar reads them.
pub(crate) fn same_point<T: Real>(a: Point3<T>, b: Point3<T>) -> bool {
    a.x.told_reading() == b.x.told_reading()
        && a.y.told_reading() == b.y.told_reading()
        && a.z.told_reading() == b.z.told_reading()
}

impl<T: SpanLocate> EdgeReach<T> {
    /// **The one mint**: how far the edge on `carrier` over `span`
    /// reaches from `vertex`, **any point**: a vertex of the edge, a
    /// point's foot on it, or a point off it (a census contact point, a
    /// face's vertex a whole-face reading folds over every edge of the
    /// face). What it bounds is the edge's far distance from that point,
    /// which is defined wherever the point is: `cover` the region the edge
    /// occupies (topo's edge cover, the carrier's hulled with the edge's
    /// ends), its far distance from `vertex` read here from above
    /// ([`ExtentBall::of_cover_from`]; no cover reads the poison ball,
    /// which a reading levered at it escalates), and from below the
    /// edge's samples' greatest distance from `vertex`, each sample a
    /// point of the edge ([`edge_reach_bounds`]). On a line or a circle
    /// arc the cover's region is the edge's own, so the far distance read
    /// off it is the reach itself, `Exact`, from a point on the edge or
    /// off it alike: from a point off a line, the farther of the
    /// segment's ends; off an arc, its farthest point. Nothing here
    /// checks where `vertex` is. What the reach is a lever OF is the
    /// caller's: a turn out of `vertex` along the edge's tangent stands
    /// off by the turn times this length only where the edge runs
    /// straight out of `vertex`, a line edge leaving it
    /// (`crates/geom-core/README.md`, "Float rounding").
    #[must_use]
    pub fn of_edge(
        carrier: &Curve3<T>,
        span: (T, T),
        vertex: Point3<T>,
        cover: Option<&Cover<T>>,
    ) -> Self {
        let above = ExtentBall::of_cover_from(cover, vertex).lever_from(vertex);
        // The chord to each end: at the vertex's own end the point itself,
        // at the other a vector whose norm may underflow the format.
        let chord = |t| {
            let end = carrier.eval(t);
            (
                same_point(end, vertex),
                matches!(
                    (end - vertex).checked_length(),
                    Err(geom_core::LengthOutOfFormat::Underflowed)
                ),
            )
        };
        let ends = [chord(span.0), chord(span.1)];
        Self {
            bounds: edge_reach_bounds(carrier, span, vertex, above),
            from: vertex,
            underflowed: ends.iter().any(|&(_, under)| under)
                && ends.iter().all(|&(at, under)| at || under),
        }
    }
}

/// **The one both-bounds door**: the reading `margin` gives at the
/// length `lever` sets, decided once under `names.0` where the lever is
/// exact, else at both its bounds under `names.0`, a verdict only where
/// the two agree. A margin that grows with the length (a tilt's
/// displacement, a second-order departure's `l²`) is never read from one
/// end alone: a definite sign is served at the bound from below, where
/// it is weakest, and a Zero at the bound from above, so the [`Decided`]
/// returned for an agreed verdict carries that bound's margin. Where the
/// two disagree no verdict answers for the lengths between them, and the
/// reading is their straddle of the band under `names.1`, the site's own
/// row ([`geom_core::k_stats::straddle`]), refused as an in-band reading
/// is: so an agreed Zero and a straddle are never one answer.
///
/// # Errors
///
/// Either reading's escalation, or the straddle.
///
/// [`Decided`]: geom_core::Decided
pub fn decide_at_lever<T: geom_core::Decide>(
    names: (&'static str, &'static str),
    lever: LeverBounds<T>,
    margin: impl Fn(Lever<T>) -> geom_core::Margin<T>,
    band: geom_core::Band,
) -> Result<geom_core::Decided, geom_core::Indeterminate> {
    decide_at_lever_off(names, lever, None, margin, band)
}

/// **[`decide_at_lever`] of a reading taken off the point it stands
/// for** by up to `gap` ([`EdgeReach::placed_at`]): each reading `m` at
/// a bound of the lever is decided as `m − gap` and as `m + gap`, the
/// two ends of what the datum reads, and stands only where the two
/// agree: a definite sign past the band by more than the gap, a Zero
/// within it by more; else their straddle under `names.1`. With no gap
/// it is [`decide_at_lever`].
///
/// # Errors
///
/// As [`decide_at_lever`].
pub fn decide_at_lever_off<T: geom_core::Decide>(
    names: (&'static str, &'static str),
    lever: LeverBounds<T>,
    gap: Option<T>,
    margin: impl Fn(Lever<T>) -> geom_core::Margin<T>,
    band: geom_core::Band,
) -> Result<geom_core::Decided, geom_core::Indeterminate> {
    let read = |m| read_off(names, m, gap, band);
    match lever {
        LeverBounds::Exact(arm) => read(margin(arm)),
        LeverBounds::Between { below, above } => {
            agreed(names.1, read(margin(below))?, read(margin(above))?, band)
        }
    }
}

/// One reading `m` taken off the point it stands for by up to `gap`:
/// `m − gap` and `m + gap` agreed ([`decide_at_lever_off`]), `m` alone
/// with no gap.
fn read_off<T: geom_core::Decide>(
    names: (&'static str, &'static str),
    m: geom_core::Margin<T>,
    gap: Option<T>,
    band: geom_core::Band,
) -> Result<geom_core::Decided, geom_core::Indeterminate> {
    use geom_core::Margin;
    use geom_core::k_stats::decide_reported;
    match gap {
        None => decide_reported(names.0, m, band),
        Some(g) => {
            let m = m.value();
            agreed(
                names.1,
                decide_reported(names.0, Margin::of(m - g), band)?,
                decide_reported(names.0, Margin::of(m + g), band)?,
                band,
            )
        }
    }
}

/// [`decide_at_lever`] of a reading set by two lengths at once, each
/// known exactly or from both sides: read once where both are exact,
/// else at the two bounds from below together and at the two from
/// above together, a verdict only where they agree; a `gap` carried as
/// [`decide_at_lever_off`] carries it.
///
/// # Errors
///
/// As [`decide_at_lever`].
pub fn decide_at_levers<T: geom_core::Decide>(
    names: (&'static str, &'static str),
    (a, b): (LeverBounds<T>, LeverBounds<T>),
    gap: Option<T>,
    margin: impl Fn(Lever<T>, Lever<T>) -> geom_core::Margin<T>,
    band: geom_core::Band,
) -> Result<geom_core::Decided, geom_core::Indeterminate> {
    let read = |m| read_off(names, m, gap, band);
    match (a, b) {
        (LeverBounds::Exact(a), LeverBounds::Exact(b)) => read(margin(a, b)),
        _ => agreed(
            names.1,
            read(margin(a.below(), b.below()))?,
            read(margin(a.above(), b.above()))?,
            band,
        ),
    }
}

/// **A datum bounded from both sides, decided**: `lower` and `upper`,
/// margins no more and no less than it, each decided under `names.0`,
/// the verdict where the two agree, else their straddle under `names.1`
/// ([`agreed`]): [`decide_at_lever`] for a datum whose bounds are not a
/// lever's (a span's height, [`crate::span_height`]).
///
/// # Errors
///
/// Either reading's escalation, or the straddle.
pub fn decide_between<T: geom_core::Decide>(
    names: (&'static str, &'static str),
    lower: geom_core::Margin<T>,
    upper: geom_core::Margin<T>,
    band: geom_core::Band,
) -> Result<geom_core::Decided, geom_core::Indeterminate> {
    use geom_core::k_stats::decide_reported;
    agreed(
        names.1,
        decide_reported(names.0, lower, band)?,
        decide_reported(names.0, upper, band)?,
        band,
    )
}

/// Two readings of one datum, `lower` at the lesser end of what it may
/// be (a length's bound from below, or the datum less its gap) and
/// `upper` at the greater: the agreed verdict, a definite sign's reading
/// the one from below and a Zero's the one from above, or their
/// straddle under `straddle_name`.
fn agreed(
    straddle_name: &'static str,
    lower: geom_core::Decided,
    upper: geom_core::Decided,
    band: geom_core::Band,
) -> Result<geom_core::Decided, geom_core::Indeterminate> {
    if lower.sign == upper.sign {
        return Ok(if lower.sign == geom_core::Sign::Zero {
            upper
        } else {
            lower
        });
    }
    let (lo, hi) = if lower.sign < upper.sign {
        (lower, upper)
    } else {
        (upper, lower)
    };
    Err(geom_core::k_stats::straddle(straddle_name, lo, hi, band))
}

/// A length known exactly.
impl<T> From<Lever<T>> for LeverBounds<T> {
    fn from(x: Lever<T>) -> Self {
        Self::Exact(x)
    }
}

/// **How far an edge reaches from `pivot`, bounded from both sides**,
/// given `above`, the far distance from `pivot` of the region the edge
/// occupies, which the caller reads off that region (topo reads its
/// edge's cover, the carrier's hulled with the edge's ends): the lever
/// of a reading that acts on every sign, read from any point (a corner's
/// departure, a tangent at an interior point, a point off the edge). On
/// a line or a circle arc that far distance is the reach itself, from a
/// point on the edge or off it; otherwise the
/// reach lies between the samples' reach (each sample a point of the
/// edge) and `above`, so a consumer reads at both and acts only on a
/// verdict they share.
pub fn edge_reach_bounds<T: SpanLocate>(
    carrier: &Curve3<T>,
    (t0, t1): (T, T),
    pivot: Point3<T>,
    above: Lever<T>,
) -> LeverBounds<T> {
    if cover_is_exact(carrier) {
        LeverBounds::Exact(above)
    } else {
        LeverBounds::Between {
            below: Lever::of_consumed_extent(sampled_reach(carrier, (t0, t1), |x| {
                (x - pivot).norm()
            })),
            above,
        }
    }
}

/// **How far `carrier` over `[t0, t1]` reaches from `pivot`, bounded
/// from both sides** ([`edge_reach_bounds`]), the region from above
/// being the carrier's cover over the span ([`Curve3::cover_over`]): the
/// lever of a datum read at `pivot` (a coefficient centred there, a
/// sine at a root or a sample), which moves over the span by at most the
/// datum times this reach. A span with no cover reads the poison ball
/// from above ([`ExtentBall::of_cover_from`]), which a reading levered
/// at it escalates.
pub fn span_reach_bounds<T: SpanLocate>(
    carrier: &Curve3<T>,
    (t0, t1): (T, T),
    pivot: Point3<T>,
) -> LeverBounds<T> {
    let cover = carrier.cover_over(ParamWindow::new(t0, t1)).ok();
    let above = ExtentBall::of_cover_from(cover.as_ref(), pivot).lever();
    edge_reach_bounds(carrier, (t0, t1), pivot, above)
}

/// **What a section classifier reads its axis rows across**: where on
/// an axis the gap is read ([`Reach::foot_on`]), and the lever a tilt
/// pinned there is metered at ([`Reach::lever_from`]). The module docs
/// state the rule its callers hold.
#[derive(Clone, Debug)]
pub enum Reach<T: Real> {
    /// A ball enclosing the consumed region, read at the foot of its
    /// centre and levered out to its far side
    /// ([`ExtentBall::lever_from`]): the tangent-locus witness's reading,
    /// the ball its callers (the carrier doors) hand it.
    Ball(ExtentBall<T>),
    /// A length measured from `at` (the germ frame's wall's radius,
    /// [`Self::of_frame`]), read at the foot of `at`. Its lever
    /// is that length ([`Self::lever_from`]), floored for the cylinder
    /// pair at the foot's distance from `at` ([`Self::lever_between`]).
    /// Built only by [`Self::of_frame`].
    #[non_exhaustive]
    Measured {
        /// The point the caller measured from.
        at: Point3<T>,
        /// The caller's length.
        lever: T,
    },
    /// A face the caller measured from `at` against a cylinder or a
    /// cone: how far it reaches either way along that surface's axis
    /// from `at`, and its farthest distance from `at`. The plane×cylinder
    /// callers hand it, read at the foot of `at`
    /// (`hinge_lever`, `turn_lever`); the plane×cone
    /// callers hand it, read at the apex ([`Self::lever_from`],
    /// [`Self::range_along`]). Built only by [`Self::of_face`].
    #[non_exhaustive]
    Face {
        /// The point the caller measured from.
        at: Point3<T>,
        /// How far the face reaches from `at` against the axis.
        below: T,
        /// How far the face reaches from `at` along the axis.
        above: T,
        /// The face's farthest distance from `at`.
        across: Lever<T>,
    },
    /// A region the caller holds as its cover: an edge over its span
    /// ([`Self::of_span`], or topo's edge cover), read at the middle of
    /// its window along an axis ([`Self::foot_on`]) and levered by the
    /// cover's far distance from there ([`Self::lever_from`]).
    Region(Cover<T>),
}

impl<T: Real> Reach<T> {
    /// **A plane×cylinder germ frame's reach, read at `at`**
    /// ([`Self::Measured`]): the cylinder wall's radius, for a pair
    /// handed without its faces. Any other surface has no frame here and reads poison,
    /// which a reading levered at it escalates.
    #[must_use]
    pub fn of_frame(at: Point3<T>, wall: &geom::Surface<T>) -> Self {
        let lever = match wall {
            geom::Surface::Cylinder { radius, .. } => radius.get(),
            _ => poison(),
        };
        Self::Measured { at, lever }
    }

    /// **A face measured from `at`** ([`Self::Face`]): its window along
    /// the surface's axis either way from `at`, `below` and `above` (the
    /// axial positions of its boundary, as its reader reads them), and
    /// its farthest distance from `at`, a read of its boundary.
    #[must_use]
    pub fn of_face(at: Point3<T>, (below, above): (T, T), across: Lever<T>) -> Self {
        Self::Face {
            at,
            below,
            above,
            across,
        }
    }

    /// **A fixture's measured reach**: `length` from `at`, a test's
    /// stated scale with no frame behind it. Counted by
    /// `scripts/gates/lever-sources.sh`; production builds a measured
    /// reach only through [`Self::of_frame`].
    #[cfg(any(test, feature = "test-support"))]
    #[must_use]
    pub fn fixture(at: Point3<T>, length: T) -> Self {
        Self::Measured { at, lever: length }
    }
}

impl<T: SpanLocate> Reach<T> {
    /// **An edge over its span, as its region** ([`Self::Region`]): the
    /// carrier's cover over `[t0, t1]` ([`Curve3::cover_over`]). For a
    /// reader with a carrier and a span but no edge record; a reader of
    /// an edge hands its edge's own cover.
    ///
    /// # Errors
    ///
    /// [`Uncovered`] where the carrier has no cover over the span.
    pub fn of_span(carrier: &Curve3<T>, (t0, t1): (T, T)) -> Result<Self, Uncovered> {
        carrier
            .cover_over(ParamWindow::new(t0, t1))
            .map(Self::Region)
    }
}

/// **A cover's range along `dir`, read from `pivot`**: bounds on
/// `(x − pivot)·dir` over the region the cover holds
/// ([`Cover::range_along`]), exact on a segment and a conic arc.
#[must_use]
pub fn cover_range_from<T: Real>(cover: &Cover<T>, pivot: Point3<T>, dir: Vec3<T>) -> (T, T) {
    let base = (pivot - Point3::origin()).dot(dir);
    let (lo, hi) = cover.range_along(dir);
    (lo - base, hi - base)
}

impl<T: Real> Reach<T> {
    /// The lever a tilt pinned at `pivot` is metered at. For a reach
    /// that holds its region ([`Self::Ball`], [`Self::Region`]), an
    /// upper bound on the region's distance from `pivot`; for a length
    /// the caller measured ([`Self::Measured`], [`Self::Face`]), that
    /// length, whatever the pivot: the region's own reach from a point
    /// of it, which is what a tilt that moves the region by ε is ε over.
    ///
    /// - [`Self::Ball`]: the ball's far side from `pivot`.
    /// - [`Self::Measured`]: the caller's length, which a pair of lines
    ///   also floors at the foot's distance from `at`
    ///   ([`Self::lever_between`]).
    /// - [`Self::Face`]: its farthest distance from `at`: the plane×cone
    ///   arm levers its trileans at it. The plane×cylinder row reads a
    ///   face from its hinge instead (`hinge_lever`).
    /// - [`Self::Region`]: the cover's far distance from `pivot`
    ///   ([`Cover::distance_range`]): exact on a segment and a circle arc.
    #[must_use]
    pub fn lever_from(&self, pivot: Point3<T>) -> Lever<T> {
        Lever::of_consumed_extent(self.reach_from(pivot))
    }

    fn reach_from(&self, pivot: Point3<T>) -> T {
        match self {
            Self::Ball(ball) => ball.reach_from(pivot),
            Self::Measured { lever, .. } => *lever,
            Self::Face { across, .. } => across.length(),
            Self::Region(cover) => cover.distance_range(&Site::Point(pivot)).1,
        }
    }

    /// How far the consumed region reaches from `pivot` along `dir`,
    /// either way: bounds on the least and the greatest `(x − pivot)·dir`
    /// over the consumed points `x`, never inside the true ones. The
    /// plane×cylinder face callers measure a face with this, one
    /// boundary edge's [`Self::Region`] at a time ([`Self::Face`]).
    ///
    /// - [`Self::Ball`]: the centre's reading, less and plus the radius
    ///   times `|dir|`.
    /// - [`Self::Measured`]: the caller's length either way from `at`;
    ///   [`Self::Face`]: its `below` and `above` from `at` (along its
    ///   surface's axis, which `dir` is); each moved by `at`'s own
    ///   reading `(at − pivot)·dir`.
    /// - [`Self::Region`]: the cover's range along `dir`
    ///   ([`Cover::range_along`]): exact on a segment and a conic arc.
    #[must_use]
    pub fn range_along(&self, pivot: Point3<T>, dir: Vec3<T>) -> (T, T) {
        let at = |p: Point3<T>| (p - pivot).dot(dir);
        match self {
            Self::Ball(ball) => ball.range_along(pivot, dir),
            Self::Measured { at: from, lever } => (at(*from) - *lever, at(*from) + *lever),
            Self::Face {
                at: from,
                below,
                above,
                ..
            } => (at(*from) - *below, at(*from) + *above),
            Self::Region(cover) => cover_range_from(cover, pivot, dir),
        }
    }

    /// **The plane×cylinder row's lever from the rulings' hinge**: the
    /// farthest a consumed point stands along the axis from the hinge's
    /// station, `shift` along the axis from `pivot` (the foot the gap is
    /// read at). A [`Self::Face`] reads it exactly from its two sides,
    /// `max(|above − shift|, |below + shift|)`; every other reach adds
    /// `|shift|` to its lever from the foot.
    #[must_use]
    fn hinge_lever(&self, pivot: Point3<T>, shift: T) -> Lever<T> {
        Lever::of_consumed_extent(match self {
            Self::Face { below, above, .. } => (*above - shift).abs().max((*below + shift).abs()),
            Self::Ball(_) | Self::Measured { .. } | Self::Region(_) => {
                self.reach_from(pivot) + shift.abs()
            }
        })
    }

    /// **The plane×cylinder row's lever for the tilt's turn across the
    /// wall**, zero for every reach but a [`Self::Face`]: a turn of sine
    /// `c` and cosine `cos` about the hinge through `hinge` moves a point
    /// standing `x` across the wall from it by `(1 − cos)·x`. The face
    /// bounds `x` by `across` plus `at`'s own distance across the wall
    /// from the hinge: `|(at − hinge)⊥·m|/|m|`, `(at − hinge)⊥` and `m`
    /// the offset's and the normal's parts off the axis, widened by the rounding in `m`'s direction, and never
    /// past `at − hinge` off the axis, which it reaches where `m` is too
    /// short to name a direction (the normal on the axis to rounding,
    /// where `cos` read from `c` is not). Returned as a lever,
    /// `(1 − cos)/|c| = |c|/(1 + cos)`, so nothing divides by `c`.
    #[must_use]
    fn turn_lever(
        &self,
        hinge: Point3<T>,
        (n, a): (Vec3<T>, UnitVec3<T>),
        c: T,
        cos: T,
    ) -> Lever<T> {
        Lever::of_consumed_extent(match self {
            Self::Face { at, across, .. } => {
                let off_perp = Line {
                    origin: hinge,
                    dir: a,
                }
                .offset(*at);
                let off_axis = off_perp.norm();
                let m = n - a.get() * n.dot(a.get());
                let len = m.norm().max(T::from_f64(f64::MIN_POSITIVE));
                let along_normal =
                    (off_perp.dot(m).abs() + off_axis * T::from_f64(8.0 * f64::EPSILON)) / len;
                (across.length() + off_axis.min(along_normal)) * c.abs() / (T::one() + cos)
            }
            Self::Ball(_) | Self::Measured { .. } | Self::Region(_) => T::zero(),
        })
    }

    /// **The plane×cylinder row's frame** for the pair `pc`: the reach's
    /// pivot on the cylinder's axis ([`Self::foot_on`]), the axis's
    /// normal component `c`, the pivot's signed height over the plane,
    /// and the row's whole lever from there, its lever from the rulings'
    /// hinge (`hinge_lever`) plus the tilt's turn across the wall
    /// (`turn_lever`). The hinge stands on the plane under the pivot,
    /// `−gap·c` along the axis from it. The gap and the lever are read
    /// at the one pivot because they are read here together.
    #[must_use]
    pub(crate) fn ruled_pivot_lever(
        &self,
        pc: &crate::intersect::PlaneCylinder<T>,
    ) -> crate::intersect::RuledFrame<T> {
        let &crate::intersect::PlaneCylinder { q, n, o, a, .. } = pc;
        let o = self.foot_on(Line { origin: o, dir: a });
        let c = a.get().dot(n);
        let gap_signed = (o - q).dot(n);
        let hinge = o - n * gap_signed;
        let cos = (T::one() - c.powi(2)).max(T::zero()).sqrt();
        let lever = Lever::of_consumed_extent(
            self.hinge_lever(o, -(gap_signed * c)).length()
                + self.turn_lever(hinge, (n, a), c, cos).length(),
        );
        crate::intersect::RuledFrame {
            o,
            c,
            gap_signed,
            lever,
        }
    }

    /// **A cone's reach along its generators**, for the cone about
    /// `axis` (its origin the apex, its direction unit) of half-angle
    /// `half_angle`: the reach's window along the axis from the apex
    /// ([`Self::range_along`]), the half-angle's sine and cosine, and the
    /// farthest a consumed point of the cone stands from the apex along
    /// a generator, the window's larger end over the cosine. One read of
    /// each, for a lane that needs the window and the cosine beside the
    /// lever.
    #[must_use]
    pub(crate) fn generator_lever(&self, axis: Line<T>, half_angle: T) -> GeneratorReach<T> {
        let window = self.range_along(axis.origin, axis.dir.get());
        let sin_cos = half_angle.sin_cos();
        let (lo, hi) = window;
        GeneratorReach {
            window,
            sin_cos,
            lever: Lever::of_consumed_extent(lo.abs().max(hi.abs()) / sin_cos.1),
        }
    }

    /// **The common perpendicular of two crossing lines**, read at the
    /// reach's pivots on them ([`Self::foot_on`]): its unit direction
    /// `a₁ × a₂`, the lines' sine, its signed length, and its foot on
    /// `l1`, stepped along `l1` from the pivot there. For lines decided
    /// to cross: it divides by the sine's square.
    #[must_use]
    pub(crate) fn common_perpendicular(&self, l1: Line<T>, l2: Line<T>) -> CommonPerpendicular<T> {
        let (a1, a2) = (l1.dir.get(), l2.dir.get());
        let cross = a1.cross(a2);
        let (normal, sin) = cross.direction_and_length();
        let f1 = self.foot_on(l1);
        let w = self.foot_on(l2) - f1;
        let gap = w.dot(normal);
        let foot = f1 + a1 * (w.cross(a2).dot(cross) / sin.powi(2));
        CommonPerpendicular {
            foot,
            normal,
            sin,
            gap,
        }
    }

    /// **The pivot on the line `axis` the reach is read at**: the origin
    /// of the tilt bound its lever meters, not a claim about the region,
    /// so any point of the axis is sound provided the datum and its
    /// lever are read at it (`geom-core`'s README, "Float rounding").
    ///
    /// - [`Self::Face`]: the foot of its own `at`, which its measures are
    ///   read from.
    /// - [`Self::Ball`]: the foot of its centre ([`ExtentBall::foot_on`]),
    ///   the middle of its window along the axis.
    /// - [`Self::Measured`] and [`Self::Region`]: the middle of the
    ///   window along the axis ([`Self::range_along`]); for a measured
    ///   length that is the foot of `at` in exact arithmetic. A region's
    ///   lever from there is at most `√2` times its cover's least far
    ///   distance from any point of the axis.
    #[must_use]
    pub fn foot_on(&self, axis: Line<T>) -> Point3<T> {
        match self {
            Self::Face { at, .. } => axis.foot(*at),
            Self::Ball(ball) => ball.foot_on(axis),
            Self::Measured { .. } | Self::Region(_) => {
                let (lo, hi) = self.range_along(axis.origin, axis.dir.get());
                axis.at((lo + hi) * T::from_f64(0.5) / axis.dir.get().norm_squared())
            }
        }
    }

    /// **A ball holding the consumed region**: a ball's own, a region's
    /// cover's ([`Cover::ball`]), and about a measured point out to the
    /// caller's length.
    #[must_use]
    pub fn ball(&self) -> ExtentBall<T> {
        match self {
            Self::Ball(ball) => *ball,
            Self::Region(cover) => ExtentBall::of_cover(cover),
            Self::Measured { at, .. } | Self::Face { at, .. } => {
                ExtentBall::new(*at, self.reach_from(*at))
            }
        }
    }

    /// The lever of a relative tilt between two lines `oᵢ + s·aᵢ`
    /// (`aᵢ` unit) whose gap is read at their feet ([`Self::foot_on`]):
    /// the lesser of the two feet's levers. Holding either line and
    /// turning the other about its own foot bounds the same displacement
    /// across the reach, so the lesser bound holds as well, and it does
    /// not depend on which line is named first. (Two carriers each
    /// displaced about its own pivot are a different question, whose arm
    /// is the larger of the two reaches: [`ExtentBall::lever_from_either`].)
    ///
    /// **Why a foot's lever, and not a ball's radius alone.** Axial
    /// travel along parallel lines does not move their gap, which
    /// suggests the radius would do. But the gap is read at a foot, each
    /// foot's distance to the other line, and while the lines are
    /// parallel only within the band that distance changes along the
    /// axis at the tilt's rate: at a consumed point a foot's lever `ρ`
    /// away it has moved by up to `ρ·θ`. A lever shorter than a foot's
    /// would let that change exceed what the gap row was told it
    /// bridges.
    ///
    /// **The lever here is floored at the foot's distance from `at`** for
    /// a length the caller measured ([`Self::Measured`], [`Self::Face`]),
    /// and only here; a ball's or a region's lever from the foot already
    /// reaches every point it holds. The caller measured its length along
    /// the axis from `at`, and the foot stands off `at` across the axis
    /// too, which a tilt about the foot turns into travel at `at`, so
    /// this lever reaches at least that far. The plane×cylinder row
    /// moves its section by the tilt times the AXIAL distance from the
    /// foot, which a [`Self::Face`]'s length already measures, so it
    /// takes that length bare: floored there, a face shorter than the
    /// radius would be levered past its own measure, and a tilt the
    /// length leaves in the band served.
    #[must_use]
    pub fn lever_between(&self, line1: Line<T>, line2: Line<T>) -> Lever<T> {
        self.foot_lever(line1).1.min(self.foot_lever(line2).1)
    }

    /// One line's half of [`Self::lever_between`]: the foot on the line
    /// `axis` ([`Self::foot_on`]) and its lever, floored for a measured
    /// length at the foot's distance from `at`.
    #[must_use]
    pub fn foot_lever(&self, axis: Line<T>) -> (Point3<T>, Lever<T>) {
        let pivot = self.foot_on(axis);
        let reach = self.reach_from(pivot);
        let lever = match self {
            Self::Measured { at, .. } | Self::Face { at, .. } => reach.max((*at - pivot).norm()),
            Self::Ball(_) | Self::Region(_) => reach,
        };
        (pivot, Lever::of_consumed_extent(lever))
    }
}

/// **How far a face runs from what it shares with another**: the
/// supremum, over the face, of the distance from the shared locus (a
/// shared edge's whole carrier; a shared vertex). Two faces
/// are compared only where both exist, so a reading of how they part is
/// levered at the lesser of their two runs
/// (`docs/DESIGN.md` `[topology.tiers]`).
///
/// **Every reading here is a lower bound of that supremum, never more**:
/// a lever past the run reads a pair more definitely than its faces
/// support. The bounds:
///
/// - **the stations** ([`BoundaryStations`]): each is a point of the
///   face's boundary, so of the face, and its distance from the locus
///   read from below (`Locus::distance_below`) is a distance the face
///   reaches;
/// - **the spanned curve** ([`centre_line`], [`oval_clearance`]), for a
///   face whose stations all lie on the shared closed curve.
///
/// The door takes the boundary's geometry (each edge's carrier and
/// span, a lone vertex's point) and places the stations itself, so no
/// caller hands it a length.
#[derive(Clone, Debug)]
pub struct BoundaryStations<T: Real>(Vec<Point3<T>>);

impl<T: SpanLocate> BoundaryStations<T> {
    /// The stations of a face bounded by `edges` (each its carrier and
    /// span) and holding the `lone` vertices of its edgeless loops: each
    /// edge's two ends, its middle and its quarters
    /// ([`Curve3::mid_point`] of the span and of each half, on the curve
    /// whatever its kind). An end alone misses a face whose vertices all
    /// lie on the shared locus: a half-disc's two vertices lie on its
    /// arc's circle, and its diameter's middle shows the radius. The
    /// middle alone misses a closed edge, whose two ends are one point:
    /// a circle crossing the shared one at its seam and opposite it has
    /// both its end and its middle on the shared locus, and its quarters
    /// show how far it leaves.
    pub fn of_boundary<'a>(
        edges: impl IntoIterator<Item = (&'a Curve3<T>, (T, T))>,
        lone: impl IntoIterator<Item = Point3<T>>,
    ) -> Self
    where
        T: 'a,
    {
        let mut stations: Vec<Point3<T>> = lone.into_iter().collect();
        for (carrier, (t0, t1)) in edges {
            let mid = geom::mid_param(t0, t1);
            stations.extend([
                carrier.eval(t0),
                carrier.mid_point(t0, mid),
                carrier.eval(mid),
                carrier.mid_point(mid, t1),
                carrier.eval(t1),
            ]);
        }
        Self(stations)
    }

    /// The stations, in the order they were placed.
    #[cfg(any(test, feature = "test-support"))]
    pub fn points(&self) -> &[Point3<T>] {
        &self.0
    }

    /// The face's run from the edge on `carrier`, from below: the
    /// farthest of its stations from the carrier's locus
    /// (`Locus::distance_below`). Zero for a face with no station.
    /// `span` is unread: the run is from the carrier whole, and a caller
    /// wanting a run from an arc of it does not get one here.
    pub fn run_from_edge(&self, carrier: &Curve3<T>, span: (T, T)) -> Lever<T> {
        self.run_from(&EdgeLocus::of(carrier, span))
    }

    /// [`Self::run_from_edge`] of the edge whose locus is `locus`: a
    /// reader of several faces beside one edge builds the locus once.
    pub fn run_from(&self, locus: &EdgeLocus<T>) -> Lever<T> {
        Lever::of_consumed_extent(
            self.0
                .iter()
                .fold(T::zero(), |far, &p| far.max(locus.0.distance_below(p))),
        )
    }

    /// **[`Self::run_from_edge`] with every station read against each
    /// piece's whole cover** ([`Cover::distance_range`]), the reading
    /// [`Pieced`] shares the work of: a reference a row holds the run
    /// to, value for value.
    #[cfg(any(test, feature = "test-support"))]
    pub fn run_from_edge_by_covers(&self, carrier: &Curve3<T>, _span: (T, T)) -> Lever<T> {
        let locus = Locus::of(carrier);
        let covers: Vec<Option<Cover<T>>> = match &locus {
            Locus::About(_) => Vec::new(),
            Locus::Pieces { over, .. } => span_pieces(carrier, *over)
                .into_iter()
                .map(|(_, cover)| cover)
                .collect(),
        };
        let below = |p: Point3<T>| match &locus {
            Locus::About(_) => locus.distance_below(p),
            Locus::Pieces { .. } => covers
                .iter()
                .map(|cover| {
                    cover
                        .as_ref()
                        .map_or_else(T::zero, |c| c.distance_range(&Site::Point(p)).0)
                })
                .reduce(T::min)
                .unwrap_or_else(T::zero),
        };
        Lever::of_consumed_extent(self.0.iter().fold(T::zero(), |far, &p| far.max(below(p))))
    }

    /// The face's run from `vertex`: the farthest of its stations from
    /// it, each distance exact.
    pub fn run_from_vertex(&self, vertex: Point3<T>) -> Lever<T> {
        points_lever_from(vertex, self.0.iter().copied())
    }
}

/// **The least length of `w0 + t·(w1 − w0)` over `t` in `[0, 1]`**:
/// the length at the foot of the perpendicular from the origin, clamped
/// to the segment. Exact for a point (`w0 = w1`) and a segment through
/// the origin alike, at any lean.
///
/// The foot's parameter is a quotient by the segment's length squared,
/// floored at the least positive number so that a divisor whose
/// enclosure holds zero (a segment shorter than its ends' enclosures
/// are wide) still reads an ordinary enclosure, and clamped to the
/// segment. The floor moves the foot only where the segment is shorter
/// than `1e-154`, and the length by no more than that.
fn least_norm<T: Real>(w0: Vec3<T>, w1: Vec3<T>) -> T {
    let d = w1 - w0;
    let dd = d.dot(d).max(T::from_f64(f64::MIN_POSITIVE));
    let t = ((T::zero() - w0.dot(d)) / dd).max(T::zero()).min(T::one());
    (w0 + d * t).norm()
}

/// **One piece of an edge read as a segment**: the chord between the
/// carrier's points at the piece's ends, run on to the piece's cover's
/// range along it, with the piece's bulge off the chord's line. Every
/// point of the piece is within `bulge` of the segment `a..b`: its foot
/// on the chord's line lies in the cover's range along it, and it stands
/// no farther off the line than the cover does.
#[derive(Clone, Debug)]
struct Chord<T: Real> {
    a: Point3<T>,
    b: Point3<T>,
    /// The direction of the chord's line. A straight piece's is its
    /// edge's own: a piece of an edge held as an enclosure can be
    /// shorter than its ends' enclosures are wide, and the direction
    /// between them is then no direction.
    dir: UnitVec3<T>,
    /// The cover's FAR distance from the chord's line; `None` for a piece
    /// with no cover, which is then read as no distance from anything.
    bulge: Option<T>,
}

impl<T: SpanLocate> Chord<T> {
    /// A straight piece: the segment itself, along `dir`.
    fn straight(a: Point3<T>, b: Point3<T>, dir: UnitVec3<T>) -> Self {
        Self {
            a,
            b,
            dir,
            bulge: Some(T::zero()),
        }
    }

    /// A vertex, as a piece of no length: it is read FROM other pieces'
    /// lines only, so its own direction is never read.
    fn vertex(p: Point3<T>) -> Self {
        Self::straight(p, p, UnitVec3::exact_x())
    }

    /// The chord's line from `a`, and the range the piece spans along
    /// it.
    fn line(&self) -> (Line<T>, (T, T)) {
        let line = Line {
            origin: self.a,
            dir: self.dir,
        };
        let along = (self.b - self.a).dot(self.dir.get());
        (line, (along.min(T::zero()), along.max(T::zero())))
    }

    /// A curved piece of `carrier` over `(t0, t1)` under `cover`.
    fn curved(carrier: &Curve3<T>, (t0, t1): (T, T), cover: Option<Cover<T>>) -> Self {
        let (p, q) = (carrier.eval(t0), carrier.eval(t1));
        let dir = UnitVec3::chord(q - p).0;
        let Some(cover) = cover else {
            return Self {
                a: p,
                b: q,
                dir,
                bulge: None,
            };
        };
        let line = Line { origin: p, dir };
        let u = line.dir.get();
        let base = (p - Point3::origin()).dot(u);
        let (lo, hi) = cover.range_along(u);
        Self {
            a: line.at((lo - base).min(T::zero())),
            b: line.at((hi - base).max((q - p).norm())),
            dir,
            bulge: Some(cover.range_about(&Around::Line(line)).1),
        }
    }

    /// A piece of a circle's arc of radius `radius` between the angles
    /// `t0` and `t1`: its chord and its sagitta, `r·(1 − cos(Δ/2))`, in
    /// closed form. An arc under a half turn lies between its chord's
    /// ends along the chord, so the chord is not run on, and no cover is
    /// built or read.
    fn of_circle(carrier: &Curve3<T>, (t0, t1): (T, T), radius: T) -> Self {
        let (p, q) = (carrier.eval(t0), carrier.eval(t1));
        let half = (t1 - t0) * T::from_f64(0.5);
        Self {
            a: p,
            b: q,
            dir: UnitVec3::chord(q - p).0,
            bulge: Some(radius.abs() * (T::one() - half.cos())),
        }
    }

    /// **The least distance between this piece and `other`, from
    /// below**: the greater of the two pieces' readings off their own
    /// chords' lines ([`Self::off_line`]). One alone reads nothing where
    /// the other piece crosses its line beyond its end and runs back
    /// over it (an edge passing just under the end of a slanted one):
    /// off the line the offsets change side, and along it the ranges
    /// overlap. The segment crossed is then wholly to one side of the
    /// other's line, and that reading holds.
    fn below(&self, other: &Self) -> T {
        self.off_line(other).max(other.off_line(self))
    }

    /// The least distance between this piece and `other`, from below,
    /// read off this chord's line, differences first. A point of
    /// `other`'s segment has an offset off the line that is affine along
    /// the segment, so its length is at least the least of that affine
    /// map's ([`least_norm`]); and its coordinate along the line stands
    /// outside this chord's own range by at least the gap between the
    /// two ranges. The two are square to one
    /// another. Each piece is within its bulge of its segment, so both
    /// bulges come off. Exact for a point and for a parallel segment.
    ///
    /// Nothing is read through a cover's own near distance: a segment's
    /// from a line parallel to it divides by an enclosure holding zero,
    /// and an arc's from a line in the arc's plane reads zero.
    fn off_line(&self, other: &Self) -> T {
        let (Some(mine), Some(theirs)) = (self.bulge, other.bulge) else {
            return T::zero();
        };
        let (line, (lo, hi)) = self.line();
        let u = line.dir.get();
        let perp = least_norm(line.offset(other.a), line.offset(other.b));
        let (c0, c1) = ((other.a - self.a).dot(u), (other.b - self.a).dot(u));
        let out = (c0.min(c1) - hi).max(lo - c0.max(c1)).max(T::zero());
        ((perp.powi(2) + out.powi(2)).sqrt() - mine - theirs).max(T::zero())
    }

    /// **The least distance between this piece and the circle `core`,
    /// from below**: its segment's, less its bulge. Off the circle's axis
    /// a point of the segment has an offset affine along it, at least the
    /// least of that affine map's ([`least_norm`]) and at most the longer
    /// end's; along the axis its height lies between the two ends'. The
    /// circle is `|ρ − r|` off radially and the height off axially, the
    /// two square to one another. Differences first, and no quotient by
    /// the segment's lean off the axis: a segment parallel to the axis
    /// has none.
    fn below_circle(&self, core: &Core<T>) -> T {
        let Some(bulge) = self.bulge else {
            return T::zero();
        };
        let axis = Line {
            origin: core.axis.origin,
            dir: UnitVec3::chord(core.axis.dir.get()).0,
        };
        let u = axis.dir.get();
        let (w0, w1) = (axis.offset(self.a), axis.offset(self.b));
        let inner = least_norm(w0, w1);
        let outer = w0.norm().max(w1.norm());
        let r = core.radius.abs();
        let radial = (inner - r).max(r - outer).max(T::zero());
        let (h0, h1) = ((self.a - axis.origin).dot(u), (self.b - axis.origin).dot(u));
        let height = h0.min(h1).max(T::zero() - h0.max(h1)).max(T::zero());
        ((radial.powi(2) + height.powi(2)).sqrt() - bulge).max(T::zero())
    }

    /// The least distance between this piece and the point `p`, from
    /// below: `p`'s distance from the segment, less the bulge.
    fn below_point(&self, p: Point3<T>) -> T {
        let Some(bulge) = self.bulge else {
            return T::zero();
        };
        let (line, span) = self.line();
        (line.distance_within(p, span) - bulge).max(T::zero())
    }
}

/// **Which points a near run is measured FROM** ([`NearRun`]): the shared
/// cell, given explicitly. An edge's own span (the arc between its two
/// vertices) or a vertex shared alone. Whether an edge's near run should
/// be read from its span or from its whole carrier is not settled; the
/// caller states which it reads, and nothing in the bracket depends on
/// it but the pieces it is handed.
#[derive(Clone, Copy, Debug)]
pub enum RunFrom<'c, T: Real> {
    /// The edge on this carrier over this span.
    Span(&'c Curve3<T>, (T, T)),
    /// A vertex.
    Point(Point3<T>),
}

/// **A part of a face's boundary that does not meet what the face shares
/// with another** (a stranger, [`NearRun`]): which parts those are is
/// the caller's, by key.
#[derive(Clone, Copy, Debug)]
pub enum RunPart<'c, T: Real> {
    /// An edge on this carrier over this span.
    Edge(&'c Curve3<T>, (T, T)),
    /// An edge with no readable geometry: it reads as no distance from
    /// anything, and is never cut, so a run beside it does not rise.
    Unread,
    /// A vertex.
    Vertex(Point3<T>),
}

/// How many times each curved edge's span is halved for a near run's
/// first state ([`NearRun::of`]): four pieces. A line is one exact
/// piece, a point is never cut. A structure constant: verdicts are
/// pinned unchanged at two, four and eight pieces.
pub const NEAR_RUN_START_HALVINGS: u32 = 2;

#[cfg(any(test, feature = "test-support"))]
std::thread_local! {
    static START_HALVINGS: core::cell::Cell<Option<u32>> = const { core::cell::Cell::new(None) };
}

/// **`f` with every near run on this thread starting at `halvings`**
/// halvings of each curved edge, in place of [`NEAR_RUN_START_HALVINGS`]:
/// the door a row pins a whole body's verdict at several starts by.
#[cfg(any(test, feature = "test-support"))]
pub fn with_near_run_start<R>(halvings: u32, f: impl FnOnce() -> R) -> R {
    let was = START_HALVINGS.with(|s| s.replace(Some(halvings)));
    let out = f();
    START_HALVINGS.with(|s| s.set(was));
    out
}

fn start_halvings() -> u32 {
    #[cfg(any(test, feature = "test-support"))]
    if let Some(h) = START_HALVINGS.with(core::cell::Cell::get) {
        return h;
    }
    NEAR_RUN_START_HALVINGS
}

/// An edge or a point as a near run cuts it: its carrier, and what is
/// read about it whole.
#[derive(Clone, Debug)]
struct RunSide<T: Real> {
    /// `None` for a point, or a part with no readable geometry.
    carrier: Option<Curve3<T>>,
    /// The whole circle an arc of a circle lies on.
    round: Option<Core<T>>,
    /// An ellipse's gauge.
    gauge: Option<geom::cover::EllipseGauge<T>>,
    /// The edge's cover over its whole span, for a curved edge.
    whole: Option<Cover<T>>,
}

/// One piece of a side: its span (`None` for a point), its chord, and
/// points ON the curve (its ends and middle) for the high end.
#[derive(Clone, Debug)]
struct RunPiece<T: Real> {
    span: Option<(T, T)>,
    chord: Chord<T>,
    on: Vec<Point3<T>>,
}

/// A live pair: a piece of the shared cell against a piece of stranger
/// `of`, its distance from below and the least distance between their
/// points on the curves.
#[derive(Clone, Debug)]
struct RunPair<T: Real> {
    from: RunPiece<T>,
    of: usize,
    to: RunPiece<T>,
    low: T,
    /// An unread stranger's pair: it reads zero and is never cut.
    fixed: bool,
}

/// **The middle of a piece's span, as a cut**: where both ends are held
/// points, their middle taken in `f64` and entered as the constant it is,
/// so a cut of a span whose halvings round still has point ends (a
/// spline's piece over a window with a box end has no cover, and reads
/// nothing); otherwise the middle at the scalar.
fn cut_middle<T: SpanLocate>(t0: T, t1: T) -> T {
    match (t0.point_value(), t1.point_value()) {
        // from_f64: owed(the-near-runs-cutter-lifts-its-f64-parameters-to-the-runs-scalar) — a cut place read off the span's point ends
        (Some(a), Some(b)) => T::from_f64(geom::mid_param(a, b)),
        _ => geom::mid_param(t0, t1),
    }
}

/// **A span as a near run cuts it**: on a periodic spline, moved by whole
/// periods so it starts in the base turn, its ends entered as the
/// constants they are, where the carrier's own reading of a far turn
/// at a box scalar would give every piece box ends; any other span as
/// it is.
fn held_span<T: SpanLocate>(carrier: &Curve3<T>, (t0, t1): (T, T)) -> (T, T) {
    let Curve3::Periodic(spline) = carrier else {
        return (t0, t1);
    };
    let (Some(a), Some(b), Some(period), Some(lo)) = (
        t0.point_value(),
        t1.point_value(),
        spline.period().point_value(),
        spline.base_span_in().0.point_value(),
    ) else {
        return (t0, t1);
    };
    let turns = ((a - lo) / period).floor();
    if turns == 0.0 || !turns.is_finite() {
        return (t0, t1);
    }
    let shift = turns * period;
    // from_f64: owed(the-near-runs-cutter-lifts-its-f64-parameters-to-the-runs-scalar) — the cut's ends, shifted by whole turns at f64
    (T::from_f64(a - shift), T::from_f64(b - shift))
}

/// `span` in `2^halvings` pieces, each cut at its [`cut_middle`].
fn cut_halved<T: SpanLocate>(span: (T, T), halvings: u32) -> Vec<(T, T)> {
    let mut spans = vec![span];
    for _ in 0..halvings {
        spans = spans
            .into_iter()
            .flat_map(|(t0, t1)| {
                let mid = cut_middle(t0, t1);
                [(t0, mid), (mid, t1)]
            })
            .collect();
    }
    spans
}

/// The low end of `x`'s bracket, for ordering; poison reads lowest.
fn key_lo<T: SpanLocate>(x: T) -> f64 {
    x.structure_bracket()
        .map_or(f64::NEG_INFINITY, |(lo, _)| lo)
}

/// The high end of `x`'s bracket, for ordering; poison reads highest.
fn key_hi<T: SpanLocate>(x: T) -> f64 {
    x.structure_bracket().map_or(f64::INFINITY, |(_, hi)| hi)
}

/// **How far a face runs out from a shared cell to its nearest stranger,
/// as an enclosure** (`docs/DESIGN.md` `[topology.tiers]`): a low end
/// that is a distance from below and a high end that is a distance
/// between two points ON the two curves, refined by cutting the pair
/// that holds the low end until its caller's decision resolves
/// (`[tolerance.measure]`).
///
/// - **The low end** is the least, over the live pairs (a piece of the
///   shared cell against a piece of a stranger), of the pair's distance
///   from below, and never past the high end. A pair's reading is the
///   greatest of every bound that holds for it: the two chords' readings
///   off each other's lines ([`Chord::below`], [`Chord::below_point`]),
///   a straight piece or a point about a whole circle
///   ([`Chord::below_circle`]), a curved edge's whole cover about the
///   other's whole circle, an ellipse's gauge ([`piece_below`],
///   [`geom::cover::EllipseGauge::distance_below`]), and the low of the pair it was cut
///   from, so the low end never falls as pieces are cut.
/// - **The high end** is the least distance found between the ends and
///   middles of two pieces, each on its curve: a true distance between
///   a point of the shared cell and a point of a stranger.
/// - **One step** cuts the pair that holds the least low (the first in
///   the live list where several do) through its longer piece's middle
///   parameter (the shared side's where they are as long; a point never),
///   and drops every pair whose low is at or past the high end: such a
///   pair holds no point nearer than the high end, and the low end is
///   taken no higher than it.
///
/// **The bracket is a memo of one deterministic sequence**: its state
/// after `n` cuts is a function of the shared cell, the strangers in the
/// order handed and the start ([`NEAR_RUN_START_HALVINGS`]) alone, never
/// of who asked for the cuts or why. The live list is ordered by
/// stranger, then the shared piece's parameter, then the stranger
/// piece's; a cut pair's two halves take its place, the lower parameter
/// first.
///
/// Nothing here decides a sign: orderings read each enclosure's ends,
/// and the caller decides what the two ends mean.
#[derive(Clone, Debug)]
pub struct NearRun<T: Real> {
    from: RunSide<T>,
    strangers: Vec<(RunSide<T>, Option<T>)>,
    live: Vec<RunPair<T>>,
    high: Option<(T, usize)>,
    cuts: u32,
}

impl<T: SpanLocate> RunSide<T> {
    fn of(carrier: Option<&Curve3<T>>, span: Option<(T, T)>) -> Self {
        let Some(carrier) = carrier else {
            return Self {
                carrier: None,
                round: None,
                gauge: None,
                whole: None,
            };
        };
        let round = carrier
            .as_circle()
            .zip(centre_line(carrier))
            .map(|(circle, axis)| Core {
                axis,
                radius: circle.radius(),
            });
        let whole = match (carrier.as_line(), span) {
            (None, Some((t0, t1))) => carrier.cover_over(ParamWindow::new(t0, t1)).ok(),
            _ => None,
        };
        Self {
            carrier: Some(carrier.clone()),
            round,
            gauge: carrier.as_ellipse().map(|e| e.gauge_at(T::zero())),
            whole,
        }
    }

    fn is_line(&self) -> bool {
        self.carrier.as_ref().is_some_and(|c| c.as_line().is_some())
    }

    /// The piece of this side over `span`.
    fn piece(&self, (t0, t1): (T, T)) -> Option<RunPiece<T>> {
        let carrier = self.carrier.as_ref()?;
        let mid = cut_middle(t0, t1);
        let chord = if let Some(line) = carrier.as_line() {
            Chord::straight(carrier.eval(t0), carrier.eval(t1), line.dir)
        } else if let Some(circle) = &self.round {
            Chord::of_circle(carrier, (t0, t1), circle.radius)
        } else {
            Chord::curved(
                carrier,
                (t0, t1),
                carrier.cover_over(ParamWindow::new(t0, t1)).ok(),
            )
        };
        Some(RunPiece {
            span: Some((t0, t1)),
            chord,
            on: vec![carrier.eval(t0), carrier.eval(mid), carrier.eval(t1)],
        })
    }

    /// This side's first pieces: a line whole, a curve halved `halvings`
    /// times.
    fn start(&self, span: (T, T), halvings: u32) -> Vec<RunPiece<T>> {
        let halvings = if self.is_line() { 0 } else { halvings };
        cut_halved(span, halvings)
            .into_iter()
            .filter_map(|s| self.piece(s))
            .collect()
    }
}

impl<T: SpanLocate> RunPiece<T> {
    fn point(p: Point3<T>) -> Self {
        Self {
            span: None,
            chord: Chord::vertex(p),
            on: vec![p],
        }
    }

    fn length(&self) -> f64 {
        key_lo((self.chord.b - self.chord.a).norm())
    }

    /// Whether this piece can be cut: its span has a middle strictly
    /// inside it, and its chord is certainly longer than nothing. A piece
    /// shorter than its ends' rounding is at the floor no cut removes:
    /// its halves would have no direction and read nothing.
    fn cuttable(&self) -> bool {
        self.length() > 0.0
            && self.span.is_some_and(|(t0, t1)| {
                let mid = key_lo(cut_middle(t0, t1));
                key_hi(t0) < mid && mid < key_lo(t1)
            })
    }
}

impl<T: SpanLocate> NearRun<T> {
    /// **The bracket of the run from `from` to `strangers`**, at its
    /// first state; `None` where there is no stranger (the face runs to
    /// its own far side, and has no high end).
    #[must_use]
    pub fn of(from: RunFrom<'_, T>, strangers: &[RunPart<'_, T>]) -> Option<Self> {
        if strangers.is_empty() {
            return None;
        }
        let halvings = start_halvings();
        let (side, from_pieces) = match from {
            RunFrom::Span(carrier, span) => {
                let span = held_span(carrier, span);
                let side = RunSide::of(Some(carrier), Some(span));
                let pieces = side.start(span, halvings);
                (side, pieces)
            }
            RunFrom::Point(p) => (RunSide::of(None, None), vec![RunPiece::point(p)]),
        };
        let mut run = Self {
            from: side,
            strangers: Vec::with_capacity(strangers.len()),
            live: Vec::new(),
            high: None,
            cuts: 0,
        };
        for (of, part) in strangers.iter().enumerate() {
            let (side, pieces) = match *part {
                RunPart::Edge(carrier, span) => {
                    let span = held_span(carrier, span);
                    let side = RunSide::of(Some(carrier), Some(span));
                    let pieces = side.start(span, halvings);
                    (side, pieces)
                }
                RunPart::Unread => (RunSide::of(None, None), Vec::new()),
                RunPart::Vertex(p) => (RunSide::of(None, None), vec![RunPiece::point(p)]),
            };
            let whole = run.whole_reading(&side);
            run.strangers.push((side, whole));
            if matches!(part, RunPart::Unread) {
                // No distance from anything: a pair that reads zero and is
                // never cut.
                let point = from_pieces[0].clone();
                run.live.push(RunPair {
                    from: point.clone(),
                    of,
                    to: RunPiece {
                        span: None,
                        chord: point.chord,
                        on: Vec::new(),
                    },
                    low: T::zero(),
                    fixed: true,
                });
                continue;
            }
            for to in pieces {
                for from in &from_pieces {
                    let pair = run.pair(from.clone(), of, to.clone(), None);
                    run.live.push(pair);
                }
            }
        }
        run.prune();
        Some(run)
    }

    /// The low end: the least live pair's reading, never past the high
    /// end.
    #[must_use]
    pub fn low(&self) -> geom_core::Lever<T> {
        let least = self.live.iter().map(|p| p.low).reduce(T::min);
        let low = match (least, self.high) {
            (Some(l), Some((h, _))) => l.min(h),
            (Some(l), None) => l,
            (None, Some((h, _))) => h,
            (None, None) => T::zero(),
        };
        Lever::of_consumed_extent(low.max(T::zero()))
    }

    /// The high end: the least distance found between a point of the
    /// shared cell and a point of a stranger, and which stranger (its
    /// index in the list handed to [`Self::of`]). `None` where every
    /// stranger is unread.
    #[must_use]
    pub fn high(&self) -> Option<(T, usize)> {
        self.high
    }

    /// The cuts made so far.
    #[must_use]
    pub fn cuts(&self) -> u32 {
        self.cuts
    }

    /// **One cut**: the live pair holding the least low, through its
    /// longer piece. `false` where that pair cannot be cut (two points,
    /// an unread stranger, or pieces at their rounding's floor), and
    /// nothing is cut or counted.
    pub fn step(&mut self) -> bool {
        let Some(at) = self.least() else {
            return false;
        };
        let pair = &self.live[at];
        if pair.fixed {
            return false;
        }
        let (a, b) = (pair.from.cuttable(), pair.to.cuttable());
        let cut_from = match (a, b) {
            (false, false) => return false,
            (true, false) => true,
            (false, true) => false,
            (true, true) => pair.from.length() >= pair.to.length(),
        };
        let pair = self.live.remove(at);
        let (side, piece) = if cut_from {
            (&self.from, &pair.from)
        } else {
            (&self.strangers[pair.of].0, &pair.to)
        };
        let Some((t0, t1)) = piece.span else {
            unreachable!("a cuttable piece has a span");
        };
        let mid = cut_middle(t0, t1);
        let halves = [(t0, mid), (mid, t1)].map(|s| side.piece(s));
        let [Some(lower), Some(upper)] = halves else {
            unreachable!("a piece with a span is of a side with a carrier");
        };
        let made = [lower, upper].map(|half| {
            let (from, to) = if cut_from {
                (half, pair.to.clone())
            } else {
                (pair.from.clone(), half)
            };
            self.pair(from, pair.of, to, Some(pair.low))
        });
        let [lower, upper] = made;
        self.live.splice(at..at, [lower, upper]);
        self.cuts += 1;
        self.prune();
        true
    }

    /// **The bracket's whole state, as numbers**: its cuts, the bracket
    /// of its low and high ends, and each live pair's stranger, its two
    /// pieces' parameter spans (`None` for a point) and its low's bracket.
    /// Two brackets in one state read equal.
    #[cfg(any(test, feature = "test-support"))]
    #[must_use]
    pub fn state(&self) -> NearRunState {
        let bracket = |x: T| x.structure_bracket().unwrap_or((f64::NAN, f64::NAN));
        let span = |p: &RunPiece<T>| p.span.map(|(a, b)| (bracket(a), bracket(b)));
        NearRunState {
            cuts: self.cuts,
            low: bracket(self.low().length()),
            high: self.high.map(|(h, of)| (bracket(h), of)),
            live: self
                .live
                .iter()
                .map(|p| (p.of, span(&p.from), span(&p.to), bracket(p.low)))
                .collect(),
        }
    }

    /// The live pair holding the least low, the first in the list where
    /// several do.
    fn least(&self) -> Option<usize> {
        let mut best: Option<(usize, f64)> = None;
        for (k, pair) in self.live.iter().enumerate() {
            let key = key_lo(pair.low);
            if best.is_none_or(|(_, b)| key < b) {
                best = Some((k, key));
            }
        }
        best.map(|(k, _)| k)
    }

    /// Drop every pair whose low is at or past the high end.
    fn prune(&mut self) {
        if let Some((high, _)) = self.high {
            let high = key_hi(high);
            self.live.retain(|p| key_lo(p.low) < high);
        }
    }

    /// A stranger's reading about the shared cell's whole circle, or the
    /// shared cell's about the stranger's: each bounds every piece of the
    /// stranger.
    fn whole_reading(&self, to: &RunSide<T>) -> Option<T> {
        let about = |cover: &Option<Cover<T>>, circle: &Option<Core<T>>| {
            Some(
                cover
                    .as_ref()?
                    .range_about(&Around::Circle(*circle.as_ref()?))
                    .0,
            )
        };
        [
            about(&self.from.whole, &to.round),
            about(&to.whole, &self.from.round),
        ]
        .into_iter()
        .flatten()
        .reduce(T::max)
    }

    /// The pair `from` against `to` of stranger `of`, read; `floor` the
    /// low of the pair it was cut from. The high end and the bracket's
    /// high are read too.
    fn pair(
        &mut self,
        from: RunPiece<T>,
        of: usize,
        to: RunPiece<T>,
        floor: Option<T>,
    ) -> RunPair<T> {
        // A reading that is no enclosure (poison, or empty) bounds nothing
        // from below, and the pair reads no distance: it under-reads, it
        // is never skipped.
        let low = self.read(&from, of, &to, floor);
        let low = if low.structure_bracket().is_some() {
            low
        } else {
            T::zero()
        };
        let high = from
            .on
            .iter()
            .flat_map(|p| to.on.iter().map(move |q| (*p - *q).norm()))
            .filter(|h| h.structure_bracket().is_some())
            .reduce(|x, y| if key_hi(y) < key_hi(x) { y } else { x });
        if let Some(h) = high
            && self.high.is_none_or(|(best, _)| key_hi(h) < key_hi(best))
        {
            self.high = Some((h, of));
        }
        RunPair {
            from,
            of,
            to,
            low,
            fixed: false,
        }
    }

    /// The distance from below between `from` and `to` of stranger `of`:
    /// the greatest of every bound that holds for the two pieces, and of
    /// `floor`, the low of the pair they were cut from.
    fn read(&self, from: &RunPiece<T>, of: usize, to: &RunPiece<T>, floor: Option<T>) -> T {
        let (stranger, whole) = &self.strangers[of];
        let low = [*whole, floor]
            .into_iter()
            .flatten()
            .fold(T::zero(), T::max);
        let (a, b) = (&from.chord, &to.chord);
        match (from.span.is_some(), to.span.is_some()) {
            (true, true) => {
                let mut d = low.max(a.below(b));
                if let Some(circle) = &stranger.round {
                    d = d.max(a.below_circle(circle));
                }
                if let Some(circle) = &self.from.round {
                    d = d.max(b.below_circle(circle));
                }
                if let (Some(gauge), Some(bulge)) = (&self.from.gauge, b.bulge) {
                    d = d.max(piece_below(gauge, b.a, b.b, bulge));
                }
                if let (Some(gauge), Some(bulge)) = (&stranger.gauge, a.bulge) {
                    d = d.max(piece_below(gauge, a.a, a.b, bulge));
                }
                d
            }
            (true, false) => {
                // A vertex has no line of its own: it is read off the
                // shared piece's line, which is its distance from the
                // segment.
                let mut d = low.max(a.off_line(b));
                if let Some(circle) = &self.from.round {
                    d = d.max(b.below_circle(circle));
                }
                if let Some(gauge) = &self.from.gauge {
                    d = d.max(gauge.distance_below(b.a));
                }
                d
            }
            (false, true) => {
                let mut d = low.max(b.below_point(a.a));
                if let Some(circle) = &stranger.round {
                    d = d.max(a.below_circle(circle));
                }
                if let Some(gauge) = &stranger.gauge {
                    d = d.max(gauge.distance_below(a.a));
                }
                d
            }
            (false, false) => low.max((a.a - b.a).norm()),
        }
    }
}

/// A [`NearRun`]'s whole state, as numbers ([`NearRun::state`]).
#[cfg(any(test, feature = "test-support"))]
#[derive(Clone, Debug, PartialEq)]
pub struct NearRunState {
    /// The cuts made.
    pub cuts: u32,
    /// The low end's bracket.
    pub low: (f64, f64),
    /// The high end's bracket, and its stranger.
    pub high: Option<((f64, f64), usize)>,
    /// Each live pair: its stranger, the shared piece's span, the
    /// stranger piece's span, and its low's bracket.
    #[allow(clippy::type_complexity)]
    pub live: Vec<(
        usize,
        Option<SpanBrackets>,
        Option<SpanBrackets>,
        (f64, f64),
    )>,
}

/// A piece's parameter span, each end's bracket.
#[cfg(any(test, feature = "test-support"))]
pub type SpanBrackets = ((f64, f64), (f64, f64));

/// **The line a closed planar curve with a centre winds once about**:
/// through the centre of a circle, an ellipse or a spiric oval, square
/// to its plane; `None` for any other carrier.
///
/// The line is through the middle of the curve's points at parameters
/// `0` and `π`, along its tangent at `0` crossed with the chord between
/// them. On each of the three kinds those two points are the ends of an
/// axis of symmetry the tangent at `0` is square to, so the line is
/// square to the curve's plane through a point inside it (a conic's
/// centre; on a spiric oval, between its two crossings of its axis of
/// symmetry).
///
/// **What it is for.** A face that meets this line runs from the curve
/// at least as far as the line stands from it ([`oval_clearance`]):
/// every point of the line is at least that far from every point of the
/// curve. That is a lower bound of the face's run from an edge on the
/// curve, for a face whose stations, all on the curve, read none: a
/// disc on its rim, a cap, a tilted cut. Whether the face meets the
/// line is the caller's to show.
///
/// The face's run from the edge's middle, which reads a disc at its
/// diameter, is past the disc's true run, its radius, and so is no bound
/// from below.
pub fn centre_line<T: SpanLocate>(carrier: &Curve3<T>) -> Option<Line<T>> {
    if !is_centred_oval(carrier) {
        return None;
    }
    let (near, far) = (carrier.eval(T::zero()), carrier.eval(T::pi()));
    Some(Line {
        origin: oval_middle(carrier),
        dir: geom_core::UnitVec3::chord(carrier.deriv(T::zero()).cross(far - near)).0,
    })
}

/// **The middle of a centred oval's points at `0` and `π`**: an end of
/// each of its axes of symmetry, so its centre ([`is_centred_oval`]),
/// read off the curve and never off a stored centre.
fn oval_middle<T: SpanLocate>(carrier: &Curve3<T>) -> Point3<T> {
    carrier.eval(T::zero()).mid(carrier.eval(T::pi()))
}

/// **How far a closed curve stands from `line`**, from below: the
/// nearest any cover of its whole turn, in pieces ([`span_pieces`]),
/// stands to the line. A cover holds its piece, so that is never past
/// the curve's own distance. `None` for a carrier that is no closed
/// curve of one turn ([`centre_line`]'s kinds), or where a piece has no
/// cover.
pub fn oval_clearance<T: SpanLocate>(carrier: &Curve3<T>, line: Line<T>) -> Option<Lever<T>> {
    if !is_centred_oval(carrier) {
        return None;
    }
    span_pieced(carrier, one_turn())
        .1
        .nearest_from(&Site::Line(line))
        .into_iter()
        .reduce(|a, b| Some(a?.min(b?)))?
        .map(Lever::of_consumed_extent)
}

/// **Whether a carrier is a closed planar curve its points at `0` and
/// `π` are the ends of an axis of symmetry of**, with its tangent at `0`
/// square to that axis, closing over one turn of its parameter: a
/// circle, an ellipse, a spiric oval. A statement about the kind's
/// shape, which the kinds are matched for; no region is read here.
fn is_centred_oval<T: Real>(carrier: &Curve3<T>) -> bool {
    match carrier {
        Curve3::Circle(_) | Curve3::Ellipse(_) | Curve3::Spiric { .. } => true,
        Curve3::Line(_) | Curve3::Nurbs(_) | Curve3::Periodic(_) => false,
    }
}

/// One piece of a carrier's span, and its cover where it has one
/// ([`span_pieces`]).
pub type SpanPiece<T> = ((T, T), Option<Cover<T>>);

/// **A carrier over `span` in `2^` [`LOCUS_HALVINGS`] equal pieces**:
/// each piece's span and its cover, `None` for a piece with none.
pub fn span_pieces<T: SpanLocate>(carrier: &Curve3<T>, span: (T, T)) -> Vec<SpanPiece<T>> {
    span_cuts(span)
        .into_iter()
        .map(|(t0, t1)| ((t0, t1), carrier.cover_over(ParamWindow::new(t0, t1)).ok()))
        .collect()
}

/// **[`span_pieces`] read piece by piece** ([`Pieced`]): each piece's
/// span, and the pieces as one reader of many sites or directions.
pub fn span_pieced<T: SpanLocate>(carrier: &Curve3<T>, span: (T, T)) -> (Vec<(T, T)>, Pieced<T>) {
    let spans = span_cuts(span);
    let windows: Vec<ParamWindow<T>> = spans
        .iter()
        .map(|&(t0, t1)| ParamWindow::new(t0, t1))
        .collect();
    let pieces = carrier.pieces_over(&windows);
    (spans, pieces)
}

/// `span` halved [`LOCUS_HALVINGS`] times: the pieces' spans, in order.
fn span_cuts<T: Real>(span: (T, T)) -> Vec<(T, T)> {
    halved(span, LOCUS_HALVINGS)
}

/// `span` in `2^halvings` equal pieces.
fn halved<T: Real>(span: (T, T), halvings: u32) -> Vec<(T, T)> {
    let mut spans = vec![span];
    for _ in 0..halvings {
        spans = spans
            .into_iter()
            .flat_map(|(t0, t1)| {
                let mid = geom::mid_param(t0, t1);
                [(t0, mid), (mid, t1)]
            })
            .collect();
    }
    spans
}

/// How many times a span is halved into pieces ([`span_pieces`]).
const LOCUS_HALVINGS: u32 = 6;

/// **A shared edge's locus, as a distance from below is read from it**
/// ([`BoundaryStations::run_from`]): built once for an edge and read by
/// each face beside it.
#[derive(Clone, Debug)]
pub struct EdgeLocus<T: Real>(Locus<T>);

impl<T: SpanLocate> EdgeLocus<T> {
    /// The locus of an edge on `carrier`: the carrier whole, whatever
    /// the edge's span on it.
    pub fn of(carrier: &Curve3<T>, _span: (T, T)) -> Self {
        Self(Locus::of(carrier))
    }
}

/// Each station is read as its own one-point cover about the locus, or
/// against the locus's pieces' covers ([`Cover::range_about`],
/// [`Pieced::nearest_from`]).
#[derive(Clone, Debug)]
enum Locus<T: Real> {
    /// A line or a circle, whole: the station's distance about it,
    /// exact. A face's run along the line or round the circle is no
    /// distance from it.
    About(Around<T>),
    /// Any other carrier, over the span `over` of its parameter that
    /// holds the whole curve once ([`Locus::of`]), in `2^`
    /// [`LOCUS_HALVINGS`] pieces: the nearest any piece's cover stands
    /// to the station. A cover holds its piece, so that is never past
    /// the distance from the curve. A piece with no cover reads zero.
    Pieces {
        // Read only by `run_from_edge_by_covers`, a test-support reference.
        #[cfg_attr(not(any(test, feature = "test-support")), allow(dead_code))]
        over: (T, T),
        pieces: Pieced<T>,
    },
}

/// **How far a piece stands from an ellipse, from below**: every point
/// of the piece within `bulge` of the segment `a..b` ([`Chord`]). Along
/// the segment the foot's coordinates ([`geom::cover::EllipseGauge::coords`])
/// run affinely, so its gauge `g` is at least their least norm
/// ([`least_norm`]) and at most the greater end's, and `|1 − g|` is at
/// least how far that range stands from one; its height is at least the
/// nearer end's where both ends are on one side of the plane, and zero
/// otherwise. With those two the point form
/// ([`geom::cover::EllipseGauge::distance_below`]) bounds each point of
/// the segment, and a point of the piece stands at most `bulge` nearer.
/// An ellipse whose least semi-axis is not positive reads zero.
fn piece_below<T: Real>(
    gauge: &geom::cover::EllipseGauge<T>,
    a: Point3<T>,
    b: Point3<T>,
    bulge: T,
) -> T {
    let zero = T::zero();
    let sigma = gauge.sigma();
    let ((s0, t0, h0), (s1, t1, h1)) = (gauge.coords(a), gauge.coords(b));
    let least = least_norm(Vec3::new(s0, t0, zero), Vec3::new(s1, t1, zero));
    let most = (s0.powi(2) + t0.powi(2))
        .sqrt()
        .max((s1.powi(2) + t1.powi(2)).sqrt());
    let off = (least - T::one()).max(T::one() - most).max(zero);
    let height = h0.min(h1).max((zero - h0).min(zero - h1)).max(zero);
    let across = sigma * off;
    let reading = ((height.powi(2) + across.powi(2)).sqrt() - bulge).max(zero);
    sigma.select_le_zero(zero, reading)
}

/// One turn of a closed conic's or a spiric oval's parameter.
fn one_turn<T: Real>() -> (T, T) {
    (T::zero(), T::tau())
}

impl<T: SpanLocate> Locus<T> {
    /// **A shared edge's locus is its carrier whole**, whatever the
    /// edge's span on it: a station's distance from the curve, wherever
    /// along it the station's foot lies, so a face's extent along the
    /// edge is no lever. Reading the whole carrier is the conservative
    /// choice, a lever no longer than the edge's arc alone would read:
    /// where the carrier lies on both faces' surfaces past the edge's
    /// ends it is what they share there, which is so of the spline seams
    /// measured and checked by nothing here.
    ///
    /// A line and a circle are read about themselves, exactly. A closed
    /// conic and a spiric oval are pieced over one turn of their
    /// parameter, a clamped spline over its domain as held, and a
    /// periodic one over its base turn, whose ends are held points: any
    /// one period is the whole loop.
    fn of(carrier: &Curve3<T>) -> Self {
        let pieced = |over: (T, T)| Self::Pieces {
            over,
            pieces: span_pieced(carrier, over).1,
        };
        match carrier {
            Curve3::Line(line) => Self::About(Around::Line(*line)),
            // A circle's axis is read off its own points, as any closed
            // curve's centre line is, and not off its stored frame.
            Curve3::Circle(circle) => centre_line(carrier).map_or_else(
                || pieced(one_turn()),
                |axis| {
                    Self::About(Around::Circle(Core {
                        axis,
                        radius: circle.radius(),
                    }))
                },
            ),
            Curve3::Ellipse(_) | Curve3::Spiric { .. } => pieced(one_turn()),
            Curve3::Nurbs(spline) => pieced(spline.knot_values().domain()),
            Curve3::Periodic(spline) => pieced(spline.base_span_in()),
        }
    }

    /// A distance `p` stands from the locus, never past the true one.
    fn distance_below(&self, p: Point3<T>) -> T {
        match self {
            // One point's range about a line or a circle is its distance;
            // a station held as a box is read at its nearest.
            Self::About(around) => {
                Cover::points(vec![p]).map_or_else(T::zero, |at| at.range_about(around).0)
            }
            Self::Pieces { pieces, .. } => pieces
                .nearest_from(&Site::Point(p))
                .into_iter()
                .map(|near| near.unwrap_or_else(T::zero))
                .reduce(T::min)
                .unwrap_or_else(T::zero),
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod locus_fuzz;

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;
    use geom::Surface;

    /// The six signed coordinates toward the session box's faces, `+x`,
    /// `-x`, `+y`, `-y`, `+z`, `-z`.
    fn toward_each_face(
        carrier: &Curve3<f64>,
        span: (f64, f64),
        world_box: Option<(Point3<f64>, Point3<f64>)>,
    ) -> [f64; 6] {
        edge_coordinate_along_below(
            carrier,
            span,
            world_box,
            [
                &|p: Point3<f64>| p.x,
                &|p: Point3<f64>| -p.x,
                &|p: Point3<f64>| p.y,
                &|p: Point3<f64>| -p.y,
                &|p: Point3<f64>| p.z,
                &|p: Point3<f64>| -p.z,
            ],
        )
    }

    /// **The sampled arm reads signed coordinates, not distances**,
    /// against the curves' own extremes worked by hand: an ellipse out on
    /// the box's diagonal, centred at `(700, 700, 0)` with semi-axes 150
    /// along `x` and 100 along `y`, reaches `x = 850` (its sample at
    /// `t = 0`) and `y = 800` (at `t = π/2`, a sample), and nowhere
    /// negative, so `-x`, `-y` and both `z` read zero; its points reach
    /// about 1.14 km from the origin, so a distance read there would be
    /// past the box. A line with no cover reads its samples, never
    /// poison: from the origin along `(1, 1, 0)` for 1200 m, `1200/√2`
    /// toward `+x` and `+y`. *Breaks if* the sampled arm reads `norm()`,
    /// or misses a sign.
    #[test]
    fn an_edge_out_on_the_diagonal_reads_each_signed_coordinate() {
        let ellipse = Curve3::Ellipse(geom::Ellipse::new(
            geom::Frame::new(
                Point3::new(700.0, 700.0, 0.0),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
            geom_core::Size::fixture(150.0),
            geom_core::Size::fixture(100.0),
        ));
        let read = toward_each_face(&ellipse, (0.0, core::f64::consts::TAU), None);
        for (got, want) in read.into_iter().zip([850.0, 0.0, 800.0, 0.0, 0.0, 0.0]) {
            assert!((got - want).abs() < 1e-9, "{read:?}");
        }
        let line = Curve3::Line(geom::Line {
            origin: Point3::new(0.0, 0.0, 0.0),
            dir: geom_core::UnitVec3::squared(Vec3::new(1.0, 1.0, 0.0)),
        });
        let read = toward_each_face(&line, (0.0, 1200.0), None);
        let far = 1200.0 / 2f64.sqrt();
        for (got, want) in read.into_iter().zip([far, 0.0, far, 0.0, 0.0, 0.0]) {
            assert!(
                (got - want).abs() < 1e-9,
                "an uncovered line reads its samples: {read:?}"
            );
        }
    }

    /// **The exact arm reads the cover's corners, not the samples**: a
    /// line from `(-3, 2, -5)` along `x`, handed the box its segment over
    /// `[0, 10]` spans, reads each signed coordinate at that box's
    /// corners, worked by hand: `7` toward `+x`, `3` toward `-x`, `2`
    /// toward `+y`, `0` toward `-y` (never below zero), `0` toward `+z`,
    /// `5` toward `-z`; an ellipse handed a box past its own points
    /// reads its samples instead. *Breaks if* the corner arm reads one
    /// corner alone, or the box of a carrier whose cover is not its own.
    #[test]
    fn an_exact_cover_reads_each_signed_coordinate_at_its_corners() {
        let line = Curve3::Line(geom::Line {
            origin: Point3::new(-3.0, 2.0, -5.0),
            dir: geom_core::UnitVec3::squared(Vec3::new(1.0, 0.0, 0.0)),
        });
        let span = (Point3::new(-3.0, 2.0, -5.0), Point3::new(7.0, 2.0, -5.0));
        let read = toward_each_face(&line, (0.0, 10.0), Some(span));
        assert_eq!(read, [7.0, 3.0, 2.0, 0.0, 0.0, 5.0]);
        let ellipse = Curve3::Ellipse(geom::Ellipse::new(
            geom::Frame::new(
                Point3::new(0.0, 0.0, 0.0),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
            geom_core::Size::fixture(2.0),
            geom_core::Size::fixture(1.0),
        ));
        let loose = (
            Point3::new(-50.0, -50.0, -50.0),
            Point3::new(50.0, 50.0, 50.0),
        );
        let read = toward_each_face(&ellipse, (0.0, core::f64::consts::TAU), Some(loose));
        for (got, want) in read.into_iter().zip([2.0, 2.0, 1.0, 1.0, 0.0, 0.0]) {
            assert!(
                (got - want).abs() < 1e-9,
                "an inexact cover reads samples: {read:?}"
            );
        }
    }

    /// **A conic span's lever reaches every point of the span** from any
    /// pivot, and over a whole turn of a circle it is that circle's
    /// farthest point.
    #[test]
    fn a_conic_spans_lever_reaches_every_point() {
        let pivot = Point3::new(0.3, -0.2, 0.7);
        for carrier in [
            Curve3::circle(
                Point3::new(1.0, 2.0, 0.0),
                Vec3::new(0.0, 0.0, 1.0),
                geom_core::Size::fixture(1.5),
                Vec3::new(1.0, 0.0, 0.0),
            ),
            Curve3::Ellipse(geom::Ellipse::new(
                geom::Frame::new(
                    Point3::new(-1.0, 0.5, 0.2),
                    Vec3::new(0.0, 0.0, 1.0),
                    Vec3::new(1.0, 0.0, 0.0),
                ),
                geom_core::Size::fixture(0.6),
                geom_core::Size::fixture(1.4),
            )),
        ] {
            for t1 in [1.0, core::f64::consts::TAU] {
                let lever = Reach::of_span(&carrier, (0.0, t1))
                    .expect("the span is covered")
                    .lever_from(pivot)
                    .length();
                let mut farthest = 0.0_f64;
                for k in 0..=720 {
                    let t = t1 * f64::from(k) / 720.0;
                    let far = (carrier.eval(t) - pivot).norm();
                    farthest = farthest.max(far);
                    assert!(
                        lever >= far,
                        "{carrier:?}: {lever} falls short of {far} at {t}"
                    );
                }
                if let (Curve3::Circle(c), true) = (&carrier, t1 > 1.0) {
                    // The whole circle's farthest point from the pivot, exactly:
                    // `√(h² + (ρ + r)²)`, `h` off its plane, `ρ` across it.
                    let w = pivot - c.frame().origin();
                    let h = w.dot(c.frame().axis());
                    let rho = (w - c.frame().axis() * h).norm();
                    let exact = (h * h + (rho + c.radius()).powi(2)).sqrt();
                    assert!(
                        (lever - exact).abs() <= 1e-12 && farthest <= exact,
                        "{carrier:?}: {lever} is not the circle's farthest point {exact}"
                    );
                }
            }
        }
    }

    /// The farthest `carrier` stands from `pivot` over `[t0, t1]`: 4,000
    /// samples, each local maximum refined by golden section.
    fn farthest_over(carrier: &Curve3<f64>, (t0, t1): (f64, f64), pivot: Point3<f64>) -> f64 {
        let d = |t: f64| (carrier.eval(t) - pivot).norm();
        let n = 4_000;
        let ts: Vec<f64> = (0..=n)
            .map(|k| t0 + (t1 - t0) * f64::from(k) / f64::from(n))
            .collect();
        let ds: Vec<f64> = ts.iter().map(|&t| d(t)).collect();
        let mut best = ds.iter().copied().fold(0.0_f64, f64::max);
        for k in 0..ds.len() {
            let (below, above) = (k.saturating_sub(1), (k + 1).min(ds.len() - 1));
            if ds[k] >= ds[below] && ds[k] >= ds[above] {
                let (mut lo, mut hi) = (ts[below], ts[above]);
                for _ in 0..80 {
                    let g = geom_core::GOLDEN_SECTION;
                    let (m1, m2) = (lo + (hi - lo) * (1.0 - g), lo + (hi - lo) * g);
                    if d(m1) < d(m2) {
                        lo = m1;
                    } else {
                        hi = m2;
                    }
                }
                best = best.max(d(0.5 * (lo + hi)));
            }
        }
        best
    }

    #[test]
    fn a_conic_arcs_reach_is_its_farthest_point_over_the_span() {
        let off = Point3::new(1e3, -1e3, 1e3);
        let tilted = Vec3::new(0.6, 0.0, 0.8);
        for r in [1e-3, 1.0, 1e3] {
            let carriers = [
                Curve3::circle(
                    off,
                    tilted,
                    geom_core::Size::fixture(r),
                    Vec3::new(0.0, 1.0, 0.0),
                ),
                Curve3::Ellipse(geom::Ellipse::new(
                    geom::Frame::new(off, tilted, Vec3::new(-0.8, 0.0, 0.6)),
                    geom_core::Size::fixture(2.0 * r),
                    geom_core::Size::fixture(0.7 * r),
                )),
            ];
            for carrier in carriers {
                let (a, b) = match carrier {
                    Curve3::Circle(circle) => {
                        let radius = circle.radius();
                        (radius, radius)
                    }
                    Curve3::Ellipse(ellipse) => {
                        let (semi_u, semi_v) = (ellipse.semi_u(), ellipse.semi_v());
                        (semi_u, semi_v)
                    }
                    _ => unreachable!(),
                };
                let big = a.max(b);
                for (t0, t1) in [
                    (0.3, 0.31),
                    (1.0, 1.05),
                    (-0.2, -0.1),
                    (2.0, 2.5),
                    (2.5, 2.0),
                    (0.4, 0.4 + core::f64::consts::TAU),
                    (0.4, 0.4 + 1.5 * core::f64::consts::TAU),
                ] {
                    let start = carrier.eval(t0);
                    let tm = t0 + 0.375 * (t1 - t0);
                    let outward = carrier.eval(tm) - off;
                    // The conic's outward normal at `tm`: a pivot far
                    // against it has its farthest point there.
                    let crest_normal = {
                        let (u, k) = match carrier {
                            Curve3::Circle(_) | Curve3::Ellipse(_) => {
                                let frame = carrier.frame().unwrap();
                                (frame.u_ref(), frame.axis())
                            }
                            _ => unreachable!(),
                        };
                        (u * (tm.cos() / a) + k.cross(u) * (tm.sin() / b)).normalize()
                    };
                    let normal = tilted.normalize();
                    for pivot in [
                        start,
                        off - outward * 3.0,
                        off - crest_normal * (1e6 * big),
                        off + outward * 0.999,
                        start + normal * (2.0 * r),
                    ] {
                        let reach =
                            Reach::of_span(&carrier, (t0, t1)).expect("the span is covered");
                        let got = reach.lever_from(pivot).length();
                        let far = farthest_over(&carrier, (t0, t1), pivot);
                        let ulps = 1e-15
                            * ((off - Point3::origin()).norm()
                                + (pivot - Point3::origin()).norm()
                                + big);
                        let span = (t1 - t0).abs().min(core::f64::consts::TAU);
                        let slack = match carrier {
                            Curve3::Circle(..) => 0.0,
                            _ => (1.0 - (span / 8.0).cos()) * big,
                        };
                        let label = format!("{carrier:?} over [{t0}, {t1}] from {pivot:?}");
                        assert!(
                            got >= far - ulps,
                            "{label}: {got} falls short of the sampled {far}"
                        );
                        assert!(
                            got <= far + slack + ulps,
                            "{label}: {got} passes the sampled {far} by more than {slack}"
                        );
                    }
                }
            }
        }
    }

    /// The farthest `|(x − pivot)·axis|` over `carrier` sampled on
    /// `[t0, t1]`.
    fn sampled_along(
        carrier: &Curve3<f64>,
        (t0, t1): (f64, f64),
        pivot: Point3<f64>,
        axis: Vec3<f64>,
    ) -> f64 {
        (0..=20_000)
            .map(|k| {
                let t = t0 + (t1 - t0) * f64::from(k) / 20_000.0;
                (carrier.eval(t) - pivot).dot(axis).abs()
            })
            .fold(0.0_f64, f64::max)
    }

    /// The farthest `reach` stands from `pivot` along `axis`, either way.
    fn axial(reach: &Reach<f64>, pivot: Point3<f64>, axis: Vec3<f64>) -> f64 {
        let (lo, hi) = reach.range_along(pivot, axis);
        hi.max(-lo)
    }

    /// **A conic arc's axial lever is the farthest it reaches along the
    /// axis over its span**, to sampling: never short of a sampled
    /// point, and within sampling of the farthest, on arcs whose crests
    /// lie inside, outside and astride the span, a whole turn, a span
    /// past one, and a span stored backwards, read from a pivot above
    /// the conics (the low crest binds) and one far below them (the high
    /// crest binds), with a short arc about each crest. A whole-turn
    /// support over-reaches every arc that misses a crest; a lever that
    /// dropped either crest falls short of the arc about it.
    #[test]
    fn a_conic_arcs_axial_lever_is_its_reach_over_the_span() {
        let axis = Vec3::new(0.2, -0.3, 1.0).normalize();
        let tilted = Vec3::new(0.6, 0.0, 0.8);
        let carriers = [
            Curve3::circle(
                Point3::new(1.0, 2.0, 0.0),
                tilted,
                geom_core::Size::fixture(1.5),
                Vec3::new(0.0, 1.0, 0.0),
            ),
            Curve3::Ellipse(geom::Ellipse::new(
                geom::Frame::new(
                    Point3::new(-1.0, 0.5, 0.2),
                    tilted,
                    Vec3::new(-0.8, 0.0, 0.6),
                ),
                geom_core::Size::fixture(2.0),
                geom_core::Size::fixture(0.7),
            )),
            Curve3::Ellipse(geom::Ellipse::new(
                geom::Frame::new(
                    Point3::new(-1.0, 0.5, 0.2),
                    tilted,
                    Vec3::new(-0.8, 0.0, 0.6),
                ),
                geom_core::Size::fixture(0.7),
                geom_core::Size::fixture(2.0),
            )),
        ];
        let tau = core::f64::consts::TAU;
        let spans = [
            (0.0, tau),
            (0.0, 1.0),
            (1.0, 2.5),
            (2.0, 4.0),
            (3.5, 6.0),
            (-1.0, 0.4),
            (5.0, 5.0 + tau + 0.5),
            (4.0, 1.0),
        ];
        let mut short = 0;
        let mut crests = [0, 0];
        for (side, pivot) in [Point3::new(0.3, -0.2, 0.7), Point3::new(0.0, 0.0, -5.0)]
            .into_iter()
            .enumerate()
        {
            for carrier in &carriers {
                // The arcs about each crest of the sinusoid along the axis.
                let along = |t: f64| (carrier.eval(t) - pivot).dot(axis);
                let grid = (0..7200).map(|k| tau * f64::from(k) / 7200.0);
                let high = grid
                    .clone()
                    .fold(0.0, |b, t| if along(t) > along(b) { t } else { b });
                let low = grid.fold(0.0, |b, t| if along(t) < along(b) { t } else { b });
                let about = [(high - 0.3, high + 0.3), (low - 0.3, low + 0.3)];
                for span in spans.into_iter().chain(about) {
                    let lever = axial(
                        &Reach::of_span(carrier, (span.0, span.1)).expect("the span is covered"),
                        pivot,
                        axis,
                    );
                    let far = sampled_along(carrier, span, pivot, axis);
                    assert!(
                        lever >= far * (1.0 - 1e-12) && lever - far < 1e-6,
                        "{carrier:?} over {span:?} from {pivot:?}: lever {lever} against the \
                         farthest sampled {far}"
                    );
                    let whole = sampled_along(carrier, (0.0, tau), pivot, axis);
                    short += usize::from(far < whole - 1e-3);
                }
                // Which crest binds the arc about the high one, past its ends.
                let (t0, t1) = about[0];
                let ends = along(t0).abs().max(along(t1).abs());
                if along(high).abs() > ends + 1e-3 {
                    crests[side] += 1;
                }
            }
        }
        assert!(
            crests[1] == 3,
            "the high crest binds every arc about it from below: {crests:?}"
        );
        assert!(short >= 6, "the arcs that miss a crest: {short}");
    }

    /// **A spiric's and a spline's axial levers are their bounds' own
    /// support, and reach the carrier.** A spiric oval read along its
    /// torus's axis reaches the torus's support `r` at `v = π/2`, so its
    /// lever is the farthest sampled point exactly; a lever short of
    /// the minor radius, or one round the torus (`R + r`), misses it. A
    /// clamped cubic read along `z` peaks at its last control point,
    /// which it interpolates; its lever is that, where the control
    /// points' Euclidean reach over-reaches.
    #[test]
    fn a_spiric_and_a_splines_axial_levers_reach_the_carrier() {
        let z = Vec3::new(0.0, 0.0, 1.0);
        let pivot = Point3::new(0.4, -0.3, 0.25);
        let spiric = Curve3::Spiric {
            frame: geom::Frame::new(Point3::new(0.0, 0.0, 0.0), z, Vec3::new(1.0, 0.0, 0.0)),
            ring: geom::RingTorus::fixture(2.0, 0.5, geom_core::Tol::witness()),
            offset: 0.7,
        };
        let tau = core::f64::consts::TAU;
        let lever = axial(
            &Reach::of_span(&spiric, (0.0, tau)).expect("the span is covered"),
            pivot,
            z,
        );
        let far = sampled_along(&spiric, (0.0, tau), pivot, z);
        assert!(
            lever >= far && lever - far < 1e-6,
            "spiric: lever {lever} against the farthest sampled {far}"
        );
        use geom_core::KnotVector;
        let knots = KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0], 3).unwrap();
        let control = vec![
            Point3::new(0.0, 0.0, 0.0),
            Point3::new(2.0, 1.0, 0.5),
            Point3::new(1.0, -2.0, 1.0),
            Point3::new(0.5, 0.5, 2.0),
        ];
        let spline = Curve3::Nurbs(std::sync::Arc::new(
            geom::NurbsCurve3::new(knots, control, vec![1.0; 4]).unwrap(),
        ));
        let lever = axial(
            &Reach::of_span(&spline, (0.0, 1.0)).expect("the span is covered"),
            pivot,
            z,
        );
        let far = sampled_along(&spline, (0.0, 1.0), pivot, z);
        assert!(
            lever >= far && lever - far < 1e-12,
            "spline: lever {lever} against the farthest sampled {far}"
        );
    }

    /// **A face's turn lever covers its reading point's own distance
    /// across the wall from the hinge.** A face read at `(1, 0, 0)` that
    /// reaches nothing from there, against a hinge through the origin on
    /// the plane of normal `(cos β, 0, sin β)`: the reading point stands 1
    /// across the wall from the hinge, which the turn moves by
    /// `(1 − cos β)`, so the lever is `(1 − cos β)/sin β`, at every tilt up
    /// to a right angle. At an exact right angle, whose normal names no
    /// direction across the wall (`n − c·a` is zero), it falls back to the
    /// point's distance off the axis rather than reading that zero, as it
    /// does where the normal lies on a tilted axis to rounding and `cos`
    /// read from `c` is ~1e-8. Every reach but a face reads no turn.
    #[test]
    fn a_faces_turn_lever_covers_its_reading_points_offset_from_the_hinge() {
        let at = Point3::new(1.0, 0.0, 0.0);
        let face = Reach::of_face(at, (0.0, 0.0), ExtentBall::point(Point3::origin()).lever());
        let a = Vec3::new(0.0, 0.0, 1.0);
        let tilts = [1e-4_f64, 0.3, 1.0, core::f64::consts::FRAC_PI_2].map(f64::sin_cos);
        for (c, cos) in tilts.into_iter().chain([(1.0, 0.0)]) {
            let beta = c.atan2(cos);
            let n = Vec3::new(cos, 0.0, c);
            let lever = face
                .turn_lever(
                    Point3::new(0.0, 0.0, 0.0),
                    (n, geom::stated_direction(a)),
                    c,
                    cos,
                )
                .length();
            let want = c / (1.0 + cos);
            assert!(
                (lever - want).abs() <= 1e-12 * want.max(1e-12),
                "β = {beta}: lever {lever}, the point's turn {want}"
            );
        }
        // The normal on a tilted axis, `c = n·a` a rounding under 1, so
        // `cos` read from `c` is ~1e-8 while `n − c·a` names no direction
        // across the wall: the lever reaches the point's distance off the
        // axis.
        let tilted = Vec3::new(0.3, 0.4, 0.5).normalize();
        let c = tilted.dot(tilted);
        let cos = (1.0 - c * c).max(0.0).sqrt();
        assert!(cos > 0.0, "the witness's `c` rounds under 1");
        let off = tilted.cross(Vec3::new(1.0, 0.0, 0.0)).normalize();
        let leaning = Reach::of_face(
            Point3::origin() + off,
            (0.0, 0.0),
            ExtentBall::point(Point3::origin()).lever(),
        );
        let lever = leaning
            .turn_lever(
                Point3::origin(),
                (tilted, geom::stated_direction(tilted)),
                c,
                cos,
            )
            .length();
        let want = c / (1.0 + cos);
        assert!(
            lever >= want * (1.0 - 1e-12),
            "a normal on the axis to rounding: lever {lever}, the point's turn {want}"
        );
        let measured = Reach::fixture(at, 1.0);
        let n = Vec3::new(0.0, 0.0, 1.0);
        assert_eq!(
            measured
                .turn_lever(
                    Point3::new(0.0, 0.0, 0.0),
                    (n, geom::stated_direction(a)),
                    1.0,
                    0.0
                )
                .length(),
            0.0
        );
    }

    fn xyz(p: Point3<f64>) -> [f64; 3] {
        [p.x, p.y, p.z]
    }

    /// The torus's lever from its own centre is `R + r`, to the cover's
    /// rounding charge and never short of it: the farthest any point of
    /// the ring stands from the pivot its axis turns on.
    #[test]
    fn a_torus_levers_at_its_outer_radius() {
        let torus = Surface::Torus {
            frame: geom::Frame::new(
                Point3::new(1.0, 2.0, 3.0),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
            ring: geom::RingTorus::fixture(2.0, 0.5, geom_core::Tol::witness()),
        };
        let ball = ExtentBall::of_cover(&torus.cover().unwrap());
        for (pivot, want) in [((1.0, 2.0, 3.0), 2.5), ((1.0, 2.0, 7.0), 6.5)] {
            let got = ball
                .lever_from(Point3::new(pivot.0, pivot.1, pivot.2))
                .length();
            assert!(
                got >= want && got - want < 1e-13,
                "from {pivot:?}: {got} against {want}"
            );
        }
    }

    /// **An entity with no cover reads the poison ball**, which no
    /// lever reads past: [`ExtentBall::of_covered`] of `None`, and the
    /// ball about a point of a region with no cover. A finite ball here
    /// would lever a reading over a region nobody bounded.
    #[test]
    fn an_entity_with_no_cover_reads_the_poison_ball() {
        let at = Point3::new(1.0, 2.0, 3.0);
        for (label, ball) in [
            ("of_covered", ExtentBall::<f64>::of_covered(None)),
            ("of_cover_from", ExtentBall::of_cover_from(None, at)),
        ] {
            assert!(ball.readable().is_none(), "{label}: {ball:?} reads");
            assert!(
                ball.lever_from(at).length().is_poison(),
                "{label}: its lever from a point is not poison"
            );
        }
        let covered = Surface::Sphere {
            frame: geom::Frame::new(at, Vec3::new(0.0, 0.0, 1.0), Vec3::new(1.0, 0.0, 0.0)),
            radius: geom::Radius::fixture(2.0, geom_core::Tol::witness()),
        }
        .cover()
        .unwrap();
        let ball = ExtentBall::of_covered(Some(&covered));
        assert!(
            (ball.radius() - 2.0).abs() < 1e-12,
            "a sphere's cover reads its own ball, got {ball:?}"
        );
    }

    /// **A short arc far from its centre levers from a point of the
    /// arc**: a 1 m arc of a 1 km circle. Its ball and its foot's lever
    /// are read about the arc, so they reach a metre and not the
    /// kilometre to the circle's centre, a point outside the region
    /// consumed: on an axis across its plane through the arc's middle,
    /// and on an axis in its plane through the circle's centre, whose
    /// foot of the centre levers about 1000 m. Red against a conic's
    /// pivot read at the foot of its centre.
    #[test]
    fn a_short_arc_far_from_its_centre_levers_from_the_arc() {
        let r = 1000.0;
        let arc = Curve3::circle(
            Point3::origin(),
            Vec3::new(0.0, 0.0, 1.0),
            geom_core::Size::fixture(r),
            Vec3::new(1.0, 0.0, 0.0),
        );
        let reach = Reach::of_span(&arc, (0.0, 1.0 / r)).expect("the span is covered");
        let ball = reach.ball();
        assert!(
            ball.radius() < 1.01,
            "the arc's ball reaches {}",
            ball.radius()
        );
        for (what, axis) in [
            (
                "across its plane through its middle",
                Line {
                    origin: Point3::new(r, 0.5, 0.0),
                    dir: geom::stated_direction(Vec3::new(0.0, 0.0, 1.0)),
                },
            ),
            (
                "in its plane through the circle's centre",
                Line {
                    origin: Point3::origin(),
                    dir: geom::stated_direction(Vec3::new(1.0, 0.0, 0.0)),
                },
            ),
        ] {
            let (_, lever) = reach.foot_lever(axis);
            assert!(
                lever.length() < 1.1,
                "{what}: the foot's lever reaches {}, past the arc",
                lever.length()
            );
        }
    }

    /// The pivot on `axis` and its lever, read at `reach`.
    fn pivot_and_lever(reach: &Reach<f64>, axis: Line<f64>) -> (Point3<f64>, f64) {
        let (foot, lever) = reach.foot_lever(axis);
        (foot, lever.length())
    }

    /// **A spline's sub-span is read at its own window, not its whole
    /// net's**: a straight quadratic standing 1 off the axis from `z = 0`
    /// to `z = 10`, read over its first tenth (`z ∈ [0, 1]`). The pivot
    /// is the window's middle, `z = 0.5`, and its lever `√1.25`, the
    /// least any axis point gives a region at one distance from the
    /// axis. Red against a pivot read off the whole control net, which
    /// stands at `z = 5` and levers `√26`.
    #[test]
    fn a_splines_sub_span_is_read_at_its_own_window() {
        use geom_core::KnotVector;
        let knots = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
        let control = vec![
            Point3::new(1.0, 0.0, 0.0),
            Point3::new(1.0, 0.0, 5.0),
            Point3::new(1.0, 0.0, 10.0),
        ];
        let spline = Curve3::Nurbs(std::sync::Arc::new(
            geom::NurbsCurve3::new(knots, control, vec![1.0; 3]).unwrap(),
        ));
        let reach = Reach::of_span(&spline, (0.0, 0.1)).expect("the span is covered");
        let axis = Line {
            origin: Point3::new(0.0, 0.0, -3.0),
            dir: geom::stated_direction(Vec3::new(0.0, 0.0, 1.0)),
        };
        let (foot, lever) = pivot_and_lever(&reach, axis);
        assert!((foot.z - 0.5).abs() < 1e-12, "the pivot stands at {foot:?}");
        assert!(
            (lever - 1.25_f64.sqrt()).abs() < 1e-12,
            "the sub-span's lever is {lever}"
        );
    }

    /// **A region at unequal distances from the axis is read at its
    /// window's middle**, a pinned value: a polyline through points
    /// 0.2, 1.0 and 1.8 off the axis at `z = 0, 1, 2`. The pivot is
    /// `z = 1` and its lever `√(1.8² + 1)` ≈ 2.059, 13.7% over the least
    /// any axis point gives (≈ 1.811, at `z = 1.8`) and under the `√2`
    /// bound. Pinned at the midpoint's value, so a pivot that tightens
    /// it is a visible change here. Red against any other rule for the
    /// pivot: the least-lever point, a control point's foot, the net's
    /// mean.
    #[test]
    fn a_region_at_unequal_distances_is_read_at_its_windows_middle() {
        use geom_core::KnotVector;
        let knots = KnotVector::clamped(vec![0.0, 0.0, 0.5, 1.0, 1.0], 1).unwrap();
        let control = vec![
            Point3::new(0.2, 0.0, 0.0),
            Point3::new(0.0, 1.0, 1.0),
            Point3::new(1.8, 0.0, 2.0),
        ];
        let polyline = Curve3::Nurbs(std::sync::Arc::new(
            geom::NurbsCurve3::new(knots, control, vec![1.0; 3]).unwrap(),
        ));
        let reach = Reach::of_span(&polyline, (0.0, 1.0)).expect("the span is covered");
        let axis = Line {
            origin: Point3::new(0.0, 0.0, 5.0),
            dir: geom::stated_direction(Vec3::new(0.0, 0.0, 1.0)),
        };
        let (foot, lever) = pivot_and_lever(&reach, axis);
        let want = (1.8_f64.powi(2) + 1.0).sqrt();
        let least = (0.2_f64.powi(2) + 1.8_f64.powi(2)).sqrt();
        assert!((foot.z - 1.0).abs() < 1e-12, "the pivot stands at {foot:?}");
        assert!(
            (lever - want).abs() < 1e-12,
            "the lever is {lever}, not the midpoint's {want}"
        );
        assert!(
            lever > least && lever <= least * 2_f64.sqrt(),
            "{lever} against the least {least}"
        );
    }

    /// **A rigid turn of the frame turns the pivot with it**: a spline
    /// region and an axis read in a frame turned 0.7 rad about a skew
    /// line give the turned pivot and the same lever. Red against a pivot
    /// read at the foot of the cover's ball centre, whose box is the
    /// world frame's.
    #[test]
    fn a_rigid_turn_does_not_move_the_pivot() {
        use geom_core::KnotVector;
        let (c, s) = (0.7_f64.cos(), 0.7_f64.sin());
        let k = Vec3::new(1.0, 2.0, 2.0) / 3.0;
        let at = Point3::new(0.3, -1.1, 0.4);
        // Rodrigues' turn by 0.7 rad about `k` through `at`.
        let turn_v = |v: Vec3<f64>| v * c + k.cross(v) * s + k * (k.dot(v) * (1.0 - c));
        let turn = |p: Point3<f64>| at + turn_v(p - at);
        let control = [
            Point3::new(1.0, 0.0, 0.0),
            Point3::new(2.0, 1.5, 1.0),
            Point3::new(0.5, 3.0, 2.5),
            Point3::new(1.5, 0.5, 4.0),
        ];
        let spline = |net: Vec<Point3<f64>>| {
            let knots =
                KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0], 3).unwrap();
            Curve3::Nurbs(std::sync::Arc::new(
                geom::NurbsCurve3::new(knots, net, vec![1.0; 4]).unwrap(),
            ))
        };
        let axis = Line {
            origin: Point3::new(-0.5, 0.2, 0.0),
            dir: geom_core::UnitVec3::squared(Vec3::new(0.1, 0.3, 1.0)),
        };
        let here = Reach::of_span(&spline(control.to_vec()), (0.2, 0.9)).expect("covered");
        let there =
            Reach::of_span(&spline(control.map(turn).to_vec()), (0.2, 0.9)).expect("covered");
        let (foot, lever) = pivot_and_lever(&here, axis);
        let turned_axis = Line {
            origin: turn(axis.origin),
            dir: geom::stated_direction(turn_v(axis.dir.get())),
        };
        let (turned_foot, turned_lever) = pivot_and_lever(&there, turned_axis);
        assert!(
            (turned_foot - turn(foot)).norm() < 1e-12,
            "the pivot moves by {:e}",
            (turned_foot - turn(foot)).norm()
        );
        assert!(
            (turned_lever - lever).abs() < 1e-12,
            "the lever moves from {lever} to {turned_lever}"
        );
    }

    /// **A parallel pair's gap is read at one station**: axes 3 apart,
    /// read over a segment from the first to the second, 4.5 up it. Each
    /// foot's distance to the other line is 3, whichever operand is
    /// first. Red against the gap read foot to foot at each axis's own
    /// least-lever point, which split the feet 2 apart along the axes and
    /// read 3.61.
    #[test]
    fn a_parallel_pairs_gap_is_read_at_one_station() {
        let (chord, len) = Line::chord(Point3::new(0.0, 0.0, 0.0), Point3::new(3.0, 0.0, 4.5));
        let segment = Curve3::Line(chord);
        let reach = Reach::of_span(&segment, (0.0, len)).expect("the span is covered");
        let z = Vec3::new(0.0, 0.0, 1.0);
        let l1 = Line {
            origin: Point3::new(0.0, 0.0, -7.0),
            dir: geom::stated_direction(z),
        };
        let l2 = Line {
            origin: Point3::new(3.0, 0.0, 11.0),
            dir: geom::stated_direction(z),
        };
        for (what, (a, b)) in [("in order", (l1, l2)), ("swapped", (l2, l1))] {
            let axes = crate::intersect::parallel_axes_at(&reach, a, b);
            assert!((axes.d - 3.0).abs() < 1e-12, "{what}: d = {}", axes.d);
            assert!(
                (axes.d_vec.norm() - 3.0).abs() < 1e-12
                    && axes.d_vec.dot(a.dir.get()).abs() < 1e-12,
                "{what}: d_vec = {:?}",
                axes.d_vec
            );
        }
    }

    /// **A near-parallel pair's gap is the same in either operand
    /// order, and holds no axial part**: axes 3 apart at `z = 0`, the
    /// second tilted 0.02 rad, read over an arc far up them, where the
    /// two feet stand at different stations. `d` is the greater of each
    /// foot's distance to the other line, in either order. Red against
    /// `d` read from the first foot alone (it moves with the order) and
    /// against `d` read foot to foot (it picks up the feet's axial
    /// offset).
    #[test]
    fn a_near_parallel_pairs_gap_does_not_depend_on_operand_order() {
        let arc = Curve3::circle(
            Point3::new(1.5, 0.0, 40.0),
            Vec3::new(1.0, 0.0, 0.0),
            geom_core::Size::fixture(2.0),
            Vec3::new(0.0, 1.0, 0.0),
        );
        let reach = Reach::of_span(&arc, (0.0, 1.0)).expect("the span is covered");
        let l1 = Line {
            origin: Point3::new(0.0, 0.0, 0.0),
            dir: geom::stated_direction(Vec3::new(0.0, 0.0, 1.0)),
        };
        let l2 = Line {
            origin: Point3::new(3.0, 0.0, 0.0),
            dir: geom::stated_direction(Vec3::new(0.02_f64.sin(), 0.0, 0.02_f64.cos())),
        };
        let (f1, f2) = (reach.foot_on(l1), reach.foot_on(l2));
        let want = l2.distance(f1).max(l1.distance(f2));
        let ab = crate::intersect::parallel_axes_at(&reach, l1, l2).d;
        let ba = crate::intersect::parallel_axes_at(&reach, l2, l1).d;
        assert_eq!(ab, ba, "d moves with the operand order");
        assert!((ab - want).abs() < 1e-12, "d = {ab}, not {want}");
        let foot_to_foot = (f2 - f1).norm();
        assert!(
            foot_to_foot - want > 1e-6,
            "the fixture's feet stand at one station: {foot_to_foot} against {want}"
        );
        assert!(
            (l2.distance(f1) - l1.distance(f2)).abs() > 1e-6,
            "the fixture's two distances agree, so the order cannot show"
        );
    }

    /// The enclosing ball sits at the parts' mean and reaches each
    /// one's far side: a square's corners give its circumscribed ball,
    /// and a circle beside them widens it to the circle's far side.
    #[test]
    fn an_enclosing_ball_reaches_every_parts_far_side() {
        let corners = [(0.0, 0.0), (2.0, 0.0), (2.0, 2.0), (0.0, 2.0)]
            .map(|(x, y)| ExtentBall::point(Point3::new(x, y, 0.0)));
        let square = ExtentBall::enclosing(&corners).unwrap();
        assert_eq!(xyz(square.center()), [1.0, 1.0, 0.0]);
        assert_eq!(square.lever_from(square.center()).length(), 2.0f64.sqrt());
        let mut parts = corners.to_vec();
        parts.push(ExtentBall::new(Point3::new(6.0, 1.0, 0.0), 1.0));
        let both = ExtentBall::enclosing(&parts).unwrap();
        assert_eq!(xyz(both.center()), [2.0, 1.0, 0.0]);
        assert_eq!(both.lever_from(both.center()).length(), 5.0);
        assert!(ExtentBall::<f64>::enclosing(&[]).is_none());
        let slab = ExtentBall::of_box(Point3::new(0.0, 0.0, 0.0), Point3::new(2.0, 2.0, 0.0));
        assert_eq!(xyz(slab.center()), xyz(square.center()));
        assert_eq!(slab.lever_from(slab.center()).length(), 2.0f64.sqrt());
    }
    /// A lopsided pair: a point beside a far larger ball, inside it. The
    /// enclosure sits at the mean of the centres, so it is looser than
    /// the minimal ball (the large ball itself) by the distance from the
    /// mean to that ball's centre — and still reaches the large ball's
    /// far side, which is the direction that matters.
    #[test]
    fn a_lopsided_enclosure_reaches_the_large_parts_far_side() {
        let point = ExtentBall::point(Point3::new(0.0, 0.0, 0.0));
        let large = ExtentBall::new(Point3::new(10.0, 0.0, 0.0), 100.0);
        let both = ExtentBall::enclosing(&[point, large]).unwrap();
        assert_eq!(xyz(both.center()), [5.0, 0.0, 0.0]);
        assert_eq!(both.radius(), 105.0, "the mean's lever to the far side");
        for far in [
            Point3::new(110.0, 0.0, 0.0),
            Point3::new(-90.0, 0.0, 0.0),
            Point3::new(10.0, 100.0, 0.0),
        ] {
            assert!(
                (far - both.center()).norm() <= both.radius(),
                "{far:?} of the large ball is enclosed"
            );
        }
    }

    /// **Rounding.** Parts far from the origin, at coordinates whose
    /// ulp is coarse next to their radii: the mean rounds, and each
    /// lever rounds. Sample points on every part's sphere stand within
    /// a few ulps of the radius — a rounding the band dwarfs, where a
    /// centre or radius that dropped a part's far side would miss by
    /// that part's whole radius.
    #[test]
    fn an_enclosure_far_from_the_origin_rounds_within_ulps() {
        let base = 1.0e8;
        let parts = [
            ExtentBall::new(Point3::new(base + 0.3, base - 0.7, 1.0), 0.1),
            ExtentBall::new(Point3::new(base + 3.1, base + 0.2, -2.0), 1.7),
            ExtentBall::point(Point3::new(base - 1.9, base + 2.3, 0.5)),
        ];
        let ball = ExtentBall::enclosing(&parts).unwrap();
        let slack = 4.0 * f64::EPSILON * (base + ball.radius());
        let dirs = [
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::new(-1.0, 0.0, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
            Vec3::new(0.0, -1.0, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
            Vec3::new(0.0, 0.0, -1.0),
        ];
        for part in parts {
            for d in dirs {
                let p = part.center() + d * part.radius();
                let over = (p - ball.center()).norm() - ball.radius();
                assert!(
                    over <= slack,
                    "{p:?} stands {over:e} past the enclosure (slack {slack:e})"
                );
            }
        }
    }
    fn p(x: f64, y: f64, z: f64) -> Point3<f64> {
        Point3::new(x, y, z)
    }

    fn v(x: f64, y: f64, z: f64) -> Vec3<f64> {
        Vec3::new(x, y, z)
    }

    fn band() -> geom_core::Band {
        geom_core::Band::linear(geom_core::Tol::witness()).unwrap()
    }

    /// A circle of radius `r` about the origin in the `xy` plane.
    fn circle(r: f64) -> Curve3<f64> {
        Curve3::circle(
            p(0.0, 0.0, 0.0),
            v(0.0, 0.0, 1.0),
            geom_core::Size::fixture(r),
            v(1.0, 0.0, 0.0),
        )
    }

    /// The segment from `a` to `b`, over its length.
    fn segment(a: Point3<f64>, b: Point3<f64>) -> (Curve3<f64>, (f64, f64)) {
        let (dir, length) = geom_core::UnitVec3::chord(b - a);
        (Curve3::line(a, dir), (0.0, length))
    }

    fn stations(edges: &[(Curve3<f64>, (f64, f64))]) -> BoundaryStations<f64> {
        BoundaryStations::of_boundary(edges.iter().map(|(c, s)| (c, *s)), [])
    }

    /// `q` turned 0.7 rad about `(1, 2, 3)` and moved a hundred units
    /// out: a pose no coordinate of which is dyadic.
    fn posed(q: Point3<f64>) -> Point3<f64> {
        let k = v(1.0, 2.0, 3.0).normalize();
        let w = q - p(0.0, 0.0, 0.0);
        let (sin, cos) = 0.7_f64.sin_cos();
        let turned = w * cos + k.cross(w) * sin + k * (k.dot(w) * (1.0 - cos));
        p(100.0, -100.0, 100.0) + turned
    }

    /// The bracket from `from` to these parts, unread ones last.
    fn bracket<T: SpanLocate>(
        from: RunFrom<'_, T>,
        edges: &[(Curve3<T>, (T, T))],
        vertices: &[Point3<T>],
        unread: usize,
    ) -> Option<NearRun<T>> {
        let parts: Vec<RunPart<'_, T>> = edges
            .iter()
            .map(|(c, s)| RunPart::Edge(c, *s))
            .chain(vertices.iter().map(|&v| RunPart::Vertex(v)))
            .chain((0..unread).map(|_| RunPart::Unread))
            .collect();
        NearRun::of(from, &parts)
    }

    /// `run` refined until its low end is within a millionth of its high
    /// end, nothing is left to cut, or 4096 cuts: its low end and cuts.
    fn settled<T: SpanLocate>(mut run: NearRun<T>) -> (T, u32) {
        loop {
            let low = run.low().length();
            let close = run
                .high()
                .is_some_and(|(h, _)| key_lo(low) >= key_hi(h) * (1.0 - 1e-6));
            if close || run.cuts() >= 4096 || !run.step() {
                return (run.low().length(), run.cuts());
            }
        }
    }

    /// The near run from the edge `shared` to these parts, in metres,
    /// settled.
    fn near(
        shared: &(Curve3<f64>, (f64, f64)),
        edges: &[(Curve3<f64>, (f64, f64))],
        vertices: &[Point3<f64>],
    ) -> Option<f64> {
        bracket(RunFrom::Span(&shared.0, shared.1), edges, vertices, 0).map(|r| settled(r).0)
    }

    /// `got` is a lower bound of `truth`, to a point scalar's rounding of
    /// the stated sizes, and within `slack` of it.
    fn below(got: Option<f64>, truth: f64, slack: f64, what: &str) {
        let got = got.unwrap_or_else(|| panic!("{what}: a near run"));
        assert!(
            got <= truth * (1.0 + 1e-9) && got >= truth - slack,
            "{what}: {got:e} for {truth:e}, slack {slack:e}"
        );
    }

    /// **The near run, settled ([`NearRun`]), is from below, and within
    /// its stated under-read,
    /// where the true one is known in closed form.**
    /// - a strip's far edge, parallel: its width, to a rounding, as built
    ///   and in a generic pose a hundred units out, down to a width of
    ///   two bands;
    /// - a triangle's apex whose foot is past its base's end: the slant
    ///   to that end, to a rounding;
    /// - a regular hexagon of side 1 from one side: 1, at the vertex next
    ///   to the side's end, within two percent (one piece of the stranger
    ///   edge reads 0.866: it is cut until it does not);
    /// - a washer `1e-5` wide from its outer rim, thinner than a piece's
    ///   bulge, and a radial edge that ends `1e-7` off a rim: the width
    ///   and the gap, by the whole circle;
    /// - an ellipse's arc against a circle's arc bulging toward it, a
    ///   metre apart at their vertices: a metre less the pieces' bulges
    ///   as their covers read them, within a percent;
    /// - a straight edge `0.05` off the convex side of an ellipse's arc
    ///   at its end of greatest curvature: `0.05`, within `5e-3`. Red
    ///   where a piece's bulge is its cover's near side off the chord
    ///   and not its far side (the chords then read past the truth);
    /// - a rim passing `5e-5` under the end of a ruling: `5e-5`, the
    ///   ruling read about the rim's whole circle;
    /// - an edge passing `5e-8` under the end of a slanted one and
    ///   running back over it: `5e-8`, off its own line, where off the
    ///   slanted edge's line it reads nothing;
    /// - a part with no readable geometry reads no distance, and a face
    ///   with no such part has no near run.
    ///
    /// Red if a piece's bulge is its cover's near distance from its chord
    /// (the two arcs then read past their metre), if the far edge is
    /// read by three stations (above), or
    /// if the distance is from the shared edge's whole line (the
    /// triangle then reads its height, 1).
    #[test]
    fn the_near_run_is_from_below_and_within_its_stated_under_read() {
        for (what, pose) in [
            ("as built", (|q| q) as fn(Point3<f64>) -> Point3<f64>),
            ("posed", posed),
        ] {
            for width in [0.05, 2e-8] {
                let c = [
                    p(0.0, 0.0, 0.0),
                    p(4.0, 0.0, 0.0),
                    p(4.0, width, 0.0),
                    p(0.0, width, 0.0),
                ]
                .map(pose);
                let strip = near(&segment(c[0], c[1]), &[segment(c[2], c[3])], &[c[2], c[3]]);
                below(
                    strip,
                    width,
                    width * 1e-5,
                    &format!("a strip {width} wide, {what}"),
                );
            }
            let apex = pose(p(3.0, 1.0, 0.0));
            let base = segment(pose(p(0.0, 0.0, 0.0)), pose(p(1.0, 0.0, 0.0)));
            below(
                near(&base, &[], &[apex]),
                5.0_f64.sqrt(),
                1e-9,
                &format!("a triangle, {what}"),
            );
            let h = 0.75_f64.sqrt();
            let hex = [
                p(0.0, 0.0, 0.0),
                p(1.0, 0.0, 0.0),
                p(1.5, h, 0.0),
                p(1.0, 2.0 * h, 0.0),
                p(0.0, 2.0 * h, 0.0),
                p(-0.5, h, 0.0),
            ]
            .map(pose);
            let far: Vec<_> = (2..5).map(|k| segment(hex[k], hex[k + 1])).collect();
            below(
                near(&segment(hex[0], hex[1]), &far, &hex[2..]),
                1.0,
                2e-2,
                &format!("a hexagon, {what}"),
            );
        }
        let quarter = (0.0, core::f64::consts::FRAC_PI_2);
        below(
            near(
                &(circle(2.0), quarter),
                &[(circle(2.0 - 1e-5), quarter)],
                &[],
            ),
            1e-5,
            1e-12,
            "a thin washer",
        );
        // A radial edge that ends `1e-7` outside the rim, a hair above
        // its plane, and runs away from it.
        let spoke = segment(p(2.0 + 1e-7, 0.0, 5e-12), p(3.0, 0.0, 5e-12));
        below(
            near(&(circle(2.0), quarter), &[spoke], &[]),
            1e-7,
            1e-12,
            "a spoke beside a rim",
        );
        let ellipse = Curve3::Ellipse(geom::Ellipse::new(
            geom::Frame::new(p(0.0, 0.0, 0.0), v(0.0, 0.0, 1.0), v(1.0, 0.0, 0.0)),
            geom_core::Size::fixture(1.0),
            geom_core::Size::fixture(0.5),
        ));
        let facing = Curve3::circle(
            p(3.0, 0.0, 0.0),
            v(0.0, 0.0, 1.0),
            geom_core::Size::fixture(1.0),
            v(1.0, 0.0, 0.0),
        );
        let half = core::f64::consts::FRAC_PI_2;
        below(
            near(
                &(ellipse.clone(), (-half, half)),
                &[(facing, (half, 3.0 * half))],
                &[],
            ),
            1.0,
            1e-2,
            "an arc against an arc",
        );
        // A straight edge on the ellipse's convex side, `0.05` off its
        // end of greatest curvature: the arc's chords stand farther from
        // it than the arc does, by their sagittas, so the bulge has to
        // come off.
        let beside = segment(p(1.05, -1.0, 0.0), p(1.05, 1.0, 0.0));
        below(
            near(&(ellipse, (-half, half)), &[beside], &[]),
            0.05,
            5e-3,
            "a line beside an ellipse's bulge",
        );
        // A rim passing `5e-5` under the low end of a ruling of its own
        // cylinder, nearer than its pieces' bulge.
        let ruling = segment(p(2.0, 0.0, 5e-5), p(2.0, 0.0, 1.0));
        let rim = (circle(2.0), (-0.6, 0.6));
        below(
            near(&ruling, &[rim], &[]),
            5e-5,
            1e-12,
            "a rim under a ruling",
        );
        // A wall's foot passing five bands under the low end of a
        // slanted edge, and on past it.
        let slant = segment(p(0.0, 1e-3, 5e-8), p(0.0, 1.0, 1.0));
        let foot = segment(p(0.0, 1.0, 0.0), p(0.0, 0.0, 0.0));
        below(
            near(&slant, &[foot], &[]),
            5e-8,
            1e-14,
            "a foot under an end",
        );
        let base = segment(p(0.0, 0.0, 0.0), p(1.0, 0.0, 0.0));
        assert_eq!(near(&base, &[], &[]), None, "no part");
        let unread = bracket(RunFrom::Span(&base.0, base.1), &[], &[p(0.0, 5.0, 0.0)], 1)
            .map(|r| settled(r).0);
        assert_eq!(unread, Some(0.0), "a part with no geometry");
    }

    /// **The near run from a vertex** is the least distance to a part
    /// that does not hold it: a segment a metre off, whose ends stand
    /// `√2` away, reads the metre; nearer the vertex a lone vertex reads
    /// its own distance.
    #[test]
    fn the_near_run_from_a_vertex_is_to_the_nearest_part() {
        let wall = segment(p(1.0, -1.0, 0.0), p(1.0, 1.0, 0.0));
        let from = |vertices: Vec<Point3<f64>>| {
            let at = RunFrom::Point(p(0.0, 0.0, 0.0));
            bracket(at, std::slice::from_ref(&wall), &vertices, 0).map(|r| settled(r).0)
        };
        below(from(vec![p(1.0, 1.0, 0.0)]), 1.0, 1e-12, "the segment");
        below(
            from(vec![p(0.0, 0.25, 0.0)]),
            0.25,
            1e-12,
            "a nearer vertex",
        );
    }

    /// **At a box scalar the near run of a thin strip is certified and
    /// its width**: a wall two bands tall, in a generic pose a hundred
    /// units out, read as enclosures; and **of a box held as a family**
    /// (a metre tall, give or take a hundredth), whose edges' ends are
    /// enclosures and no points. Red where a straight
    /// piece's direction is read between its own two ends (an enclosure
    /// that holds zero, and no direction), where a segment's distance
    /// from a line parallel to it is read through a quotient (the
    /// enclosure of the divisor holds zero and the run crosses to no
    /// lane), or the gap is a difference of absolute supports (the run
    /// then reads a fraction of the width).
    #[test]
    fn a_thin_strips_near_run_is_certified_at_a_box_scalar() {
        use geom_core::{Bounds as _, Interval};
        let iv = Interval::from_f64;
        let lift = |q: Point3<f64>| Point3::new(iv(q.x), iv(q.y), iv(q.z));
        let edge = |a: Point3<f64>, b: Point3<f64>| {
            let (a, b) = (lift(a), lift(b));
            let (dir, length) = geom_core::UnitVec3::chord(b - a);
            (Curve3::line(a, dir), (iv(0.0), length))
        };
        let width = 2e-8;
        let c = [
            p(0.0, 0.0, 0.0),
            p(1.0, 0.0, 0.0),
            p(1.0, width, 0.0),
            p(0.0, width, 0.0),
        ]
        .map(posed);
        let (shared, far) = (edge(c[0], c[1]), edge(c[2], c[3]));
        let from = RunFrom::Span(&shared.0, shared.1);
        let ends = [lift(c[2]), lift(c[3])];
        let run = settled(bracket(from, std::slice::from_ref(&far), &ends, 0).expect("a run")).0;
        assert!(run.is_certified(), "certified: {run:?}");
        assert!(
            run.lo() > width * 0.999 && run.lo() <= width * (1.0 + 1e-9),
            "the wall's height: {run:?}"
        );
        // A family of boxes a metre tall, give or take a hundredth: the
        // far edge's two ends are enclosures a fiftieth of it wide.
        let tall = Interval::from_bounds(0.99, 1.01);
        let at = |x: f64, z: Interval| Point3::new(iv(x), iv(0.0), z);
        let wide = |a: Point3<Interval>, b: Point3<Interval>| {
            let (dir, length) = geom_core::UnitVec3::chord(b - a);
            (Curve3::line(a, dir), (iv(0.0), length))
        };
        let (floor, side) = (
            wide(at(0.0, iv(0.0)), at(2.0, iv(0.0))),
            wide(at(2.0, iv(0.0)), at(2.0, tall)),
        );
        let top = wide(at(2.0, tall), at(0.0, tall));
        let from = RunFrom::Span(&floor.0, floor.1);
        let corner = [at(0.0, tall)];
        let across =
            settled(bracket(from, std::slice::from_ref(&top), &corner, 0).expect("a run")).0;
        assert!(
            across.is_certified() && across.lo() > 0.9 && across.lo() <= 0.99,
            "across a box of a family: {across:?}"
        );
        let from = RunFrom::Point(at(0.0, iv(0.0)));
        let along = settled(bracket(from, std::slice::from_ref(&side), &[], 0).expect("a run")).0;
        assert!(
            along.is_certified() && along.lo() > 1.9 && along.lo() <= 2.0,
            "to a wide edge in pieces: {along:?}"
        );
    }

    /// **A face's run from a line edge is across it, not along it.** A
    /// strip 4 along the `x` axis and 0.05 across: its run from the edge
    /// on the axis is 0.05, where its farthest station from that edge's
    /// middle is 2.0006. From its corner it runs the diagonal.
    #[test]
    fn a_strips_run_from_its_long_edge_is_its_width() {
        let corners = [
            p(0.0, 0.0, 0.0),
            p(4.0, 0.0, 0.0),
            p(4.0, 0.05, 0.0),
            p(0.0, 0.05, 0.0),
        ];
        let edges: Vec<_> = (0..4)
            .map(|k| segment(corners[k], corners[(k + 1) % 4]))
            .collect();
        let strip = stations(&edges);
        let (long, span) = &edges[0];
        let run = strip.run_from_edge(long, *span).length();
        assert!((run - 0.05).abs() < 1e-12, "across the edge: {run}");
        let corner = strip.run_from_vertex(corners[0]).length();
        assert!(
            (corner - 16.0025_f64.sqrt()).abs() < 1e-12,
            "from a vertex: {corner}"
        );
    }

    /// **A station held as a box runs its whole enclosure, near side
    /// included.** A lone station a metre off the `x` axis, held `0.2`
    /// wide across it: the run from an edge on the axis is the enclosure
    /// `[0.9, 1.1]`, not its middle, and a decision levered at it is held
    /// against the low end. Red if the run is read at the box's middle
    /// or its far side.
    ///
    /// The second assertion states why this row cannot tell the range's
    /// near bound from its far one: a station is a one-point cover, and
    /// a one-point cover's range about the line is one enclosure at both
    /// ends. That the run reads the near bound (`range_about(..).0`) is
    /// held by argument at `Locus::distance_below`, its one caller
    /// building one-point covers only, and by no row.
    #[test]
    fn a_wide_stations_run_holds_its_near_side() {
        use geom_core::{Bounds, Interval};
        let iv = Interval::from_f64;
        let origin = Point3::new(iv(0.0), iv(0.0), iv(0.0));
        let dir = geom_core::UnitVec3::exact_x();
        let axis = Curve3::line(origin, dir);
        let station = Point3::new(iv(0.5), Interval::from_bounds(0.9, 1.1), iv(0.0));
        let face = BoundaryStations::of_boundary([(&axis, (iv(0.0), iv(1.0)))], [station]);
        let run = face.run_from_edge(&axis, (iv(0.0), iv(1.0))).length();
        assert!(
            run.lo() <= 0.9 + 1e-12 && run.lo() > 0.89 && run.hi() >= 1.1,
            "the enclosure holds the near side: {run:?}"
        );
        let (near, far) = Cover::points(vec![station])
            .unwrap()
            .range_about(&Around::Line(Line { origin, dir }));
        assert!(
            near.lo() <= 0.9 + 1e-12 && far.lo() <= 0.9 + 1e-12,
            "both ends of a point's range hold it: {near:?} {far:?}"
        );
    }

    /// **A half-disc's run from its arc is its radius, read at its
    /// diameter's middle.** Its two vertices lie on the arc's circle, so
    /// the ends alone read nothing; from its diameter it runs to the
    /// arc's middle. Red if the stations are the vertices alone, or the
    /// arc is read from its chord and not from its whole circle (the
    /// diameter's middle is then the radius from the arc too, but its
    /// ends are zero either way).
    #[test]
    fn a_half_discs_run_from_its_arc_is_read_at_its_diameters_middle() {
        let arc = (circle(2.0), (0.0, core::f64::consts::PI));
        let diameter = segment(p(-2.0, 0.0, 0.0), p(2.0, 0.0, 0.0));
        let half = stations(&[arc.clone(), diameter.clone()]);
        let from_arc = half.run_from_edge(&arc.0, arc.1).length();
        assert!((from_arc - 2.0).abs() < 1e-12, "from the arc: {from_arc}");
        let from_diameter = half.run_from_edge(&diameter.0, diameter.1).length();
        assert!(
            (from_diameter - 2.0).abs() < 1e-12,
            "from the diameter: {from_diameter}"
        );
        // A quarter annulus between radii 1 and 2 runs 1 from its outer
        // arc, however far round that arc's circle its other edges are.
        let inner = (circle(1.0), (0.0, core::f64::consts::FRAC_PI_2));
        let outer = (circle(2.0), (0.0, core::f64::consts::FRAC_PI_2));
        let sides = [
            segment(p(1.0, 0.0, 0.0), p(2.0, 0.0, 0.0)),
            segment(p(0.0, 1.0, 0.0), p(0.0, 2.0, 0.0)),
        ];
        let annulus = stations(&[
            inner.clone(),
            outer.clone(),
            sides[0].clone(),
            sides[1].clone(),
        ]);
        let across = annulus.run_from_edge(&outer.0, outer.1).length();
        assert!((across - 1.0).abs() < 1e-12, "a quarter annulus: {across}");
    }

    /// **A face on one closed curve reads no run from its stations, and
    /// the curve stands off its own centre line.** A disc's rim reads
    /// nothing from the disc's stations; its centre line is its axis,
    /// which it stands its radius from. An ellipse of semi-axes 3 and 1
    /// stands its lesser semi-axis from its centre line, and is read
    /// whole as a locus (a station on its other half is on it). A spiric
    /// oval stands about its minor radius from its. A line and a spline
    /// have no centre line.
    #[test]
    fn a_closed_curve_stands_off_its_centre_line() {
        use core::f64::consts::{PI, TAU};
        let rim = [(circle(2.0), (0.0, TAU))];
        let run = stations(&rim).run_from_edge(&rim[0].0, rim[0].1).length();
        assert!(run < 1e-12, "a disc's stations lie on its rim: {run}");
        let clearance = |c: &Curve3<f64>| {
            oval_clearance(c, centre_line(c).expect("a centre line"))
                .expect("a clearance")
                .length()
        };
        let near = |got: f64, want: f64, slack: f64, what: &str| {
            assert!(
                got <= want + 1e-12 && got >= want - slack,
                "{what}: {got}, not within {slack} below {want}"
            );
        };
        near(clearance(&circle(2.0)), 2.0, 1e-9, "a circle");
        let axis = centre_line(&circle(2.0)).unwrap();
        assert!(
            axis.distance(p(0.0, 0.0, 7.0)) < 1e-12 && axis.dir.get().z.abs() > 0.0,
            "a circle's centre line is its axis: {axis:?}"
        );
        let ellipse = Curve3::ellipse(
            p(0.0, 0.0, 0.0),
            v(0.0, 0.0, 1.0),
            geom_core::Size::fixture(3.0),
            geom_core::Size::fixture(1.0),
            v(1.0, 0.0, 0.0),
        )
        .unwrap();
        near(
            clearance(&ellipse),
            1.0,
            0.05,
            "an ellipse's lesser semi-axis",
        );
        let arcs = [(ellipse.clone(), (0.0, PI)), (ellipse.clone(), (PI, TAU))];
        let on_it = stations(&arcs)
            .run_from_edge(&arcs[0].0, arcs[0].1)
            .length();
        assert!(
            on_it < 1e-9,
            "an ellipse is read whole, so its other half is on it: {on_it}"
        );
        let oval = Curve3::spiric(
            p(0.0, 0.0, 0.0),
            v(0.0, 0.0, 1.0),
            v(1.0, 0.0, 0.0),
            geom::RingTorus::fixture(2.0, 0.5, geom_core::Tol::witness()),
            0.3,
            band(),
        )
        .unwrap();
        let got = clearance(&oval);
        assert!(
            (0.4..=0.5 + 1e-9).contains(&got),
            "a spiric oval stands about its minor radius from its centre line: {got}"
        );
        let (line, _) = segment(p(0.0, 0.0, 0.0), p(1.0, 0.0, 0.0));
        assert!(centre_line(&line).is_none(), "a line has no centre line");
        assert!(
            oval_clearance(&line, axis).is_none(),
            "a line is no closed curve"
        );
        assert_eq!(span_pieces(&circle(1.0), (0.0, TAU)).len(), 64);
    }

    /// A carrier over a span.
    type Spanned = (Curve3<f64>, (f64, f64));

    /// The pieced carriers a run is read from, each over a span, and
    /// stations standing off them at several scales.
    fn pieced() -> (Vec<Spanned>, Vec<Point3<f64>>) {
        use core::f64::consts::{PI, TAU};
        let ellipse = |a: f64, b: f64| {
            Curve3::ellipse(
                p(0.3, -0.2, 0.1),
                v(0.1, 0.2, 1.0),
                geom_core::Size::fixture(a),
                geom_core::Size::fixture(b),
                v(1.0, 0.3, 0.0),
            )
            .unwrap()
        };
        let held = Curve3::ellipse_anchored(
            p(3.0, 0.0, 0.0),
            v(0.0, 0.0, 1.0),
            v(1.0, 0.0, 0.0),
            (geom_core::Size::fixture(3.0), geom_core::Size::fixture(1.0)),
        )
        .unwrap();
        let oval = Curve3::spiric(
            p(0.0, 0.0, 0.0),
            v(0.0, 0.0, 1.0),
            v(1.0, 0.0, 0.0),
            geom::RingTorus::fixture(2.0, 0.5, geom_core::Tol::witness()),
            0.3,
            band(),
        )
        .unwrap();
        let knots =
            geom_core::KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.0, 0.5, 1.0, 1.0, 1.0, 1.0], 3)
                .unwrap();
        let control = vec![
            p(0.0, 0.0, 0.0),
            p(2.0, 1.0, 0.5),
            p(1.0, -2.0, 1.0),
            p(0.5, 0.5, 2.0),
            p(-1.0, 1.5, 2.5),
        ];
        let spline = Curve3::Nurbs(std::sync::Arc::new(
            geom::NurbsCurve3::new(knots, control, vec![1.0, 2.0, 0.5, 1.0, 1.0]).unwrap(),
        ));
        // A skew periodic loop, run back, read from an arc starting a
        // turn and a half before its base turn.
        let points: Vec<Point3<f64>> = (0..23)
            .map(|i| {
                let a = TAU * f64::from(i) / 23.0;
                p(
                    2.0 * a.cos(),
                    a.sin() + 0.3 * (2.0 * a).cos(),
                    0.5 * (3.0 * a).sin(),
                )
            })
            .collect();
        let skew = geom::PeriodicNurbs3::interpolate(&points)
            .unwrap()
            .reversed();
        let start = -1.5 * skew.period();
        let skew_span = (start, start + 0.2 * skew.period());
        let carriers = vec![
            (ellipse(3.0, 1.0), (0.2, 1.9)),
            (ellipse(1.0, 3.0), (PI, TAU)),
            (ellipse(2.0, 1.999), (0.0, TAU)),
            (held, (-0.4, 0.7)),
            (oval, (0.0, PI)),
            (spline, (0.25, 0.8)),
            (Curve3::Periodic(std::sync::Arc::new(skew)), skew_span),
        ];
        let stations = vec![
            p(0.3, -0.2, 0.1),
            p(3.2, 0.1, -0.4),
            p(-2.9, 1.1, 0.0),
            p(0.0, 0.0, 5.0),
            p(40.0, -30.0, 12.0),
        ];
        (carriers, stations)
    }

    /// **The run is the reading against each piece's whole cover, bit
    /// for bit** ([`BoundaryStations::run_from_edge_by_covers`]): over
    /// an ellipse held at its centre and one held on its arc, a spiric
    /// oval, a rational spline and a skew periodic loop run back, at
    /// `f64` and at `Interval`, with each station a point and each a
    /// box. A run past the reference anywhere levers a pair further than
    /// the covers support.
    #[test]
    fn a_pieced_locus_reads_each_stations_distance_as_its_covers_do() {
        use geom_core::{Bounds, Interval};
        // An enclosure's two ends, each `f64`'s bits, and whether it
        // certifies.
        let ends = |x: Interval| (x.lo().to_bits(), x.hi().to_bits(), x.is_certified());
        let (carriers, points) = pieced();
        for (index, (carrier, span)) in carriers.iter().enumerate() {
            for (n, at) in points.iter().enumerate() {
                let one = BoundaryStations(vec![*at]);
                let (run, reference) = (
                    one.run_from_edge(carrier, *span).length(),
                    one.run_from_edge_by_covers(carrier, *span).length(),
                );
                assert_eq!(
                    run.to_bits(),
                    reference.to_bits(),
                    "f64, carrier {index}, station {n}: {run} against {reference}"
                );
                assert!(run.is_finite(), "carrier {index}, station {n}: {run}");
            }
            // At `Interval`, one boxed station a carrier (the reference
            // costs milliseconds a station there), and a point station
            // more on the ellipses held at their centres.
            let lifted = carrier.map_scalar(geom_core::lift::Stated(Interval::from_f64));
            let span = (Interval::from_f64(span.0), Interval::from_f64(span.1));
            let pads: &[f64] = if index < 3 { &[1e-3, 0.0] } else { &[1e-3] };
            for (k, &pad) in pads.iter().enumerate() {
                let at = points[(index + 2 * k) % points.len()];
                let boxed = |x: f64| Interval::from_bounds(x - pad, x + pad);
                let one =
                    BoundaryStations(vec![Point3::new(boxed(at.x), boxed(at.y), boxed(at.z))]);
                let (run, reference) = (
                    one.run_from_edge(&lifted, span).length(),
                    one.run_from_edge_by_covers(&lifted, span).length(),
                );
                assert_eq!(
                    ends(run),
                    ends(reference),
                    "Interval, pad {pad}, carrier {index}: {run:?} against {reference:?}"
                );
            }
        }
    }

    /// **A run from a pieced locus on closed-form faces**, at `f64` and
    /// at `Interval`: never past the true run, and within the stated
    /// slack below it.
    ///
    /// - A half-ellipse of semi-axes 3 and 1 on its major axis, read
    ///   from its arc: its chord's middle is the centre, 1 from the
    ///   ellipse. The mean-circle bound reads zero there (the centre is
    ///   within half the axes' difference of the mean circle); the
    ///   cover's gauge reads the minor semi-axis, the true run.
    /// - The same shape at semi-axes 2 and 1.9: the run is at least
    ///   1.9 less 0.05.
    /// - A face whose far edge is a segment 5 above an ellipse's plane:
    ///   every point of it is at least 5 from the ellipse.
    #[test]
    fn a_run_from_an_ellipse_stays_under_the_faces_true_run() {
        use core::f64::consts::PI;
        use geom_core::{Bounds, Interval};
        let ellipse = |a: f64, b: f64| {
            Curve3::ellipse(
                p(0.0, 0.0, 0.0),
                v(0.0, 0.0, 1.0),
                geom_core::Size::fixture(a),
                geom_core::Size::fixture(b),
                v(1.0, 0.0, 0.0),
            )
            .unwrap()
        };
        let both = |edges: &[(Curve3<f64>, (f64, f64))], from: usize| {
            let at = stations(edges).run_from_edge(&edges[from].0, edges[from].1);
            let lifted: Vec<(Curve3<Interval>, (Interval, Interval))> = edges
                .iter()
                .map(|(c, (t0, t1))| {
                    (
                        c.map_scalar(geom_core::lift::Stated(Interval::from_f64)),
                        (Interval::from_f64(*t0), Interval::from_f64(*t1)),
                    )
                })
                .collect();
            let boxed = BoundaryStations::of_boundary(lifted.iter().map(|(c, s)| (c, *s)), [])
                .run_from_edge(&lifted[from].0, lifted[from].1)
                .length();
            (at.length(), (boxed.lo(), boxed.hi()))
        };
        let half = |a: f64, b: f64| {
            [
                (ellipse(a, b), (0.0, PI)),
                segment(p(-a, 0.0, 0.0), p(a, 0.0, 0.0)),
            ]
        };
        let (flat, flat_box) = both(&half(3.0, 1.0), 0);
        assert!(
            (1.0 - 1e-12..=1.0).contains(&flat)
                && flat_box.0 >= 1.0 - 1e-9
                && flat_box.1 <= 1.0 + 1e-9,
            "a half-ellipse runs 1 from its arc: {flat}, {flat_box:?}"
        );
        let (round, round_box) = both(&half(2.0, 1.9), 0);
        let (lo, hi) = round_box;
        assert!(
            (1.85..=1.9).contains(&round) && lo >= 1.85 && hi <= 1.9 + 1e-9,
            "a near-circular half-ellipse runs 1.9 from its arc: {round}, [{lo}, {hi}]"
        );
        let raised = [
            (ellipse(3.0, 1.0), (0.0, PI)),
            segment(p(-3.0, 0.0, 5.0), p(3.0, 0.0, 5.0)),
        ];
        let (up, up_box) = both(&raised, 0);
        let (lo, hi) = up_box;
        let top = (25.0_f64 + 1.0).sqrt();
        assert!(
            (5.0 - 1e-9..=top).contains(&up) && lo >= 5.0 - 1e-9 && hi <= top + 1e-9,
            "a segment 5 above an ellipse's plane: {up}, [{lo}, {hi}]"
        );
    }

    /// A straight piece from `a` to `b` at either scalar.
    fn segment_piece<T: SpanLocate>(a: Point3<T>, b: Point3<T>) -> Chord<T> {
        Chord::straight(a, b, UnitVec3::chord(b - a).0)
    }

    fn boxed(q: Point3<f64>) -> Point3<geom_core::Interval> {
        q.map(geom_core::Interval::from_f64)
    }

    /// An arc of the circle of radius `r` about `centre`, square to `z`,
    /// from the angle `t0` to `t1` off `x`.
    fn arc_of(centre: Point3<f64>, r: f64, (t0, t1): (f64, f64)) -> (Curve3<f64>, (f64, f64)) {
        let circle = Curve3::circle(
            centre,
            v(0.0, 0.0, 1.0),
            geom_core::Size::fixture(r),
            v(1.0, 0.0, 0.0),
        );
        (circle, (t0, t1))
    }

    /// A curve over a span.
    type Arc = (Curve3<f64>, (f64, f64));

    /// The rounded cylinder's shape: a line a metre long from the
    /// origin, and a quarter arc of radius one half that ends `1.08e-4`
    /// off the line's start and turns away. The arc's whole circle comes
    /// within `1.2e-8` of the line, so no reading about it carries the
    /// gap.
    fn cylinder_shape() -> (Arc, Arc) {
        let line = segment(p(0.0, 0.0, 0.0), p(1.0, 0.0, 0.0));
        let arc = arc_of(
            p(-0.5, 1.08e-4, 0.0),
            0.5,
            (0.0, core::f64::consts::FRAC_PI_2),
        );
        (line, arc)
    }

    /// `run` stepped until its low end is past `fraction` of its high
    /// end, or 4096 cuts: its cuts.
    fn rise_to<T: SpanLocate>(run: &mut NearRun<T>, fraction: f64) -> u32 {
        while run.cuts() < 4096 {
            let low = key_lo(run.low().length());
            let high = run.high().map_or(f64::INFINITY, |(h, _)| key_hi(h));
            if low >= fraction * high || !run.step() {
                break;
            }
        }
        run.cuts()
    }

    /// **A near run's cuts stay held points at a box scalar**: a spline
    /// stranger over a span whose halvings round (a wave's arc over
    /// `(0.1, 0.7)`, 0.12 from a segment in its plane) and a periodic
    /// one started off its base turn (a hoop's sixteenth from 5.25 and
    /// from −2.75 turns, read from a point 0.1 inside it), each settled
    /// at `f64` and at `Interval`: the box scalar's low end within half
    /// of the point scalar's and never zero. Red where a cut's middle is
    /// computed at the box scalar, so that every piece has box ends, its
    /// cover is refused, and the run reads nothing.
    #[test]
    fn a_near_runs_cuts_stay_held_points_at_a_box_scalar() {
        use geom_core::{Bounds as _, Interval};
        let lift = geom_core::lift::Stated(Interval::from_f64);
        let iv = |(a, b): (f64, f64)| (Interval::from_f64(a), Interval::from_f64(b));
        let wave = wave(0.0);
        let near = wave.eval(0.4);
        let (line, line_span) = segment(
            p(near.x - 0.5, near.y - 0.12, 0.0),
            p(near.x + 0.5, near.y - 0.12, 0.0),
        );
        let span = (0.1, 0.7);
        let f = settled(
            NearRun::of(
                RunFrom::Span(&line, line_span),
                &[RunPart::Edge(&wave, span)],
            )
            .unwrap(),
        )
        .0;
        let (bl, bw) = (line.map_scalar(lift), wave.map_scalar(lift));
        let b = settled(
            NearRun::of(
                RunFrom::Span(&bl, iv(line_span)),
                &[RunPart::Edge(&bw, iv(span))],
            )
            .unwrap(),
        )
        .0;
        assert!(
            f > 0.0 && b.lo() >= 0.5 * f && b.lo() <= f * (1.0 + 1e-9),
            "a wave's arc over (0.1, 0.7): f64 {f:e}, Interval {b:?}"
        );
        let Curve3::Periodic(built) = hoop(0.0) else {
            unreachable!("a hoop is periodic")
        };
        let turn = built.period();
        let hoop = Curve3::Periodic(built);
        let boxed = hoop.map_scalar(lift);
        let at = p(0.9, 0.0, 0.0);
        for start in [5.25, -2.75] {
            let span = (start * turn, start * turn + turn / 16.0);
            let f =
                settled(NearRun::of(RunFrom::Point(at), &[RunPart::Edge(&hoop, span)]).unwrap()).0;
            let b = settled(
                NearRun::of(
                    RunFrom::Point(boxed_point(at)),
                    &[RunPart::Edge(&boxed, iv(span))],
                )
                .unwrap(),
            )
            .0;
            assert!(
                f > 0.0 && b.lo() >= 0.5 * f && b.lo() <= f * (1.0 + 1e-9),
                "a hoop's sixteenth from {start} turns: f64 {f:e}, Interval {b:?}"
            );
        }
    }

    fn boxed_point(q: Point3<f64>) -> Point3<geom_core::Interval> {
        q.map(geom_core::Interval::from_f64)
    }

    /// **A near run beside a stranger nearer than any piece's bulge rises
    /// to it by cuts** (the rounded cylinder cut clear of its torus): the
    /// line and the arc ending `1.08e-4` off its start, at `f64` and at
    /// `Interval`. The high end is the gap, between the two ends; the low
    /// end passes half of it within 32 cuts from four pieces, and is
    /// certified at the box scalar. Red where the pair holding the low
    /// end is not the one cut (the low end never rises), or a half drops
    /// its parent's low.
    #[test]
    fn a_near_run_beside_an_arc_ending_off_a_lines_start_rises_to_the_gap() {
        use geom_core::{Bounds as _, Interval};
        let ((line, span), (arc, arc_span)) = cylinder_shape();
        let gap = 1.08e-4;
        let mut run =
            NearRun::of(RunFrom::Span(&line, span), &[RunPart::Edge(&arc, arc_span)]).unwrap();
        let (high, of) = run.high().expect("a high end");
        assert!(
            (high - gap).abs() <= 1e-15 && of == 0,
            "the high end: {high:e}"
        );
        let cuts = rise_to(&mut run, 0.5);
        let low = run.low().length();
        assert!(
            low >= 0.5 * gap && low <= gap && cuts <= 32,
            "the low end at {cuts} cuts: {low:e}"
        );
        let lift = geom_core::lift::Stated(Interval::from_f64);
        let (line, arc) = (line.map_scalar(lift), arc.map_scalar(lift));
        let at = |(a, b): (f64, f64)| (Interval::from_f64(a), Interval::from_f64(b));
        let mut boxed = NearRun::of(
            RunFrom::Span(&line, at(span)),
            &[RunPart::Edge(&arc, at(arc_span))],
        )
        .unwrap();
        let boxed_cuts = rise_to(&mut boxed, 0.5);
        let low = boxed.low().length();
        assert!(low.is_certified(), "certified: {low:?}");
        assert!(
            low.lo() >= 0.5 * gap && low.hi() <= gap * (1.0 + 1e-9) && boxed_cuts <= 32,
            "the low end at Interval at {boxed_cuts} cuts: {low:?}"
        );
    }

    /// **A near run's two ends move one way, and its state is one
    /// sequence**: over 300 cuts of the rounded cylinder's shape the low
    /// end never falls and the high end never rises, so a reading that
    /// passes at the low end stays a pass refined past where it stopped;
    /// and a bracket stepped 300 times reads the same state, pair for
    /// pair, as one stepped 120 times, read, and stepped 180 more; and no
    /// live pair ever holds a low at or past the high end (it is pruned).
    /// Red where a half does not inherit its parent's low, a step depends
    /// on what was read in between, or the prune is off.
    #[test]
    fn a_near_runs_ends_move_one_way_and_its_state_is_one_sequence() {
        let ((line, span), (arc, arc_span)) = cylinder_shape();
        let of =
            || NearRun::of(RunFrom::Span(&line, span), &[RunPart::Edge(&arc, arc_span)]).unwrap();
        let mut cold = of();
        let (mut low, mut high) = (0.0, f64::INFINITY);
        for k in 0..300 {
            if !cold.step() {
                break;
            }
            let (l, h) = (cold.low().length(), cold.high().unwrap().0);
            assert!(
                l >= low && h <= high,
                "cut {k}: [{l:e}, {h:e}] after [{low:e}, {high:e}]"
            );
            assert!(
                cold.state().live.iter().all(|(.., pair)| pair.0 < h),
                "cut {k}: no live pair holds a low at or past the high end {h:e}"
            );
            (low, high) = (l, h);
        }
        let mut asked = of();
        for _ in 0..120 {
            asked.step();
        }
        let _ = (asked.low(), asked.high());
        for _ in 120..cold.cuts() {
            asked.step();
        }
        assert_eq!(asked.state(), cold.state(), "one sequence");
    }

    /// **A point is a shared cell too, and is never cut**: from a vertex
    /// a quarter arc of radius one half ends `1.08e-4` off, and every
    /// live pair's shared piece stays the point, the run rising to the
    /// gap by cutting the arc alone. A point against a point is read
    /// exact, with no cut.
    #[test]
    fn a_near_run_from_a_shared_point_cuts_only_its_strangers() {
        let (_, (arc, arc_span)) = cylinder_shape();
        let gap = 1.08e-4;
        let mut run = NearRun::of(
            RunFrom::Point(p(0.0, 0.0, 0.0)),
            &[RunPart::Edge(&arc, arc_span)],
        )
        .unwrap();
        rise_to(&mut run, 0.99);
        let low = run.low().length();
        assert!(low >= 0.99 * gap && low <= gap, "from the point: {low:e}");
        assert!(
            run.state()
                .live
                .iter()
                .all(|(_, from, _, _)| from.is_none()),
            "the point is never cut"
        );
        let mut points = NearRun::of(
            RunFrom::Point(p(0.0, 0.0, 0.0)),
            &[RunPart::Vertex(p(0.0, 3.0, 4.0))],
        )
        .unwrap();
        assert!(!points.step(), "two points: nothing to cut");
        assert_eq!(points.low().length(), 5.0, "a point against a point");
    }

    /// **Two concentric rims read their gap by the whole circle, with no
    /// cut**: quarter arcs of radius 1 and `1 + 5e-5` about one centre
    /// (the revolved notch's rims) read `5e-5` at both ends at the first
    /// state; their twin `5e-9` apart, inside the band, reads its gap at
    /// both ends too, so the high end alone is within the band. Red where
    /// a curved edge is not read about the other's whole circle (chords
    /// alone would need thousands of pieces at `5e-5`).
    #[test]
    fn concentric_rims_read_their_gap_with_no_cut() {
        let quarter = (0.0, core::f64::consts::FRAC_PI_2);
        let shared = arc_of(p(0.0, 0.0, 0.0), 1.0, quarter);
        for gap in [5e-5, 5e-9] {
            let rim = arc_of(p(0.0, 0.0, 0.0), 1.0 + gap, quarter);
            let run = NearRun::of(
                RunFrom::Span(&shared.0, shared.1),
                &[RunPart::Edge(&rim.0, rim.1)],
            )
            .unwrap();
            let (low, high) = (run.low().length(), run.high().unwrap().0);
            assert!(
                run.cuts() == 0
                    && (high - gap).abs() <= 1e-15
                    && low >= gap * (1.0 - 1e-6)
                    && low <= high,
                "rims {gap:e} apart: [{low:e}, {high:e}]"
            );
        }
    }

    /// **The start is a structure constant**: from two, four or eight
    /// pieces the rounded cylinder's shape settles to its gap, the low end
    /// within a millionth of it. Each start is one deterministic sequence
    /// of its own; what they share is where they settle.
    #[test]
    fn a_near_run_settles_alike_from_two_four_and_eight_pieces() {
        let ((line, span), (arc, arc_span)) = cylinder_shape();
        for halvings in [1, 2, 3] {
            let run = with_near_run_start(halvings, || {
                NearRun::of(RunFrom::Span(&line, span), &[RunPart::Edge(&arc, arc_span)])
            })
            .unwrap();
            let (low, cuts) = settled(run);
            assert!(
                (1.08e-4 * (1.0 - 1e-6)..=1.08e-4).contains(&low),
                "from {} pieces, {cuts} cuts: {low:e}",
                1 << halvings
            );
        }
    }

    /// **The clamped foot reads a segment at its nearest, and certifies
    /// at a box scalar** ([`least_norm`]). Two shapes the two ends'
    /// mean direction read zero on: a segment crossing over a line a
    /// half off it, its ends' offsets on either side (a long ruling past
    /// a stranger's end), and a segment beside a circle's axis whose
    /// centre is off the segment's middle (a hole a millimetre from a
    /// fillet strip). Each reads its true distance, 0.5 and 0.4, to a
    /// rounding. At `Interval`, in a generic pose a hundred units out, a
    /// segment parallel to a line and one parallel to a circle's axis
    /// (a divisor whose enclosure holds zero) read certified enclosures
    /// of their distances, 2e-8 and 0.5.
    ///
    /// Red where the foot is read by the mean direction (0 on the first
    /// two), where its quotient is not floored (no certified reading on
    /// the last two), or where the foot is not clamped to the segment
    /// (a reading past the distance).
    #[test]
    fn the_clamped_foot_reads_a_segment_at_its_nearest_at_either_scalar() {
        use geom_core::Bounds as _;
        let x_axis = segment_piece(p(0.0, 0.0, 0.0), p(1.0, 0.0, 0.0));
        let over = segment_piece(p(0.5, 0.5, -1.0), p(0.5, 0.5, 3.0));
        let crossed = x_axis.below(&over);
        assert!(
            (crossed - 0.5).abs() <= 1e-12,
            "a segment crossing over a line half a unit off it: {crossed}"
        );
        let z = Line {
            origin: p(0.0, 0.0, 0.0),
            dir: UnitVec3::exact_z(),
        };
        let core = Core {
            axis: z,
            radius: 0.1,
        };
        let beside = segment_piece(p(-1.0, 0.5, 0.0), p(3.0, 0.5, 0.0)).below_circle(&core);
        assert!(
            (beside - 0.4).abs() <= 1e-12,
            "a segment beside a circle whose centre is off its middle: {beside}"
        );
        let width = 2e-8;
        let floor = segment_piece(
            boxed(posed(p(0.0, 0.0, 0.0))),
            boxed(posed(p(1.0, 0.0, 0.0))),
        );
        let wall = segment_piece(
            boxed(posed(p(1.0, width, 0.0))),
            boxed(posed(p(0.0, width, 0.0))),
        );
        let strip = floor.below(&wall);
        assert!(strip.is_certified(), "certified: {strip:?}");
        assert!(
            strip.lo() > width * 0.999 && strip.hi() <= width * 1.001,
            "a strip 2e-8 wide: {strip:?}"
        );
        let posed_dir = posed(p(0.0, 0.0, 1.0)) - posed(p(0.0, 0.0, 0.0));
        let ring = Core {
            axis: Line {
                origin: boxed(posed(p(0.0, 0.0, 0.0))),
                dir: UnitVec3::chord(posed_dir.map(geom_core::Interval::from_f64)).0,
            },
            radius: geom_core::Interval::from_f64(1.0),
        };
        let post = segment_piece(
            boxed(posed(p(1.5, 0.0, -1.0))),
            boxed(posed(p(1.5, 0.0, 1.0))),
        )
        .below_circle(&ring);
        assert!(post.is_certified(), "certified: {post:?}");
        assert!(
            post.lo() > 0.5 - 1e-9 && post.hi() < 0.5 + 1e-9,
            "a segment parallel to a circle's axis, half a unit out: {post:?}"
        );
    }

    /// **The gauge reads a piece at its nearest, and certifies at a box
    /// scalar** ([`piece_below`]). On an ellipse of semi-axes 2
    /// and 1 in a generic pose: a piece six long across the minor
    /// vertex, 0.3 out in the plane and 0.2 off it, under a bulge of
    /// 0.01, reads `√(0.3² + 0.2²) − 0.01`, its distance less the bulge
    /// (the minor vertex is its nearest point); a piece over the centre,
    /// 0.5 off the plane, whose gauge runs over `[0, 0.25]`, reads
    /// `√(0.75² + 0.5²)`, short of its distance `√1.25`; a piece
    /// crossing the ellipse in its plane reads zero. At `Interval` the
    /// first two are certified enclosures of the same.
    ///
    /// Red where the gauge's least along the segment is read at its ends
    /// (the first reads 0.98 out, past its distance), where the height
    /// is read by an end where the ends straddle the plane, or where the
    /// bulge is not taken off.
    #[test]
    fn the_gauges_piece_form_reads_a_piece_at_its_nearest_at_either_scalar() {
        use geom_core::Bounds as _;
        let n = v(1.0, 2.0, 3.0).normalize();
        let u = n.cross(v(1.0, 0.0, 0.0)).normalize();
        let w = n.cross(u);
        let centre = p(100.0, -100.0, 100.0);
        let carrier = ellipse_at(centre, n, (2.0, 1.0), u);
        let at = |x: f64, y: f64, h: f64| centre + u * x + w * y + n * h;
        let cases = [
            (
                "across the minor vertex",
                at(-3.0, 1.3, 0.2),
                at(3.0, 1.3, 0.2),
                0.01,
                0.3_f64.hypot(0.2) - 0.01,
            ),
            (
                "over the centre",
                at(-0.3, -0.2, 0.5),
                at(0.3, 0.2, 0.5),
                0.0,
                0.75_f64.hypot(0.5),
            ),
            (
                "crossing the ellipse",
                at(1.5, 0.0, 0.0),
                at(2.5, 0.0, 0.0),
                0.0,
                0.0,
            ),
        ];
        let gauge = carrier
            .as_ellipse()
            .map(|e| e.gauge_at(0.0))
            .expect("an ellipse");
        let lifted = carrier.map_scalar(geom_core::lift::Stated(geom_core::Interval::from_f64));
        let boxed_gauge = lifted
            .as_ellipse()
            .map(|e| e.gauge_at(geom_core::Interval::from_f64(0.0)))
            .expect("an ellipse");
        for (what, a, b, bulge, want) in cases {
            let got = piece_below(&gauge, a, b, bulge);
            assert!((got - want).abs() <= 1e-9, "{what}: {got} against {want}");
            let enc = piece_below(
                &boxed_gauge,
                boxed(a),
                boxed(b),
                geom_core::Interval::from_f64(bulge),
            );
            if want > 0.0 {
                assert!(enc.is_certified(), "{what}: certified: {enc:?}");
            }
            assert!(
                enc.lo() >= want - 1e-9 && enc.lo() <= want + 1e-12,
                "{what}: {enc:?} against {want}"
            );
        }
    }

    /// A clamped planar cubic in the `xy` plane, 4 long, over `(0, 1)`,
    /// raised `z` off it.
    fn wave(z: f64) -> Curve3<f64> {
        let knots = geom_core::KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0], 3)
            .unwrap();
        let control = vec![
            p(0.0, 0.0, z),
            p(1.5, 0.4, z),
            p(2.5, -0.4, z),
            p(4.0, 0.0, z),
        ];
        Curve3::Nurbs(std::sync::Arc::new(
            geom::NurbsCurve3::new(knots, control, vec![1.0; 4]).unwrap(),
        ))
    }

    /// A closed periodic cubic through forty points of a unit circle in
    /// the plane `z`.
    fn hoop(z: f64) -> Curve3<f64> {
        let points: Vec<Point3<f64>> = (0..40)
            .map(|i| {
                let a = core::f64::consts::TAU * f64::from(i) / 40.0;
                p(a.cos(), a.sin(), z)
            })
            .collect();
        Curve3::Periodic(std::sync::Arc::new(
            geom::PeriodicNurbs3::interpolate(&points).unwrap(),
        ))
    }

    /// **A spline edge's locus is its carrier over the whole domain, so a
    /// face's run along it is no distance from it.** A strip 0.05 wide
    /// standing square on a spline 4 long, its foot cut at `1/16` into a
    /// short arc and the rest: every point of the strip is its height
    /// from the carrier, so its run from the short arc is 0.05. Read from
    /// the arc alone the strip's far stations stand up to 4 from it.
    ///
    /// The same strip on a closed periodic spline (a band of height 0.05
    /// round a unit hoop), its foot cut into an arc of `1/16` of the turn
    /// from `0.37` of it and the rest: run 0.05, where the arc alone
    /// reads up to the hoop's diameter.
    ///
    /// At `f64` and at `Interval`, never past the width and not under
    /// 99 hundredths of it.
    #[test]
    fn a_strip_along_a_spline_runs_its_width_from_a_short_arc_of_it() {
        let w = 0.05;
        let rung = |c: &Curve3<f64>, t: f64| segment(c.eval(t), c.eval(t) + v(0.0, 0.0, w));
        let (foot, top) = (wave(0.0), wave(w));
        let cut = 1.0 / 16.0;
        let strip = [
            (foot.clone(), (0.0, cut)),
            (foot.clone(), (cut, 1.0)),
            rung(&foot, 1.0),
            (top, (0.0, 1.0)),
            rung(&foot, 0.0),
        ];
        let (foot, top) = (hoop(0.0), hoop(w));
        let Curve3::Periodic(turn) = &foot else {
            unreachable!("a hoop is periodic")
        };
        let (start, turn) = (0.37 * turn.period(), turn.period());
        let band = [
            (foot.clone(), (start, start + turn / 16.0)),
            (foot.clone(), (start + turn / 16.0, start + turn)),
            (top, (0.0, turn)),
        ];
        for (what, edges) in [
            ("a clamped spline", &strip[..]),
            ("a periodic one", &band[..]),
        ] {
            let (run, (lo, hi)) = run_both(edges, 0);
            assert!(
                (0.99 * w..=w + 1e-12).contains(&run) && lo >= 0.99 * w && hi <= w + 1e-9,
                "{what}: a strip {w} wide runs {run}, [{lo}, {hi}] from a short arc"
            );
        }
    }

    /// **A station in a spline's own plane reads its distance from the
    /// whole curve**, where a hull of the curve holds the station and
    /// reads nothing. A station 0.12 off a clamped wave toward its chord,
    /// read from an arc of it; a station 0.1 inside a periodic hoop, read
    /// from arcs a sixteenth of the turn long starting in the base turn,
    /// past it and before it, on the hoop as built and on it run back.
    /// At `f64` and at `Interval` (a point station): never past the
    /// distance sampled at 20 001 points of the curve, and not under 99
    /// hundredths of it (each reads 0.997 to 0.998).
    #[test]
    fn a_station_in_a_splines_plane_reads_its_distance_from_the_whole_curve() {
        use geom_core::{Bounds, Interval};
        let sampled = |c: &Curve3<f64>, (t0, t1): (f64, f64), at: Point3<f64>| {
            (0..=20_000)
                .map(|k| (c.eval(t0 + (t1 - t0) * f64::from(k) / 20_000.0) - at).norm())
                .fold(f64::INFINITY, f64::min)
        };
        let wave = wave(0.0);
        let near = wave.eval(0.2);
        let beside = p(near.x, near.y - 0.12, 0.0);
        let mut cases = vec![(
            "a clamped wave",
            wave.clone(),
            (0.5, 0.75),
            beside,
            (0.0, 1.0),
        )];
        let Curve3::Periodic(built) = hoop(0.0) else {
            unreachable!("a hoop is periodic")
        };
        let turn = built.period();
        for (how, loop_) in [
            ("as built", (*built).clone()),
            ("run back", built.reversed()),
        ] {
            let carrier = Curve3::Periodic(std::sync::Arc::new(loop_));
            for start in [0.37, 5.25, -2.75] {
                let from = start * turn;
                cases.push((
                    how,
                    carrier.clone(),
                    (from, from + turn / 16.0),
                    p(0.9, 0.0, 0.0),
                    (0.0, turn),
                ));
            }
        }
        for (what, carrier, span, at, whole) in cases {
            let truth = sampled(&carrier, whole, at);
            let run = BoundaryStations(vec![at])
                .run_from_edge(&carrier, span)
                .length();
            let lifted = carrier.map_scalar(geom_core::lift::Stated(Interval::from_f64));
            let boxed = BoundaryStations(vec![Point3::new(
                Interval::from_f64(at.x),
                Interval::from_f64(at.y),
                Interval::from_f64(at.z),
            )])
            .run_from_edge(
                &lifted,
                (Interval::from_f64(span.0), Interval::from_f64(span.1)),
            )
            .length();
            let (lo, hi) = (boxed.lo(), boxed.hi());
            assert!(
                (0.99 * truth..=truth).contains(&run) && lo >= 0.99 * truth && hi <= truth,
                "{what} over {span:?}: {at:?} stands {truth} from the curve, read {run}, [{lo}, {hi}]"
            );
        }
    }

    /// **A strip on an uncut spline foot runs its width exactly**: the
    /// strip above read from its whole foot, at `f64` to the bit.
    #[test]
    fn a_strip_on_an_uncut_spline_foot_runs_its_width_to_the_bit() {
        let w = 0.05;
        let rung = |c: &Curve3<f64>, t: f64| segment(c.eval(t), c.eval(t) + v(0.0, 0.0, w));
        let foot = wave(0.0);
        let strip = [
            (foot.clone(), (0.0, 1.0)),
            rung(&foot, 1.0),
            (wave(w), (0.0, 1.0)),
            rung(&foot, 0.0),
        ];
        let (run, _) = run_both(&strip, 0);
        assert_eq!(
            run.to_bits(),
            0.05_f64.to_bits(),
            "the strip runs {run} from its foot"
        );
    }

    /// An ellipse of semi-axes `a` and `b` about `centre`, square to
    /// `axis`, its `a` along `u_ref`.
    fn ellipse_at(
        centre: Point3<f64>,
        axis: Vec3<f64>,
        (a, b): (f64, f64),
        u_ref: Vec3<f64>,
    ) -> Curve3<f64> {
        Curve3::ellipse(
            centre,
            axis,
            geom_core::Size::fixture(a),
            geom_core::Size::fixture(b),
            u_ref,
        )
        .unwrap()
    }

    /// **The joined reading keeps the pieces' where it is the greater**:
    /// twice out along the major axis of the ellipse of semi-axes 3 and
    /// 1, the point is 3 from the ellipse. The gauge reads 1 there and
    /// the pieces' annulus nearly 3, and the run of a face with that one
    /// station reads the annulus. Red if the cover's gauge replaces its
    /// annulus reading rather than joining it.
    #[test]
    fn the_joined_reading_keeps_the_pieces_where_they_read_more() {
        let long = ellipse_at(
            p(0.0, 0.0, 0.0),
            v(0.0, 0.0, 1.0),
            (3.0, 1.0),
            v(1.0, 0.0, 0.0),
        );
        let one = BoundaryStations(vec![p(6.0, 0.0, 0.0)]);
        let run = one
            .run_from_edge(&long, (0.0, core::f64::consts::TAU))
            .length();
        assert!(
            run > 2.9 && run <= 3.0 + 1e-12,
            "twice out along the major axis reads {run}, the pieces' near 3"
        );
    }

    /// **A short arc's stations stay on its span**: a circular segment, a
    /// chord on the `x` axis and the short arc of a circle of radius 10
    /// over it, its sagitta `0.05`. Its run from the chord is the
    /// sagitta. Red if a station is placed by the carrier's period
    /// rather than the edge's span: a quarter of the period on from the
    /// arc's start leaves the arc and reads near ten units.
    #[test]
    fn a_short_arcs_stations_stay_on_its_span() {
        let (r, sag) = (10.0_f64, 0.05_f64);
        let half = (r * r - (r - sag).powi(2)).sqrt();
        let arc = Curve3::circle(
            p(0.0, sag - r, 0.0),
            v(0.0, 0.0, 1.0),
            geom_core::Size::fixture(r),
            v(1.0, 0.0, 0.0),
        );
        let start = (half / r).acos();
        let chord = segment(p(half, 0.0, 0.0), p(-half, 0.0, 0.0));
        let edges = [chord.clone(), (arc, (start, core::f64::consts::PI - start))];
        let (float, (lo, hi)) = run_both(&edges, 0);
        assert!(
            (float - sag).abs() <= 1e-12 && lo >= sag - 1e-9 && hi <= sag + 1e-9,
            "the segment runs {float}, [{lo}, {hi}] from its chord, against its sagitta {sag}"
        );
    }

    /// The farthest any of `face` stands from the nearest of `locus`:
    /// two dense samplings, a face's run from below by the face's grid
    /// and over it by the locus's spacing.
    fn sampled_run(face: &[Point3<f64>], locus: &[Point3<f64>]) -> f64 {
        face.iter()
            .map(|x| {
                locus
                    .iter()
                    .map(|q| (*x - *q).norm())
                    .fold(f64::INFINITY, f64::min)
            })
            .fold(0.0, f64::max)
    }

    /// `run_from_edge` of the face bounded by `edges` from `edges[from]`
    /// at `f64`, and its enclosure's ends at `Interval`.
    fn run_both(edges: &[(Curve3<f64>, (f64, f64))], from: usize) -> (f64, (f64, f64)) {
        use geom_core::{Bounds, Interval};
        let float = stations(edges)
            .run_from_edge(&edges[from].0, edges[from].1)
            .length();
        let lifted: Vec<(Curve3<Interval>, (Interval, Interval))> = edges
            .iter()
            .map(|(c, (t0, t1))| {
                (
                    c.map_scalar(geom_core::lift::Stated(Interval::from_f64)),
                    (Interval::from_f64(*t0), Interval::from_f64(*t1)),
                )
            })
            .collect();
        let boxed = BoundaryStations::of_boundary(lifted.iter().map(|(c, s)| (c, *s)), [])
            .run_from_edge(&lifted[from].0, lifted[from].1)
            .length();
        (float, (boxed.lo(), boxed.hi()))
    }

    /// **A strip of a long ellipse runs from its arc no farther than the
    /// strip reaches, and the gauge reads most of it**: the ellipse of
    /// semi-axes `1/cos 1.4` and 1 (a steep cut of a unit cylinder), the
    /// face between its arcs over `θ ∈ [0.24, 1]` and `[−1, −0.24]` and
    /// the chords across at `θ = ±0.24` and `±1`, read from the first
    /// arc. Every point of the face is between the semi-axes from the
    /// centre, where the mean circle reads zero. The face's farthest
    /// point from the ellipse is about `0.836` off it (the wide chord's
    /// middle); the gauge there reads `1 − cos 1`, `0.4597`. At `f64` and
    /// at `Interval`, against the face sampled on a grid.
    ///
    /// Red if a station reads past the face (a lever past the run), or
    /// the run falls back to the mean circle's zero. This is the one row
    /// that holds the gauge's tight LOWER side (the gauge ×0.9999999 is
    /// red here alone); `geom::cover`'s
    /// `gauge_rows::the_gauges_sigma_is_the_least_semi_axis_on_a_near_circle_and_a_thin_ellipse`
    /// holds its tight upper side.
    #[test]
    fn a_strip_of_a_long_ellipse_runs_under_its_true_run() {
        let (a, b) = (1.0 / 1.4_f64.cos(), 1.0);
        let e = ellipse_at(p(0.0, 0.0, 0.0), v(0.0, 0.0, 1.0), (a, b), v(1.0, 0.0, 0.0));
        let (near, far) = (0.2393_f64, 1.0_f64);
        let at = |t: f64| p(a * t.cos(), b * t.sin(), 0.0);
        let edges = [
            (e.clone(), (near, far)),
            segment(at(far), at(-far)),
            (e.clone(), (-far, -near)),
            segment(at(-near), at(near)),
        ];
        let face: Vec<Point3<f64>> = (0..=40)
            .flat_map(|i| {
                let x = a * far.cos() + (a * near.cos() - a * far.cos()) * f64::from(i) / 40.0;
                let half = b * (1.0 - (x / a).powi(2)).sqrt();
                (0..=20).map(move |j| p(x, half * (f64::from(j) / 10.0 - 1.0), 0.0))
            })
            .collect();
        let locus: Vec<Point3<f64>> = (0..8_000)
            .map(|k| e.eval(core::f64::consts::TAU * f64::from(k) / 8_000.0))
            .collect();
        let run = sampled_run(&face, &locus);
        let (float, (lo, hi)) = run_both(&edges, 0);
        assert!(
            float <= run && hi <= run + 1e-9,
            "the strip's run {float}, [{lo}, {hi}] stays under its sampled run {run}"
        );
        let gauge = 1.0 - far.cos();
        assert!(
            (float - gauge).abs() < 1e-9 && lo >= gauge - 1e-9,
            "the strip's run reads the gauge at the wide chord's middle, {gauge}: {float}, [{lo}, {hi}]"
        );
    }

    /// **A face beside a spline edge runs under its true run**: the
    /// quadratic arch from `(0, 0, 0)` through the control point
    /// `(1, 1, 0)` to `(2, 0, 0)`, closed by the segment back, read from
    /// the arch over its own span. The face reaches half a unit from
    /// the arch (the segment's middle); at `f64` and at `Interval`, the
    /// run is under the face sampled on a grid and over a third of it.
    #[test]
    fn a_face_beside_a_spline_runs_under_its_true_run() {
        use geom_core::KnotVector;
        let knots = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
        let arch = Curve3::Nurbs(std::sync::Arc::new(
            geom::NurbsCurve3::new(
                knots,
                vec![p(0.0, 0.0, 0.0), p(1.0, 1.0, 0.0), p(2.0, 0.0, 0.0)],
                vec![1.0; 3],
            )
            .unwrap(),
        ));
        let edges = [
            (arch.clone(), (0.0, 1.0)),
            segment(p(2.0, 0.0, 0.0), p(0.0, 0.0, 0.0)),
        ];
        let face: Vec<Point3<f64>> = (0..=40)
            .flat_map(|i| {
                let x = 2.0 * f64::from(i) / 40.0;
                let top = x - x * x / 2.0;
                (0..=20).map(move |j| p(x, top * f64::from(j) / 20.0, 0.0))
            })
            .collect();
        let locus: Vec<Point3<f64>> = (0..=4_000)
            .map(|k| arch.eval(f64::from(k) / 4_000.0))
            .collect();
        let run = sampled_run(&face, &locus);
        let (float, (lo, hi)) = run_both(&edges, 0);
        assert!(
            float <= run && hi <= run + 1e-9 && float >= run / 3.0 && lo >= run / 3.0,
            "the arch's face runs {float}, [{lo}, {hi}] against its sampled run {run}"
        );
    }

    /// **A face whose stations would be two points on the shared circle
    /// runs as far as its quarters show**: a disc's rim, a full circle
    /// through `(1, 0, 0)` and `(0, 1, 0)` on the unit circle about the
    /// origin, its seam at the first and its middle at the second, read
    /// from an arc of the unit circle. The disc reaches the origin, 1
    /// from the unit circle, and no farther; its rim's quarter there
    /// reads it. At `f64` and at `Interval`.
    ///
    /// Red if a closed edge is read at its ends and middle alone: both
    /// lie on the shared circle, and the run reads zero.
    #[test]
    fn a_closed_edge_crossing_the_shared_circle_runs_to_its_quarters() {
        let rim = Curve3::circle(
            p(0.5, 0.5, 0.0),
            v(0.0, 0.0, 1.0),
            geom_core::Size::fixture(0.5_f64.sqrt()),
            v(1.0, -1.0, 0.0).normalize(),
        );
        let shared = (circle(1.0), (0.0, core::f64::consts::FRAC_PI_2));
        let edges = [shared, (rim, (0.0, core::f64::consts::TAU))];
        let (float, (lo, hi)) = run_both(&edges, 0);
        assert!(
            (1.0 - 1e-9..=1.0 + 1e-12).contains(&float) && lo >= 1.0 - 1e-9 && hi <= 1.0 + 1e-9,
            "the disc runs 1 from the unit circle: {float}, [{lo}, {hi}]"
        );
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod anchor_rows {
    use super::*;
    use geom::Surface;
    use geom_core::{Bounds, Interval};

    /// The widest coordinate of a point enclosure.
    fn width(p: Point3<Interval>) -> f64 {
        [p.x, p.y, p.z]
            .into_iter()
            .map(|c| c.hi() - c.lo())
            .fold(0.0, f64::max)
    }

    /// A scalar's two ends as their bits.
    fn ends(x: Interval) -> (u64, u64) {
        (x.lo().to_bits(), x.hi().to_bits())
    }

    /// A vector's components' ends as their bits.
    fn bits(v: Vec3<Interval>) -> [(u64, u64); 3] {
        [v.x, v.y, v.z].map(ends)
    }

    /// An anchor 1e-9 wide about `(x, y, z)`: the width a face's mean
    /// vertex carries where its loop points are read off lifted carriers.
    fn wide(x: f64, y: f64, z: f64) -> Point3<Interval> {
        let w = 1e-9;
        Point3::new(
            Interval::from_bounds(x - w, x + w),
            Interval::from_bounds(y - w, y + w),
            Interval::from_bounds(z - w, z + w),
        )
    }

    /// **A face's anchor is read at a point of itself, and the anchored
    /// carrier is the same set.** A tilted cylinder stored 200 m down its
    /// axis, lifted to `Interval` and anchored at a 1e-9-wide point 350 m
    /// along it and off it: the axis and radius keep their bits, and every
    /// sampled point of the anchored cylinder stands at the radius from
    /// the stored axis within its enclosure. Its origin is under 1e-11
    /// wide (about 1e-12: the lifted axis's ulps over the 350 m it slides),
    /// not the 2e-9 along the axis the anchor's own width would put there. A plane anchored the same
    /// way keeps its normal, and its origin lies on the stored plane within
    /// its enclosure. Red against the anchor read whole (the width), and
    /// against the anchor taken as the origin with no foot (the set).
    #[test]
    fn a_face_anchor_is_read_at_a_point_and_keeps_the_carrier() {
        let lift = |s: &Surface<f64>| s.map_scalar(geom_core::lift::Embed);
        let at = wide(0.9, -0.7, 150.0);
        let axis = Vec3::new(0.3, -0.2, 1.0);
        let stored = Surface::Cylinder {
            frame: geom::Frame::new(
                Point3::new(0.5, -0.25, -200.0),
                axis,
                Vec3::new(1.0, 0.0, -0.3),
            ),
            radius: geom::Radius::fixture(0.4, geom_core::Tol::witness()),
        };
        let (
            Surface::Cylinder {
                frame: before,
                radius,
            },
            Surface::Cylinder {
                frame: after,
                radius: r,
            },
        ) = (
            lift(&stored),
            surface_anchored_at(&lift(&stored), at, Some(AnchorPlace::new())),
        )
        else {
            panic!("a cylinder stays a cylinder");
        };
        assert_eq!(ends(r.get()), ends(radius.get()));
        assert_eq!(bits(after.axis()), bits(before.axis()));
        assert!(
            width(after.origin()) < 1e-11,
            "the anchored origin {:?}",
            after.origin()
        );
        let stored_axis = Line {
            origin: before.origin(),
            dir: before.axis_unit(),
        };
        let v = after.axis().cross(after.u_ref());
        for k in 0..8 {
            let (s, c) = (f64::from(k) * 0.8).sin_cos();
            for t in [-30.0, 0.0, 30.0] {
                let p = after.origin()
                    + after.axis() * Interval::from_f64(t)
                    + (after.u_ref() * Interval::from_f64(c) + v * Interval::from_f64(s))
                        * radius.get();
                let off = stored_axis.distance(p) - radius.get();
                assert!(off.lo() <= 0.0 && 0.0 <= off.hi(), "u {k}, t {t}: {off:?}");
            }
        }
        let plane = Surface::Plane {
            frame: geom::Frame::new(
                Point3::new(3.0, -1.0, -200.0),
                axis,
                Vec3::new(1.0, 0.0, -0.3),
            ),
        };
        let (Surface::Plane { frame: before }, Surface::Plane { frame: after }) = (
            lift(&plane),
            surface_anchored_at(&lift(&plane), at, Some(AnchorPlace::new())),
        ) else {
            panic!("a plane stays a plane");
        };
        assert_eq!(bits(after.axis()), bits(before.axis()));
        assert!(
            width(after.origin()) < 1e-11,
            "the anchored origin {:?}",
            after.origin()
        );
        let off = (after.origin() - before.origin()).dot(before.axis());
        assert!(off.lo() <= 0.0 && 0.0 <= off.hi(), "{off:?}");
    }

    /// **At `Sym<Interval>` the slid axis point lies on the stored axis as
    /// a theorem, wherever the place is.** A cylinder whose axis point and
    /// direction are parameters, anchored at a parameter point 2e-9 wide:
    /// `(c − o) × d`, the slid point's offset from the stored one across
    /// the stored direction, decides `Zero` on every component with the
    /// station whatever it is (`d × d = 0`), and the slid point is under
    /// 1e-11 wide, so a place was read and not the anchor whole. Which
    /// place is not pinned: the sentence leaves the choice free. Red
    /// against a foot off the axis, and against the anchor read whole (its
    /// 2e-9 width along the axis).
    #[test]
    fn at_sym_the_slid_axis_point_lies_on_the_stored_axis_as_an_identity() {
        use geom_core::{Decide, ParamSymbol, Sign, Sym};
        type S = Sym<Interval>;
        let budget = geom_core::SymBudget {
            max_terms: 4096,
            max_degree: 64,
        };
        let band = geom_core::Band::linear(geom_core::Tol::witness()).expect("a band");
        let w = 1e-9;
        let data = [
            (0.5, 0.5),
            (-0.25, -0.25),
            (-200.0, -200.0),
            (0.3, 0.3),
            (-0.2, -0.2),
            (1.0, 1.0),
            (0.9 - w, 0.9 + w),
            (-0.7 - w, -0.7 + w),
            (150.0 - w, 150.0 + w),
        ];
        // A cylinder whose axis point and direction are `p`'s
        // first six, anchored at `p`'s last three: the slid axis point.
        fn slid(p: &[S; 9]) -> (Point3<S>, Point3<S>, Vec3<S>) {
            let (o, d) = (Point3::new(p[0], p[1], p[2]), Vec3::new(p[3], p[4], p[5]));
            let u = Vec3::new(S::from_f64(1.0), S::zero(), S::from_f64(-0.3));
            let stored = Surface::Cylinder {
                frame: geom::Frame::new(o, d, u),
                radius: geom::Radius::fixture(S::from_f64(0.4), geom_core::Tol::witness()),
            };
            let at = Point3::new(p[6], p[7], p[8]);
            let Surface::Cylinder { frame, .. } =
                surface_anchored_at(&stored, at, Some(AnchorPlace::new()))
            else {
                panic!("a cylinder stays a cylinder");
            };
            (frame.origin(), o, d)
        }
        let (zero, slid_at) = geom_core::sym::with_session(budget, || {
            let mut id = 0;
            let mut params = |data: [(f64, f64); 9]| {
                data.map(|(lo, hi)| {
                    id += 1;
                    Sym::param_over(ParamSymbol::new(id), Interval::from_bounds(lo, hi), lo, hi)
                })
            };
            let (c, o, d) = slid(&params(data));
            let off = (c - o).cross(d);
            let zero = [off.x, off.y, off.z].map(|x| x.sign_within(band).ok().map(|d| d.sign));
            (zero, c.map(Sym::value))
        })
        .0;
        assert_eq!(zero, [Some(Sign::Zero); 3], "the slid point is on the axis");
        assert!(
            width(slid_at) < 1e-11,
            "a place was read, not the anchor whole: {slid_at:?}"
        );
    }

    /// The cylinder and the plane the rows below slide, lifted: stored
    /// 200 m down a tilted axis.
    fn stored_pair() -> (Surface<Interval>, Surface<Interval>) {
        let lift = |s: &Surface<f64>| s.map_scalar(geom_core::lift::Embed);
        let axis = Vec3::new(0.3, -0.2, 1.0);
        let u = Vec3::new(1.0, 0.0, -0.3);
        (
            lift(&Surface::Cylinder {
                frame: geom::Frame::new(Point3::new(0.5, -0.25, -200.0), axis, u),
                radius: geom::Radius::fixture(0.4, geom_core::Tol::witness()),
            }),
            lift(&Surface::Plane {
                frame: geom::Frame::new(Point3::new(3.0, -1.0, -200.0), axis, u),
            }),
        )
    }

    /// Every sampled point of `a` is a point of `b`, within its
    /// enclosure: at the radius from `b`'s axis for two cylinders, at
    /// no height over `b` for two planes. The carriers keep their axis
    /// and radius bit for bit.
    fn sampled_points_of_the_first_lie_on_the_second(
        a: &Surface<Interval>,
        b: &Surface<Interval>,
        what: &str,
    ) {
        let holds_zero = |x: Interval, at: &str| {
            assert!(x.lo() <= 0.0 && 0.0 <= x.hi(), "{what}, {at}: {x:?}");
        };
        match (a, b) {
            (
                Surface::Cylinder { frame: a, radius },
                Surface::Cylinder {
                    frame: b,
                    radius: rb,
                },
            ) => {
                assert_eq!(ends(radius.get()), ends(rb.get()), "{what}");
                assert_eq!(bits(a.axis()), bits(b.axis()), "{what}");
                let axis = Line {
                    origin: b.origin(),
                    dir: b.axis_unit(),
                };
                let v = a.axis().cross(a.u_ref());
                for k in 0..8 {
                    let (s, c) = (f64::from(k) * 0.8).sin_cos();
                    for t in [-30.0, 0.0, 30.0] {
                        let p = a.origin()
                            + a.axis() * Interval::from_f64(t)
                            + (a.u_ref() * Interval::from_f64(c) + v * Interval::from_f64(s))
                                * radius.get();
                        holds_zero(axis.distance(p) - radius.get(), &format!("u {k}, t {t}"));
                    }
                }
            }
            (Surface::Plane { frame: a }, Surface::Plane { frame: b }) => {
                assert_eq!(bits(a.axis()), bits(b.axis()), "{what}");
                let v = a.axis().cross(a.u_ref());
                for (s, t) in [(0.0, 0.0), (25.0, -40.0), (-7.0, 3.0)] {
                    let p =
                        a.origin() + a.u_ref() * Interval::from_f64(s) + v * Interval::from_f64(t);
                    holds_zero((p - b.origin()).dot(b.axis()), &format!("s {s}, t {t}"));
                }
            }
            _ => panic!("{what}: the kind changed"),
        }
    }

    /// **The slid carrier is the stored carrier's set at every place of
    /// the anchor**, not only the one the slide takes: a cylinder and a
    /// plane slid to the anchor's 64 places a quarter, a half and all the
    /// way across each coordinate (its corners among them), each given
    /// as a point, to the anchor through the door, to the anchor whole,
    /// and to an anchor one coordinate of which is a point. Sampled
    /// points of each slid carrier lie on the stored one and the stored
    /// one's on it, and every slid origin holds the foot of the anchor's
    /// middle only along the orbit (the slid carriers are one another's
    /// sets). Red against the foot dropped (the anchor taken as the
    /// origin), at any place; it pins the set, and no choice of place.
    #[test]
    fn the_slid_carrier_is_the_same_set_at_every_place_of_the_anchor() {
        let (cylinder, plane) = stored_pair();
        let at = wide(0.9, -0.7, 150.0);
        let door = || Some(AnchorPlace::<Interval>::new());
        let across = |x: Interval, f: f64| {
            let p = (x.lo() + (x.hi() - x.lo()) * f).clamp(x.lo(), x.hi());
            Interval::from_bounds(p, p)
        };
        let fractions = [0.0, 0.25, 0.5, 1.0];
        for stored in [&cylinder, &plane] {
            let mut slid = vec![
                ("through the door", surface_anchored_at(stored, at, door())),
                ("whole", surface_anchored_at(stored, at, None)),
                (
                    "one coordinate a point",
                    surface_anchored_at(
                        stored,
                        Point3::new(Interval::from_f64(0.9), at.y, at.z),
                        door(),
                    ),
                ),
            ];
            for fx in fractions {
                for fy in fractions {
                    for fz in fractions {
                        let place =
                            Point3::new(across(at.x, fx), across(at.y, fy), across(at.z, fz));
                        slid.push(("a place", surface_anchored_at(stored, place, None)));
                        slid.push((
                            "a place, through the door",
                            surface_anchored_at(stored, place, door()),
                        ));
                    }
                }
            }
            for (what, s) in &slid {
                sampled_points_of_the_first_lie_on_the_second(s, stored, what);
                sampled_points_of_the_first_lie_on_the_second(stored, s, what);
                sampled_points_of_the_first_lie_on_the_second(s, &slid[0].1, what);
            }
        }
    }

    /// **A coordinate that is no finite enclosure wider than a point is
    /// kept as it is**: an anchor of three points, of three poisoned
    /// values and of three unbounded ones each slides the cylinder and
    /// the plane to the bits the slide with no door gives, so a point
    /// keeps its bits, a poisoned value its decoration (nothing is
    /// laundered into a certified origin) and an unbounded one its
    /// width. Red against a place read off an unbounded bracket. Not
    /// against one read off an uncertified bracket: the poisoned value's
    /// ends are not finite, so the finiteness check keeps it before
    /// certification is asked
    /// (`an_uncertified_coordinate_with_finite_ends_is_kept` is that red).
    #[test]
    fn an_anchor_with_no_readable_place_slides_as_it_would_with_no_door() {
        let (cylinder, plane) = stored_pair();
        let poisoned = Interval::from_f64(-1.0).sqrt();
        assert!(!poisoned.is_certified(), "the poisoned case is poisoned");
        let origin = |s: &Surface<Interval>| match s {
            Surface::Cylinder { frame, .. } | Surface::Plane { frame } => {
                let o = frame.origin();
                [o.x, o.y, o.z].map(|c| (ends(c), c.is_certified()))
            }
            _ => panic!("the kind changed"),
        };
        for (what, x) in [
            ("a point", Interval::from_f64(0.75)),
            ("a poisoned value", poisoned),
            (
                "an unbounded value",
                Interval::from_bounds(0.0, f64::INFINITY),
            ),
        ] {
            let at = Point3::new(x, x, x);
            for stored in [&cylinder, &plane] {
                assert_eq!(
                    origin(&surface_anchored_at(stored, at, Some(AnchorPlace::new()))),
                    origin(&surface_anchored_at(stored, at, None)),
                    "{what}"
                );
            }
        }
    }

    /// **A coordinate whose enclosure is finite but not certified is kept,
    /// decoration and all**: a square root over a domain reaching below
    /// zero (`[0, 2]`, decorated `trv`) slides the cylinder and the plane
    /// to the bits, and the certification, the slide with no door gives.
    /// Red against a place read off an uncertified bracket (the value's
    /// ends read whatever its decoration), which
    /// `an_anchor_with_no_readable_place_slides_as_it_would_with_no_door`
    /// does not see: its poisoned value's ends are not finite, so the
    /// finiteness check keeps it before certification is asked.
    #[test]
    fn an_uncertified_coordinate_with_finite_ends_is_kept() {
        let (cylinder, plane) = stored_pair();
        let x = Interval::from_bounds(-1.0, 4.0).sqrt();
        assert!(
            !x.is_certified() && x.lo().is_finite() && x.hi().is_finite() && x.lo() < x.hi(),
            "the case is finite, wider than a point, and uncertified: {x:?}"
        );
        let origin = |s: &Surface<Interval>| match s {
            Surface::Cylinder { frame, .. } | Surface::Plane { frame } => {
                let o = frame.origin();
                [o.x, o.y, o.z].map(|c| (ends(c), c.is_certified()))
            }
            _ => panic!("the kind changed"),
        };
        let at = Point3::new(x, Interval::from_f64(1.0), Interval::from_f64(2.0));
        for stored in [&cylinder, &plane] {
            let through = origin(&surface_anchored_at(stored, at, Some(AnchorPlace::new())));
            assert_eq!(through, origin(&surface_anchored_at(stored, at, None)));
            assert!(!through[0].1, "the decoration is kept: {through:?}");
        }
    }

    /// **At a `Sym` whose value is a point no place is read**: a
    /// parametric cylinder anchored at a parameter point at `Sym<f64>`
    /// slides, through the door, to the node the slide with no door
    /// gives on every coordinate, so the slid point stays an expression
    /// of the parameters and re-values with them. Red against a place
    /// read off a point's bracket (the coordinate stepped back as its own
    /// unknown).
    #[test]
    fn at_a_point_valued_sym_the_anchor_keeps_its_node() {
        use geom_core::{ParamSymbol, Sym};
        type S = Sym<f64>;
        let budget = geom_core::SymBudget {
            max_terms: 4096,
            max_degree: 64,
        };
        let (through, without) = geom_core::sym::with_session(budget, || {
            let mut id = 0;
            let p = [0.5, -0.25, -200.0, 0.3, -0.2, 1.0, 0.9, -0.7, 150.0].map(|x| {
                id += 1;
                S::param(ParamSymbol::new(id), x)
            });
            let stored = Surface::Cylinder {
                frame: geom::Frame::new(
                    Point3::new(p[0], p[1], p[2]),
                    Vec3::new(p[3], p[4], p[5]),
                    Vec3::new(S::from_f64(1.0), S::zero(), S::from_f64(-0.3)),
                ),
                radius: geom::Radius::fixture(S::from_f64(0.4), geom_core::Tol::witness()),
            };
            let at = Point3::new(p[6], p[7], p[8]);
            let nodes = |s: Surface<S>| match s {
                Surface::Cylinder { frame, .. } => {
                    let o = frame.origin();
                    [o.x, o.y, o.z].map(Sym::node)
                }
                _ => panic!("a cylinder stays a cylinder"),
            };
            (
                nodes(surface_anchored_at(&stored, at, Some(AnchorPlace::new()))),
                nodes(surface_anchored_at(&stored, at, None)),
            )
        })
        .0;
        assert_eq!(through, without);
    }

    /// **At `Sym<Interval>` nothing re-values a reading through the slid
    /// point**: a cylinder whose axis point and anchor are parameters,
    /// the anchor 2e-9 wide. Slid with no door, every coordinate of the
    /// slid point re-values at other values of the parameters
    /// (`geom_core::sym::revalue::revalue`); slid through the door, none
    /// does, because each reaches the place's own unknown. Red against
    /// the place stepped back as a literal, which re-values to the foot
    /// of the place the first values chose.
    #[test]
    fn at_sym_a_reading_through_the_slid_point_does_not_revalue() {
        use geom_core::sym::revalue::revalue;
        use geom_core::{ParamSymbol, Sym};
        type S = Sym<Interval>;
        let budget = geom_core::SymBudget {
            max_terms: 4096,
            max_degree: 64,
        };
        let w = 1e-9;
        let data = [
            (0.5, 0.5),
            (-0.25, -0.25),
            (-200.0, -200.0),
            (0.9 - w, 0.9 + w),
            (-0.7 - w, -0.7 + w),
            (150.0 - w, 150.0 + w),
        ];
        let (through, without) = geom_core::sym::with_session(budget, || {
            let mut id = 0;
            let p = data.map(|(lo, hi)| {
                id += 1;
                Sym::param_over(ParamSymbol::new(id), Interval::from_bounds(lo, hi), lo, hi)
            });
            let stored = Surface::Cylinder {
                frame: geom::Frame::new(
                    Point3::new(p[0], p[1], p[2]),
                    Vec3::new(S::from_f64(0.3), S::from_f64(-0.2), S::from_f64(1.0)),
                    Vec3::new(S::from_f64(1.0), S::zero(), S::from_f64(-0.3)),
                ),
                radius: geom::Radius::fixture(S::from_f64(0.4), geom_core::Tol::witness()),
            };
            let at = Point3::new(p[3], p[4], p[5]);
            let env = |s: ParamSymbol| {
                (1..=6u64)
                    .zip([0.75, -0.5, -180.0, 1.0, -0.6, 140.0])
                    .find(|&(k, _)| ParamSymbol::new(k) == s)
                    .map(|(_, x)| x)
            };
            let revalued = |place| {
                let Surface::Cylinder { frame, .. } = surface_anchored_at(&stored, at, place)
                else {
                    panic!("a cylinder stays a cylinder");
                };
                let c = frame.origin();
                [c.x, c.y, c.z].map(|x| revalue(x.node(), &env).is_some())
            };
            (revalued(Some(AnchorPlace::new())), revalued(None))
        })
        .0;
        assert_eq!(
            without, [true; 3],
            "the slid point re-values where no place is read"
        );
        assert_eq!(
            through, [false; 3],
            "the slid point reaches the place's unknown"
        );
    }
}

#[cfg(test)]
mod wiring_rows {
    //! The anchor place's door, pinned by pointer identity at each
    //! certifying scalar (`topo/tests/certified_enclosure_impl_census.rs`,
    //! "Why a wiring row compares pointers").
    use super::{AnchorPlace, anchor_step};
    use geom_core::{CertifiedBounds, CertifiedEnclosure};

    /// `Ok(())` when every field holds its shared body; otherwise the
    /// name of the first field that does not.
    fn holds_the_anchor_place<T: CertifiedBounds>() -> Result<(), &'static str> {
        let place = AnchorPlace::<T>::new();
        if !std::ptr::fn_addr_eq(
            place.bracket,
            <T as CertifiedEnclosure>::certified_bracket as fn(_) -> _,
        ) {
            return Err("bracket is not `CertifiedEnclosure::certified_bracket`");
        }
        if !std::ptr::fn_addr_eq(place.step, anchor_step::<T> as fn(_) -> _) {
            return Err("step is not `extent::anchor_step`");
        }
        Ok(())
    }

    #[test]
    fn f64_is_wired_to_the_anchor_place() {
        assert_eq!(
            holds_the_anchor_place::<f64>(),
            Ok(()),
            "`AnchorPlace::<f64>::new()`"
        );
    }

    /// The symbolic tier holds the base scalar's door, instantiated at
    /// `Sym<f64>`.
    #[test]
    fn sym_over_f64_is_wired_to_the_anchor_place() {
        assert_eq!(
            holds_the_anchor_place::<geom_core::Sym<f64>>(),
            Ok(()),
            "`AnchorPlace::<Sym<f64>>::new()`"
        );
    }

    #[cfg(feature = "probe")]
    #[test]
    fn probe_is_wired_to_the_anchor_place() {
        assert_eq!(
            holds_the_anchor_place::<geom_core::Probe>(),
            Ok(()),
            "`AnchorPlace::<Probe>::new()`"
        );
    }

    #[test]
    fn interval_is_wired_to_the_anchor_place() {
        assert_eq!(
            holds_the_anchor_place::<geom_core::interval::Interval>(),
            Ok(()),
            "`AnchorPlace::<Interval>::new()`"
        );
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod geometry_door_rows {
    use super::*;

    const X: Vec3<f64> = Vec3::new(1.0, 0.0, 0.0);
    const Y: Vec3<f64> = Vec3::new(0.0, 1.0, 0.0);
    const Z: Vec3<f64> = Vec3::new(0.0, 0.0, 1.0);

    fn segment(a: Point3<f64>, b: Point3<f64>) -> Reach<f64> {
        Reach::Region(Cover::segment(a, b).expect("a segment's cover"))
    }

    /// **A point's stand-off is read from the ball's own centre and
    /// radius**: the ball of radius 2 about `(1, 0, 0)` holds `(2, 0, 0)`
    /// a unit inside its surface and leaves `(1, 5, 0)` 3 outside it. Red
    /// against the stand-off read from the origin (`2 − 2 = 0`, and
    /// `√26 − 2`), and against the radius added rather than taken away.
    #[test]
    fn a_points_stand_off_is_read_from_the_balls_centre() {
        let ball = ExtentBall::new(Point3::new(1.0, 0.0, 0.0), 2.0);
        assert_eq!(ball.stand_off(Point3::new(2.0, 0.0, 0.0)), -1.0, "inside");
        assert_eq!(ball.stand_off(Point3::new(1.0, 5.0, 0.0)), 3.0, "outside");
    }

    /// **A line's run toward the ball is centred on its closest
    /// approach**: the line through `(−10, 3, 0)` along `x` passes
    /// closest to the centre `(4, 0, 0)` at `t = 14`, and a radius of 5
    /// reaches 5 either way of it. Red against a run centred on the
    /// line's origin (`(−5, 5)`), and against one read about the line's
    /// distance from the centre rather than its foot.
    #[test]
    fn a_lines_run_toward_the_ball_is_centred_on_its_closest_approach() {
        let ball = ExtentBall::new(Point3::new(4.0, 0.0, 0.0), 5.0);
        let line = Line {
            origin: Point3::new(-10.0, 3.0, 0.0),
            dir: UnitVec3::exact_x(),
        };
        assert_eq!(ball.range_along(line.origin, line.dir.get()), (9.0, 19.0));
    }

    /// **A ball's lever from two pivots is its reach from the farther**,
    /// whichever is named first: the unit ball about the origin stands 4
    /// from `(3, 0, 0)` and 6 from `(0, 5, 0)`. Red against the reach from
    /// the first pivot alone (4), against the lesser of the two (4), and
    /// against the first pivot's reach widened by the pivots' distance
    /// (`4 + √34`).
    #[test]
    fn a_ball_levered_from_two_pivots_reaches_from_the_farther() {
        let ball = ExtentBall::new(Point3::origin(), 1.0);
        let (p, q) = (Point3::new(3.0, 0.0, 0.0), Point3::new(0.0, 5.0, 0.0));
        assert_eq!(ball.lever_from_either(p, q).length(), 6.0);
        assert_eq!(ball.lever_from_either(q, p).length(), 6.0);
        assert_eq!(
            ball.lever_from_either(p, p).length(),
            ball.lever_from(p).length(),
            "one pivot named twice is that pivot's lever"
        );
    }

    /// **The plane×cylinder row's pivot is the reach's own on the axis,
    /// and its lever is read from there.** The plane `z = 0`, a cylinder
    /// whose axis runs along `(cos β, 0, sin β)` through a stored origin
    /// 100 m back along it, and an edge `[4, 6]` along the axis: the
    /// pivot is the edge's middle, wherever the stored origin sits, and
    /// the lever is the edge's half-length plus the hinge's shift
    /// `|gap·c|` (`gap` the pivot's height, `c = sin β`). Red against a
    /// pivot at the stored origin (a lever of about 106), and against the
    /// shift dropped.
    #[test]
    fn the_ruled_rows_lever_is_read_at_the_reachs_pivot_on_the_axis() {
        let beta = 0.3_f64;
        let a = Vec3::new(beta.cos(), 0.0, beta.sin());
        let on_axis = |s: f64| Point3::new(1.0, 2.0, 0.5) + a * s;
        let pc = crate::intersect::PlaneCylinder {
            q: Point3::origin(),
            n: Z,
            o: on_axis(-100.0),
            a: geom::stated_direction(a),
            r: geom_core::Size::fixture(1.0),
        };
        let reach = segment(on_axis(4.0), on_axis(6.0));
        let frame = reach.ruled_pivot_lever(&pc);
        let (pivot, lever) = (frame.o, frame.lever);
        let middle = on_axis(5.0);
        assert!((pivot - middle).norm() < 1e-12, "{pivot:?}");
        let gap = middle.z;
        assert!((frame.gap_signed - gap).abs() < 1e-12 && (frame.c - beta.sin()).abs() < 1e-15);
        let want = 1.0 + (gap * beta.sin()).abs();
        assert!(
            (lever.length() - want).abs() < 1e-12,
            "lever {}, the half-length and the hinge's shift {want}",
            lever.length()
        );
    }

    /// **A face's ruled lever is read from the rulings' hinge, turn
    /// included.** The plane `z = 0` and an axis leaning `β` out of it;
    /// a face measured from a point 0.7 off the axis along `y`, at the
    /// station 5: 1.5 back and 2.5 on along the axis, 3 at its farthest.
    /// The pivot is the point's foot on the axis, `gap` above the plane;
    /// the hinge stands `−gap·sin β` along the axis from it, so the face
    /// reaches `2.5 + gap·sin β` from the hinge's station; and the point
    /// stands `gap·cos β` across the wall from the hinge, so the turn
    /// adds `(3 + gap·cos β)·sin β/(1 + cos β)`. Red against the turn
    /// dropped, the shift's sign, and the hinge left at the foot.
    #[test]
    fn a_faces_ruled_lever_is_read_from_the_hinge_with_its_turn() {
        let beta = 0.3_f64;
        let (sin, cos) = beta.sin_cos();
        let a = Vec3::new(cos, 0.0, sin);
        let on_axis = |s: f64| Point3::new(1.0, 2.0, 0.5) + a * s;
        let pc = crate::intersect::PlaneCylinder {
            q: Point3::origin(),
            n: Z,
            o: on_axis(-100.0),
            a: geom::stated_direction(a),
            r: geom_core::Size::fixture(1.0),
        };
        let face = Reach::of_face(
            on_axis(5.0) + Y * 0.7,
            (1.5, 2.5),
            ExtentBall::new(Point3::origin(), 3.0).lever(),
        );
        let frame = face.ruled_pivot_lever(&pc);
        assert!((frame.o - on_axis(5.0)).norm() < 1e-12, "{:?}", frame.o);
        let gap = on_axis(5.0).z;
        let want = 2.5 + gap * sin + (3.0 + gap * cos) * sin / (1.0 + cos);
        assert!(
            (frame.lever.length() - want).abs() < 1e-12,
            "lever {}, from the hinge with its turn {want}",
            frame.lever.length()
        );
    }

    /// **A cone's generator lever is read from its apex along its own
    /// axis**: a cone with its apex at `(0, 0, 10)` opening along `−z` at
    /// half-angle 0.4, and a reach over the heights `z ∈ [1, 3]`, whose
    /// consumed points stand 7 to 9 along the axis from the apex, so no
    /// farther than `9/cos 0.4` along a generator. Red against a window
    /// read from the world origin (`3/cos`), against the window's near
    /// end (`7/cos`), and against the cosine dropped.
    #[test]
    fn a_cones_generator_lever_is_read_from_its_apex() {
        let axis = Line {
            origin: Point3::new(0.0, 0.0, 10.0),
            dir: geom::stated_direction(-Z),
        };
        let reach = segment(Point3::new(0.5, 0.0, 1.0), Point3::new(0.5, 0.0, 3.0));
        let read = reach.generator_lever(axis, 0.4);
        let want = 9.0 / 0.4_f64.cos();
        let lever = read.lever.length();
        assert!((lever - want).abs() < 1e-12, "{lever} against {want}");
        let (lo, hi) = read.window;
        assert!(
            (lo - 7.0).abs() < 1e-12 && (hi - 9.0).abs() < 1e-12,
            "{lo}, {hi}"
        );
        assert_eq!(read.sin_cos, 0.4_f64.sin_cos());
    }

    /// **Two crossing cylinders' ball is the pair's, whatever reach it is
    /// read across.** Radius 1 along `x` through the origin and radius 2
    /// along `y` through `(0, 0, 3)`: the common perpendicular runs 3 up
    /// `z` from the origin, so the ball is centred at `(0, 0, 1.5)` out
    /// to `√(3² + 2.5²)`. Read across an edge near the crossing and one
    /// 40 m along the first axis, it is the same ball. Red against the
    /// perpendicular's foot left at the reach's pivot (a centre 40 m
    /// off), and against the radii's larger for their lesser along the
    /// perpendicular.
    #[test]
    fn two_crossing_cylinders_ball_does_not_move_with_the_reach() {
        let axes = [
            Line {
                origin: Point3::new(-7.0, 0.0, 0.0),
                dir: geom::stated_direction(X),
            },
            Line {
                origin: Point3::new(0.0, 9.0, 3.0),
                dir: geom::stated_direction(Y),
            },
        ];
        let want_r = (3.0_f64.powi(2) + 2.5_f64.powi(2)).sqrt();
        for reach in [
            segment(Point3::new(-1.0, 0.0, 1.0), Point3::new(1.0, 1.0, 2.0)),
            segment(Point3::new(40.0, 0.0, 1.0), Point3::new(41.0, 1.0, 1.0)),
        ] {
            let (perp, ball) = ExtentBall::of_crossing_cylinders(axes, [1.0, 2.0], &reach);
            assert!(
                (ball.center() - Point3::new(0.0, 0.0, 1.5)).norm() < 1e-12,
                "{:?}",
                ball.center()
            );
            assert!((ball.radius() - want_r).abs() < 1e-12, "{}", ball.radius());
            assert!((perp.foot - Point3::origin()).norm() < 1e-12);
            assert!((perp.gap - 3.0).abs() < 1e-12 && (perp.sin - 1.0).abs() < 1e-12);
        }
    }

    /// **Several edges' extent is read from below.** Three short posts,
    /// one standing 2 m out along each axis: no two of their points are
    /// farther apart than the far corners of two posts, about `2√2`,
    /// where the box about them is `2√3` corner to corner. The reading
    /// is never past the farthest pair and is most of it. Red against
    /// the box's diagonal (a bound from above), against the edges' own
    /// extents alone (0.1), and against one width in place of the
    /// widest. No edge reads zero.
    #[test]
    fn several_edges_extent_never_passes_their_farthest_pair() {
        let post = |foot: Point3<f64>, up: Vec3<f64>| {
            Curve3::Line(Line {
                origin: foot,
                dir: geom::stated_direction(up),
            })
        };
        let posts = [
            post(Point3::new(2.0, 0.0, 0.0), Y),
            post(Point3::new(0.0, 2.0, 0.0), Z),
            post(Point3::new(0.0, 0.0, 2.0), X),
        ];
        let ends: Vec<Point3<f64>> = posts
            .iter()
            .flat_map(|c| [c.eval(0.0), c.eval(0.1)])
            .collect();
        let farthest = farthest_pair(&ends);
        let read = edges_extent_inf(posts.iter().map(|c| (c, (0.0, 0.1)))).length();
        assert!(read <= farthest * (1.0 + 1e-12), "{read} past {farthest}");
        assert!(read >= 0.95 * farthest, "{read} well short of {farthest}");
        assert_eq!(edges_extent_inf::<f64>([]).length(), 0.0);
    }

    /// **A cover's diameter is read from above**: a segment's box
    /// diagonal is its length, and a unit sphere's, `2√3`, is no shorter
    /// than the 2 its farthest two points stand apart. Red against the
    /// cover's ball's radius (1) and against one box side (2 on the
    /// segment `(0,0,0)–(1,2,2)`, whose length is 3).
    #[test]
    fn a_covers_diameter_is_its_boxs_diagonal() {
        let seg = Cover::segment(Point3::origin(), Point3::new(1.0, 2.0, 2.0)).unwrap();
        assert!((cover_diameter(&seg).length() - 3.0).abs() < 1e-12);
        let sphere =
            Cover::sphere(&geom::Frame::new(Point3::new(5.0, 5.0, 5.0), Z, X), 1.0).unwrap();
        let d = cover_diameter(&sphere).length();
        assert!((d - 2.0 * 3.0_f64.sqrt()).abs() < 1e-9, "{d}");
    }
}
