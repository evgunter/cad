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
//!    (`containment::arc_distance_floor`: a line or a
//!    circle by its cover's nearest distance, any other carrier by that
//!    and then piece by piece), past the trim's certified error there
//!    ([`StopError`]): how far the trim, as the point door reads it, may
//!    lie from the face's carrier, which its edge certifies, or the band
//!    where it certifies none. An edge's 3-D box is never read: a
//!    long diagonal edge's box covers every cell beside it. So is every
//!    singular point of the carrier, at the band, which a patch can be
//!    connected through without being connected in the face: a cone's
//!    apex, and on a torus the axis, where a spindle or horn torus meets
//!    itself.
//! 2. **Witness.** A connected patch that meets no point of the face's
//!    trim on its carrier and no singular point of it lies wholly in one
//!    component of the carrier minus the trim, so wholly in the face
//!    or wholly out of it. A seam is no boundary: the face lies on both
//!    sides of it. The centre station, placed by the face's
//!    point-in-face door ([`crate::contfp`] on a plane,
//!    [`crate::contain::station_placement`] on a curved carrier, whose
//!    sphere and torus regions read a boundary arc on a spline, and
//!    whose ring torus region reads the station at its own coordinates,
//!    off the axis by the ring's decision), says which, at the band its
//!    trim's certified error sets ([`placement_band`]); a
//!    station the curved door reads off its own carrier is the kernel's
//!    defect, and panics.
//!
//! Anything else is [`CellRegion::Undecided`]: an edge not decided
//! clear (in the band, poisoned, or genuinely crossing), a station the
//! door places on the boundary or does not read, a refusal of either
//! door. Every one of those keeps the cell, which is the direction a
//! subdivision consumer's looseness has to run.
//!
//! Both doors read a body at any certifying scalar `T`. The station is
//! evaluated at `T`, its chart point a place handed over as an `f64`, and
//! the point-in-face doors place it at `T`: the place is stepped to `T`
//! once, and the station's point is evaluated at those coordinates
//! ([`crate::contain::Station`]). The ball is interval
//! arithmetic: the carrier, the station and every boundary feature are
//! lifted through [`Interval::from_certified`], which keeps every bound
//! at `T = Interval`.

use geom::Surface;
use geom_core::interval::Interval;
use geom_core::{Band, CertifiedBounds, Decide, Margin, Point3, Sign};

use crate::Body;
use crate::contain::{CurvedPlacement, FaceContainment, Station, contfp, station_placement};
use crate::containment::arc_distance_floor;
use crate::entity::FaceKey;
use crate::live::BoundaryMember;
use crate::validate::decide;

/// The rows a feature is decided clear of a patch's ball on: metres
/// from the ball's centre to the feature, less the ball's radius, one
/// row per reading so their populations stay apart. Only a definite
/// `Positive` clears. A stop whose edge certifies its error
/// ([`StopError::Certified`]) is decided on no row: its distance's
/// certified low end is compared with that error ([`stop_clear`]).
///
/// A vertex's point.
const CELL_REGION_VERTEX: &str = "cell_region_vertex_gap";
/// The edge rows, by the carrier the floor was read on: a line edge's
/// segment; a circular or elliptic edge's cover, and an elliptic one's
/// pieces past it; a spiric or spline edge's cover, and its pieces past
/// it. A walk's piece decisions count on its carrier's row.
const ARC_ROWS: FloorRows = FloorRows {
    segment: "cell_region_segment_gap",
    conic: "cell_region_conic_gap",
    ball: "cell_region_ball_gap",
};

/// **The rows an arc's distance floor is decided on**, one per carrier
/// it reads ([`crate::containment::ArcFloor::clears_as`]).
#[derive(Clone, Copy, Debug)]
pub(crate) struct FloorRows {
    /// A line edge's.
    pub(crate) segment: &'static str,
    /// A circular or elliptic edge's.
    pub(crate) conic: &'static str,
    /// A spiric or spline edge's.
    pub(crate) ball: &'static str,
}
/// A carrier's singular set: a cone's apex, a torus's axis.
const CELL_REGION_SINGULAR: &str = "cell_region_singular_gap";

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

