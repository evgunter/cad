//! **Is a chart rectangle of a face's carrier inside the face, outside
//! it, or neither?** The region is read off the face's edges on their
//! own carriers, in model space, and the point-in-face doors; no chart
//! polygon is drawn (`[intrinsic]`, `[one-way.readings]`).
//!
//! A cell is the image on the carrier of a rectangle of its stored
//! chart: a connected patch. [`cell_region`] answers in two steps.
//!
//! 1. **Boundary-free.** The patch lies in the ball about its centre
//!    station whose radius bounds the patch's enclosure. Every
//!    non-seam boundary edge, and every vertex of the face, is decided
//!    clear of that ball in metres, each on its own carrier
//!    (`containment::held_arc_floor`: a line or a
//!    circle by its cover's nearest distance, any other carrier by that
//!    and then piece by piece), past the trim's certified error there
//!    ([`StopError`]): how far the trim, as the point door reads it, may
//!    lie from the face's carrier, on a spline face from the stop itself,
//!    or the band where no reading certifies it. An edge's 3-D box is never read: a
//!    long diagonal edge's box covers every cell beside it. So is every
//!    singular point of the carrier, at the band, which a patch can be
//!    connected through without being connected in the face: a cone's
//!    apex, and on a torus the axis, where a spindle or horn torus meets
//!    itself. A cell nearer a cone's apex than that, whose ball does not hold
//!    it, may be read outside the face, and not inside ([`off_the_apex`]).
//! 2. **Witness.** A connected patch that meets no point of the face's
//!    trim on its carrier and no singular point of it lies wholly in one
//!    component of the carrier minus the trim, so wholly in the face
//!    or wholly out of it. A seam is no boundary: the face lies on both
//!    sides of it. The centre station, placed by the face's
//!    point-in-face door ([`crate::contfp`] on a plane,
//!    [`crate::contain::curved_face_placement`] on a curved carrier, whose
//!    sphere and torus regions read a boundary arc on a spline), says
//!    which, at the band its trim's certified error sets
//!    ([`placement_band`]); a
//!    station the curved door reads off its own carrier is the kernel's
//!    defect, and panics. A spline face's station is placed by its chart
//!    point ([`side_of_station`]), off the trim by the reading's rounding
//!    alone where its stops' errors are certified ([`chart_clearance`]).
//!
//! Anything else is [`CellRegion::Undecided`]: an edge not decided
//! clear (in the band, poisoned, or genuinely crossing), a station the
//! door places on the boundary or does not read, a refusal of either
//! door. Every one of those keeps the cell, which is the direction a
//! subdivision consumer's looseness has to run.
//!
//! **A second reading: a set of the carrier read about a piece**
//! ([`near_is_free`], then [`witness`]): every carrier point within a reach of a
//! piece (an edge's carrier over a span, or a point), the piece lying
//! within that reach of the carrier ([`Near`]). It takes the same two
//! steps: each stop is cleared by the ball about the piece's middle that
//! holds the set, as a cell's is, or else by the piece's own distance to
//! it from below, less the reach ([`clears_every_stop`]), and one station
//! says on which side the set lies.
//!
//! **A third: a path of the face's chart** ([`path_on_face`]), the image of
//! the segment between two chart places ([`FacePath`]). It takes the two
//! steps too, and is connected on any carrier, so it asks nothing of the
//! carrier's shape. It says only that the path is in the face: a reader of
//! a distance from above needs one path, and one from below every carrier
//! point near the piece, which is the second reading's.
//!
//! The doors read a body at any certifying scalar `T`. The station is
//! evaluated at `T`, its chart point a place handed over as an `f64`, and
//! the point-in-face doors place it at `T`. The ball is interval
//! arithmetic: the carrier, the station and every boundary feature are
//! lifted through [`Interval::from_certified`], which keeps every bound
//! at `T = Interval`.

use geom::Surface;
use geom_brep::RunEdge;
use geom_core::interval::Interval;
use geom_core::{Band, Bounds, CertifiedBounds, Decide, Margin, Point3, Sign, Vec3};

use crate::Body;
use crate::clearance::{longest_between, piece_off_plane};
use crate::contain::{CurvedPlacement, FaceContainment, FaceReader, contfp};
use crate::containment::{conic_floor, held_arc_floor};
use crate::entity::FaceKey;
use crate::live::BoundaryMember;
use crate::spline_region::ChartSide;
use crate::validate::decide;

geom_core::decisions! {
    /// What a cell's distance floor is read against, one row per kind of
    /// thing it keeps off.
    pub enum CellRegionRead {
        /// The ball stands off a vertex.
        ///
        /// The rows a feature is decided clear of a [`Ball`] on, a
        /// cell's patch's or that of a set read about a piece: metres
        /// from the ball's centre to the feature, less the ball's
        /// radius, one row per reading so their populations stay
        /// apart. Only a definite `Positive`
        /// clears. A stop whose error is certified
        /// ([`StopError::Certified`]) is decided on no row: its
        /// distance's certified low end is compared with that error
        /// ([`stop_clear`]).
        ///
        /// A vertex's point.
        VertexGap,
        /// The ball stands off a straight edge.
        SegmentGap,
        /// The ball stands off a conic edge.
        ConicGap,
        /// The ball stands off a pieced edge's.
        BallGap,
        /// The cell stands off the chart's singular point.
        SingularGap,
        /// A piece near the carrier stands off the stop.
        ///
        /// A stop read against a set of the carrier about a piece
        /// ([`clears_every_stop`]): metres from the piece to the stop, from
        /// below, less the set's reach. The distance is the stop's own, or
        /// first one the caller holds of the whole trim
        /// ([`Reach::apart`]): a margin recorded here for that one is no
        /// single stop's, and is the lesser. A run's high end is asked
        /// here too, to end it: metres between a point of the piece and
        /// one of the stop, less the reach.
        NearGap,
        /// A piece stands off a cone's apex plane.
        ///
        /// The plane through the apex square to the axis, read against
        /// a piece ([`cuts_in_one_piece`]): metres from the piece to
        /// the plane, from below, less the set's reach.
        ApexPlaneGap,
    }
}

/// The edge rows, by the carrier the floor was read on: a line edge's
/// segment; a circular or elliptic edge's middle point ([`conic_floor`])
/// and its cover, and an elliptic one's pieces past it; a spiric or spline edge's cover, and its pieces past
/// it. A walk's piece decisions count on its carrier's row.
const ARC_ROWS: FloorRows = FloorRows {
    segment: CellRegionRead::SegmentGap,
    conic: CellRegionRead::ConicGap,
    ball: CellRegionRead::BallGap,
};

/// **The rows an arc's distance floor is decided on**, one per carrier
/// it reads ([`crate::containment::ArcFloor::clears_as`]).
#[derive(Clone, Copy, Debug)]
pub(crate) struct FloorRows {
    /// A line edge's.
    pub(crate) segment: CellRegionRead,
    /// A circular or elliptic edge's.
    pub(crate) conic: CellRegionRead,
    /// A spiric or spline edge's.
    pub(crate) ball: CellRegionRead,
}

/// What [`cell_region`] says about one cell of a face's carrier.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CellRegion {
    /// The patch meets no boundary of the face and its station is in
    /// the face: every point of the patch is a point of the face's
    /// interior.
    Inside,
    /// The patch meets no boundary of the face and its station is out
    /// of the face: no point of the patch is a point of the face.
    Outside,
    /// Neither was decided.
    Undecided,
}

/// **The verdict on the cell `u × v` of `face`'s stored chart**, or of the
/// cover of a closed spline chart.
///
/// `u` and `v` are closed ranges of the face's own carrier parameters,
/// the chart [`Surface::eval`] reads. A face that does not resolve, a
/// loop that does not walk, and a carrier with no point door are all
/// [`CellRegion::Undecided`].
// bounds: quadrature — M5 PR 11, the certified-quadrature plumbing: the clearance engine's door
// (its own ledger paragraph in real.rs), lifting through Interval::from_certified
pub fn cell_region<T: geom_brep::ScalarLanes + CertifiedBounds>(
    body: &Body<T>,
    face: FaceKey,
    u: (f64, f64),
    v: (f64, f64),
    band: Band,
) -> CellRegion {
    let Some(Ok(stored)) = body.face(face).map(|f| f.surface()) else {
        return CellRegion::Undecided;
    };
    cell_region_lifted(
        &FaceReader::once(body, face),
        (
            stored,
            &geom_core::scalar_map::Reads::read_brackets(stored),
            &lift_boundary(body, face, band),
        ),
        u,
        v,
        band,
    )
}

/// **A cell's centre station**: the midpoint of each parameter range,
/// the one station both a cell's region verdict and the minimum walk's
/// witness are read at.
pub(crate) fn centre(u: (f64, f64), v: (f64, f64)) -> (f64, f64) {
    (geom::mid_param(u.0, u.1), geom::mid_param(v.0, v.1))
}

/// [`cell_region`] with the face's stored carrier, its lift and its
/// lifted boundary ([`lift_boundary`]) in hand, for a caller that asks
/// many cells of one face.
///
/// The station is placed at `T` only for a cell already decided clear
/// of the boundary: the clear tests read its lift, which at `T` is the
/// lift of the station evaluated at `T`, bound for bound, so a cell that
/// stops there never builds a value of `T`.
// bounds: quadrature — M5 PR 11, the certified-quadrature plumbing: the clearance engine's door
// (its own ledger paragraph in real.rs), lifting through Interval::from_certified
pub(crate) fn cell_region_lifted<T: geom_brep::ScalarLanes + CertifiedBounds>(
    reader: &FaceReader<'_, T>,
    (stored, surface, boundary): (&Surface<T>, &Surface<Interval>, &[BoundaryStop]),
    u: (f64, f64),
    v: (f64, f64),
    band: Band,
) -> CellRegion {
    let (mu, mv) = centre(u, v);
    let station = surface.eval_at(mu, mv);
    let ball = Ball::holding(station, surface.rect_enclosure(u, v));
    let clear_as =
        |row: CellRegionRead, distance: Interval| clear_at_band(row, distance, ball.reach, band);
    let side = if clear_of_singular(surface, station, &clear_as) {
        Sides::Both
    } else if off_the_apex(surface, ball, band) {
        Sides::OutsideAlone
    } else {
        return CellRegion::Undecided;
    };
    if !clear_of_boundary(boundary, ball, band) {
        return CellRegion::Undecided;
    }
    match (witness(reader, (stored, boundary), (mu, mv), band), side) {
        // It would be as right, but `Inside` is asked for something else.
        // `Outside` says that the face is not there, and its readers drop
        // the cell or its station by it. `Inside` is a proof: that two faces
        // cross (`injective::shown_to_cross`), or that a face stands within
        // the band of another there. Two faces that share an apex are
        // conceded to touch within the band of it, and a crossing shown
        // inside that concession is a question that nothing has asked for
        // yet. So the two bars differ on purpose.
        (CellRegion::Inside, Sides::OutsideAlone) => CellRegion::Undecided,
        (region, _) => region,
    }
}

/// **Which sides a cell may be read on**, by how far it stands from its
/// carrier's singular points.
#[derive(Clone, Copy, Debug)]
enum Sides {
    /// Past the band of each ([`clear_of_singular`]).
    Both,
    /// Nearer a cone's apex, and off it ([`off_the_apex`]).
    OutsideAlone,
}

/// **Step 2, the witness**: the station at `(u, v)` of the face's stored
/// chart, placed by its point door ([`place`]) at the band its trim's
/// certified error sets ([`placement_band`]), names the side of a set
/// step 1 decided clear of every stop. The station lies in that set, so
/// it lies past each stop's own error. The door reads it at the worst of
/// those errors, so where they differ it may still place the station on
/// the trim (`OnEdge`, `OnVertex`). That answer names no side, so the set
/// is undecided; so it is where the door does not read the station.
///
/// This asks on which side of the trim the station's own place of the chart
/// lies, where [`station_region`] asks whether its point is in the face. The
/// two part where a spline carrier meets itself or folds: a point there lies
/// on two sheets, and is in the face where either is. So a spline face's
/// station is placed in its chart ([`side_of_station`]), on a closed one at
/// each of its places a period apart. No foot has to be searched for, which
/// beside a side that is a point takes seconds.
// bounds: quadrature — M5 PR 11, the certified-quadrature plumbing: the clearance engine's door
// (its own ledger paragraph in real.rs); no bracket of T is branched on, the bound carries the
// body to the point door
pub(crate) fn witness<T: geom_brep::ScalarLanes + CertifiedBounds>(
    reader: &FaceReader<'_, T>,
    (stored, boundary): (&Surface<T>, &[BoundaryStop]),
    (u, v): (f64, f64),
    band: Band,
) -> CellRegion {
    if stored.spline_chart().is_some() {
        return side_of_station(reader, (stored, boundary), (u, v), band);
    }
    let at = placement_band(stored, boundary, band);
    match place(reader, stored, stored.eval_at(u, v), (band, at)) {
        Some(FaceContainment::In) => CellRegion::Inside,
        Some(FaceContainment::Out) => CellRegion::Outside,
        Some(FaceContainment::OnEdge(_) | FaceContainment::OnVertex(_)) | None => {
            CellRegion::Undecided
        }
    }
}

/// **What a spline trim's cuts may be off by, in metres**
/// ([`chart_clearance`]): sixteen unit roundoffs of the session box's extent,
/// 1.8e-12. A number of this reading's own, over what its row measures on its
/// charts, and no bound on every chart.
///
/// It is not the run's admission floor
/// ([`geom_core::tolerance::ADMISSION_FLOOR`]), which allows for a length as
/// long as the box's diagonal and comes near the whole band at the least `ε`:
/// a station held that far off its trim is placed nowhere beside it.
// bare-rounding: re-pose — the door reads the trim's cuts at the body's scalar; read at Interval
// they need no allowance (work/embed/a-spline-faces-door-is-placed-past-a-floor-because-it-reads-at-f64.md).
pub(crate) const CHART_ROUNDING: f64 =
    16.0 * geom_core::running::UNIT_ROUNDOFF * geom_core::tolerance::SESSION_BOX_EXTENT;

/// **How far off its trim a spline face's station must lie to be placed by
/// its chart point** ([`crate::spline_region::spline_chart_placement`]),
/// where that door may place it. The station is a point of a known sheet of
/// the chart, so no foot is looked for, and a sheet that passes near it has
/// no say.
///
/// It is the reading's rounding alone. Step 1 has cleared the set past every
/// stop's certified error ([`StopError`]), and each point of the trim as
/// read lies within some stop's error of it, so the set meets none of them.
/// What is left is what the trim's cuts are off by, which
/// [`CHART_ROUNDING`] is over
/// (`spline_stops::rows::the_trims_cuts_round_under_the_chart_rounding`).
///
/// `None`, and the station is placed at the band, in the chart too:
/// - where a stop was cleared at the band, which says nothing of where its
///   image lies;
/// - on a chart with a collapsed side: no case is known where the argument
///   fails there, and no row has tried it;
/// - on a face that uses an edge twice, a seam or a strut, which is no stop.
///   The trim holds such an edge's two rows, each certified for itself, and
///   where they part the parity between them reads as if the face were not
///   there.
fn chart_clearance<T: Decide>(
    body: &Body<T>,
    face: FaceKey,
    (surface, boundary): (&Surface<T>, &[BoundaryStop]),
    band: Band,
) -> Option<Band> {
    let twice = |member| {
        matches!(member, BoundaryMember::Edge { edge: e, .. }
            if e.certified().is_some() && used_twice(body, face, e.record()))
    };
    let floor = CHART_ROUNDING;
    (surface.spline_chart().is_some()
        && certified_worst(boundary).is_some()
        && geom_brep::chart_singularity::singular_points(surface).is_empty()
        && !body.face(face)?.boundary().any(twice)
        && floor < band.escalate())
    .then(|| Band::new(0.5 * floor, floor).ok())
    .flatten()
}

/// Whether both of an edge's uses are `face`'s: a seam or a strut.
fn used_twice<T: geom_core::Real>(body: &Body<T>, face: FaceKey, e: &crate::entity::Edge) -> bool {
    [e.he_plus, e.he_minus]
        .into_iter()
        .all(|he| body.face_of_linked(he) == face)
}

/// The greatest error of a boundary's stops, where every one carries one
/// ([`StopError::Certified`]).
fn certified_worst(boundary: &[BoundaryStop]) -> Option<f64> {
    boundary.iter().try_fold(0.0_f64, |worst, stop| match stop {
        BoundaryStop::Vertex(_, StopError::Certified(m))
        | BoundaryStop::Arc(_, StopError::Certified(m)) => Some(worst.max(*m)),
        _ => None,
    })
}

/// **Where the face's point door places the point `(u, v)` of `face`'s
/// stored chart**, or of a closed spline chart's cover
/// ([`geom_brep::eval_at_in_cover`]): [`crate::contfp`] on a plane,
/// [`crate::contain::curved_face_placement`] on a curved carrier. `None`
/// for a face that does not resolve, a door that refuses, and a curved
/// door's unread remainder.
///
/// This asks whether the station's point is in the face, by whichever sheet
/// of the carrier; on which side of the trim its own place lies is
/// [`witness`]'s question.
///
/// # Panics
///
/// In every build, where the curved door reads the station definitely
/// off an analytic face's carrier (a sphere, cylinder, cone, torus or
/// ruled carrier): the station is a point of the face's own chart, so
/// that is the kernel's defect. A spline face's off-carrier reading is
/// `None` instead (the cell kept): its station has no premise check (not
/// [`geom_brep::is_analytic`]), and the spline region's search is the only
/// reading of it, which the door could not settle.
// bounds: quadrature — M5 PR 11, the certified-quadrature plumbing: the clearance engine's door
// (its own ledger paragraph in real.rs), lifting through Interval::from_certified
pub fn station_region<T: geom_brep::ScalarLanes + CertifiedBounds>(
    body: &Body<T>,
    face: FaceKey,
    uv: (f64, f64),
    band: Band,
) -> Option<FaceContainment> {
    station_point(&FaceReader::once(body, face), uv, band)
}

/// [`station_region`] through `reader`.
// bounds: quadrature — M5 PR 11, the certified-quadrature plumbing: the clearance engine's door
// (its own ledger paragraph in real.rs), lifting through Interval::from_certified
fn station_point<T: geom_brep::ScalarLanes + CertifiedBounds>(
    reader: &FaceReader<'_, T>,
    uv: (f64, f64),
    band: Band,
) -> Option<FaceContainment> {
    let surface = reader.body().face(reader.face())?.surface().ok()?;
    let station = geom_brep::eval_at_in_cover(surface, uv, band);
    place(reader, surface, station, (band, band))
}

/// **Where `face` holds the place `(u, v)` of its stored chart**, or of the
/// cover of a closed spline chart, on the sheet that place lies on: what the
/// walk admits a crossing's stations by.
///
/// [`station_region`] asks of the place's point, and a spline carrier may meet
/// itself, so that point can be in the face by another sheet while the place
/// lies off the trim. A crossing names places, and one off the trim is no
/// place of the face. So a spline face's station is placed in its chart
/// ([`crate::spline_region::spline_chart_placement`]).
///
/// **Where the chart gives no side**, on the trim or too near it, the point's
/// answer is taken, but for one: an interior point of the face that is not
/// this place's ([`is_its_foot`]). An analytic chart is one to one off its
/// singular points, up to its turns, so there the point's answer is the
/// place's.
///
/// **What is left to the point**: that a place the chart gives no side, whose
/// point is in the band of an edge or a vertex of the face, is on it. The
/// chart may give no side to a place many times the band off the trim
/// ([`crate::spline_region::ChartSide::Near`]), and there the edge may be
/// another sheet's.
///
/// It is not [`witness`], which places a station of a set already cleared of
/// the trim and gives no answer for one on it.
///
/// # Panics
///
/// As [`station_region`] does.
// bounds: quadrature — M5 PR 11, the certified-quadrature plumbing: the clearance engine's door
// (its own ledger paragraph in real.rs), lifting through Interval::from_certified
pub fn station_on_its_sheet<T: geom_brep::ScalarLanes + CertifiedBounds>(
    body: &Body<T>,
    face: FaceKey,
    uv: (f64, f64),
    band: Band,
) -> Option<FaceContainment> {
    station_in_chart(&FaceReader::once(body, face), uv, band)
}

