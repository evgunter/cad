//! **The consumed extent** — where a carrier verdict is consumed, and
//! the lever arm it gives an angular datum (D4 ¶1: an angle means the
//! displacement it induces at the extent over which the decision is
//! consumed): a ball enclosing the consumed points ([`ExtentBall`]), and
//! what a section classifier reads its axis rows across ([`Reach`]). A
//! reach that holds its region as a cover also holds the points known on
//! it ([`Region`], [`KnownPoint`]), which the claims over an extent are
//! read at (`crate::claim`).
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
//! (`decide_across` in `geom_core::k_stats`): `SectionPoseRead::PlaneCylinderGap`,
//! `CcDecision::Coaxial`, `CcDecision::ParallelGap`, `LocusRead::InternalGap`,
//! `SectionPoseRead::ConeCylinderCoaxial`, `geom::SpiricSite::PlaneTorusTwoOvals` (`geom::spiric_regime`), `SectionPoseRead::PlaneTorusCap` and
//! `SectionPoseRead::PlaneConeApexSection`. The tightest lever reads the position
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

use geom::cover::{Around, BoxAxes, Core, Cover, Extent, ParamWindow, Pieced, Site, Uncovered};
use geom::{Conic, Curve3, Ellipse, Line};
use geom_core::UnitVec3;
use geom_core::spline::SpanLocate;
use geom_core::{Band, CertifiedBounds, Ends, Lever, Point3, Real, Vec3, is_finite_length, poison};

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
/// verdict passes the extent's centre. A face's measure re-anchors
/// nothing: it reads its record as stored.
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
    bracket: fn(T) -> Option<Ends>,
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
/// slide's door. The place is chosen (the middle of the anchor's
/// bracket). At `Interval` the point `[x, x]`; at `Sym` a place node
/// ([`Real::from_place`]): its point to a read over the box that chose
/// it, and to the identity test and a re-valuation an unknown, so
/// nothing re-values a reading at a place chosen at the nominal values.
fn anchor_step<T: CertifiedBounds>(x: f64) -> T {
    T::from_place(x)
}

