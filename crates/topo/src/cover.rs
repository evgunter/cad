//! **The region a face or an edge can occupy** (DESIGN `[one-way.places]`,
//! "The region a carrier, an edge or a face can occupy", and
//! `[one-way.readings]`): topo's one reading of each, [`face_cover`] and
//! [`edge_cover`]. A face's cover starts from its unproven region
//! ([`face_cover_unproven`]: its carrier's, `geom`'s `Surface::cover`,
//! or where the carrier is unbounded the region its boundary bounds on
//! it, `Surface::face_region`) and meets every trim constraint its one
//! arm per kind proves; a straight edge's is the segment between its ends,
//! and a curved one's its carrier's over its span (`geom`'s
//! `Curve3::cover_over`) hulled with them. Those readings
//! in `geom` hold the kind matches that state a region; this file's arms
//! match a kind only to prove a constraint, and [`carrier_crests`] to
//! name where a carrier's extremes along a direction can stand. Every bound a door reads (a box in any frame, a
//! support, a distance range, a ball) is a method on the cover, but one:
//! [`face_support_along`], a face's support read off its boundary and its
//! carrier's crests on it, which [`face_reach_along`] meets with the
//! cover's and [`face_cover_toward`] meets into it.
//!
//! Its home follows `[topo.homes]` (`crates/topo/README.md`): a reading
//! over a `Body`.

use geom::Surface;
use geom::cover::{Apex, Cover, CoverSpan, Extent, ParamWindow, Site, Uncovered};
use geom_brep::chart_singularity::Singularity;
use geom_core::spline::SpanLocate;
use geom_core::{Band, Decide, Interval, Point3, Real, UnitVec3, Vec3};

use crate::body::Body;
use crate::entity::{Edge, EdgeKey, EntityId, FaceKey, HalfEdgeKey, VertexKey};
mod cut_net;
mod row_allowance;
mod stretches;
pub(crate) use row_allowance::RowAllowance;

use crate::live::{BoundaryMember, EdgeView, FaceView, linked, proven};
use stretches::{LoopRead, StepRead, area_sense};

geom_core::decisions! {
    /// What a face's cover is built on.
    pub enum CoverRead {
        /// The plane's nearest point to a site is on the face.
        ///
        /// The point where a plane face's distance from a site is
        /// least (a line's pierce, a point's foot) against the
        /// face's plane, the point placement's on-plane read before
        /// it places the point ([`face_nearest`]).
        NearestFoot,
        /// A cover holds a point of its face.
        ///
        /// Whether a cover holds a point of its face, asked of a
        /// cover that does not hold the face's stored points by its
        /// construction (a surface's whole cover): the nearest the
        /// cover stands from the point, definitely past the band
        /// where it does not, or, where that is undecided, the
        /// point's residual against the surface the cover is a part of.
        HoldsPoint,
    }
}

/// **Why a face has no cover** ([`face_cover`]): its carrier's own
/// refusal (a plane, a cylinder and a cone are unbounded whole; a net
/// can carry poison) or the face's having no surface yet, and each
/// boundary entity whose refusal left the boundary unread where the arm
/// reads it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FaceUncovered {
    carrier: CarrierUnread,
    boundary: Vec<BoundaryUnknown>,
}

/// Why a face's carrier read no cover.
#[derive(Clone, Debug, PartialEq, Eq)]
enum CarrierUnread {
    /// The face's surface slot is pending ([`crate::SurfaceMiss::Pending`]).
    Pending,
    /// The carrier's own refusal.
    Uncovered(Uncovered),
}

/// **A boundary entity a face reading could not cover**.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BoundaryUnknown {
    /// A boundary edge with no cover, and why.
    Edge(EdgeKey, EdgeUncovered),
    /// An isolated-vertex loop whose point is not a finite number.
    Vertex(VertexKey),
}

impl FaceUncovered {
    /// The carrier's own refusal; `None` for a face whose surface is
    /// still pending ([`Self::is_pending`]), which has no carrier.
    #[must_use]
    pub fn carrier(&self) -> Option<&Uncovered> {
        match &self.carrier {
            CarrierUnread::Uncovered(why) => Some(why),
            CarrierUnread::Pending => None,
        }
    }

    /// Whether the face has no surface yet.
    #[must_use]
    pub fn is_pending(&self) -> bool {
        self.carrier == CarrierUnread::Pending
    }

    /// Each boundary entity that left the boundary unread, in boundary
    /// order; empty where the arm reads no boundary or it read whole.
    #[must_use]
    pub fn boundary(&self) -> &[BoundaryUnknown] {
        &self.boundary
    }

    /// **This refusal's standing, by its cause**
    /// ([`geom_core::ladder::Refusal`]), as [`EdgeUncovered::refusal`] is
    /// an edge's.
    /// - A face with no surface yet is a body mid-construction (row 1(a)):
    ///   an abort.
    /// - A carrier refused for anything but its locus's being unbounded
    ///   (a net or a datum that is not finite) is a stored-data fault
    ///   (row 4): an abort.
    /// - An unbounded carrier (a plane, a cylinder, a cone) refuses only
    ///   for its boundary: an abort where any entity of it aborts, since a
    ///   ladder must never read past what may be a fault, and else a
    ///   limit. With no entity left unread the face has no outline, and
    ///   stands as [`crate::live::LONE_LOOP_REFUSAL`] says.
    ///
    /// # Errors
    ///
    /// [`geom_core::ladder::Aborts`], as above.
    pub(crate) fn refusal(&self) -> geom_brep::recourse::Standing {
        use geom_core::ladder::{Aborts, Refusal};
        match &self.carrier {
            CarrierUnread::Uncovered(why) if why.unbounded_only() => {}
            CarrierUnread::Uncovered(_) | CarrierUnread::Pending => return Err(Aborts),
        }
        if self.boundary.is_empty() {
            return Ok(crate::live::LONE_LOOP_REFUSAL);
        }
        for unknown in &self.boundary {
            unknown.refusal()?;
        }
        Ok(Refusal::Limit)
    }

    /// The refusal of a face whose carrier refused and whose arm read no
    /// boundary.
    pub fn of_carrier(carrier: Uncovered) -> Self {
        Self {
            carrier: CarrierUnread::Uncovered(carrier),
            boundary: Vec::new(),
        }
    }

    /// The refusal of a face whose surface is still pending.
    pub fn pending() -> Self {
        Self {
            carrier: CarrierUnread::Pending,
            boundary: Vec::new(),
        }
    }

    /// The refusal of a face whose carrier refused and whose boundary
    /// left `boundary` unread, for the samples of each cause.
    #[cfg(any(test, feature = "test-support"))]
    pub(crate) fn with_boundary(carrier: Uncovered, boundary: Vec<BoundaryUnknown>) -> Self {
        Self {
            carrier: CarrierUnread::Uncovered(carrier),
            boundary,
        }
    }
}

impl BoundaryUnknown {
    /// **This entity's standing, by its cause**: an edge's own
    /// ([`EdgeUncovered::refusal`]), and a lone vertex whose point is not
    /// a finite number a stored-data fault (row 4).
    ///
    /// # Errors
    ///
    /// [`geom_core::ladder::Aborts`] for a stored-data fault and an edge
    /// that aborts.
    fn refusal(&self) -> geom_brep::recourse::Standing {
        match self {
            Self::Edge(_, why) => why.refusal(),
            Self::Vertex(_) => Err(geom_core::ladder::Aborts),
        }
    }
}

impl core::fmt::Display for FaceUncovered {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match &self.carrier {
            CarrierUnread::Uncovered(why) => write!(f, "the face's carrier has {why}")?,
            CarrierUnread::Pending => write!(f, "{}", geom_brep::PENDING_SURFACE)?,
        }
        for unknown in &self.boundary {
            match unknown {
                BoundaryUnknown::Edge(ek, why) => write!(f, " and its edge {ek}: {why}")?,
                BoundaryUnknown::Vertex(v) => {
                    write!(f, " and its lone vertex {v} is not a finite point")?;
                }
            }
        }
        Ok(())
    }
}

impl std::error::Error for FaceUncovered {}

/// A face's cover, or why it has none.
pub type FaceCovered<T> = Result<Cover<T>, FaceUncovered>;

/// **A face's cover as it was built**: the region, and the face's surface
/// where the region holds all of that surface about each point the face
/// stores, so that a stored point on the surface is in the region.
///
/// - A wall and a frustum are cut off at the feet of the boundary they are
///   built from, which holds every point the face stores.
/// - A whole sphere or torus is not cut off.
///
/// `None` for every other build. A window of a sphere or a torus is read off
/// the face's pcurves, and a point on the surface may stand past it. A hull of
/// a boundary holds its points, and the surface between them only where it is
/// ruled.
pub(crate) struct Built<'s, T: Real> {
    pub(crate) cover: Cover<T>,
    pub(crate) on: Option<&'s Surface<T>>,
}

/// A boundary's cover, or every boundary entity that has none.
pub(crate) type BoundaryCovered<T> = Result<Cover<T>, Vec<BoundaryUnknown>>;

/// The cover met with a constraint the reading proved, where it proved
/// one; an unproven one adds nothing.
fn and_proven<T: Real>(cover: FaceCovered<T>, constraint: Option<Cover<T>>) -> FaceCovered<T> {
    match (cover, constraint) {
        (Ok(c), Some(t)) => Ok(c.meet(t)),
        (Err(_), Some(t)) => Ok(t),
        (cover, None) => cover,
    }
}

/// **A constraint's read**: `Some` where it decides, `None` where it
/// does not. Its decisions are spliced onto the open log where the
/// constraint stands, and spliced superseded where it is absent, since
/// nothing the cover answers rests on them.
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, a-ladder-that-answers-past-a-kept-rung-leaves-the-kept-rungs-verdicts-on-the-node: a cover's constraint: spliced where it reads, superseded where it narrows nothing"
)]
fn constraint<X, E>(read: impl FnOnce() -> Result<X, E>) -> Option<X> {
    geom_core::k_stats::sealed(read)
        .splice_where(Result::is_ok)
        .ok()
}

/// **The nearest a face stands from `site`**: a lower bound on the
/// distance of any of its points, topo's reading of it.
///
/// Where its boundary bounds the face, it is the boundary's nearest
/// ([`boundary_nearest`]), and else its cover's ([`Cover::nearest_from`]),
/// which holds on every face. Each is a lower bound on the face's least, the
/// first off its boundary and the second off a larger region. The two are not
/// both read, since their greater leaves the second in the expression of the
/// first: over a box, the distance of a bore's rim from its axis would not be
/// seen to be the bore's radius. On edges that are lines and conics the first
/// was the greater wherever it was counted. On a spline edge it is a bound off
/// the edge's control net and may be the lesser, and the reading is then less
/// sharp, and still a bound.
///
/// # Panics
///
/// As [`face_cover`]: `cover` is `face`'s.
pub fn face_nearest<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    face: FaceKey,
    cover: &Cover<T>,
    site: &geom::cover::Site<T>,
    band: Band,
) -> T {
    boundary_nearest(body, face, site, band).unwrap_or_else(|| cover.nearest_from(site))
}

/// **The nearest a plane face's boundary stands from `site`, where that
/// bounds the face** ([`face_nearest`]): what topo reads of the nearest past
/// the cover's own. `None` for any other face, and where the least point is
/// not placed definitely `Out`.
///
/// The distance from a point or a line, restricted to a plane, is strictly
/// convex with its least at one point (the point's foot, the line's pierce).
/// So where the face places that point definitely `Out`, the face's least is
/// its boundary's ([`boundary_cover`]), which a convex hull does not bound.
///
/// # Panics
///
/// As [`face_cover`].
pub(crate) fn boundary_nearest<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    face: FaceKey,
    site: &geom::cover::Site<T>,
    band: Band,
) -> Option<T> {
    let boundary = || boundary_cover(body, body.proven_face(face)).ok();
    boundary_nearest_by(body, face, site, band, boundary)
}

/// [`boundary_nearest`] with the face's [`boundary_cover`] from `boundary`,
/// for a caller that asks of many sites and keeps it.
///
/// # Panics
///
/// As [`face_cover`].
pub(crate) fn boundary_nearest_by<T: geom_brep::ScalarLanes, C: std::borrow::Borrow<Cover<T>>>(
    body: &Body<T>,
    face: FaceKey,
    site: &geom::cover::Site<T>,
    band: Band,
    boundary: impl FnOnce() -> Option<C>,
) -> Option<T> {
    let f = body.proven_face(face);
    let Ok(&Surface::Plane { frame, .. }) = f.surface() else {
        return None;
    };
    let (origin, normal) = (frame.origin(), frame.axis_unit());
    let least = match *site {
        geom::cover::Site::Point(q) => geom::Line {
            origin,
            dir: normal,
        }
        .square_foot(q),
        geom::cover::Site::Line(geom::Line { origin: o, dir }) => {
            o + dir.get() * ((origin - o).dot(normal.get()) / dir.get().dot(normal.get()))
        }
    };
    let finite = [least.x, least.y, least.z]
        .into_iter()
        .all(geom_core::is_finite_length);
    let out = finite
        && constraint(|| {
            let read =
                crate::contain::face_placement(body, face, least, band, CoverRead::NearestFoot);
            (on_face(&read) == Some(false)).then_some(()).ok_or(())
        })
        .is_some();
    let boundary = out.then(boundary).flatten()?;
    Some(boundary.borrow().nearest_from(site))
}

/// **The ball where two faces' covers meet, within `tolerance`**: the
/// ball of their meet ([`geom::cover::Cover::ball`], which reads the
/// meet's box) widened by a geometric tolerance, the band a section
/// point of the two is read within: such a point lies within the band
/// of both faces, not on their covers' meet. A refusal is the meet's
/// identity, so one side with no cover leaves the other's ball; with
/// neither, the ball is poison, which every lever reading it escalates.
/// Where two regions meet as a ball: a face pair's section reach, and an
/// operation's region over its operands' covers. [`covers_meet`] holds
/// the same meet as a cover; the two share their refusal rule
/// ([`meet_refusals`]).
pub(crate) fn meet_within<T: Real>(
    a: &FaceCovered<T>,
    b: &FaceCovered<T>,
    tolerance: geom_core::BandWidth,
) -> geom_brep::ExtentBall<T> {
    let extent = |c: &FaceCovered<T>| c.as_ref().ok().map(Cover::extent);
    extents_meet_within(extent(a), extent(b), tolerance)
}

/// [`meet_within`] of two regions held by their extents
/// ([`Cover::extent`]), `None` for a region with no cover: a meet's
/// extent is its operands'.
pub(crate) fn extents_meet_within<T: Real>(
    a: Option<Extent<T>>,
    b: Option<Extent<T>>,
    tolerance: geom_core::BandWidth,
) -> geom_brep::ExtentBall<T> {
    meet_refusals(a, b, Extent::meet).map_or_else(
        || geom_brep::ExtentBall::of_covered(None),
        |x| geom_brep::ExtentBall::of_extent_within(x, tolerance.at::<T>()),
    )
}

/// **Where two faces' covers meet, held as a cover**: their meet, a
/// refusal its identity, so one side with no cover leaves the other's;
/// `None` where neither has one. Not widened: a reader that pads it
/// widens it itself ([`Cover::within`], `boolean::glue`'s
/// `pair_domains`). [`meet_within`] reads the same meet off the covers'
/// extents, as a ball widened by its tolerance.
pub(crate) fn covers_meet<T: Real>(a: &FaceCovered<T>, b: &FaceCovered<T>) -> Option<Cover<T>> {
    let held = |c: &FaceCovered<T>| c.as_ref().ok().cloned();
    meet_refusals(held(a), held(b), Cover::meet)
}

/// **Two regions' meet, a refusal (`None`) its identity**: `meet` of
/// both, the one held where the other is refused, `None` where both are.
/// The one rule [`meet_within`], [`extents_meet_within`] and
/// [`covers_meet`] read a refused side by.
fn meet_refusals<X>(a: Option<X>, b: Option<X>, meet: impl FnOnce(X, X) -> X) -> Option<X> {
    match (a, b) {
        (Some(a), Some(b)) => Some(meet(a, b)),
        (one, None) | (None, one) => one,
    }
}

/// The region any of `covers` occupies: their hull, a refusal
/// absorbing it. `None` for no cover.
pub(crate) fn hull_of_covers<T: Real>(
    covers: impl IntoIterator<Item = FaceCovered<T>>,
) -> Option<FaceCovered<T>> {
    covers.into_iter().reduce(|h, c| match (h, c) {
        (Ok(h), Ok(c)) => Ok(h.hull(c)),
        (Err(e), _) | (_, Err(e)) => Err(e),
    })
}

/// [`hull_of_covers`]' extent, of the covers' own extents: `None` where a face
/// has no cover, and for no face. A hull's extent is its parts' hull, to the
/// bit ([`Extent`]).
pub(crate) fn hull_extent<T: Real>(extents: &[Option<Extent<T>>]) -> Option<Extent<T>> {
    let mut extents = extents.iter().copied();
    let first = extents.next()??;
    extents.try_fold(first, |hull, own| Some(hull.hull(own?)))
}

/// **Topo's reading of the region a face can occupy** (DESIGN
/// `[one-way.places]`, "The region a carrier, an edge or a face can
/// occupy", and `[one-way.readings]`): its carrier's cover
/// ([`Surface::cover`]) met with every trim constraint the reading
/// proves, one arm per kind, each constraint a stage of that one rule.
///
/// - **Plane**: the convex hull of its boundary (each edge's cover,
///   [`edge_cover`], and each isolated vertex). A ruled face (a plane, a
///   cylinder, a cone) whose outer loop is a lone vertex has no bounding
///   loop, and keeps its carrier's refusal.
/// - **Cylinder**: the boundary's convex hull, met with the carrier's
///   wall over the heights the hull spans ([`Cover::wall`]), which holds
///   the face's level about its axis. The carrier is ruled along its
///   axis, so the ruling through any point of the face leaves it at the
///   boundary both ways; that needs only that the axis be a direction.
/// - **Cone**: the convex hull of the boundary and, where the face may
///   hold the apex, the apex: the rulings run through it. A face holds
///   the apex only where a loop winds round the axis
///   ([`cone_hull_may_miss_apex`]). Met with the carrier's surface between
///   the feet of its boundary on it ([`Cover::cone`]: read along the cone's
///   own rulings, so that a boundary within the tolerance of the cone
///   misplaces it by no more at any slope), which is measured about
///   the axis and off the cone's two lines ([`Cover::about`]).
/// - **Sphere, torus, spindle**: the whole carrier, met with the region of
///   the face's one chart window ([`window_cover`],
///   [`bounded_chart_window`]): the chart rectangle or latitude zone its
///   boundary's certified pcurves span, each end moved out by the angle
///   `band`'s zero width subtends on that channel's circle
///   ([`chord_slack`]).
/// - **Spline**: its control net (the fit's, for an approximation).
///
/// **A constraint the reading does not prove adds nothing**: a window
/// the walk gives up on. No arm then tries a second construction. A face
/// whose meet is still the whole carrier refuses.
///
/// # Errors
///
/// [`FaceUncovered`]: the carrier's refusal, where no trim constraint
/// bounds the face (a plane or a cylinder whose boundary has an edge
/// with no cover, a cylinder whose axis is no direction, a net carrying
/// poison).
///
/// # Panics
///
/// Where `face`, a face of `body`, or a record on the walk from it does
/// not resolve, or a loop walk does not close (D2 row 4): a torn
/// boundary is not one with no cover. The bodies are at rest or an
/// operation's working copies, whose links hold by
/// [`crate::live::OPERATORS_KEEP_LINKS`].
pub fn face_cover<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    face: FaceKey,
    band: Band,
) -> FaceCovered<T> {
    face_cover_built(body, face, band, true).map(|built| built.cover)
}

/// [`face_cover`] as it was built ([`Built`]).
///
/// Not `lifted`, it is read without the face's lift: the cone's apex hulled
/// in whether or not the face holds it, and no chart window read, so each
/// such face reads a looser cover that still holds it. For a reader that
/// the lift itself reaches: the turn a lift decides at a joint on a
/// chart's singular set is levered at its faces' extent, and reading that
/// extent through the lift would ask the lift again.
///
/// # Errors
///
/// As [`face_cover`].
pub(crate) fn face_cover_built<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    face: FaceKey,
    band: Band,
    lifted: bool,
) -> Result<Built<'_, T>, FaceUncovered> {
    face_cover_in(body, face, band, lifted, band_allowance(band))
}

#[cfg(any(test, feature = "test-support"))]
std::thread_local! {
    /// The face covers read on this thread.
    static READ: core::cell::Cell<usize> = const { core::cell::Cell::new(0) };
}

/// How many face covers `work` read on this thread, apart from a body's
/// boxes' ([`off_the_cover_count`]), which are read once a body
/// (`face_boxes`' `a_finished_bodys_boxes_are_made_once`), and from the
/// check of a held value, which a release build does not make; and its
/// value.
#[cfg(any(test, feature = "test-support"))]
pub(crate) fn face_covers_during<R>(work: impl FnOnce() -> R) -> (usize, R) {
    let before = READ.get();
    let out = work();
    (READ.get() - before, out)
}

/// `work`, its face covers left out of `face_covers_during`'s count.
pub(crate) fn off_the_cover_count<R>(work: impl FnOnce() -> R) -> R {
    #[cfg(any(test, feature = "test-support"))]
    let before = READ.get();
    let out = work();
    #[cfg(any(test, feature = "test-support"))]
    READ.set(before);
    out
}

/// [`face_cover`] met with the face's own range along `aim`: the slab
/// between its supports either way along it ([`face_support_along`]), as
/// wide as its carrier's ball. It is read where the carrier is bounded in
/// closed form and its crests are read. On a spline wall, whose crests are
/// not read, it is met with the wall's net cut finer, whatever the aim
/// (`cover/cut_net.rs`). On any other kind ([`aim_narrows`]) the cover is
/// [`face_cover`]'s.
///
/// # Errors
///
/// As [`face_cover`].
///
/// # Panics
///
/// As [`face_cover`].
pub fn face_cover_toward<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    face: FaceKey,
    band: Band,
    aim: UnitVec3<T>,
) -> FaceCovered<T> {
    let narrower = match body.proven_face(face).surface() {
        Ok(Surface::Nurbs(wall)) => cut_net::cut_net(wall),
        _ => support_slab(body, face, band, aim),
    };
    and_proven(face_cover(body, face, band), narrower)
}

/// Whether [`face_cover_toward`] can hold less than [`face_cover`] on a
/// face of `surface`: a sphere, a spheroid, a torus or a spindle, whose
/// crests are read and whose cover is not its boundary's hull already, or a
/// spline wall, whose net stands off it.
pub(crate) fn aim_narrows<T: Real>(surface: &Surface<T>) -> bool {
    matches!(
        surface,
        Surface::Sphere { .. }
            | Surface::Spheroid { .. }
            | Surface::Torus { .. }
            | Surface::Spindle { .. }
            | Surface::Nurbs(_)
    )
}

/// The slab [`face_cover_toward`] meets into the cover.
fn support_slab<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    face: FaceKey,
    band: Band,
    aim: UnitVec3<T>,
) -> Option<Cover<T>> {
    let f = body.proven_face(face);
    let surface = f.surface().ok().filter(|s| aim_narrows(s))?;
    let (center, radius) = surface.cover().ok()?.ball();
    let d = aim.get();
    let above = face_support_along(body, face, center, d, band)?;
    let below = face_support_along(body, face, center, -d, band)?;
    let window = ParamWindow::new(T::zero() - below, above);
    Cover::slab(center, aim, radius, window)
}

/// **How far `face` reaches along `e`**, `e` unit, from above, as a
/// coordinate in the world's frame: the lesser
/// of `cover`'s support, the face's own ([`face_cover`]), and its support
/// read off its boundary and its carrier's crests
/// ([`face_support_along`]). Each holds the face, so the lesser does; a
/// support not read leaves the cover's. The boundary's is the stored edges'
/// own reach, with no allowance for how far their rows may sit off.
///
/// # Panics
///
/// As [`face_cover`]: `cover` is `face`'s.
pub(crate) fn face_reach_along<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    face: FaceKey,
    cover: &Cover<T>,
    e: Vec3<T>,
    band: Band,
) -> T {
    let reach = cover.support(e);
    face_support_along(body, face, Point3::origin(), e, band).map_or(reach, |own| reach.min(own))
}