/// [`station_on_its_sheet`] through `reader`.
// bounds: quadrature — M5 PR 11, the certified-quadrature plumbing: the clearance engine's door
// (its own ledger paragraph in real.rs), lifting through Interval::from_certified
pub(crate) fn station_in_chart<T: geom_brep::ScalarLanes + CertifiedBounds>(
    reader: &FaceReader<'_, T>,
    uv: (f64, f64),
    band: Band,
) -> Option<FaceContainment> {
    let (body, face) = (reader.body(), reader.face());
    let surface = body.face(face)?.surface().ok()?;
    let by_its_point = || station_point(reader, uv, band);
    if surface.spline_chart().is_none() {
        return by_its_point();
    }
    let bands = crate::spline_trim::ChartBands {
        chart: band,
        clear: None,
    };
    match crate::spline_region::spline_chart_placement(body, face, uv, bands) {
        ChartSide::In => Some(FaceContainment::In),
        ChartSide::Out => Some(FaceContainment::Out),
        ChartSide::Near(_) | ChartSide::Unread => match by_its_point()? {
            // Not decided to be its own foot, the station has no answer.
            FaceContainment::In => match is_its_foot(body, face, uv, band) {
                Ok(true) => Some(FaceContainment::In),
                Ok(false) | Err(_) => None,
            },
            at => Some(at),
        },
    }
}

/// **Whether the place of the face that puts the point of `uv` in it is shown
/// to be `uv`'s own**: the foot the point door found in the trim, and the chart
/// between the two one point of the wall, its patch over the rectangle they
/// span decided within the band of the station.
///
/// # Errors
///
/// The chart's distance from the station that no band decides.
// bounds: quadrature — M5 PR 11, the certified-quadrature plumbing: the clearance engine's door
// (its own ledger paragraph in real.rs), lifting through Interval::from_certified
pub(crate) fn is_its_foot<T: geom_brep::ScalarLanes + CertifiedBounds>(
    body: &Body<T>,
    face: FaceKey,
    (u, v): (f64, f64),
    band: Band,
) -> Result<bool, geom_core::Escalation<crate::clearance::ClearanceRead>> {
    let Some(Ok(surface)) = body.face(face).map(|f| f.surface()) else {
        return Ok(false);
    };
    let station = geom_brep::eval_at_in_cover(surface, (u, v), band);
    let read = crate::spline_region::spline_face_placement(body, face, station, band);
    let Ok((_, Some(foot))) = read else {
        return Ok(false);
    };
    let lifted: Surface<Interval> = geom_core::scalar_map::Reads::read_brackets(surface);
    let (Some(chart), Some(stored)) = (lifted.spline_chart(), surface.spline_chart()) else {
        return Ok(false);
    };
    // The place's copy beside the foot, which is in the knot domain.
    let (u, v) = geom_brep::copy_beside(stored, (u, v), foot.uv, band);
    let span = |a: f64, b: f64| (a.min(b), a.max(b));
    let centre = lifted.eval_at(u, v);
    let Some(net) = chart.rect_net(span(u, foot.uv.0), span(v, foot.uv.1)) else {
        return Ok(false);
    };
    for p in net {
        let off = Margin::of((p - centre).norm());
        // question-mark: not-a-search — every point has to be decided within the band, so one
        // that is not, undecided or past it, leaves the foot unshown whatever the others read.
        if decide(crate::clearance::ClearanceRead::SelfGap, off, band)? != Sign::Zero {
            return Ok(false);
        }
    }
    Ok(true)
}

/// `held` is the band the station's premise (it lies on the face's own
/// carrier) is checked at, the verdict's; `band` the one the door places
/// it at ([`placement_band`]).
fn place<T: geom_brep::ScalarLanes>(
    reader: &FaceReader<'_, T>,
    surface: &Surface<T>,
    station: Point3<T>,
    (held, band): (Band, Band),
) -> Option<FaceContainment> {
    let (body, face) = (reader.body(), reader.face());
    crate::held::Held::constructed(station, "a station of the face's own stored chart")
        .check(surface, held);
    match *surface {
        Surface::Plane { frame, .. } => {
            let normal = frame.axis();
            contfp(body, face, normal, station, band).ok()
        }
        _ => match reader.curved_placement(station, band).ok()? {
            CurvedPlacement::Trim(at) => at,
            // A spline chart's station is read by the spline region's own
            // search (hull cells and feet), and `Held::check` does not
            // read a spline: that search is the only reading of it, so
            // its off-carrier answer is a reading the door could not
            // settle, not a contradiction of a checked premise. The cell
            // is kept, the direction a subdivision consumer's looseness
            // runs. An analytic carrier's station is the face's own
            // chart's (`constructed`), which `Held::check` reads in debug
            // and the closed form decides here, so its off-carrier reading
            // is the kernel's defect, as at every held door, never a
            // reading of `Out`.
            CurvedPlacement::OffCarrier => {
                if !geom_brep::is_analytic(surface) {
                    return None;
                }
                unreachable!(
                    "cell region: face {face:?}: a station of the face's own stored chart reads \
                     definitely off its carrier. {}",
                    geom_core::kernel_defect_ending!()
                )
            }
        },
    }
}

/// **The band the centre of a cell clear of the whole trim is placed
/// at** by the point door: the trim's certified error where every stop
/// carries one ([`StopError::Certified`]), its greatest the band's top;
/// else `band`. The cell's ball is decided clear of every stop past that
/// stop's error, so the centre stands farther than the band's top from
/// the trim as the door reads it, and the door's own decision against
/// the trim falls past the band either way; the bottom (`m/2`) is a
/// place for the band's zero below its top, which no decision of a
/// centre so placed reads.
///
/// A chart's singular point is no reason for `band` on a sphere, whose
/// region is read in space, a ring torus, which stays off its axis, or a
/// cone. A cone's door reads which nappe the centre is on once, by the sign
/// of its own height over the apex, and refuses where that height is within
/// the band returned ([`crate::ruled_region`]). The centre lies on the carrier,
/// so past any rounding that sign is the nappe, and the band's bottom is half an edge's certified
/// error, never under half the `ε` it was certified at. An edge's nappe is
/// read past the band's top, no less than the edge's own distance from the
/// carrier. So the apex is not asked to be far:
/// - a cell read `Inside` and a set about a piece hold no point within
///   `band` of it ([`clear_of_singular`], [`cuts_in_one_piece`]), though on a
///   flat cone the centre's height may be;
/// - a cell read `Outside` may be as near it as its own ball allows
///   ([`off_the_apex`]). Its centre is off every stop past the stop's error,
///   the apex among them where the face has it for a vertex;
/// - a path's station ([`path_on_face`]) may be as near the apex as the
///   apex's own error as a stop. The door reads a point against the face's
///   vertices first, and the apex is one wherever the face holds it (tier
///   3's `ChartSingularityNotAVertex`). So a station within the band
///   returned of it is read on the trim, or refused, and never on a side.
///
/// Where the trim's error is past `band` the door is handed `band`, whose
/// top is then under what an edge may stand off the carrier. Tier 3 refuses
/// such an edge, at a tenth of that, and the door's readings of a parallel
/// leg rest on it
/// ([`geom_brep::curve_pair::on_surface::Square::reach`]).
///
/// **The top is read a second time**, by the door's skip of an edge that
/// stands clear of a leg (`region::past_twice_the_band`): it takes every edge
/// to lie within the top of the carrier, its ends within it of their vertices.
/// So the top is no less than the worst stop's error, and a finer one would
/// answer a wrong side there with nothing refused. An edge that is no stop (a
/// seam) is no edge of the door's region either, which leaves out each edge
/// that the face lies on both sides of.
///
/// A spindle sheet's is `band` whatever its trim certifies, and so is a
/// spline face's, whose errors are spent another way ([`chart_clearance`]).
pub(crate) fn placement_band<T: geom_core::Real>(
    surface: &Surface<T>,
    boundary: &[BoundaryStop],
    band: Band,
) -> Band {
    let at_the_band = matches!(
        surface,
        Surface::Spindle { .. } | Surface::Nurbs(_) | Surface::Approx(_)
    );
    match certified_worst(boundary) {
        Some(worst) if worst > 0.0 && worst < band.escalate() && !at_the_band => {
            Band::new(worst / 2.0, worst).unwrap_or(band)
        }
        _ => band,
    }
}

/// **A ball that holds a set of a face's carrier**: a cell's patch, about
/// a station of it ([`Ball::holding`]), or a set read about a piece, about
/// the piece's middle ([`NearPiece::ball`]). Both the centre and the radius
/// are interval arithmetic, so a feature this decides clear of the ball
/// meets no point of the set.
///
/// It reads features already lifted to [`Interval`], each past the error
/// its reader gives ([`stop_clear`]). A stop of a face's boundary is read
/// past its own; `injective::Local::of`, which keeps a cell's local
/// boundary, reads every feature at the band ([`StopError::Band`]), so it
/// keeps more features than placement drops; keeping a feature only widens
/// what that reader asks.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Ball {
    centre: Point3<Interval>,
    reach: Interval,
}

impl Ball {
    /// The ball about `centre` that holds the box `patch`.
    pub(crate) fn holding(centre: Point3<Interval>, patch: Point3<Interval>) -> Self {
        Self {
            centre,
            reach: (patch - centre).norm(),
        }
    }

    /// The radius, in metres.
    pub(crate) fn reach(self) -> Interval {
        self.reach
    }

    /// Is the point decided clear of the ball, past `error`
    /// ([`stop_clear`])?
    pub(crate) fn clear_of_point(self, p: Point3<Interval>, error: StopError, band: Band) -> bool {
        let distance = (p - self.centre).norm();
        stop_clear(CellRegionRead::VertexGap, distance, self.reach, error, band)
    }

    /// Is the edge decided clear of the ball, past `error`
    /// ([`stop_clear`])? A conic is asked first off its middle point
    /// ([`conic_floor`]), and then, as every edge is, by its cover.
    pub(crate) fn clear_of_edge(
        self,
        edge: &RunEdge<Interval>,
        error: StopError,
        band: Band,
    ) -> bool {
        let clear = |row, distance| stop_clear(row, distance, self.reach, error, band);
        conic_floor(edge, self.centre).is_some_and(|d| clear(ARC_ROWS.conic, d))
            || held_arc_floor(edge, self.centre)
                .is_some_and(|floor| floor.clears_as(ARC_ROWS, clear))
    }

    /// **Is one stop of a face's boundary decided clear of the ball, past
    /// the stop's error?** What a cell's patch asks of every stop
    /// ([`clear_of_boundary`]), and a set about a piece before it runs to
    /// one ([`clears_every_stop`]).
    fn clear_of_stop(self, stop: &BoundaryStop, band: Band) -> bool {
        match stop {
            BoundaryStop::Vertex(p, error) => self.clear_of_point(*p, *error, band),
            BoundaryStop::Arc(edge, error) => self.clear_of_edge(edge, *error, band),
            BoundaryStop::Unreadable => false,
        }
    }
}

/// Is the carrier's singular set decided clear of the ball: the
/// singular points of its one home but a sphere's poles, and a torus's
/// or spindle sheet's axis. A cell off a cone's apex by less is asked again
/// ([`off_the_apex`]).
///
/// A sphere's poles are not read. The carrier is a smooth sphere there,
/// so a patch through a pole is connected in the carrier minus the
/// boundary exactly when it is connected away from it, which is all step
/// 2 of the module's reading needs; reading them would keep every cell
/// of a polar row undecided, and a sphere zone's cavity then exhausts its
/// pair budget (`sweep` `sf2b_interval_probe`).
fn clear_of_singular(
    surface: &Surface<Interval>,
    station: Point3<Interval>,
    clear_as: &dyn Fn(CellRegionRead, Interval) -> bool,
) -> bool {
    // The singular points from their one home but a sphere's poles: a
    // cone's apex, a sheet's apexes, a spline net's collapsed sides.
    let points_clear = geom_brep::chart_singularity::singular_points(surface)
        .into_iter()
        .filter(|(which, _)| {
            !matches!(
                which,
                geom_brep::chart_singularity::Singularity::North
                    | geom_brep::chart_singularity::Singularity::South
            )
        })
        .all(|(_, x)| clear_as(CellRegionRead::SingularGap, (station - x).norm()));
    // A torus's or spindle sheet's axis, where its azimuth's lever
    // collapses: no singular point of a ring torus, which never comes
    // near it, and a sheet's apexes lie on it.
    let axis_clear = match *surface {
        Surface::Torus { frame, .. } | Surface::Spindle { frame, .. } => {
            let axis_line = geom::Line {
                origin: frame.origin(),
                dir: frame.axis_unit(),
            };
            clear_as(CellRegionRead::SingularGap, axis_line.distance(station))
        }
        _ => true,
    };
    points_clear && axis_clear
}

/// **Whether a cell's ball holds no point of a cone's apex**, by certified
/// distance and no band: what a cell nearer the apex than
/// [`clear_of_singular`] asks is read `Outside` by, and never `Inside`
/// ([`cell_region_lifted`] says why).
///
/// **Why `Outside` is then right.** The patch is connected, and with the
/// apex out of its ball it lies on one nappe. The face ends in its double cone
/// at its trim, so the patch, clear of every stop, is in the face whole or off
/// it whole, however near the apex is. Which of the two the station says. Its
/// nappe is read once, by its own height over the apex, at the trim's error
/// ([`placement_band`]), and a height that does not decide places nothing.
///
/// - **An edge that ends at the apex, and the apex where it is a vertex, are
///   stops**, so a cell nearer either than its error is undecided. The vertex
///   is the only one where the edge is a seam, which is no stop, or where the
///   vertex is a loop alone.
/// - **A cap that holds the apex with no vertex there** has none for a stop:
///   the ball alone keeps a cell off it.
///
/// **A cone alone.** A sphere's poles are no singular point of the sphere, and
/// a ring torus never comes near its axis. A spindle sheet's apexes and a spline's
/// collapsed side are kept at the band: their faces' stations are
/// placed at the band as well, so a finer reading here would place nothing.
fn off_the_apex(surface: &Surface<Interval>, ball: Ball, band: Band) -> bool {
    let apex = surface.cone().map(geom::Cone::apex);
    apex.is_some_and(|apex| ball.clear_of_point(apex, StopError::Certified(0.0), band))
}

/// The brackets of an edge's carrier, its spline spans' pieces kept as they
/// are read ([`geom::Curve3::with_span_memo`]), and of its parameter span.
// bounds: quadrature — M5 PR 11, the certified-quadrature plumbing: the clearance engine's door
// (its own ledger paragraph in real.rs), lifting through Interval::from_certified
fn lift_arc<T: Decide + CertifiedBounds>(curve: &geom_brep::EdgeCurve<T>) -> RunEdge<Interval> {
    let (t0, t1) = curve.params();
    RunEdge::new(
        geom_core::scalar_map::Reads::read_brackets(curve.carrier()).with_span_memo(),
        (Interval::from_certified(t0), Interval::from_certified(t1)),
    )
}

/// One stop of a face's boundary walk, lifted to the interval scalar:
/// what [`clear_of_boundary`] decides, in the order it decides it.
#[derive(Debug, Clone)]
pub(crate) enum BoundaryStop {
    /// A vertex's point, and the trim's certified error there
    /// ([`StopError`]).
    Vertex(Point3<Interval>, StopError),
    /// A non-seam edge's carrier and parameter span, and the trim's
    /// certified error along it ([`StopError`]).
    Arc(RunEdge<Interval>, StopError),
    /// A face that does not resolve: never clear.
    Unreadable,
}

/// Every vertex of `face`, and every edge of it that is not a seam, in
/// walk order and lifted, each with the trim's certified error there
/// ([`StopError`]), ending at the first thing the walk could not read. A
/// sweep lifts a face's boundary once and asks it of every cell. `band` is
/// the one an edge's error is derived at. A face that does not resolve is
/// unreadable; past it every hop is a link
/// ([`crate::live::FaceView::boundary`]).
// bounds: quadrature — M5 PR 11, the certified-quadrature plumbing: the clearance engine's door
// (its own ledger paragraph in real.rs), lifting through Interval::from_certified
pub(crate) fn lift_boundary<T: Decide + CertifiedBounds>(
    body: &Body<T>,
    face: FaceKey,
    band: Band,
) -> Vec<BoundaryStop> {
    lift_boundary_on(body, face, band, &|_| None)
}

/// [`lift_boundary`], an edge's lift taken from `held` where the caller holds
/// it: the brackets of its carrier and of its span, as [`lift_arc`] makes them.
// bounds: quadrature — M5 PR 11, the certified-quadrature plumbing: the clearance engine's door
// (its own ledger paragraph in real.rs), lifting through Interval::from_certified
pub(crate) fn lift_boundary_on<T: Decide + CertifiedBounds>(
    body: &Body<T>,
    face: FaceKey,
    band: Band,
    held: &dyn Fn(crate::EdgeKey) -> Option<RunEdge<Interval>>,
) -> Vec<BoundaryStop> {
    let mut stops = Vec::new();
    let Some(f) = body.face(face) else {
        stops.push(BoundaryStop::Unreadable);
        return stops;
    };
    let surface = f.surface().ok();
    let twice = |e: &crate::entity::Edge| used_twice(body, face, e);
    // The error of each edge of the face, and of each vertex the
    // greatest of its edges' there with their pinned ends (both edges at
    // a corner, not only the one that starts at it). A spline face's trim
    // is read in its chart, and so are both its errors.
    let charted = surface.filter(|s| s.spline_chart().is_some());
    let mut at_vertex: std::collections::BTreeMap<crate::VertexKey, StopError> = charted
        .map(|s| crate::spline_stops::vertex_errors(body, face, s, band))
        .unwrap_or_default();
    let mut edges: Vec<Option<(Option<RunEdge<Interval>>, StopError)>> = Vec::new();
    for member in f.boundary() {
        let BoundaryMember::Edge { edge: e, he, .. } = member else {
            edges.push(None);
            continue;
        };
        // Null scaffolding has no carrier: its locus is its vertex.
        let arc = (e.certified()).map(|curve| held(e.key()).unwrap_or_else(|| lift_arc(curve)));
        let along = if let Some(surface) = charted {
            match e.certified() {
                Some(curve) if !twice(e.record()) => {
                    crate::spline_stops::edge_error(body, he, curve, surface, band)
                }
                _ => StopError::Band,
            }
        } else {
            let (start, end) = crate::query::edge_ends(body, e.key());
            let errors = match (e.certified(), &arc, surface) {
                (Some(curve), Some(arc), Some(surface)) => {
                    let ends = [start, end].map(|v| {
                        crate::readback::vertex_point(body, v)
                            .ok()
                            .map(|p| p.map(Interval::from_certified))
                    });
                    EdgeErrors::of(curve, arc, surface, ends, band)
                }
                _ => EdgeErrors::BAND,
            };
            for v in [start, end] {
                let held = at_vertex.entry(v).or_insert(errors.at_ends);
                *held = held.worst(errors.at_ends);
            }
            errors.along
        };
        edges.push(Some((arc, along)));
    }
    for (member, lifted) in f.boundary().zip(edges) {
        let point = body.member_point(&member).map(Interval::from_certified);
        let (BoundaryMember::Edge { edge: e, half, .. }, Some((arc, error))) = (member, lifted)
        else {
            // A lone vertex's point is a stop at the band: no edge of it
            // certifies where it lies.
            stops.push(BoundaryStop::Vertex(point, StopError::Band));
            continue;
        };
        let at = at_vertex
            .get(&half.start)
            .copied()
            .unwrap_or(StopError::Band);
        stops.push(BoundaryStop::Vertex(point, at));
        let Some(arc) = arc else {
            continue;
        };
        if !twice(e.record()) {
            stops.push(BoundaryStop::Arc(arc, error));
        }
    }
    stops
}

