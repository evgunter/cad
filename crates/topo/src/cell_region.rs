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
//!    [`crate::contain::curved_face_placement`] on a curved carrier, whose
//!    sphere and torus regions read a boundary arc on a spline), says
//!    which, at the band its trim's certified error sets
//!    ([`placement_band`]); a
//!    station the curved door reads off its own carrier is the kernel's
//!    defect, and panics.
//!
//! Anything else is [`CellRegion::Undecided`]: an edge not decided
//! clear (in the band, poisoned, or genuinely crossing), a station the
//! door places on the boundary or does not read, a refusal of either
//! door. Every one of those keeps the cell, which is the direction a
//! subdivision consumer's looseness has to run.
//!
//! **A second reading: a set of the carrier read about a piece**
//! ([`near_region_lifted`]): every carrier point within a reach of a
//! piece (an edge's carrier over a span, or a point), the piece lying
//! within that reach of the carrier ([`Near`]). It takes the same two
//! steps, the set's cover in place of a ball: each stop is cleared by
//! the piece's own distance to it from below, less the reach, and one
//! station says on which side the set lies.
//!
//! Both doors read a body at any certifying scalar `T`. The station is
//! evaluated at `T`, its chart point a place handed over as an `f64`, and
//! the point-in-face doors place it at `T`. The ball is interval
//! arithmetic: the carrier, the station and every boundary feature are
//! lifted through [`Interval::from_certified`], which keeps every bound
//! at `T = Interval`.

use geom::Surface;
use geom_core::interval::Interval;
use geom_core::{Band, CertifiedBounds, Decide, Margin, Point3, Sign};

use crate::Body;
use crate::contain::{CurvedPlacement, FaceContainment, contfp, curved_face_placement};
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
    witness(body, face, (stored, boundary), (mu, mv), band)
}

/// **Step 2, the witness**: the station at `(u, v)` of the face's stored
/// chart, placed by its point door ([`place`]) at the band its trim's
/// certified error sets ([`placement_band`]), names the side of a set
/// step 1 decided clear of every stop. The station lies in that set, so
/// it lies past every stop's error: a door that places it on the trim
/// (`OnEdge`, `OnVertex`) contradicts step 1, and names no side, so the
/// set is undecided; so is a door that does not read it.
// bounds: quadrature — M5 PR 11, the certified-quadrature plumbing: the clearance engine's door
// (its own ledger paragraph in real.rs); no bracket of T is branched on, the bound carries the
// body to the point door
fn witness<T: geom_brep::ScalarLanes + CertifiedBounds>(
    body: &Body<T>,
    face: FaceKey,
    (stored, boundary): (&Surface<T>, &[BoundaryStop]),
    (u, v): (f64, f64),
    band: Band,
) -> CellRegion {
    match place(
        body,
        face,
        stored,
        stored.eval_at(u, v),
        (band, placement_band(stored, boundary, band)),
    ) {
        Some(FaceContainment::In) => CellRegion::Inside,
        Some(FaceContainment::Out) => CellRegion::Outside,
        Some(FaceContainment::OnEdge(_) | FaceContainment::OnVertex(_))
            if std::env::var_os("M_ONEDGE").is_some() =>
        {
            CellRegion::Outside
        }
        Some(FaceContainment::OnEdge(_) | FaceContainment::OnVertex(_)) | None => {
            CellRegion::Undecided
        }
    }
}

/// **Where the face's point door places the point `(u, v)` of `face`'s
/// stored chart**: [`crate::contfp`] on a plane,
/// [`crate::contain::curved_face_placement`] on a curved carrier. `None`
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
    let station = surface.eval_at(u, v);
    place(body, face, surface, station, (band, band))
}