/// **The allowance [`face_cover`] hands a face's chart window**:
/// the zero width of `band`. The rows' check 4 decided each envelope
/// within the band they were certified on, so that band's zero width
/// bounds them all, and a cover built at every scalar reads no
/// certificate. It is a bound only where `band` is that band or a wider
/// one, which the caller holds
/// (`work/scalar/the-band-a-face-cover-is-handed-is-the-rows-band-by-convention-only.md`).
fn band_allowance<T: Real>(band: Band) -> RowAllowance<T> {
    RowAllowance::decided_within(band.zero_width())
}

/// [`face_cover`] with the allowance its chart window widens by handed in
/// ([`RowAllowance`]), for a reader whose `band` is not the band the
/// face's rows were certified on and which holds a bound of its own on
/// them.
///
/// # Errors
///
/// As [`face_cover`].
///
/// # Panics
///
/// As [`face_cover`].
pub(crate) fn face_cover_within<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    face: FaceKey,
    band: Band,
    allowance: RowAllowance<T>,
) -> FaceCovered<T> {
    face_cover_in(body, face, band, true, allowance).map(|built| built.cover)
}

fn face_cover_in<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    face: FaceKey,
    band: Band,
    lifts: bool,
    allowance: RowAllowance<T>,
) -> Result<Built<'_, T>, FaceUncovered> {
    #[cfg(any(test, feature = "test-support"))]
    if !geom_core::k_stats::held_check::running() {
        READ.with(|read| read.set(read.get() + 1));
    }
    let f = body.proven_face(face);
    let Ok(surface) = f.surface() else {
        return Err(FaceUncovered::pending());
    };
    let bounded = outer_bounds(f);
    // Every arm starts from the face's unproven region and meets only
    // what it proves into it, so the cover holds no more than that
    // region; the cone's start is the region its apex reading gives.
    let base = |apex| face_cover_unproven(surface, bounded, apex, || boundary_cover(body, f));
    let window = || {
        lifts
            .then(|| bounded_chart_window(body, face, allowance))
            .flatten()
            .and_then(|w| window_cover(surface, w))
    };
    let (cover, on) = match surface {
        Surface::Plane { .. } => (base(Apex::MayHold), None),
        Surface::Cylinder { frame, radius } => {
            let base = base(Apex::MayHold);
            let wall = base
                .as_ref()
                .ok()
                .and_then(|h| Cover::wall(frame, radius.get(), h));
            let on = wall.is_some().then_some(surface);
            (and_proven(base, wall), on)
        }
        Surface::Cone(cone) => {
            let apex = if lifts && bounded && !cone_hull_may_miss_apex(body, face, surface, band) {
                Apex::Off
            } else {
                Apex::MayHold
            };
            let boundary = bounded.then(|| boundary_cover(body, f));
            let hull = match &boundary {
                Some(read) => face_cover_unproven(surface, bounded, apex, || read.clone()),
                None => base(apex),
            };
            let frustum = boundary
                .and_then(Result::ok)
                .and_then(|b| Cover::cone(&cone.apex_frame(), cone.slope(), &apex.with(cone, b)?));
            let on = frustum.is_some().then_some(surface);
            (and_proven(hull, frustum), on)
        }
        Surface::Sphere { .. } | Surface::Torus { .. } => {
            let window = window();
            let on = window.is_none().then_some(surface);
            (and_proven(base(Apex::MayHold), window), on)
        }
        Surface::Spheroid { .. } | Surface::Spindle { .. } => {
            (and_proven(base(Apex::MayHold), window()), None)
        }
        // An elliptic cylinder's cover is its boundary's hull: no window
        // narrows it yet.
        Surface::EllipticCylinder { .. } | Surface::Nurbs(_) | Surface::Approx(_) => {
            (base(Apex::MayHold), None)
        }
    };
    Ok(Built { cover: cover?, on })
}

/// **The radius a window's caps are read on**, for the carriers a tube
/// holds: the tube's, and a spheroid's lesser radius, as its window is
/// ([`ChartChannels::of`]).
fn cap_sphere<T: Real>(surface: &Surface<T>) -> Option<T> {
    match surface {
        Surface::Sphere { radius, .. } => Some(radius.get()),
        Surface::Spheroid { radii, .. } => Some(radii.least()),
        Surface::Torus { ring, .. } => Some(ring.minor_radius()),
        Surface::Spindle { sheet, .. } => Some(sheet.minor_radius()),
        _ => None,
    }
}

/// **A face's chart window as a region of its carrier**, for the
/// carriers a tube holds: the patch of the window's rectangle
/// ([`Cover::patch`]), or of its latitude zone where the window reads no
/// `u`, with a sphere's caps ([`Azimuth::cap`]) hulled in, each the
/// latitude zone past the caps' rim. `None` for a window with no `v`, for
/// a datum that is not a finite number, and for every other carrier. A `u`
/// not read narrower than a turn is the whole channel, which has no seam.
fn window_cover<T: SpanLocate>(surface: &Surface<T>, window: ChartWindow<T>) -> Option<Cover<T>> {
    let minor = cap_sphere(surface)?;
    let patch = |u: CoverSpan<T>, v| match surface {
        Surface::Sphere { frame, radius } => Cover::patch(frame, (T::zero(), radius.get()), u, v),
        Surface::Spheroid { frame, radii } => Cover::spheroid_patch(frame, *radii, u, v),
        Surface::Torus { frame, ring } => {
            Cover::patch(frame, (ring.major_radius(), ring.minor_radius()), u, v)
        }
        Surface::Spindle { frame, sheet } => {
            Cover::patch(frame, (sheet.major_radius(), sheet.minor_radius()), u, v)
        }
        _ => None,
    };
    let v = window.v?.window();
    let (u, cap) = match window.u {
        Some(Azimuth {
            turn: TurnWindow::Part(u),
            cap,
        }) => (CoverSpan::Window(u), cap),
        Some(Azimuth {
            turn: TurnWindow::Whole(_),
            ..
        })
        | None => (CoverSpan::Whole, None),
    };
    let rectangle = patch(u, v)?;
    let Some(cap) = cap else {
        return Some(rectangle);
    };
    let height = (minor.powi(2) - cap.powi(2)).max(T::zero()).sqrt();
    // atan2: chart — the latitude of the caps' rim, `cap` off the axis
    let rim = height.atan2(cap);
    let end = quarter::<T>();
    let zones = [
        ParamWindow::new(T::zero() - end, T::zero() - rim),
        ParamWindow::new(rim, end),
    ];
    window
        .poles
        .into_iter()
        .zip(zones)
        .filter(|&(reached, _)| reached)
        .try_fold(rectangle, |held, (_, zone)| {
            Some(held.hull(patch(CoverSpan::Whole, zone)?))
        })
}

/// **Whether `f` has an outline** ([`FaceView::area_loops`]): a face
/// with none ([`crate::NoOutline`]) may be all of its surface, so no hull
/// of its boundary holds it.
pub(crate) fn outer_bounds<T: Real>(f: FaceView<'_, T>) -> bool {
    f.area_loops().is_ok()
}

/// **A face's region bounded by its carrier and its boundary alone**:
/// the region every arm of [`face_cover`] starts from, before any
/// constraint is proven, of a face whose carrier is `surface` and whose
/// boundary cover `boundary` reads, as the face stands. A face lies in
/// its carrier's region where that is bounded; where it is not (a plane,
/// a cylinder, a cone), in the region its boundary bounds on that carrier
/// ([`Surface::face_region`]: the boundary's convex hull, with a cone's
/// apex unless `apex` is [`Apex::Off`]). `outlined` is whether it
/// has an outline ([`outer_bounds`]); one with none is in no hull of its
/// boundary. It reads no decision; the session box's first stage reads it
/// with [`Apex::MayHold`].
///
/// # Errors
///
/// [`FaceUncovered`]: the carrier's refusal where its boundary bounds no
/// region, with the boundary's.
pub(crate) fn face_cover_unproven<T: Decide>(
    surface: &Surface<T>,
    outlined: bool,
    apex: Apex,
    boundary: impl FnOnce() -> BoundaryCovered<T>,
) -> FaceCovered<T> {
    let carrier = surface.cover().map_err(FaceUncovered::of_carrier);
    if !outlined {
        return carrier;
    }
    carrier.or_else(|mut why| match boundary() {
        Ok(b) => surface
            .face_region(b, apex)
            .map_err(FaceUncovered::of_carrier),
        Err(unknowns) => {
            why.boundary.extend(unknowns);
            Err(why)
        }
    })
}

/// **The ball of a face's region bounded by its carrier and its boundary
/// alone** ([`face_cover_unproven`], [`Cover::ball`]), a sphere face's
/// its whole ball. It reads no decision. `None` where that region has no
/// cover or its ball does not read.
pub(crate) fn face_ball_unproven<T: Decide>(
    body: &Body<T>,
    face: FaceKey,
) -> Option<geom_brep::ExtentBall<T>> {
    let f = body.proven_face(face);
    let boundary = || boundary_cover(body, f);
    let cover =
        face_cover_unproven(f.surface().ok()?, outer_bounds(f), Apex::MayHold, boundary).ok()?;
    geom_brep::ExtentBall::of_cover(&cover).readable()
}

/// **Points known to lie on `face` where its extremes along the world
/// axes need not be on its boundary**: the inside read of the session
/// box (`crate::session_box`). They are its carrier's crests each way
/// along each axis ([`carrier_crests`]), each kept only where it is placed
/// on the face ([`crest_on_face`]): one not so placed is not a point of
/// the face, whatever it would reach.
///
/// A kind with no crest (a plane, a cylinder), or none read (a spline),
/// is bounded from below by its boundary's points alone.
pub(crate) fn face_extreme_points<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    face: FaceKey,
    band: Band,
) -> Vec<Point3<T>> {
    let (x, y, z) = (Vec3::unit_x(), Vec3::unit_y(), Vec3::unit_z());
    let Ok(surface) = body.proven_face(face).surface() else {
        return Vec::new();
    };
    carrier_crests(surface, &[x, -x, y, -y, z, -z])
        .unwrap_or_default()
        .into_iter()
        .filter(|crest| crest_on_face(body, face, crest, band))
        .map(|crest| crest.point)
        .collect()
}

/// A placement read as a side of the face: `Some(true)` on it (in it, on
/// an edge or at a vertex of it), `Some(false)` definitely out of it,
/// `None` where it says neither.
fn on_face<E>(read: &Result<crate::contain::CurvedPlacement, E>) -> Option<bool> {
    use crate::contain::{CurvedPlacement, FaceContainment as F};
    match read {
        Ok(CurvedPlacement::Trim(Some(F::Out))) => Some(false),
        Ok(CurvedPlacement::Trim(Some(F::In | F::OnEdge(_) | F::OnVertex(_)))) => Some(true),
        _ => None,
    }
}

/// Whether `crest` is placed on the face ([`crest_placement`]); `false`
/// where nothing decides it.
fn crest_on_face<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    face: FaceKey,
    crest: &Crest<T>,
    band: Band,
) -> bool {
    constraint(|| match crest_placement(body, face, crest, band) {
        Some(true) => Ok(()),
        _ => Err(()),
    })
    .is_some()
}

/// **Whether `x`, a point of the face's surface, is decided inside the
/// face**, off its boundary; `false` where nothing decides it.
pub(crate) fn inside_face<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    face: FaceKey,
    x: Point3<T>,
    band: Band,
) -> bool {
    use crate::contain::{CurvedPlacement, FaceContainment};
    constraint(
        || match crate::contain::placement_unheld(body, face, x, band) {
            Ok((CurvedPlacement::Trim(Some(FaceContainment::In)), ..)) => Ok(()),
            _ => Err(()),
        },
    )
    .is_some()
}

/// Whether `crest` is placed definitely out of the face
/// ([`crest_placement`]); `false` where nothing decides it.
fn crest_off_face<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    face: FaceKey,
    crest: &Crest<T>,
    band: Band,
) -> bool {
    constraint(|| match crest_placement(body, face, crest, band) {
        Some(false) => Ok(()),
        _ => Err(()),
    })
    .is_some()
}

/// **The crests of `face`'s carrier along `e`** ([`carrier_crests`]), each
/// with its signed distance from a spindle sheet's axis, where it is on no
/// sheet unless that is positive. `None` for a spline, or a face with no
/// surface.
pub(crate) fn crests_toward<T: Decide>(
    body: &Body<T>,
    face: FaceKey,
    e: Vec3<T>,
) -> Option<Vec<(Point3<T>, Option<T>)>> {
    let surface = body.proven_face(face).surface().ok()?;
    let crests = carrier_crests(surface, &[e])?;
    Some(crests.into_iter().map(|c| (c.point, c.off_axis)).collect())
}

/// **Where a certified edge's height along a direction can be least but at
/// its ends**.
pub(crate) enum Trough<'a, T: Real> {
    /// Nowhere: the edge is straight.
    Ends,
    /// At the conic's own ([`conic_trough`]), on the edge or off it.
    Conic(&'a dyn geom::Conic<T>),
    /// Anywhere on this spline, between these parameters.
    Spline(&'a geom::NurbsCurve3<T>, (T, T)),
}

/// The edge's [`Trough`]; `None` for an edge with no certified curve, or of a
/// kind with no closed form.
pub(crate) fn trough_of<T: Decide>(body: &Body<T>, e: EdgeKey) -> Option<Trough<'_, T>> {
    let curve = body.edge(e)?.certified()?;
    let carrier = curve.carrier();
    match (carrier.conic(), carrier) {
        (Some(conic), _) => Some(Trough::Conic(conic)),
        (None, line) if line.as_line().is_some() => Some(Trough::Ends),
        (None, geom::Curve3::Nurbs(spline)) => Some(Trough::Spline(spline, curve.params())),
        _ => None,
    }
}

/// **The point of a whole conic least along `up`**; where its height has no
/// swing, any of its points. Its angle's choice of a name goes on the log
/// ([`geom::ConicPoly::crest`]), so it is asked where the point is read.
pub(crate) fn conic_trough<T: Decide>(conic: &dyn geom::Conic<T>, up: Vec3<T>) -> Point3<T> {
    conic.point_at(conic.height_along(Point3::origin(), -up).crest())
}

/// **Where `x`, a point of the face's surface, lies in the face**; `None`
/// where nothing decides it.
pub(crate) fn placement_in_face<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    face: FaceKey,
    x: Point3<T>,
    band: Band,
) -> Option<crate::contain::FaceContainment> {
    use crate::contain::CurvedPlacement;
    constraint(
        || match crate::contain::placement_unheld(body, face, x, band) {
            Ok((CurvedPlacement::Trim(Some(at)), ..)) => Ok(at),
            _ => Err(()),
        },
    )
}

/// **A crest's side of the face** ([`on_face`]), by
/// [`crate::contain::curved_face_placement`]; for a spindle sheet's apex,
/// which that door leaves unread off the face's boundary, by the walk of
/// the face's cycles through the sheet's chart
/// ([`crate::one_region::sheet_apex_side`]).
fn crest_placement<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    face: FaceKey,
    crest: &Crest<T>,
    band: Band,
) -> Option<bool> {
    let read = crate::contain::curved_face_placement(body, face, crest.point, band);
    on_face(&read).or_else(|| match (&read, crest.apex) {
        (
            Ok(crate::contain::CurvedPlacement::Trim(None)),
            Some(which @ (Singularity::SheetApexUp | Singularity::SheetApexDown)),
        ) => crate::one_region::sheet_apex_side(body, face, which, band)?.ok(),
        _ => None,
    })
}

/// **A point of a carrier where `x·e` can reach a local maximum away from
/// a face's boundary** ([`carrier_crests`]).
struct Crest<T: Real> {
    point: Point3<T>,
    /// Which conical point it is, if one.
    apex: Option<Singularity>,
    /// A sheet's smooth crest's signed distance from the axis: where it is
    /// not positive the point is across the axis, on no sheet.
    off_axis: Option<T>,
}

impl<T: Real> Crest<T> {
    /// The crest's reach from `from` along `e`, or `floor` where it is on
    /// no sheet.
    fn along(&self, from: Point3<T>, e: Vec3<T>, floor: T) -> T {
        let at = (self.point - from).dot(e);
        self.off_axis
            .map_or(at, |rho| rho.select_le_zero(floor, at))
    }
}

/// **The crests of `surface` along each of `dirs`**, unit: the smooth
/// point where `x·e` can reach an interior local maximum, one for each
/// `e`, and its conical points, once. `None` for a spline, whose critical
/// points have no closed form. A plane and a cylinder have none and a cone
/// its apex alone, since `x·e` is linear along a ruling. A sphere's smooth
/// crest is its pole `c + r·e`, and a spheroid's the point its normal is `e`
/// at, `c + Q·e/√(e·Q·e)`, `Q` the square of its stretch: `a²` across its axis
/// and `c²` along it.
///
/// **A circle revolved** (a torus, a spindle sheet). With `a` the axis,
/// `t = e·a`, and `s`, `ê` the length and direction of `e`'s part off it,
/// the point at azimuth `u` from `ê` and tube angle `v` has
/// `x·e = c·e + s·cos u·ρ + t·r·sin v`, `ρ = R + r·cos v ≥ 0`. For `s > 0`,
/// off the axis, its one local maximum is at `u = 0`,
/// `(cos v, sin v) = (s, t)`: the point `c + R·ê + r·e`, on the carrier
/// where `R + r·s > 0`. That is every `e` on a ring and an apple, and
/// `s > |R|/r` on a lemon.
///
/// For `s = 0` the maximum is a circle, `v = ±π/2`, at one level, and any
/// one point of it serves: where a face leaves that point out and holds
/// another, its boundary crosses the circle between them, at that level.
///
/// **A sheet's apexes**, at height `±H`: the upper is a local maximum
/// where `s·H + t·R ≤ 0`, the lower at its mirror. On a lemon that is
/// where no smooth crest is on the sheet; on an apple, whose apexes are
/// dimples, it is for `e` about `−a`, beside the smooth crest. Both are
/// named for every `e`, since either is a point of the sheet.
///
/// `None` for a surface whose crests are not read: a spline, an approximated
/// surface and a spheroid. This is the one list of them.
fn carrier_crests<T: Decide>(surface: &Surface<T>, dirs: &[Vec3<T>]) -> Option<Vec<Crest<T>>> {
    let revolved = |frame: &geom::Frame<T>, major: T, minor: T, e: Vec3<T>| {
        let axis = frame.axis();
        // `e`'s part off the axis, `a × (e × a)`: each component a
        // product, or a sum of squares where `e − a(a·e)` would
        // cancel to `1 − (a·e)²`, so its direction is conditioned
        // however near `e` the axis lies.
        let off = axis.cross(e.cross(axis));
        let (radial, s) = if crate::validate::is_direction(&off) {
            (off.normalize(), off.norm())
        } else {
            (frame.u_ref(), T::zero())
        };
        (
            frame.origin() + radial * major + e * minor,
            major + minor * s,
        )
    };
    let smooth = |e: Vec3<T>| {
        let (point, off_axis) = match *surface {
            Surface::Sphere { frame, radius } => (frame.origin() + e * radius.get(), None),
            Surface::Torus { frame, ring } => {
                let (point, _) = revolved(&frame, ring.major_radius(), ring.minor_radius(), e);
                (point, None)
            }
            Surface::Spindle { frame, sheet } => {
                let (point, rho) = revolved(&frame, sheet.major_radius(), sheet.minor_radius(), e);
                (point, Some(rho))
            }
            Surface::Spheroid { frame, radii } => {
                let axis = frame.axis();
                let (a, c) = (radii.equatorial_radius(), radii.polar_radius());
                let up = e.dot(axis);
                let off = e - axis * up;
                // Each part over its own radius' product with the whole, so
                // no square of a radius is formed.
                let reach = ((off * a).norm_squared() + (c * up).powi(2)).sqrt();
                let point = off * (a * (a / reach)) + axis * (c * (c * up / reach));
                (frame.origin() + point, None)
            }
            Surface::Plane { .. }
            | Surface::Cylinder { .. }
            | Surface::EllipticCylinder { .. }
            | Surface::Cone(_)
            | Surface::Nurbs(_)
            | Surface::Approx(_) => return None,
        };
        Some(Crest {
            point,
            apex: None,
            off_axis,
        })
    };
    let conical = match surface {
        Surface::Cone(_) | Surface::Spindle { .. } => {
            geom_brep::chart_singularity::singular_points(surface)
        }
        Surface::Plane { .. }
        | Surface::Cylinder { .. }
        | Surface::EllipticCylinder { .. }
        | Surface::Sphere { .. }
        | Surface::Spheroid { .. }
        | Surface::Torus { .. } => Vec::new(),
        Surface::Nurbs(_) | Surface::Approx(_) => return None,
    };
    let apexes = conical.into_iter().map(|(which, point)| Crest {
        point,
        apex: Some(which),
        off_axis: None,
    });
    Some(
        dirs.iter()
            .filter_map(|&e| smooth(e))
            .chain(apexes)
            .collect(),
    )
}

/// **An upper bound on `(x − from)·e` over `face`**, `e` unit: the greatest
/// of its boundary's support along `e` ([`boundary_cover`]: each edge's cover,
/// [`edge_cover_of`]) and the same at its carrier's
/// crests ([`carrier_crests`]), less each placed definitely out of the
/// face ([`crest_off_face`]). A face with an
/// outline ([`outer_bounds`]) is compact, and a linear function's greatest
/// value on it is at a boundary point or at an interior local maximum of
/// the carrier, so the bound holds the face. It is the face's own extreme,
/// to rounding, where the extreme is a crest or on an edge whose cover reads
/// it exactly ([`geom_brep::extent::cover_is_exact`]). Elsewhere the edge's
/// cover is a superset (a tube met with its rectangle, a control net), so
/// the bound can stand past the face, which a reader that proves a support
/// from it reads as a support not proven.
///
/// `None` where it is not read: a face with no outline
/// ([`crate::NoOutline`]: it can reach past its boundary without bound), crests not read (a spline), a placeholder
/// surface, a boundary edge with no cover, or a bound that is no finite
/// number.
pub(crate) fn face_support_along<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    face: FaceKey,
    from: Point3<T>,
    e: Vec3<T>,
    band: Band,
) -> Option<T> {
    let f = body.proven_face(face);
    if !outer_bounds(f) {
        return None;
    }
    let crests = carrier_crests(f.surface().ok()?, &[e])?;
    let boundary = boundary_cover(body, f).ok()?.support_from(from, e);
    // Only a definite `Out` drops a crest. Kept on any other reading,
    // the answer is a bound whether the placement decides or not, so
    // nothing it returns rests on the placement's escalations, which
    // `constraint` splices superseded where it keeps the crest.
    let reach = crests
        .iter()
        .filter(|crest| !crest_off_face(body, face, crest, band))
        .map(|crest| crest.along(from, e, boundary))
        .fold(boundary, T::max);
    geom_core::is_finite_length(reach).then_some(reach)
}

/// How many equal pieces of its parameter an edge is sampled at the ends of
/// for how far it reaches ([`edge_support_below`]).
// work-bound: unspendable — every point is read, and how close the bound comes turns on how many
const SUPPORT_PIECES: u32 = 16;

/// **A lower bound on `(x − from)·e` over `edge`**, `e` unit: the edge's own
/// greatest, to rounding, where its cover reads it
/// ([`geom_brep::extent::cover_is_exact`]), and else the greatest over its
/// vertices and points along it. `None` for an edge with no certified curve
/// or no cover.
pub(crate) fn edge_support_below<T: Decide>(
    body: &Body<T>,
    edge: EdgeView<'_, T>,
    from: Point3<T>,
    e: Vec3<T>,
) -> Option<T> {
    use geom_brep::extent::{CoverRead, cover_is_exact};
    let curve = edge.certified()?;
    let carrier = curve.carrier();
    if cover_is_exact(carrier, CoverRead::Coordinates) {
        return Some(edge_cover_linked(body, edge).ok()?.support_from(from, e));
    }
    let (key, record) = (edge.key(), edge.record());
    let (t0, t1) = curve.params();
    [(record.he_plus, "he_plus"), (record.he_minus, "he_minus")]
        .map(|(he, field)| edge_end_point(body, key, he, field))
        .into_iter()
        .chain((0..=SUPPORT_PIECES).map(|k| carrier.eval(T::station(t0, t1, k, SUPPORT_PIECES))))
        .map(|at| (at - from).dot(e))
        .reduce(T::max)
}