/// **How far a stop of a face's trim, as the face's point door reads it,
/// may lie from the face's carrier**, where a reading certifies it
/// ([`EdgeErrors::of`]): the margin placement decides that stop at.
///
/// On a **spline face** the door reads the trim in the chart, so it lies on
/// the carrier already, and the error is how far it lies from the stop
/// ([`crate::spline_stops`]). What follows is of the other faces.
///
/// A cell's ball clear of every stop by more than its error meets no
/// point of the face's trim on the carrier, so the cell lies wholly in
/// one component of the carrier less that trim, which is the module's
/// step 2. What the point door reads as the trim is, per edge kind:
/// - **a conic or any other curved edge**: its carrier over its span
///   ([`crate::containment::held_arc_floor`] reads the same), so the
///   error is the carrier's distance bound from the face's carrier;
/// - **a line edge**: the segment between its two vertices, on its own line
///   (`containment::LoopEdge::Straight`, `ray_walk::on_segment_margin`), which lies
///   within the greater of its two end residuals of the carrier (the
///   distance between two lines is affine along them, so it is greatest at
///   an end), so the error is the carrier's bound plus those residuals.
///
/// A vertex's error is the greatest of its edges' there, each with its
/// pinned ends.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum StopError {
    /// No certified bound is carried: the stop is decided at the band,
    /// as every reading that carries no error is.
    Band,
    /// The stop lies within this many metres of the face's carrier; on a
    /// spline face, the trim read for it within this many of the stop.
    Certified(f64),
}

impl StopError {
    /// The worse of two errors: the band if either is.
    pub(crate) fn worst(self, other: Self) -> Self {
        match (self, other) {
            (Self::Certified(a), Self::Certified(b)) => Self::Certified(a.max(b)),
            _ => Self::Band,
        }
    }
}

/// The greatest magnitude `x` encloses, where it is certified and
/// bounded: a certified bracket holds no NaN, and may be unbounded.
fn magnitude(x: Interval) -> Option<f64> {
    x.ends()
        .map(geom_core::Ends::mag)
        .filter(|hi| hi.is_finite())
}

/// **How far a certificate lets its carrier lie from what it certifies**,
/// in metres: the greater of what its schedule measured
/// (`Certificate::max_residual`) and what its limbs left
/// (`Certificate::limb_sup`). `None` where either is not finite, which
/// bounds nothing.
///
/// [`EdgeErrors::of`] reads it on an edge whose certificate took its
/// reading, an `Intersection` of two analytic surfaces, on which no limb
/// that records a bound runs today; it reads both numbers, so an edge
/// kind that comes to carry both is not read at the smaller.
// bounds: quadrature — M5 PR 11, the certified-quadrature plumbing: reads the bracket of an
// edge's residual, through Interval::from_certified
fn certified_error<T: Decide + CertifiedBounds>(
    certificate: &geom_brep::Certificate<T>,
) -> Option<f64> {
    let limb = Some(certificate.limb_sup).filter(|limb| limb.is_finite())?;
    magnitude(Interval::from_certified(certificate.max_residual)).map(|own| own.max(limb))
}

/// **An edge's error from a face's carrier, along it and at its ends**
/// ([`StopError`]).
#[derive(Clone, Copy, Debug)]
struct EdgeErrors {
    /// The edge's own: what the point door reads as its trim.
    along: StopError,
    /// Its vertices': its carrier's bound with the vertices' distances
    /// from the carrier's ends.
    at_ends: StopError,
}

impl EdgeErrors {
    /// No bound.
    const BAND: Self = Self {
        along: StopError::Band,
        at_ends: StopError::Band,
    };

    /// **The errors of an edge, whatever its description**: the distance a
    /// carrier read within the band's zero of the face's may lie from it
    /// ([`geom_brep::distance_within`]), and at the ends the vertices'
    /// distances from the carrier's beside it. The band where the two are
    /// not read within (a carrier off the face's). A spline face's are
    /// [`crate::spline_stops`]'s.
    ///
    /// The ends' are the certificate's own ([`certified_error`]) where it
    /// took this reading, and measured where it did not. `arc` is `curve`
    /// lifted ([`lift_arc`]), and `ends` its vertices in `he_plus`-forward
    /// order ([`crate::query::edge_ends`]), the order its parameters run in
    /// ([`geom_brep::EdgeCurveSpec::param_start`]).
    // bounds: quadrature — M5 PR 11, the certified-quadrature plumbing: reads the brackets of the
    // edge's residual, the face's carrier and (through `arc` and `ends`) the edge's own, through
    // Interval::from_certified
    fn of<T: Decide + CertifiedBounds>(
        curve: &geom_brep::EdgeCurve<T>,
        arc: &RunEdge<Interval>,
        surface: &geom::Surface<T>,
        ends: [Option<Point3<Interval>>; 2],
        band: Band,
    ) -> Self {
        let certificate = T::held(curve.certificate());
        let lifted = geom_core::scalar_map::Reads::read_brackets(surface);
        // Whether the edge's certificate took this reading: it covers this
        // edge, its carrier as stored (a periodic spline's whole loop), on
        // this face, value for value, at this band. One proved beside a
        // spline wall read a cone as its double cone, where `reads_within`
        // reads the nappe of the edge's middle, so it did not.
        let own = certificate.locus().is_some_and(|locus| {
            let [s1, s2] = locus.pair();
            locus.pair().iter().all(|s| s.spline_chart().is_none())
                && [[surface, s2], [s1, surface]]
                    .into_iter()
                    .any(|pair| locus.covers(curve.stored_carrier(), curve.params(), pair, band))
        });
        if !own {
            return Self::measured(arc, &lifted, ends, band);
        }
        geom_brep::distance_within(&lifted, band.zero()).map_or(Self::BAND, |miss| {
            Self::at(arc.carrier(), miss, certified_error(certificate))
        })
    }

    /// [`Self::of`] an edge whose certificate did not take the reading: it is
    /// taken here, and the ends are measured.
    fn measured(
        arc: &RunEdge<Interval>,
        surface: &geom::Surface<Interval>,
        ends: [Option<Point3<Interval>>; 2],
        band: Band,
    ) -> Self {
        let Some(miss) = lies_within(arc, surface, band) else {
            return Self::BAND;
        };
        let (carrier, (t0, t1)) = (arc.carrier(), arc.span());
        let pin = [t0, t1]
            .into_iter()
            .zip(ends)
            .map(|(t, end)| magnitude((carrier.eval(t) - end?).norm()))
            .try_fold(0.0_f64, |worst, off| off.map(|off| worst.max(off)));
        Self::at(carrier, miss, pin)
    }

    /// The errors of an edge on `carrier`, which lies within `miss` of the
    /// face's, its ends within `pin` of its vertices.
    fn at(carrier: &geom::Curve3<Interval>, miss: f64, pin: Option<f64>) -> Self {
        // The trim closes from a carrier's end `E` to its vertex `V`, `pin`
        // apart. A point `X` between them lies within `miss + |XE|` of the
        // face's carrier, so its foot lies within `|VX| + |XE| + miss`, at
        // most `miss + pin`, of `V`: the vertex's stop covers the gap.
        let at_ends = pin.map_or(StopError::Band, |pin| StopError::Certified(miss + pin));
        let along = match carrier {
            geom::Curve3::Line(_) => at_ends,
            _ => StopError::Certified(miss),
        };
        Self { along, at_ends }
    }
}

/// **How far any point of the edge may lie from the surface, from above**,
/// where the edge is read within the band's zero of it over its whole span:
/// the reading an edge certificate takes of each operand
/// ([`geom_brep::edge_operand`]), over the brackets of the edge and the
/// surface as stored, so any rounding a move left between them is in it, and
/// that reading's own bound in metres ([`geom_brep::distance_within`]).
/// `None` for every other answer: past the band, in its gap, not read, not
/// certified.
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, dropped: what is used is `within`, certified, and every other answer, one in the band's gap among them, leaves the caller without a bound; logged, it would tell an edge whose certificate was read from the same edge moved or never certified, whose answers are the same"
)]
pub(crate) fn lies_within(
    arc: &RunEdge<Interval>,
    surface: &geom::Surface<Interval>,
    band: Band,
) -> Option<f64> {
    let read = geom_core::k_stats::sealed(|| {
        geom_brep::edge_operand(arc.carrier(), arc.span(), surface, band)
    })
    .dropped_under("F80");
    matches!(read, Ok(geom_brep::BandReading::Within { .. }))
        .then(|| geom_brep::distance_within(surface, band.zero()))
        .flatten()
}

/// **Whether `distance` less `reach` is decided past the band** on
/// `row`: a feature that far from a centre, a ball of that reach about
/// it.
fn clear_at_band<N: geom_core::decision::Names>(
    row: N,
    distance: Interval,
    reach: Interval,
    band: Band,
) -> bool {
    matches!(
        decide(row, Margin::of(distance - reach), band),
        Ok(Sign::Positive)
    )
}

/// **Whether a stop at `floor` metres (from below) from what a set is
/// read about is clear of every point within `reach` of it**: a cell's
/// ball (its centre, its reach) or a piece's set ([`Near`]: the piece,
/// the set's reach). Past the stop's certified error ([`StopError`]),
/// decided by the certified low end of the floor less the reach, on no
/// row, a certified bound compared with a certified bound; at the band
/// on `row` where none is carried, as every other feature is
/// ([`clear_at_band`]).
fn stop_clear<N: geom_core::decision::Names>(
    row: N,
    floor: Interval,
    reach: Interval,
    error: StopError,
    band: Band,
) -> bool {
    match error {
        StopError::Band => clear_at_band(row, floor, reach, band),
        StopError::Certified(miss) => {
            geom_core::CertifiedEnclosure::certified_bracket(floor - reach)
                .is_some_and(|clear| clear.lo() > miss)
        }
    }
}

/// Is every stop of a face's lifted boundary decided clear of the
/// ball? The first stop that is not ends the walk.
fn clear_of_boundary(stops: &[BoundaryStop], ball: Ball, band: Band) -> bool {
    stops.iter().all(|stop| ball.clear_of_stop(stop, band))
}

/// **The cuts a stop's near run may spend** ([`clears_every_stop`]): each
/// stop's distance to the piece is refined until its low end clears the
/// stop, a point is found that does not, or these are spent, and the first
/// stop that does not clear ends the step. So a set costs its face at most
/// this many cuts per stop, beside a part's `1.5 · RUN_CUTS`
/// (`injective::near_run`). Most stops clear with no run; the budget is for a
/// pair whose first low end is loose. No row varies it: 64 is a
/// sixty-fourth of `RUN_CUTS`, a share a face of a few dozen stops
/// spends without passing the part's own. **It only withholds**: a set not
/// shown clear is read by its cells, whose own floor and budgets say why it
/// refuses.
// work-bound: cap — the set is not shown clear, and its cells are read, which refuse by their own bounds
const NEAR_CUTS: u32 = 64;

/// **A piece a set of the carrier is read about** ([`Near`]): an edge's
/// carrier over a span, or a point.
#[derive(Clone, Debug)]
pub(crate) enum NearPiece {
    /// A carrier over a span.
    Span(RunEdge<Interval>),
    /// A point.
    Point(Point3<Interval>),
}

impl NearPiece {
    /// The piece of `carrier` over `span`.
    pub(crate) fn over(carrier: geom::Curve3<Interval>, span: (Interval, Interval)) -> Self {
        Self::Span(RunEdge::new(carrier, span))
    }

    /// **The segment between two points**; the hull of the
    /// two where its length is not decided within a factor of two (two
    /// points about as near each other as their enclosures are wide).
    ///
    /// **Why the hull reaches past a length decided above zero.** A line's
    /// direction is its chord over its length, so it is enclosed no better
    /// than the length is: where the length's low end is a small part of
    /// its high end, the line reads far past the segment and its placement
    /// is undecided. Were the hull taken only where the low end reads zero,
    /// a piece would fail as a line while its halves, their low ends zero,
    /// pass as hulls, and a head would advance one such half at a time, a
    /// few roundings each, to its budget.
    ///
    /// The factor is a choice. A line whose length is decided within it has
    /// its direction within that factor, and the hull of a shorter one is
    /// no longer than its ends' enclosures are wide, to that factor. A
    /// factor of three already lets a line read nearly three lengths past
    /// its ends (`path_rows`).
    pub(crate) fn chord(ends: [Point3<Interval>; 2]) -> Self {
        use geom_core::spline::SpanLocate as _;
        let (dir, length) = geom_core::UnitVec3::chord(ends[1] - ends[0]);
        let decided = length.ends().is_some_and(|x| x.lo() > 0.5 * x.hi());
        if decided {
            let line = geom::Curve3::line(ends[0], dir);
            let span = (Interval::from_bounds(0.0, 0.0), length);
            Self::over(line, span)
        } else {
            Self::Point(Point3::new(
                ends[0].x.enclosure_hull(ends[1].x),
                ends[0].y.enclosure_hull(ends[1].y),
                ends[0].z.enclosure_hull(ends[1].z),
            ))
        }
    }

    /// The piece as a near run reads from it.
    fn run_from(&self) -> geom_brep::RunFrom<'_, Interval> {
        match self {
            Self::Span(edge) => geom_brep::RunFrom::Edge(edge),
            Self::Point(p) => geom_brep::RunFrom::Point(*p),
        }
    }

    /// A point of the piece, enclosed: its middle, or the point.
    fn middle(&self) -> Point3<Interval> {
        match self {
            Self::Span(arc) => {
                let (t0, t1) = arc.span();
                arc.carrier().mid_point(t0, t1)
            }
            Self::Point(p) => *p,
        }
    }

    /// **The ball about [`Self::middle`] that holds every point within
    /// `within` of the piece**: its radius is the farthest the piece's cover
    /// lies from the middle, and `within`. `None` where the piece has no
    /// cover.
    fn ball(&self, within: Interval) -> Option<Ball> {
        let centre = self.middle();
        let far = match self {
            Self::Span(edge) => {
                // cover-reader: refuses — the piece's cover's far distance is taken off what the ball's stops stand from its middle: a looser cover widens the ball and clears less, never a wrong clear
                crate::cover::run_edge_cover(edge)?.farthest_from(&geom::cover::Site::Point(centre))
            }
            Self::Point(_) => Interval::from_bounds(0.0, 0.0),
        };
        Some(Ball {
            centre,
            reach: far + within,
        })
    }
}

/// **A connected set of a face's carrier, read about a piece**: every
/// point of the carrier within [`Self::within`] metres of `piece`.
///
/// **Premise: every point of the piece lies within that of the
/// carrier, and its ball of that radius cuts the carrier in one
/// piece** ([`cuts_in_one_piece`]). Then the cuts, moving continuously
/// along the connected piece, make one connected set. A piece that
/// leaves the carrier by more has points whose ball cuts
/// nothing, and the set can fall into parts on both sides of the trim.
/// The first half holds by how the reach is made, given `off`; the second is
/// [`near_is_free`]'s to check.
#[derive(Clone, Debug)]
pub(crate) struct Near {
    pub(crate) piece: NearPiece,
    /// How far any point of the piece lies from the carrier, from above.
    pub(crate) off: f64,
    /// How far from the piece the station that places the set stands, from
    /// above.
    pub(crate) holding: f64,
    /// A distance from the piece to every stop of the trim ([`Reach::apart`]).
    pub(crate) apart: f64,
}

impl Near {
    /// How far from its piece the set reaches: far enough to hold every foot
    /// of the piece, and its station.
    pub(crate) fn within(&self) -> f64 {
        self.off.max(self.holding)
    }
}

/// **How far a set read about a piece reaches, and how far the trim is
/// known to stand from that piece** ([`clears_every_stop`]), both in metres.
/// The two are of ONE piece: a distance known of some other piece (an edge,
/// where the set is read about its projection) is held of this one less the
/// farthest that any point moves from the one to the other.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Reach {
    /// Every point of the set lies this near the piece.
    pub(crate) within: f64,
    /// A distance from the piece to every stop of the trim, from below,
    /// that the caller already holds: zero where it holds none.
    pub(crate) apart: f64,
}

impl Reach {
    /// A set within `within` of its piece, nothing known of the trim.
    pub(crate) fn of(within: f64) -> Self {
        Self { within, apart: 0.0 }
    }
}

/// **What cleared every stop of a trim from a set** ([`clears_every_stop`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ClearedBy {
    /// The distance the caller holds, alone ([`Reach::apart`]): a comparison
    /// a stop.
    Held,
    /// Some stop's own reading, by the set's ball or a near run.
    Stops,
}

/// **Whether the ball of radius `within` about each point of a piece
/// cuts the carrier in one piece, clear of the carrier's own singular
/// points** ([`Near`]'s premise), so that a set clear of the trim lies on
/// one side of it.
///
/// - **A plane, a cylinder, a sphere, a ring torus**: any ball does,
///   however wide beside the carrier. The distance from a point has no local
///   minimum on the carrier but its least, taken at a point, on a circle or
///   on the whole sphere, and each piece of a cut, a compact set, holds a
///   local minimum. On a ring torus, turning about the axis the distance is
///   least in the point's own half-plane and greatest in the opposite one,
///   and in its own it is the distance to the tube's circle; a point on the
///   axis has one circle of least points. That needs a tube that never meets
///   the axis, which a spindle's does. A cut may then go round the tube or
///   the whole sphere: it is one piece all the same, and one that meets no
///   stop lies in one part of the carrier less the trim, whatever its shape.
/// - **A cone**, which has no reach at its apex: the piece is decided
///   farther than `within`, past the band, from the plane through the
///   apex square to the axis. No ball then meets that plane, so each lies
///   on one nappe's side and holds neither the apex nor a point of the
///   other nappe. Its cut of the nappe is one piece: let the ball's
///   centre `c` stand at height `h` and `ρ` off the axis, both from the
///   apex. The nappe's point at slant `t > 0` and angle `θ` from `c`'s
///   azimuth lies in the ball where `t² − 2t·m(θ) + |c|² ≤ within²`, with
///   `m(θ) = ρ sin α cos θ + h cos α`. As `|c| > within`, that is one
///   interval of `t` where `m(θ) ≥ √(|c|² − within²)` and nothing
///   elsewhere. `m` falls as `|θ|` grows from `0` to `π`, so those angles
///   are one interval about `0`, or the whole turn: a disc, or a belt
///   round the nappe, and either is connected.
/// - **An elliptic cylinder, a spheroid, a spindle sheet, a spline, a fitted
///   surface**: not read. A ball between the two flat sides of a thin oval
///   wall cuts it in two pieces.
pub(crate) fn cuts_in_one_piece(
    surface: &Surface<Interval>,
    piece: &NearPiece,
    within: f64,
    band: Band,
) -> bool {
    use geom::SurfaceKind;
    match surface.kind() {
        SurfaceKind::Plane | SurfaceKind::Cylinder | SurfaceKind::Sphere | SurfaceKind::Torus => {
            true
        }
        SurfaceKind::Cone => {
            let radius = Interval::from_bounds(within, within);
            surface
                .cone()
                .and_then(|cone| piece_off_plane((cone.apex(), cone.axis_unit()), piece))
                .is_some_and(|height| {
                    clear_at_band(CellRegionRead::ApexPlaneGap, height, radius, band)
                })
        }
        SurfaceKind::EllipticCylinder
        | SurfaceKind::Spheroid
        | SurfaceKind::Spindle
        | SurfaceKind::Nurbs
        | SurfaceKind::Approx => false,
    }
}