/// **The verdict on the cell `u × v` of `face`'s stored chart.**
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
        body,
        face,
        (
            stored,
            &geom_core::scalar_map::Reads::read_brackets(stored),
            &lift_boundary(body, face),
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
    body: &Body<T>,
    face: FaceKey,
    (stored, surface, boundary): (&Surface<T>, &Surface<Interval>, &[BoundaryStop]),
    u: (f64, f64),
    v: (f64, f64),
    band: Band,
) -> CellRegion {
    let (mu, mv) = centre(u, v);
    let station = surface.eval_at(mu, mv);
    let ball = Ball::holding(station, surface.rect_enclosure(u, v));
    let clear_as = |row: &'static str, distance: Interval| ball.clear_as(row, distance, band);
    if !(clear_of_singular(surface, station, &clear_as) && clear_of_boundary(boundary, ball, band))
    {
        return CellRegion::Undecided;
    }
    let station = Station::of(body, face, (mu, mv));
    match station.and_then(|station| {
        place(
            body,
            stored,
            station,
            (band, placement_band(stored, boundary, band)),
        )
    }) {
        Some(FaceContainment::In) => CellRegion::Inside,
        Some(FaceContainment::Out) => CellRegion::Outside,
        Some(FaceContainment::OnEdge(_) | FaceContainment::OnVertex(_)) | None => {
            CellRegion::Undecided
        }
    }
}

/// **Where the face's point door places the point `(u, v)` of `face`'s
/// stored chart**: [`crate::contfp`] on a plane,
/// [`crate::contain::station_placement`] on a curved carrier, which a
/// ring torus reads at the station's own coordinates
/// ([`crate::contain::Station`]). `None`
/// for a face that does not resolve, a door that refuses, and a curved
/// door's unread remainder.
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
    (u, v): (f64, f64),
    band: Band,
) -> Option<FaceContainment> {
    let surface = body.face(face)?.surface().ok()?;
    place(
        body,
        surface,
        Station::of(body, face, (u, v))?,
        (band, band),
    )
}