/// **A lower bound on `(x − from)·e` over `face`**, `e` unit, at points of
/// the face: [`face_support_along`]'s bound from the other side. It is the
/// greatest of its boundary's ([`edge_support_below`]) and its carrier's
/// crests', of those placed on the face ([`crest_on_face`]). A crest that
/// nothing places is in the bound from above and not in this one, so the two
/// part and never claim it.
///
/// It is the face's own greatest, to rounding, where
/// [`face_support_along`] is and the crests are placed. On a surface whose
/// crests are not read ([`carrier_crests`]) it is the boundary's, so it falls
/// short by as much as the face bulges past its edges.
///
/// # Panics
///
/// As [`face_cover`].
pub(crate) fn face_support_below<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    face: FaceKey,
    from: Point3<T>,
    e: Vec3<T>,
    band: Band,
) -> T {
    let f = body.proven_face(face);
    let boundary = f
        .boundary()
        .map(|member| {
            let at = (body.member_point(&member) - from).dot(e);
            match member {
                BoundaryMember::Edge { edge, .. } => {
                    edge_support_below(body, edge, from, e).map_or(at, |most| most.max(at))
                }
                BoundaryMember::Isolated { .. } => at,
            }
        })
        .reduce(T::max);
    let Some(boundary) = boundary else {
        unreachable!("{} has a loop, so a boundary", EntityId::Face(face))
    };
    let crests = f.surface().ok().and_then(|s| carrier_crests(s, &[e]));
    crests
        .unwrap_or_default()
        .iter()
        .filter(|crest| crest_on_face(body, face, crest, band))
        .map(|crest| crest.along(from, e, boundary))
        .fold(boundary, T::max)
}

/// The points of an edge at the quarters of its span, its two ends first and
/// last: what a run of the edge is read from below over.
pub(crate) fn quarters<T: Decide>(curve: &geom_brep::EdgeCurve<T>) -> [Point3<T>; 5] {
    let (t0, t1) = curve.params();
    [0_u32, 1, 2, 3, 4].map(|k| curve.carrier().eval(T::station(t0, t1, k, 4_u32)))
}

/// **The farthest `face` stands from `at`**: its cover's far distance
/// ([`face_cover`], [`Cover::farthest_from`]), as a lever. It holds what
/// bulges past the boundary (a sphere's far side, a cone's apex), and
/// reads no null scaffolding as a bound.
///
/// # Errors
///
/// [`FaceUncovered`], as [`face_cover`].
pub(crate) fn face_reach_from<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    face: FaceKey,
    at: Point3<T>,
    band: Band,
) -> Result<geom_core::Lever<T>, FaceUncovered> {
    face_ball_about(body, face, at, band).map(geom_brep::ExtentBall::lever)
}

/// **The ball about `at` holding `face`**: out to its cover's far
/// distance from `at` ([`face_cover`], [`Cover::farthest_from`]), the
/// region [`face_reach_from`] levers at.
///
/// # Errors
///
/// [`FaceUncovered`], as [`face_cover`].
pub(crate) fn face_ball_about<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    face: FaceKey,
    at: Point3<T>,
    band: Band,
) -> Result<geom_brep::ExtentBall<T>, FaceUncovered> {
    let cover = face_cover(body, face, band)?;
    Ok(geom_brep::ExtentBall::of_cover_from(Some(&cover), at))
}

/// **How far `face`'s boundary reaches from `pivot`, from below**: the
/// farthest of its edges' reaches ([`edge_reach_bounds`], each read from
/// below), every one a distance to a point of the face, so the fold is
/// never past the face's own reach from `pivot`.
///
/// # Errors
///
/// [`BoundaryReachUnread`]: a face that does not resolve, a lone-vertex
/// loop, null scaffolding on the boundary, or a boundary with no edge.
pub(crate) fn boundary_reach_below<T: Decide>(
    body: &Body<T>,
    face: FaceKey,
    pivot: Point3<T>,
) -> Result<geom_core::Lever<T>, BoundaryReachUnread> {
    reach_below(body, face, pivot, Boundary::Edges)
}

/// **How far `face` reaches from `pivot`, from below**: over every point
/// of its boundary, [`boundary_reach_below`] with a lone vertex read as
/// the point of the face it is, its distance from `pivot`, rather than
/// refused. A lone vertex can be the face's far point (a cone face's apex
/// held as a lone loop), and passing it over would leave the bound below
/// the truth by as much. A face whose boundary holds no edge is its whole
/// carrier, so on a closed carrier it reads the carrier's farthest point
/// from `pivot` ([`carrier_far_point`]: a sphere's, a torus's), however
/// near the touch its lone vertices stand; on any other kind, its lone
/// vertices. The lesser bound of a tangent half or whole plane's arm
/// (`census::tangent_sectors`).
///
/// # Errors
///
/// As [`boundary_reach_below`], but for a lone vertex.
pub(crate) fn face_reach_below<T: Decide>(
    body: &Body<T>,
    face: FaceKey,
    pivot: Point3<T>,
) -> Result<geom_core::Lever<T>, BoundaryReachUnread> {
    let view = body.face(face).ok_or(BoundaryReachUnread::StaleFace)?;
    let edgeless = !view
        .boundary()
        .any(|member| matches!(member, BoundaryMember::Edge { .. }));
    if edgeless
        && let Ok(surface) = view.surface()
        && let Some(far) = carrier_far_point(surface, pivot)
    {
        return Ok(point_reach(far, pivot));
    }
    reach_below(body, face, pivot, Boundary::EdgesAndLoneVertices)
}

/// [`boundary_reach_below`] of a face read mid-operation, whose boundary
/// may hold null scaffolding an operator minted: a null edge holds no
/// point of the face, so it is passed over, and the fold over the edges
/// that hold a curve is from below still.
///
/// # Errors
///
/// As [`boundary_reach_below`], but for null scaffolding;
/// [`BoundaryReachUnread::NoEdge`] where no edge of the boundary holds a
/// curve.
pub(crate) fn boundary_reach_below_past_scaffolding<T: Decide>(
    body: &Body<T>,
    face: FaceKey,
    pivot: Point3<T>,
) -> Result<geom_core::Lever<T>, BoundaryReachUnread> {
    reach_below(body, face, pivot, Boundary::EdgesPastScaffolding)
}

/// The fold both boundary reaches make, null scaffolding passed over
/// where `past_scaffolding`.
/// Which points of a face's boundary [`reach_below`] folds over.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Boundary {
    /// Its edges; a lone vertex or a null edge refuses.
    Edges,
    /// Its edges, a null edge passed over (it holds no point of the face).
    EdgesPastScaffolding,
    /// Its edges and its lone vertices, each a point of the face.
    EdgesAndLoneVertices,
}

fn reach_below<T: Decide>(
    body: &Body<T>,
    face: FaceKey,
    pivot: Point3<T>,
    over: Boundary,
) -> Result<geom_core::Lever<T>, BoundaryReachUnread> {
    let view = body.face(face).ok_or(BoundaryReachUnread::StaleFace)?;
    let mut reaches = view.boundary().filter_map(|member| match member {
        BoundaryMember::Isolated { point, .. } if over == Boundary::EdgesAndLoneVertices => {
            Some(Ok(point_reach(point, pivot)))
        }
        BoundaryMember::Isolated { .. } => Some(Err(BoundaryReachUnread::LoneVertex)),
        BoundaryMember::Edge { edge, .. } => match edge_reach_bounds(body, edge, pivot) {
            Some(reach) => Some(Ok(reach.below())),
            None if over == Boundary::EdgesPastScaffolding => None,
            None => Some(Err(BoundaryReachUnread::Uncertified)),
        },
    });
    let first = reaches.next().ok_or(BoundaryReachUnread::NoEdge)??;
    reaches.try_fold(first, |far, reach| Ok(far.max(reach?)))
}

/// **How far a point of a face stands from `pivot`**: a lone vertex, or a
/// closed carrier's farthest point ([`face_reach_below`]), or a corner's
/// from the line its wall turns about (`crate::draft`); the one place
/// a face's reach from below is read off a point.
pub(crate) fn point_reach<T: Decide>(point: Point3<T>, pivot: Point3<T>) -> geom_core::Lever<T> {
    // census-origin: crates/topo/src/link/second_order.rs (`second_order::reach`'s
    // point door, now a point of the face read as the point it is).
    geom_brep::ExtentBall::point(point).lever_from(pivot)
}

/// **A closed carrier's farthest point from `pivot`**, every point of a
/// face whose boundary holds no edge being a point of the face: a
/// sphere's across its centre, `c + (c − p)·r/|c − p|`; a torus's on the
/// tube circle across the axis from the pivot, out along the line from
/// the pivot through that circle's point, the far side of the tube. A
/// tighter construction of the region than the cover's ball, written in
/// the cover's arm. `None` for every other kind (a spindle sheet, an open
/// carrier, a spline), and where the pivot stands at the centre or on the
/// axis, which no point of the face can (a structure decision).
fn carrier_far_point<T: Decide>(surface: &Surface<T>, pivot: Point3<T>) -> Option<Point3<T>> {
    let out_from = |c: Point3<T>, r: T| {
        let d = c - pivot;
        geom_core::structure_nonzero(d.norm_squared()).then(|| c + d * (r / d.norm()))
    };
    match surface {
        Surface::Sphere { frame, radius } => out_from(frame.origin(), radius.get()),
        Surface::Torus { frame, ring } => {
            let axis = frame.axis_unit().get();
            let d = pivot - frame.origin();
            let radial = d - axis * d.dot(axis);
            if !geom_core::structure_nonzero(radial.norm_squared()) {
                return None;
            }
            let across = frame.origin() - radial * (ring.major_radius() / radial.norm());
            out_from(across, ring.minor_radius())
        }
        _ => None,
    }
}

/// Why a face's boundary gave no reach from below
/// ([`boundary_reach_below`], [`boundary_reach_below_past_scaffolding`]).
/// Public as the reason [`crate::SplitReduceError::FaceReachUnread`]
/// carries.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BoundaryReachUnread {
    /// The face does not resolve.
    StaleFace,
    /// A loop of the face is a lone vertex.
    LoneVertex,
    /// A boundary edge is null scaffolding, with no certified curve.
    Uncertified,
    /// The face's boundary holds no edge.
    NoEdge,
}

impl core::fmt::Display for BoundaryReachUnread {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(match self {
            Self::StaleFace => "the face does not resolve",
            Self::LoneVertex => "a loop of the face is a lone vertex",
            Self::Uncertified => {
                "a boundary edge is construction scaffolding, with no certified curve"
            }
            Self::NoEdge => "the face's boundary holds no edge",
        })
    }
}

/// **How far `face` reaches from `at` along `axis`**: bounds `(lo, hi)`
/// on `(x − at)·axis` over the face, its cover's range along `axis` from
/// `at` ([`Cover::range_along`]).
///
/// # Errors
///
/// [`FaceUncovered`], as [`face_cover`].
pub(crate) fn face_range_along<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    face: FaceKey,
    at: Point3<T>,
    axis: Vec3<T>,
    band: Band,
) -> Result<(T, T), FaceUncovered> {
    Ok(face_cover(body, face, band)?.range_along(at, axis))
}

/// **How far the region `cover` holds reaches from `at` either way along
/// `axis`**: `(below, above)`, the farthest `−(x − at)·axis` and
/// `(x − at)·axis` over it ([`Cover::range_along`]), each at least zero, `at`
/// being a point the reading is consumed from. They lever a tilt of `axis`
/// read at `at`'s foot on it.
pub(crate) fn axial_range<T: Real>(cover: &Cover<T>, at: Point3<T>, axis: Vec3<T>) -> (T, T) {
    let (lo, hi) = cover.range_along(at, axis);
    ((T::zero() - lo).max(T::zero()), hi.max(T::zero()))
}

/// **A region as the plane×cone arm's reach** ([`geom_brep::Reach::Face`]),
/// measured from `at` against `cone`'s axis: the window along the axis
/// from the apex of the region `cover` holds (a face's cover, or several
/// faces' hull), met with `within`'s where the consumed region lies in a
/// second face too ([`Cover::meet`]), at the caller's `lever`.
pub(crate) fn cone_region_reach<T: Real>(
    cover: &Cover<T>,
    at: Point3<T>,
    (cone, within): (&Surface<T>, Option<&Cover<T>>),
    lever: geom_core::Lever<T>,
) -> geom_brep::Reach<T> {
    let &Surface::Cone(cone) = cone else {
        unreachable!("the plane×cone arm's reach is asked of a cone")
    };
    let (apex, axis) = (cone.apex(), cone.axis());
    let region = within.map_or_else(|| cover.clone(), |w| cover.clone().meet(w.clone()));
    let (lo, hi) = region.range_along(apex, axis);
    let at_axis = (at - apex).dot(axis);
    geom_brep::Reach::of_face(at, (cone.axis_unit(), (at_axis - lo, hi - at_axis)), lever)
}

/// **Whether `face`'s apex may lie outside its boundary's hull**, on
/// `cone`: unless every loop's lift is decided
/// ([`crate::pcurves::Lift::decided`], at the band: the cover is read
/// mid-operation too, of faces whose rows are not all written), every
/// vertex of it is decided off the apex, and its loops' lifts either all
/// close in the chart ([`crate::pcurves::Lift::closes_in_chart`]) or
/// exactly two of them each wind the axis once.
///
/// The apex is the chart's pole, and on one nappe the chart is an
/// annulus about it. A bounded face holding the apex has a loop through
/// it, or holds it inside: on one nappe, exactly one loop that winds
/// round it a whole turn (a cap, whose rim is that loop), and across
/// both nappes a loop winding round each. A loop that closes in the
/// chart clear of the apex leaves it outside. A face whose loops wind
/// exactly two is one of two things: the band between them on one nappe
/// (a connected region of an annulus has at most two boundary curves
/// that wind it), which holds no apex; or a face across both nappes
/// through the apex, one winding loop on each. Each winding loop's
/// projection on the plane square to the axis winds round the axis, so
/// its hull meets the axis, on its own nappe's side of the apex; the two
/// hulls' hull holds the segment between, and so the apex. Either way the
/// apex lies in the boundary's hull, so which of the two the face is
/// need not be read. Every loop, not the outer alone: a file's
/// designated outer bound can be a hole, and the loop enclosing the apex
/// then a ring. A loop whose lift is not decided, one that winds
/// otherwise, and a vertex whose incidence on the apex is undecided may
/// leave it outside.
pub(crate) fn cone_hull_may_miss_apex<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    face: FaceKey,
    cone: &Surface<T>,
    band: Band,
) -> bool {
    let Surface::Cone(held_cone) = cone else {
        return true;
    };
    let apex = held_cone.apex();
    let Some(view) = body.face(face) else {
        return true;
    };
    let cycles: Vec<Vec<HalfEdgeKey>> = view.cycles().map(|(_, cycle)| cycle).collect();
    let on_the_apex = |&he: &HalfEdgeKey| {
        let start = proven(&body.half_edges, he, EntityId::HalfEdge).start;
        let vertex = body.resolve_vertex_point(start, crate::live::Proven);
        constraint(|| geom_brep::chart_singularity::vertex_at_singular_point(vertex, apex, band))
            != Some(false)
    };
    // Either reading alone can say that it may miss, and the vertices' is the
    // cheap one: a lift decides every joint of its loop.
    if cycles.iter().flatten().any(on_the_apex) {
        return true;
    }
    let mut winding_once = 0;
    for cycle in &cycles {
        let Some(lift) =
            constraint(|| crate::pcurves::Lift::decided(body, face, cone, cycle, true, band))
        else {
            return true;
        };
        match lift.winding().map(|w| w.deck) {
            Some(crate::joint::Deck {
                u: 0,
                v: 0,
                twin: false,
            }) => {}
            Some(crate::joint::Deck {
                u: -1 | 1,
                v: 0,
                twin: false,
            }) => winding_once += 1,
            _ => return true,
        }
    }
    // Three or more loops winding once belong to no valid face: on one
    // nappe a connected region has at most two boundary curves that wind
    // it, and across both nappes it has one on each. They read as may
    // miss the apex, the side that keeps it.
    !matches!(winding_once, 0 | 2)
}

/// **How far apart two points of `face` stand at least**: the largest
/// of its boundary edges' own extents from below
/// ([`geom_brep::edge_extent_inf`], each edge a part of the face), the
/// lever of a reading consumed over the face that claims a definite
/// sign. `None` for a face with no certified boundary edge, whose
/// points this reads none of.
pub(crate) fn face_extent_below<T: SpanLocate>(
    body: &Body<T>,
    face: FaceKey,
) -> Option<geom_core::Lever<T>> {
    body.face(face)?
        .boundary()
        .filter_map(|member| match member {
            BoundaryMember::Edge { edge, .. } => edge.certified(),
            BoundaryMember::Isolated { .. } => None,
        })
        .map(|curve| {
            let (t0, t1) = curve.params();
            geom_brep::edge_extent_inf(curve.carrier(), t0, t1)
        })
        .reduce(geom_core::Lever::max)
}

/// **The boundary's cover**: each boundary edge's cover
/// ([`edge_cover_linked`]), hulled with each isolated vertex and each
/// placeholder's one point (a null edge whose two ends are one point,
/// [`crate::null::is_placeholder`]); a null edge whose ends have parted
/// is a gap, and has no cover. A face's region is not in it; a ruled
/// one's is in its convex hull ([`Cover::convex`]).
///
/// # Errors
///
/// Every boundary entity that has no cover.
///
/// # Panics
///
/// As [`face_cover`]: `f` is `face`'s record.
pub(crate) fn boundary_cover<T: Decide>(body: &Body<T>, f: FaceView<'_, T>) -> BoundaryCovered<T> {
    boundary_cover_by(body, f, |p| p, |edge| edge_cover_linked(body, edge))
}