/// **Whether the set of a face's carrier about a piece lies on one side of
/// its trim** ([`Near`]): it is one connected set, and clear of every stop
/// past the stop's error ([`clears_every_stop`]). Which side is not said: a
/// point of the set, placed, says it ([`witness`]).
///
/// **The set is read in space, so a point where the carrier meets itself
/// has to be out of it**: past one, a connected set could reach carrier
/// points that no stop parts from the face and that are not of it. The only
/// such point on a carrier read here is a cone's apex, and
/// [`cuts_in_one_piece`] holds the set to one nappe. So nothing is asked of
/// the face's vertices, as a path asks nothing of them ([`path_on_face`]).
///
/// `None` where the carrier is not shown cut in one piece at the set's reach
/// ([`cuts_in_one_piece`]), and where a stop does not clear.
pub(crate) fn near_is_free(
    (surface, boundary): (&Surface<Interval>, &[BoundaryStop]),
    near: &Near,
    band: Band,
) -> Option<ClearedBy> {
    let reach = Reach {
        within: near.within(),
        apart: near.apart,
    };
    cuts_in_one_piece(surface, &near.piece, reach.within, band)
        .then(|| clears_every_stop(&near.piece, boundary, reach, band))
        .flatten()
}

/// **Whether every stop of a face's trim is farther than `reach.within` from
/// a piece, past the stop's error**, and by what ([`ClearedBy`]): then no point that near the
/// piece is a point of the trim, and a connected set of the face's carrier
/// all that near it lies on one side of the trim, so one station of the set
/// places it ([`witness`]). What makes the caller's set connected,
/// and within that reach, is the caller's ([`near_is_free`]).
///
/// A stop is asked three distances in turn, and the first that clears it
/// ends its reading: `reach.apart`, which the caller holds; then the
/// ball that holds all of the set ([`NearPiece::ball`]);
/// then a near run from the piece to the stop. The ball clears a stop that
/// stands off the piece's middle by more than the piece's farthest point
/// does, the reach and the stop's error besides, so a run starts only where
/// that is not shown. An edge with the face on both its
/// sides (a seam, a slit's edge, a strut) changes no side and is no stop; its
/// end vertices are stops all the same ([`lift_boundary`]).
///
/// **No row tells a vertex's stop left out**, for a set crosses the trim
/// only over an edge, whose own stop holds its ends. A vertex is read for its
/// error, which may be the greater.
pub(crate) fn clears_every_stop(
    piece: &NearPiece,
    boundary: &[BoundaryStop],
    Reach { within, apart }: Reach,
    band: Band,
) -> Option<ClearedBy> {
    use geom_brep::{NearRun, RunPart};
    let reach = Interval::from_bounds(within, within);
    let apart = Interval::from_bounds(apart, apart);
    let ball = std::cell::OnceCell::new();
    let by = std::cell::Cell::new(ClearedBy::Held);
    let clear = |stop: &BoundaryStop| {
        let (target, error) = match stop {
            BoundaryStop::Vertex(p, error) => (RunPart::Vertex(*p), *error),
            BoundaryStop::Arc(edge, error) => (RunPart::Edge(edge), *error),
            BoundaryStop::Unreadable => return false,
        };
        if stop_clear(CellRegionRead::NearGap, apart, reach, error, band) {
            return true;
        }
        by.set(ClearedBy::Stops);
        if ball
            .get_or_init(|| piece.ball(reach))
            .is_some_and(|ball| ball.clear_of_stop(stop, band))
        {
            return true;
        }
        NearRun::of(piece.run_from(), &[target])
            .is_some_and(|mut run| run_clears(&mut run, reach, error, band))
    };
    boundary.iter().all(clear).then(|| by.get())
}

/// **Whether a stop's near run comes to clear it** past the stop's error
/// ([`stop_clear`]): it is cut until its low end does, until a pair of
/// points already found does not, or until its cuts are spent
/// ([`NEAR_CUTS`]).
///
/// A run given up at such a pair is never a wrong clear, but the clear may be
/// lost. The low end never passes the least distance found
/// ([`geom_brep::NearRun::low`]), so at points one is lost by a rounding
/// alone. For wide enclosures a nearer pair found later takes the first
/// one's place, and its low end may be the greater. The set is then left
/// undecided.
fn run_clears(
    run: &mut geom_brep::NearRun<Interval>,
    reach: Interval,
    error: StopError,
    band: Band,
) -> bool {
    let clear = |distance| stop_clear(CellRegionRead::NearGap, distance, reach, error, band);
    loop {
        if clear(run.low()) {
            return true;
        }
        let met = run.high().is_some_and(|(found, _)| !clear(found));
        if met || run.cuts() >= NEAR_CUTS || !run.step() {
            return false;
        }
    }
}

/// **A path of a face's chart**: the image `p = S ∘ q` of the segment `q`
/// between two chart places. Both places are points of `q`.
#[derive(Clone, Debug)]
pub(crate) struct FacePath {
    places: [(f64, f64); 2],
    /// The segment between the path's ends.
    chord: NearPiece,
    /// Its rate over the whole of `q`, `q` run at unit speed over `[0, 1]`,
    /// less one constant: how far the path turns.
    pub(crate) turns: Vec3<Interval>,
    /// How far any point of the path lies from the chord's at the same
    /// place of `q`, from above.
    pub(crate) bow: f64,
}

impl FacePath {
    /// The path that stays at one chart place.
    pub(crate) fn at(surface: &Surface<Interval>, place: (f64, f64)) -> Self {
        Self {
            places: [place; 2],
            chord: NearPiece::Point(surface.point_eval(place.0, place.1)),
            turns: Vec3::zero(),
            bow: 0.0,
        }
    }

    /// The path between two chart places of `surface`. Its rate is the
    /// chart's partials along `q`'s constant step, enclosed over the
    /// rectangle between the two places ([`crate::injective::rect_jet`], a
    /// hull over every knot cell the rectangle meets), less the rate at the
    /// rectangle's middle, so that what is left is how far it turns and not
    /// its rounding. The path's difference from its chord is zero at both
    /// ends and turns as the path does, which bounds the bow
    /// ([`longest_between`]).
    pub(crate) fn between(
        surface: &Surface<Interval>,
        [(u0, v0), (u1, v1)]: [(f64, f64); 2],
    ) -> Self {
        let at = |x: f64| Interval::from_bounds(x, x);
        let (du, dv, _) = crate::injective::rect_jet(
            surface,
            open_range(surface, 0, (u0.min(u1), u0.max(u1))),
            open_range(surface, 1, (v0.min(v1), v0.max(v1))),
        );
        let still = surface.point_jet(geom::mid_param(u0, u1), geom::mid_param(v0, v1));
        let turns = (du - still.du) * (at(u1) - at(u0)) + (dv - still.dv) * (at(v1) - at(v0));
        let ends = [surface.point_eval(u0, v0), surface.point_eval(u1, v1)];
        Self {
            places: [(u0, v0), (u1, v1)],
            chord: NearPiece::chord(ends),
            turns,
            bow: longest_between(0.0, turns),
        }
    }
}

/// **A spline chart's domain**, `u` then `v`, by its ends' inner sides, so
/// that every place in it is one the chart is read at; `None` off a
/// spline.
pub(crate) fn spline_domain(surface: &Surface<Interval>) -> Option<[(f64, f64); 2]> {
    let net = surface.spline_chart()?;
    let inner = |(start, end): (Interval, Interval)| Some((start.ends()?.hi(), end.ends()?.lo()));
    Some([
        inner(net.knot_values_u().domain())?,
        inner(net.knot_values_v().domain())?,
    ])
}

/// A range of a chart's axis with some extent, as a spline's partials are
/// read over one ([`geom::NurbsSurface::rect_jet`]): a range of one place
/// takes the next place beside it in the domain.
fn open_range(surface: &Surface<Interval>, axis: usize, (lo, hi): (f64, f64)) -> (f64, f64) {
    let Some(domain) = spline_domain(surface).filter(|_| lo >= hi) else {
        return (lo, hi);
    };
    if hi < domain[axis].1 {
        (lo, hi.next_up())
    } else {
        (lo.next_down(), hi)
    }
}

/// **Whether a path of a face's chart lies in the face** ([`FacePath`]):
/// the cell reading's two steps with the path in place of a cell's patch.
///
/// 1. **It misses the trim.** Every point within `bow` of the chord, so
///    every point of the path, is clear of every stop past its error
///    ([`clears_every_stop`]).
/// 2. **One of its points is in the face**, read by its chart point: an
///    end of the path, either. Where neither is placed (a station close
///    beside the trim, on a spline chart that runs unevenly), the path is led
///    on from an end, along either axis of the chart and either way. A lead
///    is a path that starts where the last ended and misses the trim too, so
///    all are one connected path, and any that ends at a point in the face
///    places it. Which leads are tried decides nothing false. The first is
///    about a band long, and the chain is not one long path because that would
///    bow from its chord as the square of its length.
///
/// **Why clearing the stops in space is enough.** The face is the image
/// of a region of the chart (of its cover, where an axis is periodic).
/// A frontier point of that region either maps to a point of the trim or
/// lies on a line that the chart sends to one point, a pole or an apex: a
/// seam is no frontier, the region goes on across it. The path's segment
/// `q` is connected in the chart and crosses no such line, so if it left the
/// region it would meet the rest of the frontier, and the path would meet
/// the trim in space, which step 1 excludes.
///
/// **No path crosses a singular line.** A sphere's latitudes, a spindle
/// sheet's tube angles and a spline's domain each end there, and a path's
/// places are the chart's own. A cone's slants run through the apex onto the
/// other nappe, so a path whose places lie on both nappes is refused. That
/// costs a valid body nothing: there the apex is a vertex of the face, a
/// stop that such a path meets. So the singular points need no clearing, as
/// a cell's ball does ([`clear_of_singular`]), and a path may end at one or
/// pass as near it as the stop's error.
///
/// **What is read in the chart is the point of step 2**
/// ([`side_of_station`]): a carrier that meets itself may bring another
/// sheet's path to the trim, which only leaves it undecided, but a point in
/// space may lie in the face by another sheet than the path's.
// bounds: quadrature — M5 PR 11, the certified-quadrature plumbing: the clearance engine's door
// (its own ledger paragraph in real.rs), lifting through Interval::from_certified
pub(crate) fn path_on_face<T: geom_brep::ScalarLanes + CertifiedBounds>(
    reader: &FaceReader<'_, T>,
    (stored, surface, boundary): (&Surface<T>, &Surface<Interval>, &[BoundaryStop]),
    path: &FacePath,
    band: Band,
) -> bool {
    let clear = |path: &FacePath| {
        clears_every_stop(&path.chord, boundary, Reach::of(path.bow), band).is_some()
    };
    let holds = |uv: (f64, f64)| {
        side_of_station(reader, (stored, boundary), uv, band) == CellRegion::Inside
    };
    let [from, to] = path.places;
    let both_nappes = from.1.min(to.1) < 0.0 && from.1.max(to.1) > 0.0;
    if surface.kind() == geom::SurfaceKind::Cone && both_nappes || !clear(path) {
        return false;
    }
    if holds(to) || from != to && holds(from) {
        return true;
    }
    let Some([us, vs]) = spline_domain(surface) else {
        return false;
    };
    let in_domain = |(u, v): (f64, f64)| (us.0..=us.1).contains(&u) && (vs.0..=vs.1).contains(&v);
    // The chain from `end` along `step`, each lead ending twice as far out as
    // the one before: the chart's domain ends it where nothing else does.
    let led = |end: (f64, f64), step: (f64, f64)| {
        let mut last = end;
        core::iter::successors(Some(1.0), |on| Some(on * 2.0))
            .map(|on| (end.0 + step.0 * on, end.1 + step.1 * on))
            .take_while(|&at| in_domain(at))
            .map(|at| {
                let link = [core::mem::replace(&mut last, at), at];
                (at, FacePath::between(surface, link))
            })
            .take_while(|(_, lead)| clear(lead))
            .any(|(at, _)| holds(at))
    };
    let ends = if from == to { vec![to] } else { vec![to, from] };
    ends.into_iter().any(|end| {
        let jet = surface.point_jet(end.0, end.1);
        // A side that is a point has no speed along it, and no lead.
        let band_long = |rate: geom_core::Vec3<Interval>| {
            let speed = rate.norm().ends().map_or(0.0, geom_core::Ends::hi);
            band.escalate() / speed
        };
        let (u, v) = (band_long(jet.du), band_long(jet.dv));
        [(u, 0.0), (-u, 0.0), (0.0, v), (0.0, -v)]
            .into_iter()
            .any(|step| led(end, step))
    })
}

/// **Which side of the face's trim a path's station `uv` lies on**
/// ([`path_on_face`]).
///
/// The station is a chart point and is placed as one. An analytic chart is
/// one-to-one off its singular points, up to its turns, so the point in
/// space says it ([`witness`]). A spline's carrier may meet itself, and a
/// point in space is in the face where any sheet within the band of it is,
/// so there the trim is read in the chart
/// ([`crate::spline_region::spline_chart_placement`]), whatever its stops
/// are cleared at: at the band where [`chart_clearance`] gives no less.
// bounds: quadrature — M5 PR 11, the certified-quadrature plumbing: the clearance engine's door
// (its own ledger paragraph in real.rs), lifting through Interval::from_certified
fn side_of_station<T: geom_brep::ScalarLanes + CertifiedBounds>(
    reader: &FaceReader<'_, T>,
    (stored, boundary): (&Surface<T>, &[BoundaryStop]),
    uv: (f64, f64),
    band: Band,
) -> CellRegion {
    if stored.spline_chart().is_none() {
        return witness(reader, (stored, boundary), uv, band);
    }
    let (body, face) = (reader.body(), reader.face());
    let bands = crate::spline_trim::ChartBands {
        chart: band,
        clear: chart_clearance(body, face, (stored, boundary), band),
    };
    match crate::spline_region::spline_chart_placement(body, face, uv, bands) {
        ChartSide::In => CellRegion::Inside,
        ChartSide::Out => CellRegion::Outside,
        ChartSide::Near(_) | ChartSide::Unread => CellRegion::Undecided,
    }
}

/// **Placement's margin is the trim's certified error** ([`StopError`]),
/// at the witness band (`ε`, `K·ε`): what error an edge has from a face,
/// on edges and faces alone and on small bodies, and where a cell or a set
/// beside a trim is placed. The cells on the unit cube are on its top face
/// `z = 1`, `1e-13` across, centred `δ` off its edge `y = 0` (outside at
/// `y = −δ`, inside at `y = δ`, `x = ½`).
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod stood_off_rows;

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
pub(crate) mod margin_rows {
    use geom::Surface;
    use geom_core::{Band, Bounds, CertifiedBounds, Interval, Point3, Tol, Vec3};

    use crate::contain::FaceReader;

    use super::{
        Ball, BoundaryStop, CellRegion, Near, Reach, StopError, cell_region, clear_of_boundary,
        lift_arc, lift_boundary, near_is_free, placement_band, stop_clear, witness,
    };
    use crate::test_support_fixtures::{exact_segment, two_cubes_on_one_spline_edge};
    use crate::{Body, EdgeKey, FaceKey};

    fn tol() -> Tol {
        Tol::witness()
    }

    fn band() -> Band {
        Band::linear(tol()).unwrap()
    }

    /// **Which side of the trim a set about a piece lies on** ([`super::Near`]):
    /// the two doors that a reader asks apart, a set at a time and one station
    /// for a run of them ([`near_is_free`], then [`witness`]), asked of
    /// one set and its station at `uv`. The set reaches `within` of the piece,
    /// and as far as the piece lies off the carrier and its station off it.
    // bounds: quadrature — M5 PR 11, the certified-quadrature plumbing: test support that reads no
    // bracket; the bound carries the rows' bodies to the two doors, which read it
    pub(crate) fn set_side<T: geom_brep::ScalarLanes + CertifiedBounds>(
        body: &Body<T>,
        face: FaceKey,
        (stored, surface, boundary): (&Surface<T>, &Surface<Interval>, &[BoundaryStop]),
        (piece, within): (&super::NearPiece, f64),
        uv: (f64, f64),
        band: Band,
    ) -> CellRegion {
        use geom_brep::{NearRun, RunPart};
        let station = NearRun::of(
            piece.run_from(),
            &[RunPart::Vertex(surface.eval_at(uv.0, uv.1))],
        )
        .and_then(|run| run.high())
        .and_then(|(h, _)| h.ends());
        let off = crate::clearance::piece_farthest_from_carrier(surface, piece);
        let (Some(station), Some(off)) = (station, off) else {
            return CellRegion::Undecided;
        };
        let near = Near {
            piece: piece.clone(),
            off,
            holding: within.max(station.hi()),
            apart: 0.0,
        };
        if near_is_free((surface, boundary), &near, band).is_none() {
            return CellRegion::Undecided;
        }
        witness(&FaceReader::once(body, face), (stored, boundary), uv, band)
    }