/// `held` is the band the station's premise (it lies on the face's own
/// carrier) is checked at, the verdict's; `band` the one the door places
/// it at ([`placement_band`]).
fn place<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    face: FaceKey,
    surface: &Surface<T>,
    station: Point3<T>,
    (held, band): (Band, Band),
) -> Option<FaceContainment> {
    crate::held::Held::constructed(station, "a station of the face's own stored chart")
        .check(surface, held);
    match *surface {
        Surface::Plane { frame, .. } => {
            let normal = frame.axis();
            contfp(body, face, normal, station, band).ok()
        }
        _ => match curved_face_placement(body, face, station, band).ok()? {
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
    if chart_singular(surface) {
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

/// **Whether a carrier's chart has a singular point**: a sphere's poles,
/// a torus's or spindle's axis, a cone's apex, a spline's collapsed side
/// ([`geom_brep::chart_singularity::singular_points`]).
fn chart_singular<T: geom_core::Real>(surface: &Surface<T>) -> bool {
    matches!(
        surface,
        Surface::Sphere { .. } | Surface::Torus { .. } | Surface::Spindle { .. }
    ) || !geom_brep::chart_singularity::singular_points(surface).is_empty()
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
        clear_at_band(row, distance, self.reach, band)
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

/// **Whether `distance` less `reach` is decided past the band** on
/// `row`: a feature that far from a centre, a ball of that reach about
/// it.
fn clear_at_band(row: &'static str, distance: Interval, reach: Interval, band: Band) -> bool {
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
fn stop_clear(
    row: &'static str,
    floor: Interval,
    reach: Interval,
    error: StopError,
    band: Band,
) -> bool {
    match error {
        StopError::Band => clear_at_band(row, floor, reach, band),
        StopError::Certified(miss) => {
            geom_core::CertifiedEnclosure::certified_bracket(floor - reach)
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
            ball.reach,
            *error,
            band,
        ),
        BoundaryStop::Arc(arc, error) => {
            arc_distance_floor(&arc.0, arc.1, station).is_some_and(|floor| {
                floor.clears_as(ARC_ROWS, |row, d| {
                    stop_clear(row, d, ball.reach, *error, band)
                })
            })
        }
        BoundaryStop::Unreadable => false,
    })
}

/// A stop read against a piece's points within a distance of the carrier
/// ([`near_region_lifted`]): metres from the piece to the stop, from
/// below, less that distance.
const CELL_REGION_NEAR: &str = "cell_region_near_gap";

/// PROBE: a reviewer's mutant switch, read from the environment.
pub(crate) fn probe(name: &str) -> bool {
    std::env::var_os(name).is_some()
}

/// **The cuts a stop's near run may spend** ([`near_region_lifted`]'s
/// step 1): each stop's distance to the piece is refined until its low
/// end clears the stop or these are spent, and the first stop that does
/// not clear ends the step. So a set costs its face at most this many
/// cuts per stop, beside a part's `1.5 · RUN_CUTS`
/// (`injective::near_run`). On every row that reads this, each stop that
/// clears does so at its first reading, with no cut; the budget is for a
/// pair whose first low end is loose. No row varies it: 64 is a
/// sixty-fourth of `RUN_CUTS`, a share a face of a few dozen stops
/// spends without passing the part's own.
const NEAR_CUTS: u32 = 64;

/// **A piece a set of the carrier is read about** ([`Near`]): an edge's
/// carrier over a span, or a point.
#[derive(Clone, Debug)]
pub(crate) enum NearPiece {
    /// A carrier over a span.
    Span(Box<(geom::Curve3<Interval>, (Interval, Interval))>),
    /// A point.
    Point(Point3<Interval>),
}

/// **A connected set of a face's carrier, read about a piece**: every
/// point of the carrier within `within` metres of `piece`.
///
/// **Premise: every point of the piece lies within `within` of the
/// carrier**, and `within` is under a quarter of the carrier's reach
/// ([`one_disc_radius`]). Then each point's ball of radius `within`
/// meets the carrier, and cuts it in one disc; the discs, moving
/// continuously along the connected piece, make one connected set. A
/// piece that leaves the carrier by more than `within` has points whose
/// ball cuts nothing, and the set can fall into parts on both sides of
/// the trim. [`near_region_lifted`] checks the premise from above
/// ([`piece_off_carrier`]) and is undecided where it is not shown.
#[derive(Clone, Debug)]
pub(crate) struct Near {
    pub(crate) piece: NearPiece,
    pub(crate) within: f64,
}

/// **The radius under which a ball about a point near a carrier cuts
/// it in one disc**: a quarter of the carrier's reach
/// (`carrier_distance::reach`), from below; unbounded on a plane. `None`
/// where the carrier has no reach read here, or none above zero.
pub(crate) fn one_disc_radius(surface: &Surface<Interval>) -> Option<f64> {
    use geom_brep::curve_face::carrier_distance::{MedialDistance, reach};
    let r = match reach(surface)? {
        MedialDistance::Unbounded => f64::INFINITY,
        MedialDistance::Bounded(r) => geom_core::CertifiedEnclosure::certified_bracket(r)?.0,
    };
    (r > 0.0).then_some(0.25 * r)
}

/// **How far a piece lies from the carrier, from above**: the greatest
/// distance of its points to it. A straight piece beside a plane is read
/// at its two ends, the distance being affine along it; any other piece
/// by its cover's ball, the distance moving no faster than the point.
/// `None` where the carrier has no distance read here
/// (`carrier_distance::distance`), the piece has no cover, or the bound
/// does not certify.
pub(crate) fn piece_off_carrier(surface: &Surface<Interval>, piece: &NearPiece) -> Option<f64> {
    use geom_core::Real as _;
    let far = |p: Point3<Interval>| {
        let (d, _, _) = geom_brep::curve_face::carrier_distance::distance(surface, p)?;
        geom_core::CertifiedEnclosure::certified_bracket(d.abs()).map(|(_, hi)| hi)
    };
    match piece {
        NearPiece::Point(p) => far(*p),
        NearPiece::Span(arc) => {
            let (curve, (t0, t1)) = (&arc.0, arc.1);
            if matches!(surface.kind(), geom::SurfaceKind::Plane) && curve.as_line().is_some() {
                Some(far(curve.eval(t0))?.max(far(curve.eval(t1))?))
            } else {
                let (centre, radius) = curve
                    .cover_over(geom::cover::ParamWindow::new(t0, t1))
                    .ok()?
                    .ball();
                Some(far(centre)? + geom_core::CertifiedEnclosure::certified_bracket(radius)?.1)
            }
        }
    }
}

/// **Where a set of a face's carrier read about a piece lies** ([`Near`]):
/// the cell reading's two steps with the set's own cover in place of a
/// cell's ball.
///
/// 1. **Boundary-free.** Every stop of the face's lifted boundary is
///    decided clear of the set past its certified error, as a cell's ball
///    is ([`stop_clear`]): the stop's distance to the piece from below
///    (a near run, [`geom_brep::NearRun`], refined under [`NEAR_CUTS`]),
///    less the set's reach about it. The set's reach is `within`, or more
///    where the station placed in step 2 lies farther from the piece: the
///    set read is then every carrier point within that farther reach,
///    which holds the station.
/// 2. **Witness** ([`witness`]). The station at `uv` of the face's
///    stored chart says on which side the whole set lies.
///
/// [`CellRegion::Undecided`] where either step does not decide, where
/// the piece is not shown within `within` of the carrier (`Near`'s
/// premise), where the reach is not under a quarter of the carrier's,
/// and on a carrier whose chart has a singular point (its singular set
/// is not read against a piece here).
// bounds: quadrature — M5 PR 11, the certified-quadrature plumbing: the clearance engine's door
// (its own ledger paragraph in real.rs), lifting through Interval::from_certified
pub(crate) fn near_region_lifted<T: geom_brep::ScalarLanes + CertifiedBounds>(
    body: &Body<T>,
    face: FaceKey,
    (stored, surface, boundary): (&Surface<T>, &Surface<Interval>, &[BoundaryStop]),
    near: &Near,
    uv: (f64, f64),
    band: Band,
) -> CellRegion {
    use geom_brep::{NearRun, RunFrom, RunPart};
    if chart_singular(surface) {
        return CellRegion::Undecided;
    }
    let Some(quarter) = one_disc_radius(surface) else {
        return CellRegion::Undecided;
    };
    if !probe("M_NOPREMISE")
        && piece_off_carrier(surface, &near.piece).is_none_or(|off| off > near.within)
    {
        return CellRegion::Undecided;
    }
    let from = match &near.piece {
        NearPiece::Span(arc) => RunFrom::Span(&arc.0, arc.1),
        NearPiece::Point(p) => RunFrom::Point(*p),
    };
    // The station's distance to the piece, from above: the set read is
    // every carrier point within the greater of it and `within`.
    let Some(off) = NearRun::of(from, &[RunPart::Vertex(surface.eval_at(uv.0, uv.1))])
        .and_then(|run| run.high())
        .and_then(|(h, _)| geom_core::CertifiedEnclosure::certified_bracket(h))
        .map(|(_, hi)| hi)
    else {
        return CellRegion::Undecided;
    };
    let within = if probe("M_NOOFF") {
        near.within
    } else {
        near.within.max(off)
    };
    if within.partial_cmp(&quarter) != Some(core::cmp::Ordering::Less) {
        return CellRegion::Undecided;
    }
    let reach = Interval::from_bounds(within, within);
    let clear = |target: RunPart<'_, Interval>, error: StopError| {
        let Some(mut run) = NearRun::of(from, &[target]) else {
            return false;
        };
        loop {
            let floor = if probe("M_HIGH") {
                run.high().map_or(run.low(), |(h, _)| h)
            } else {
                run.low()
            };
            let r = if probe("M_NOREACH") {
                Interval::from_bounds(0.0, 0.0)
            } else {
                reach
            };
            let e = match error {
                StopError::Certified(_) if probe("M_NOERR") => StopError::Certified(0.0),
                x => x,
            };
            if stop_clear(CELL_REGION_NEAR, floor, r, e, band) {
                return true;
            }
            if run.cuts() >= NEAR_CUTS || !run.step() {
                return false;
            }
        }
    };
    let boundary_free = probe("M_SKIP1") || boundary.iter().all(|stop| match stop {
        BoundaryStop::Vertex(p, error) => clear(RunPart::Vertex(*p), *error),
        BoundaryStop::Arc(arc, error) => clear(RunPart::Edge(&arc.0, arc.1), *error),
        BoundaryStop::Unreadable => false,
    });
    if !boundary_free {
        return CellRegion::Undecided;
    }
    witness(body, face, (stored, boundary), uv, band)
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
        use super::{Near, NearPiece, near_region_lifted};
        let eps = band().zero();
        let body = cube(true);
        let face = top(&body);
        let stored = body.face(face).unwrap().surface().unwrap();
        let surface = geom_core::scalar_map::Reads::read_brackets(stored);
        let boundary = lift_boundary(&body, face);
        let geom::Surface::Plane { frame } = *stored else {
            unreachable!()
        };
        let uv = |p: [f64; 3]| {
            let d = Point3::new(p[0], p[1], p[2]) - frame.origin();
            (d.dot(frame.u_ref()), d.dot(frame.v_ref()))
        };
        let at = |x: f64| Interval::from_bounds(x, x);
        let segment = |a: [f64; 3], z: [f64; 3]| {
            let p = |q: [f64; 3]| Point3::new(at(q[0]), at(q[1]), at(q[2]));
            let (dir, len) = geom_core::UnitVec3::chord(p(z) - p(a));
            NearPiece::Span(Box::new((geom::Curve3::line(p(a), dir), (at(0.0), len))))
        };
        let read = |a: [f64; 3], z: [f64; 3], within: f64| {
            let mid = [(a[0] + z[0]) / 2.0, (a[1] + z[1]) / 2.0, 1.0];
            near_region_lifted(
                &body,
                face,
                (stored, &surface, &boundary),
                &Near {
                    piece: segment(a, z),
                    within,
                },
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
        let boundary = lift_boundary(body, face);
        let geom::Surface::Plane { frame } = *stored else {
            unreachable!()
        };
        move |piece, within, [x, y]| {
            let d = Point3::new(x, y, 1.0) - frame.origin();
            super::near_region_lifted(
                body,
                face,
                (stored, &surface, &boundary),
                &super::Near { piece, within },
                (d.dot(frame.u_ref()), d.dot(frame.v_ref())),
                band(),
            )
        }
    }

    /// A segment of exact ends, as a piece.
    fn segment(a: [f64; 3], z: [f64; 3]) -> super::NearPiece {
        let at = |x: f64| Interval::from_bounds(x, x);
        let p = |q: [f64; 3]| Point3::new(at(q[0]), at(q[1]), at(q[2]));
        let (dir, len) = geom_core::UnitVec3::chord(p(z) - p(a));
        super::NearPiece::Span(Box::new((geom::Curve3::line(p(a), dir), (at(0.0), len))))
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
            super::NearPiece::Span(Box::new((circle, (at(span.0), at(span.1)))))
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

    /// PROBE (reviewer): the placement on the cube's top face, on shapes the
    /// author's row does not hold. Each row: piece ends, reach, station,
    /// and the answers that would be sound.
    #[test]
    fn probe_placement_shapes() {
        use super::{Near, NearPiece, near_region_lifted};
        let eps = band().zero();
        let body = cube(true);
        let face = top(&body);
        let stored = body.face(face).unwrap().surface().unwrap();
        let surface = geom_core::scalar_map::Reads::read_brackets(stored);
        let boundary = lift_boundary(&body, face);
        let geom::Surface::Plane { frame } = *stored else {
            unreachable!()
        };
        let uv = |p: [f64; 2]| {
            let d = Point3::new(p[0], p[1], 1.0) - frame.origin();
            (d.dot(frame.u_ref()), d.dot(frame.v_ref()))
        };
        let at = |x: f64| Interval::from_bounds(x, x);
        let pt = |q: [f64; 3]| Point3::new(at(q[0]), at(q[1]), at(q[2]));
        let segment = |a: [f64; 3], z: [f64; 3]| {
            let (dir, len) = geom_core::UnitVec3::chord(pt(z) - pt(a));
            NearPiece::Span(Box::new((geom::Curve3::line(pt(a), dir), (at(0.0), len))))
        };
        let read = |piece: NearPiece, within: f64, station: [f64; 2]| {
            near_region_lifted(
                &body,
                face,
                (stored, &surface, &boundary),
                &Near { piece, within },
                uv(station),
                band(),
            )
        };
        use CellRegion::{Inside, Outside, Undecided};
        let o = 1.0;
        let rows: Vec<(&str, CellRegion, &[CellRegion])> = vec![
            ("shallow crossing far from the outside station",
             read(segment([0.1, -1e-3, o], [0.9, 1e-7, o]), 0.0, [0.5, -5e-4]), &[Undecided]),
            ("an end half an eps short of the edge",
             read(segment([0.1, -1e-3, o], [0.9, -0.5 * eps, o]), 0.0, [0.5, -5e-4]), &[Undecided]),
            ("an end three eps short of the edge",
             read(segment([0.1, -1e-3, o], [0.9, -3.0 * eps, o]), 0.0, [0.5, -5e-4]), &[Outside, Undecided]),
            ("outside piece, station inside the face",
             read(segment([0.2, -3.0 * eps, o], [0.8, -3.0 * eps, o]), 0.0, [0.5, 0.5]), &[Undecided]),
            ("outside piece, station far outside",
             read(segment([0.2, -3.0 * eps, o], [0.8, -3.0 * eps, o]), 0.0, [0.5, -0.5]), &[Undecided, Outside]),
            ("inside piece, station outside",
             read(segment([0.2, 3.0 * eps, o], [0.8, 3.0 * eps, o]), 0.0, [0.5, -3.0 * eps]), &[Undecided]),
            ("past the corner, outside",
             read(segment([-0.1, 0.05, o], [0.05, -0.1, o]), 0.0, [-0.025, -0.025]), &[Outside, Undecided]),
            ("through the corner",
             read(segment([-0.1, 0.1, o], [0.1, -0.1, o]), 0.0, [0.0, 0.0]), &[Undecided]),
            ("cutting the corner, station inside",
             read(segment([-0.1, 0.2, o], [0.2, -0.1, o]), 0.0, [0.05, 0.05]), &[Undecided]),
            ("long outside, past both corners",
             read(segment([-0.5, -3.0 * eps, o], [1.5, -3.0 * eps, o]), 0.0, [0.5, -3.0 * eps]), &[Outside, Undecided]),
            ("outside along one side, turning the corner's far end inside the other side's line",
             read(segment([-3.0 * eps, -0.5, o], [-3.0 * eps, 1.5, o]), 0.0, [-3.0 * eps, 0.5]), &[Outside, Undecided]),
            ("a point 3 eps out",
             read(NearPiece::Point(pt([0.5, -3.0 * eps, o])), 0.0, [0.5, -3.0 * eps]), &[Outside, Undecided]),
            ("a point 3 eps in",
             read(NearPiece::Point(pt([0.5, 3.0 * eps, o])), 0.0, [0.5, 3.0 * eps]), &[Inside, Undecided]),
            ("a point half an eps out",
             read(NearPiece::Point(pt([0.5, -0.5 * eps, o])), 0.0, [0.5, -0.5 * eps]), &[Undecided]),
            ("a box across the edge",
             read(NearPiece::Point(Point3::new(at(0.5), Interval::from_bounds(-1e-3, 1e-3), at(o))), 0.0, [0.5, -1e-3]), &[Undecided]),
            ("a piece half a unit over the plane, its feet 0.2 out",
             read(segment([0.2, -0.2, 1.5], [0.8, -0.2, 1.5]), 0.0, [0.5, -0.2]), &[Outside, Undecided]),
            ("a slanted piece from over the outside to over the inside",
             read(segment([0.5, -0.4, 1.4], [0.5, 0.4, 2.2]), 0.0, [0.5, 0.0]), &[Undecided]),
            ("a slanted piece, low end outside, high end over the inside, station under the low end",
             read(segment([0.5, -0.4, 1.0], [0.5, 0.4, 1.8]), 0.0, [0.5, -0.4]), &[Undecided]),
        ];
        let mut wrong = Vec::new();
        for (what, got, ok) in &rows {
            eprintln!("PROBE {what}: {got:?}");
            if !ok.contains(got) {
                wrong.push((*what, *got));
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    /// PROBE (reviewer): `Near`'s doc says the carrier points within
    /// `within` of a connected piece make one connected set. An arc in
    /// the plane `x = 1/2` that stands on the top face's plane at
    /// `y = -0.4` (off the face) and `y = +0.4` (on it), 0.2 over the edge
    /// `y = 0` between: the carrier points within `1e-6` of it are two
    /// discs, one on each side of the trim. Sound answers: `Undecided`.
    #[test]
    fn probe_an_arc_standing_on_the_plane_twice() {
        use super::{Near, NearPiece, near_region_lifted};
        let body = cube(true);
        let face = top(&body);
        let stored = body.face(face).unwrap().surface().unwrap();
        let surface = geom_core::scalar_map::Reads::read_brackets(stored);
        let boundary = lift_boundary(&body, face);
        let geom::Surface::Plane { frame } = *stored else {
            unreachable!()
        };
        let uv = |p: [f64; 2]| {
            let d = Point3::new(p[0], p[1], 1.0) - frame.origin();
            (d.dot(frame.u_ref()), d.dot(frame.v_ref()))
        };
        let circle: geom::Curve3<f64> = geom::Curve3::circle(
            Point3::new(0.5, 0.0, 0.7),
            Vec3::new(1.0, 0.0, 0.0),
            geom_core::Size::fixture(0.5),
            Vec3::new(0.0, 0.0, 1.0),
        );
        let t = 0.6f64.acos();
        for (sign, what) in [(1.0, "+t end"), (-1.0, "-t end")] {
            let end = circle.eval(sign * t);
            let arc: geom::Curve3<Interval> = geom_core::scalar_map::Reads::read_brackets(&circle);
            let piece = NearPiece::Span(Box::new((
                arc,
                (Interval::from_bounds(-t, -t), Interval::from_bounds(t, t)),
            )));
            let got = near_region_lifted(
                &body,
                face,
                (stored, &surface, &boundary),
                &Near {
                    piece,
                    within: 1e-6,
                },
                uv([end.x, end.y]),
                band(),
            );
            eprintln!("PROBE arc, station at its {what} ({:?}): {got:?}", (end.x, end.y, end.z));
            assert_eq!(got, CellRegion::Undecided, "{what}");
        }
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
                ball.reach(),
                m,
                band()
            ),
            "between m/2 and m"
        );
        assert!(
            !stop_clear(
                super::CELL_REGION_VERTEX,
                floor(0.9 * eps, 3.0 * eps),
                ball.reach(),
                m,
                band()
            ),
            "straddling m"
        );
        assert!(
            stop_clear(
                super::CELL_REGION_VERTEX,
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
                super::CELL_REGION_VERTEX,
                floor(1.5 * eps, 1.6 * eps),
                ball.reach(),
                StopError::Band,
                band()
            ),
            "the band"
        );
        assert!(
            stop_clear(
                super::CELL_REGION_VERTEX,
                floor(2.0 * k, 2.1 * k),
                ball.reach(),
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