/// [`boundary_cover`] where the face stands under a map: each point the
/// walk reads placed by `place`, and each edge's cover `edge_cover` of
/// the edge as it stands there (the image's [`edge_cover_linked`]).
///
/// # Errors
///
/// As [`boundary_cover`].
///
/// # Panics
///
/// As [`boundary_cover`].
pub(crate) fn boundary_cover_by<T: Decide>(
    body: &Body<T>,
    f: FaceView<'_, T>,
    place: impl Fn(Point3<T>) -> Point3<T>,
    edge_cover: impl Fn(crate::live::EdgeView<'_, T>) -> Result<Cover<T>, EdgeUncovered>,
) -> BoundaryCovered<T> {
    let mut acc: Option<BoundaryCovered<T>> = None;
    for member in f.boundary() {
        let one = match member {
            BoundaryMember::Isolated { vertex, point } => Cover::points(vec![place(point)])
                .ok_or_else(|| vec![BoundaryUnknown::Vertex(vertex)]),
            // A placeholder is a zero-length copy of its one point
            // (`crate::null::is_placeholder`), which its neighbours hold.
            BoundaryMember::Edge { edge, .. } if crate::null::is_placeholder(body, edge.key()) => {
                Cover::points(vec![place(body.member_point(&member))])
                    .ok_or_else(|| vec![BoundaryUnknown::Edge(edge.key(), EdgeUncovered::Ends)])
            }
            BoundaryMember::Edge { edge, .. } => {
                let ek = edge.key();
                edge_cover(edge).map_err(|why| vec![BoundaryUnknown::Edge(ek, why)])
            }
        };
        acc = Some(match (acc, one) {
            (None, one) => one,
            (Some(Ok(a)), Ok(b)) => Ok(a.hull(b)),
            (Some(Err(why)), Ok(_)) | (Some(Ok(_)), Err(why)) => Err(why),
            (Some(Err(mut a)), Err(b)) => {
                a.extend(b);
                Err(a)
            }
        });
    }
    let Some(acc) = acc else {
        unreachable!(
            "{} has an outer loop, so a boundary",
            EntityId::Face(f.key())
        )
    };
    acc
}

/// Two ranges' hull, least end first.
fn hull_of<T: Real>((a, b): (T, T), (c, d): (T, T)) -> (T, T) {
    (a.min(c), b.max(d))
}

/// One HALF-EDGE, as the window walk reads it: the span `(t₀, t₁)` its
/// stored row is certified over, its image as the loop's lift places it
/// ([`crate::Body::loop_lift`]), and whether the loop traverses it
/// FORWARD (the `he_plus` side, so the span runs `t₀ → t₁`). `None` for
/// a half-edge of a loop with no lift. The step holds the row's span and
/// not the row, so the fold has no certificate to read.
pub(crate) type WindowStep<T> = Option<((T, T), geom_brep::Pcurve<T>, bool)>;

/// One LOOP, as the window walk reads it: its half-edges' steps, and
/// how many whole turns of `u` its stored lift winds
/// ([`crate::pcurves::Lift::winding`]), signed along its walk. `None`
/// for a loop with no lift to read, and for one that winds `v` or ends
/// on a sphere's twin sheet. A loop that winds zero turns closes in the
/// chart.
#[derive(Clone)]
pub(crate) struct WindowLoop<T: Real> {
    pub(crate) steps: Vec<WindowStep<T>>,
    pub(crate) turns: Option<i32>,
}

impl<T: Real> WindowLoop<T> {
    /// Whether the loop closes in the chart.
    fn closes(&self) -> bool {
        self.turns == Some(0)
    }
}

/// **A periodic face's chart window, from its boundary's stored
/// certified pcurves — one fold of its loops' lift, for every lane.**
///
/// The caller hands over its own arena traversal as loops of
/// [`WindowStep`]s and nothing else. The face cover's sphere, torus and
/// spindle arms and the embedding walk's sphere, torus, sheet, cylinder
/// and cone windows enter through [`bounded_chart_window`]; the test rows
/// enter through `window_over`.
///
/// # Why the window is a superset of the face's chart region
///
/// Where the face is the region its loops' chart images bound, in the
/// lift the pcurve mint certified closed, it lies inside the bounding
/// rectangle of its own boundary.
///
/// **That argument needs the boundary to SAY which side is material,
/// and three guards are what make it hold**:
///
/// - **The face must lie on its outer loop's bounded side.** One loop
///   that closes in the chart is the boundary of two regions of the
///   carrier, the one it bounds in the chart and its complement, and the
///   hull holds only the first. The door reads the loop's signed chart
///   area, enclosed over its curved images, against the face's sense
///   ([`is_bounded_side`]), and gives the complement no rectangle.
///   Folding loops without that reading, as a construction row does, is
///   sound only on a face known to be the bounded side.
/// - **A ring is not folded.** Two loops can be pinned on different
///   branches, and their hull is then a rectangle neither bounds. A face
///   on its outer loop's bounded side lies in the disc that loop bounds
///   whatever rings it has, so the door hands the outer loop alone.
/// - **A loop whose walk WRAPS a channel gets no rectangle.** A loop of
///   lone full circles closes by going once round a channel rather
///   than by returning to where it started, and the two complementary
///   annuli it can denote have the SAME pcurves and the same hull,
///   so the hull cannot contain both. Where the carrier's latitudes end
///   at poles or apexes, the turns say which side the face is on, and it
///   reads its latitudes ([`latitude_window`]).
///
/// The wrap test is the loop's winding, read off its lift
/// ([`crate::pcurves::Lift::winding`]): the joint elements
/// composed once around are the identity exactly when the loop returns
/// to its entry point, an integer reading that needs no `Band` and no
/// `decide`.
///
/// # The slack, and the bound it holds under
///
/// The caller hands the fold an **allowance** `a` in METRES: a bound on
/// `sup |S(P(t)) − C(t)|` over every row the window reads, so the
/// carrier sits at most `a` off the chart image's surface points. The
/// fold reads no certificate, and each caller says which bound it hands
/// ([`RowAllowance`]). The boundary point `C(t)` pulls back
/// through its nearest point `q` of the surface, no farther from it
/// than `S(P(t))` is, so `q` and `S(P(t))` are two surface points at
/// most `2a` apart.
///
/// Two surface points are at least their CHORD apart in each channel
/// the window reads, on the circle that channel turns a point along: a
/// chord of angle `δ` on a circle of radius `ρ` is `2ρ·sin(δ/2)` long
/// (`δ ≤ π`, the angle taken modulo a turn), and a chord is at least
/// `(2/π)` of its arc, so `δ ≤ π·a/ρ` ([`chord_slack`]) at any
/// allowance. The arc length alone, `ρ·δ`, would claim `2a/ρ`,
/// which is short of the chord's `2·asin(a/ρ)`. Each carrier
/// names its circles ([`ChartChannels::of`]):
///
/// - a ring torus: `v` on the meridian circle, `ρ = r`; `u` about the
///   axis, where the tube's nearest approach to it bounds the circle,
///   `ρ = R − r`;
/// - a spindle sheet: `v` on its meridian circle, `ρ = r`;
/// - a cylinder: `u` about the axis, where both points lie on circles
///   of the one radius, `ρ = r`;
/// - a sphere: `v` on the meridian circle, `ρ = r`, and `u` on a
///   parallel, whose radius `r·cos v` falls to zero at a pole, so its
///   `u` takes the section below;
/// - a cone: `u` about the axis, whose circle falls to zero at the apex,
///   so its `u` takes its own section below.
///
/// **The guard, one way for every channel**: [`chord_slack`] refuses an
/// allowance past `ρ/2`, and the face keeps its whole tube, sheet or
/// turn. The bound above holds at any allowance, so the guard is not
/// what makes a window sound; it is what keeps every channel's slack
/// under a quarter turn a side, where a window still says something
/// about the face, and it refuses a radius that is not positive (a
/// torus whose `R − r` is not a ring), whose slack would be no bound.
/// The period test the walk's window applies after (clearance's
/// `within_turn`) is then only about the span, and never the guard a
/// channel rests on.
///
/// # A sphere
///
/// `v` is the meridian channel above, clamped to the canonical sheet
/// `[−π/2, π/2]` every face lies on. Its window holds the face: the
/// latitude is `asin` of `(p − c)·k / r`, an affine function of
/// position, so over the face it peaks on the boundary or at a pole,
/// and the window ends `v` at each pole it reaches
/// ([`ChartWindow::poles`]).
///
/// `u` is read on a floor `ρ₀ > 0` ([`Self::pole_floor`]). A pole is
/// *reached* at an end of the `v` window unless `r·cos v − 2a − ρ₀` is
/// decided positive there. With no end reached, every point of the
/// window's `v` stands at least `ρ₀ + 2a` off the axis, since `cos` on the
/// sheet is least at the end farther from the equator.
///
/// - **No pole reached.** Each boundary point's pullback `q` lies in
///   the `v` window, so at least `ρ = r·cos v` off the axis at the end
///   farther from the equator, and its image `S(P(t))`, `2a` from it, at
///   least `ρ − 2a`, which is past the floor. Projected on the equator's
///   plane, two points `2a` apart at radii of at least `ρ − 2a` are at
///   most `δ ≤ π·a/(ρ − 2a)` apart in `u` (the chord argument above on the
///   smaller circle). The face lies inside its boundary's pullback, as on
///   the other carriers.
/// - **A pole reached.** Within `ρ₀ + 2a` of the axis on the side of each
///   reached pole is a **cap** (`cap`). A boundary point whose pullback
///   lies off the caps pulls back within `π·a/ρ₀` of its image's `u`, as
///   above, so no pullback off the caps lies outside the strip
///   `U = [u_lo − π·a/ρ₀, u_hi + π·a/ρ₀]`. Off the caps and outside `U`
///   the sphere is one connected piece (`U` is less than a turn), which
///   holds no boundary point, and lies on one side of the boundary. That
///   side is not the face's: carry the images `S(P(t))` to their
///   pullbacks along the short arcs between them. Off the caps an arc
///   stays in `U`, so nothing crosses the piece, and it stays on the side
///   of the boundary it is on of the images' loop. That loop lies in the
///   chart rectangle the images span, and the face is the side it bounds
///   there, so the piece, past the rectangle in `u`, is off it. So **the
///   window `U` by `v`, with the caps, holds the face**.
///
///   A point of a cap is within the chord from the pole to the cap's rim,
///   `2r·sin(θ₀/2) ≤ r·θ₀ ≤ (π/2)·r·sin θ₀ = (π/2)·(ρ₀ + 2a)` with `θ₀`
///   the rim's colatitude, of the pole: the **cap outset**
///   ([`Azimuth::outset`]). A cell whose `v` reaches a pole holds the
///   pole in its image, so a reader that widens every such cell's
///   enclosure by the outset holds the caps too. One that hulls the caps
///   in ([`window_cover`]) needs no outset.
///
/// The caps are the only widening the window asks of its reader, and no
/// other carrier has any.
///
/// # A cone
///
/// `u` is read where the boundary's images keep to one nappe and off the
/// apex, and nowhere else. With `n` the least slant from the apex over
/// them, positive, every image `S(P(t))` stands `n·sin α` or more off the
/// axis. Its pullback `q` is `2a` or less from it. The cone is asked for the
/// radius at an image ([`geom::Cone::radius_along`]), since `v` is measured
/// from where the cone is held, which need not be the apex.
///
/// - **One nappe.** The ruling of the other nappe that comes nearest a
///   ruling makes the angle `π − 2α` with it, so a point `n` along one
///   nappe from the apex stands `n·sin 2α` or more off the other. Where
///   `n·sin 2α > 2a` is decided, `q` is on its image's own nappe,
///   where the azimuth is the chart's `u`. On the mirror one it would be
///   `u + π`. This asks more than the radius does only on a flat cone: a
///   radius that passes has `n·sin α ≥ 4a`, and so `n·sin 2α ≥ 8a·cos α`,
///   past `2a` wherever `cos α > 1/4`, `α` under about 75.5°.
/// - **A radius for both.** `q` stands `ρ = n·sin α − 2a` or more off the
///   axis, and so does its image. Projected on a plane square to the axis
///   they are `2a` or less apart at radii of `ρ` or more, so
///   `δ ≤ π·a/ρ` in `u`, the chord argument above on the smaller circle.
///   [`chord_slack`] refuses a `ρ` that is not positive.
///
/// One nappe less its apex is an annulus, as a cylinder is, and the images'
/// loop bounds a disc of it that holds no apex. So the face lies inside its
/// boundary's pullback, as on the cylinder. A loop that touches the apex or
/// crosses it, one so near that a guard refuses, and a loop about it (which
/// winds) leave the face its whole turn.
///
/// `v` is affine in position and bounded by the boundary's own enclosure,
/// as a cylinder's is.
///
/// # A whole turn
///
/// A channel whose widened span reaches a whole turn holds the face on
/// any one turn, since every angle has a value in each: it gets no
/// slack, and is the turn starting inside the widest gap
/// between the face's stored lines on that channel ([`turn_window`]),
/// so that no line sits at the window's end, where a walk's grid would
/// leave it a rounding inside the cells along that end at every depth.
pub(crate) struct PeriodicChartWindow<T: Real> {
    u: Option<(T, T)>,
    v: Option<(T, T)>,
    loops: usize,
    ok: bool,
    /// The values, in `f64`, of the coordinate lines the steps' images
    /// lie on, per channel `[u, v]`.
    lines: [Vec<f64>; 2],
}

/// A value that is not a bounded number for every value it stands for
/// ([`Real::is_bounded`]): poison, `±∞`, or an enclosure reaching
/// either. The window ends are tested with this rather than with
/// [`Real::is_poison`] alone, which an infinity walks straight past.
fn not_finite<T: Real>(x: T) -> bool {
    !x.is_bounded()
}

impl<T: SpanLocate> PeriodicChartWindow<T> {
    /// An empty accumulator.
    pub(crate) fn new() -> Self {
        Self {
            u: None,
            v: None,
            loops: 0,
            ok: true,
            lines: [Vec::new(), Vec::new()],
        }
    }

    /// Open a loop. A second loop abandons the window: one loop's images
    /// span the rectangle that holds the face (the type docs).
    pub(crate) fn open_loop(&mut self) {
        self.loops += 1;
        if self.loops > 1 {
            self.ok = false;
        }
    }

    /// One half-edge of the open loop: the window its image spans
    /// ([`StepRead::spanned`]), and the coordinate lines it runs along.
    fn step(&mut self, step: StepRead<'_, T>) {
        let b = step.spanned();
        let (u, v) = ((b.u_min, b.u_max), (b.v_min, b.v_max));
        for (lines, (lo, hi)) in self.lines.iter_mut().zip([u, v]) {
            if let (Some(a), Some(b)) = (
                lo.structure_ends().map(geom_core::Ends::pair),
                hi.structure_ends().map(geom_core::Ends::pair),
            ) && a == b
            {
                lines.push(geom::mid_param(a.0, a.1));
            }
        }
        self.u = Some(self.u.map_or(u, |a| hull_of(a, u)));
        self.v = Some(self.v.map_or(v, |a| hull_of(a, v)));
    }

    /// Close the open loop: it must return to where it entered the
    /// chart rather than wrap a channel (the type docs).
    pub(crate) fn close_loop(&mut self, closes: bool) {
        if !closes {
            self.ok = false;
        }
    }

    /// Abandon the window outright — the caller's own arm for a loop
    /// it cannot read at all (a lone vertex carries no chart image).
    pub(crate) fn abandon(&mut self) {
        self.ok = false;
    }

    /// **The window, widened by its slack**, in each channel its
    /// carrier reads ([`ChartChannels`]): the type docs' superset
    /// argument, with the chord slack of `allowance` (metres, the type
    /// docs) on that channel's circle, or the channel's whole turn
    /// where that reaches one (the type docs, "a whole turn"). `None`
    /// whenever a guard fired, in any channel read, and the reader then
    /// keeps the whole tube, sheet or turn: a window widens, never
    /// narrows. A channel the carrier does not read is `None` in the
    /// result; a turn of `u` on a spindle sheet moves an apex by
    /// nothing, and a cylinder's `v` is affine, bounded by the
    /// boundary's own enclosure.
    pub(crate) fn finish(
        self,
        channels: ChartChannels<T>,
        allowance: RowAllowance<T>,
    ) -> Option<ChartWindow<T>> {
        if !self.ok {
            return None;
        }
        let allowance = allowance.metres();
        if let (Some(_), Some(end)) = (channels.u, channels.ends) {
            return self.sphere(channels.v?, end, allowance);
        }
        if let Some(cone) = channels.cone {
            return self.cone(&cone, allowance);
        }
        let read = |span: Option<(T, T)>, radius: Option<T>, lines: &[f64]| match radius {
            None => Some(None),
            Some(radius) => {
                let ends = widened(span?, chord_slack(allowance, radius)?)?;
                Some(Some(TurnWindow::of(ends, lines)))
            }
        };
        let [u_lines, v_lines] = &self.lines;
        Some(ChartWindow {
            u: read(self.u, channels.u, u_lines)?.map(|turn| Azimuth { turn, cap: None }),
            v: read(self.v, channels.v, v_lines)?,
            poles: [false; 2],
        })
    }

    /// **A sphere face's window** ([`Self::finish`], the type docs' "a
    /// sphere"), read at the allowance `a` in metres on a sphere of
    /// radius `r`.
    ///
    /// The walk puts a sphere's whole turn on its canonical turn, and the
    /// cover's zone turns with any, so a whole turn's start is read by
    /// neither.
    fn sphere(self, r: T, end: T, a: T) -> Option<ChartWindow<T>> {
        let (lo, hi) = on_sheet(self.v?, end, chord_slack(a, r)?)?;
        let floor = Self::pole_floor(r, a);
        // `ρ₀ + 2a`: the radius off the axis past which a boundary point's
        // image stands at least `ρ₀` off it, and the cap's colatitude's
        // sine times `r`.
        let reach = floor + a * T::from_f64(2.0);
        // Whether every point of the window's `v` up to an end stands at
        // least `reach` off the axis: `cos` on `[−π/2, π/2]` is least at
        // the end farthest from the equator, so the end alone answers.
        let clear = |end: T| (r * end.cos() - reach).structure_positive();
        let poles = [!clear(lo), !clear(hi)];
        // Off both poles the whole window stands at least this far off
        // the axis, past the floor, less the `2a` an image may stand
        // nearer than its pullback.
        let (radius, cap) = if poles == [false; 2] {
            let nearest = (r * lo.cos()).min(r * hi.cos()) - a * T::from_f64(2.0);
            (nearest, None)
        } else {
            (floor, Some(reach))
        };
        let turn = TurnWindow::of(widened(self.u?, chord_slack(a, radius)?)?, &self.lines[0]);
        Some(ChartWindow {
            u: Some(Azimuth {
                turn,
                // A whole turn holds every azimuth, the caps' with them.
                cap: cap.filter(|_| matches!(turn, TurnWindow::Part(_))),
            }),
            v: Some(latitudes((lo, hi), end, poles)),
            poles,
        })
    }

    /// **A cone face's window** ([`Self::finish`], the type docs' "a cone"),
    /// read at the allowance `a` in metres. `None` where the images are not
    /// decided to one side of the apex, and where either guard refuses.
    fn cone(self, cone: &geom::Cone<T>, a: T) -> Option<ChartWindow<T>> {
        let (lo, hi) = self.v?;
        // The images' distance off the axis, signed by the nappe: it grows
        // with `v`, wherever on the axis the cone is held.
        let (lo, hi) = (cone.radius_along(lo), cone.radius_along(hi));
        let nearest = if lo.structure_positive() {
            lo
        } else if (T::zero() - hi).structure_positive() {
            T::zero() - hi
        } else {
            return None;
        };
        let two = T::from_f64(2.0);
        let cos = cone.slope().cos();
        // At a radius `ρ` the slant from the apex is `ρ/sin α`, so the nappes'
        // guard `n·sin 2α > 2a` is `ρ·cos α > a`.
        if !(nearest * cos - a).structure_positive() {
            return None;
        }
        let radius = nearest - a * two;
        let ends = widened(self.u?, chord_slack(a, radius)?)?;
        Some(ChartWindow {
            u: Some(Azimuth {
                turn: TurnWindow::of(ends, &self.lines[0]),
                cap: None,
            }),
            v: None,
            poles: [false; 2],
        })
    }

    /// **The radius a sphere's `u` is read on near a pole**,
    /// `ρ₀ = √(π·a·r) + r·10⁻¹²`: the root term balances the slack's
    /// reach, `r·π·a/ρ₀`, against the cap's, about `ρ₀`, and the second
    /// keeps `ρ₀` positive at no allowance. A choice, not a bound: the
    /// argument holds at any positive `ρ₀` the guards admit.
    fn pole_floor(r: T, a: T) -> T {
        (T::from_f64(core::f64::consts::PI) * a * r).sqrt() + r * T::from_f64(1e-12)
    }
}

/// **The channels of a periodic chart a carrier's window reads**, each
/// as the radius of the circle a point moves on as that channel turns
/// (the [`PeriodicChartWindow`] docs, "the slack"); `None` for a
/// channel it does not read.
#[derive(Clone, Copy, Debug)]
pub(crate) struct ChartChannels<T: Real> {
    pub(crate) u: Option<T>,
    pub(crate) v: Option<T>,
    /// The latitude, above and below `v = 0`, at which `u`'s circle falls
    /// to a point: a sphere's poles, a spindle sheet's apexes. `None` on
    /// a carrier whose `u` circle never does. Where `u` is read too (a
    /// sphere's), its radius here is the circle's largest, the equator's,
    /// and the window reads `u` on a floor near the poles
    /// ([`PeriodicChartWindow`], "a sphere").
    pub(crate) ends: Option<T>,
    /// The carrier itself, where it is a cone. `u` is then read on a
    /// circle that the boundary's own slants give, and
    /// [`ChartChannels::u`], a radius for every place of the carrier, is
    /// `None`: a cone has none ([`PeriodicChartWindow`], "a cone").
    pub(crate) cone: Option<geom::Cone<T>>,
}

impl<T: Real> ChartChannels<T> {
    /// A ring torus's: `u` at the tube's nearest approach to the axis,
    /// `R − r`, and `v` on the meridian circle, `r`.
    pub(crate) fn ring(major: T, minor: T) -> Self {
        Self {
            u: Some(major - minor),
            v: Some(minor),
            ends: None,
            cone: None,
        }
    }

    /// **The one carrier match of the window**: the channels a face's
    /// carrier reads, `None` for a carrier with no periodic chart window.
    pub(crate) fn of(surface: &Surface<T>) -> Option<Self> {
        match *surface {
            Surface::Torus { ring, .. } => {
                Some(Self::ring(ring.major_radius(), ring.minor_radius()))
            }
            Surface::Spindle { sheet, .. } => Some(Self {
                u: None,
                v: Some(sheet.minor_radius()),
                ends: Some(geom::sheet_apex(sheet.major_radius(), sheet.minor_radius()).v),
                cone: None,
            }),
            Surface::Cylinder { radius, .. } => Some(Self {
                u: Some(radius.get()),
                v: None,
                ends: None,
                cone: None,
            }),
            Surface::Cone(cone) => Some(Self {
                u: None,
                v: None,
                ends: None,
                cone: Some(cone),
            }),
            Surface::Sphere { radius, .. } => Some(Self {
                u: Some(radius.get()),
                v: Some(radius.get()),
                ends: Some(quarter()),
                cone: None,
            }),
            // Read on the sphere of its lesser radius `m`, which the spheroid
            // is a stretch of by at least one either way: two points `d` apart
            // on it are at most `d` apart there, so an allowance is no larger,
            // and the chart is the same. A cap's radius is the sphere's too.
            Surface::Spheroid { radii, .. } => Some(Self {
                u: Some(radii.least()),
                v: Some(radii.least()),
                ends: Some(quarter()),
                cone: None,
            }),
            // A miss of `d` turns `u` by no more than the round wall's
            // `2·asin(d·(a/b)/2a)`, which is the circle's of radius `b`.
            Surface::EllipticCylinder { section, .. } => Some(Self {
                u: Some(section.least()),
                v: None,
                ends: None,
                cone: None,
            }),
            Surface::Plane { .. } | Surface::Nurbs(_) | Surface::Approx(_) => None,
        }
    }
}

/// **A periodic face's chart window, per channel**: `None` in a channel
/// its carrier does not read ([`ChartChannels`]).
#[derive(Clone, Copy, Debug)]
pub(crate) struct ChartWindow<T> {
    pub(crate) u: Option<Azimuth<T>>,
    pub(crate) v: Option<TurnWindow<T>>,
    /// The poles or apexes the window reaches, `[south, north]`, and `v`
    /// ends at each ([`latitudes`]): a pole the face holds, and one the
    /// slack does not keep it off. `false` on a carrier with none.
    pub(crate) poles: [bool; 2],
}

/// **The window's azimuth, and what the face may hold off it.**
#[derive(Clone, Copy, Debug)]
pub(crate) struct Azimuth<T> {
    pub(crate) turn: TurnWindow<T>,
    /// **The caps' radius**, in metres: within this of the axis, on the
    /// side of each pole the window reaches ([`ChartWindow::poles`]), the
    /// face may hold points whose `u` lies outside `turn`
    /// ([`PeriodicChartWindow`], "a sphere"), so `turn` holds the face
    /// only with those caps. `Some` only on a sphere face whose window
    /// reaches a pole and reads part of the turn.
    pub(crate) cap: Option<T>,
}

impl<T: Real> Azimuth<T> {
    /// **The cap outset**, in metres: how far a cell whose `v` reaches a
    /// pole in [`ChartWindow::poles`] must have its enclosure widened for
    /// the window to hold the face: a bound on the chord from the pole to
    /// the caps' rim ([`PeriodicChartWindow`], "a sphere").
    pub(crate) fn outset(&self) -> Option<T> {
        self.cap.map(|radius| quarter::<T>() * radius)
    }
}

/// **A periodic channel's window, and whether it is the whole channel**,
/// the one place that is asked ([`Self::of`]).
#[derive(Clone, Copy, Debug)]
pub(crate) enum TurnWindow<T> {
    /// Less than a turn.
    Part(ParamWindow<T>),
    /// One turn, which holds every angle, from the start [`turn_window`]
    /// chooses.
    Whole(ParamWindow<T>),
}

impl<T: SpanLocate> TurnWindow<T> {
    /// The window between two widened ends: the whole turn where their
    /// span reaches one or has no bracket to say
    /// ([`PeriodicChartWindow`], "a whole turn"), started off the stored
    /// `lines`.
    fn of((lo, hi): (T, T), lines: &[f64]) -> Self {
        let turn = (hi - lo)
            .structure_ends()
            .is_none_or(|width| width.hi() >= crate::injective::TURN);
        if turn {
            Self::whole(lines)
        } else {
            Self::Part(ParamWindow::new(lo, hi))
        }
    }
}

impl<T: Real> TurnWindow<T> {
    /// The whole turn off the stored `lines` ([`turn_window`]). Where it
    /// starts is a place: a window a turn wide holds every angle from any.
    fn whole(lines: &[f64]) -> Self {
        let (lo, hi) = turn_window(lines);
        Self::Whole(ParamWindow::new(T::from_place(lo), T::from_place(hi)))
    }
}

impl<T> TurnWindow<T> {
    /// The window's two ends, a whole turn's or not.
    pub(crate) fn window(self) -> ParamWindow<T> {
        match self {
            Self::Part(window) | Self::Whole(window) => window,
        }
    }
}

/// The latitudes `(lo, hi)` on the sheet `[−end, end]`, run out to each
/// pole or apex `reached`: past the span's end there the face may hold
/// points up to the pole.
fn latitudes<T: Real>((lo, hi): (T, T), end: T, reached: [bool; 2]) -> TurnWindow<T> {
    let [south, north] = reached;
    TurnWindow::Part(ParamWindow::new(
        if south { T::zero() - end } else { lo },
        if north { end } else { hi },
    ))
}

/// A quarter turn, `π/2`.
fn quarter<T: Real>() -> T {
    T::from_f64(core::f64::consts::FRAC_PI_2)
}

/// A latitude hull `(lo, hi)` widened by `slack` a side and clamped to
/// the canonical sheet `[−end, end]`. `None` for a hull that runs off
/// that sheet by more than its slack (a boundary carried over a pole,
/// whose clamped hull would not hold its latitudes: no minted row, only a
/// stored record at fault), and where an end is
/// not a bounded number.
fn on_sheet<T: SpanLocate>((lo, hi): (T, T), end: T, slack: T) -> Option<(T, T)> {
    let room = end + slack + T::from_f64(1e-12);
    if (hi - room).structure_positive() || (T::zero() - lo - room).structure_positive() {
        return None;
    }
    let (lo, hi) = widened((lo, hi), slack)?;
    Some((lo.max(T::zero() - end), hi.min(end)))
}

/// **A periodic channel's whole-turn window**: one turn from inside
/// ([`crate::injective::start_in_gap`]) the widest gap, round the turn, between the stored `lines` on it,
/// or from `0` where there are none (the [`PeriodicChartWindow`] docs,
/// "a whole turn"), a turn's enclosure wide
/// ([`crate::injective::turn_from`]). Where the hull falls a rounding
/// short of a turn, the gap the face leaves is between the hull's ends,
/// which may be no gap between lines; a line can then sit near the
/// window's end, which costs cells, not points.
fn turn_window(lines: &[f64]) -> (f64, f64) {
    use crate::injective::{TURN, start_in_gap, turn_from};
    let mut at: Vec<f64> = lines.iter().map(|x| x.rem_euclid(TURN)).collect();
    at.sort_by(f64::total_cmp);
    let from = match (at.first(), at.last()) {
        (Some(&first), Some(&last)) => {
            let mut widest = (first + TURN - last, first + TURN);
            for pair in at.windows(2) {
                if pair[1] - pair[0] > widest.0 {
                    widest = (pair[1] - pair[0], pair[1]);
                }
            }
            start_in_gap(widest.0, widest.1).rem_euclid(TURN)
        }
        _ => 0.0,
    };
    turn_from(from)
}

/// `(lo, hi)` widened by `slack` on each end, `None` where an end is not
/// a bounded number.
fn widened<T: Real>((lo, hi): (T, T), slack: T) -> Option<(T, T)> {
    let w = (lo - slack, hi + slack);
    (!(not_finite(w.0) || not_finite(w.1))).then_some(w)
}

/// **The chord slack**: how far in angle a point of a circle of radius
/// `radius` can move while staying within `2·allowance` of where it was
/// — `π·allowance/radius` — or `None` past the guard, an allowance above
/// `radius/2` ([`PeriodicChartWindow`], "the slack").
///
/// `allowance` is in metres and `radius` a length, so the guard is a
/// comparison of lengths and reads no angle.
///
/// Its one spelling is [`geom_brep::chord_slack()`], which the face–face
/// shared run reads too (its windows' allowance), so the two cannot drift.
pub(crate) fn chord_slack<T: Real>(allowance: T, radius: T) -> Option<T> {
    geom_brep::chord_slack(allowance, radius)
}

/// A face's loops ([`face_window_steps`]), where every one closes in the
/// chart and none is a lone vertex.
pub(crate) fn closed_loops<T: Decide>(body: &Body<T>, face: FaceKey) -> Option<Vec<WindowLoop<T>>> {
    let loops = face_window_steps(body, face);
    (loops.iter())
        .all(|lp| lp.closes() && !lp.steps.is_empty())
        .then_some(loops)
}

/// **The face's loops, as [`WindowLoop`]s**, read a loop at a time
/// through [`FaceView::boundary_by_loop`]: the steps every periodic
/// face's window ([`bounded_chart_window`]) and [`chart_boundary`] read.
///
/// A lone-vertex loop yields an EMPTY loop, which [`periodic_chart_window`]
/// abandons the window on: it carries no chart image.
///
/// # Panics
///
/// Where `face`, which every caller resolved in `body`, or a record on
/// the walk from it does not resolve, or a loop walk does not close
/// (D2 row 4), and where an edge does not claim the half-edge its loop
/// names. The bodies are at rest (the census's) or the boolean's
/// working copies, whose links hold by
/// [`crate::live::OPERATORS_KEEP_LINKS`].
pub(crate) fn face_window_steps<T: Decide>(body: &Body<T>, face: FaceKey) -> Vec<WindowLoop<T>> {
    body.proven_face(face)
        .boundary_by_loop()
        .map(|(lk, members, _)| {
            let cycle: Vec<(HalfEdgeKey, &Edge)> = members
                .into_iter()
                .filter_map(|member| match member {
                    BoundaryMember::Edge { he, edge, .. } => Some((he, edge.record())),
                    BoundaryMember::Isolated { .. } => None,
                })
                .collect();
            // The window's allowance bounds the STORED rows' images
            // ([`RowAllowance`]), so the lift read is the stored
            // one: a lift decided at the band, as the cone arm's
            // ([`cone_hull_may_miss_apex`]), has no row the allowance is of. A
            // loop with a gap in its rows has no lift (`LiftGap`, the
            // read's one refusal), and says so in its steps: every one is
            // `None`, which abandons the window: the face reads its
            // whole carrier or turn.
            let lift = crate::pcurves::Lift::read(body, lk).ok();
            let turns = lift
                .as_ref()
                .and_then(crate::pcurves::Lift::winding)
                .map(|w| w.deck)
                .filter(|deck| deck.v == 0 && !deck.twin)
                .map(|deck| deck.u);
            let mut lifted: slotmap::SecondaryMap<HalfEdgeKey, geom_brep::Pcurve<T>> =
                slotmap::SecondaryMap::new();
            // A fit read beside its deck element has no image placed on
            // the sheet: its step is `None`, which abandons the window. That
            // is the conservative side, not a dropped charge: with no window
            // the carrier is read whole, so the fit costs reach and no
            // verdict. A fit on the sheet it is stored on is placed and
            // keeps its step, its allowance the row's own (`RowAllowance`).
            for row in lift.into_iter().flatten() {
                if let geom_brep::LiftedImage::Placed(image) = row.image {
                    lifted.insert(row.half_edge, image);
                }
            }
            let steps = cycle
                .into_iter()
                .map(|(he, edge)| {
                    let image = lifted.remove(he);
                    let Some(claim) = edge.claim(he) else {
                        unreachable!(
                            "{} names {} on its loop, and its edge does not claim it",
                            EntityId::Face(face),
                            EntityId::HalfEdge(he)
                        )
                    };
                    body.pcurve(he)
                        .zip(image)
                        .map(|(c, image)| (c.params(), image, claim.plus))
                })
                .collect();
            WindowLoop { steps, turns }
        })
        .collect()
}

/// **Whether a face lies on its outer loop's bounded side**: the loop
/// closes in the chart, and the face is the side of it that the loop
/// bounds there, which the window's superset argument needs
/// ([`PeriodicChartWindow`]). Such a loop also bounds its complement, and
/// the hull of its images holds only the bounded side. Material lies to
/// the left of the loop seen from the face's normal, so the face is on
/// the bounded side exactly where the loop's signed chart area has the
/// sign of its sense (positive with the chart normal, negative against
/// it). The face is read, never presumed: a face whose loop encodes its
/// complement (a cylinder wall on the unbounded side of its loop, say)
/// answers `false`. The face's rings take nothing from the answer: they
/// only cut the face out of that side.
///
/// The area is enclosed, never estimated ([`area_sense`]), and its sign is
/// read band-free. `false` for a loop that does not close, a sign not
/// decided, and a face on the complement's side: each leaves the face its
/// latitudes at best ([`bounded_chart_window`]), which is only looser.
///
/// On a ring torus a face on the other side is what is left outside its
/// loop, which `geom_brep::props::is_rest_of_torus` decides off the closed
/// form, and says why there are two readings.
///
/// The loop comes back as [`area_sense`] cut it.
fn is_bounded_side<'a, T: Decide>(
    body: &Body<T>,
    face: FaceKey,
    outer: LoopRead<'a, T>,
) -> (bool, Vec<LoopRead<'a, T>>) {
    if outer.turns != Some(0) {
        return (false, vec![outer]);
    }
    let (sense, outer) = area_sense(vec![outer]);
    (sense == Some(body.proven_face(face).sense()), outer)
}