    /// **A ball wider than the carrier's own radius cuts it in one piece**
    /// ([`super::cuts_in_one_piece`]): a cylinder and a sphere of radius `r`
    /// and a ring torus whose tube has that radius, `r` just over
    /// the band to ten of it, each about a point on the carrier, half way to its axis,
    /// centre or spine, and as far outside, at reaches of a quarter of `r` to
    /// three of it. Each is answered yes, and the carrier's points in the
    /// ball, sampled on a grid of its chart and joined to their neighbours,
    /// are one piece. A spindle's sheet is answered no. Red where the ball is
    /// asked to be under a share of the carrier's reach, as the bore a band
    /// or two wide is then refused; and where a spindle is read as a ring.
    #[test]
    fn a_ball_wider_than_the_carriers_radius_cuts_it_in_one_piece() {
        /// A carrier's points over its grid.
        type Chart<'a> = &'a dyn Fn(f64, f64) -> Point3<f64>;
        const N: usize = 64;
        let turn = core::f64::consts::TAU;
        let frame = geom::Frame::new(
            Point3::new(0.0, 0.0, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
            Vec3::new(1.0, 0.0, 0.0),
        );
        let step = |i: usize| i as f64 / N as f64;
        // The grid's points in the ball, and how many pieces they fall in:
        // `u` is a whole turn on every one, `v` a turn on the torus alone, and
        // the sphere's two end rows are its poles, one point each.
        let pieces =
            |at: Chart<'_>, (v_turns, poles): (bool, bool), centre: Point3<f64>, within: f64| {
                let inside: Vec<bool> = (0..N * N)
                    .map(|k| (at(step(k % N), step(k / N)) - centre).norm() <= within)
                    .collect();
                let mut seen = vec![false; N * N];
                let mut count = 0;
                for start in 0..N * N {
                    if !inside[start] || seen[start] {
                        continue;
                    }
                    count += 1;
                    let mut stack = vec![start];
                    seen[start] = true;
                    while let Some(k) = stack.pop() {
                        let (u, v) = (k % N, k / N);
                        let mut near = vec![(u + 1) % N + v * N, (u + N - 1) % N + v * N];
                        if v + 1 < N || v_turns {
                            near.push(u + (v + 1) % N * N);
                        }
                        if v > 0 || v_turns {
                            near.push(u + (v + N - 1) % N * N);
                        }
                        if poles && (v == 0 || v + 1 == N) {
                            near.extend((0..N).map(|u| u + v * N));
                        }
                        for n in near {
                            if inside[n] && !seen[n] {
                                seen[n] = true;
                                stack.push(n);
                            }
                        }
                    }
                }
                count
            };
        let read = |surface: &Surface<f64>, centre: Point3<f64>, within: f64| {
            let piece = super::NearPiece::Point(centre.map(|x| Interval::from_bounds(x, x)));
            super::cuts_in_one_piece(
                &geom_core::scalar_map::Reads::read_brackets(surface),
                &piece,
                within,
                band(),
            )
        };
        let edge = band().escalate();
        for r in [1.15 * edge, 3.0 * edge, 10.0 * edge] {
            let radius = geom::Radius::fixture(r, tol());
            let major = 3.0 * r;
            let cylinder = |u: f64, v: f64| {
                let (y, x) = (turn * u).sin_cos();
                Point3::new(r * x, r * y, 8.0 * r * (v - 0.5))
            };
            let sphere = |u: f64, v: f64| {
                let (y, x) = (turn * u).sin_cos();
                let (z, rho) = (0.5 * turn * (v * N as f64 / (N - 1) as f64 - 0.5)).sin_cos();
                Point3::new(r * rho * x, r * rho * y, r * z)
            };
            let torus = |u: f64, v: f64| {
                let (y, x) = (turn * u).sin_cos();
                let (z, rho) = (turn * v).sin_cos();
                let rho = major + r * rho;
                Point3::new(rho * x, rho * y, r * z)
            };
            let carriers: [(&str, Surface<f64>, Chart<'_>, _, f64); 3] = [
                (
                    "a cylinder",
                    Surface::Cylinder { frame, radius },
                    &cylinder,
                    (false, false),
                    0.0,
                ),
                (
                    "a sphere",
                    Surface::Sphere { frame, radius },
                    &sphere,
                    (false, true),
                    0.0,
                ),
                (
                    "a ring torus",
                    Surface::Torus {
                        frame,
                        ring: geom::RingTorus::fixture(major, r, tol()),
                    },
                    &torus,
                    (true, false),
                    major,
                ),
            ];
            for (what, surface, at, joins, spine) in carriers {
                for off in [1.0, 0.5, 1.5] {
                    let centre = Point3::new(spine + off * r, 0.0, 0.0);
                    for within in [0.25 * r, r, 1.7 * r, 3.0 * r] {
                        // A ball that does not reach the carrier cuts nothing,
                        // and one that only just does holds no grid point.
                        if within <= (off - 1.0).abs() * r + 0.1 * r {
                            continue;
                        }
                        let what =
                            format!("{what} of radius {r:e}, {off} r out, within {within:e}");
                        assert!(read(&surface, centre, within), "{what}: one piece");
                        assert_eq!(pieces(at, joins, centre, within), 1, "{what}: as sampled");
                    }
                }
            }
        }
        let r = 10.0 * edge;
        let lemon = Surface::Spindle {
            frame,
            sheet: geom::SpindleSheet::fixture(-0.4 * r, r, tol()),
        };
        assert!(
            !read(&lemon, Point3::new(0.6 * r, 0.0, 0.0), 0.1 * r),
            "a spindle's sheet of tube {r:e} is not read"
        );
    }

    /// The unit cube, its chords described as their faces'
    /// intersections (`described`) or left at the scaffolding door.
    fn cube(described: bool) -> Body<f64> {
        let mut body = crate::test_support_fixtures::geometric_cube::<f64>(tol()).body;
        if described {
            crate::test_support_fixtures::describe_as_intersections(&mut body, tol());
        }
        body
    }

    /// **A face's lifted boundary reads a spline edge once for all the
    /// cells asked of it**: a cube's face beside its spline edge, asked of
    /// a ball the edge's cover clears and of one on the edge that nothing
    /// clears, which walks the edge's pieces. Asked again, of those and of
    /// a third ball its cover clears, it restricts nothing. Red where the
    /// cover is taken again for each ball
    /// ([`geom::Curve3::nearest_over`]), and where the stops keep nothing
    /// ([`geom::Curve3::with_span_memo`] in [`super::lift_arc`]).
    #[test]
    fn a_lifted_boundary_reads_its_spline_edge_once() {
        use geom_core::spline::restrictions;
        let (body, [edge, _]) = two_cubes_on_one_spline_edge(tol());
        let face = body.face_of_linked(body.proven_edge(edge).record().he_plus);
        let stops = lift_boundary(&body, face, band());
        let at = |x: f64| Interval::from_bounds(x, x);
        let ball = |(x, y): (f64, f64), reach: f64| Ball {
            centre: Point3::new(at(x), at(y), at(0.5)),
            reach: at(reach),
        };
        let ask = |b: Ball| clear_of_boundary(&stops, b, band());
        let (clear, met) = (ball((0.5, 0.5), 0.1), ball((1.0, 1.0), 1e-3));
        let (first, told) = restrictions::taken_by(|| [ask(clear), ask(met)]);
        assert_eq!(told, [true, false], "the balls' readings");
        assert!(first > 0, "the first asks read the net");
        let (second, told) =
            restrictions::taken_by(|| [ask(clear), ask(met), ask(ball((0.4, 0.6), 0.1))]);
        assert_eq!(told, [true, false, true], "the balls' readings again");
        assert_eq!(second, 0, "asked again, it restricts nothing");
    }

    /// The plane face whose carrier holds `p` with its normal along `axis`.
    fn plane_face(body: &Body<f64>, axis: usize, at: f64) -> FaceKey {
        body.faces()
            .map(|(k, _)| k)
            .find(|&k| match body.face(k).unwrap().surface().unwrap() {
                geom::Surface::Plane { frame } => {
                    let n = frame.axis_unit().get();
                    let o = frame.origin();
                    let (nc, oc) = match axis {
                        0 => (n.x, o.x),
                        1 => (n.y, o.y),
                        _ => (n.z, o.z),
                    };
                    nc.abs() > 0.9 && (oc - at).abs() < 1e-12
                }
                _ => false,
            })
            .expect("the face")
    }

    fn top(body: &Body<f64>) -> FaceKey {
        plane_face(body, 2, 1.0)
    }

    /// The region of the cell centred at `(x, y, 1)`, `1e-13` across.
    fn region_at(body: &Body<f64>, face: FaceKey, (x, y): (f64, f64)) -> CellRegion {
        let h = 5e-14;
        let geom::Surface::Plane { frame } = *body.face(face).unwrap().surface().unwrap() else {
            unreachable!()
        };
        let p = Point3::new(x, y, 1.0) - frame.origin();
        let (u, v) = (p.dot(frame.u_ref()), p.dot(frame.v_ref()));
        cell_region(body, face, (u - h, u + h), (v - h, v + h), band())
    }

    /// The top face's edge on `y = 0`.
    fn top_front_edge(body: &Body<f64>) -> EdgeKey {
        body.edges()
            .map(|(k, _)| k)
            .find(|&e| {
                let (a, b) = crate::query::edge_ends(body, e);
                let at = |v| *body.get_point(body.get_vertex(v).unwrap().point).unwrap();
                let (p, q): (Point3<f64>, Point3<f64>) = (at(a), at(b));
                p.y.abs() < 1e-12
                    && q.y.abs() < 1e-12
                    && (p.z - 1.0).abs() < 1e-12
                    && (q.z - 1.0).abs() < 1e-12
            })
            .expect("the top face's edge on y = 0")
    }

    /// **A set of a face's carrier read about a piece is placed past the
    /// trim's certified error, by the piece's own distance to each stop.**
    /// On the described cube's top face (every stop's error ε): its edge
    /// `y = 0` from `x = 0` to `1`. Each row reads the set about a piece
    /// ([`super::Near`]) whose station is the piece's middle:
    /// - the feet of a segment `0.6` long beside the edge at `y = ∓3ε`
    ///   (the set read at no reach): `Outside`, `Inside`, where the cell
    ///   spanning the same segment, read by its ball, is `Undecided`;
    /// - at `y = ∓ε/2`: `Undecided`, within the stop's error;
    /// - a segment across the edge: `Undecided`;
    /// - a segment leaving the edge's line at a thousandth of a radian,
    ///   `1e-4` to `9e-4` off it (the taper's sliver): `Inside`;
    /// - a segment `2ε` over the face, read at a reach of `3ε` (at least
    ///   its height, as `Near`'s premise asks, with room for the rounding
    ///   of `1 + 2ε`), at `y = 10ε`: `Inside`; at `y = 2ε`: `Undecided`
    ///   (`2√2 ε` from the edge, less its reach, is under the stop's
    ///   error).
    ///
    /// Red where step 1 is skipped, or where the reach is not taken off
    /// (the `2ε` over, `2ε` in row is placed).
    #[test]
    fn a_set_about_a_piece_is_placed_past_the_trims_certified_error() {
        use super::NearPiece;
        let eps = band().zero();
        let body = cube(true);
        let face = top(&body);
        let stored = body.face(face).unwrap().surface().unwrap();
        let surface = geom_core::scalar_map::Reads::read_brackets(stored);
        let boundary = lift_boundary(&body, face, band());
        let geom::Surface::Plane { frame } = *stored else {
            unreachable!()
        };
        let uv = |p: [f64; 3]| {
            let d = Point3::new(p[0], p[1], p[2]) - frame.origin();
            (d.dot(frame.u_ref()), d.dot(frame.v_ref()))
        };
        let read = |a: [f64; 3], z: [f64; 3], within: f64| {
            let mid = [(a[0] + z[0]) / 2.0, (a[1] + z[1]) / 2.0, 1.0];
            set_side(
                &body,
                face,
                (stored, &surface, &boundary),
                (
                    &{
                        let (line, span) = exact_segment(a, z);
                        NearPiece::over(line, span)
                    },
                    within,
                ),
                uv(mid),
                band(),
            )
        };
        let flat = |x0: f64, y0: f64, x1: f64, y1: f64| read([x0, y0, 1.0], [x1, y1, 1.0], 0.0);
        let rows = [
            (
                flat(0.2, -3.0 * eps, 0.8, -3.0 * eps),
                CellRegion::Outside,
                "3ε out",
            ),
            (
                flat(0.2, 3.0 * eps, 0.8, 3.0 * eps),
                CellRegion::Inside,
                "3ε in",
            ),
            (
                flat(0.2, -0.5 * eps, 0.8, -0.5 * eps),
                CellRegion::Undecided,
                "ε/2 out",
            ),
            (
                flat(0.2, 0.5 * eps, 0.8, 0.5 * eps),
                CellRegion::Undecided,
                "ε/2 in",
            ),
            (
                flat(0.5, -0.1, 0.5, 0.1),
                CellRegion::Undecided,
                "across the edge",
            ),
            (flat(0.1, 1e-4, 0.9, 9e-4), CellRegion::Inside, "the sliver"),
            (
                read(
                    [0.2, 10.0 * eps, 1.0 + 2.0 * eps],
                    [0.8, 10.0 * eps, 1.0 + 2.0 * eps],
                    3.0 * eps,
                ),
                CellRegion::Inside,
                "2ε over, 10ε in",
            ),
            (
                read(
                    [0.2, 2.0 * eps, 1.0 + 2.0 * eps],
                    [0.8, 2.0 * eps, 1.0 + 2.0 * eps],
                    3.0 * eps,
                ),
                CellRegion::Undecided,
                "2ε over, 2ε in",
            ),
        ];
        for (got, want, what) in rows {
            assert_eq!(got, want, "{what}");
        }
        let (u0, v0) = uv([0.2, 3.0 * eps, 1.0]);
        let (u1, v1) = uv([0.8, 3.0 * eps, 1.0]);
        assert_eq!(
            cell_region(
                &body,
                face,
                (u0.min(u1), u0.max(u1)),
                (v0.min(v1), v0.max(v1)),
                band()
            ),
            CellRegion::Undecided,
            "the cell spanning the 3ε segment, by its ball"
        );
    }

    /// The described cube's top face, its stored and lifted carriers and
    /// its lifted boundary, and a reader of a set about a piece on it,
    /// its station at the chart point under `(x, y)`.
    fn top_reader(body: &Body<f64>) -> impl Fn(super::NearPiece, f64, [f64; 2]) -> CellRegion + '_ {
        let face = top(body);
        let stored = body.face(face).unwrap().surface().unwrap();
        let surface = geom_core::scalar_map::Reads::read_brackets(stored);
        let boundary = lift_boundary(body, face, band());
        let geom::Surface::Plane { frame } = *stored else {
            unreachable!()
        };
        move |piece: super::NearPiece, within, [x, y]| {
            let d = Point3::new(x, y, 1.0) - frame.origin();
            set_side(
                body,
                face,
                (stored, &surface, &boundary),
                (&piece, within),
                (d.dot(frame.u_ref()), d.dot(frame.v_ref())),
                band(),
            )
        }
    }

    /// How many edges of a lifted boundary a near run has started.
    fn started(boundary: &[super::BoundaryStop]) -> usize {
        boundary
            .iter()
            .filter(|stop| matches!(stop, super::BoundaryStop::Arc(edge, _) if edge.is_started()))
            .count()
    }

    /// **A near run starts at a stop beside the piece and at no other**
    /// ([`super::clears_every_stop`]), and what it starts is kept where the
    /// caller holds it ([`RunEdge`]): on the cube's top face, whose four
    /// edges are its stops, a set the caller's own distance clears starts
    /// nothing, nor does one that stands farther from every edge than half
    /// its piece's length. A longer piece starts the one edge it runs beside,
    /// and itself. Red where the run is asked before the piece's ball or
    /// before the caller's distance, where a boundary's lift starts its
    /// edges, or where a run is handed an edge of its own and not the one
    /// that is held.
    #[test]
    fn a_run_starts_only_at_a_stop_beside_the_piece() {
        use super::NearPiece;
        let body = cube(true);
        let boundary = lift_boundary(&body, top(&body), band());
        let is_started = |piece: &NearPiece| {
            let NearPiece::Span(edge) = piece else {
                unreachable!("a segment is a span")
            };
            edge.is_started()
        };
        let clears = |piece: &NearPiece, apart| {
            let reach = super::Reach {
                within: 1e-9,
                apart,
            };
            super::clears_every_stop(piece, &boundary, reach, band()).is_some()
        };
        let long = segment([0.2, 0.2, 1.0], [0.8, 0.2, 1.0]);
        assert!(clears(&long, 0.2), "every stop is 0.2 off");
        let short = segment([0.4, 0.5, 1.0], [0.6, 0.5, 1.0]);
        assert!(clears(&short, 0.0), "0.5 off from a middle 0.1 to each end");
        assert_eq!(started(&boundary), 0, "no run was made");
        assert!(
            !is_started(&long) && !is_started(&short),
            "nor one from a piece"
        );
        assert!(
            clears(&long, 0.0),
            "the run finds what the ball does not say"
        );
        assert_eq!(started(&boundary), 1, "the edge it runs beside, alone");
        assert!(is_started(&long), "the run was from the piece");
        let unread = [super::BoundaryStop::Unreadable];
        let far = super::Reach {
            within: 0.0,
            apart: 1.0,
        };
        assert!(
            super::clears_every_stop(&short, &unread, far, band()).is_none(),
            "a boundary that did not read clears nothing, whatever the caller knows"
        );
    }

    /// **A stop is dropped off a piece's middle only past the piece's own
    /// half length, the set's reach and the stop's error**
    /// ([`super::NearPiece::ball`]): on the cube's top face, segments square to the
    /// edge `y = 0` that end `g` short of it, where the ball's bound is the
    /// distance itself. The first clears with no run. Of the rest, each red
    /// where the bound leaves out one term: the half length, the error (ε)
    /// and the set's reach.
    #[test]
    fn a_stop_is_dropped_off_a_middle_past_every_term_of_the_bound() {
        let body = cube(true);
        let boundary = lift_boundary(&body, top(&body), band());
        let eps = band().zero();
        let clears = |g: f64, within: f64| {
            let piece = segment([0.5, 0.4, 1.0], [0.5, g * eps, 1.0]);
            super::clears_every_stop(&piece, &boundary, Reach::of(within * eps), band()).is_some()
        };
        assert!(clears(3.0, 0.0), "3 eps short, past the error");
        assert_eq!(started(&boundary), 0, "by the ball alone");
        assert!(!clears(-1.0, 0.0), "across the edge, its middle 0.2 off");
        assert!(!clears(0.5, 0.0), "half an eps short, within the error");
        assert!(!clears(3.0, 2.5), "3 eps short, the set 2.5 eps wide");
    }

    /// **A stop that the caller's own distance clears is asked nothing
    /// else** ([`super::Reach::apart`]): a vertex a metre off a unit
    /// segment's middle, every coordinate `w` wide, and a set that reaches
    /// to just short of the least distance any member of the two has. Read
    /// for itself the vertex does not clear, its distance being as wide as
    /// the points are. Red where a reading of the vertex comes before the
    /// caller's distance and gives the set up.
    #[test]
    fn a_wide_vertex_is_cleared_by_the_callers_own_distance() {
        for w in [1e-12, 1e-9, 1e-7] {
            let p = |x: f64, y: f64| {
                Point3::new(x, y, 0.0).map(|c| Interval::from_bounds(c - w, c + w))
            };
            let piece = super::NearPiece::chord([p(-0.5, 0.0), p(0.5, 0.0)]);
            let stops = [BoundaryStop::Vertex(p(0.0, 1.0), StopError::Certified(0.0))];
            let held = 1.0 - 2.0 * w;
            let clears = |apart| {
                let reach = super::Reach {
                    within: held * (1.0 - 1e-15),
                    apart,
                };
                super::clears_every_stop(&piece, &stops, reach, band()).is_some()
            };
            assert!(clears(held), "{w:e} wide: the caller's distance clears");
            assert!(!clears(0.0), "{w:e} wide: the vertex's own does not");
        }
    }

    /// **A conic is not cleared off its middle point alone**
    /// ([`crate::containment::conic_floor`]): half a circle and half an ellipse, and a
    /// ball a hundredth wide about a point of each at its start, its middle
    /// and its end, none clear; one a metre off, clear. Red where the most
    /// that the arc lies from its middle is left out, or read short.
    #[test]
    fn a_ball_about_any_point_of_a_conic_is_not_clear_of_it() {
        use geom_core::Size;
        let at = |x: f64| Interval::from_bounds(x, x);
        let (o, z, x) = (
            Point3::new(at(0.0), at(0.0), at(0.0)),
            Vec3::new(at(0.0), at(0.0), at(1.0)),
            Vec3::new(at(1.0), at(0.0), at(0.0)),
        );
        let [a, b] = [0.4, 0.3].map(|r| Size::fixture(at(r)));
        let pi = core::f64::consts::PI;
        for conic in [
            geom::Curve3::circle(o, z, a, x),
            geom::Curve3::ellipse(o, z, a, b, x).unwrap(),
        ] {
            let clear = |centre: Point3<Interval>| {
                let edge = geom_brep::RunEdge::new(conic.clone(), (at(0.0), at(pi)));
                Ball::holding(centre, centre + x * at(0.01)).clear_of_edge(
                    &edge,
                    StopError::Certified(0.0),
                    band(),
                )
            };
            for t in [0.0, 0.5 * pi, pi] {
                assert!(!clear(conic.eval(at(t))), "about its point at {t}");
            }
            assert!(clear(o + x * at(1.5)), "a metre off");
        }
    }