/// `held` is the band the station's premise (it lies on the face's own
/// carrier) is checked at, the verdict's; `band` the one the door places
/// it at ([`placement_band`]).
fn place<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    surface: &Surface<T>,
    station: Station<T>,
    (held, band): (Band, Band),
) -> Option<FaceContainment> {
    let face = station.face();
    crate::held::Held::constructed(station.point(), "a station of the face's own stored chart")
        .check(surface, held);
    match *surface {
        Surface::Plane { frame, .. } => {
            let normal = frame.axis();
            contfp(body, face, normal, station.point(), band).ok()
        }
        _ => {
            match station_placement(body, station, band).ok()? {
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
            }
        }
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
/// centre so placed reads. A face whose carrier's chart has a singular
/// point (a cone's apex, a sphere's poles, a torus's or spindle's axis,
/// a spline's collapsed side) is placed at `band`: the curved door reads
/// its singular point through its own margins, which this argument does
/// not cover.
fn placement_band<T: geom_core::Real>(
    surface: &Surface<T>,
    boundary: &[BoundaryStop],
    band: Band,
) -> Band {
    let singular = matches!(
        surface,
        Surface::Sphere { .. } | Surface::Torus { .. } | Surface::Spindle { .. }
    ) || !geom_brep::chart_singularity::singular_points(surface).is_empty();
    if singular {
        return band;
    }
    let mut worst = 0.0_f64;
    for stop in boundary {
        match stop {
            BoundaryStop::Vertex(_, StopError::Certified(m))
            | BoundaryStop::Arc(_, StopError::Certified(m)) => {
                worst = worst.max(*m);
            }
            _ => return band,
        }
    }
    if worst > 0.0 && worst < band.escalate() {
        Band::new(worst / 2.0, worst).unwrap_or(band)
    } else {
        band
    }
}

/// **A cell's ball**: a station of the cell's patch, and a radius about
/// it that holds the patch's enclosure. Both are interval arithmetic, so
/// a feature this decides clear of the ball meets no point of the patch.
///
/// It reads features already lifted to [`Interval`], on the same rows
/// [`cell_region`] clears them on at the band. The readings differ where
/// an edge certifies its error: [`cell_region`] clears its stops past
/// that error ([`stop_clear`]), while a reader of the ball alone
/// (`injective::Local::of`, which keeps a cell's local boundary) still
/// clears at the band, so it keeps more features than placement drops;
/// keeping a feature only widens what that reader asks.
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

    /// **The ball about the same centre, `k` reaches and `by` metres
    /// wide**: a feature decided clear of it is decided clear of a ball
    /// that lies inside it with room for a rounding to spare.
    pub(crate) fn widened(self, k: f64, by: f64) -> Self {
        Self {
            centre: self.centre,
            reach: self.reach * Interval::from_bounds(k, k) + Interval::from_bounds(by, by),
        }
    }

    fn clear_as(self, row: &'static str, distance: Interval, band: Band) -> bool {
        matches!(
            decide(row, Margin::of(distance - self.reach), band),
            Ok(Sign::Positive)
        )
    }

    /// Is the point decided clear of the ball?
    pub(crate) fn clear_of_point(self, p: Point3<Interval>, band: Band) -> bool {
        self.clear_as(CELL_REGION_VERTEX, (p - self.centre).norm(), band)
    }

    /// Is the arc of `carrier` over `params` decided clear of the ball?
    pub(crate) fn clear_of_arc_as(
        self,
        carrier: &geom::Curve3<Interval>,
        params: (Interval, Interval),
        band: Band,
    ) -> bool {
        arc_distance_floor(carrier, params, self.centre)
            .is_some_and(|floor| floor.clears_as(ARC_ROWS, |row, d| self.clear_as(row, d, band)))
    }
}

/// Is the carrier's singular set decided clear of the ball: the
/// singular points of its one home but a sphere's poles, and a torus's
/// or spindle sheet's axis.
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
    clear_as: &dyn Fn(&'static str, Interval) -> bool,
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
        .all(|(_, x)| clear_as(CELL_REGION_SINGULAR, (station - x).norm()));
    // A torus's or spindle sheet's axis, where its azimuth's lever
    // collapses: no singular point of a ring torus, which never comes
    // near it, and a sheet's apexes lie on it.
    let axis_clear = match *surface {
        Surface::Torus { frame, .. } | Surface::Spindle { frame, .. } => {
            let axis_line = geom::Line {
                origin: frame.origin(),
                dir: frame.axis_unit(),
            };
            clear_as(CELL_REGION_SINGULAR, axis_line.distance(station))
        }
        _ => true,
    };
    points_clear && axis_clear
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
    Arc(
        Box<(geom::Curve3<Interval>, (Interval, Interval))>,
        StopError,
    ),
    /// A face that does not resolve: never clear.
    Unreadable,
}

/// Every vertex of `face`, and every edge of it that is not a seam, in
/// walk order and lifted, each with the trim's certified error there
/// ([`StopError`]), ending at the first thing the walk could not read. A
/// sweep lifts a face's boundary once and asks it of every cell; the
/// lift decides nothing, and reads no bracket but each edge's certified
/// residual, at its upper end ([`StopError::pinned`]). A face that does
/// not resolve is unreadable; past it every hop is a link
/// ([`crate::live::FaceView::boundary`]).
// bounds: quadrature — M5 PR 11, the certified-quadrature plumbing: the clearance engine's door
// (its own ledger paragraph in real.rs), lifting through Interval::from_certified
pub(crate) fn lift_boundary<T: Decide + CertifiedBounds>(
    body: &Body<T>,
    face: FaceKey,
) -> Vec<BoundaryStop> {
    let mut stops = Vec::new();
    let Some(f) = body.face(face) else {
        stops.push(BoundaryStop::Unreadable);
        return stops;
    };
    let surface = f.surface().ok();
    let on_face = |he| body.face_of_linked(he) == face;
    // The error of each edge of the face, and of each vertex the
    // greatest of its edges' there with their pinned ends (both edges at
    // a corner, not only the one that starts at it).
    let mut at_vertex: std::collections::BTreeMap<crate::VertexKey, StopError> =
        std::collections::BTreeMap::new();
    let mut edges: Vec<Option<StopError>> = Vec::new();
    for member in f.boundary() {
        let BoundaryMember::Edge { edge: e, .. } = member else {
            edges.push(None);
            continue;
        };
        let error = match (e.certified(), surface) {
            (Some(curve), Some(surface)) => StopError::of(curve, surface),
            _ => StopError::Band,
        };
        let (start, end) = crate::query::edge_ends(body, e.key());
        // A vertex lies within the edge's end residual of its carrier's
        // end: a line's error has it already, a curved edge's adds it.
        let pinned = match e.certified() {
            Some(curve) if matches!(curve.carrier(), geom::Curve3::Line(_)) => error,
            Some(curve) => error.pinned(curve),
            None => StopError::Band,
        };
        for v in [start, end] {
            let held = at_vertex.entry(v).or_insert(pinned);
            *held = held.worst(pinned);
        }
        edges.push(Some(error));
    }
    for (member, error) in f.boundary().zip(edges) {
        let point = body.member_point(&member).map(Interval::from_certified);
        let (BoundaryMember::Edge { edge: e, half, .. }, Some(error)) = (member, error) else {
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
        // Null scaffolding has no carrier: its locus is its vertex.
        let Some(curve) = e.certified() else {
            continue;
        };
        if on_face(e.record().he_plus) && on_face(e.record().he_minus) {
            continue;
        }
        let (t0, t1) = curve.params();
        stops.push(BoundaryStop::Arc(
            Box::new((
                geom_core::scalar_map::Reads::read_brackets(curve.carrier()),
                (Interval::from_certified(t0), Interval::from_certified(t1)),
            )),
            error,
        ));
    }
    stops
}

/// **How far a stop of a face's trim, as the face's point door reads it,
/// may lie from the face's carrier**, certified by its edge: the margin
/// placement decides that stop at.
///
/// A cell's ball clear of every stop by more than its error meets no
/// point of the face's trim on the carrier, so the cell lies wholly in
/// one component of the carrier less that trim, which is the module's
/// step 2. What the point door reads as the trim is, per edge kind:
/// - **a conic or any other curved edge**: its carrier over its span
///   ([`crate::containment::arc_distance_floor`] reads the same), so the
///   error is the carrier's distance bound from the face's carrier;
/// - **a line edge**: the chord between its two vertices
///   (`containment::LoopEdge::Chord`, `contain::on_segment`), which lies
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
    /// The stop lies within this many metres of the face's carrier,
    /// certified by its edge.
    Certified(f64),
}

impl StopError {
    /// **An edge's error from the face's carrier.** The only bound an edge
    /// carries is its certificate's locus part, for an `Intersection`
    /// between analytic surfaces: limb 2 passed it against each surface of
    /// its pair only where its distance bound from that surface over the
    /// whole interval was decided coincident with zero, so it lies within
    /// that bound of each ([`geom_brep::LocusCertificate::decided_miss`]).
    /// It is read only where the face's own carrier is one of the pair by
    /// content, the same values: the certificate is a fact about that
    /// support, and the carrier in hand is it. A line edge adds its end
    /// residuals ([`Self::pinned`]): the point door reads its chord. Every
    /// other edge (a scaffold, a chart, a mapped or a tangent edge, a
    /// spline lane's, a moved body's whose support no longer matches by
    /// value, and every edge at a scalar whose values are never the same)
    /// carries none, and is read at the band.
    // bounds: quadrature — M5 PR 11, the certified-quadrature plumbing: reads no bracket but the
    // edge's certified residual, at its upper end, through Interval::from_certified
    fn of<T: Decide + CertifiedBounds>(
        curve: &geom_brep::EdgeCurve<T>,
        surface: &geom::Surface<T>,
    ) -> Self {
        let certificate = T::held(curve.certificate());
        let Some(locus) = certificate.locus() else {
            return Self::Band;
        };
        if !locus
            .pair()
            .iter()
            .any(|s| s.shares_content_by(surface, T::same_value))
        {
            return Self::Band;
        }
        let miss = Self::Certified(locus.decided_miss());
        match curve.carrier() {
            geom::Curve3::Line(_) => miss.pinned(curve),
            _ => miss,
        }
    }

    /// This error plus the edge's own residuals, its pinned ends among
    /// them (`Certificate::max_residual`, which every sample's residual
    /// is folded into), read at the certified scalar's upper end.
    // bounds: quadrature — M5 PR 11, the certified-quadrature plumbing: the edge's certified
    // residual lifted through Interval::from_certified, read at its upper end
    fn pinned<T: Decide + CertifiedBounds>(self, curve: &geom_brep::EdgeCurve<T>) -> Self {
        let Self::Certified(miss) = self else {
            return Self::Band;
        };
        let pin = Interval::from_certified(T::held(curve.certificate()).max_residual);
        match geom_core::CertifiedEnclosure::certified_bracket(pin) {
            Some((_, hi)) if hi.is_finite() => Self::Certified(miss + hi.abs()),
            _ => Self::Band,
        }
    }

    /// The worse of two errors: the band if either is.
    fn worst(self, other: Self) -> Self {
        match (self, other) {
            (Self::Certified(a), Self::Certified(b)) => Self::Certified(a.max(b)),
            _ => Self::Band,
        }
    }
}

/// **Whether a stop at `floor` metres from a ball's centre (from below)
/// is clear of the ball**: past its certified error ([`StopError`]),
/// decided by the certified low end of the floor less the ball's reach,
/// on no row, a certified bound compared with a certified bound; at the
/// band on `row` where none is carried, as every other feature is
/// ([`Ball::clear_as`]).
fn stop_clear(
    row: &'static str,
    floor: Interval,
    ball: Ball,
    error: StopError,
    band: Band,
) -> bool {
    match error {
        StopError::Band => ball.clear_as(row, floor, band),
        StopError::Certified(miss) => {
            geom_core::CertifiedEnclosure::certified_bracket(floor - ball.reach)
                .is_some_and(|(lo, _)| lo > miss)
        }
    }
}

/// Is every stop of a face's lifted boundary decided clear of the
/// ball? The first stop that is not ends the walk.
fn clear_of_boundary(stops: &[BoundaryStop], ball: Ball, band: Band) -> bool {
    let station = ball.centre;
    stops.iter().all(|stop| match stop {
        BoundaryStop::Vertex(p, error) => stop_clear(
            CELL_REGION_VERTEX,
            (*p - station).norm(),
            ball,
            *error,
            band,
        ),
        BoundaryStop::Arc(arc, error) => {
            arc_distance_floor(&arc.0, arc.1, station).is_some_and(|floor| {
                floor.clears_as(ARC_ROWS, |row, d| stop_clear(row, d, ball, *error, band))
            })
        }
        BoundaryStop::Unreadable => false,
    })
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use core::f64::consts::{PI, TAU};

    use geom_core::{Band, Point3, Vec3};

    use crate::contain::FaceContainment;

    /// **A station reaches the door at its own coordinates, in order.**
    /// A torus patch `[0.3, 1.9] × [−0.7, 0.8]` on a frame no axis or seam
    /// of the world's holds, asked at stations whose `u` is a turn past
    /// the chart's principal window: `(1 + 2π, 0.2)` inside, and
    /// `(0.1 + 2π, 1.2)`, whose swapped coordinates are inside, outside,
    /// with the inner equator `(1 + 2π, π)` outside. Each answers as its
    /// point does at the point door ([`crate::contain::curved_face_placement`]).
    /// Red where the coordinates reach the door swapped, wrapped wrong or
    /// apart from the point they evaluate.
    #[test]
    fn a_station_reaches_the_door_at_its_own_coordinates() {
        let band = Band::new(1e-9, 1e-8).unwrap();
        let axis = Vec3::new(0.3, -0.5, 0.81).normalize();
        let w = Vec3::new(1.0, 0.2, -0.1);
        let u_ref = (w - axis * w.dot(axis)).normalize();
        let (body, face) = crate::boxes::tests::torus_wall(
            Point3::new(1.7, -2.3, 0.45),
            axis,
            u_ref,
            2.0,
            0.5,
            (0.3, 1.9),
            (-0.7, 0.8),
        );
        let surface = body.face(face).unwrap().surface().unwrap().clone();
        for ((u, v), want) in [
            ((1.0 + TAU, 0.2), FaceContainment::In),
            ((0.1 + TAU, 1.2), FaceContainment::Out),
            ((1.0 + TAU, PI), FaceContainment::Out),
        ] {
            assert_eq!(
                super::station_region(&body, face, (u, v), band),
                Some(want),
                "the station ({u}, {v})"
            );
            let by_point =
                crate::contain::curved_face_placement(&body, face, surface.eval(u, v), band);
            assert!(
                matches!(by_point, Ok(crate::contain::CurvedPlacement::Trim(Some(at))) if at == want),
                "the station ({u}, {v}) at the point door: {by_point:?}"
            );
        }
    }
}

/// **Placement's margin is the trim's certified error** ([`StopError`]):
/// rows on the unit cube's top face `z = 1`, a cell `1e-13` across
/// centred `δ` off its edge `y = 0` (outside at `y = −δ`, inside at
/// `y = δ`, `x = ½`), at the witness band (`ε`, `K·ε`).
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod margin_rows {
    use geom_core::{Band, Interval, Point3, Tol, Vec3};

    use super::{
        Ball, BoundaryStop, CellRegion, StopError, cell_region, lift_boundary, placement_band,
        stop_clear,
    };
    use crate::{Body, EdgeKey, FaceKey};

    fn tol() -> Tol {
        Tol::witness()
    }

    fn band() -> Band {
        Band::linear(tol()).unwrap()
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

    /// The errors of a face's stops, arcs then vertices.
    fn errors(body: &Body<f64>, face: FaceKey) -> (Vec<StopError>, Vec<StopError>) {
        let stops = lift_boundary(body, face);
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

    /// PROBE: a neighbour's plane moved within the band and its edges
    /// certified again; every pair of faces left alone, asked alone, on
    /// both bodies.
    #[test]
    fn probe_final_verdicts() {
        use crate::clearance::{Embedding, GATE_BUDGETS};
        let eps = band().zero();
        let prism = |corners: &[(f64, f64)], h: f64| {
            let mut b = crate::test_support::prism::<f64>(corners, h, tol()).body;
            crate::test_support_fixtures::describe_as_intersections(&mut b, tol());
            b
        };
        let shapes = [
            ("cube", prism(&[(0., 0.), (1., 0.), (1., 1.), (0., 1.)], 1.0)),
            (
                "ell",
                prism(&[(0., 0.), (2., 0.), (2., 1.), (1., 1.), (1., 2.), (0., 2.)], 1.0),
            ),
            (
                "thin slot",
                prism(
                    &[
                        (0., 0.), (1., 0.), (1., 1.), (0.5 + 60.0 * eps, 1.), (0.5 + 60.0 * eps, 0.5),
                        (0.5, 0.5), (0.5, 1.), (0., 1.),
                    ],
                    1.0,
                ),
            ),
            ("sliver wedge", prism(&[(0., 0.), (1., 0.), (1., 1e-3)], 1.0)),
        ];
        for (name, base) in shapes {
            let kept = crate::finish(crate::Built::of(base.clone()), tol());
            eprintln!("PROBE {name} base {:.200}", format!("{:?}", kept.as_ref().map(|_| ())));
            let Ok(kept) = kept else { continue };
            let faces: Vec<_> = base.faces().map(|(f, _)| f).collect();
            for &moved in &faces {
                for by in [-0.9, -0.45, 0.45, 0.9] {
                    let mut body = base.clone();
                    let geom::Surface::Plane { frame } =
                        *body.face(moved).unwrap().surface().unwrap()
                    else {
                        unreachable!()
                    };
                    let sense = body.face(moved).unwrap().sense();
                    let frame = geom::Frame::new(
                        frame.origin() + frame.axis() * (by * eps),
                        frame.axis(),
                        frame.u_ref(),
                    );
                    if let Err(e) = body.set_face_surface_unvouched_for_tests(
                        moved,
                        crate::construction::FaceSurface::New {
                            surface: geom::Surface::Plane { frame },
                            sense,
                        },
                    ) {
                        eprintln!("PROBE {name} {moved:?} {by}: rechart {e:?}");
                        continue;
                    }
                    let mut restated = Ok(());
                    for e in body.proven_face(moved).edge_set() {
                        let (s1, s2) = crate::readback::edge_sides(&body, e).unwrap().surfaces();
                        let curve = body.edge(e).unwrap().certified().unwrap().clone();
                        let mut description = curve.restated_description();
                        if let geom_brep::EdgeDescriptionSpec::Intersection { pair, .. } =
                            &mut description
                        {
                            *pair = geom_brep::SurfacePair::new(s1, s2);
                        }
                        let (t0, t1) = curve.params();
                        if let Err(x) = body.set_edge_curve(
                            e,
                            geom_brep::EdgeCurveSpec {
                                description,
                                carrier: curve.carrier().clone(),
                                param_start: t0,
                                param_end: t1,
                            },
                            tol(),
                        ) {
                            restated = Err(format!("{x:?}"));
                        }
                    }
                    if let Err(x) = restated {
                        eprintln!("PROBE {name} {moved:?} {by}: restate {x:.150}");
                        continue;
                    }
                    let now = match crate::geometric(&body, tol()) {
                        Ok(g) => g,
                        Err(e) => {
                            eprintln!("PROBE {name} {moved:?} {by}: tier3 {:.150}", format!("{e:?}"));
                            continue;
                        }
                    };
                    let was = crate::geometric(&base, tol()).unwrap();
                    let kind = |e: Embedding| match e {
                        Embedding::Embedded => "embedded".to_owned(),
                        Embedding::Crosses(_) => "crosses".to_owned(),
                        Embedding::Refused(r) => format!("{r:?}").chars().take(60).collect(),
                    };
                    let (mut same, mut stops) = (0, 0);
                    for (i, &a) in faces.iter().enumerate() {
                        for &b in &faces[i..] {
                            if a == moved || b == moved {
                                continue;
                            }
                            stops += usize::from(errors(&base, a) != errors(&body, a));
                            let pair = || {
                                crate::clearance::Asked::These([(a.min(b), a.max(b))].into())
                            };
                            let ask = |g: &crate::Geometric<'_, f64>| {
                                crate::clearance::embedded_at_rest(
                                    g, faces.clone(), pair(), band(), GATE_BUDGETS,
                                )
                            };
                            let (x, y) = (ask(&was), ask(&now));
                            let cells = (x.receipt, y.receipt);
                            let (x, y) = (kind(x.verdict), kind(y.verdict));
                            if x == y {
                                same += 1;
                            } else {
                                eprintln!("PROBE DIFFER {name} {moved:?} {by} ({a:?},{b:?}) {x} / {y} {cells:?}");
                            }
                        }
                    }
                    let alone = crate::finish(crate::Built::of(body.clone()), tol()).is_ok();
                    let beside = crate::finish(
                        crate::Built::of(body.clone()).built_from([&kept]),
                        tol(),
                    )
                    .is_ok();
                    eprintln!("PROBE {name} {moved:?} {by}: {same} pairs same, {stops} with other stops, finish alone {alone} beside {beside}");
                }
            }
        }
    }

    /// Whether `e` is certified within `[lo, hi]`.
    fn certified_in(e: StopError, (lo, hi): (f64, f64)) -> bool {
        matches!(e, StopError::Certified(m) if lo <= m && m <= hi)
    }

    /// **A described cube's trim is decided at its certified error, a
    /// scaffolded one's at the band.** A described cube's chords carry the
    /// locus band's zero, `ε`, and their end residuals, rounding, so every
    /// stop's error is `ε` to rounding, and the point door places at
    /// `(ε/2, ε)`. With `δ = 3ε`, past it and inside the band, the
    /// described cube decides the cell outside and its mirror inside; a
    /// scaffolded one, whose chords carry no locus part, decides neither
    /// and places at the band. With `δ = ε/2`, within the error, neither
    /// cube decides either cell. Red if the margin is read where no
    /// certificate carries it, if a cell within the error is decided, or if
    /// the mend is not in.
    #[test]
    fn placement_decides_at_the_trims_certified_error_and_only_there() {
        let eps = band().zero();
        let described = cube(true);
        let face = top(&described);
        let (arcs, vertices) = errors(&described, face);
        assert!(
            arcs.iter()
                .chain(&vertices)
                .all(|e| certified_in(*e, (eps, eps * (1.0 + 1e-6)))),
            "every described stop's error is ε to rounding: {arcs:?} {vertices:?}"
        );
        let surface = described.face(face).unwrap().surface().unwrap().clone();
        let placed = placement_band(&surface, &lift_boundary(&described, face), band());
        assert!(
            (placed.escalate() - eps).abs() < 1e-6 * eps
                && (placed.zero() - eps / 2.0).abs() < 1e-6 * eps,
            "the point door places at the trim's error: {placed:?}"
        );
        for (y, want, what) in [
            (-3.0 * eps, CellRegion::Outside, "3ε out"),
            (3.0 * eps, CellRegion::Inside, "3ε in"),
            (-0.5 * eps, CellRegion::Undecided, "ε/2 out"),
            (0.5 * eps, CellRegion::Undecided, "ε/2 in"),
        ] {
            assert_eq!(
                region_at(&described, face, (0.5, y)),
                want,
                "described, {what}"
            );
        }
        let scaffold = cube(false);
        let face = top(&scaffold);
        assert!(
            errors(&scaffold, face)
                .0
                .iter()
                .all(|e| *e == StopError::Band),
            "scaffold: the band"
        );
        for (y, want, what) in [
            (-3.0 * eps, CellRegion::Undecided, "3ε out"),
            (3.0 * eps, CellRegion::Undecided, "3ε in"),
            (-30.0 * eps, CellRegion::Outside, "past the band"),
        ] {
            assert_eq!(
                region_at(&scaffold, face, (0.5, y)),
                want,
                "scaffold, {what}"
            );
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
                super::CELL_REGION_VERTEX,
                floor(0.6 * eps, 0.9 * eps),
                ball,
                m,
                band()
            ),
            "between m/2 and m"
        );
        assert!(
            !stop_clear(
                super::CELL_REGION_VERTEX,
                floor(0.9 * eps, 3.0 * eps),
                ball,
                m,
                band()
            ),
            "straddling m"
        );
        assert!(
            stop_clear(
                super::CELL_REGION_VERTEX,
                floor(1.5 * eps, 1.6 * eps),
                ball,
                m,
                band()
            ),
            "past m"
        );
        let k = band().escalate();
        assert!(
            !stop_clear(
                super::CELL_REGION_VERTEX,
                floor(1.5 * eps, 1.6 * eps),
                ball,
                StopError::Band,
                band()
            ),
            "the band"
        );
        assert!(
            stop_clear(
                super::CELL_REGION_VERTEX,
                floor(2.0 * k, 2.1 * k),
                ball,
                StopError::Band,
                band()
            ),
            "past the band"
        );
    }

    /// The described cube with its top front edge restated: `carrier`
    /// moved by `off`, on the pair `pair` (`None`: its own).
    fn restated(off: Vec3<f64>, pair: Option<geom_brep::SurfacePair>) -> (Body<f64>, FaceKey) {
        let mut body = cube(true);
        let face = top(&body);
        let edge = top_front_edge(&body);
        let curve = body.edge(edge).and_then(|e| e.certified()).unwrap().clone();
        let carrier = match curve.carrier() {
            geom::Curve3::Line(l) => geom::Curve3::Line(geom::Line {
                origin: l.origin + off,
                dir: l.dir,
            }),
            other => panic!("a line: {other:?}"),
        };
        let mut description = curve.restated_description();
        if let (Some(pair), geom_brep::EdgeDescriptionSpec::Intersection { pair: held, .. }) =
            (pair, &mut description)
        {
            *held = pair;
        }
        let (t0, t1) = curve.params();
        let spec = geom_brep::EdgeCurveSpec {
            description,
            carrier,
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
        let (body, face) = restated(Vec3::new(0.0, -0.4 * eps, 0.0), None);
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
        let (body, face) = restated(Vec3::new(0.0, 0.0, 0.9 * eps), None);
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

    /// **An edge whose locus pair does not hold the face's carrier carries
    /// no error for that face.** The described cube with its top face
    /// re-charted, after its edges were certified, on a copy of its plane
    /// lifted `0.3ε` (the unvouched swap, which strands nothing): its edges'
    /// loci are facts about the old plane, not the top face's carrier, so
    /// its stops read the band, and a cell `3ε` off its front edge is not
    /// decided. Red where the pair gate passes every pair
    /// (`shares_content_by` always true).
    #[test]
    fn a_locus_whose_pair_lacks_the_faces_carrier_is_read_at_the_band() {
        let eps = band().zero();
        let mut body = cube(true);
        let face = top(&body);
        let geom::Surface::Plane { frame } = *body.face(face).unwrap().surface().unwrap() else {
            unreachable!()
        };
        let lifted = geom::Frame::new(
            frame.origin() + Vec3::new(0.0, 0.0, 0.3 * eps),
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
        let (arcs, vertices) = errors(&body, face);
        assert!(
            arcs.iter().chain(&vertices).all(|e| *e == StopError::Band),
            "{arcs:?} {vertices:?}"
        );
        assert_eq!(
            region_at(&body, face, (0.5, -3.0 * eps)),
            CellRegion::Undecided,
            "3ε out"
        );
    }

    /// **A face whose chart has a singular point inside it is placed at the
    /// band**: a cone cap holding its apex, and a sphere cap over its pole.
    /// Red where step 2 places either at its trim's certified error.
    #[test]
    fn a_face_with_a_chart_singularity_is_placed_at_the_band() {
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
            let stops = lift_boundary(&body, face);
            let placed = placement_band(&surface, &stops, band());
            assert_eq!(placed, band(), "{what}: placed at the band ({stops:?})");
        }
    }
}