/// The `k`th of `n` equal cuts of the span `(t0, t1)`, its ends the span's
/// own, so consecutive pieces meet.
fn piece_cut<T: Real>((t0, t1): (T, T), k: u32, n: u32) -> T {
    if k == 0 {
        t0
    } else if k == n {
        t1
    } else {
        t0 + (t1 - t0) * T::integer(k) / T::integer(n)
    }
}

/// **A face's boundary in its chart, as its first exit from a locus
/// reads it** (`geom_brep::FaceRun::of_chart`), across the locus in
/// `across_u` (`u` across, `v` along: a cylinder's ruling) or not (`v`
/// across, `u` along: a parallel of a surface of revolution). Every
/// step's image is boxed over its span (`geom_brep::Pcurve::chart_box`,
/// conservative) on the loops' stored lift, so a channel that crosses the
/// seam is unwrapped; `of_chart` reads a seam's two sides as one place of
/// the turn the sheet runs on across. It does not ask the loops to be
/// iso-lines, so a cut piece and an elliptical rim read too.
///
/// Where the face stands along the locus is its boundary's hull there
/// (`geom_brep::AlongDomain::Hull`) for a cylinder's face, which its
/// boundary bounds along its axis, and for a face that is its one loop's
/// bounded side ([`is_bounded_side`]); otherwise, a face whose loops
/// wind or one that may be its loop's complement, anywhere round the
/// turn. Material lies to the left of a step seen from the face's normal,
/// so under the face's sense it lies toward increasing `v` from a step
/// travelling toward increasing `u`, and toward decreasing `u` from one
/// travelling toward increasing `v`.
///
/// Each step's two ends, and each piece's, are read at the image's own
/// end points, the places along the locus the curve between them stands
/// over (the run's cover reads these, never the box along). Each step is
/// also boxed in [`PIECES`] equal pieces of its span, which
/// say where along the locus it crosses it, and `locus_runs` are the
/// locus's runs along it, each by its two ends, where it has ends
/// (`geom_brep::FaceRun::of_chart` reads a step meeting the locus only
/// at a run's end away from that end).
///
/// `None` where a boundary step has no chart image to box, or the face
/// has no step.
///
/// This is not [`bounded_chart_window`]: that window is a superset of the
/// face's whole chart region, which the cover's cells are read inside and
/// which refuses on any face it cannot show to be its loop's bounded
/// side; this reads how far the face runs from one locus before it first
/// crosses its boundary, which reads every face, the side it holds read
/// from its own steps.
pub(crate) fn chart_boundary<T: Decide>(
    body: &Body<T>,
    face: FaceKey,
    across_u: bool,
    (along_tol, locus_runs): (T, Vec<(T, T)>),
) -> Option<geom_brep::ChartBoundary<T>> {
    let view = body.proven_face(face);
    let loops = face_window_steps(body, face);
    // Each step's edge, named by its place among the face's edges: in the
    // order `face_window_steps` reads the loops' members.
    let mut names: Vec<EdgeKey> = Vec::new();
    let edges: Vec<Vec<usize>> = view
        .boundary_by_loop()
        .map(|(_, members, _)| {
            members
                .into_iter()
                .filter_map(|member| match member {
                    BoundaryMember::Edge { half, .. } => Some(half.edge),
                    BoundaryMember::Isolated { .. } => None,
                })
                .map(|e| {
                    names.iter().position(|&n| n == e).unwrap_or_else(|| {
                        names.push(e);
                        names.len() - 1
                    })
                })
                .collect()
        })
        .collect();
    let mut read = Vec::with_capacity(loops.len());
    let mut winds = false;
    // Both read the loops' edge members in one order, so each loop's
    // steps and edges are one list: a mismatch is a defect, not a step to
    // drop.
    assert!(
        loops.len() == edges.len()
            && loops
                .iter()
                .zip(&edges)
                .all(|(lp, e)| lp.steps.len() == e.len()),
        "{}'s window steps and its edges are read off one list of members",
        EntityId::Face(face)
    );
    for (lp, edges) in loops.iter().zip(&edges) {
        let mut steps = Vec::with_capacity(lp.steps.len());
        for (step, &edge) in lp.steps.iter().zip(edges) {
            let ((t0, t1), image, forward) = step.as_ref()?;
            let b = image.chart_box(*t0, *t1);
            let (u, v) = ((b.u_min, b.u_max), (b.v_min, b.v_max));
            // A place's coordinate along the locus, and a span's two ends'
            // places in the loop's order: the image's own end points.
            let along_of = |p: geom_core::Point2<T>| if across_u { p.y } else { p.x };
            let ends = |(s0, s1): (T, T)| {
                geom_brep::loop_ends(
                    (along_of(image.eval(s0)), along_of(image.eval(s1))),
                    *forward,
                )
            };
            let (across, along_box) = if across_u { (u, v) } else { (v, u) };
            // The step's pieces, where along the locus it crosses it.
            let pieces = (0..PIECES)
                .map(|i| {
                    // The span's own ends at its first and last cut, so the
                    // pieces' ends meet the step's.
                    let at = |k: u32| piece_cut((*t0, *t1), k, PIECES);
                    let b = image.chart_box(at(i), at(i + 1));
                    let (u, v) = ((b.u_min, b.u_max), (b.v_min, b.v_max));
                    let (across, along) = if across_u { (u, v) } else { (v, u) };
                    geom_brep::ChartPiece {
                        across,
                        along,
                        ends: ends((at(i), at(i + 1))),
                    }
                })
                .collect();
            steps.push(geom_brep::ChartStep {
                across,
                along: along_box,
                ends: ends((*t0, *t1)),
                pieces,
                edge: Some(edge),
            });
        }
        winds |= !lp.closes();
        read.push(steps);
    }
    if read.iter().all(Vec::is_empty) {
        return None;
    }
    let surface = view.surface().ok()?;
    let sense = view.sense();
    let along = if across_u
        || (!winds
            && matches!(loops.as_slice(), [only] if LoopRead::of(only)
            .is_some_and(|only| is_bounded_side(body, face, only).0)))
    {
        geom_brep::AlongDomain::Hull
    } else {
        geom_brep::AlongDomain::Turn
    };
    Some(geom_brep::ChartBoundary {
        loops: read,
        across_periodic: across_u || surface.kind() == geom::SurfaceKind::Torus,
        along,
        along_tol,
        left_is_plus: if across_u {
            (!sense).same_sense()
        } else {
            sense.same_sense()
        },
        locus_runs,
    })
}

/// How many equal pieces [`chart_boundary`] cuts a step into
/// ([`piece_cut`]), to read where along the locus each crosses it, and
/// [`StepRead::spanned`] an image it reads by its boxes.
// work-bound: unspendable — every piece is read, and how loose the reading is turns on how many
const PIECES: u32 = 16;

/// **A periodic face's chart window** ([`periodic_chart_window`]) on
/// the channels its carrier reads ([`ChartChannels::of`]), read off its
/// outer loop where the face is on that loop's bounded side
/// ([`is_bounded_side`]), and otherwise, on a sphere or a spindle sheet,
/// its latitudes alone ([`latitude_window`]).
/// The one door for a torus, which reads both channels, a spindle sheet
/// its `v`, a cylinder its `u`, a sphere both, its `u` on a floor
/// near its poles, and a cone its `u` off the apex. `None` for a face on
/// any other carrier and for every face a guard refuses, one whose loops
/// store no rows among them.
///
/// `allowance` bounds how far each stored row of the face's boundary
/// sits off its carrier ([`RowAllowance`]).
pub(crate) fn bounded_chart_window<T: Decide>(
    body: &Body<T>,
    face: FaceKey,
    allowance: RowAllowance<T>,
) -> Option<ChartWindow<T>> {
    let channels = ChartChannels::of(body.proven_face(face).surface().ok()?)?;
    let loops = face_window_steps(body, face);
    let (bounded, outer) = is_bounded_side(body, face, LoopRead::of(loops.first()?)?);
    if bounded {
        return periodic_chart_window(outer.into_iter().map(Some), channels, allowance);
    }
    if channels.ends.is_none() || loops.iter().all(WindowLoop::closes) {
        // Where every loop closes, the outer one's area is not shown
        // positive under the face's sense and the rings only take from it,
        // so the side the latitudes ask for ([`poles_held`]) is not read
        // either.
        return None;
    }
    let rings = loops.get(1..)?.iter().map(LoopRead::of);
    let loops = outer
        .into_iter()
        .map(Some)
        .chain(rings)
        .collect::<Option<Vec<_>>>()?;
    latitude_window(body, face, loops, channels, allowance)
}

/// **The normals of a face on a torus**, as the points of the unit sphere
/// about its frame's origin at the same chart points: its chart window's
/// patch of that sphere. The face is read where its stored rows put it
/// ([`RowAllowance::as_stored`]). `None` where it has no window.
pub(crate) fn torus_face_normals<T: Decide>(
    body: &Body<T>,
    face: FaceKey,
    frame: &geom::Frame<T>,
) -> Option<Cover<T>> {
    let window = bounded_chart_window(body, face, RowAllowance::as_stored())?;
    let (u, v) = (window.u?.turn.window(), window.v?.window());
    Cover::patch(frame, (T::zero(), T::one()), u, v)
}

/// **The span of the tube that a face of a torus is on**, the window that
/// [`torus_face_normals`] reads. `None` where it has none.
pub(crate) fn torus_face_span<T: Decide>(body: &Body<T>, face: FaceKey) -> Option<ParamWindow<T>> {
    let window = bounded_chart_window(body, face, RowAllowance::as_stored())?;
    Some(window.v?.window())
}

/// **A face's latitude window**, on a carrier whose latitudes end at two
/// poles or apexes ([`ChartChannels::ends`]), for a face its outer loop
/// does not bound in the chart: a cap or a zone whose loops wind, on one
/// loop or on several. Its `u` is the whole turn.
///
/// The face's boundary lies in the latitudes its loops' images span,
/// each end moved out by the chord slack. Past either end of that span
/// the carrier is a disc about one pole that holds no boundary point, so
/// it lies in the face whole or off it whole, as the face holds that
/// pole or does not ([`poles_held`]). So the face lies in the span, run
/// out to each pole it holds.
///
/// Every image kind is read ([`StepRead::spanned`]), so a circle tilted to
/// the poles reads here.
fn latitude_window<T: Decide>(
    body: &Body<T>,
    face: FaceKey,
    loops: Vec<LoopRead<'_, T>>,
    channels: ChartChannels<T>,
    allowance: RowAllowance<T>,
) -> Option<ChartWindow<T>> {
    let end = channels.ends?;
    let slack = chord_slack(allowance.metres(), channels.v?)?;
    let ([south, north], loops) = poles_held(loops, body.proven_face(face).sense())?;
    let hull = loops
        .into_iter()
        .flat_map(|lp| lp.steps)
        .map(|step| {
            let b = step.spanned();
            (b.v_min, b.v_max)
        })
        .reduce(hull_of);
    let (lo, hi) = on_sheet(hull?, end, slack)?;
    // The poles held, and one the slack's clamp came to.
    let reaches = |x: T| !(end - x).structure_positive();
    let poles = [south || reaches(T::zero() - lo), north || reaches(hi)];
    Some(ChartWindow {
        u: channels.u.map(|_| Azimuth {
            turn: TurnWindow::whole(&[]),
            cap: None,
        }),
        v: Some(latitudes((lo, hi), end, poles)),
        poles,
    })
}

/// **Which poles a face holds**, `[south, north]`, read off its loops'
/// turns; `None` where they and their area do not say.
///
/// Material lies to the left of each loop seen from the face's normal.
/// Along the chart normal, a loop that runs once round eastward has the
/// north pole on its left, and one westward the south; a loop that winds
/// nothing has both on one side. Cut off a small disc about each pole
/// the face holds: what is left has a boundary that winds nothing in
/// all, and those discs' rims wind one turn west about the north and one
/// east about the south. So the loops' turns sum to the poles held,
/// north less south: `1` holds the north alone, `−1` the south alone,
/// and `0` both or neither.
///
/// Where they sum to `0`, the loops' signed area ([`area_sense`]) is the
/// face's own chart area, so positive, where it holds neither, and that
/// less the whole sheet's, so negative, where it holds both. Only the first
/// is a window: a face that holds both poles spans every latitude. The
/// loops come back as [`area_sense`] cut them.
fn poles_held<T: Decide>(
    loops: Vec<LoopRead<'_, T>>,
    sense: geom_brep::FaceSense,
) -> Option<([bool; 2], Vec<LoopRead<'_, T>>)> {
    let turns = loops
        .iter()
        .try_fold(0_i32, |sum, lp| sum.checked_add(lp.turns?))?;
    match if sense.same_sense() { turns } else { -turns } {
        1 => Some(([false, true], loops)),
        -1 => Some(([true, false], loops)),
        0 => {
            let (read, loops) = area_sense(loops);
            (read? == sense).then_some(([false; 2], loops))
        }
        _ => None,
    }
}

/// **Where `face`, `cover` its cover, ends along its surface's own
/// coordinates** ([`geom_brep::FaceEnds`]): a torus's by its chart window
/// ([`bounded_chart_window`]), as its edges' images span it and widened by
/// how far they may sit off, and the whole of both angles where the face
/// has none; any other's by its reach each way along the frame
/// ([`face_reach_along`]), whose boundary's own reading ends a face at its
/// rim where a cover widened by the rows' allowance runs on past it. That
/// end carries no allowance: where an edge sits up to ε inside the face's
/// true rim, the face runs on past it by as much, and all of that is within
/// ε of the edge, which the edge's own reading answers for (S′ in
/// `boolean::section_cert`). `None` where the face has no cover, on a
/// surface with no implicit form, and on an elliptic cylinder, a spheroid
/// and a spindle sheet,
/// whose ends nothing asks for.
pub(crate) fn face_ends<T: Decide + geom_brep::ScalarLanes>(
    body: &Body<T>,
    face: FaceKey,
    cover: &FaceCovered<T>,
    band: Band,
) -> Option<geom_brep::FaceEnds<T>> {
    use geom_brep::{FaceEnds, RingAngles};
    let along = |frame: &geom::Frame<T>, dir| {
        let cover = cover.as_ref().ok()?;
        let base = (frame.origin() - Point3::origin()).dot(dir);
        let reach = |e| face_reach_along(body, face, cover, e, band);
        Some((T::zero() - reach(-dir) - base, reach(dir) - base))
    };
    match body.proven_face(face).surface().ok()? {
        Surface::Plane { frame } => Some(FaceEnds::Plane([
            along(frame, frame.u_ref())?,
            along(frame, frame.v_ref())?,
        ])),
        Surface::Cylinder { frame, .. } | Surface::Sphere { frame, .. } => {
            Some(FaceEnds::Axial(along(frame, frame.axis())?))
        }
        // The heights are read from the apex.
        Surface::Cone(cone) => Some(FaceEnds::Axial(along(&cone.apex_frame(), cone.axis())?)),
        Surface::Torus { .. } => {
            let angles = |allowance| {
                let whole = (T::zero(), T::tau());
                let (turn, tube) = bounded_chart_window(body, face, allowance)
                    .and_then(|window| window.u.map(|u| u.turn).zip(window.v))
                    .map_or((whole, whole), |channels| {
                        let ends = |turn: TurnWindow<T>| {
                            let window = turn.window();
                            (window.lo, window.hi)
                        };
                        (ends(channels.0), ends(channels.1))
                    });
                RingAngles { turn, tube }
            };
            Some(FaceEnds::Ring {
                edges: angles(RowAllowance::none()),
                holds: angles(band_allowance(band)),
            })
        }
        Surface::EllipticCylinder { .. }
        | Surface::Spheroid { .. }
        | Surface::Spindle { .. }
        | Surface::Nurbs(_)
        | Surface::Approx(_) => None,
    }
}

/// **What the interior-loop guard reads of `face` against another implicit
/// face** ([`geom_brep::ImplicitFace`]), `cover` its cover: where it ends
/// ([`face_ends`]), and the rectangle of its surface's chart that holds it,
/// its angles by its chart window where it has one and otherwise a whole
/// turn. A sphere's window that reaches a pole holds the face only with its
/// cap outset, so there too the turn is whole. `None` on a plane, and where
/// [`face_ends`] is.
pub(crate) fn implicit_face<T: Decide + geom_brep::ScalarLanes>(
    body: &Body<T>,
    face: FaceKey,
    cover: &FaceCovered<T>,
    band: Band,
) -> Option<geom_brep::ImplicitFace<T>> {
    use geom_brep::{FaceChart, FaceEnds, ImplicitFace};
    let ends = face_ends(body, face, cover, band)?;
    let chart = match ends {
        FaceEnds::Plane(_) => return None,
        FaceEnds::Ring { holds, .. } => FaceChart {
            turn: holds.turn,
            along: holds.tube,
        },
        FaceEnds::Axial(along) => {
            let turn = bounded_chart_window(body, face, band_allowance(band))
                .filter(|window| !window.poles.contains(&true))
                .and_then(|window| window.u)
                .map_or((T::zero(), T::tau()), |u| {
                    let window = u.turn.window();
                    (window.lo, window.hi)
                });
            FaceChart { turn, along }
        }
    };
    Some(ImplicitFace { ends, chart })
}

/// **The periodic chart window, folded** over a face's loops
/// ([`LoopRead`], `None` one that has no chart image) and finished on
/// `channels` at `allowance` — see [`PeriodicChartWindow`]. It reads the loops' stored lift and decides
/// no branch. A loop that yields NO half-edge (a lone vertex) abandons
/// the window: it carries no chart image, so the walk cannot see what
/// bounds the face's chart region. It reads no side: a construction row
/// enters here only on a face known to be its loop's bounded side.
fn periodic_chart_window<'a, T: SpanLocate>(
    loops: impl IntoIterator<Item = Option<LoopRead<'a, T>>>,
    channels: ChartChannels<T>,
    allowance: RowAllowance<T>,
) -> Option<ChartWindow<T>> {
    let mut acc = PeriodicChartWindow::new();
    for lp in loops {
        acc.open_loop();
        let Some(lp) = lp else {
            acc.abandon();
            continue;
        };
        for step in lp.steps {
            acc.step(step);
        }
        acc.close_loop(lp.turns == Some(0));
    }
    acc.finish(channels, allowance)
}