    /// **A near run is cut while a cut may clear its stop, and no longer**
    /// ([`super::run_clears`]), against the edge `y = 0` of the cube's top
    /// face. An arc that ends `1e-3` short of the edge, on a circle that
    /// crosses it, clears it only once it is cut: red where a run is read by
    /// its first low end alone. A segment that ends half an ε short of the
    /// edge, inside the edge's error (ε), never clears, and the run ends in a
    /// few cuts: red where it goes on until a point is found within the set's
    /// own reach.
    #[test]
    fn a_run_is_cut_while_a_cut_may_clear_its_stop_and_no_longer() {
        use geom_brep::{NearRun, RunPart};
        let body = cube(true);
        let boundary = lift_boundary(&body, top(&body), band());
        let edge = body.edge(top_front_edge(&body)).unwrap();
        let edge = lift_arc(edge.certified().unwrap());
        let eps = band().zero();
        let at = |x: f64| Interval::from_bounds(x, x);
        let run = |piece: &super::NearPiece| {
            let mut run = NearRun::of(piece.run_from(), &[RunPart::Edge(&edge)]).unwrap();
            let clears = super::run_clears(&mut run, at(0.0), StopError::Certified(eps), band());
            (clears, run.cuts())
        };
        // Its point at `t` stands `0.2 − 0.3·cos t` from the edge.
        let round = geom::Curve3::circle(
            Point3::new(at(0.5), at(0.2), at(1.0)),
            Vec3::new(at(0.0), at(0.0), at(1.0)),
            geom_core::Size::fixture(at(0.3)),
            Vec3::new(at(0.0), at(-1.0), at(0.0)),
        );
        let arc = super::NearPiece::over(round, (at((0.199_f64 / 0.3).acos()), at(2.8)));
        let (clears, cuts) = run(&arc);
        assert!(clears && cuts > 0, "an arc 1e-3 off: {clears}, {cuts} cuts");
        assert!(
            super::clears_every_stop(&arc, &boundary, Reach::of(0.0), band()).is_some(),
            "and so the set about it"
        );
        let (clears, cuts) = run(&segment([0.5, 0.4, 1.0], [0.5, 0.5 * eps, 1.0]));
        assert!(
            !clears && cuts <= 4,
            "within the error: {clears}, {cuts} cuts"
        );
    }

    /// A segment of exact ends, as a piece.
    fn segment(a: [f64; 3], z: [f64; 3]) -> super::NearPiece {
        let (line, span) = exact_segment(a, z);
        super::NearPiece::over(line, span)
    }