/// **`surface` with each datum its kind forgets re-anchored at `at`**
/// ([`anchored_at`]): a plane's origin and the axis origin of a cylinder of
/// either kind.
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
/// chosen here, and leaves only inside the anchored datum, which carries
/// it (`geom_core`'s README, DL5.2's place row): a reader of that datum
/// as a point reads the place. No production reading takes it
/// (`work/leafrecord/the-anchors-place-door-has-no-reader-since-a-cylinder-face-reads-its-stored-origin.md`).
/// With no door (a point scalar, a scalar that carries a tangent), the
/// anchor is `at` itself.
#[must_use]
pub fn surface_anchored_at<T: Real>(
    surface: &geom::Surface<T>,
    at: Point3<T>,
    place: Option<AnchorPlace<T>>,
) -> geom::Surface<T> {
    let at = match place {
        None => at,
        Some(place) => at.map(|x| match (place.bracket)(x) {
            Some(e)
                if e.lo().is_finite()
                    && e.hi().is_finite()
                    && e.lo().to_bits() != e.hi().to_bits() =>
            {
                (place.step)(geom_core::mid_param(e.lo(), e.hi()))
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
        geom::Surface::Cylinder { frame, .. } | geom::Surface::EllipticCylinder { frame, .. } => {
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
#[derive(Clone, Copy, Debug, geom_core::MapScalar)]
pub struct ExtentBall<T: Real> {
    center: Point3<T>,
    radius: T,
}

/// A section read over its own region's ball, which no width widens.
impl<T: Real> From<ExtentBall<T>> for crate::SectionDomain<T> {
    fn from(region: ExtentBall<T>) -> Self {
        Self::own(region)
    }
}

impl<T: Real> ExtentBall<T> {
    /// The ball of `radius` about `center`, `radius` read off the
    /// geometry it encloses by the constructors here.
    #[must_use]
    fn new(center: Point3<T>, radius: T) -> Self {
        Self { center, radius }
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

    /// The ball about the same centre, `by` times as wide.
    #[must_use]
    pub fn widened(self, by: T) -> Self {
        Self::new(self.center, self.radius * by)
    }

    /// The ball about a cone's apex that every meeting of its rulings with a
    /// partner lies in: `beside`, a length read off the pair, over the sine
    /// of the least angle between the two walls' rulings.
    #[must_use]
    pub(crate) fn of_rulings_apart(apex: Point3<T>, beside: T, sine: T) -> Self {
        Self::new(apex, beside / sine)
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

    /// The ball's diameter as a lever: the farthest two of its points
    /// stand apart.
    #[must_use]
    pub fn diameter(self) -> Lever<T> {
        Lever::of_consumed_extent(self.radius * T::from_f64(2.0))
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
    /// distance from `at` ([`Cover::farthest_from`]). A region with no
    /// cover (`None`) reads the poison ball ([`Self::of_covered`]), which
    /// a reading levered at it escalates.
    #[must_use]
    pub fn of_cover_from(cover: Option<&Cover<T>>, at: Point3<T>) -> Self {
        cover.map_or_else(
            || Self::of_covered(None),
            |c| Self::new(at, c.farthest_from(&Site::Point(at))),
        )
    }

    /// **The ball about a region's world box's centre holding the
    /// region**: out to the nearer of `cover`'s far distance from that
    /// centre ([`Cover::farthest_from`]) and the box's corner. The box
    /// is the cover's own ([`Cover::box_in`]), so it holds the region,
    /// and the corner bounds the region where its far distance reads
    /// loosely: the far distance of a meet is its nearer part's, which
    /// two long faces crossing in a small square read at their length.
    #[must_use]
    pub fn of_cover_boxed(cover: &Cover<T>) -> Self {
        let (lo, hi) = cover.box_in(&BoxAxes::World);
        let half = (hi - lo) * T::from_f64(0.5);
        let at = lo + half;
        let far = cover.farthest_from(&Site::Point(at));
        Self::new(at, far.min(half.norm()))
    }

    /// **The ball a cover names** ([`Cover::ball`]): it holds the
    /// cover's region, and so the entity the cover was read of.
    #[must_use]
    pub fn of_cover(cover: &Cover<T>) -> Self {
        Self::of_extent(cover.extent())
    }

    /// [`Self::of_cover`] of a region held by its extent
    /// ([`Cover::extent`]).
    #[must_use]
    pub fn of_extent(extent: Extent<T>) -> Self {
        let (center, radius) = extent.ball();
        Self::new(center, radius)
    }

    /// **The ball holding a region and every point within `tolerance`
    /// of it**: the cover's ball ([`Self::of_cover`]) widened by a
    /// geometric tolerance, such as the band a point of two regions'
    /// section is read within.
    #[must_use]
    pub fn of_cover_within(cover: &Cover<T>, tolerance: T) -> Self {
        Self::of_extent_within(cover.extent(), tolerance)
    }

    /// [`Self::of_cover_within`] of a region held by its extent
    /// ([`Cover::extent`]).
    #[must_use]
    pub fn of_extent_within(extent: Extent<T>, tolerance: T) -> Self {
        let (center, radius) = extent.ball();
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

/// **How far two faces both run off a shared locus, as a lever**
/// ([`crate::shared_run()`]): the run read from above off the faces' covers
/// or meridian windows, a consumed extent of the pair.
pub(crate) fn shared_run_lever<T: Real>(run: T) -> Lever<T> {
    Lever::of_consumed_extent(run)
}

/// **The farthest an arc of `carrier` over `[t0, t1]` stands from
/// `pivot`**: its cover's far distance ([`Cover::farthest_from`]),
/// poison where the carrier has no cover over the span.
pub(crate) fn cover_far<T: SpanLocate>(
    carrier: &Curve3<T>,
    (t0, t1): (T, T),
    pivot: Point3<T>,
) -> T {
    carrier
        .cover_over(ParamWindow::new(t0, t1))
        .map_or_else(|_| poison(), |c| c.farthest_from(&Site::Point(pivot)))
}

/// How many pieces an edge's span is cut into where its extent is read
/// from points of it ([`edge_extent_inf`]'s sampled pairs, the
/// Lipschitz arms of [`edge_extent_sup`], and the samples' reach from
/// below of [`edge_reach_bounds`]).
// work-bound: unspendable — every piece is read, and how near the extent the bounds come turns on how many
const EXTENT_PIECES: u32 = 16;

/// How many pieces [`edge_extent_sup`]'s ellipse arm reads the arc over,
/// each from its middle ([`cover_far`] twice per piece).
// work-bound: unspendable — every piece is read, and how near the arc's extent the bound comes turns on how many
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
        Curve3::Nurbs(_) | Curve3::Periodic(_) => geom::carrier_speed::speed_sup(carrier).get(),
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
/// spline section lane: `work/lever/spline-lanes-lever-their-per-sample-reads-at-the-spans-diameter.md`),
/// and [`crate::conic_bend`]'s departure, whose bound packs a direction
/// with its lever
/// (`work/lever/sector-bounds-pack-a-direction-and-its-lever-into-one-vector.md`).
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
        // A poison speed bound or a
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

/// **What an edge's cover reads exactly**: its far or near distance
/// from a point, or only its coordinate range along the world axes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CoverRead {
    /// A distance from a point: [`edge_reach_bounds`]' far distance, and
    /// topo's arc distance floor (whether a piece walk follows the cover).
    Distance,
    /// The range along each world axis ([`edge_coordinate_along_below`]).
    Coordinates,
}

/// **Whether a read off an edge's cover is exact for the edge**: the one
/// home of that split, which [`edge_reach_bounds`],
/// [`edge_coordinate_along_below`] and topo's arc distance floor read. On
/// a line and on a circle arc the region the cover holds is the edge's
/// own, so both reads are exact. On an ellipse arc the cover is bounded
/// by the arc's exact support along each direction (the sinusoid's
/// extent over the span), so its world-axis box is the arc's own
/// coordinate range, while a distance read off it is not exact. On no
/// other kind is either.
#[must_use]
pub fn cover_is_exact<T: Real>(carrier: &Curve3<T>, read: CoverRead) -> bool {
    let own_region = match carrier {
        Curve3::Line(_) | Curve3::Circle(..) => true,
        Curve3::Ellipse(..) | Curve3::Spiric { .. } | Curve3::Nurbs(_) | Curve3::Periodic(_) => {
            false
        }
    };
    // A conic's cover is its exact support along each direction, so its
    // world-axis box is the arc's own range: the ellipse's case.
    own_region || (read == CoverRead::Coordinates && carrier.conic().is_some())
}

/// **An edge's farthest coordinate along each of `alongs`, bounded from
/// below**: the session box's measure (`[tolerance.units]`: no
/// coordinate of a model is larger in magnitude than the box), read
/// toward each face of the box, each `along` that face's signed
/// coordinate (`p.x`, `-p.x`, …). `world_box` is the box the region the
/// edge occupies spans along the world axes, which the caller reads off
/// that region (topo reads its edge's cover, `Cover::box_in` at
/// `BoxAxes::World`). Where the cover's box is the edge's own
/// coordinate range ([`cover_is_exact`] at [`CoverRead::Coordinates`]: on a
/// line and on a conic arc) the box's corner is exact (a signed coordinate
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
    match world_box.filter(|_| cover_is_exact(carrier, CoverRead::Coordinates)) {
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
#[derive(Clone, Copy, Debug, geom_core::MapScalar)]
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
    /// The bound at `side`.
    pub fn at(self, side: LeverSide) -> Lever<T> {
        match side {
            LeverSide::Below => self.below(),
            LeverSide::Above => self.above(),
        }
    }

    /// Whether the length is known exactly.
    pub fn is_exact(self) -> bool {
        matches!(self, Self::Exact(_))
    }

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

    /// The bounds on the greater of two lengths read from one point: each
    /// bound the greater of the two's, exact where both are.
    #[must_use]
    pub fn max(self, other: Self) -> Self {
        match (self, other) {
            (Self::Exact(a), Self::Exact(b)) => Self::Exact(a.max(b)),
            _ => Self::Between {
                below: self.below().max(other.below()),
                above: self.above().max(other.above()),
            },
        }
    }

    /// **How far a ray runs before it leaves a region**, off the places it can
    /// leave by: `least` the nearest any of them can be, `met` the nearest one
    /// that every value the ray stands for leaves by, and `farthest` the
    /// farthest one that only some may. `None` where the ray has nowhere to
    /// leave by. The run is never past `met`; where no place is every value's,
    /// it is never past the farthest.
    #[must_use]
    pub fn first_exit(least: T, met: Option<T>, farthest: Option<T>) -> Option<Self> {
        let below = Lever::of_consumed_extent(least);
        Some(match (met, farthest) {
            (Some(_), None) => Self::Exact(below),
            (Some(above), Some(_)) | (None, Some(above)) => Self::Between {
                below,
                above: Lever::of_consumed_extent(above),
            },
            (None, None) => return None,
        })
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

    /// **The bounds on a far distance read from one point, for the same
    /// thing read from another `moved` away**: the two distances differ by
    /// at most `moved` (the triangle inequality), so each bound gives by
    /// it, the one from below no further than nothing. A caller reading
    /// from the point the bounds were taken at moves nothing and keeps
    /// them as they are.
    #[must_use]
    pub fn widened(self, moved: T) -> Self {
        Self::Between {
            below: Lever::of_consumed_extent((self.below().length() - moved).max(T::zero())),
            above: Lever::of_consumed_extent(self.above().length() + moved),
        }
    }
}

/// **How far an edge reaches from the point it is read from** (any
/// point: a vertex of the edge, a foot on it, or a point off it),
/// bounded from both sides, with that point: a line's chord and a circle
/// arc's reach exact, an ellipse's, a spiric's or a spline's between its
/// samples' reach and its region's far distance ([`edge_reach_bounds`]),
/// the exactness decided once, at the mint, by the carrier's kind. An
/// edge's one mint is [`Self::of_edge`]; a wedge's sheet, which is no
/// edge, states its face's run ([`Self::of_sheet`]). A ray out of that point: read for a ray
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
    /// **The reach's bounds as a length**, for a reading that takes the
    /// reach unplaced: the one way out of an unplaced reach as a length (a
    /// [`PlacedReach`] has none). A corner's arm and a wedge side read a
    /// reach placed at their point ([`crate::sector_shape::CornerArm`] and
    /// the wedge doors) and do not come through here; a reader that builds
    /// one here instead is a seam, and names itself as one
    /// (`work/lever/the-bound-side-reading-takes-the-departure-record.md`).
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
    /// ([`SideLength`]). A placed reach is known from both sides whatever
    /// the two points read: a point scalar that reads them one would
    /// decide once what an enclosure decides at both bounds. For a
    /// direction leaving one point read against a
    /// corner at another (two bodies' coincident vertices, a census point
    /// beside an edge's foot).
    #[must_use]
    pub fn placed_at(self, at: Point3<T>) -> PlacedReach<T> {
        PlacedReach {
            bounds: self
                .bounds
                .widened(points_lever_from(at, [self.from]).length()),
            mint: self.from,
            at,
            underflowed: self.underflowed,
        }
    }

    /// **How far a wedge's sheet reaches from `from`, a point of the line
    /// it leaves**: `bounds` on how far its face runs off that line, along
    /// the sheet. A turn of the sheet about the line moves the face by the
    /// turn times this length, however long the line's edge is.
    #[must_use]
    pub fn of_sheet(from: Point3<T>, bounds: LeverBounds<T>) -> Self {
        Self {
            bounds,
            from,
            underflowed: false,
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
    /// the point the pair is read at. It is carried whatever the two points
    /// read, never dropped where they read equal: two enclosures that read
    /// equal are not one point. `None` where both sides leave the point the
    /// pair is read at, which a caller says of two sides that leave one
    /// point by construction ([`SideLength::unplaced`]).
    fn gap_to(self, other: Self) -> Option<T> {
        let read = self.read_at().or(other.read_at())?;
        let (a, b) = (self.ray().unwrap_or(read), other.ray().unwrap_or(read));
        Some(points_lever_from(a, [b]).length())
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
    /// bound. Both sides of a pair stated so leave one point and carry no
    /// gap: a caller says it of two sides that leave one stored point, by
    /// its key (one vertex, two vertices on one point key, one foot), never
    /// of two points that only read equal. Its gap to a side placed off that point is then the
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

    /// **The gap between a corner's two sides, this one and `next`**: none
    /// where neither was placed, since the two are read at the corner's
    /// one point ([`crate::sector_shape::CornerArm::of`]) and an unplaced
    /// ray leaves where it is read; otherwise [`Self::gap_to`].
    pub(crate) fn corner_gap(self, next: Self) -> Option<T> {
        match (self.origin, next.origin) {
            (Origin::At(_), Origin::At(_)) => None,
            _ => self.gap_to(next),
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
    pub fn decide_levered<N: geom_core::Names>(
        self,
        other: Self,
        names: (N, N),
        x: T,
        band: geom_core::Band,
    ) -> Result<geom_core::Sign, N::Escalation> {
        decide_at_lever_off(
            names,
            self.bounds,
            self.gap_to(other),
            |arm| geom_core::Margin::levered(x, arm),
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

/// Whether two points are one, coordinate by coordinate
/// ([`Real::same_number`]).
pub(crate) fn same_point<T: Real>(a: Point3<T>, b: Point3<T>) -> bool {
    a.x.same_number(b.x) && a.y.same_number(b.y) && a.z.same_number(b.z)
}

impl<T: SpanLocate> EdgeReach<T> {
    /// **An edge's one mint**: how far the edge on `carrier` over `span`
    /// reaches from `vertex`, **any point**: a vertex of the edge, a
    /// point's foot on it, or a point off it (a census contact point, a
    /// face's vertex a whole-face reading folds over every edge of the
    /// face). What it bounds is the edge's far distance from that point,
    /// which is defined wherever the point is: `cover` the region the edge
    /// occupies (topo's edge cover: a line's segment between the edge's ends,
    /// a curve's carrier hulled with them), its far distance from `vertex` read here from above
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
    /// (`crates/geom-core/README.md`, "Levers and extents").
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
            // cover-reader: two-sided — a curved edge's reach from its vertex, from below its samples' and from above the far distance of the region its caller read: a corner's arm is the lesser of two such reaches and every corner predicate decides at both bounds and acts only where they agree, so a looser cover only turns agreement into a straddle, which refuses; on a line or a circle arc the reach is the far distance itself, exact, where a looser cover lengthens the arm and reads a definite sign sooner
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
pub fn decide_at_lever<N: geom_core::Names, T: geom_core::Decide>(
    names: (N, N),
    lever: LeverBounds<T>,
    margin: impl Fn(Lever<T>) -> geom_core::Margin<T>,
    band: geom_core::Band,
) -> Result<geom_core::Decided, N::Escalation> {
    decide_at_lever_off(names, lever, None, margin, band)
}

/// **[`decide_at_lever`] of a reading taken off the point it stands
/// for** by up to `gap` ([`EdgeReach::placed_at`]): each reading at a
/// bound of the lever is read across `± gap`
/// ([`geom_core::k_stats::decide_across`]), a definite sign only past the
/// band by more than the gap, a Zero only within it by more. What it
/// records depends on the sign it answers and never on what the gap reads.
/// With no gap it is [`decide_at_lever`].
///
/// # Errors
///
/// As [`decide_at_lever`].
pub fn decide_at_lever_off<N: geom_core::Names, T: geom_core::Decide>(
    names: (N, N),
    lever: LeverBounds<T>,
    gap: Option<T>,
    margin: impl Fn(Lever<T>) -> geom_core::Margin<T>,
    band: geom_core::Band,
) -> Result<geom_core::Decided, N::Escalation> {
    both_sides(
        names.1,
        &[lever],
        |side| read_off(names, margin(lever.at(side)), gap, band),
        |straddle| straddle,
        band,
    )
}

/// **[`decide_at_lever`] of a claim that a length keeps to a bound**
/// ([`geom_core::k_stats::decide_bound`]): `within` is how far the length
/// stands on the allowed side at a lever. Decided once under `names.0` where
/// the lever is exact, else at both its bounds, an answer only where the two
/// agree and their straddle under `names.1` where they do not.
///
/// # Errors
///
/// Either reading's escalation, or the straddle.
pub fn decide_bound_at_lever<N: geom_core::Names, T: geom_core::Decide>(
    names: (N, N),
    lever: LeverBounds<T>,
    within: impl Fn(Lever<T>) -> geom_core::Margin<T>,
    band: geom_core::Band,
) -> Result<geom_core::k_stats::Kept, N::Escalation> {
    use geom_core::k_stats::{decide_bound, decide_reported, straddle};
    let at = |side| decide_bound(names.0, within(lever.at(side)), band);
    let above = at(LeverSide::Above)?;
    if lever.is_exact() || at(LeverSide::Below)? == above {
        return Ok(above);
    }
    // One bound fails the claim and the other keeps it within the zero band:
    // the two are decided apart, the failing one below.
    let decided = |side| decide_reported(names.0, within(lever.at(side)), band);
    let (a, b) = (decided(LeverSide::Above)?, decided(LeverSide::Below)?);
    let (lower, upper) = if a.sign < b.sign { (a, b) } else { (b, a) };
    Err(straddle(names.1, lower, upper, band))
}

/// **One reading at both bounds of the length it is levered at**: `settle`
/// decides the reading at a length by its caller's own rule (the band
/// alone; a gap, [`decide_at_lever_off`]; a slack), once where the length
/// is exact, else at each bound, and the two are agreed: a definite sign
/// served at the bound from below, a Zero at the bound from above, and
/// two that differ refused as their straddle under `straddle_name`
/// (`geom_core::k_stats::straddle`). The door of one lever read at both
/// bounds under a caller's rule ([`decide_at_lever_off`] with the gap
/// rule, `topo::link::metric` with the link's slack rule); its readings
/// agree through one private `agreed`.
///
/// # Errors
///
/// Either bound's refusal, or the straddle.
pub fn settle_at_bounds<
    N: geom_core::decision::Names,
    T: geom_core::Real,
    E: From<geom_core::Indeterminate>,
>(
    straddle_name: N,
    lever: LeverBounds<T>,
    settle: impl Fn(Lever<T>) -> Result<geom_core::Decided, E>,
    band: geom_core::Band,
) -> Result<geom_core::Decided, E> {
    settle_at_sides(straddle_name, &[lever], |side| settle(lever.at(side)), band)
}

/// **A length or a sum of lengths known exactly or from both sides**: what
/// [`settle_at_sides`] reads whether a reading needs both sides from.
pub trait Bounded {
    /// Whether it is known exactly, so one side reads it.
    fn is_exact(&self) -> bool;
}

impl<T: Real> Bounded for LeverBounds<T> {
    fn is_exact(&self) -> bool {
        LeverBounds::is_exact(*self)
    }
}

impl<T: Real> Bounded for Spread<T> {
    fn is_exact(&self) -> bool {
        self.exact
    }
}

/// **`Σ wᵢ / lᵢ` over rays reaching `lᵢ`, bounded from both sides**: what
/// a direction `v = Σ wᵢ·ûᵢ` drawn in a wedge is read over. Its far side
/// along `v̂`, the distance to the segment joining the rays' far points,
/// is `|v| / Σ(wᵢ / lᵢ)` ([`Spread::far_side`]). A term with `wᵢ > 0`
/// falls as `lᵢ` grows and one with `wᵢ < 0` rises, so a weight's sign
/// says which bound of its reach bounds the sum from which side: the sum
/// is greatest (`most`, the far side's bound from below) with the
/// positive weights' reaches from below and the negative ones' from
/// above, least (`least`, its bound from above) the other way round.
/// Exact where every reach is: a fact of how the reaches are known, and
/// not of the weights.
#[derive(Clone, Copy, Debug, geom_core::MapScalar)]
pub struct Spread<T> {
    most: T,
    least: T,
    exact: bool,
}

impl<T: geom_core::Decide> Spread<T> {
    /// One ray of weight 1 reaching `reach`.
    #[must_use]
    pub fn of_reach(reach: LeverBounds<T>) -> Self {
        Self {
            most: T::one() / reach.below().length(),
            least: T::one() / reach.above().length(),
            exact: reach.is_exact(),
        }
    }

    /// **The sum weighted by `w`**, of either sign or zero: `most` is the
    /// greater of the two bounds times `w`, `least` the lesser. Nothing is
    /// asked of `w`'s sign, so an enclosure about zero is weighted as a
    /// value is, each of its members' bounds held. Whether the sum it goes
    /// into gives an extent is [`Spread::far_side`]'s.
    #[must_use]
    pub fn weighted(self, w: T) -> Self {
        let (most, least) = (self.most * w, self.least * w);
        Self {
            most: most.max(least),
            least: most.min(least),
            ..self
        }
    }

    /// The two sums added: each bound the sum of the two's.
    #[must_use]
    pub fn plus(self, other: Self) -> Self {
        Self {
            most: self.most + other.most,
            least: self.least + other.least,
            exact: self.exact && other.exact,
        }
    }

    /// The sum at `side`: the greatest it can be at the bounds from below,
    /// the least at those from above.
    #[must_use]
    pub fn at(self, side: LeverSide) -> T {
        match side {
            LeverSide::Below => self.most,
            LeverSide::Above => self.least,
        }
    }

    /// **The far side along `v`, `|v| / Σ(wᵢ / lᵢ)`, from both sides**:
    /// from below over the greatest sum, from above over the least. A
    /// region's far distance along a direction, not a factor on a lever.
    /// `None` where the least sum or `|v|` is not positive for every value
    /// it stands for (the sum can vanish or change sign, or the rays
    /// cancel): the direction then has no extent, and no lever of
    /// non-positive length is made. A structure decision
    /// ([`geom_core::structure_ascends`]), not one against the band.
    #[must_use]
    pub fn far_side(self, norm: T) -> Option<LeverBounds<T>> {
        let zero = T::zero();
        let positive = |x: T| geom_core::structure_ascends(zero, x);
        if !(positive(self.least) && positive(self.most) && positive(norm)) {
            return None;
        }
        let below = Lever::of_consumed_extent(norm / self.most);
        Some(if self.exact {
            LeverBounds::Exact(below)
        } else {
            LeverBounds::Between {
                below,
                above: Lever::of_consumed_extent(norm / self.least),
            }
        })
    }
}

impl<T: geom_core::Decide> Spread<T> {
    /// **`held`, or the far side along a unit direction where that is less**
    /// ([`Self::far_side`]). Where only some of the values the direction stands
    /// for lie in the wedge (`holds` is false), or the far side is not bounded
    /// for all of them, it bounds the length from below alone: a value outside
    /// has all of `held`.
    #[must_use]
    pub fn within(self, held: LeverBounds<T>, holds: bool) -> LeverBounds<T> {
        let one = T::one();
        match self.far_side(one).filter(|_| holds) {
            Some(run) => held.min(run),
            None => LeverBounds::Between {
                below: Lever::of_consumed_extent(
                    one / self.at(LeverSide::Below).max(one / held.below().length()),
                ),
                above: held.above(),
            },
        }
    }
}

/// **Which bound of every length a reading is levered at** ([`settle_at_sides`]):
/// all of them from below together, or all from above together.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LeverSide {
    /// Every length at its bound from below.
    Below,
    /// Every length at its bound from above.
    Above,
}

/// **[`settle_at_bounds`] of a reading set by several lengths at once**,
/// each known exactly or from both sides, every one rising the reading's
/// magnitude as it grows: read once where every length `of` is exact, else
/// with all of them from below and with all from above, agreed. A
/// reading monotone in each length takes its extremes at those two, so
/// an agreed verdict holds for every length between.
///
/// # Errors
///
/// Either side's refusal, or the straddle.
pub fn settle_at_sides<
    N: geom_core::decision::Names,
    B: Bounded,
    E: From<geom_core::Indeterminate>,
>(
    straddle_name: N,
    of: &[B],
    settle: impl Fn(LeverSide) -> Result<geom_core::Decided, E>,
    band: geom_core::Band,
) -> Result<geom_core::Decided, E> {
    both_sides(
        straddle_name,
        of,
        settle,
        |straddle| E::from(N::erase(straddle)),
        band,
    )
}

/// The body of the both-bounds doors: `settle` once where every length is
/// exact, else at both sides and [`agreed`], a disagreement refused as
/// `refuse` makes it of the straddle.
fn both_sides<N: geom_core::decision::Names, B: Bounded, E>(
    straddle_name: N,
    of: &[B],
    settle: impl Fn(LeverSide) -> Result<geom_core::Decided, E>,
    refuse: impl FnOnce(N::Escalation) -> E,
    band: geom_core::Band,
) -> Result<geom_core::Decided, E> {
    if of.iter().all(Bounded::is_exact) {
        return settle(LeverSide::Below);
    }
    agreed(
        straddle_name,
        settle(LeverSide::Below)?,
        settle(LeverSide::Above)?,
        band,
    )
    .map_err(refuse)
}

/// One reading `m`, read across `± gap` where the caller carries one
/// ([`geom_core::k_stats::decide_across`]); alone for a lever with no
/// second point, and for a corner whose two sides leave one.
fn read_off<N: geom_core::Names, T: geom_core::Decide>(
    names: (N, N),
    m: geom_core::Margin<T>,
    gap: Option<T>,
    band: geom_core::Band,
) -> Result<geom_core::Decided, N::Escalation> {
    use geom_core::k_stats::{decide_across_served, decide_reported};
    match gap {
        None => decide_reported(names.0, m, band),
        Some(gap) => decide_across_served([names.0, names.1], m.value(), gap, band),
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
pub fn decide_between<N: geom_core::Names, T: geom_core::Decide>(
    names: (N, N),
    lower: geom_core::Margin<T>,
    upper: geom_core::Margin<T>,
    band: geom_core::Band,
) -> Result<geom_core::Decided, N::Escalation> {
    use geom_core::k_stats::decide_reported;
    agreed(
        names.1,
        decide_reported(names.0, lower, band)?,
        decide_reported(names.0, upper, band)?,
        band,
    )
}

/// Two readings of one datum, `lower` at the lesser end of what it may
/// be (a length's bound from below) and `upper` at the greater: the agreed
/// verdict, a definite sign's reading the one from below and a Zero's the
/// one from above, or their straddle under `straddle_name`.
fn agreed<N: geom_core::decision::Names>(
    straddle_name: N,
    lower: geom_core::Decided,
    upper: geom_core::Decided,
    band: geom_core::Band,
) -> Result<geom_core::Decided, N::Escalation> {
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
/// edge's cover, a line's segment between the edge's ends and a curve's
/// carrier hulled with them): the lever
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
    if cover_is_exact(carrier, CoverRead::Distance) {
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
    // cover-reader: two-sided — the door itself: a carrier span's reach from a point, its cover over the span from above and the samples from below; each reader takes the bound its verdict is owed and is registered for it
    edge_reach_bounds(carrier, (t0, t1), pivot, above)
}

/// How many pieces [`span_gap_from_below`] reads its first span in.
// work-bound: unspendable — every piece is read, and how near the gap the floor comes turns on how many
const GAP_PIECES: usize = 16;

/// [`span_gap_from_below`]'s reading.
#[derive(Clone, Copy, Debug)]
pub struct SpanGap<T> {
    /// The farthest the first span's samples stand from the second
    /// span's ends: how far the first span reaches past them.
    pub past_ends: T,
    /// The farthest the first span's samples stand from the second span,
    /// over the samples that stand at least `beside` from its ends.
    pub gap: T,
}

/// **The largest distance from the span `[a0, a1]` of `a` to the span
/// `[b0, b1]` of `b`, beyond `beside` of the second span's ends, read
/// from below**, beside how far the first span reaches past those ends.
/// The first span is read at its samples (its ends and the ends of
/// `GAP_PIECES` even pieces of its parameter). Each sample's distance
/// is the distance to the second span itself: to its carrier's nearest
/// point where that lies in the span ([`Curve3::nearest`], brought into
/// the span's turn), else to the nearer of its ends, which on a circle is
/// the span's nearest point to a point whose foot lies off it. A
/// maximum over points of the span is at most the maximum over the whole
/// span, so the reading is never past the truth; a sample within
/// `beside` of the second span's ends is no farther than `beside` from
/// the span, so leaving it out hides no distance past `beside`.
///
/// DESIGN `[topology.census]`'s number for two cells that share a vertex
/// is this over the shorter cell with `beside` the band's escalation:
/// near what two cells share every pair is within the band, and that
/// neighbourhood's extent is not a number the census reads. Poison where
/// the second carrier has no nearest point.
pub fn span_gap_from_below<T: geom_core::Decide>(
    a: &Curve3<T>,
    (a0, a1): (T, T),
    b: &Curve3<T>,
    (b0, b1): (T, T),
    beside: T,
) -> SpanGap<T> {
    let ends = [b.eval(b0), b.eval(b1)];
    let pieces = T::integer(GAP_PIECES);
    (0..=GAP_PIECES).fold(
        SpanGap {
            past_ends: T::zero(),
            gap: T::zero(),
        },
        |far, k| {
            let q = a.eval(a0 + (a1 - a0) * (T::integer(k) / pieces));
            let to_ends = (q - ends[0]).norm().min((q - ends[1]).norm());
            let to_b = match b.nearest(q, b0) {
                geom::Nearest::At(t) => {
                    let turn = b.period();
                    let t = turn.map_or(t, |p| p.at_or_above(t, b0));
                    // Its place in the span is read on every copy, and the point is one on each.
                    let past = turn.map_or(t, |p| p.copies_from(t, b0)) - b1;
                    past.select_le_zero((q - b.eval(t)).norm().min(to_ends), to_ends)
                }
                // Every point of the circle is as near as its clearance, a
                // bound from below, the side this reading is taken from.
                geom::Nearest::Every { clearance } => clearance.min(to_ends),
                geom::Nearest::Unread => poison(),
            };
            SpanGap {
                past_ends: far.past_ends.max(to_ends),
                gap: far
                    .gap
                    .max((beside - to_ends).select_le_zero(to_b, T::zero())),
            }
        },
    )
}

/// **What a section classifier reads its axis rows across**: where on
/// an axis the gap is read ([`Reach::foot_on`]), and the lever a tilt
/// pinned there is metered at ([`Reach::lever_from`]); a
/// [`Reach::Region`] also holds the points known on it ([`Reach::known`]),
/// and is the one variant the claims over an extent read
/// (`crate::claim`). The module docs state the rule its callers hold.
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
        /// The axis `below` and `above` were measured along.
        axis: UnitVec3<T>,
        /// How far the face reaches from `at` against the axis.
        below: T,
        /// How far the face reaches from `at` along the axis.
        above: T,
        /// The face's farthest distance from `at`.
        across: Lever<T>,
    },
    /// A region held as its cover and the points known on it
    /// ([`Region`]): an edge over its span ([`Self::of_span`]), a face
    /// ([`Self::of_face_region`]), or a cover with no point known
    /// ([`Self::of_cover`]), read at the middle of its
    /// window along an axis ([`Self::foot_on`]) and levered by the
    /// cover's far distance from there ([`Self::lever_from`]).
    Region(Region<T>),
}

/// **A point known on a reach**: placed by one of the reach's
/// constructors ([`Reach::of_span`]: a point of an edge's carrier inside
/// its span; [`Reach::of_face_region`]: a vertex its caller hands, or a
/// point of an edge carrier it hands), or a point of a face's carrier
/// decided to lie in the face ([`InsidePoint`], held by
/// [`Reach::with_inside`]). A reader of a reach cannot make
/// one (it is built only in this module); what is held of the geometry a
/// caller hands those constructors is that each caller states, at the
/// call, why it is the reach's own (`clippy.toml`'s `disallowed-methods`,
/// allowed at each site by its `known-point:` reason). Read with
/// [`Self::point`].
#[derive(Clone, Copy, Debug)]
pub struct KnownPoint<T: Real>(Point3<T>);

impl<T: Real> KnownPoint<T> {
    /// Where the point stands.
    #[must_use]
    pub fn point(self) -> Point3<T> {
        self.0
    }
}

/// **A point of a face's carrier decided to lie in the face**: the
/// token a face's reach takes such a point as ([`Reach::with_inside`]).
/// It is minted where the placement door decides the point in the face
/// (`topo`'s `face_reach`, the one call of [`Self::placed`], fenced as
/// every point-placing constructor is, and the one module the token is
/// read in), and records how it was placed: which pass of the placement
/// decided it ([`Placed`]), and on a plane the margin that decided the
/// point on the plane. A curved face's interior placement decides
/// through its own rows (a winding, a spline face's trim at its foot),
/// each logged under its own name, and records no margin here.
#[derive(Clone, Copy, Debug)]
pub struct InsidePoint<T: Real> {
    point: KnownPoint<T>,
    placed: Placed,
    margin: Option<geom_core::MarginDiag>,
}

/// **How an [`InsidePoint`] was placed in its face.**
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Placed {
    /// On a plane face: decided on the plane, then held inside its
    /// boundary by the plane's containment.
    PlaneTrim,
    /// On a curved face, by its interior placement (a winding, or a
    /// spline face's trim at its foot), whose decisions are logged under
    /// their own rows. The boundary pass that runs first answers only a
    /// point on the boundary, so no point inside is placed by it.
    CurvedInterior,
}

impl<T: Real> InsidePoint<T> {
    /// **The token for `point`, decided in its face as `placed` says**,
    /// with the `margin` that decided it on its face's plane, where the
    /// face is a plane.
    /// Fenced (`clippy.toml`'s `disallowed-methods`): its one caller says
    /// at the call why the point is the face's own (`known-point: …`).
    #[must_use]
    pub fn placed(point: Point3<T>, placed: Placed, margin: Option<geom_core::MarginDiag>) -> Self {
        Self {
            point: KnownPoint(point),
            placed,
            margin,
        }
    }

    /// Where the point stands.
    #[must_use]
    pub fn point(&self) -> Point3<T> {
        self.point.0
    }

    /// How it was placed.
    #[must_use]
    pub fn how(&self) -> Placed {
        self.placed
    }

    /// The margin that decided it on its face's plane, where the face
    /// is a plane.
    #[must_use]
    pub fn margin(&self) -> Option<geom_core::MarginDiag> {
        self.margin
    }
}

/// **A region as its cover and the points known on it**
/// ([`Reach::Region`]). The cover holds the region and every point
/// known on it. A reader reads both and adds neither (the fields are
/// private and every constructor is on [`Reach`]); each known point is
/// one a constructor's caller placed, with its reason at the call
/// ([`KnownPoint`]).
#[derive(Clone, Debug)]
pub struct Region<T: Real> {
    cover: Cover<T>,
    known: Vec<KnownPoint<T>>,
}

impl<T: Real> Region<T> {
    /// The cover the region is held as.
    #[must_use]
    pub fn held(&self) -> &Cover<T> {
        &self.cover
    }

    /// The points known on the region.
    #[must_use]
    pub fn known(&self) -> &[KnownPoint<T>] {
        &self.known
    }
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
    /// the surface's `axis` either way from `at`, `below` and `above` (the
    /// axial positions of its boundary, as its reader reads them), and
    /// its farthest distance from `at`, a read of its boundary.
    #[must_use]
    pub fn of_face(
        at: Point3<T>,
        (axis, (below, above)): (UnitVec3<T>, (T, T)),
        across: Lever<T>,
    ) -> Self {
        Self::Face {
            at,
            axis,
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
    /// an edge hands its edge's own cover. Its known points are the
    /// carrier's at the span's ends and middle.
    ///
    /// # Errors
    ///
    /// [`Uncovered`] where the carrier has no cover over the span, and
    /// [`Unknown::NonFinite`](geom::cover::Unknown::NonFinite) where a point
    /// it would place is not a finite number.
    pub fn of_span(carrier: &Curve3<T>, (t0, t1): (T, T)) -> Result<Self, Uncovered> {
        let cover = carrier.cover_over(ParamWindow::new(t0, t1))?;
        let known: Vec<_> = points_in_span(carrier, (t0, t1)).collect();
        if !known.iter().all(|k| finite(k.0)) {
            return Err(Uncovered::new(
                geom::cover::Entity::Curve(carrier.kind()),
                geom::cover::Unknown::NonFinite,
            ));
        }
        Ok(Self::Region(Region { cover, known }))
    }

    /// **A face as its region**: `cover`, the face's cover as its reader
    /// reads it (`topo`'s face cover), held with every point the
    /// constructor places on it: each of the boundary's `vertices`, and
    /// each boundary edge's carrier at its span's ends and middle
    /// (`edges`, each carrier with its span). The cover is hulled with
    /// those points, so it holds every point known on it whatever cover
    /// it is handed.
    ///
    /// # Errors
    ///
    /// [`NotAPoint`], with the point, where a point it would place is not a
    /// finite number: no such point is known.
    pub fn of_face_region(
        cover: Cover<T>,
        vertices: &[Point3<T>],
        edges: &[(&Curve3<T>, (T, T))],
    ) -> Result<Self, NotAPoint<T>> {
        let known = vertices
            .iter()
            .map(|&p| KnownPoint(p))
            .chain(edges.iter().flat_map(|&(c, span)| points_in_span(c, span)))
            .collect();
        Region::holding(cover, known).map(Self::Region)
    }
}

/// The points an edge's carrier places inside its span: its ends and its
/// middle.
fn points_in_span<T: SpanLocate>(
    carrier: &Curve3<T>,
    (t0, t1): (T, T),
) -> impl Iterator<Item = KnownPoint<T>> + '_ {
    [t0, geom_core::mid_param(t0, t1), t1]
        .into_iter()
        .map(|t| KnownPoint(carrier.eval(t)))
}

/// **A point handed to a reach's constructor that is not a finite
/// number** ([`Reach::of_face_region`]), refused where it would have been
/// placed: no reach knows it.
#[derive(Clone, Copy, Debug)]
pub struct NotAPoint<T: Real>(pub Point3<T>);

/// Every coordinate of `p` is a finite number.
fn finite<T: Real>(p: Point3<T>) -> bool {
    is_finite_length(p.x) && is_finite_length(p.y) && is_finite_length(p.z)
}

impl<T: Real> Region<T> {
    /// `cover` hulled with the points `known` on it, so it holds them;
    /// refused at the first point that is not a finite number.
    fn holding(cover: Cover<T>, known: Vec<KnownPoint<T>>) -> Result<Self, NotAPoint<T>> {
        if let Some(bad) = known.iter().find(|k| !finite(k.0)) {
            return Err(NotAPoint(bad.0));
        }
        let points: Vec<_> = known.iter().map(|k| k.0).collect();
        let cover = match Cover::points(points) {
            Some(at) => cover.hull(at),
            None => cover,
        };
        Ok(Self { cover, known })
    }
}

impl<T: Real> Reach<T> {
    /// **A region with no point known on it**: `cover`, the region as its
    /// reader holds it (a face's cover read with no boundary in hand).
    #[must_use]
    pub fn of_cover(cover: Cover<T>) -> Self {
        Self::Region(Region {
            cover,
            known: Vec::new(),
        })
    }

    /// The region the reach holds as a cover; none for a ball or a
    /// measured length.
    #[must_use]
    pub fn region(&self) -> Option<&Region<T>> {
        match self {
            Self::Region(region) => Some(region),
            Self::Ball(_) | Self::Measured { .. } | Self::Face { .. } => None,
        }
    }

    /// The points known on the reach: a [`Self::Region`]'s; none for a
    /// ball or a measured length, which hold no geometry of their own.
    #[must_use]
    pub fn known(&self) -> &[KnownPoint<T>] {
        self.region().map_or(&[], Region::known)
    }

    /// **How far the region reaches from the line through `at` along `dir`,
    /// and how far from `at` along it**, either way, each from above over
    /// its cover. `None` for a ball or a measured length, which hold no
    /// cover.
    #[must_use]
    pub fn cover_across_and_along(
        &self,
        at: Point3<T>,
        dir: UnitVec3<T>,
    ) -> Option<(Lever<T>, Lever<T>)> {
        let held = self.region()?.held();
        let line = Line { origin: at, dir };
        let (_, across) = held.range_about(&Around::Line(line));
        let (lo, hi) = held.range_along(at, dir.get());
        Some((
            Lever::of_consumed_extent(across),
            Lever::of_consumed_extent(lo.abs().max(hi.abs())),
        ))
    }
}

impl<T: SpanLocate> Reach<T> {
    /// **How far each point known on the region stands from the line
    /// through `at` along `along`**, the farthest first: each a run of the
    /// region from the line, from below, for a reader that has a use for
    /// that point. A point on the line gives none, and neither does one
    /// whose run does not certify.
    #[must_use]
    pub fn known_points_off_line(
        &self,
        at: Point3<T>,
        along: UnitVec3<T>,
    ) -> Vec<(Point3<T>, Lever<T>)> {
        let across = |p: Point3<T>| p - along.get() * (p - at).dot(along.get());
        let mut runs: Vec<(f64, Point3<T>, Lever<T>)> = self
            .known()
            .iter()
            .map(|p| (p.point(), points_lever_from(at, [across(p.point())])))
            .filter_map(|(p, run)| {
                let below = run.length().structure_ends()?.lo();
                (below > 0.0).then_some((below, p, run))
            })
            .collect();
        runs.sort_by(|(a, ..), (b, ..)| b.total_cmp(a));
        runs.into_iter().map(|(_, p, run)| (p, run)).collect()
    }
}

geom_core::decisions! {
    /// What a reach decides of the points it is handed.
    pub enum RegionRead {
        /// Whether a point decided inside a face stands past the band off
        /// the face's cover ([`Reach::with_inside`]): the gap from the
        /// cover to the point.
        InsideOnCover,
    }
}

/// **Why a point decided inside a face is not known on its region**
/// ([`Reach::with_inside`]): two readings of one face disagree, or the
/// point, or its gap to the cover, is not a number.
#[derive(Clone, Copy, Debug)]
pub enum InsideRefused<T: Real> {
    /// A coordinate of the point is not a finite number.
    NotAPoint(Point3<T>),
    /// The point stands off the face's cover: the placement door put it
    /// in the face, and the cover, which holds every point of the face,
    /// does not hold it. `gap` is the gap from the cover to the point:
    /// decided past the band (`Ok`, its margin), or not a number (`Err`).
    OffCover {
        /// The point, with how it was placed.
        point: InsidePoint<T>,
        /// The gap's decision.
        gap: Result<geom_core::MarginDiag, geom_core::Indeterminate>,
    },
}

impl<T: geom_core::Decide> Reach<T> {
    /// **The reach with the points `inside` its face known on it**: each
    /// a point of the face's carrier decided to lie in the face
    /// ([`InsidePoint`]), appended to a [`Self::Region`]'s known points.
    /// A point decided in a face lies in that face's cover, which holds
    /// every point of the face. The gap from the cover to the point is
    /// asked one thing only, under [`RegionRead::InsideOnCover`]: whether it is
    /// evidence that two of our readings of one face disagree. Only a gap
    /// decided past the band is that evidence, and is refused. In every
    /// other case the region is the hull of the cover and the point: the
    /// hull holds both, so every claim made over it is sound whichever way
    /// the gap falls, and nothing is concluded from the gap. A gap that is
    /// not a number is refused too. A point the cover already holds needs
    /// no hull, and no question is asked of it. Any other reach holds no
    /// region and is returned as it is.
    ///
    /// What this does not catch: a point the placement door put in the
    /// face's complement that happens to lie inside the cover. A face
    /// whose sense and loop disagree has no region of its own, and the
    /// at-rest gate is what refuses it.
    ///
    /// # Errors
    ///
    /// [`InsideRefused`], at the first point that is not a number, or
    /// whose gap to the cover is decided past the band or is not a
    /// number.
    ///
    /// The gap is read off the log (ledger row F68,
    /// `docs/predicate-dimension-audit.md`): decided past the band it
    /// refuses, and otherwise the region hulls, so nothing the pair door
    /// then answers rests on it, and a logged reading in the band would
    /// leave an escalation where the claims over the hull answered.
    #[expect(
        clippy::disallowed_methods,
        reason = "reader door, dropped (ledger row F68): a face's inside point is read against its cover only for evidence that two readings disagree; otherwise the region hulls, and the claims over it decide under their own names"
    )]
    pub fn with_inside(
        &self,
        inside: &[InsidePoint<T>],
        band: Band,
    ) -> Result<Self, InsideRefused<T>> {
        let Self::Region(region) = self else {
            return Ok(self.clone());
        };
        for point in inside {
            let at = point.point();
            if !finite(at) {
                return Err(InsideRefused::NotAPoint(at));
            }
            let (gap, _) = region.cover.distance_range(&Site::Point(at));
            // NO-DECISION: an exact test that the cover already holds the point (its distance bound is nothing), read at no tolerance: no hull is needed and no question asked; any other gap is asked below.
            let held = gap.sign_within(Band::least());
            if held.is_ok_and(|d| d.sign != geom_core::Sign::Positive) {
                continue;
            }
            // One test: decided past the band refuses, else hull.
            match geom_core::k_stats::check_unlogged(RegionRead::InsideOnCover, gap, band, "F68") {
                Ok(geom_core::Sign::Positive) => {
                    // NO-DECISION: the decided gap's margin, quoted by the refusal; the decision is the check's above.
                    let read = gap.sign_within(band);
                    return Err(InsideRefused::OffCover {
                        point: *point,
                        gap: read
                            .map(|d| d.margin)
                            .map_err(|open| open.named(RegionRead::InsideOnCover.erased())),
                    });
                }
                Err(diag) if diag.source().margin.is_invalid() => {
                    return Err(InsideRefused::OffCover {
                        point: *point,
                        gap: Err(diag.erased()),
                    });
                }
                // discard: not-a-search — the gap is asked only for evidence that two readings of one face disagree; any other reading hulls, and the hull holds the cover and the point both.
                Ok(_) | Err(_) => {}
            }
        }
        let known = region
            .known
            .iter()
            .copied()
            .chain(inside.iter().map(|p| p.point))
            .collect();
        Region::holding(region.cover.clone(), known)
            .map(Self::Region)
            .map_err(|NotAPoint(at)| InsideRefused::NotAPoint(at))
    }
}

/// **How far the region `cover` holds runs from `pivot` along `dir`**,
/// `dir` unit, from above: the far end of its range there
/// ([`Cover::range_along`]). The lever of a reading that tilts along `dir`
/// about `pivot`.
#[must_use]
pub fn cover_run_from<T: Real>(cover: &Cover<T>, pivot: Point3<T>, dir: Vec3<T>) -> Lever<T> {
    Lever::of_consumed_extent(cover.range_along(pivot, dir).1)
}

/// **How far `points` run from `pivot` along `dir`**, `dir` unit: the
/// farthest of them there, never below zero. Of a region's own points it is
/// the bound from below beside [`cover_run_from`]'s from above.
#[must_use]
pub fn points_run_from<T: Real>(
    points: impl IntoIterator<Item = Point3<T>>,
    pivot: Point3<T>,
    dir: Vec3<T>,
) -> Lever<T> {
    let along = points.into_iter().map(|q| (q - pivot).dot(dir));
    Lever::of_consumed_extent(along.fold(T::zero(), T::max))
}

/// **How much of a wall's run stands over or under a flat face**, the wall
/// leaving a line of the face at `slope`, the sine of its angle off the
/// face's plane: `face` is how far the face runs along the wall's own
/// direction, and the rest of the wall's run there is its rise off the plane.
/// So it is the face's run for a wall that lies near the face, the wall's own
/// where that is less, and the whole wall's for one square to it.
#[must_use]
pub fn wall_run_over_face<T: Real>(
    wall: LeverBounds<T>,
    face: LeverBounds<T>,
    slope: T,
) -> LeverBounds<T> {
    let at = |side| {
        let (wall, face) = (wall.at(side).length(), face.at(side).length());
        Lever::of_consumed_extent(wall.min(face + wall * slope.abs()))
    };
    if wall.is_exact() && face.is_exact() {
        LeverBounds::Exact(at(LeverSide::Below))
    } else {
        LeverBounds::Between {
            below: at(LeverSide::Below),
            above: at(LeverSide::Above),
        }
    }
}

/// **A face's window along `dir`, read from the point it was measured
/// from**: bounds on `(x − at)·dir` for every direction, given that
/// `x − at` runs from `below` against `axis` to `above` along it and is no
/// longer than `across`. The run along `axis` moves the reading by `axis·dir`
/// a metre, and what `x − at` has off `axis` by at most `dir`'s part off
/// it: nothing for `dir = ±axis`.
fn face_window<T: Real>(
    axis: UnitVec3<T>,
    (below, above): (T, T),
    across: Lever<T>,
    dir: Vec3<T>,
) -> (T, T) {
    let along = axis.get().dot(dir);
    let off = across.length() * (dir - axis.get() * along).norm();
    let (back, on) = (T::zero() - below * along, above * along);
    (back.min(on) - off, back.max(on) + off)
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
    ///   ([`Cover::farthest_from`]): exact on a segment and a circle arc.
    #[must_use]
    pub fn lever_from(&self, pivot: Point3<T>) -> Lever<T> {
        Lever::of_consumed_extent(self.reach_from(pivot))
    }

    fn reach_from(&self, pivot: Point3<T>) -> T {
        match self {
            Self::Ball(ball) => ball.reach_from(pivot),
            Self::Measured { lever, .. } => *lever,
            Self::Face { across, .. } => across.length(),
            Self::Region(region) => region.cover.farthest_from(&Site::Point(pivot)),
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
    /// - [`Self::Measured`]: the caller's length either way from `at`,
    ///   moved by `at`'s own reading `(at − pivot)·dir`.
    /// - [`Self::Face`]: its window from `at` (`face_window`), moved
    ///   likewise: its `below` and `above` along its axis, exchanged
    ///   against it, and widened by its farthest distance as `dir` turns
    ///   off the axis.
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
                axis,
                below,
                above,
                across,
            } => {
                let (lo, hi) = face_window(*axis, (*below, *above), *across, dir);
                (at(*from) + lo, at(*from) + hi)
            }
            Self::Region(region) => region.cover.range_along(pivot, dir),
        }
    }

    /// **The plane×cylinder row's lever from the rulings' hinge**: the
    /// farthest a consumed point stands along the axis from the hinge's
    /// station, `shift` along the axis `a` from `pivot` (the foot the gap
    /// is read at). A [`Self::Face`] reads it from the two ends of its
    /// window along `a`; every other reach adds `|shift|` to its lever
    /// from the foot.
    #[must_use]
    fn hinge_lever(&self, pivot: Point3<T>, a: UnitVec3<T>, shift: T) -> Lever<T> {
        Lever::of_consumed_extent(match self {
            Self::Face {
                axis,
                below,
                above,
                across,
                ..
            } => {
                let (lo, hi) = face_window(*axis, (*below, *above), *across, a.get());
                (hi - shift).abs().max((lo - shift).abs())
            }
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
                // bare-rounding: re-pose — a hand charge of rounding, owed a re-posing.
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
            self.hinge_lever(o, a, -(gap_signed * c)).length()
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
    /// `axis` (its origin the apex, its direction unit) of slope
    /// `slope`: the reach's window along the axis from the apex
    /// ([`Self::range_along`]), the half-angle's sine and cosine, and the
    /// farthest a consumed point of the cone stands from the apex along
    /// a generator, the window's larger end over the cosine. One read of
    /// each, for a lane that needs the window and the cosine beside the
    /// lever.
    #[must_use]
    pub(crate) fn generator_lever(
        &self,
        axis: Line<T>,
        slope: geom::ConeSlope<T>,
    ) -> GeneratorReach<T> {
        let window = self.range_along(axis.origin, axis.dir.get());
        let sin_cos = slope.sin_cos();
        let (lo, hi) = window;
        GeneratorReach {
            window,
            sin_cos,
            lever: Lever::of_consumed_extent(lo.abs().max(hi.abs()) / sin_cos.1),
        }
    }

    /// **The common perpendicular of two crossing lines**: its unit
    /// direction `a₁ × a₂`, the lines' sine, its signed length, and its
    /// foot on `l1`, stepped along `l1` from the reach's pivot there
    /// ([`Self::foot_on`]). For lines decided to cross.
    ///
    /// The gap's rounding is a short chain's whatever the sine, since the
    /// normal's is ([`UnitVec3::cross`]). It is read between the
    /// lines' stored origins: any two points of them read it, and a pivot
    /// would add its own rounding. The foot is a place along `l1`, a
    /// quotient by the sine: it moves along it by the rounding over the
    /// sine, and far out its coordinates round by as much of its distance.
    #[must_use]
    pub(crate) fn common_perpendicular(&self, l1: Line<T>, l2: Line<T>) -> CommonPerpendicular<T> {
        let (a1, a2) = (l1.dir.get(), l2.dir.get());
        let cross = l1.dir.cross(l2.dir);
        let (normal, sin) = cross.direction_and_length();
        let gap = (l2.origin - l1.origin).dot(normal);
        let f1 = self.foot_on(l1);
        let w = self.foot_on(l2) - f1;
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
    /// lever are read at it (`geom-core`'s README, "Levers and extents").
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
            Self::Region(region) => ExtentBall::of_cover(&region.cover),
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
    /// away it has moved by up to `ρ·θ`. This lever admits the tilt; the
    /// gap's rows then read the change itself, over the window along the
    /// axis (`parallel_swing`).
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
        self.foot_lever(line1).min(self.foot_lever(line2))
    }

    /// One line's half of [`Self::lever_between`]: the lever from the foot
    /// on the line `axis` ([`Self::foot_on`]), floored for a measured
    /// length at the foot's distance from `at`.
    #[must_use]
    fn foot_lever(&self, axis: Line<T>) -> Lever<T> {
        let pivot = self.foot_on(axis);
        let reach = self.reach_from(pivot);
        let lever = match self {
            Self::Measured { at, .. } | Self::Face { at, .. } => reach.max((*at - pivot).norm()),
            Self::Ball(_) | Self::Region(_) => reach,
        };
        Lever::of_consumed_extent(lever)
    }
}

/// **How far a face runs from what it shares with another**: the
/// supremum, over the face, of the distance from the shared locus (a
/// shared edge's whole carrier). Two faces are compared only where both
/// exist, so a reading of how they part is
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
///
/// A reader takes a run from every edge of a face, so the stations are
/// held in blocks ([`FarPoints`]) and a run reads only those whose block
/// can hold the farthest.
#[derive(Clone, Debug)]
pub struct BoundaryStations<T: Real>(FarPoints<T>);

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
        Self(FarPoints::of(stations))
    }

    /// The stations, in the order they were placed.
    #[cfg(any(test, feature = "test-support"))]
    pub fn points(&self) -> &[Point3<T>] {
        self.0.points()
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
        let above = |ball: &ExtentBall<T>| {
            let centre = locus.0.distance_above(ball.center())?;
            Some(centre + ball.radius())
        };
        Lever::of_consumed_extent(self.0.farthest(|p| locus.0.distance_below(p), above))
    }
}

mod far_points;
use far_points::FarPoints;
mod near_run;
#[cfg(any(test, feature = "test-support"))]
pub use near_run::with_near_run_start;
pub use near_run::{NearRun, RunEdge, RunFrom, RunPart};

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

/// **The whole circle a circle carrier is**, as a region is measured about
/// it ([`Core`]), its axis read off its own points ([`centre_line`]) and
/// not off its stored frame; `None` for any other carrier.
pub(crate) fn circle_core<T: SpanLocate>(carrier: &Curve3<T>) -> Option<Core<T>> {
    let radius = carrier.as_circle()?.radius();
    centre_line(carrier).map(|axis| Core { axis, radius })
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
    halved(span, LOCUS_HALVINGS, geom::mid_param)
}

/// `span` in `2^halvings` pieces, each cut at `middle` of its ends.
fn halved<T: Real>(span: (T, T), halvings: u32, middle: impl Fn(T, T) -> T) -> Vec<(T, T)> {
    let mut spans = vec![span];
    for _ in 0..halvings {
        spans = spans
            .into_iter()
            .flat_map(|(t0, t1)| {
                let mid = middle(t0, t1);
                [(t0, mid), (mid, t1)]
            })
            .collect();
    }
    spans
}

/// How many times a span is halved into pieces ([`span_pieces`]).
// work-bound: unspendable — every halving is made, and how closely the pieces follow the locus turns on how many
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

/// Each station is read as its own one-point cover about the locus, by
/// the locus's own distance, or against the locus's pieces' covers
/// ([`Cover::nearest_about`], [`Ellipse::distance_below`],
/// [`Pieced::nearest_from`]).
#[derive(Clone, Debug)]
enum Locus<T: Real> {
    /// A line or a circle, whole: the station's distance about it,
    /// exact. A face's run along the line or round the circle is no
    /// distance from it.
    About(Around<T>),
    /// An ellipse, whole: the station's distance from it, from below. It
    /// is not read in pieces: a piece of an ellipse many times longer
    /// than wide is long beside the curve's width, and its cover reads
    /// next to nothing at a station between the ellipse's two sides.
    Ellipse {
        ellipse: Ellipse<T>,
        on: PointsOn<T>,
    },
    /// Any other carrier, over the span of its parameter that
    /// holds the whole curve once ([`Locus::of`]), in `2^`
    /// [`LOCUS_HALVINGS`] pieces: the nearest any piece's cover stands
    /// to the station. A cover holds its piece, so that is never past
    /// the distance from the curve. A piece with no cover reads zero.
    Pieces { pieces: Pieced<T>, on: PointsOn<T> },
}

/// Points of a carrier spaced evenly in its parameter over a span: a
/// point's distance from the curve is at most its distance from any. Read
/// on first ask, which a face read whole never makes.
#[derive(Clone, Debug)]
struct PointsOn<T: Real> {
    carrier: Curve3<T>,
    span: (T, T),
    points: std::cell::OnceCell<Vec<Point3<T>>>,
}

impl<T: SpanLocate> PointsOn<T> {
    fn new(carrier: &Curve3<T>, span: (T, T)) -> Self {
        Self {
            carrier: carrier.clone(),
            span,
            points: std::cell::OnceCell::new(),
        }
    }

    fn get(&self) -> &[Point3<T>] {
        self.points.get_or_init(|| {
            let starts = halved(self.span, 3, geom::mid_param).into_iter();
            starts.map(|(t, _)| self.carrier.eval(t)).collect()
        })
    }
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
    /// A line and a circle are read about themselves, exactly, and an
    /// ellipse against itself, from below. A spiric oval is pieced over
    /// one turn of its parameter, a clamped spline over its domain as
    /// held, and a periodic one over its base turn, whose ends are held
    /// points: any one period is the whole loop.
    fn of(carrier: &Curve3<T>) -> Self {
        let pieced = |over: (T, T)| Self::Pieces {
            pieces: span_pieced(carrier, over).1,
            on: PointsOn::new(carrier, over),
        };
        match carrier {
            Curve3::Line(line) => Self::About(Around::Line(*line)),
            Curve3::Circle(_) => circle_core(carrier).map_or_else(
                || pieced(one_turn()),
                |core| Self::About(Around::Circle(core)),
            ),
            Curve3::Ellipse(ellipse) => Self::Ellipse {
                ellipse: *ellipse,
                on: PointsOn::new(carrier, one_turn()),
            },
            Curve3::Spiric { .. } => pieced(one_turn()),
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
                Cover::points(vec![p]).map_or_else(T::zero, |at| at.nearest_about(around))
            }
            Self::Ellipse { ellipse, .. } => ellipse.distance_below(p),
            Self::Pieces { pieces, .. } => pieces
                .nearest_from(&Site::Point(p))
                .into_iter()
                .map(|near| near.unwrap_or_else(T::zero))
                .reduce(T::min)
                .unwrap_or_else(T::zero),
        }
    }

    /// A length no shorter than the distance `p` stands from the locus:
    /// exact about a line or a circle, elsewhere the distance from the
    /// nearest of some points of it. `None` where it reads none.
    fn distance_above(&self, p: Point3<T>) -> Option<T> {
        match self {
            Self::About(around) => Some(Cover::points(vec![p])?.range_about(around).1),
            Self::Ellipse { on, .. } | Self::Pieces { on, .. } => {
                on.get().iter().map(|&q| (p - q).norm()).reduce(T::min)
            }
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod locus_fuzz;

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::locus_fuzz::run_by_covers;
    use super::*;
    use geom::Surface;

    /// **A point inside a face is known on its reach, and agrees with
    /// its cover**: [`Reach::with_inside`] appends a point the cover
    /// holds to the region's known points; one off the cover by a gap
    /// the band decides Zero, or leaves in band, is held too, the cover
    /// hulled with it; one off by a gap decided past the band is two
    /// readings of the face that disagree and is refused, quoting the
    /// point; a reach with no region is returned unchanged; a point that
    /// is not a finite number is refused.
    #[test]
    fn a_point_inside_a_face_is_refused_only_past_the_band_off_its_cover() {
        let band = Band::linear(geom_core::Tol::witness()).unwrap();
        let eps = band.zero();
        let at = |x: f64| Point3::new(x, 0.0, 0.0);
        let point = |x: f64| InsidePoint::placed(at(x), Placed::PlaneTrim, None);
        let reach = Reach::of_cover(Cover::points(vec![at(0.0), at(1.0)]).unwrap());
        // The cover holds the two points it is made of.
        let held = reach.with_inside(&[point(1.0)], band).unwrap();
        let known: Vec<_> = held.known().iter().map(|k| k.point().x).collect();
        assert_eq!(known, vec![1.0]);
        let near = reach.with_inside(&[point(1.0 + 0.3 * eps)], band).unwrap();
        let aabb = near.region().unwrap().held().aabb(0.0);
        assert!(
            aabb.max_x >= 1.0 + 0.3 * eps,
            "hulled with the point: {aabb:?}"
        );
        let off = reach.with_inside(&[point(5.0)], band);
        assert!(
            matches!(off, Err(InsideRefused::OffCover { point, gap: Ok(_) }) if point.point().x == 5.0),
            "{off:?}"
        );
        // A gap in band is no evidence the readings disagree: the region
        // is the hull, which holds both, and nothing is concluded from the
        // gap. Red where a gap in band refuses.
        let edge = 0.5 * (band.zero() + band.escalate());
        let in_band = reach.with_inside(&[point(1.0 + edge)], band).unwrap();
        let aabb = in_band.region().unwrap().held().aabb(0.0);
        assert!(aabb.max_x >= 1.0 + edge, "hulled with the point: {aabb:?}");
        // The gap is read off the log (ledger row F68), in band and past it.
        for x in [1.0 + 0.3 * eps, 1.0 + edge, 5.0] {
            let (_, log) = geom_core::k_stats::detached(|| reach.with_inside(&[point(x)], band));
            let log = log.recorded();
            assert!(
                log.verdicts.is_empty() && log.escalations.is_empty(),
                "{x:e}: the gap leaves {:?} and {:?} on the log",
                log.verdicts,
                log.escalations
            );
        }
        assert!(matches!(
            Reach::fixture(at(0.0), 1.0).with_inside(&[point(5.0)], band),
            Ok(Reach::Measured { .. })
        ));
        let nan = InsidePoint::placed(at(f64::NAN), Placed::CurvedInterior, None);
        assert!(matches!(
            reach.with_inside(&[nan], band),
            Err(InsideRefused::NotAPoint(_))
        ));
    }

    /// Two plates 300 by 1 crossing in a unit square: the meet's ball
    /// ([`ExtentBall::of_cover_boxed`]) reaches the square's corner, not
    /// the nearer plate's far point 150 out, and holds every corner of
    /// the square, at `f64` and at `Interval`.
    #[test]
    fn a_meet_of_two_long_plates_crossing_reads_its_square() {
        fn crossing<T: Real>() -> (Cover<T>, [Point3<T>; 4]) {
            let p = |x: f64, y: f64| Point3::new(T::from_f64(x), T::from_f64(y), T::zero());
            let plate = |corners: [Point3<T>; 4]| {
                Cover::points(corners.to_vec()).expect("a plate").convex()
            };
            let along_x = plate([
                p(-150.0, -0.5),
                p(150.0, -0.5),
                p(150.0, 0.5),
                p(-150.0, 0.5),
            ]);
            let along_y = plate([
                p(-0.5, -150.0),
                p(0.5, -150.0),
                p(0.5, 150.0),
                p(-0.5, 150.0),
            ]);
            let square = [p(-0.5, -0.5), p(0.5, -0.5), p(0.5, 0.5), p(-0.5, 0.5)];
            (along_x.meet(along_y), square)
        }
        let (meet, square) = crossing::<f64>();
        let ball = ExtentBall::of_cover_boxed(&meet);
        let half_diagonal = 0.5_f64.hypot(0.5);
        assert!(
            ball.radius() <= half_diagonal * (1.0 + 1e-12),
            "the ball reaches {} past the square's corner {half_diagonal}",
            ball.radius()
        );
        for corner in square {
            assert!(
                (corner - ball.center()).norm() <= ball.radius() * (1.0 + 1e-12),
                "a corner {corner:?} outside the ball {ball:?}"
            );
        }

        use geom_core::test_support::RawEnds as _;
        let (meet, square) = crossing::<geom_core::Interval>();
        let ball = ExtentBall::of_cover_boxed(&meet);
        assert!(
            ball.radius().hi() <= half_diagonal * (1.0 + 1e-9),
            "at Interval the ball reaches {:?} past the square's corner",
            ball.radius()
        );
        for corner in square {
            let gap = (corner - ball.center()).norm() - ball.radius();
            assert!(
                gap.lo() <= 0.0,
                "at Interval a corner {corner:?} may stand outside the ball by {gap:?}"
            );
        }
    }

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
            dir: geom_core::UnitVec3::along(Vec3::new(1.0, 1.0, 0.0)),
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
    /// `5` toward `-z`. An ellipse's cover's world box is its own
    /// coordinate range ([`cover_is_exact`] at [`CoverRead::Coordinates`]),
    /// so a box handed for it is read at its corners too; with no box the
    /// ellipse reads its samples, which reach its own extremes here. A
    /// spline's cover is not its own on either read, so the same loose box
    /// handed for a degree-1 spline over the line's segment is ignored and
    /// its samples read the line's numbers. *Breaks if* the corner arm
    /// reads one corner alone, an ellipse's box is not read as its own, a
    /// spline's box is read as its own (`cover_is_exact` true at
    /// `CoverRead::Coordinates` for every kind), or a missing box reads
    /// anything but the edge's points.
    #[test]
    fn an_exact_cover_reads_each_signed_coordinate_at_its_corners() {
        let line = Curve3::Line(geom::Line {
            origin: Point3::new(-3.0, 2.0, -5.0),
            dir: geom_core::UnitVec3::along(Vec3::new(1.0, 0.0, 0.0)),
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
        assert_eq!(read, [50.0; 6], "an ellipse's box is read at its corners");
        let read = toward_each_face(&ellipse, (0.0, core::f64::consts::TAU), None);
        for (got, want) in read.into_iter().zip([2.0, 2.0, 1.0, 1.0, 0.0, 0.0]) {
            assert!(
                (got - want).abs() < 1e-9,
                "with no box the ellipse reads its samples: {read:?}"
            );
        }
        let spline = geom::test_support::nurbs_segment(span.0, span.1);
        let read = toward_each_face(&spline, (0.0, 1.0), Some(loose));
        for (got, want) in read.into_iter().zip([7.0, 3.0, 2.0, 0.0, 0.0, 5.0]) {
            assert!(
                (got - want).abs() < 1e-9,
                "a spline's box is not its own, so its samples are read: {read:?}"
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
        let face = Reach::of_face(
            at,
            (UnitVec3::exact_z(), (0.0, 0.0)),
            ExtentBall::point(Point3::origin()).lever(),
        );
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
            (geom::stated_direction(tilted), (0.0, 0.0)),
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
            let lever = reach.foot_lever(axis);
            assert!(
                lever.length() < 1.1,
                "{what}: the foot's lever reaches {}, past the arc",
                lever.length()
            );
        }
    }

    /// The pivot on `axis` and its lever, read at `reach`.
    fn pivot_and_lever(reach: &Reach<f64>, axis: Line<f64>) -> (Point3<f64>, f64) {
        (reach.foot_on(axis), reach.foot_lever(axis).length())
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
            dir: geom_core::UnitVec3::along(Vec3::new(0.1, 0.3, 1.0)),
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

    /// The lever between two bounds at any scalar.
    fn reach_between<T: Real>(below: f64, above: f64) -> LeverBounds<T> {
        let lever = |x: f64| Lever::of_consumed_extent(T::from_f64(x));
        LeverBounds::Between {
            below: lever(below),
            above: lever(above),
        }
    }

    /// **A weighted sum over a box of weights holds every member's**: for
    /// a weight boxed above zero, below it, about it and at it, beside a
    /// second ray's, both bounds of each member's sum lie in the box's, and
    /// so does its far side wherever the box has one. A seed that varies,
    /// so a search for a counterexample. Red where `weighted` drops a term
    /// whose weight may vanish, or refuses it.
    #[test]
    fn a_boxed_weights_sum_holds_every_members() {
        use geom_core::{Interval, test_support::RawEnds as _};
        test_utils::gated_to!["crates/geom-brep/src/extent.rs"];
        let mut r = test_utils::fuzz::start("extent_weighted_spread");
        let holds = |outer: Interval, x: f64| outer.lo() <= x && x <= outer.hi();
        for i in 0..test_utils::fuzz::scaled(400) {
            let reach = |r: &mut test_utils::fuzz::Rng| {
                let below = r.log_uniform(1e-3, 1e3);
                (below, below * r.range(1.0, 3.0))
            };
            let (a, b) = (reach(&mut r), reach(&mut r));
            let (x, y) = (r.range(0.0, 2.0), r.range(0.0, 2.0));
            let (lo, hi) = match i % 4 {
                0 => (x.min(y), x.max(y)),
                1 => (-x.max(y), -x.min(y)),
                2 => (-x, y),
                _ => (0.0, 0.0),
            };
            let norm = r.log_uniform(1e-2, 1e2);
            let boxed = Spread::<Interval>::of_reach(reach_between(a.0, a.1))
                .weighted(Interval::from_bounds(lo, hi));
            let boxed_sum = boxed.plus(Spread::of_reach(reach_between(b.0, b.1)));
            let boxed_far = boxed_sum.far_side(Interval::from_f64(norm));
            for t in [0.0, 0.25, 0.5, r.unit(), 1.0] {
                let w = (lo + (hi - lo) * t).clamp(lo, hi);
                let one = Spread::<f64>::of_reach(reach_between(a.0, a.1)).weighted(w);
                let sum = one.plus(Spread::of_reach(reach_between(b.0, b.1)));
                assert!(
                    one.at(LeverSide::Above) <= one.at(LeverSide::Below),
                    "the least is past the greatest at {w}: {one:?}; {}",
                    test_utils::fuzz::replay()
                );
                for side in [LeverSide::Below, LeverSide::Above] {
                    assert!(
                        holds(boxed.at(side), one.at(side))
                            && holds(boxed_sum.at(side), sum.at(side)),
                        "{side:?} at {w} of [{lo}, {hi}]: {one:?} off {boxed:?}; {}",
                        test_utils::fuzz::replay()
                    );
                }
                if let Some(far) = boxed_far {
                    let own = sum
                        .far_side(norm)
                        .expect("a box with a far side has one at every member");
                    for side in [LeverSide::Below, LeverSide::Above] {
                        assert!(
                            holds(far.at(side).length(), own.at(side).length()),
                            "the far side's {side:?} at {w}: {own:?} off {far:?}; {}",
                            test_utils::fuzz::replay()
                        );
                    }
                }
            }
        }
    }

    /// **A weighted sum's bounds hold the sum at every reach they stand
    /// for**: two rays, each reaching some length drawn between its two
    /// bounds, the first at a drawn weight of either sign, tiny or zero.
    /// The sum over the drawn lengths lies between the least and the
    /// greatest, and where it is positive throughout so does the far side.
    /// Red where either bound is one product alone, whichever it is.
    #[test]
    fn a_weighted_sum_holds_every_reach_between_its_bounds() {
        let mut r = test_utils::fuzz::start("extent_weighted_reaches");
        for i in 0..test_utils::fuzz::scaled(2000) {
            let mut reach = || {
                let below = r.log_uniform(1e-3, 1e3);
                let above = below * r.range(1.0, 3.0);
                (below, above, below + (above - below) * r.unit())
            };
            let (a, b) = (reach(), reach());
            let sign = if i % 2 == 0 { 1.0 } else { -1.0 };
            let w = match i % 5 {
                0 => 0.0,
                1 => sign * r.log_uniform(1e-18, 1e-6),
                _ => sign * r.range(0.0, 2.0),
            };
            let sum = Spread::<f64>::of_reach(reach_between(a.0, a.1))
                .weighted(w)
                .plus(Spread::of_reach(reach_between(b.0, b.1)));
            let own = w / a.2 + 1.0 / b.2;
            // The rounding of the two quotients and their sum.
            let slack = 1e-14 * (w.abs() / a.0 + 1.0 / b.0);
            let (least, most) = (sum.at(LeverSide::Above), sum.at(LeverSide::Below));
            assert!(
                least - slack <= own && own <= most + slack,
                "{own} at {w} over {a:?} and {b:?}: {sum:?}; {}",
                test_utils::fuzz::replay()
            );
            match sum.far_side(1.0) {
                Some(far) => assert!(
                    far.below().length() * (own - slack) <= 1.0 + 1e-14
                        && 1.0 <= far.above().length() * (own + slack) + 1e-14,
                    "the far side {far:?} of {own}; {}",
                    test_utils::fuzz::replay()
                ),
                None => assert!(least <= 0.0, "a positive sum has a far side: {sum:?}"),
            }
        }
    }

    /// **A weight of zero is no special weight**: beside a ray of weight
    /// one, a second ray weighted zero leaves the first's far side, known as
    /// the reaches are, at `f64`, at the point zero and at an enclosure
    /// about zero alike. And where the weight about zero is the whole sum
    /// there is no far side in any of the three. Red where one lane
    /// refuses the weight, or calls its term exact where its reach is not.
    #[test]
    fn a_weight_of_zero_reads_alike_as_a_value_and_as_an_enclosure() {
        use geom_core::{Interval, test_support::RawEnds as _};
        fn far<T: geom_core::Decide>(w: T, one: T) -> (Option<LeverBounds<T>>, bool) {
            let zero = Spread::of_reach(reach_between::<T>(1.0, 2.0)).weighted(w);
            let other = Spread::of_reach(LeverBounds::Exact(Lever::of_consumed_extent(
                T::from_f64(4.0),
            )));
            (other.plus(zero).far_side(one), zero.far_side(one).is_some())
        }
        let (point, alone) = far(0.0_f64, 1.0);
        let point = point.expect("the other ray's far side");
        assert!(
            !point.is_exact(),
            "a reach known between two bounds: {point:?}"
        );
        assert_eq!((point.below().length(), point.above().length()), (4.0, 4.0));
        assert!(!alone, "a sum of zero has no far side");
        for w in [
            Interval::zero(),
            Interval::from_bounds(-1e-16, 1e-16),
            Interval::from_bounds(-1e-3, 2e-3),
        ] {
            let (boxed, alone) = far(w, Interval::one());
            let boxed = boxed.expect("the other ray's far side");
            assert!(!boxed.is_exact(), "known as at the value: {boxed:?}");
            for side in [LeverSide::Below, LeverSide::Above] {
                let l = boxed.at(side).length();
                assert!(l.lo() <= 4.0 && 4.0 <= l.hi(), "{w:?}, {side:?}: {l:?}");
            }
            assert!(!alone, "a sum about zero has no far side: {w:?}");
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

    /// **A face's run from a line edge is across it, not along it.** A
    /// strip 4 along the `x` axis and 0.05 across: its run from the edge
    /// on the axis is 0.05, where its farthest station from that edge's
    /// middle is 2.0006.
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
    /// ends. That the run reads the near bound (`nearest_about`) is
    /// held by argument at `Locus::distance_below`, its one caller
    /// building one-point covers only, and by no row.
    #[test]
    fn a_wide_stations_run_holds_its_near_side() {
        use geom_core::Interval;
        use geom_core::test_support::RawEnds as _;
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
    /// for bit** ([`run_by_covers`]): over a
    /// spiric oval, a rational spline and a skew periodic loop run back, at
    /// `f64` and at `Interval`, with each station a point and each a
    /// box. A run past the reference anywhere levers a pair further than
    /// the covers support.
    #[test]
    fn a_pieced_locus_reads_each_stations_distance_as_its_covers_do() {
        use geom_core::Interval;
        use geom_core::test_support::RawEnds as _;
        // An enclosure's two ends, each `f64`'s bits, and whether it
        // certifies.
        let ends = |x: Interval| (x.lo().to_bits(), x.hi().to_bits(), x.is_certified());
        let (carriers, points) = pieced();
        for (index, (carrier, span)) in carriers.iter().enumerate() {
            for (n, at) in points.iter().enumerate() {
                let one = BoundaryStations(FarPoints::of(vec![*at]));
                let (run, reference) = (
                    one.run_from_edge(carrier, *span).length(),
                    run_by_covers(&one, carrier),
                );
                assert_eq!(
                    run.to_bits(),
                    reference.to_bits(),
                    "f64, carrier {index}, station {n}: {run} against {reference}"
                );
                assert!(run.is_finite(), "carrier {index}, station {n}: {run}");
            }
            // At `Interval`, one boxed station a carrier (the reference
            // costs milliseconds a station there).
            let lifted = carrier.fixture_at(geom_core::lift::Stated(Interval::from_f64));
            let span = (Interval::from_f64(span.0), Interval::from_f64(span.1));
            let pad = 1e-3;
            let at = points[index % points.len()];
            let boxed = |x: f64| Interval::from_bounds(x - pad, x + pad);
            let one = BoundaryStations(FarPoints::of(vec![Point3::new(
                boxed(at.x),
                boxed(at.y),
                boxed(at.z),
            )]));
            let (run, reference) = (
                one.run_from_edge(&lifted, span).length(),
                run_by_covers(&one, &lifted),
            );
            assert_eq!(
                ends(run),
                ends(reference),
                "Interval, pad {pad}, carrier {index}: {run:?} against {reference:?}"
            );
        }
    }

    /// **A run from a pieced locus on closed-form faces**, at `f64` and
    /// at `Interval`: never past the true run, and within the stated
    /// slack below it.
    ///
    /// - A half-ellipse of semi-axes 3 and 1 on its major axis, read
    ///   from its arc: its chord's middle is the centre, 1 from the
    ///   ellipse. The mean-circle bound reads zero there (the centre is
    ///   within half the axes' difference of the mean circle).
    /// - The same shape at semi-axes 2 and 1.9: the run is at least
    ///   1.9 less 0.05.
    /// - A face whose far edge is a segment 5 above an ellipse's plane:
    ///   every point of it is at least 5 from the ellipse.
    #[test]
    fn a_run_from_an_ellipse_stays_under_the_faces_true_run() {
        use core::f64::consts::PI;
        use geom_core::Interval;
        use geom_core::test_support::RawEnds as _;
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
                        c.fixture_at(geom_core::lift::Stated(Interval::from_f64)),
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
        use geom_core::Interval;
        use geom_core::test_support::RawEnds as _;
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
            let run = BoundaryStations(FarPoints::of(vec![at]))
                .run_from_edge(&carrier, span)
                .length();
            let lifted = carrier.fixture_at(geom_core::lift::Stated(Interval::from_f64));
            let boxed = BoundaryStations(FarPoints::of(vec![Point3::new(
                Interval::from_f64(at.x),
                Interval::from_f64(at.y),
                Interval::from_f64(at.z),
            )]))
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

    /// **A station off an ellipse's tip reads its distance**: twice out
    /// along the major axis of the ellipse of semi-axes 3 and 1, the
    /// point is 3 from the ellipse. Its gauge reads 1 there.
    #[test]
    fn a_station_off_a_tip_reads_its_distance_and_not_its_gauge() {
        let long = ellipse_at(
            p(0.0, 0.0, 0.0),
            v(0.0, 0.0, 1.0),
            (3.0, 1.0),
            v(1.0, 0.0, 0.0),
        );
        let one = BoundaryStations(FarPoints::of(vec![p(6.0, 0.0, 0.0)]));
        let run = one
            .run_from_edge(&long, (0.0, core::f64::consts::TAU))
            .length();
        assert!(
            (3.0 - 1e-12..=3.0 + 1e-12).contains(&run),
            "twice out along the major axis reads {run}, not 3"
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
        use geom_core::Interval;
        use geom_core::test_support::RawEnds as _;
        let float = stations(edges)
            .run_from_edge(&edges[from].0, edges[from].1)
            .length();
        let lifted: Vec<(Curve3<Interval>, (Interval, Interval))> = edges
            .iter()
            .map(|(c, (t0, t1))| {
                (
                    c.fixture_at(geom_core::lift::Stated(Interval::from_f64)),
                    (Interval::from_f64(*t0), Interval::from_f64(*t1)),
                )
            })
            .collect();
        let boxed = BoundaryStations::of_boundary(lifted.iter().map(|(c, s)| (c, *s)), [])
            .run_from_edge(&lifted[from].0, lifted[from].1)
            .length();
        (float, (boxed.lo(), boxed.hi()))
    }

    /// **A strip of a long ellipse runs from its arc as far as the strip
    /// reaches**: the ellipse of
    /// semi-axes `1/cos 1.4` and 1 (a steep cut of a unit cylinder), the
    /// face between its arcs over `θ ∈ [0.24, 1]` and `[−1, −0.24]` and
    /// the chords across at `θ = ±0.24` and `±1`, read from the first
    /// arc. Every point of the face is between the semi-axes from the
    /// centre, where the mean circle reads zero. The face's farthest
    /// point from the ellipse is about `0.836` off it (the wide chord's
    /// middle), and the run reads it; the gauge there reads `1 − cos 1`,
    /// `0.4597`. At `f64` and at `Interval`, against the face sampled on
    /// a grid.
    ///
    /// Red if a station reads past the face (a lever past the run), or
    /// the run falls back to the gauge or the mean circle's zero. This is
    /// the one row that holds the gauge's tight LOWER side (the gauge ×0.9999999 is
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
        assert!(
            float > 0.999 * run && lo > 0.999 * run,
            "the strip's run reads its sampled run {run}: {float}, [{lo}, {hi}]"
        );
        let gauge = 1.0 - far.cos();
        let middle = p(a * far.cos(), 0.0, 0.0);
        let Curve3::Ellipse(ellipse) = &e else {
            panic!("the strip's edge is an ellipse")
        };
        let read = ellipse.gauge_at(0.0).distance_below(middle);
        assert!(
            (read - gauge).abs() < 1e-9,
            "the gauge at the wide chord's middle reads {read}, not {gauge}"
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
    use geom_core::Interval;
    use geom_core::test_support::RawEnds as _;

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
        let lift = |s: &Surface<f64>| s.fixture_at(geom_core::lift::Embed);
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
        let lift = |s: &Surface<f64>| s.fixture_at(geom_core::lift::Embed);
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

    /// **`anchor_step`, the slide's step, enters a place, which the read
    /// door reads at its number** (the step alone, not the slide). `(x + s) − x − 0.25` over `x ∈ [0, 1]`, `s` the step
    /// at `0.5`: the value reads `x` twice and straddles; the door reads
    /// `s` as `0.5` and decides `0.25` positive. Red where `anchor_step`
    /// enters its number as an opaque unknown (`from_computed`), which
    /// the door declines, as on the anchor's junction before the place
    /// node kind.
    #[test]
    fn anchor_step_enters_a_place_the_door_reads() {
        use geom_core::{Band, Decide, ParamSymbol, Real, Sign, Sym, Tol};
        type S = Sym<Interval>;
        let budget = geom_core::SymBudget {
            max_terms: 4096,
            max_degree: 128,
        };
        let band = Band::linear(Tol::witness()).expect("a linear band");
        let (out, _) = geom_core::sym::with_session(budget, || {
            let x = S::param_over(
                ParamSymbol::new(1),
                Interval::from_bounds(0.0, 1.0),
                0.0,
                1.0,
            );
            let m = (x + anchor_step::<S>(0.5)) - x - S::from_f64(0.25);
            (
                m.value().sign_within(band).is_err(),
                m.sign_within(band).map(|d| d.sign),
            )
        });
        assert!(out.0, "the value alone leaves it undecided");
        assert_eq!(out.1, Ok(Sign::Positive), "the door reads the place");
    }

    /// **At `Sym<Interval>` nothing re-values a reading through the slid
    /// point**: a cylinder whose axis point and anchor are parameters,
    /// the anchor 2e-9 wide. Slid with no door, every coordinate of the
    /// slid point re-values at other values of the parameters
    /// (`geom_core::sym::revalue::revalue`); slid through the door, none
    /// does, because each reaches a place, which re-values to nothing
    /// ([`Real::from_place`]). Red against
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
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod geometry_door_rows {
    use super::*;

    const X: Vec3<f64> = Vec3::new(1.0, 0.0, 0.0);
    const Y: Vec3<f64> = Vec3::new(0.0, 1.0, 0.0);
    const Z: Vec3<f64> = Vec3::new(0.0, 0.0, 1.0);

    fn segment(a: Point3<f64>, b: Point3<f64>) -> Reach<f64> {
        Reach::of_cover(Cover::segment(a, b).expect("a segment's cover"))
    }

    /// **A gap read over a box is past no member's**: three drawn boxes of a
    /// point about an arc of the unit circle, each wide enough that its foot is
    /// named past the arc's start by a turn, while members' feet lie inside the
    /// arc. Red where the foot is read on the one copy that the box is named on:
    /// every member is then taken for past the arc and read to its ends.
    #[test]
    fn a_span_gap_over_a_box_is_past_no_members() {
        use geom_core::Interval;
        use geom_core::test_support::RawEnds as _;
        fn gap<T: geom_core::Decide>(x: T, y: T, (b0, b1): (f64, f64)) -> T {
            let k = T::from_f64;
            let post = Curve3::line(Point3::new(x, y, k(0.0)), geom_core::UnitVec3::exact_z());
            let circle = Curve3::circle(
                Point3::origin(),
                Vec3::unit_z(),
                geom_core::Size::fixture(k(1.0)),
                Vec3::unit_x(),
            );
            let beside = k(1e-3);
            span_gap_from_below(&post, (k(0.0), beside), &circle, (k(b0), k(b1)), beside).gap
        }
        let half = 0.4;
        for ((x, y), arc) in [
            (
                (0.475_479_914_975_817_4, -0.231_947_885_668_608_2),
                (4.757_771_764_616_491, 5.843_558_148_352_663),
            ),
            (
                (0.506_276_787_404_894_9, -0.205_799_996_577_204_5),
                (-2.590_165_925_235_835_3, -0.312_209_484_694_178_3),
            ),
            (
                (0.471_626_985_259_668_8, -0.396_243_881_980_300_9),
                (4.374_863_255_976_029, 6.225_939_889_683_438),
            ),
        ] {
            let over = |c: f64| Interval::from_bounds(c - half, c + half);
            let least = gap(over(x), over(y), arc).lo();
            for i in 0..=20 {
                for j in 0..=20 {
                    let at = |c: f64, k: i32| c + half * (f64::from(k) / 10.0 - 1.0);
                    let member = gap(at(x, i), at(y, j), arc);
                    assert!(least <= member + 1e-12, "{arc:?}: {least} over {member}");
                }
            }
        }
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

    /// **A face's window holds the face along any direction**: a face
    /// measured from `(2, 0, 1)` against `z`, `1` back and `3` on, about a
    /// point it reaches `√10` from. Along `z` its window is `(−1, 3)`,
    /// against it `(−3, 1)`, and along `x`, which its two sides say
    /// nothing of, `±√10`; along any direction no point of the box it was
    /// measured on (`x ∈ [1, 3]`, `y = 0`) falls outside. Its lever from a
    /// ruling's hinge is the same whichever way the wall's axis is named.
    /// Red against `below` and `above` read along `dir` as given.
    #[test]
    fn a_faces_window_holds_it_along_any_direction() {
        let at = Point3::new(2.0, 0.0, 1.0);
        let across = ExtentBall::new(at, 10.0_f64.sqrt()).lever();
        let face = Reach::of_face(at, (UnitVec3::exact_z(), (1.0, 3.0)), across);
        assert_eq!(face.range_along(at, Z), (-1.0, 3.0));
        assert_eq!(face.range_along(at, -Z), (-3.0, 1.0));
        let far = 10.0_f64.sqrt();
        assert_eq!(face.range_along(at, Vec3::new(1.0, 0.0, 0.0)), (-far, far));
        for k in 0..16 {
            let (sin, cos) = (f64::from(k) * core::f64::consts::PI / 8.0).sin_cos();
            let dir = Vec3::new(sin, 0.0, cos);
            let (lo, hi) = face.range_along(Point3::origin(), dir);
            for corner in [(1.0, 0.0), (1.0, 4.0), (3.0, 0.0), (3.0, 4.0)] {
                let at = (Point3::new(corner.0, 0.0, corner.1) - Point3::origin()).dot(dir);
                assert!(
                    lo <= at + 1e-12 && at <= hi + 1e-12,
                    "along {dir:?}: {corner:?} at {at}, outside [{lo}, {hi}]"
                );
            }
        }
        let hinge = |a: Vec3<f64>, shift: f64| {
            face.hinge_lever(at, geom::stated_direction(a), shift)
                .length()
        };
        assert_eq!((hinge(Z, -0.5), hinge(-Z, 0.5)), (3.5, 3.5));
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
            (geom::stated_direction(a), (1.5, 2.5)),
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
        let slope = geom::ConeSlope::fixture_half_angle(0.4);
        let read = reach.generator_lever(axis, slope);
        let want = 9.0 / 0.4_f64.cos();
        let lever = read.lever.length();
        assert!((lever - want).abs() < 1e-12, "{lever} against {want}");
        let (lo, hi) = read.window;
        assert!(
            (lo - 7.0).abs() < 1e-12 && (hi - 9.0).abs() < 1e-12,
            "{lo}, {hi}"
        );
        assert_eq!(read.sin_cos, slope.sin_cos());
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

    /// **An elliptic wall's anchor slides along its axis to beside the
    /// place asked for**, and the wall is the same set.
    ///
    /// Mutant: the kind left out, whose origin stays 200 m away.
    #[test]
    fn an_elliptic_walls_anchor_slides_along_its_axis() {
        use geom::Surface;
        let axis = Vec3::new(0.3, -0.2, 1.0);
        let stored = Surface::EllipticCylinder {
            frame: geom::Frame::new(
                Point3::new(0.5, -0.25, -200.0),
                axis,
                Vec3::new(1.0, 0.0, -0.3),
            ),
            section: geom::SectionAxes::fixture(4.0, 0.4, geom_core::Tol::witness()),
        };
        let at = stored.eval(0.7, 350.0);
        let anchored = surface_anchored_at(&stored, at, None);
        let Surface::EllipticCylinder { frame, .. } = anchored else {
            panic!("an elliptic cylinder stays one");
        };
        assert!((at - frame.origin()).dot(axis).abs() < 1e-10, "{frame:?}");
        for u in [0.0, 0.7, 2.0] {
            let gap = anchored.eval(u, 0.0) - stored.eval(u, 350.0);
            assert!(gap.norm() < 1e-10, "{gap:?}");
        }
    }
}