/// **Topo's reading of the region an edge can occupy** (DESIGN
/// `[one-way.places]`, "The region a carrier, an edge or a face can
/// occupy"): a straight edge's segment between its two end vertices, and a
/// curved one's certified carrier's cover over its span
/// ([`geom::Curve3::cover_over`], which holds the one kind match), hulled
/// with the two, which sit on the carrier only to its certification
/// residual ([`geom_brep::session_box::edge_cover`]). Every bound on where an edge is reads
/// this ([`edge_box`](crate::boxes::edge_box), the census's
/// and the narrow phase's reads in a frame, the containment, shell and
/// reduction doors) through the cover's methods, and none matches on
/// the carrier's kind.
///
/// # Errors
///
/// [`EdgeUncovered`]: null scaffolding, whose chord is not a bound; a
/// carrier its own reading cannot cover; an end vertex that is not a
/// finite point.
pub(crate) fn edge_cover_of<T: SpanLocate>(
    certified: Option<&geom_brep::EdgeCurve<T>>,
    ends: (Point3<T>, Point3<T>),
) -> Result<Cover<T>, EdgeUncovered> {
    let curve = certified.ok_or(EdgeUncovered::Scaffold)?;
    edge_cover_over(curve.carrier(), curve.cover_span(), ends)
}

/// **[`edge_cover_of`]'s construction**, from a carrier, its span and
/// the edge's two ends, built at its one home
/// (`geom_brep::session_box::edge_cover`, which certification's session
/// box ask reads too). Read alone where there is no certified edge record to read
/// it from: rows whose near-fold sector `mev`'s witness certification
/// refuses.
///
/// # Errors
///
/// As [`edge_cover_of`], save [`EdgeUncovered::Scaffold`].
pub(crate) fn edge_cover_over<T: SpanLocate>(
    carrier: &geom::Curve3<T>,
    span: impl Into<CoverSpan<T>>,
    ends: (Point3<T>, Point3<T>),
) -> Result<Cover<T>, EdgeUncovered> {
    geom_brep::session_box::edge_cover(carrier, span, ends).map_err(EdgeUncovered::from)
}

/// **A cover of a face a door mints, off what the door holds**: its
/// surface, its boundary's arcs, and `points`, the points of the face
/// the door reads its reach off. A face on a plane, a cylinder, round or
/// elliptic, or a cone lies on segments between its boundary's points (its rulings), or
/// that end at a cone's apex, so it lies in the convex hull of its
/// boundary and the apex ([`Cover::convex`]); `points` are hulled in, so
/// the cover holds them by its construction. A face on a sphere or a
/// torus lies on its surface, which holds it; `points` are stored data
/// that cover does not hold by construction, so it is kept only where it
/// holds them ([`holds_points`]): a point off the surface bounds no reach
/// from above, and is tier 3's check 2's to name. `None` for a spline
/// face, or where a boundary arc has no cover.
pub(crate) fn minted_face_cover<T: Decide>(
    surface: &Surface<T>,
    boundary: &[(geom::Curve3<T>, T, T)],
    points: &[Point3<T>],
    band: Band,
) -> Option<Cover<T>> {
    let ruled = |apex: Option<Point3<T>>| {
        let arcs = boundary
            .iter()
            .map(|(carrier, t0, t1)| {
                let ends = (carrier.eval(*t0), carrier.eval(*t1));
                edge_cover_over(carrier, ParamWindow::new(*t0, *t1), ends).ok()
            })
            .reduce(|a, b| Some(a?.hull(b?)))
            .flatten()?;
        let held = Cover::points(points.iter().copied().chain(apex).collect())?;
        Some(arcs.hull(held).convex())
    };
    match surface {
        Surface::Plane { .. } | Surface::Cylinder { .. } | Surface::EllipticCylinder { .. } => {
            ruled(None)
        }
        Surface::Cone(cone) => ruled(Some(cone.apex())),
        Surface::Sphere { .. } | Surface::Torus { .. } => surface
            .cover()
            .ok()
            .map(|cover| Built {
                cover,
                on: Some(surface),
            })
            .filter(|whole| holds_points(whole, points, band))
            .map(|whole| whole.cover),
        _ => None,
    }
}

/// **Whether a face's cover holds every one of `points`, which the face
/// stores**, one-sided: a point the cover stands definitely off
/// (`CoverRead::HoldsPoint`) is not held; a held point stands zero off.
///
/// The nearest distance is computed in floating point from the point's
/// own coordinates, a short chain over coordinates no larger than the
/// point's distance from the origin plus the cover's far distance from
/// it. It is charged that chain's rounding ([`geom_core::running`]) and
/// decided moved toward zero by the charge, so a point the cover holds
/// to rounding reads zero off it, wherever the body stands, and a
/// definite miss is a miss of the exact distance.
///
/// **Where that distance does not decide, the surface's own residual does**
/// ([`geom_brep::implicit_residual`]), where the cover holds all of the surface
/// about the face's points ([`Built`]). A round wall's distance is a norm less
/// a radius, which over a box leaves a remainder for a point that is on the
/// wall at every member; the residual cancels it. At least half the distance
/// off, it is past the band's zero where the distance is past the escalation,
/// for a `K` over 2. A frustum's distance is its slab's, so a point well off a
/// cone may be held by the distance and off by the residual: a bound lost,
/// which refuses a Zero and grants none.
///
/// **Decided, it leaves nothing on the record**: it says which bounds from
/// above there are, each of them sound, and what is decided at the one taken
/// is recorded there. One run may ask it where another does not
/// (`geom_brep`'s `ReachBounds::above`). **Undecided by both, the point is
/// taken as held and the escalation stands**: a member may have no such
/// bound, so no leaf certifies over one.
///
/// A point is held when the cover stands off it by up to the band plus the
/// charge, so the cover kept may be short of the point by as much, and the
/// bound from above with it. The charge is 16 half-ulps of `|p| + far`,
/// about `1.8e-15 · (|p| + far)`: at ε 1e-12 it passes ε from about 560
/// units out, and is about 3ε at the session box's corner.
/// At `Sym` a reading whose number is zero over the whole box holds the
/// point with no proof asked ([`geom_core::Margin::zero_as_read`]); an
/// undecided one is asked in full.
///
/// For a cover read off a surface alone against a face's stored
/// vertices, where a vertex off its face's surface is input a body can
/// carry; that fault is tier 3's check 2's, which re-certifies every
/// edge, and so its ends, against both its faces' surfaces.
pub(crate) fn holds_points<T: Decide>(
    built: &Built<'_, T>,
    points: &[Point3<T>],
    band: Band,
) -> bool {
    use geom_core::k_stats::{Answered, AttemptEnd, ask_in_turn, decide, step};
    let ways = [
        Some(HoldsBy::Cover(&built.cover)),
        built.on.map(HoldsBy::Surface),
    ];
    points.iter().all(|&p| {
        let held = step(
            "a sound bound from above is taken or not, and what is decided at it is on the record",
            || {
                ask_in_turn(
                    CoverRead::HoldsPoint,
                    ways.iter().flatten(),
                    |way| {
                        let off = geom_core::Margin::of(way.off(p)).zero_as_read();
                        let on = decide(CoverRead::HoldsPoint, off, band)? == geom_core::Sign::Zero;
                        Ok(Answered::<bool, ()>::bare(on))
                    },
                    |open: &geom_core::Escalation<CoverRead>| {
                        Ok(AttemptEnd::Undecided(open.erased()))
                    },
                )
            },
            Result::is_ok,
        );
        let held = held.ok().map(|held| held.answer);
        #[cfg(test)]
        holds_asked::note(held);
        held.unwrap_or(true)
    })
}

/// How a point is asked whether a cover holds it ([`holds_points`]).
enum HoldsBy<'c, T: Real> {
    /// By how far the cover stands off it.
    Cover(&'c Cover<T>),
    /// By its residual against the surface ([`Built::on`]).
    Surface(&'c Surface<T>),
}

impl<T: Real> HoldsBy<'_, T> {
    /// How far off `p` stands this way, zero where it is held.
    fn off(&self, p: Point3<T>) -> T {
        match self {
            Self::Cover(cover) => {
                let (near, far) = cover.distance_range(&geom::cover::Site::Point(p));
                let scale = (p - Point3::origin()).norm() + far;
                // bare-rounding: re-pose — a hand charge of rounding, owed a re-posing.
                geom_core::running::distance_toward_zero(near, scale)
            }
            Self::Surface(surface) => geom_brep::implicit_residual(surface, p),
        }
    }
}

/// **What [`holds_points`] was asked on this thread**: a decided point is on
/// no record, so a row counts here whether a cover was read.
#[cfg(test)]
pub(crate) mod holds_asked {
    use std::cell::Cell;

    /// The points asked, by what each came to.
    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
    pub(crate) struct Asked {
        pub(crate) held: usize,
        pub(crate) off: usize,
        pub(crate) open: usize,
    }

    std::thread_local! {
        static ASKED: Cell<Asked> = const { Cell::new(Asked { held: 0, off: 0, open: 0 }) };
    }

    pub(super) fn note(held: Option<bool>) {
        ASKED.with(|asked| {
            let mut now = asked.get();
            *match held {
                Some(true) => &mut now.held,
                Some(false) => &mut now.off,
                None => &mut now.open,
            } += 1;
            asked.set(now);
        });
    }

    /// `work`, and what was asked in it.
    pub(crate) fn during<R>(work: impl FnOnce() -> R) -> (R, Asked) {
        let before = ASKED.with(|asked| asked.replace(Asked::default()));
        let out = work();
        (out, ASKED.with(|asked| asked.replace(before)))
    }
}

/// **The carrier's half of an edge's cover**: its cover over the span
/// ([`geom::Curve3::cover_over`]), with no ends. An edge's own cover is
/// built in geom-brep, with its ends ([`edge_cover_over`],
/// `geom_brep::session_box::edge_cover`). Topo's readers of a carrier over
/// a span come through here, but for three production sites:
/// `boolean::zip`'s one-vertex seam (the ball of its span) and
/// `rim_wedge`'s rim (its whole circle), which read the carrier's cover
/// directly, and `cell_region`'s boundary arcs, whose nearest distance is
/// read off the cover the lifted edge keeps
/// ([`geom::Curve3::nearest_over`], through `containment::held_arc_floor`).
/// Read alone by a reader that holds a lifted carrier and span with no
/// edge record behind them (the clearance sweep's face boundary,
/// `clearance::boundary_of`), which reads its ends as vertices of its own.
///
/// # Errors
///
/// [`EdgeUncovered::Carrier`].
pub(crate) fn arc_cover<T: SpanLocate>(
    carrier: &geom::Curve3<T>,
    (t0, t1): (T, T),
) -> Result<Cover<T>, EdgeUncovered> {
    carrier
        .cover_over(ParamWindow::new(t0, t1))
        .map_err(EdgeUncovered::Carrier)
}

/// **How near the arc of `carrier` over `span` comes to `q`, from
/// below**, as one number: a line's and a circle's own closed form
/// ([`geom::Curve3::distance_within`]), and any other kind's cover's
/// nearest ([`arc_cover`]). `None` where the arc has no cover.
///
/// A circle's cover is as tight but near an end of a very short arc, or
/// of one a very short gap from a whole turn, where it reads zero past
/// the end (`work/boxes/a-conic-arcs-cover-loses-a-point-past-the-end-of-a-very-short-arc.md`).
///
/// `containment::arc_distance_floor` asks another question, whether every
/// piece of the arc clears a test, and reads the cover first for all kinds.
pub(crate) fn arc_nearest<T: Decide>(
    carrier: &geom::Curve3<T>,
    span: (T, T),
    q: Point3<T>,
) -> Option<T> {
    carrier.distance_within(q, span).or_else(|| {
        let cover = arc_cover(carrier, span).ok()?;
        Some(cover.nearest_from(&Site::Point(q)))
    })
}

/// [`arc_cover`] of an edge that keeps its own
/// ([`geom_brep::RunEdge::kept_cover`]).
pub(crate) fn run_edge_cover<T: SpanLocate>(edge: &geom_brep::RunEdge<T>) -> Option<&Cover<T>> {
    edge.kept_cover()
}

/// **How near the edge comes to `q`, from below, for a reader that asks it
/// of many points**: its cover's nearest from the point, off the
/// cover the edge keeps ([`run_edge_cover`]), or, on a spline, off the one
/// its carrier keeps where it keeps what it reads
/// ([`geom::Curve3::with_span_memo`]), in the form whose nearest reads the
/// same value and costs less ([`geom::Curve3::nearest_over`]).
pub(crate) fn run_edge_nearest(
    edge: &geom_brep::RunEdge<Interval>,
    q: Point3<Interval>,
) -> Option<Interval> {
    let (carrier, &(t0, t1)) = edge.parts();
    if matches!(carrier, geom::Curve3::Nurbs(_)) {
        return carrier.nearest_over(ParamWindow::new(t0, t1), q);
    }
    Some(run_edge_cover(edge)?.nearest_from(&Site::Point(q)))
}

/// **How far `e` reaches from `pivot`, bounded from both sides**
/// ([`geom_brep::edge_reach_bounds`]), its bound from above the far
/// distance of the edge's cover ([`edge_cover_linked`]) from `pivot`,
/// poison where the edge has no cover, which the reading levered at it
/// escalates. `None` for null scaffolding.
pub(crate) fn edge_reach_bounds<T: SpanLocate>(
    body: &Body<T>,
    e: EdgeView<'_, T>,
    pivot: Point3<T>,
) -> Option<geom_brep::LeverBounds<T>> {
    let curve = e.certified()?;
    let cover = edge_cover_linked(body, e).ok();
    Some(reach_bounds_in(
        curve.carrier(),
        curve.params(),
        cover.as_ref(),
        pivot,
    ))
}

/// [`edge_reach_bounds`] as the reach a corner's arm is built from
/// ([`geom_brep::EdgeReach`]): `e`'s far distance from `pivot`, any
/// point (a vertex of it, a point's foot on it, a point off it), which
/// the mint does not check ([`geom_brep::EdgeReach::of_edge`]).
pub(crate) fn departure_reach<T: SpanLocate>(
    body: &Body<T>,
    e: EdgeView<'_, T>,
    pivot: Point3<T>,
) -> Option<geom_brep::EdgeReach<T>> {
    let curve = e.certified()?;
    let cover = edge_cover_linked(body, e).ok();
    Some(geom_brep::EdgeReach::of_edge(
        curve.carrier(),
        curve.params(),
        pivot,
        cover.as_ref(),
    ))
}

/// **How far a piece of an edge reaches from `pivot`, bounded from both
/// sides**: the piece of `carrier` over `span` from a point inside the
/// edge to one of its vertices (`overlap`'s half-turns, `fate`'s
/// straight corners), its region the
/// edge cover's construction over the piece ([`edge_cover_over`]), read
/// as [`edge_reach_bounds`] reads the whole edge's.
pub(crate) fn piece_reach_bounds<T: SpanLocate>(
    carrier: &geom::Curve3<T>,
    span: (T, T),
    ends: (Point3<T>, Point3<T>),
    pivot: Point3<T>,
) -> geom_brep::LeverBounds<T> {
    let cover = edge_cover_over(carrier, ParamWindow::new(span.0, span.1), ends).ok();
    reach_bounds_in(carrier, span, cover.as_ref(), pivot)
}

/// The reach bounds of an arc whose region is `cover`: from above its
/// far distance from `pivot` ([`geom_brep::ExtentBall::of_cover_from`]).
fn reach_bounds_in<T: SpanLocate>(
    carrier: &geom::Curve3<T>,
    span: (T, T),
    cover: Option<&Cover<T>>,
    pivot: Point3<T>,
) -> geom_brep::LeverBounds<T> {
    let above = geom_brep::ExtentBall::of_cover_from(cover, pivot).lever_from(pivot);
    geom_brep::edge_reach_bounds(carrier, span, pivot, above)
}

/// [`piece_reach_bounds`] as the reach a corner's bound is built from
/// ([`geom_brep::EdgeReach`], its one mint).
pub(crate) fn piece_reach<T: SpanLocate>(
    carrier: &geom::Curve3<T>,
    span: (T, T),
    ends: (Point3<T>, Point3<T>),
    pivot: Point3<T>,
) -> geom_brep::EdgeReach<T> {
    let cover = edge_cover_over(carrier, ParamWindow::new(span.0, span.1), ends).ok();
    geom_brep::EdgeReach::of_edge(carrier, span, pivot, cover.as_ref())
}

/// **An edge's two halves at `p`, a point inside it at parameter `t`**:
/// the pieces of `carrier` from `p` to the end of `span` at `t1` and to
/// the one at `t0` (`ends`, in that order of the carrier), each one's
/// reach read from `p` ([`piece_reach`]), toward `t1` first. The
/// one home of a corner at a point inside an edge: the cut's straight
/// corner, the overlap's half-turns and the census's cone at an edge each
/// read their two bounds off it, each at its own half.
pub(crate) fn halves_reach<T: SpanLocate>(
    carrier: &geom::Curve3<T>,
    (t, (t0, t1)): (T, (T, T)),
    p: Point3<T>,
    (at_t0, at_t1): (Point3<T>, Point3<T>),
) -> (geom_brep::EdgeReach<T>, geom_brep::EdgeReach<T>) {
    (
        piece_reach(carrier, (t, t1), (p, at_t1), p),
        piece_reach(carrier, (t, t0), (p, at_t0), p),
    )
}

/// [`edge_cover_of`] for `edge`, its ends read through its half-edges.
///
/// # Errors
///
/// As [`edge_cover_of`].
///
/// # Panics
///
/// Where `edge`, which the caller read out of `body`, its curve or a
/// record on the way to its ends does not resolve (D2 row 4): a torn
/// curve is not an uncertified one.
pub fn edge_cover<T: SpanLocate>(body: &Body<T>, edge: EdgeKey) -> Result<Cover<T>, EdgeUncovered> {
    edge_cover_linked(body, body.proven_edge(edge))
}

impl<T: SpanLocate> Body<T> {
    /// **The region `edge` can occupy** (`[one-way.places]`): the segment
    /// between its two end vertices for a straight edge, and its certified
    /// carrier's cover over its span hulled with them for a curved one,
    /// topo's one reading of an edge ([`edge_cover_of`]), for
    /// a reader outside topo.
    ///
    /// # Errors
    ///
    /// [`EdgeUncovered`], as [`edge_cover_of`].
    ///
    /// # Panics
    ///
    /// Where `edge`, a live edge of `self`, or a record on the way to its
    /// ends does not resolve (D2 row 4).
    pub fn edge_cover(&self, edge: EdgeKey) -> Result<Cover<T>, EdgeUncovered> {
        edge_cover(self, edge)
    }
}

impl<T: Decide> Body<T> {
    /// **The region `face` can occupy** (`[one-way.places]`): topo's one
    /// reading of a face ([`face_cover`]), for a reader outside topo.
    ///
    /// # Errors
    ///
    /// [`FaceUncovered`], as [`face_cover`].
    ///
    /// # Panics
    ///
    /// As [`face_cover`].
    pub fn face_cover(&self, face: FaceKey, band: Band) -> FaceCovered<T>
    where
        T: geom_brep::ScalarLanes,
    {
        face_cover(self, face, band)
    }
}

/// [`edge_cover`] for an edge already resolved, `e`.
///
/// # Errors
///
/// As [`edge_cover_of`].
pub(crate) fn edge_cover_linked<T: SpanLocate>(
    body: &Body<T>,
    e: EdgeView<'_, T>,
) -> Result<Cover<T>, EdgeUncovered> {
    let (edge, record) = (e.key(), e.record());
    let ends = (
        edge_end_point(body, edge, record.he_plus, "he_plus"),
        edge_end_point(body, edge, record.he_minus, "he_minus"),
    );
    edge_cover_of(e.certified(), ends)
}

/// [`edge_cover`], read as `A` takes the body.
///
/// # Errors
///
/// As [`edge_cover_of`].
///
/// # Panics
///
/// As [`edge_cover`].
pub(crate) fn edge_cover_as<A: crate::read_as::ReadAs<T, At: Decide>, T: Decide>(
    body: &Body<T>,
    edge: EdgeKey,
) -> Result<Cover<A::At>, EdgeUncovered> {
    let view = body.proven_edge(edge);
    let record = view.record();
    let ends = (
        A::point(edge_end_point(body, edge, record.he_plus, "he_plus")),
        A::point(edge_end_point(body, edge, record.he_minus, "he_minus")),
    );
    let curve = view.certified().ok_or(EdgeUncovered::Scaffold)?;
    let span = match curve.cover_span() {
        CoverSpan::Whole => CoverSpan::Whole,
        CoverSpan::Window(ParamWindow { lo, hi }) => {
            ParamWindow::new(A::scalar(lo), A::scalar(hi)).into()
        }
    };
    edge_cover_over(&*A::curve(curve.carrier()), span, ends)
}

/// **Why an edge has no cover** ([`edge_cover_of`]). A reader states its
/// own direction on it: a pruning reader takes the box that overlaps
/// everything, a granting reader refuses.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EdgeUncovered {
    /// Null scaffolding: nothing is certified about the locus, and the
    /// chord between its ends is not a bound.
    Scaffold,
    /// The certified carrier's own reading refused.
    Carrier(geom::cover::Uncovered),
    /// An end vertex's point is not a finite number.
    Ends,
}

impl EdgeUncovered {
    /// **This refusal's standing, by its cause**
    /// ([`geom_core::ladder::Refusal`]): null scaffolding is a reading
    /// not built (row 2), a limit; a certified edge's refusal stands as
    /// its own cause gives it
    /// ([`geom_brep::session_box::EdgeUncovered::refusal`]).
    ///
    /// # Errors
    ///
    /// [`geom_core::ladder::Aborts`] for a stored-data fault and a mixed
    /// carrier refusal.
    pub(crate) fn refusal(&self) -> geom_brep::recourse::Standing {
        match self.certified() {
            None => Ok(geom_core::ladder::Refusal::Limit),
            Some(why) => why.refusal(),
        }
    }

    /// The certified edge's own refusal, or `None` for null scaffolding.
    fn certified(&self) -> Option<geom_brep::session_box::EdgeUncovered> {
        match self {
            Self::Scaffold => None,
            Self::Carrier(why) => Some(geom_brep::session_box::EdgeUncovered::Carrier(why.clone())),
            Self::Ends => Some(geom_brep::session_box::EdgeUncovered::Ends),
        }
    }
}

impl From<geom_brep::session_box::EdgeUncovered> for EdgeUncovered {
    fn from(why: geom_brep::session_box::EdgeUncovered) -> Self {
        match why {
            geom_brep::session_box::EdgeUncovered::Carrier(why) => Self::Carrier(why),
            geom_brep::session_box::EdgeUncovered::Ends => Self::Ends,
        }
    }
}

impl core::fmt::Display for EdgeUncovered {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self.certified() {
            None => f.write_str("the edge is null scaffolding"),
            Some(why) => write!(f, "{why}"),
        }
    }
}

/// The start point of `edge`'s half `he`, which `edge`'s field `field`
/// names: every hop is a link.
#[track_caller]
pub(crate) fn edge_end_point<T: Real>(
    body: &Body<T>,
    edge: EdgeKey,
    he: HalfEdgeKey,
    field: &'static str,
) -> Point3<T> {
    let start = linked(
        &body.half_edges,
        he,
        EntityId::HalfEdge,
        EntityId::Edge(edge),
        field,
    )
    .start;
    body.linked_vertex_point(start, EntityId::HalfEdge(he), "start")
}

/// [`periodic_chart_window`] of a construction row's loops.
#[cfg(test)]
pub(crate) fn window_over<T: SpanLocate>(
    loops: &[WindowLoop<T>],
    channels: ChartChannels<T>,
    allowance: RowAllowance<T>,
) -> Option<ChartWindow<T>> {
    periodic_chart_window(loops.iter().map(LoopRead::of), channels, allowance)
}

#[cfg(test)]
impl<T: Copy> ChartWindow<T> {
    /// Both channels' windows, on a carrier that reads both.
    pub(crate) fn rectangle(&self) -> Option<(ParamWindow<T>, ParamWindow<T>)> {
        Some((self.u?.turn.window(), self.v?.window()))
    }
}

#[cfg(test)]
#[path = "cover_reach_rows.rs"]
mod cover_reach_rows;

#[cfg(test)]
mod face_uncovered_standing_rows {
    use super::{BoundaryUnknown, EdgeUncovered, FaceUncovered};
    use crate::{ChartRegionError, EdgeKey, VertexKey};
    use geom::cover::{Entity, Uncovered, Unknown};
    use geom::{CurveKind, SurfaceKind};
    use geom_brep::recourse::Standing;
    use geom_core::ladder::{Aborts, Refusal};