    /// **A set whose piece comes within the stops' error of the trim
    /// anywhere along it is undecided, wherever its station stands.** On
    /// the described cube's top face (edge `y = 0` from `x = 0` to `1`,
    /// every stop's error ε), sets read at no reach about pieces lying in
    /// its plane, unless said:
    /// - segments that leave the station far off the edge and close on it
    ///   only at their far end: a shallow crossing, an end half an ε
    ///   short, a segment cutting the corner from outside to inside: each
    ///   undecided; an end three ε short: `Outside`;
    /// - a segment 3ε outside the edge with its station inside the face:
    ///   undecided, and so with its station half a unit out (the set
    ///   read holds the station, and so meets the trim);
    /// - a segment 3ε inside, its station 3ε outside: undecided;
    /// - past the corner outside, and long outside past both corners:
    ///   `Outside`; through the corner: undecided;
    /// - a point 3ε out, and 3ε in: `Outside`, `Inside`; half an ε out:
    ///   undecided; a box across the edge: undecided;
    /// - a segment `0.05` over the plane, its feet `0.2` out, read at a
    ///   reach of `0.06`: `Outside`; a slanted segment from over the
    ///   outside to over the inside, read at its height, from either
    ///   end's station: undecided.
    ///
    /// Red where a stop is cleared by the piece's distance from above
    /// rather than below (the shallow crossing, the end half an ε short
    /// and the corner cut clear), where the set's reach is `within`
    /// alone, the station's distance not taken (the station inside reads
    /// `Inside`), and where step 1 is skipped, a stop is cleared at no
    /// error, or the reach is not taken off.
    #[test]
    fn a_set_whose_piece_comes_within_the_stops_error_anywhere_is_undecided() {
        use super::NearPiece;
        use CellRegion::{Inside, Outside, Undecided};
        let eps = band().zero();
        let body = cube(true);
        let read = top_reader(&body);
        let at = |x: f64| Interval::from_bounds(x, x);
        let pt = |q: [f64; 3]| Point3::new(at(q[0]), at(q[1]), at(q[2]));
        let o = 1.0;
        let rows: [(&str, CellRegion, CellRegion); 18] = [
            (
                "a shallow crossing far from the outside station",
                read(segment([0.1, -1e-3, o], [0.9, 1e-7, o]), 0.0, [0.5, -5e-4]),
                Undecided,
            ),
            (
                "an end half an eps short of the edge",
                read(
                    segment([0.1, -1e-3, o], [0.9, -0.5 * eps, o]),
                    0.0,
                    [0.5, -5e-4],
                ),
                Undecided,
            ),
            (
                "an end three eps short of the edge",
                read(
                    segment([0.1, -1e-3, o], [0.9, -3.0 * eps, o]),
                    0.0,
                    [0.5, -5e-4],
                ),
                Outside,
            ),
            (
                "outside, its station inside the face",
                read(
                    segment([0.2, -3.0 * eps, o], [0.8, -3.0 * eps, o]),
                    0.0,
                    [0.5, 0.5],
                ),
                Undecided,
            ),
            (
                "outside, its station far outside",
                read(
                    segment([0.2, -3.0 * eps, o], [0.8, -3.0 * eps, o]),
                    0.0,
                    [0.5, -0.5],
                ),
                Undecided,
            ),
            (
                "inside, its station outside",
                read(
                    segment([0.2, 3.0 * eps, o], [0.8, 3.0 * eps, o]),
                    0.0,
                    [0.5, -3.0 * eps],
                ),
                Undecided,
            ),
            (
                "past the corner, outside",
                read(
                    segment([-0.1, 0.05, o], [0.05, -0.1, o]),
                    0.0,
                    [-0.025, -0.025],
                ),
                Outside,
            ),
            (
                "through the corner",
                read(segment([-0.1, 0.1, o], [0.1, -0.1, o]), 0.0, [0.0, 0.0]),
                Undecided,
            ),
            (
                "cutting the corner, its station inside",
                read(segment([-0.1, 0.2, o], [0.2, -0.1, o]), 0.0, [0.05, 0.05]),
                Undecided,
            ),
            (
                "long outside, past both corners",
                read(
                    segment([-0.5, -3.0 * eps, o], [1.5, -3.0 * eps, o]),
                    0.0,
                    [0.5, -3.0 * eps],
                ),
                Outside,
            ),
            (
                "outside along the side x = 0",
                read(
                    segment([-3.0 * eps, -0.5, o], [-3.0 * eps, 1.5, o]),
                    0.0,
                    [-3.0 * eps, 0.5],
                ),
                Outside,
            ),
            (
                "a point 3 eps out",
                read(
                    NearPiece::Point(pt([0.5, -3.0 * eps, o])),
                    0.0,
                    [0.5, -3.0 * eps],
                ),
                Outside,
            ),
            (
                "a point 3 eps in",
                read(
                    NearPiece::Point(pt([0.5, 3.0 * eps, o])),
                    0.0,
                    [0.5, 3.0 * eps],
                ),
                Inside,
            ),
            (
                "a point half an eps out",
                read(
                    NearPiece::Point(pt([0.5, -0.5 * eps, o])),
                    0.0,
                    [0.5, -0.5 * eps],
                ),
                Undecided,
            ),
            (
                "a box across the edge",
                read(
                    NearPiece::Point(Point3::new(
                        at(0.5),
                        Interval::from_bounds(-1e-3, 1e-3),
                        at(o),
                    )),
                    0.0,
                    [0.5, -1e-3],
                ),
                Undecided,
            ),
            (
                "0.05 over the plane, its feet 0.2 out, read at 0.06",
                read(
                    segment([0.2, -0.2, 1.05], [0.8, -0.2, 1.05]),
                    0.06,
                    [0.5, -0.2],
                ),
                Outside,
            ),
            (
                "slanted, from over the outside to over the inside",
                read(segment([0.5, -0.4, 1.4], [0.5, 0.4, 2.2]), 1.3, [0.5, 0.0]),
                Undecided,
            ),
            (
                "slanted, its low end outside, its station under it",
                read(segment([0.5, -0.4, 1.0], [0.5, 0.4, 1.8]), 0.9, [0.5, -0.4]),
                Undecided,
            ),
        ];
        let wrong: Vec<_> = rows
            .iter()
            .filter(|(_, got, want)| got != want)
            .map(|(what, got, want)| format!("{what}: {got:?}, want {want:?}"))
            .collect();
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    /// **A set about a piece that leaves the carrier is undecided.**
    /// `Near`'s premise is that every point of the piece lies within the
    /// set's reach of the carrier; a piece that leaves it farther has
    /// points whose ball meets no carrier point, and the set can fall in
    /// two parts, one each side of the trim. On the described cube's top
    /// face:
    /// - an arc in `x = ½` of radius `½` about `(½, 0, 0.7)`, standing on
    ///   the plane at `y = −0.4` (off the face) and `y = 0.4` (on it),
    ///   `0.2` over the edge `y = 0` between, read at `1e-6`;
    /// - a half circle of radius `0.2` about `(½, 0, 1)` in `x = ½`, from
    ///   `(½, 0.2, 1)` on the face over the edge to `(½, −0.2, 1)` off it,
    ///   read at ε.
    ///
    /// Each is read from a station at either end, and each is undecided.
    /// Red where the premise is not checked: the station off the face
    /// reads `Outside`, the one on it `Inside`.
    #[test]
    fn a_set_about_a_piece_that_leaves_the_carrier_is_undecided() {
        let eps = band().zero();
        let body = cube(true);
        let read = top_reader(&body);
        let arc = |centre: [f64; 3], radius: f64, toward: [f64; 3], span: (f64, f64)| {
            let circle: geom::Curve3<Interval> =
                geom_core::scalar_map::Reads::read_brackets(&geom::Curve3::<f64>::circle(
                    Point3::new(centre[0], centre[1], centre[2]),
                    Vec3::new(1.0, 0.0, 0.0),
                    geom_core::Size::fixture(radius),
                    Vec3::new(toward[0], toward[1], toward[2]),
                ));
            let at = |x: f64| Interval::from_bounds(x, x);
            super::NearPiece::over(circle, (at(span.0), at(span.1)))
        };
        let t = 0.6f64.acos();
        let standing = || arc([0.5, 0.0, 0.7], 0.5, [0.0, 0.0, 1.0], (-t, t));
        let half = || {
            arc(
                [0.5, 0.0, 1.0],
                0.2,
                [0.0, 1.0, 0.0],
                (0.0, core::f64::consts::PI),
            )
        };
        for (what, got) in [
            (
                "standing, from off the face",
                read(standing(), 1e-6, [0.5, -0.4]),
            ),
            (
                "standing, from on the face",
                read(standing(), 1e-6, [0.5, 0.4]),
            ),
            (
                "the half circle, from off the face",
                read(half(), eps, [0.5, -0.2]),
            ),
            (
                "the half circle, from on the face",
                read(half(), eps, [0.5, 0.2]),
            ),
        ] {
            assert_eq!(got, CellRegion::Undecided, "{what}");
        }
    }

    /// The errors of a face's stops, arcs then vertices.
    fn errors(body: &Body<f64>, face: FaceKey) -> (Vec<StopError>, Vec<StopError>) {
        let stops = lift_boundary(body, face, band());
        let arcs = stops.iter().filter_map(|s| match s {
            BoundaryStop::Arc(_, e) => Some(*e),
            _ => None,
        });
        let vertices = stops.iter().filter_map(|s| match s {
            BoundaryStop::Vertex(_, e) => Some(*e),
            _ => None,
        });
        (arcs.collect(), vertices.collect())
    }

    /// Whether `e` is certified within `[lo, hi]`.
    fn certified_in(e: StopError, (lo, hi): (f64, f64)) -> bool {
        matches!(e, StopError::Certified(m) if lo <= m && m <= hi)
    }

    /// The top face re-charted, after its edges were certified, on a copy
    /// of its plane lifted by `h` (the unvouched swap, which strands
    /// nothing).
    fn lifted_top(mut body: Body<f64>, h: f64) -> (Body<f64>, FaceKey) {
        let face = top(&body);
        let geom::Surface::Plane { frame } = *body.face(face).unwrap().surface().unwrap() else {
            unreachable!()
        };
        let lifted = geom::Frame::new(
            frame.origin() + Vec3::new(0.0, 0.0, h),
            frame.axis(),
            frame.u_ref(),
        );
        body.set_face_surface_unvouched_for_tests(
            face,
            crate::construction::FaceSurface::New {
                surface: geom::Surface::Plane { frame: lifted },
                sense: geom_brep::FaceSense::ALONG,
            },
        )
        .expect("the top face re-charted");
        (body, face)
    }

    /// **A cube's trim is decided at its certified error, and at the band
    /// where it has none.** The cube's chords, described as their faces'
    /// intersections (a certificate read) or scaffolded (none to read, the
    /// bound derived), carry the band's zero, `ε`, and their end
    /// residuals, rounding, so every stop's error is `ε` to rounding, and
    /// the point door places at `(ε/2, ε)`. `3ε` off the edge, past it and
    /// inside the band, a cell is decided; `ε/2` off it, within the error,
    /// none is. With the top face's plane lifted `1.5ε` off its scaffolded
    /// edges no bound holds: every stop reads the band, and neither cell
    /// `3ε` off is decided. Red if an edge with no certificate reads the
    /// band, if a cell within the error is decided, or if an edge no
    /// reading holds to the face is given an error.
    #[test]
    fn placement_decides_at_the_trims_certified_error_and_only_there() {
        let eps = band().zero();
        for (what, body) in [("described", cube(true)), ("scaffolded", cube(false))] {
            let face = top(&body);
            let (arcs, vertices) = errors(&body, face);
            assert!(
                arcs.iter()
                    .chain(&vertices)
                    .all(|e| certified_in(*e, (eps, eps * (1.0 + 1e-6)))),
                "every {what} stop's error is ε to rounding: {arcs:?} {vertices:?}"
            );
            let surface = body.face(face).unwrap().surface().unwrap().clone();
            let placed = placement_band(&surface, &lift_boundary(&body, face, band()), band());
            assert!(
                (placed.escalate() - eps).abs() < 1e-6 * eps
                    && (placed.zero() - eps / 2.0).abs() < 1e-6 * eps,
                "{what}: the point door places at the trim's error: {placed:?}"
            );
            for (y, want) in [
                (-3.0, CellRegion::Outside),
                (3.0, CellRegion::Inside),
                (-0.5, CellRegion::Undecided),
                (0.5, CellRegion::Undecided),
            ] {
                assert_eq!(
                    region_at(&body, face, (0.5, y * eps)),
                    want,
                    "{what}, {y}ε in"
                );
            }
        }
        let (body, face) = lifted_top(cube(false), 1.5 * eps);
        let (arcs, vertices) = errors(&body, face);
        assert!(
            arcs.iter().chain(&vertices).all(|e| *e == StopError::Band),
            "no bound, the band: {arcs:?} {vertices:?}"
        );
        for (y, want) in [
            (-3.0, CellRegion::Undecided),
            (3.0, CellRegion::Undecided),
            (-30.0, CellRegion::Outside),
        ] {
            assert_eq!(
                region_at(&body, face, (0.5, y * eps)),
                want,
                "no bound, {y}ε in"
            );
        }
    }

    /// An analytic surface's kind and sizes, beside its frame.
    #[derive(Clone, Copy, Debug)]
    enum Shape {
        Plane,
        Cylinder(f64),
        /// By its half-angle, read on its opening nappe.
        Cone(f64),
        Sphere(f64),
        Torus(f64, f64),
    }

    type OnFrame = (Shape, geom::Frame<f64>);

    fn framed(o: [f64; 3], axis: Vec3<f64>, u_ref: Vec3<f64>) -> geom::Frame<f64> {
        geom::Frame::new(Point3::new(o[0], o[1], o[2]), axis, u_ref)
    }

    /// The surface every point of which stands `h` off the one placed,
    /// along its normal, and a point's distance from it.
    fn moved((shape, frame): OnFrame, h: f64) -> (geom::Surface<f64>, impl Fn(Point3<f64>) -> f64) {
        use geom::Surface;
        let along = |by: f64| {
            geom::Frame::new(
                frame.origin() + frame.axis() * by,
                frame.axis(),
                frame.u_ref(),
            )
        };
        let radius = |r: f64| geom::Radius::fixture(r, tol());
        // The surface, and a point's height over the placed one from its
        // distance `rho` off the axis and its height `z` along it.
        let (surface, height): (_, Box<dyn Fn(f64, f64) -> f64>) = match shape {
            Shape::Plane => (Surface::Plane { frame: along(h) }, Box::new(|_, z| z)),
            Shape::Cylinder(r) => (
                Surface::Cylinder {
                    frame,
                    radius: radius(r + h),
                },
                Box::new(move |rho, _| rho - r),
            ),
            Shape::Cone(a) => (
                Surface::Cone(geom::Cone::at_apex(
                    along(-h / a.sin()),
                    geom::ConeSlope::fixture_half_angle(a),
                )),
                Box::new(move |rho, z| rho * a.cos() - z * a.sin()),
            ),
            Shape::Sphere(r) => (
                Surface::Sphere {
                    frame,
                    radius: radius(r + h),
                },
                Box::new(move |rho, z| rho.hypot(z) - r),
            ),
            Shape::Torus(big, r) => (
                Surface::Torus {
                    frame,
                    ring: geom::RingTorus::fixture(big, r + h, tol()),
                },
                Box::new(move |rho, z| (rho - big).hypot(z) - r),
            ),
        };
        let distance = move |p: Point3<f64>| {
            let d = p - frame.origin();
            let axis = frame.axis();
            (height(d.cross(axis).norm(), d.dot(axis)) - h).abs()
        };
        (surface, distance)
    }

    /// The greatest `distance` of `curve`'s points over its span, at 201 of
    /// them, its middle among them.
    fn sampled(curve: &geom_brep::EdgeCurve<f64>, distance: impl Fn(Point3<f64>) -> f64) -> f64 {
        let (t0, t1) = curve.params();
        (0..=200_u32)
            .map(|i| distance(curve.carrier().eval(t0 + (t1 - t0) * f64::from(i) / 200.0)))
            .fold(0.0, f64::max)
    }

    /// `spec` certified between its carrier's own ends, on `keys`' surfaces.
    fn certified(
        keys: &Body<f64>,
        spec: geom_brep::EdgeCurveSpec<f64>,
    ) -> geom_brep::EdgeCurve<f64> {
        let (start, end) = (
            spec.carrier.eval(spec.param_start),
            spec.carrier.eval(spec.param_end),
        );
        geom_brep::EdgeCurve::certify(
            spec,
            start,
            end,
            |k| keys.get_surface(k).cloned(),
            geom_brep::ReachBounds::exact(geom_core::test_support::fixture_lever(1.0)),
            band(),
            geom_brep::NurbsLane::certified(),
        )
        .unwrap_or_else(|e| panic!("the edge certifies: {e:?}"))
    }

    /// `curve`'s errors from `face`, each vertex anywhere in a box `off`
    /// metres long from its carrier's end.
    fn errors_of(
        curve: &geom_brep::EdgeCurve<f64>,
        face: &geom::Surface<f64>,
        off: f64,
    ) -> super::EdgeErrors {
        let arc = super::lift_arc(curve);
        let zero = Interval::from_bounds(0.0, 0.0);
        let off = Vec3::new(zero, Interval::from_bounds(0.0, off), zero);
        let (t0, t1) = arc.span();
        let ends = [t0, t1].map(|t| Some(arc.carrier().eval(t) + off));
        super::EdgeErrors::of(curve, &arc, face, ends, band())
    }

    /// **Every kind of edge gives its distance from an analytic face, and
    /// none where it stands off it.** One edge per description and
    /// carrier, each on its own face or faces, of all five analytic kinds,
    /// and each face moved `h` off it along its normal ([`moved`]). Its
    /// error along it is at least its greatest sampled distance from the
    /// moved face, and at most `ε` to rounding, at `h` up to `0.9ε`; its
    /// ends', with each vertex up to `0.3ε` off, hold that beside it; and at
    /// `1.5ε` and `30ε`, past the reading's zero and past the band, both are
    /// the band. The edges of a dome that
    /// holds them read rounding, by its rows ([`crate::spline_stops`]).
    ///
    /// Red where an edge with no locus certificate reads the band, where
    /// an edge read off the face is given an error, where the error is under
    /// the distance, and where the vertices' distances are dropped or taken
    /// from below.
    #[test]
    #[allow(clippy::too_many_lines)] // one table
    fn every_kind_of_edge_gives_its_distance_from_an_analytic_face() {
        use geom::{Curve3, Surface};
        use geom_brep::{CurveSelector, EdgeCurveSpec, EdgeDescriptionSpec, SurfacePair};
        let eps = band().zero();
        let (x, y, z) = (Vec3::unit_x(), Vec3::unit_y(), Vec3::unit_z());
        let o = [0.0; 3];
        let at = |p: [f64; 3]| Point3::new(p[0], p[1], p[2]);
        let size = geom_core::Size::fixture;
        let (cone_angle, tilt) = (0.5_f64, 0.4_f64);
        let mut keys = Body::<f64>::new();
        let mut face = |placed: OnFrame| (keys.add_surface(moved(placed, 0.0).0), placed);
        let floor = face((Shape::Plane, framed(o, z, x)));
        let coplanar = face((Shape::Plane, framed([2.0, 1.0, 0.0], z, y)));
        let front = face((Shape::Plane, framed(o, y, x)));
        // Its frame's axis and seam, tilted from the wall's.
        let (up, across) = (
            Vec3::new(-tilt.sin(), 0.0, tilt.cos()),
            Vec3::new(tilt.cos(), 0.0, tilt.sin()),
        );
        let slant = face((Shape::Plane, framed(o, up, across)));
        let wall = face((Shape::Cylinder(1.0), framed(o, z, x)));
        let lying = face((Shape::Cylinder(1.0), framed([0.0, 0.0, 1.0], x, y)));
        let cone = face((Shape::Cone(cone_angle), framed(o, z, x)));
        let ball = face((Shape::Sphere(1.0), framed(o, z, x)));
        let ring = face((Shape::Torus(3.0, 1.0), framed(o, z, x)));
        let dome = keys.add_surface(Surface::Nurbs(std::sync::Arc::new(
            crate::test_support_fixtures::dome(),
        )));
        let line = |a: [f64; 3], b: [f64; 3], description: Option<EdgeDescriptionSpec<f64>>| {
            let mut spec = EdgeCurveSpec::line_between(at(a), at(b));
            if let Some(description) = description {
                spec.description = description;
            }
            spec
        };
        let along_x = |d| line(o, [1.0, 0.0, 0.0], d);
        // An arc of the circle about `z` of radius `r` at height `h`.
        let arc = |r: f64, h: f64, key| {
            EdgeCurveSpec::arc_of_circle(
                geom_brep::StatedCurve::new(Curve3::circle(at([0.0, 0.0, h]), z, size(r), x)),
                0.2,
                1.7,
            )
            .unwrap()
            .at_rest_in_chart(key, false)
        };
        let section = |a, b, carrier: Curve3<f64>, (t0, t1): (f64, f64)| EdgeCurveSpec {
            description: EdgeDescriptionSpec::Intersection {
                pair: SurfacePair::new(a, b),
                selector: CurveSelector::Witness(carrier.eval(0.5 * (t0 + t1))),
            },
            carrier: geom_brep::StatedCurve::new(carrier),
            param_start: t0,
            param_end: t1,
        };
        let ellipse =
            Curve3::ellipse(at(o), up, size(1.0 / tilt.cos()), size(1.0), across).unwrap();
        // A cubic through points half a thousandth of a radian apart on the
        // unit circle, which it leaves by under a hundredth of any ε.
        let points: Vec<_> = (0..=4_u32)
            .map(|i| (0.3 + 5e-4 * f64::from(i)).sin_cos())
            .map(|(s, c)| Point3::new(c, s, 0.0))
            .collect();
        let fitted = geom::NurbsCurve3::interpolate(&points, 3).unwrap();
        let fitted_span = fitted.domain();
        let (cap, oval) =
            crate::test_support_fixtures::spiric_cap(3.0, 1.0, 1.0, (0.2, 1.2), tol());
        let edges = [
            ("scaffold line", along_x(None), vec![floor.1]),
            (
                "chart line",
                along_x(Some(EdgeDescriptionSpec::chart(floor.0))),
                vec![floor.1],
            ),
            ("chart circle", arc(1.0, 0.0, floor.0), vec![floor.1]),
            (
                "chart ruling",
                line(
                    [1.0, 0.0, 0.0],
                    [1.0, 0.0, 1.0],
                    Some(EdgeDescriptionSpec::chart(wall.0)),
                ),
                vec![wall.1],
            ),
            (
                "a cone's parallel",
                arc(cone_angle.tan(), 1.0, cone.0),
                vec![cone.1],
            ),
            ("a sphere's parallel", arc(0.8, 0.6, ball.0), vec![ball.1]),
            ("a torus's parallel", arc(3.6, 0.8, ring.0), vec![ring.1]),
            (
                "on-pair line",
                along_x(Some(EdgeDescriptionSpec::on_pair(SurfacePair::new(
                    floor.0, coplanar.0,
                )))),
                vec![floor.1, coplanar.1],
            ),
            (
                "tangent line",
                along_x(Some(EdgeDescriptionSpec::TangentIntersection {
                    pair: SurfacePair::new(floor.0, lying.0),
                    witness: Point3::new(0.5, 0.0, 0.0),
                })),
                vec![floor.1, lying.1],
            ),
            (
                "intersection with a spline",
                line(
                    [0.0, 0.0, 1.0],
                    [1.0, 0.0, 1.0],
                    Some(EdgeDescriptionSpec::Intersection {
                        pair: SurfacePair::new(front.0, dome),
                        selector: CurveSelector::Witness(Point3::new(0.5, 0.0, 1.0)),
                    }),
                ),
                vec![front.1],
            ),
            (
                "ellipse",
                section(wall.0, slant.0, ellipse, (0.2, 1.7)),
                vec![wall.1, slant.1],
            ),
            (
                "fitted spline",
                section(
                    floor.0,
                    wall.0,
                    Curve3::Nurbs(std::sync::Arc::new(fitted)),
                    fitted_span,
                ),
                vec![floor.1, wall.1],
            ),
        ];
        let edges = edges
            .map(|(what, spec, faces)| (what, certified(&keys, spec), faces))
            .into_iter()
            .chain([(
                "spiric",
                cap.edge(oval).and_then(|e| e.certified()).unwrap().clone(),
                vec![(Shape::Plane, framed([1.0, 0.0, 0.0], x, z)), ring.1],
            )]);
        for (what, curve, faces) in edges {
            let straight = matches!(curve.carrier(), Curve3::Line(_));
            for (face, h) in faces
                .iter()
                .flat_map(|f| [-0.9, 0.0, 0.4, 0.9, 1.5, 30.0].map(|h| (f, h)))
            {
                let (surface, distance) = moved(*face, h * eps);
                let got = errors_of(&curve, &surface, 0.3 * eps);
                let far = sampled(&curve, distance);
                assert!(
                    (far - h.abs() * eps).abs() < 0.02 * eps,
                    "{what}: {face:?} stands {h}ε off, sampled {far:e}"
                );
                if h > 1.0 {
                    assert_eq!(
                        (got.along, got.at_ends),
                        (StopError::Band, StopError::Band),
                        "{what}, {h}ε off {face:?}"
                    );
                    continue;
                }
                let ends = (far + 0.3 * eps, 1.31 * eps);
                let along = if straight { ends } else { (far, 1.01 * eps) };
                assert!(
                    certified_in(got.along, along) && certified_in(got.at_ends, ends),
                    "{what}, {h}ε off {face:?}, sampled {far:e}: {got:?}"
                );
            }
        }
        let (domed, top) = crate::test_support_fixtures::domed_cube();
        let (arcs, vertices) = errors(&domed, top);
        assert!(
            arcs.iter()
                .chain(&vertices)
                .all(|e| certified_in(*e, (0.0, 1e-13))),
            "a dome's stops: {arcs:?} {vertices:?}"
        );
    }

    /// **An edge's error is over its whole span.** Edges whose ends lie on
    /// the face and whose middle stands `sε` off it: a chord sagging inside
    /// a sphere and inside a cylinder, and an arc of a circle on a plane
    /// tilted about the chord between its ends. At `s < 1` the error is at
    /// least the greatest sampled distance; past `ε` the edge has none, and
    /// reads the band. Red where only the edge's ends are read.
    #[test]
    fn an_edges_error_is_its_greatest_distance_over_its_span() {
        use geom_brep::EdgeCurveSpec;
        let eps = band().zero();
        let (x, y, z) = (Vec3::unit_x(), Vec3::unit_y(), Vec3::unit_z());
        let keys = Body::<f64>::new();
        for s in [0.3, 0.9, 1.5, 3.0, 8.0, 15.0] {
            let sag = s * eps;
            // The chord of the unit circle about `z` whose middle is `sag`
            // inside it, and an arc whose own middle, `rise` past its chord,
            // stands `sag` off a plane tilted by the angle of that sine.
            let half = (2.0 * sag - sag * sag).sqrt();
            let chord = EdgeCurveSpec::line_between(
                Point3::new(1.0 - sag, -half, 0.0),
                Point3::new(1.0 - sag, half, 0.0),
            );
            let circle =
                geom::Curve3::circle(Point3::origin(), z, geom_core::Size::fixture(1.0), x);
            let tilted =
                EdgeCurveSpec::arc_of_circle(geom_brep::StatedCurve::new(circle), -0.5, 0.5)
                    .unwrap();
            let rise = 1.0 - 0.5_f64.cos();
            let sine = sag / rise;
            let cosine = (1.0 - sine * sine).sqrt();
            let plane = framed([0.5_f64.cos(), 0.0, 0.0], Vec3::new(-sine, 0.0, cosine), y);
            for (what, spec, placed) in [
                (
                    "a chord in a sphere",
                    chord.clone(),
                    (Shape::Sphere(1.0), framed([0.0; 3], z, x)),
                ),
                (
                    "a chord in a cylinder",
                    chord,
                    (Shape::Cylinder(1.0), framed([0.0; 3], z, x)),
                ),
                ("an arc on a tilted plane", tilted, (Shape::Plane, plane)),
            ] {
                let curve = certified(&keys, spec);
                let (face, distance) = moved(placed, 0.0);
                let (t0, t1) = curve.params();
                let at_an_end = [t0, t1]
                    .map(|t| distance(curve.carrier().eval(t)))
                    .into_iter()
                    .fold(0.0, f64::max);
                let far = sampled(&curve, distance);
                assert!(
                    at_an_end < 0.01 * eps && (far - sag).abs() < 0.01 * eps,
                    "{what}: {at_an_end:e} off at an end and {far:e} between, for {s}ε"
                );
                let got = errors_of(&curve, &face, 0.0).along;
                if s < 1.0 {
                    assert!(
                        certified_in(got, (far, 1.01 * eps)),
                        "{what}, {s}ε off in its middle: {got:?}"
                    );
                } else {
                    assert_eq!(got, StopError::Band, "{what}, {s}ε off in its middle");
                }
            }
        }
    }

    /// **A stop is cleared past its certified error, and only past it**
    /// ([`stop_clear`]): a ball of reach `ε` about the origin, and a stop at
    /// a floor `ε + g` from its centre, with an error `m = ε`. A gap
    /// `g ∈ [0.6m, 0.9m]` (between `m/2` and `m`) is not cleared, nor one
    /// straddling `m`; one past it is; a stop with no certified error is
    /// read at the band. Red where the step clears at anything finer than
    /// the error, at `0` or at `m/2`, which the centre's own placement
    /// does not catch for a cell whose ball, not its centre, comes within
    /// the error.
    #[test]
    fn a_stop_is_cleared_past_its_certified_error_and_only_past_it() {
        let eps = band().zero();
        let at = |x: f64| Interval::from_bounds(x, x);
        let centre = Point3::new(at(0.0), at(0.0), at(0.0));
        let ball = Ball::holding(centre, Point3::new(at(eps), at(0.0), at(0.0)));
        let floor = |lo: f64, hi: f64| Interval::from_bounds(eps + lo, eps + hi);
        let m = StopError::Certified(eps);
        assert!(
            !stop_clear(
                crate::cell_region::CellRegionRead::VertexGap,
                floor(0.6 * eps, 0.9 * eps),
                ball.reach(),
                m,
                band()
            ),
            "between m/2 and m"
        );
        assert!(
            !stop_clear(
                crate::cell_region::CellRegionRead::VertexGap,
                floor(0.9 * eps, 3.0 * eps),
                ball.reach(),
                m,
                band()
            ),
            "straddling m"
        );
        assert!(
            stop_clear(
                crate::cell_region::CellRegionRead::VertexGap,
                floor(1.5 * eps, 1.6 * eps),
                ball.reach(),
                m,
                band()
            ),
            "past m"
        );
        let k = band().escalate();
        assert!(
            !stop_clear(
                crate::cell_region::CellRegionRead::VertexGap,
                floor(1.5 * eps, 1.6 * eps),
                ball.reach(),
                StopError::Band,
                band()
            ),
            "the band"
        );
        assert!(
            stop_clear(
                crate::cell_region::CellRegionRead::VertexGap,
                floor(2.0 * k, 2.1 * k),
                ball.reach(),
                StopError::Band,
                band()
            ),
            "past the band"
        );
    }

    /// The described cube with its top front edge restated, its carrier's
    /// two ends moved by `off`.
    fn restated(off: [Vec3<f64>; 2]) -> (Body<f64>, FaceKey) {
        let mut body = cube(true);
        let face = top(&body);
        let edge = top_front_edge(&body);
        let curve = body.edge(edge).and_then(|e| e.certified()).unwrap().clone();
        let carrier = match curve.carrier() {
            geom::Curve3::Line(l) => geom::Curve3::line(
                l.origin + off[0],
                geom_core::UnitVec3::along(l.dir.get() + (off[1] - off[0])),
            ),
            other => panic!("a line: {other:?}"),
        };
        let description = curve.restated_description();
        let (t0, t1) = curve.params();
        let spec = geom_brep::EdgeCurveSpec {
            description,
            carrier: geom_brep::StatedCurve::new(carrier),
            param_start: t0,
            param_end: t1,
        };
        body.set_edge_curve(edge, spec, tol())
            .expect("the restated edge certifies");
        (body, face)
    }

    /// **A trim off its locus by 0.4ε is read at its error with its end
    /// residuals, and the corner's vertices with it.** The top front edge
    /// moved `0.4ε` outward, in the face's plane: still its faces'
    /// intersection, which limb 2 passes within `ε`; its ends are now
    /// `0.4ε` off its vertices. The line's error is the locus zero plus
    /// those end residuals, `1.4ε`, for the point door reads its chord;
    /// both its vertices' are too. A cell `1.2ε` past the stored line is
    /// not decided, one `3ε` past it is. Red where the line's end residuals
    /// are dropped (the `max_residual` term): the cell at `1.2ε` is decided.
    #[test]
    fn a_line_trim_off_its_locus_is_read_with_its_end_residuals() {
        let eps = band().zero();
        let (body, face) = restated([Vec3::new(0.0, -0.4 * eps, 0.0); 2]);
        let (arcs, vertices) = errors(&body, face);
        assert!(
            arcs.iter()
                .filter(|e| certified_in(**e, (1.39 * eps, 1.41 * eps)))
                .count()
                == 1,
            "the moved line carries 1.4ε: {arcs:?}"
        );
        assert!(
            vertices
                .iter()
                .filter(|e| certified_in(**e, (1.39 * eps, 1.41 * eps)))
                .count()
                == 2,
            "both its vertices carry 1.4ε: {vertices:?}"
        );
        assert_eq!(
            region_at(&body, face, (0.5, -1.6 * eps)),
            CellRegion::Undecided,
            "1.2ε past the line"
        );
        assert_eq!(
            region_at(&body, face, (0.5, -3.4 * eps)),
            CellRegion::Outside,
            "3ε past the line"
        );
    }

    /// **A cell across the trim the point door reads is never decided, even
    /// where its ball clears the edge's carrier.** The top front edge lifted
    /// `0.9ε` out of the top face's plane (within `ε` of both its planes,
    /// so it certifies): the point door reads its chord, between its
    /// unmoved vertices in the plane, while its carrier stands `0.9ε` above
    /// it. A thin cell across the chord, its centre `2ε` outside it and its
    /// patch reaching `0.05ε` past it, has a ball that clears the carrier
    /// (`√(4 + 0.81)·ε` away, the ball's reach about `2.05ε`) and a centre
    /// the door would place outside. The line's error, the locus zero plus
    /// its `0.9ε` end residuals, keeps the cell undecided. Red where the
    /// ball's step clears at `0`.
    #[test]
    fn a_cell_across_the_doors_trim_is_never_decided() {
        let eps = band().zero();
        let (body, face) = restated([Vec3::new(0.0, 0.0, 0.9 * eps); 2]);
        let geom::Surface::Plane { frame } = *body.face(face).unwrap().surface().unwrap() else {
            unreachable!()
        };
        let uv = |y: f64| {
            let p = Point3::new(0.5, y, 1.0) - frame.origin();
            (p.dot(frame.u_ref()), p.dot(frame.v_ref()))
        };
        let (a, b) = (uv(-2.0 * eps - 2.05 * eps), uv(-2.0 * eps + 2.05 * eps));
        let pad = 1e-14;
        let u = (a.0.min(b.0) - pad, a.0.max(b.0) + pad);
        let v = (a.1.min(b.1) - pad, a.1.max(b.1) + pad);
        assert!(
            (u.1 - u.0).min(v.1 - v.0) < 1e-12,
            "the chart runs along the cube's axes, so the cell is thin: {u:?} {v:?}"
        );
        assert_eq!(
            cell_region(&body, face, u, v, band()),
            CellRegion::Undecided,
            "a cell across the chord, its ball clear of the lifted carrier"
        );
    }

    /// **An edge whose locus pair does not hold the face's carrier is read
    /// against that carrier itself.** The described cube with its top face
    /// re-charted, after its edges were certified, on a copy of its plane
    /// lifted by `h` (the unvouched swap, which strands nothing), so its
    /// edges' loci are facts about the old plane.
    /// - `h = 0.3ε`: `Outside`. Each point `(x, 0, 1)` of the front edge
    ///   stands `0.3ε` from the plane `z = 1 + 0.3ε`, square to it, and so
    ///   do the other three edges' points: each edge is within ε of the
    ///   face's carrier, which is all its stops' ε says. The front edge's
    ///   foot on that plane is the line `y = 0`, so the plane's points at
    ///   `y = −3ε` lie `3ε` off the trim, three times that error, on the
    ///   side away from the face;
    /// - `h = 1.5ε`: they stand in the band's gap. The stops read the
    ///   band, and the cell is not decided;
    /// - `h = 30ε`: past the band. The stops read the band, and the cell,
    ///   `30ε` from the edge itself, is past that too: `Outside`.
    ///
    /// Red where the certificate's number is taken for a face it is no
    /// fact about (the pair gate passing every pair), at `1.5ε` and `30ε`,
    /// and where the reading in the gap passes.
    #[test]
    fn a_locus_whose_pair_lacks_the_faces_carrier_is_read_against_it() {
        let eps = band().zero();
        for (h, read, want) in [
            (0.3, true, CellRegion::Outside),
            (1.5, false, CellRegion::Undecided),
            (30.0, false, CellRegion::Outside),
        ] {
            let (body, face) = lifted_top(cube(true), h * eps);
            let (arcs, vertices) = errors(&body, face);
            assert!(
                arcs.iter().chain(&vertices).all(|e| if read {
                    certified_in(*e, (eps, eps * (1.0 + 1e-6)))
                } else {
                    *e == StopError::Band
                }),
                "lifted {h}ε: {arcs:?} {vertices:?}"
            );
            assert_eq!(
                region_at(&body, face, (0.5, -3.0 * eps)),
                want,
                "lifted {h}ε, 3ε out"
            );
        }
    }

    /// **A moved body's trim is read at its error, where it stands.** The
    /// described cube turned `0.9` about `(2, 3, 6)` and moved nothing,
    /// `1e11 ε` and `1e13 ε` out (at ε 1e-9 a hundred and ten thousand
    /// units): its certificates keep the supports they had before the
    /// move. Its top face's stops carry ε and their end residuals, which
    /// the move's rounding is in (under `ε/10`), and the cells `3ε` off its
    /// front edge, at the chart points they had, are decided as they are on
    /// the cube at rest; at `ε/2` neither is. With the front edge moved
    /// `0.4ε` off either vertex first, it and both its vertices carry
    /// `1.4ε`.
    ///
    /// At `1e17 ε` out the coordinates stand further apart than ε, and the
    /// move leaves each edge at a height of its own over the plane: some
    /// within ε, most not. So a vertex reads the band where either of its
    /// edges does, and certified where neither does; some vertex reads the
    /// band. An edge that reads certified is within ε as it is stored, and
    /// carries beside that its vertices' true distances from the line's
    /// ends. That part holds only where an edge reads certified there: one
    /// does at ε 1e-9, two at the least, and none at 1e-6.
    ///
    /// Red where a moved edge's stops read the band, where either vertex's
    /// distance from its end is dropped, and, farthest out, where the
    /// bound is carried through the move as a number.
    #[test]
    fn a_moved_bodys_trim_is_read_at_its_error_where_it_stands() {
        let eps = band().zero();
        let still = cube(true);
        let face = top(&still);
        let geom::Surface::Plane { frame } = *still.face(face).unwrap().surface().unwrap() else {
            unreachable!()
        };
        for steps in [0.0, 1e11, 1e13] {
            let out = steps * eps;
            let moved = turned(&still, out);
            let (arcs, vertices) = errors(&moved, face);
            assert!(
                arcs.iter()
                    .chain(&vertices)
                    .all(|e| certified_in(*e, (eps, 1.1 * eps))),
                "{out} out: {arcs:?} {vertices:?}"
            );
            // The front edge off one vertex by 0.4ε, moved: its error and
            // its vertices' hold that beside the bound.
            let (off, on) = (Vec3::new(0.0, -0.4 * eps, 0.0), Vec3::new(0.0, 0.0, 0.0));
            for ends in [[off, on], [on, off]] {
                let (loose, front) = restated(ends);
                let (arcs, vertices) = errors(&turned(&loose, out), front);
                let loosely = |stops: &[StopError]| {
                    stops
                        .iter()
                        .filter(|e| certified_in(**e, (1.39 * eps, 1.45 * eps)))
                        .count()
                };
                assert_eq!(
                    (loosely(&arcs), loosely(&vertices)),
                    (1, 2),
                    "{out} out, the front edge's ends moved by {ends:?}: {arcs:?} {vertices:?}"
                );
            }
            for (y, want) in [
                (-3.0, CellRegion::Outside),
                (3.0, CellRegion::Inside),
                (-0.5, CellRegion::Undecided),
                (0.5, CellRegion::Undecided),
            ] {
                let p = Point3::new(0.5, y * eps, 1.0) - frame.origin();
                let (u, v) = (p.dot(frame.u_ref()), p.dot(frame.v_ref()));
                let h = 5e-14;
                assert_eq!(
                    cell_region(&moved, face, (u - h, u + h), (v - h, v + h), band()),
                    want,
                    "{out} out, {y}ε off the edge"
                );
            }
        }
        let far = lift_boundary(&turned(&still, 1e17 * eps), face, band());
        // The walk holds each vertex before the edge that starts there.
        let (mut points, mut at, mut along) = (Vec::new(), Vec::new(), Vec::new());
        for stop in &far {
            match stop {
                BoundaryStop::Vertex(p, error) => {
                    points.push(*p);
                    at.push(*error);
                }
                BoundaryStop::Arc(_, error) => along.push(*error),
                BoundaryStop::Unreadable => panic!("the face resolves: {far:?}"),
            }
        }
        let band_at = |errors: &[StopError], i: usize| errors[i] == StopError::Band;
        assert_eq!((at.len(), along.len()), (4, 4), "a square: {far:?}");
        for i in 0..4 {
            assert_eq!(
                band_at(&at, i),
                band_at(&along, i) || band_at(&along, (i + 3) % 4),
                "vertex {i} far out: {far:?}"
            );
        }
        assert!(at.contains(&StopError::Band), "an edge is off: {far:?}");
        for stop in &far {
            let BoundaryStop::Arc(arc, StopError::Certified(error)) = stop else {
                continue;
            };
            let geom::Curve3::Line(line) = arc.carrier() else {
                unreachable!("the cube's edges are lines")
            };
            // The near points are subtracted first: a point of the line
            // rounds, this far out, by more than the distance asked.
            let off = |t: Interval| {
                let gaps = points.iter().map(|p| {
                    let gap = (line.origin - *p) + line.dir.get() * t;
                    gap.norm().ends().unwrap().lo()
                });
                gaps.fold(f64::INFINITY, f64::min)
            };
            let (t0, t1) = arc.span();
            let least = eps + off(t0).max(off(t1));
            assert!(
                least <= *error,
                "an edge far out carries its vertices' distances, {least:e} at least: {error:e}"
            );
        }
    }

    /// The drum's wall.
    fn wall(body: &Body<f64>) -> FaceKey {
        body.faces()
            .map(|(k, _)| k)
            .find(|&k| {
                matches!(
                    body.face(k).unwrap().surface().unwrap(),
                    geom::Surface::Cylinder { .. }
                )
            })
            .expect("the wall")
    }

    /// Turned `0.9` about `(2, 3, 6)`, and moved `out` along each axis.
    fn turned(body: &Body<f64>, out: f64) -> Body<f64> {
        let motion = geom_core::RigidMotion::rotation_about_normalized_axis(
            Point3::origin(),
            Vec3::new(2.0, 3.0, 6.0).normalize(),
            0.9,
        )
        .and_then(|m| m.translated(Vec3::new(out, -out, out)))
        .unwrap();
        crate::transform_rigid(body, &motion).unwrap()
    }

    /// **A closed circle is read against its plane and its cylinder.** The
    /// seamless drum of radius and height `1`: two circles, each closed at
    /// its one vertex, between a cap and the wall; at rest (its
    /// certificates read) and turned, in place, `1e11 ε` and `1e13 ε` out
    /// (each reading derived). On every face each circle carries its bound
    /// alone, `ε` (on the wall the distance `|F| ≤ ε` bounds at radius
    /// `1`, `ε(1 + ε)`), and each vertex that and its distance from the
    /// circle's ends, under `ε/10` at these moves. Cells of the wall `3ε`
    /// off its bottom rim are decided, and `ε/2` off it are not.
    ///
    /// Red where a circle, or its reading against a cylinder, falls to the
    /// band, and where a circle's error takes in its vertex's distance.
    #[test]
    fn a_closed_circles_trim_is_read_at_its_error_on_each_of_its_faces() {
        let eps = band().zero();
        let drum: Body<f64> = crate::test_support_fixtures::seamless_drum(1.0, 1.0, tol());
        let wall = wall(&drum);
        let bodies = [
            ("at rest", drum.clone()),
            ("turned", turned(&drum, 0.0)),
            ("1e11 ε out", turned(&drum, 1e11 * eps)),
            ("1e13 ε out", turned(&drum, 1e13 * eps)),
        ];
        for (what, body) in &bodies {
            for (face, _) in body.faces() {
                let (arcs, vertices) = errors(body, face);
                let rims = if face == wall { 2 } else { 1 };
                assert_eq!((arcs.len(), vertices.len()), (rims, rims), "{what}: stops");
                assert!(
                    arcs.iter()
                        .all(|e| certified_in(*e, (eps, eps * (1.0 + 2.0 * eps) * (1.0 + 1e-12)))),
                    "{what}, {face:?}: a circle carries its bound alone: {arcs:?}"
                );
                assert!(
                    vertices.iter().all(|e| certified_in(*e, (eps, 1.1 * eps))),
                    "{what}, {face:?}: its vertex: {vertices:?}"
                );
            }
            for (v, want) in [
                (-3.0, CellRegion::Outside),
                (3.0, CellRegion::Inside),
                (-0.5, CellRegion::Undecided),
                (0.5, CellRegion::Undecided),
            ] {
                let (v, h) = (v * eps, 1e-4 * eps);
                assert_eq!(
                    cell_region(body, wall, (2.0 - h, 2.0 + h), (v - h, v + h), band()),
                    want,
                    "{what}: a cell {v} up the wall"
                );
            }
        }
    }

    /// **A trim's error is at least its distance from the face's
    /// carrier.** A drum of radius `r = 12ε`, two above the least the band
    /// mints, its bottom rim restated through its vertex on a circle
    /// `0.52ε` smaller, so the rim's far point stands `1.04ε` inside the
    /// wall. The residual there, `(ρ² − r²)/2r`, is `0.995ε`, so the edge
    /// certifies and the reading holds it within `ε`; the error the wall's
    /// stop carries is the distance that allows, `12ε/11`. At rest the
    /// certificate is read, turned the bound is derived. Red where either
    /// takes the band's zero for the distance.
    #[test]
    fn a_trims_error_is_at_least_its_distance_from_the_faces_carrier() {
        let eps = band().zero();
        let r = 12.0 * eps;
        let mut drum: Body<f64> = crate::test_support_fixtures::seamless_drum(r, 1.0, tol());
        let off = 1.04 * eps;
        let (rim, curve) = drum
            .edges()
            .find_map(|(k, _)| {
                let c = drum.edge(k)?.certified()?;
                (c.carrier().eval(0.0).z == 0.0).then(|| (k, c.clone()))
            })
            .expect("the bottom rim");
        let geom::Curve3::Circle(circle) = *curve.carrier() else {
            unreachable!()
        };
        let (t0, t1) = curve.params();
        let geom_brep::EdgeDescriptionSpec::Intersection { pair, .. } =
            curve.restated_description()
        else {
            unreachable!()
        };
        let spec = geom_brep::EdgeCurveSpec {
            description: geom_brep::EdgeDescriptionSpec::Intersection {
                pair,
                selector: geom_brep::CurveSelector::Witness(Point3::new(off - r, 0.0, 0.0)),
            },
            carrier: geom_brep::StatedCurve::new(geom::Curve3::circle(
                Point3::new(off / 2.0, 0.0, 0.0),
                circle.axis(),
                geom_core::Size::fixture(r - off / 2.0),
                circle.frame().u_ref(),
            )),
            param_start: t0,
            param_end: t1,
        };
        drum.set_edge_curve(rim, spec, tol())
            .expect("the smaller rim certifies");
        let wall = wall(&drum);
        for (what, body) in [("at rest", drum.clone()), ("turned", turned(&drum, 0.0))] {
            let (arcs, _) = errors(&body, wall);
            assert!(
                arcs.iter()
                    .all(|e| certified_in(*e, (off, eps * 12.0 / 11.0 * (1.0 + 1e-9)))),
                "{what}: a rim {off} inside the wall: {arcs:?}"
            );
        }
    }

    /// **A periodic spline's certificate is read at rest.** A span of a
    /// periodic cubic through the unit circle where the plane `z = 0` cuts
    /// the unit cylinder, certified as their intersection: against either
    /// face, with no vertex point to measure, its ends carry an error, which
    /// only the certificate's own residual gives (a derived edge's read the
    /// band). Red where the certificate is asked for the span's clamped
    /// view, which is never its support: every such edge is then derived
    /// again, a composite each time.
    #[test]
    fn a_periodic_splines_certificate_is_read_at_rest() {
        let eps = band().zero();
        // A cubic loop through `n` points of a circle stands about
        // `(τ/n)⁴/384` off it: `n` holds that under `ε/4`.
        let n = (core::f64::consts::TAU / (384.0 * eps / 4.0).powf(0.25)).ceil();
        let count = (0_u32..).take_while(|&i| f64::from(i) < n);
        let points: Vec<_> = count
            .map(|i| {
                let a = core::f64::consts::TAU * f64::from(i) / n;
                Point3::new(a.cos(), a.sin(), 0.0)
            })
            .collect();
        let net = geom::PeriodicNurbs3::interpolate(&points).unwrap();
        let carrier = geom::Curve3::Periodic(std::sync::Arc::new(net));
        let frame = geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x());
        let mut keys = Body::<f64>::new();
        let faces = [
            geom::Surface::Plane { frame },
            geom::Surface::Cylinder {
                frame,
                radius: geom::Radius::fixture(1.0, tol()),
            },
        ];
        let [plane, cylinder] = faces.clone().map(|s| keys.add_surface(s));
        let (t0, t1) = (0.1, 0.1 + 3.0 / n);
        let curve = geom_brep::EdgeCurve::certify(
            geom_brep::EdgeCurveSpec {
                description: geom_brep::EdgeDescriptionSpec::Intersection {
                    pair: geom_brep::SurfacePair::new(plane, cylinder),
                    selector: geom_brep::CurveSelector::Witness(carrier.eval(0.5 * (t0 + t1))),
                },
                carrier: geom_brep::StatedCurve::new(carrier.clone()),
                param_start: t0,
                param_end: t1,
            },
            carrier.eval(t0),
            carrier.eval(t1),
            |k| keys.get_surface(k).cloned(),
            geom_brep::ReachBounds::exact(geom_core::test_support::fixture_lever(1.0)),
            band(),
            geom_brep::NurbsLane::certified(),
        )
        .expect("the span certifies");
        assert!(
            !matches!(curve.carrier(), geom::Curve3::Periodic(_)),
            "the edge is read on its clamped view"
        );
        let arc = super::lift_arc(&curve);
        for face in &faces {
            let got = super::EdgeErrors::of(&curve, &arc, face, [None, None], band());
            assert!(
                certified_in(got.along, (eps, eps * (1.0 + 3.0 * eps)))
                    && certified_in(got.at_ends, (eps, 1.3 * eps)),
                "{:?}: {got:?}",
                face.kind()
            );
        }
    }