    /// **A face with no cover stands by its cause**
    /// ([`FaceUncovered::refusal`]), and the chart region's refusal as it
    /// does: a reading not built and a face with no outline are limits, a
    /// face not described yet and a stored-data fault aborts, and a
    /// boundary that mixes the two an abort whichever comes first.
    #[test]
    fn a_face_with_no_cover_stands_by_its_cause() {
        let surface =
            |kind, what| FaceUncovered::of_carrier(Uncovered::new(Entity::Surface(kind), what));
        let on_plane = |boundary| {
            FaceUncovered::with_boundary(
                Uncovered::new(Entity::Surface(SurfaceKind::Plane), Unknown::Unbounded),
                boundary,
            )
        };
        let edge = |why| BoundaryUnknown::Edge(EdgeKey::default(), why);
        let scaffold = || edge(EdgeUncovered::Scaffold);
        let ends = || edge(EdgeUncovered::Ends);
        let net = edge(EdgeUncovered::Carrier(Uncovered::new(
            Entity::Curve(CurveKind::Nurbs),
            Unknown::PoisonedNet,
        )));
        let vertex = BoundaryUnknown::Vertex(VertexKey::default());
        let (limit, abort): (Standing, Standing) = (Ok(Refusal::Limit), Err(Aborts));
        for (what, why, standing) in [
            (
                "two edges not built",
                on_plane(vec![scaffold(), scaffold()]),
                limit,
            ),
            (
                "no outline",
                surface(SurfaceKind::Plane, Unknown::Unbounded),
                limit,
            ),
            ("not described", FaceUncovered::pending(), abort),
            (
                "a poisoned net",
                surface(SurfaceKind::Nurbs, Unknown::PoisonedNet),
                abort,
            ),
            (
                "a datum not finite",
                surface(SurfaceKind::Torus, Unknown::NonFinite),
                abort,
            ),
            ("an edge's poisoned net", on_plane(vec![net]), abort),
            ("a lone vertex not finite", on_plane(vec![vertex]), abort),
            (
                "not built, then a fault",
                on_plane(vec![scaffold(), ends()]),
                abort,
            ),
            (
                "a fault, then not built",
                on_plane(vec![ends(), scaffold()]),
                abort,
            ),
        ] {
            assert_eq!(why.refusal(), standing, "{what}");
            assert_eq!(
                ChartRegionError::FaceUncovered(why).refusal(),
                standing,
                "{what}, in the chart region"
            );
        }
    }

    /// **At rest a face with no cover is a defect whatever its cause**,
    /// one not built among them, which tier 2 refuses in a finished body:
    /// the session box's finding aborts on every cause it names, and none
    /// ends as a reading not built.
    #[test]
    fn a_finished_face_with_no_cover_aborts_whatever_its_cause() {
        let mut read = 0;
        for (name, finding) in crate::test_support_samples::validation_error_samples() {
            if !name.starts_with("SessionBoxUncovered(") {
                continue;
            }
            read += 1;
            assert_eq!(finding.refusal(), Err(Aborts), "{name}");
            let words = finding.render(geom_brep::recourse::Reading::AtRest);
            assert!(
                !words.contains(geom_core::NOT_YET_ENDING),
                "{name}: {words}"
            );
        }
        assert!(read > 0, "the samples hold the session box's finding");
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod chart_window_slack_rows {
    use super::{
        ChartChannels, PeriodicChartWindow, RowAllowance, WindowLoop, on_sheet, window_over,
    };
    use geom_brep::{Channel, Pcurve};
    use geom_core::{Band, CertifiedEnclosure, Dual64, Real, Tol};

    /// **A spheroid's window is read on no longer a radius than its chart
    /// moves a point by**: over any two of its points, the chord is no
    /// shorter than the same chart points' on the sphere of the channels'
    /// radius, so an allowance in metres moves an image no farther than that
    /// sphere's; and the zone that holds a cap holds each point as near the
    /// axis as the cap.
    ///
    /// Mutants: the channels, or the caps, on the sphere of the greater
    /// radius.
    #[test]
    fn a_spheroids_window_is_read_on_the_sphere_inside_it() {
        use geom_core::{Point3, Vec3};
        let frame = geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x());
        for (a, c) in [(1.0, 1.5), (1.5, 1.0), (1.0, 100.0), (100.0, 1.0)] {
            let radii = geom::SpheroidRadii::fixture(a, c, Tol::witness());
            let surface = geom::Surface::Spheroid { frame, radii };
            let read = ChartChannels::of(&surface).unwrap();
            let (r, minor) = (read.u.unwrap(), super::cap_sphere(&surface).unwrap());
            assert_eq!(read.v, Some(r));
            let on = geom::Surface::Sphere {
                frame,
                radius: geom::Radius::fixture(r, Tol::witness()),
            };
            let chart = |i: i32, j: i32| (f64::from(i) * 0.7, f64::from(j) * 0.19);
            for (i, j) in (0..5).flat_map(|i| (-8..=8).map(move |j| (i, j))) {
                let (u, v) = chart(i, j);
                for (k, l) in [(1, 0), (0, 1), (2, -3)] {
                    let (s, t) = chart(i + k, j + l);
                    let apart = |on: &geom::Surface<f64>| on.eval(u, v).distance(on.eval(s, t));
                    let (own, inner) = (apart(&surface), apart(&on));
                    assert!(
                        inner <= own * (1.0 + 1e-12),
                        "({a}, {c}): {inner} past {own}"
                    );
                }
                // A point `cap` off the axis is past the rim the cap is
                // given on the caps' sphere.
                let cap = a * v.cos().abs();
                let rim = (cap / minor).min(1.0).acos();
                assert!(v.abs() >= rim - 1e-7, "({a}, {c}) at {v}: rim {rim}");
            }
        }
    }

    /// **The cover's code reads no certificate.** What a row's
    /// certificate measured is read only by code that certifies, and the
    /// cover builds at every scalar: its allowance comes in through
    /// [`RowAllowance`]'s doors, whose own module reads none either, nor
    /// does the one that reads its loops. Red where this file's code
    /// outside its tests, or either module's, names the certificate's
    /// reader. The control: the same scan finds the
    /// reader in the line the clearance engine reads its envelope by.
    #[test]
    fn the_covers_code_names_no_certificate() {
        let names = |code: &str| test_utils::source::code_only(code).contains(".certificate()");
        let own = include_str!("cover.rs");
        let code = &own[..own.find("\n#[cfg(test)]\n").expect("the tests' start")];
        for inside in [
            "\nfn face_cover_in<",
            "\npub(crate) fn face_window_steps<",
            "\npub(crate) fn bounded_chart_window<",
            "\nfn periodic_chart_window<",
        ] {
            assert!(code.contains(inside), "the scan stops short of `{inside}`");
        }
        assert!(!names(code), "cover.rs's code names a certificate");
        for (module, code) in [
            ("row_allowance", include_str!("cover/row_allowance.rs")),
            ("stretches", include_str!("cover/stretches.rs")),
        ] {
            assert!(!names(code), "the module {module} names a certificate");
        }
        assert!(
            names("widest.max(row.certificate().envelope)"),
            "the control: the scan reads the certificate's reader"
        );
    }

    /// A ring torus wall's loop as the fold reads it, two of its sides
    /// (a parallel run in `u`, a meridian run in `v`), and its channels:
    /// every number `at(value, tangent)`.
    fn wall<T: Real>(at: impl Fn(f64, f64) -> T) -> (WindowLoop<T>, ChartChannels<T>) {
        let free = |c: T, l: T| Channel::Free {
            c,
            a: T::zero(),
            b: T::zero(),
            l,
        };
        let parallel = Pcurve::Harmonic {
            u: free(at(0.3, 1.1), at(1.0, 0.5)),
            v: free(at(-0.7, 0.3), at(0.0, 0.0)),
        };
        let meridian = Pcurve::Harmonic {
            u: free(at(1.9, -0.6), at(0.0, 0.0)),
            v: free(at(-0.7, 0.3), at(1.0, 0.2)),
        };
        let steps = vec![
            Some(((at(0.0, 0.2), at(1.6, -0.4)), parallel, true)),
            Some(((at(0.0, 0.0), at(1.5, 0.9)), meridian, true)),
        ];
        let channels = ChartChannels::ring(at(2.0, 0.7), at(0.5, -0.3));
        (
            WindowLoop {
                steps,
                turns: Some(0),
            },
            channels,
        )
    }

    /// **A dual's window is its base build's.** With a tangent on every
    /// number the fold reads (the spans, the images, the radii), the
    /// window at `Dual64` has the `f64` window's ends in its value
    /// channel, bit for bit: the allowance is the band's width, which no
    /// parameter of the model moves, and nothing a certificate measured.
    #[test]
    fn a_duals_window_is_its_base_builds_at_the_bands_allowance() {
        let width = Band::linear(Tol::witness()).unwrap().zero_width();
        let dual_allowance = RowAllowance::<Dual64>::decided_within(width);
        assert!(
            dual_allowance.metres().value.to_bits() == width.get().to_bits()
                && dual_allowance.metres().deriv.to_bits() == 0,
            "the allowance at a dual is the band's width with no tangent: {dual_allowance:?}"
        );
        let (base_loop, base_channels) = wall(|x, _| x);
        let (dual_loop, dual_channels) = wall(Dual64::new);
        let (bu, bv) = window_over(
            &[base_loop],
            base_channels,
            RowAllowance::decided_within(width),
        )
        .and_then(|w| w.rectangle())
        .expect("the wall windows at f64");
        let (du, dv) = window_over(&[dual_loop], dual_channels, dual_allowance)
            .and_then(|w| w.rectangle())
            .expect("the wall windows at a dual");
        let ends = [
            ("u lo", bu.lo, du.lo),
            ("u hi", bu.hi, du.hi),
            ("v lo", bv.lo, dv.lo),
            ("v hi", bv.hi, dv.hi),
        ];
        for (what, base, dual) in ends {
            assert!(
                dual.value.to_bits() == base.to_bits(),
                "the {what} end at a dual is {}, the base build's {base}",
                dual.value
            );
        }
        assert!(
            ends.iter()
                .all(|(_, _, dual)| dual.deriv.is_finite() && dual.deriv.abs() > 0.0),
            "a window end carries no tangent, so the row shows nothing about a dual: {ends:?}"
        );
    }

    /// **The slack holds every point the envelope lets the boundary
    /// reach, at the certifying scalar.** A cylinder face's `u` hull
    /// `[1, 2]` on radius `0.5`, carrying an envelope of `0.2` m (`ρ/2.5`,
    /// inside the guard and far above any rounding): a boundary point
    /// may pull back to any azimuth whose point on the circle lies within
    /// `2·envelope` of its image's, up to `2·asin(envelope/ρ) ≈ 0.823`
    /// past each end. Every such azimuth must lie inside the window, at
    /// both scalars, read at the window's inner brackets. A window
    /// widened by nothing misses `0.823` a side, and one widened by the
    /// arc length `2·envelope/ρ = 0.8` misses the last `0.023`.
    #[test]
    fn a_wide_envelopes_window_holds_every_azimuth_its_chord_reaches() {
        let (radius, envelope, hull) = (0.5_f64, 0.2_f64, (1.0_f64, 2.0_f64));
        let reach = 2.0 * (envelope / radius).asin();
        let chord = |d: f64| 2.0 * radius * (d * 0.5).sin();
        macro_rules! lane {
            ($T:ty, $lane:expr) => {{
                let at = <$T as Real>::from_f64;
                let window = PeriodicChartWindow::<$T> {
                    u: Some((at(hull.0), at(hull.1))),
                    v: None,
                    loops: 1,
                    ok: true,
                    lines: [Vec::new(), Vec::new()],
                };
                let channels = ChartChannels {
                    u: Some(at(radius)),
                    v: None,
                    ends: None,
                    cone: None,
                };
                let w = window
                    .finish(channels, RowAllowance::measured(envelope))
                    .expect("inside the guard");
                assert!(w.v.is_none(), "{}: a cylinder reads no v", $lane);
                let u = w.u.expect("a cylinder reads its u").turn.window();
                let bracket = |x: $T| {
                    CertifiedEnclosure::certified_bracket(x)
                        .expect("certified")
                        .pair()
                };
                let (inner_lo, inner_hi) = (bracket(u.lo).1, bracket(u.hi).0);
                for k in 0..=64 {
                    let d = reach * f64::from(k) / 64.0;
                    assert!(chord(d) <= 2.0 * envelope * (1.0 + 1e-12));
                    for theta in [hull.0 - d, hull.1 + d] {
                        assert!(
                            inner_lo <= theta && theta <= inner_hi,
                            "{}: azimuth {theta}, a chord {} from the hull's end, \
                             lies outside the window [{inner_lo}, {inner_hi}]",
                            $lane,
                            chord(d)
                        );
                    }
                }
            }};
        }
        lane!(geom_core::interval::Interval, "Interval");
        lane!(f64, "f64");
    }

    /// **A whole-turn window holds every angle, and no stored line sits
    /// at its end.** For lines anywhere round the turn, at its ends
    /// among them, the window is at least a true turn wide (`TAU` is
    /// short of `2π` by a rounding), and it starts in the widest gap, `1/√2`
    /// of it below the line that ends it. Red if the window loses its ulp past the rounded sum
    /// (a line at `0` then gives a window short of `2π`), or is anchored
    /// on a line.
    #[test]
    fn a_whole_turn_window_is_a_turn_from_inside_the_widest_gap() {
        use super::turn_window;
        use core::f64::consts::{PI, TAU};
        // `2π − TAU`, to well under an ulp of it.
        let short = 2.4492935982947064e-16;
        // `hi > lo + 2π`, exactly: `lo + TAU` is `s + e` with no rounding
        // (`two_sum`), and `hi − s` is exact, `hi` within a few ulps of
        // `s`.
        let holds_a_turn = |lo: f64, hi: f64| {
            let (s, e) = geom_core::exact::two_sum(lo, TAU);
            hi - s > e + short
        };
        // Anchors where `lo + TAU` rounds down by most of an
        // ulp: the window is a turn only with the sum rounded up.
        for k in 0..4096 {
            let line = TAU * f64::from(k) / 4096.0;
            let (lo, hi) = turn_window(&[line]);
            assert!(
                holds_a_turn(lo, hi),
                "a line at {line}: the window [{lo}, {hi}] is less than a turn"
            );
        }
        // The start in the gap from `a` to `b`.
        let inside = |a: f64, b: f64| b - (b - a) * core::f64::consts::FRAC_1_SQRT_2;
        for (lines, from) in [
            (&[][..], 0.0),
            (&[0.0, PI][..], inside(PI, TAU)),
            (&[0.0, TAU, PI][..], inside(PI, TAU)),
            (&[0.7, 0.9][..], inside(0.9, TAU + 0.7)),
            (&[-0.1, 6.0][..], inside(-0.1, 6.0)),
            (&[TAU.next_down()][..], inside(0.0, TAU)),
        ] {
            let (lo, hi) = turn_window(lines);
            assert!(
                (lo - from).abs() < 1e-12,
                "lines {lines:?}: the turn starts at {lo}, not inside the widest gap, {from}"
            );
            assert!(
                holds_a_turn(lo, hi),
                "lines {lines:?}: the window [{lo}, {hi}] is less than a turn"
            );
            assert!(
                (0.0..TAU).contains(&lo),
                "lines {lines:?}: the turn starts at {lo}, outside the first turn"
            );
        }
    }

    /// **Latitudes carried past a pole read no window.** No minted row's
    /// image leaves the sheet, so this is a stored record's own defect,
    /// and the clamp would answer it with a window that holds only part.
    /// An overrun within the slack is the rows' own, and is clamped.
    #[test]
    fn a_boundary_carried_past_a_pole_reads_no_window() {
        use core::f64::consts::FRAC_PI_2;
        let on = |hi| on_sheet((0.4, hi), FRAC_PI_2, 1e-6);
        assert_eq!(on(FRAC_PI_2 + 1e-3), None);
        assert_eq!(on(FRAC_PI_2 + 5e-7), Some((0.4 - 1e-6, FRAC_PI_2)));
        assert_eq!(on_sheet((-FRAC_PI_2 - 1e-3, 0.4), FRAC_PI_2, 1e-6), None);
    }

    /// Past the guard, `ρ/2`, the window refuses in the channel read and
    /// the face keeps its whole turn; a channel not read is no guard.
    #[test]
    fn an_envelope_past_half_the_radius_refuses_the_channel_it_reads() {
        let window = || PeriodicChartWindow::<f64> {
            u: Some((1.0, 2.0)),
            v: Some((0.0, 0.1)),
            loops: 1,
            ok: true,
            lines: [Vec::new(), Vec::new()],
        };
        let past = RowAllowance::measured(0.25 + 1e-9);
        let inside = RowAllowance::measured(0.25 - 1e-9);
        let cylinder = ChartChannels {
            u: Some(0.5),
            v: None,
            ends: None,
            cone: None,
        };
        assert!(window().finish(cylinder, past).is_none());
        assert!(window().finish(cylinder, inside).is_some());
        let sheet = ChartChannels {
            u: None,
            v: Some(10.0),
            ends: None,
            cone: None,
        };
        assert!(window().finish(sheet, past).is_some());
    }

    /// **A cone's window holds every azimuth its slack lets the boundary
    /// reach, on either nappe, and none is read where a guard refuses.** An
    /// image hull `u ∈ [1, 2]`, slants from `n = 0.4` to `1`, on a sharp, a
    /// square and a flat cone, at a rounding of an allowance and at one near
    /// each guard's end. A boundary point pulls back to any place of the cone
    /// within `2a` of its image, here searched over the cone about the image
    /// at the hull's corner nearest the apex, whose circle is the smallest.
    /// The cone is held at its apex, and at a circle of radius `0.3`, from
    /// which `v` is then measured.
    ///
    /// Past either guard there is no window: where the other nappe may be as
    /// near as `2a`, and where `2a` past the slack leaves no radius. Nor is
    /// there where the slants reach the apex or cross it.
    ///
    /// Red if `v` is read as measured from the apex; if the slack divides by
    /// the image's own radius and not the pullback's, by a radius of the far
    /// end, or by `n`; if the nappes' guard is dropped, or takes the nappes
    /// `n` apart on a flat cone.
    #[test]
    fn a_cones_window_holds_every_azimuth_its_slack_lets_the_boundary_reach() {
        let n = 0.4_f64;
        for alpha in [0.1, core::f64::consts::FRAC_PI_4, 1.4] {
            let (sin, cos) = alpha.sin_cos();
            let frame = geom::Frame::new(
                geom_core::Point3::origin(),
                geom_core::Vec3::unit_z(),
                geom_core::Vec3::unit_x(),
            );
            let slope = geom::ConeSlope::fixture_half_angle(alpha);
            let held = geom::Radius::fixture(0.3, Tol::witness());
            for (cone, from) in [
                (geom::Cone::at_apex(frame, slope), 0.0),
                (geom::Cone::at_circle(frame, held, slope), 0.3 / sin),
            ] {
                let channels = ChartChannels {
                    u: None,
                    v: None,
                    ends: None,
                    cone: Some(cone),
                };
                let window = |(lo, hi): (f64, f64), a: f64| {
                    PeriodicChartWindow::<f64> {
                        u: Some((1.0, 2.0)),
                        v: Some((lo - from, hi - from)),
                        loops: 1,
                        ok: true,
                        lines: [Vec::new(), Vec::new()],
                    }
                    .finish(channels, RowAllowance::measured(a))
                };
                // The nappes' guard, and the radius's: `a ≤ ρ/2` at
                // `ρ = n·sin α − 2a`, so `a ≤ n·sin α/4`.
                let nappes = n * sin * cos;
                let last = nappes.min(0.25 * n * sin);
                for v in [(n, 1.0), (-1.0, -n)] {
                    for a in [0.0, 1e-9, 0.5 * last, 0.99 * last] {
                        let what =
                            format!("alpha {alpha}, held {from} up, slants {v:?}, allowance {a}");
                        let w = window(v, a).expect(&what);
                        let u = w.u.expect("a cone reads its u").turn.window();
                        assert!(w.v.is_none() && u.lo <= 1.0 && 2.0 <= u.hi, "{what}: {u:?}");
                        let at = |u: f64, v: f64| [v * sin * u.cos(), v * sin * u.sin(), v * cos];
                        let near = if v.0 > 0.0 { n } else { -n };
                        let image = at(2.0, near);
                        let mut reached = 2.0_f64;
                        // A chord of `2a` at a radius of `n·sin α/2` or more.
                        let far = (8.0 * a / (n * sin)).min(core::f64::consts::PI);
                        for i in 0..=100 {
                            let slant = near + 2.0 * a * (f64::from(i) / 50.0 - 1.0);
                            for j in 0..=200 {
                                let turn = 2.0 + far * f64::from(j) / 200.0;
                                let p = at(turn, slant);
                                let off = (0..3).map(|k| (p[k] - image[k]).powi(2)).sum::<f64>();
                                if off <= (2.0 * a).powi(2) {
                                    reached = reached.max(turn);
                                }
                            }
                        }
                        assert!(
                            reached <= u.hi,
                            "{what}: a boundary point reaches {reached}, past {u:?}"
                        );
                    }
                    assert!(
                        window(v, 1.01 * last).is_none(),
                        "alpha {alpha}: past a guard"
                    );
                }
                for v in [(0.0, 1.0), (-1.0, 0.0), (-0.2, 1.0)] {
                    assert!(window(v, 0.0).is_none(), "slants {v:?} reach the apex");
                }
            }
        }
    }

    /// **A sphere window's cap outset reaches every face point past `v₀`.**
    /// A unit sphere face whose boundary's chart hull is
    /// `u ∈ [0.2, 0.9]`, `v ∈ [0.45, π/2]`, reaching the north pole, read
    /// at a small allowance (`1e-6` m) and a large one (`0.15` m, inside
    /// both slack guards and with the far end clear of its pole). The
    /// test computes `ρ₀ = √(π·a·r)`, the latitude `v₀` where
    /// `r·cos v₀ = ρ₀ + 2a`, and the chord from the pole to `v₀` itself.
    /// The outset must be at least that chord. Then every sphere point
    /// past `v₀`, at azimuths across the gap the narrowed `u` leaves, must
    /// lie within the outset of the pole, which every top-row cell's
    /// image holds. So such a point lies in window plus outset.
    ///
    /// *Breaks if* the outset `(π/2)(ρ₀ + 2a)` is halved (both
    /// allowances), or loses its `2a` (the large one: there `(π/2)·ρ₀`
    /// is `1.08` against a chord of `1.29`).
    #[test]
    fn a_sphere_windows_cap_outset_reaches_every_face_point_past_its_floor() {
        use core::f64::consts::{FRAC_PI_2, PI, TAU};
        let r = 1.0_f64;
        for a in [1e-6, 0.15] {
            let window = PeriodicChartWindow::<f64> {
                u: Some((0.2, 0.9)),
                v: Some((0.45, FRAC_PI_2)),
                loops: 1,
                ok: true,
                lines: [Vec::new(), Vec::new()],
            };
            let channels = ChartChannels {
                u: Some(r),
                v: Some(r),
                ends: Some(FRAC_PI_2),
                cone: None,
            };
            let w = window
                .finish(channels, RowAllowance::measured(a))
                .expect("inside the guards");
            assert_eq!(w.poles, [false, true], "a = {a}: the north pole alone");
            let azimuth = w.u.expect("a sphere reads its u");
            let u = azimuth.turn.window();
            assert!(
                u.hi - u.lo < TAU,
                "a = {a}: the u window is narrowed: {u:?}"
            );
            let outset = azimuth
                .outset()
                .expect("a window reaching a pole has an outset");
            let rho0 = (PI * a * r).sqrt();
            let v0 = ((rho0 + 2.0 * a) / r).acos();
            let chord = |v: f64| 2.0 * r * ((FRAC_PI_2 - v) * 0.5).sin();
            assert!(
                outset >= chord(v0),
                "a = {a}: the outset {outset} falls short of the chord {} from the pole \
                 to v0 = {v0}",
                chord(v0)
            );
            let pole = [0.0, 0.0, r];
            let gap = TAU - (u.hi - u.lo);
            for i in 0..=64 {
                let v = v0 + (FRAC_PI_2 - v0) * f64::from(i) / 64.0;
                for k in 1..32 {
                    let az = u.hi + gap * f64::from(k) / 32.0;
                    let p = [r * v.cos() * az.cos(), r * v.cos() * az.sin(), r * v.sin()];
                    let d = ((p[0] - pole[0]).powi(2)
                        + (p[1] - pole[1]).powi(2)
                        + (p[2] - pole[2]).powi(2))
                    .sqrt();
                    assert!(
                        d <= outset,
                        "a = {a}: the point at u = {az}, v = {v}, off the window's u, \
                         lies {d} from the pole, past the outset {outset}"
                    );
                }
            }
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
pub(crate) mod face_support_rows {
    use super::{face_cover, face_cover_toward, face_support_along};
    use crate::Body;
    use crate::boxes::tests::torus_wall;
    use crate::construction::FaceSurface;
    use crate::entity::FaceKey;
    use crate::test_support_fixtures::{cone_cap, sphere_cap, sphere_cap_framed};
    use geom::Surface;
    use geom_core::{Band, Point3, Tol, Vec3};

    fn band() -> Band {
        Band::linear(Tol::witness()).unwrap()
    }

    /// A face on `surface` whose one loop is a lone vertex at `(1, 0, 0)`.
    pub(crate) fn lone_vertex_face(surface: Surface<f64>) -> (Body<f64>, FaceKey) {
        let mut body = Body::<f64>::new();
        let seed = body
            .mvfs(Point3::new(1.0, 0.0, 0.0), geom_brep::FaceSense::ALONG)
            .unwrap();
        let key = body.add_surface(surface);
        body.set_face_surface(
            seed.face,
            FaceSurface::Shared {
                key,
                sense: geom_brep::FaceSense::ALONG,
            },
        )
        .unwrap();
        (body, seed.face)
    }

    /// **A face with no outline reads no support.** A lone vertex bounds no
    /// region: the unit cylinder about `z` and the plane `z = 0` through
    /// it reach past the vertex without bound along `y` and `x`, where the
    /// vertex alone would read `0` and `1`.
    #[test]
    fn a_face_with_no_outline_reads_no_support() {
        let frame = geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x());
        for (what, surface, e) in [
            (
                "cylinder",
                Surface::Cylinder {
                    frame,
                    radius: geom::Radius::fixture(1.0, Tol::witness()),
                },
                Vec3::unit_y(),
            ),
            ("plane", Surface::Plane { frame }, Vec3::unit_x()),
        ] {
            let (body, face) = lone_vertex_face(surface);
            let got = face_support_along(&body, face, Point3::origin(), e, band());
            assert!(
                got.is_none(),
                "the lone-vertex {what} reads support {got:?}"
            );
        }
    }

    /// **A spheroid's crest along a direction is its farthest point that
    /// way**, long and flat, at every slant.
    ///
    /// Mutant: the crest of the sphere of its greater radius.
    #[test]
    fn a_spheroids_crest_is_its_farthest_point() {
        let frame = geom::Frame::new(Point3::new(0.2, 0.1, -0.3), Vec3::unit_z(), Vec3::unit_x());
        for (a, c) in [(1.0, 1.5), (1.5, 1.0), (1.0, 100.0), (100.0, 1.0)] {
            let radii = geom::SpheroidRadii::fixture(a, c, Tol::witness());
            let surface = Surface::Spheroid { frame, radii };
            for tilt in [-1.5, -0.7, 0.0, 0.2, 1.1, core::f64::consts::FRAC_PI_2] {
                let (sin, cos) = f64::sin_cos(tilt);
                let e = Vec3::new(0.6 * cos, 0.8 * cos, sin);
                let crests = super::carrier_crests(&surface, &[e]).unwrap();
                assert_eq!(crests.len(), 1);
                let crest = &crests[0];
                let at = |p: Point3<f64>| (p - frame.origin()).dot(e);
                let what = format!("({a}, {c}) along {tilt}");
                let miss = geom_brep::implicit_residual(&surface, crest.point);
                assert!(miss.abs() < 1e-12 * a.max(c), "{what}: {miss} off");
                for i in 0..=400 {
                    let v = (f64::from(i) / 200.0 - 1.0) * core::f64::consts::FRAC_PI_2;
                    let p = surface.eval(f64::atan2(0.8, 0.6), v);
                    assert!(at(p) <= at(crest.point) + 1e-12 * a.max(c), "{what} at {v}");
                }
            }
        }
    }

    /// **A sphere zone's crest inside it is its support.** The unit
    /// sphere's cap below `z = 0.6` holds the equator: along `x` it
    /// reaches `1` at `(1, 0, 0)`, inside the face, past its rim's `0.8`.
    #[test]
    fn a_sphere_zones_interior_crest_is_its_support() {
        let (body, cap) = sphere_cap(0.6, Tol::witness());
        let got =
            face_support_along(&body, cap, Point3::origin(), Vec3::unit_x(), band()).expect("read");
        assert!(
            (got - 1.0).abs() < 1e-12,
            "the cap's support along x is {got}, not the equator's 1"
        );
    }

    /// **A sphere face ends where it reaches along its axis**, within a
    /// hundredth of the band: at its rim, whatever its cover, widened by
    /// what the rows may sit off, runs on to past it; at the axis's crest
    /// where the crest lies inside the face, off the rim; and at the crest
    /// where it lies on the rim. The unit sphere's caps below `z = 0` and
    /// `z = 0.6`, charted about `z`, about `−z`, whose low end is the rim,
    /// and about `x`. Red at the equator's rim with either end read off the
    /// cover alone.
    #[test]
    fn a_sphere_face_ends_where_it_reaches_and_not_where_its_cover_does() {
        let eps = Tol::witness().eps();
        let ends = |z: f64, axis: Vec3<f64>| {
            let frame = geom::Frame::new(Point3::origin(), axis, Vec3::unit_y());
            let (body, cap) = sphere_cap_framed(z, frame, Tol::witness());
            let cover = face_cover(&body, cap, band());
            let past = cover.as_ref().expect("covered").support(axis);
            let ends = match super::face_ends(&body, cap, &cover, band()) {
                Some(geom_brep::FaceEnds::Axial(ends)) => Some(ends),
                _ => None,
            };
            (ends.expect("a sphere face ends along its axis"), past)
        };
        for (z, axis, (lo, hi), at) in [
            (0.0, Vec3::unit_z(), (-1.0, 0.0), "the rim"),
            (0.6, Vec3::unit_z(), (-1.0, 0.6), "the rim"),
            (0.0, -Vec3::unit_z(), (0.0, 1.0), "the rim, its low end"),
            (0.6, -Vec3::unit_z(), (-0.6, 1.0), "the rim, its low end"),
            (0.0, Vec3::unit_x(), (-1.0, 1.0), "a crest on the rim"),
            (0.6, Vec3::unit_x(), (-1.0, 1.0), "a crest in the face"),
        ] {
            let ((a, b), _) = ends(z, axis);
            assert!(
                (a - lo).abs() < eps / 100.0 && (b - hi).abs() < eps / 100.0,
                "the cap below {z} ends at {at}: {a} to {b}, not {lo} to {hi}"
            );
        }
        let (_, past) = ends(0.0, Vec3::unit_z());
        assert!(past > eps, "the cover runs on past the rim by {past}");
    }

    /// **A cone face holding its apex reaches it.** The cone of
    /// half-angle `0.5` about `+z` from the origin, capped by its rim at
    /// `z = 1`: along `−z` the face reaches `0` at the apex, inside it,
    /// past its rim's `−1`.
    #[test]
    fn a_cone_face_holding_its_apex_reaches_it() {
        let (body, cap) = cone_cap(0.5, 1.0, Tol::witness());
        let got = face_support_along(&body, cap, Point3::origin(), -Vec3::unit_z(), band())
            .expect("read");
        assert!(
            got.abs() < 1e-12,
            "the cone's support along -z is {got}, not the apex's 0"
        );
    }

    /// **A torus face's support is read off its boundary and its
    /// carrier's extremes on it, not its cover.** On the `R = 2`,
    /// `r = 0.5` wall over `u ∈ [0.3, 1.9]`, `v ∈ [−0.7, 0.8]`:
    ///
    /// - along the outward normal of the meridian plane at `u = 1.9`,
    ///   the face reaches exactly `0`, on that meridian; the carrier's far
    ///   extreme along it stands at `u = 1.9 + π/2`, off the face, and the
    ///   near one, at `u = 1.9 − π/2`, is on it at `−(R + r)`. The support
    ///   reads `0` to rounding, where the cover's, its window widened by
    ///   the band, reads past the band's zero.
    /// - along the horizontal at azimuth `1.1`, inside the window, the
    ///   extreme is the carrier's own, `R + r`, on the outer equator
    ///   inside the face, past every boundary point.
    #[test]
    fn a_torus_faces_support_is_its_boundarys_or_its_carriers_extreme_on_it() {
        let (major, minor) = (2.0, 0.5);
        let (body, face) = torus_wall(
            Point3::origin(),
            Vec3::unit_z(),
            Vec3::unit_x(),
            major,
            minor,
            (0.3, 1.9),
            (-0.7, 0.8),
        );
        let band = band();
        let at = |phi: f64| Vec3::new(phi.cos(), phi.sin(), 0.0);
        let beside = at(1.9 + core::f64::consts::FRAC_PI_2);
        let support =
            face_support_along(&body, face, Point3::origin(), beside, band).expect("read");
        assert!(
            support.abs() < 1e-12,
            "beside the face the support is {support}, not the meridian's 0"
        );
        let cover = face_cover(&body, face, band).unwrap().support(beside);
        assert!(
            cover > band.zero(),
            "the cover reaches {cover} beside the face, inside the band's zero: \
             this row cannot tell the two readings apart"
        );
        let across =
            face_support_along(&body, face, Point3::origin(), at(1.1), band).expect("read");
        assert!(
            (across - (major + minor)).abs() < 1e-12,
            "across the face the support is {across}, not the outer equator's {}",
            major + minor
        );
    }

    /// A part of a face: the chart rectangle `us × vs` of the circle
    /// `(major, minor)` revolved about `z`, `ρ ≥ 0` over it.
    #[derive(Clone, Copy)]
    struct Part {
        radii: (f64, f64),
        us: (f64, f64),
        vs: (f64, f64),
    }

    /// The greatest of `p·cos θ + q·sin θ` over `θ` in the window.
    fn arc_max((p, q): (f64, f64), (lo, hi): (f64, f64)) -> f64 {
        use core::f64::consts::TAU;
        let at = |th: f64| p * th.cos() + q * th.sin();
        let crest = q.atan2(p);
        let near = crest + TAU * ((lo - crest) / TAU).ceil();
        let ends = at(lo).max(at(hi));
        if near <= hi {
            ends.max(p.hypot(q))
        } else {
            ends
        }
    }

    impl Part {
        /// The greatest `x·e` over it, in closed form: `ρ ≥ 0`, so at the
        /// azimuth whose `ρ`-coefficient `g` is greatest, and there it is
        /// `R·g` and one harmonic of the tube angle.
        fn reach(&self, e: Vec3<f64>) -> f64 {
            let (major, minor) = self.radii;
            let g = arc_max((e.x, e.y), self.us);
            major * g + arc_max((minor * g, minor * e.z), self.vs)
        }
    }

    /// A face of a carrier in its own frame, as chart rectangles.
    struct Charted {
        what: String,
        body: Body<f64>,
        face: FaceKey,
        parts: Vec<Part>,
        /// A lemon's `|R|/r`, the `s` its crest and apex meet at; NaN else.
        crossover: f64,
    }

    /// The part of the unit-framed sheet `(R, r)` on one side of its
    /// parallel at tube angle `v`, below it where `below`: bounded by that
    /// one circle, its apex interior and on no vertex.
    fn sheet_cap(major: f64, minor: f64, v: f64, below: bool) -> (Body<f64>, FaceKey) {
        use crate::euler::{MefSite, MevSite};
        use core::f64::consts::{FRAC_PI_2, PI};
        use geom::Curve3;
        use geom_brep::{
            CurveSelector, EdgeCurveSpec, EdgeDescriptionSpec, FaceSense, SurfacePair,
        };
        let tol = Tol::witness();
        let (rho, z) = (major + minor * v.cos(), minor * v.sin());
        let on = |u: f64| Point3::new(rho * u.cos(), rho * u.sin(), z);
        let c = Point3::new(0.0, 0.0, z);
        let mut body = Body::<f64>::new();
        let seed = body.mvfs(on(0.0), FaceSense::ALONG).unwrap();
        let plane = body.add_surface(Surface::Plane {
            frame: geom::Frame::new(c, Vec3::unit_z(), Vec3::unit_x()),
        });
        body.set_face_surface(
            seed.face,
            FaceSurface::Shared {
                key: plane,
                sense: FaceSense::ALONG,
            },
        )
        .unwrap();
        let sheet = body.add_surface(Surface::Spindle {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            sheet: geom::SpindleSheet::fixture(major, minor, tol),
        });
        let half = |u0: f64| EdgeCurveSpec {
            description: EdgeDescriptionSpec::Intersection {
                pair: SurfacePair::new(sheet, plane),
                selector: CurveSelector::Witness(on(u0 + FRAC_PI_2)),
            },
            carrier: geom_brep::StatedCurve::new(Curve3::circle(
                c,
                Vec3::unit_z(),
                geom_core::Size::fixture(rho),
                Vec3::unit_x(),
            )),
            param_start: u0,
            param_end: u0 + PI,
        };
        let lone = MevSite::Lone {
            r#loop: seed.r#loop,
        };
        let e = body.mev(lone, on(PI), half(0.0), tol).unwrap();
        let face = body
            .lifting_rechart_refusals_for_tests(|body| {
                body.mef(
                    MefSite::Chords {
                        he1: e.he_minus,
                        he2: e.he_plus,
                    },
                    half(PI),
                    FaceSurface::Shared {
                        key: sheet,
                        sense: FaceSense::of_same_sense(below),
                    },
                    tol,
                )
            })
            .unwrap()
            .face;
        crate::pcurves::mint_pcurves(&mut body, tol).unwrap();
        (body, face)
    }

    /// Faces of every kind with a smooth crest, each in the unit frame:
    /// caps by one circle, patches, and the rest of a carrier round a patch.
    fn charted_faces() -> Vec<Charted> {
        use crate::boxes::tests::{sheet_wall, sheet_wall_clockwise, torus_wall_clockwise};
        use core::f64::consts::{FRAC_PI_2, PI, TAU};
        type Window = (f64, f64);
        let (o, z, x) = (Point3::origin(), Vec3::unit_z(), Vec3::unit_x());
        let turn = (0.0, TAU);
        let mut all = Vec::new();
        let mut add = |what: String, (body, face), radii: Window, rects: Vec<(Window, Window)>| {
            all.push(Charted {
                what,
                body,
                face,
                parts: rects
                    .into_iter()
                    .map(|(us, vs)| Part { radii, us, vs })
                    .collect(),
                crossover: if radii.0 < 0.0 {
                    -radii.0 / radii.1
                } else {
                    f64::NAN
                },
            });
        };
        for at in [0.6_f64, -0.6] {
            add(
                format!("the sphere below {at}"),
                sphere_cap(at, Tol::witness()),
                (0.0, 1.0),
                vec![(turn, (-FRAC_PI_2, at.asin()))],
            );
        }
        // The rest of a carrier over tube angles `±end` round a patch.
        let rest = |us: Window, vs: Window, end: f64| {
            vec![
                ((us.1, us.0 + TAU), (-end, end)),
                (us, (-end, vs.0)),
                (us, (vs.1, end)),
            ]
        };
        let (major, minor) = (2.0, 0.5);
        for (us, vs) in [((0.3, 1.9), (-0.7, 0.8)), ((0.2, 5.9), (0.4, 2.6))] {
            add(
                format!("the torus patch {us:?} × {vs:?}"),
                torus_wall(o, z, x, major, minor, us, vs),
                (major, minor),
                vec![(us, vs)],
            );
            add(
                format!("the torus round {us:?} × {vs:?}"),
                torus_wall_clockwise(o, z, x, major, minor, us, vs),
                (major, minor),
                rest(us, vs, PI),
            );
        }
        // A lemon, an apple and a horn: patches of each, what is round
        // them (its apexes interior), and caps about one apex.
        for (kind, major) in [("lemon", -0.6), ("apple", 0.5), ("horn", 1.0)] {
            let end = geom::sheet_apex(major, 1.0).v;
            let part = |a: f64, b: f64| (a * end, b * end);
            for (us, vs) in [((0.3, 1.9), part(-0.4, 0.45)), ((0.2, 5.9), part(0.2, 0.8))] {
                add(
                    format!("the {kind} patch {us:?} × {vs:?}"),
                    sheet_wall(o, z, x, major, 1.0, us, vs),
                    (major, 1.0),
                    vec![(us, vs)],
                );
                add(
                    format!("the {kind} round {us:?} × {vs:?}"),
                    sheet_wall_clockwise(o, z, x, major, 1.0, us, vs),
                    (major, 1.0),
                    rest(us, vs, end),
                );
            }
            for (at, below) in [(0.8, false), (0.8, true), (-0.7, true)] {
                let v = at * end;
                add(
                    format!("the {kind} past {at}, below: {below}"),
                    sheet_cap(major, 1.0, v, below),
                    (major, 1.0),
                    vec![(turn, if below { (-end, v) } else { (v, end) })],
                );
            }
        }
        all
    }

    /// Unit directions in a carrier's frame: its axis both ways, near it,
    /// at and either side of each sheet's crossover of crest and apex
    /// (`s = |R|/r`: 0.6 on the lemon, 0.5 on the apple, 1 on the horn),
    /// and a spread.
    fn directions() -> Vec<Vec3<f64>> {
        let near = |s: f64| [-0.05, -1e-3, -3e-5, 0.0, 3e-5, 1e-3, 0.05].map(|d| s + d);
        let mut tilts = vec![1e-9, 1e-3, 0.3, 0.7, 0.8, 0.95, 0.999, 1.0 - 3e-5, 1.0];
        tilts.extend(near(0.6));
        tilts.extend(near(0.5));
        let mut all = vec![Vec3::unit_z(), -Vec3::unit_z()];
        for up in [1.0, -1.0] {
            for (i, &s) in tilts.iter().enumerate() {
                let phi = 0.4 + 2.4 * i as f64;
                let t = up * (1.0 - s * s).sqrt();
                all.push(Vec3::new(s * phi.cos(), s * phi.sin(), t));
            }
        }
        all
    }

    /// **Every support is its face's own extreme, and an aimed cover holds
    /// its face.** On each of [`charted_faces`], in one of two turned poses, along
    /// each of [`directions`] turned with it:
    ///
    /// - the support is the face's greatest `x·e` in closed form
    ///   ([`Part::reach`]). The boundaries are circles, so nothing in the
    ///   bound is loose. Too small is red where a crest or an apex the
    ///   face holds is dropped, too great where one it does not hold is
    ///   kept.
    /// - the greatest offset from a plane square to `e` is that extreme,
    ///   read from both sides ([`crate::query::offsets`]). From below it is
    ///   red where a crest that the face does not hold is claimed, and where
    ///   one that it holds is missed.
    /// - the cover aimed along `e` reaches as far, and along the next
    ///   direction no less than the face does.
    ///
    /// At a lemon's crossover itself the crest is at the apex to rounding,
    /// where the point door leaves it unread, so it is kept and the bound
    /// may stand past a face cut short of the apex.
    #[test]
    fn every_support_is_its_faces_extreme_and_an_aimed_cover_holds_it() {
        let unit = |v| {
            geom_core::UnitVec3::new(v, geom_core::test_support::StandIn::Reading, band()).unwrap()
        };
        let pose = |axis: Vec3<f64>, angle: f64, by: Vec3<f64>| {
            geom_core::RigidMotion::translation(by)
                .unwrap()
                .compose(geom_core::RigidMotion::rotation(unit(axis), angle).unwrap())
                .unwrap()
        };
        let poses = [
            pose(Vec3::new(1.0, 2.0, -0.5), 1.1, Vec3::new(3.0, -2.0, 1.0)),
            pose(Vec3::new(-0.3, 0.4, 1.0), 2.7, Vec3::new(-1.0, 5.0, 2.0)),
        ];
        let mut wrong = Vec::new();
        for (n, charted) in charted_faces().into_iter().enumerate() {
            let p = n % poses.len();
            let at = &poses[p];
            let iso = crate::Isometry::Proper(*at);
            let turned = crate::transform::map_isometry(&charted.body, &iso).unwrap();
            let map = iso.to_affine();
            let origin = map.transform_point(Point3::origin()) - Point3::origin();
            let reads: Vec<_> = directions()
                .into_iter()
                .map(|local| {
                    let own = charted.parts.iter().map(|part| part.reach(local));
                    let e = map.transform_vec(local);
                    let far = own.fold(f64::NEG_INFINITY, f64::max) + origin.dot(e);
                    (local, e, far)
                })
                .collect();
            for (i, &(local, e, far)) in reads.iter().enumerate() {
                let mut hold = |what: &str, got: Option<f64>, far: f64, tight: bool| {
                    let good =
                        got.is_some_and(|got| got > far - 1e-9 && (!tight || got < far + 1e-9));
                    if !good {
                        wrong.push(format!(
                            "{}, pose {p}, along {local:?}: {what} {got:?}, the face {far}",
                            charted.what
                        ));
                    }
                };
                let s = local.x.hypot(local.y);
                let tight = (s - charted.crossover).abs() >= 1e-12 || charted.crossover.is_nan();
                let support =
                    face_support_along(&turned, charted.face, Point3::origin(), e, band());
                hold("support", support, far, tight);
                let from = map.transform_point(Point3::new(0.3, -0.2, 0.7));
                let read = crate::query::offsets(
                    &turned,
                    crate::query::OffsetOf::Face(charted.face),
                    (from, unit(e)),
                    band(),
                )
                .unwrap()
                .max;
                let far_from = far - (from - Point3::origin()).dot(e);
                hold("greatest offset, above", Some(read.above), far_from, tight);
                // Turned over, a bound from below is held as one from above.
                let short = far_from - read.below;
                hold("greatest offset, below", Some(short), 0.0, tight);
                let aimed = face_cover_toward(&turned, charted.face, band(), unit(e)).unwrap();
                hold("aimed cover", Some(aimed.support(e)), far, tight);
                let (_, beside, far) = reads[(i + 1) % reads.len()];
                hold(
                    "aimed cover beside",
                    Some(aimed.support(beside)),
                    far,
                    false,
                );
            }
        }
        assert!(
            wrong.is_empty(),
            "{} wrong: {:#?}",
            wrong.len(),
            &wrong[..wrong.len().min(20)]
        );
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod face_reach_below_rows {
    use crate::euler::MevSite;
    use geom_core::{Point3, Tol};

    /// **A lone vertex is a point of its face, read as one.** A cone of
    /// height 1 and base radius 0.1 (half-angle `atan 0.1`), its cap
    /// bounded by the base circle ([`crate::test_support_fixtures::cone_cap`]),
    /// its apex held as a lone vertex (a ruling from the circle to the
    /// apex, killed into a ring). Read from a point of the base circle, the
    /// face's far point is the apex, `√1.01 ≈ 1.005` off; the circle's far
    /// point is `0.2` off. The reach from below is the apex's distance. Red
    /// under the mutant that passes a lone vertex over, which returns `0.2`
    /// (sound, five times low, and an arm that straddles where the face's
    /// reach decides).
    #[test]
    fn a_cone_caps_apex_held_lone_is_its_far_point() {
        let tol = Tol::witness();
        let (mut body, face) = crate::test_support_fixtures::cone_cap(0.1_f64.atan(), 1.0, tol);
        let he = body.proven_face(face).half_edges()[0];
        let strut = body
            .mev_line(MevSite::Fan { he1: he, he2: he }, Point3::origin(), tol)
            .expect("a ruling from the circle to the apex");
        body.kemr(strut.he_plus, strut.he_minus)
            .expect("the ruling killed into a ring at the apex");
        let pivot = Point3::new(0.1, 0.0, 1.0);
        let below = super::face_reach_below(&body, face, pivot)
            .expect("a reach from below")
            .length();
        let apex = 1.01_f64.sqrt();
        assert!(
            (below - apex).abs() < 1e-9,
            "the reach from below is the apex's distance {apex}, not the circle's 0.2: {below}"
        );
    }
}