    /// **A certificate's error is the greater of its two numbers**, the
    /// limbs' bound where that is it, and none where the bound is not
    /// finite. Red where either number is dropped.
    #[test]
    fn a_certificates_error_reads_its_limbs_bound_beside_its_residual() {
        let body = cube(true);
        let curve = body
            .edge(top_front_edge(&body))
            .and_then(|e| e.certified())
            .unwrap();
        let read = |max_residual: f64, limb_sup: f64| {
            let mut certificate = curve.certificate().clone();
            (certificate.max_residual, certificate.limb_sup) = (max_residual, limb_sup);
            super::certified_error(&certificate)
        };
        assert_eq!(read(1e-12, 3e-10), Some(3e-10), "the limbs' bound");
        assert_eq!(read(3e-10, 1e-12), Some(3e-10), "the residual");
        assert_eq!(read(-3e-10, 0.0), Some(3e-10), "its magnitude");
        for limb in [f64::NAN, f64::INFINITY] {
            assert_eq!(read(1e-12, limb), None, "a limb bound of {limb}");
        }
    }

    /// **A vertex with no point has no error**: its edge's ends read the
    /// band, and so does a line, whose trim is the chord between them; a
    /// circle, whose trim is its carrier, keeps its bound. On a turned
    /// cube's and a turned drum's edges, whose ends are measured. Red where
    /// a missing distance is passed over.
    #[test]
    fn a_vertex_with_no_point_gives_the_band_to_what_rests_on_it() {
        let still = cube(true);
        let (front, top) = (top_front_edge(&still), top(&still));
        let cube = turned(&still, 0.0);
        let drum = turned(
            &crate::test_support_fixtures::seamless_drum(1.0, 1.0, tol()),
            0.0,
        );
        for (what, body, edge, face, along) in [
            ("line", &cube, front, top, false),
            (
                "circle",
                &drum,
                drum.edges().next().unwrap().0,
                wall(&drum),
                true,
            ),
        ] {
            let curve = body.edge(edge).and_then(|e| e.certified()).unwrap();
            let surface = body.face(face).unwrap().surface().unwrap();
            let arc = super::lift_arc(curve);
            let (t0, t1) = arc.span();
            let ends = [t0, t1].map(|t| Some(arc.carrier().eval(t)));
            for (ends, held) in [
                (ends, true),
                ([None, ends[1]], false),
                ([ends[0], None], false),
            ] {
                let read = super::EdgeErrors::of(curve, &arc, surface, ends, band());
                assert_eq!(
                    (
                        read.along != StopError::Band,
                        read.at_ends != StopError::Band
                    ),
                    (held || along, held),
                    "{what}, both points {held}: {read:?}"
                );
            }
        }
    }

    /// **A cone cap holding its apex and a sphere cap over its pole are
    /// placed at their trim's certified error**, as a plane face is; the
    /// same trim on a spindle sheet at the band. Red where a chart's
    /// singular point alone puts a face at the band, or a sheet is not put
    /// there.
    #[test]
    fn a_face_is_placed_at_its_trims_error_whatever_its_charts_singular_points() {
        let caps = [
            (
                "cone cap",
                crate::test_support_fixtures::cone_cap(0.5, 1.0, tol()),
            ),
            (
                "sphere cap",
                crate::test_support_fixtures::sphere_cap_framed(
                    -0.5,
                    geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
                    tol(),
                ),
            ),
        ];
        for (what, (body, face)) in caps {
            let surface = body.face(face).unwrap().surface().unwrap().clone();
            let stops = lift_boundary(&body, face, band());
            let placed = placement_band(&surface, &stops, band());
            assert!(
                (band().zero()..1.01 * band().zero()).contains(&placed.escalate()),
                "{what}: placed at the trim's error: {placed:?}"
            );
            let sheet = geom::Surface::Spindle {
                frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
                sheet: geom::SpindleSheet::fixture(0.4, 1.0, tol()),
            };
            assert_eq!(
                placement_band(&sheet, &stops, band()),
                band(),
                "a sheet on the {what}'s trim"
            );
        }
    }
}
