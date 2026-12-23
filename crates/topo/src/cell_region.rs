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
use crate::clearance::{piece_farthest_from_carrier, piece_off_plane};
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
/// A carrier's singular set: a cone's apex; a torus's axis.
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
/// it lies past each stop's own error. The door reads it at the worst of
/// those errors, so where they differ it may still place the station on
/// the trim (`OnEdge`, `OnVertex`). That answer names no side, so the set
/// is undecided; so it is where the door does not read the station.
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
/// centre so placed reads.
///
/// A chart's singular point is no reason for `band` on a sphere, whose
/// region is read in space, a ring torus, which stays off its axis, or a
/// cone, whose apex both callers clear at `band` first. A cone's door also
/// reads which nappe the centre is on, by the sign of its height over the
/// apex, which on a flat cone may lie in `band` far from the apex. The
/// centre lies on the carrier, so past any rounding that sign is the nappe,
/// and the band's bottom is half an edge's certified error, never under
/// half the `ε` it was certified at. An edge's nappe is read past the
/// band's top, no less than the edge's own distance from the carrier. The
/// other carriers are [`placed_at_the_band`].
fn placement_band<T: geom_core::Real>(
    surface: &Surface<T>,
    boundary: &[BoundaryStop],
    band: Band,
) -> Band {
    if placed_at_the_band(surface) {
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

/// **Whether a face on this carrier is placed at the band whatever its
/// trim certifies** ([`placement_band`]): a spindle sheet, and a spline
/// with a collapsed side.
fn placed_at_the_band<T: geom_core::Real>(surface: &Surface<T>) -> bool {
    match surface {
        Surface::Plane { .. }
        | Surface::Cylinder { .. }
        | Surface::Cone { .. }
        | Surface::Sphere { .. }
        | Surface::Torus { .. } => false,
        Surface::Spindle { .. } => true,
        Surface::Nurbs(_) | Surface::Approx(_) => {
            !geom_brep::chart_singularity::singular_points(surface).is_empty()
        }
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

/// An edge's carrier and its parameter span, lifted.
type LiftedArc = Box<(geom::Curve3<Interval>, (Interval, Interval))>;

/// One stop of a face's boundary walk, lifted to the interval scalar:
/// what [`clear_of_boundary`] decides, in the order it decides it.
#[derive(Debug, Clone)]
pub(crate) enum BoundaryStop {
    /// A vertex's point, and the trim's certified error there
    /// ([`StopError`]).
    Vertex(Point3<Interval>, StopError),
    /// A non-seam edge's carrier and parameter span, and the trim's
    /// certified error along it ([`StopError`]).
    Arc(LiftedArc, StopError),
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
    let mut edges: Vec<Option<(Option<LiftedArc>, StopError)>> = Vec::new();
    for member in f.boundary() {
        let BoundaryMember::Edge { edge: e, .. } = member else {
            edges.push(None);
            continue;
        };
        let (start, end) = crate::query::edge_ends(body, e.key());
        // Null scaffolding has no carrier: its locus is its vertex.
        let arc = e.certified().map(|curve| {
            let (t0, t1) = curve.params();
            Box::new((
                geom_core::scalar_map::Reads::read_brackets(curve.carrier()),
                (Interval::from_certified(t0), Interval::from_certified(t1)),
            ))
        });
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
            *held = if review_mutant() == 7 {
                match (*held, errors.at_ends) {
                    (StopError::Certified(a), StopError::Certified(b)) => StopError::Certified(a.min(b)),
                    (StopError::Certified(a), _) | (_, StopError::Certified(a)) => StopError::Certified(a),
                    _ => StopError::Band,
                }
            } else {
                held.worst(errors.at_ends)
            };
        }
        edges.push(Some((arc, errors.along)));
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
        if on_face(e.record().he_plus) && on_face(e.record().he_minus) {
            continue;
        }
        stops.push(BoundaryStop::Arc(arc, error));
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
    /// The worse of two errors: the band if either is.
    fn worst(self, other: Self) -> Self {
        match (self, other) {
            (Self::Certified(a), Self::Certified(b)) => Self::Certified(a.max(b)),
            _ => Self::Band,
        }
    }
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

/// Reviewer mutant switch (probe branch only).
fn review_mutant() -> u32 {
    std::env::var("REVIEW_MUTANT").ok().and_then(|v| v.parse().ok()).unwrap_or(0)
}

impl EdgeErrors {
    /// No bound.
    const BAND: Self = Self {
        along: StopError::Band,
        at_ends: StopError::Band,
    };

    /// **The errors of an edge, whatever its description**. How far its
    /// carrier lies from the face's is read off the edge's locus
    /// certificate where the edge and the face are that certificate's
    /// support, value for value ([`geom_brep::LocusCertificate::reads`]; the
    /// support holds the carrier as stored, a periodic spline's whole loop).
    /// For every other edge it is derived on the two as they are stored
    /// ([`Self::derived`]; `[topology.tiers]`), and where that does not
    /// certify (a carrier off the face's, a spline face) the error is the
    /// band. Both bound the distance ([`geom_brep::distance_within`]).
    ///
    /// The ends add how far the vertices lie from them: the certificate's
    /// `max_residual`, or on a derived edge the measured distances. `arc`
    /// is `curve` lifted, and `ends` its vertices in `he_plus`-forward
    /// order ([`crate::query::edge_ends`]), the order the edge's
    /// certification pins its parameters in
    /// ([`geom_brep::EdgeCurveSpec::param_start`]).
    // bounds: quadrature — M5 PR 11, the certified-quadrature plumbing: reads the brackets of the
    // edge's residual, the face's carrier and (through `arc` and `ends`) the edge's own, through
    // Interval::from_certified
    fn of<T: Decide + CertifiedBounds>(
        curve: &geom_brep::EdgeCurve<T>,
        arc: &(geom::Curve3<Interval>, (Interval, Interval)),
        surface: &geom::Surface<T>,
        ends: [Option<Point3<Interval>>; 2],
        band: Band,
    ) -> Self {
        let certificate = T::held(curve.certificate());
        if review_mutant() == 1 && certificate.locus().is_none() {
            return Self::BAND;
        }
        // A certified bracket holds no NaN; it may be unbounded.
        let upper = |x: Interval| {
            geom_core::CertifiedEnclosure::certified_bracket(x)
                .map(|(lo, hi)| hi.max(-lo))
                .filter(|hi| hi.is_finite())
        };
        let lifted = geom_core::scalar_map::Reads::read_brackets(surface);
        let own = certificate.locus().filter(|locus| {
            let [s1, s2] = locus.pair();
            [[surface, s2], [s1, surface]]
                .into_iter()
                .any(|pair| {
                    let asked = if review_mutant() == 4 { curve.carrier() } else { curve.stored_carrier() };
                    locus.reads(asked, curve.params(), pair, band)
                })
        });
        let (miss, pin) = if let Some(locus) = own {
            (
                geom_brep::distance_within(&lifted, locus.decided_miss()),
                upper(Interval::from_certified(certificate.max_residual)),
            )
        } else {
            let (carrier, (t0, t1)) = arc;
            let lower = |x: Interval| {
                geom_core::CertifiedEnclosure::certified_bracket(x).map(|(lo, _)| lo.max(0.0))
            };
            let pin = [*t0, *t1]
                .into_iter()
                .zip(ends)
                .map(|(t, end)| {
                    let d = (carrier.eval(t) - end?).norm();
                    if review_mutant() == 9 { lower(d) } else { upper(d) }
                })
                .try_fold(0.0_f64, |worst, off| off.map(|off| worst.max(off)));
            let pin = if review_mutant() == 3 { Some(0.0) } else { pin };
            let before = certificate.locus().and_then(|l| {
                l.pair().iter().find(|s| s.kind() == surface.kind()).map(|s| {
                    let s: geom::Surface<Interval> = geom_core::scalar_map::Reads::read_brackets(s);
                    s
                })
            });
            let against = match (&before, review_mutant()) {
                (Some(b), 8) => b,
                _ => &lifted,
            };
            let miss = Self::derived(arc, against, band);
            let miss = if review_mutant() == 5 { miss.map(|m| m / 2.0) } else { miss };
            (miss, pin)
        };
        let Some(miss) = miss else {
            return Self::BAND;
        };
        let at_ends = pin.map_or(StopError::Band, |pin| StopError::Certified(miss + pin));
        let along = match curve.carrier() {
            geom::Curve3::Line(_) => at_ends,
            _ => StopError::Certified(miss),
        };
        Self { along, at_ends }
    }

    /// **The certificate's own reading of one operand, taken here**
    /// ([`geom_brep::edge_operand`]) over the brackets of the edge and the
    /// face as stored, whatever map brought them there: the rounding a move
    /// left between them is in the brackets. `None` for every answer but
    /// *within* (past the band, in its gap, not read, not certified), which
    /// the stop then reads as the band.
    #[expect(
        clippy::disallowed_methods,
        reason = "reader door, dropped: the outcome is read, and what it can do is widen a stop from its certified error to the band, never the reverse; a body at rest reads its certificates and records nothing here, so with this dropped its log and a moved body's stay the same"
    )]
    fn derived(
        (carrier, params): &(geom::Curve3<Interval>, (Interval, Interval)),
        surface: &geom::Surface<Interval>,
        band: Band,
    ) -> Option<f64> {
        if review_mutant() == 6 {
            let (t0, t1) = *params;
            let w = (t1 - t0) * Interval::from_bounds(1e-3, 1e-3);
            let ok = [(t0, t0 + w), (t1 - w, t1)].into_iter().all(|span| {
                matches!(
                    geom_core::k_stats::detached(|| geom_brep::edge_operand(carrier, span, surface, band)).0,
                    Ok(geom_brep::BandReading::Within { .. })
                )
            });
            return if ok { geom_brep::distance_within(surface, band.zero()) } else { None };
        }
        let (read, _) = geom_core::k_stats::detached(|| {
            geom_brep::edge_operand(carrier, *params, surface, band)
        });
        match read {
            Ok(geom_brep::BandReading::Within { .. }) => {
                geom_brep::distance_within(surface, band.zero())
            }
            Ok(geom_brep::BandReading::Off { .. }) if review_mutant() == 2 => {
                geom_brep::distance_within(surface, band.zero())
            }
            Ok(geom_brep::BandReading::Off { .. }) | Err(_) => None,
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

/// A cone's apex plane, through the apex square to the axis, read against
/// a piece ([`cuts_in_one_piece`]): metres from the piece to the plane,
/// from below, less the set's reach.
const CELL_REGION_APEX_PLANE: &str = "cell_region_apex_plane_gap";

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
/// carrier, and its ball of radius `within` cuts the carrier in one
/// piece** ([`cuts_in_one_piece`]). Then the cuts, moving continuously
/// along the connected piece, make one connected set. A piece that
/// leaves the carrier by more than `within` has points whose ball cuts
/// nothing, and the set can fall into parts on both sides of the trim.
/// [`near_region_lifted`] checks both halves, the first from above
/// ([`piece_farthest_from_carrier`]), and is undecided where either is
/// not shown.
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

/// **Whether the ball of radius `within` about each point of a piece
/// cuts the carrier in one piece, clear of the carrier's own singular
/// points** ([`Near`]'s premise), so that a set clear of the trim lies on
/// one side of it.
///
/// - **A plane, a cylinder, a sphere, a ring torus**: any ball does. The
///   distance from a point has no local minimum on the carrier but its
///   least, taken at a point, on a circle or on the whole sphere, and each
///   piece of a cut holds a local minimum. So none of them needs the check
///   that `within` is under a quarter of the reach ([`one_disc_radius`]):
///   it only leaves some sets undecided.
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
/// - **A spindle sheet, a spline, a fitted surface**: not read.
fn cuts_in_one_piece(
    surface: &Surface<Interval>,
    piece: &NearPiece,
    within: f64,
    band: Band,
) -> bool {
    if surface.kind() != geom::SurfaceKind::Cone {
        return one_disc_radius(surface).is_some_and(|quarter| within < quarter);
    }
    let radius = Interval::from_bounds(within, within);
    surface
        .frame()
        .and_then(|frame| piece_off_plane((frame.origin(), frame.axis_unit()), piece))
        .is_some_and(|height| clear_at_band(CELL_REGION_APEX_PLANE, height, radius, band))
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
/// the piece is not shown within `within` of the carrier, and where the
/// carrier is not shown cut in one piece at that reach
/// ([`cuts_in_one_piece`]): `Near`'s premise.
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
    if piece_farthest_from_carrier(surface, &near.piece).is_none_or(|off| off > near.within) {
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
    let within = near.within.max(off);
    if !cuts_in_one_piece(surface, &near.piece, within, band) {
        return CellRegion::Undecided;
    }
    let reach = Interval::from_bounds(within, within);
    let clear = |target: RunPart<'_, Interval>, error: StopError| {
        let Some(mut run) = NearRun::of(from, &[target]) else {
            return false;
        };
        loop {
            if stop_clear(CELL_REGION_NEAR, run.low(), reach, error, band) {
                return true;
            }
            if run.cuts() >= NEAR_CUTS || !run.step() {
                return false;
            }
        }
    };
    let boundary_free = boundary.iter().all(|stop| match stop {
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
    use crate::test_support_fixtures::exact_segment;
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
            near_region_lifted(
                &body,
                face,
                (stored, &surface, &boundary),
                &Near {
                    piece: NearPiece::Span(Box::new(exact_segment(a, z))),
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
        let boundary = lift_boundary(body, face, band());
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
        super::NearPiece::Span(Box::new(exact_segment(a, z)))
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

    /// **Every kind of edge gives its distance from an analytic face, and
    /// none where it stands off it.** One edge per description and
    /// carrier, each on its own face or faces, and each face moved `h` off
    /// it: a plane along its normal, a cylinder by its radius. Its error
    /// along it is at least its greatest sampled distance from the moved
    /// face, and `ε` to rounding, at `h` up to `0.9ε`; its ends', with each
    /// vertex `0.3ε` off, hold that beside it; and at `1.5ε` and `30ε`,
    /// past the reading's zero and past the band, both are the band. An
    /// edge on a spline face reads the band.
    ///
    /// Red where an edge with no locus certificate reads the band, where
    /// the derived arm answers for an edge off the face, and where the
    /// vertices' distances are dropped.
    #[test]
    #[allow(clippy::too_many_lines)] // one table
    fn every_kind_of_edge_gives_its_distance_from_an_analytic_face() {
        use geom::{Curve3, Frame, Surface};
        use geom_brep::{
            CurveSelector, EdgeCurve, EdgeCurveSpec, EdgeDescriptionSpec, SurfacePair,
        };
        let eps = band().zero();
        let plane = |o: Point3<f64>, n: Vec3<f64>, u: Vec3<f64>| Surface::Plane {
            frame: Frame::new(o, n, u),
        };
        let cylinder = |o: Point3<f64>, n: Vec3<f64>, u: Vec3<f64>, r: f64| Surface::Cylinder {
            frame: Frame::new(o, n, u),
            radius: geom::Radius::fixture(r, tol()),
        };
        let (x, y, z) = (Vec3::unit_x(), Vec3::unit_y(), Vec3::unit_z());
        let o = Point3::<f64>::origin();
        let mut keys = Body::<f64>::new();
        let surfaces = [
            plane(o, z, x),
            plane(Point3::new(2.0, 1.0, 0.0), z, y),
            cylinder(o, z, x, 1.0),
            cylinder(Point3::new(0.0, 0.0, 1.0), x, y, 1.0),
            plane(o, y, x),
            Surface::Nurbs(std::sync::Arc::new(crate::test_support_fixtures::dome())),
        ]
        .map(|s| (keys.add_surface(s.clone()), s));
        let [floor, coplanar, wall, lying, front, dome] = &surfaces;
        let line = |a: [f64; 3], b: [f64; 3], description| {
            let at = |p: [f64; 3]| Point3::new(p[0], p[1], p[2]);
            let mut spec = EdgeCurveSpec::line_between(at(a), at(b));
            if let Some(description) = description {
                spec.description = description;
            }
            spec
        };
        let along_x = |d| line([0.0; 3], [1.0, 0.0, 0.0], d);
        let circle = Curve3::circle(o, z, geom_core::Size::fixture(1.0), x);
        let certified = |spec: EdgeCurveSpec<f64>| {
            let (start, end) = (
                spec.carrier.eval(spec.param_start),
                spec.carrier.eval(spec.param_end),
            );
            EdgeCurve::certify(
                spec,
                start,
                end,
                |k| keys.get_surface(k).cloned(),
                geom_brep::ReachBounds::exact(geom_core::test_support::fixture_lever(1.0)),
                band(),
                geom_brep::NurbsLane::certified(),
            )
            .unwrap_or_else(|e| panic!("the edge certifies: {e:?}"))
        };
        let (cap, arc) = crate::test_support_fixtures::spiric_cap(3.0, 1.0, 1.0, (0.2, 1.2), tol());
        // Charted on another axis than the cap's own plane, so its edge's
        // certificate, which is of that one, is not read here.
        let cap_plane = plane(Point3::new(1.0, 0.0, 0.0), x, z);
        let edges = [
            ("scaffold line", certified(along_x(None)), vec![&floor.1]),
            (
                "chart line",
                certified(along_x(Some(EdgeDescriptionSpec::chart(floor.0)))),
                vec![&floor.1],
            ),
            (
                "chart circle",
                certified(
                    EdgeCurveSpec::arc_of_circle(circle, 0.2, 1.7)
                        .unwrap()
                        .at_rest_in_chart(floor.0, false),
                ),
                vec![&floor.1],
            ),
            (
                "chart ruling",
                certified(line(
                    [1.0, 0.0, 0.0],
                    [1.0, 0.0, 1.0],
                    Some(EdgeDescriptionSpec::chart(wall.0)),
                )),
                vec![&wall.1],
            ),
            (
                "on-pair line",
                certified(along_x(Some(EdgeDescriptionSpec::on_pair(
                    SurfacePair::new(floor.0, coplanar.0),
                )))),
                vec![&floor.1, &coplanar.1],
            ),
            (
                "tangent line",
                certified(along_x(Some(EdgeDescriptionSpec::TangentIntersection {
                    pair: SurfacePair::new(floor.0, lying.0),
                    witness: Point3::new(0.5, 0.0, 0.0),
                }))),
                vec![&floor.1, &lying.1],
            ),
            (
                "intersection with a spline",
                certified(line(
                    [0.0, 0.0, 1.0],
                    [1.0, 0.0, 1.0],
                    Some(EdgeDescriptionSpec::Intersection {
                        pair: SurfacePair::new(front.0, dome.0),
                        selector: CurveSelector::Witness(Point3::new(0.5, 0.0, 1.0)),
                    }),
                )),
                vec![&front.1],
            ),
            (
                "spiric",
                cap.edge(arc).and_then(|e| e.certified()).unwrap().clone(),
                vec![&cap_plane],
            ),
        ];
        // The surface moved `h` off itself, and a point's distance from it.
        let moved = |s: &Surface<f64>, h: f64| match *s {
            Surface::Plane { frame } => plane(
                frame.origin() + frame.axis() * h,
                frame.axis(),
                frame.u_ref(),
            ),
            Surface::Cylinder { frame, radius } => cylinder(
                frame.origin(),
                frame.axis(),
                frame.u_ref(),
                radius.get() + h,
            ),
            ref other => panic!("no row moves {other:?}"),
        };
        let distance = |s: &Surface<f64>, p: Point3<f64>| match *s {
            Surface::Plane { frame } => (p - frame.origin()).dot(frame.axis()).abs(),
            Surface::Cylinder { frame, radius } => {
                ((p - frame.origin()).cross(frame.axis()).norm() - radius.get()).abs()
            }
            ref other => panic!("no row reads {other:?}"),
        };
        let read = |curve: &EdgeCurve<f64>, face: &Surface<f64>| {
            let (t0, t1) = curve.params();
            let at = |t: f64| Interval::from_bounds(t, t);
            let arc = (
                geom_core::scalar_map::Reads::read_brackets(curve.carrier()),
                (at(t0), at(t1)),
            );
            let off = Vec3::new(at(0.0), at(0.3 * eps), at(0.0));
            let ends = [t0, t1].map(|t| Some(arc.0.eval(at(t)) + off));
            super::EdgeErrors::of(curve, &arc, face, ends, band())
        };
        for (what, curve, faces) in &edges {
            let straight = matches!(curve.carrier(), Curve3::Line(_));
            let (t0, t1) = curve.params();
            for (face, h) in faces
                .iter()
                .flat_map(|f| [-0.9, 0.0, 0.4, 0.9, 1.5, 30.0].map(|h| (f, h)))
            {
                let face = moved(face, h * eps);
                let got = read(curve, &face);
                if h > 1.0 {
                    assert_eq!(
                        (got.along, got.at_ends),
                        (StopError::Band, StopError::Band),
                        "{what}, {h}ε off its face"
                    );
                    continue;
                }
                let sampled = (0..=1000_u32)
                    .map(|i| {
                        distance(
                            &face,
                            curve.carrier().eval(t0 + (t1 - t0) * f64::from(i) / 1000.0),
                        )
                    })
                    .fold(0.0, f64::max);
                assert!(
                    (sampled - h.abs() * eps).abs() < 0.01 * eps,
                    "{what}: the face stands {h}ε off, sampled {sampled:e}"
                );
                let ends = (1.29 * eps, 1.31 * eps);
                let along = if straight {
                    ends
                } else {
                    (sampled.max(eps), 1.01 * eps)
                };
                assert!(
                    certified_in(got.along, along) && certified_in(got.at_ends, ends),
                    "{what}, {h}ε off its face: {got:?}"
                );
            }
        }
        let (domed, top) = crate::test_support_fixtures::domed_cube();
        let (arcs, vertices) = errors(&domed, top);
        assert!(
            arcs.iter().chain(&vertices).all(|e| *e == StopError::Band),
            "a spline face's stops read the band: {arcs:?} {vertices:?}"
        );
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
                geom_core::UnitVec3::squared(l.dir.get() + (off[1] - off[0])),
            ),
            other => panic!("a line: {other:?}"),
        };
        let description = curve.restated_description();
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
    /// `1.4ε`. At
    /// `1e17 ε` out, where the rounding is wider than ε, the stops read the
    /// band.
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
        for (steps, reads) in [(0.0, true), (1e11, true), (1e13, true), (1e17, false)] {
            let out = steps * eps;
            let moved = turned(&still, out);
            let (arcs, vertices) = errors(&moved, face);
            assert!(
                arcs.iter().chain(&vertices).all(|e| if reads {
                    certified_in(*e, (eps, 1.1 * eps))
                } else {
                    *e == StopError::Band
                }),
                "{out} out: {arcs:?} {vertices:?}"
            );
            if !reads {
                continue;
            }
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
            carrier: geom::Curve3::circle(
                Point3::new(off / 2.0, 0.0, 0.0),
                circle.axis(),
                geom_core::Size::fixture(r - off / 2.0),
                circle.frame().u_ref(),
            ),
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
                carrier: carrier.clone(),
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
        let at = |t: f64| Interval::from_bounds(t, t);
        let arc = (
            geom_core::scalar_map::Reads::read_brackets(curve.carrier()),
            (at(t0), at(t1)),
        );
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
            let (t0, t1) = curve.params();
            let at = |t: f64| Interval::from_bounds(t, t);
            let arc = (
                geom_core::scalar_map::Reads::read_brackets(curve.carrier()),
                (at(t0), at(t1)),
            );
            let ends = [t0, t1].map(|t| Some(arc.0.eval(at(t))));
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

/// Reviewer probe (PR 9992): the derived error against the sampled true
/// distance, over curve kinds, surface kinds and small perturbations.
#[cfg(test)]
#[allow(clippy::all, clippy::pedantic, clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::disallowed_methods)]
mod review_probe {
    use geom::{Curve3, Frame, Surface};
    use geom_core::{Band, Interval, Point3, Tol, Vec3};

    fn tol() -> Tol {
        Tol::witness()
    }
    fn band() -> Band {
        Band::linear(tol()).unwrap()
    }
    struct Rng(u64);
    impl Rng {
        fn unit(&mut self) -> f64 {
            self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            ((self.0 >> 11) as f64) / ((1u64 << 53) as f64)
        }
        fn sym(&mut self) -> f64 {
            2.0 * self.unit() - 1.0
        }
        fn vec(&mut self) -> Vec3<f64> {
            Vec3::new(self.sym(), self.sym(), self.sym())
        }
    }
    #[derive(Clone, Copy, Debug)]
    enum Kind {
        Plane,
        Cyl(f64),
        Sphere(f64),
        Cone(f64),
        Torus(f64, f64),
    }
    fn build(kind: Kind, o: Point3<f64>, a: Vec3<f64>, u: Vec3<f64>, dr: f64) -> Surface<f64> {
        let a = a * (1.0 / a.norm());
        let u = u - a * u.dot(a);
        let u = u * (1.0 / u.norm());
        let frame = Frame::new(o, a, u);
        match kind {
            Kind::Plane => Surface::Plane { frame },
            Kind::Cyl(r) => Surface::Cylinder { frame, radius: geom::Radius::fixture(r + dr, tol()) },
            Kind::Sphere(r) => Surface::Sphere { frame, radius: geom::Radius::fixture(r + dr, tol()) },
            Kind::Cone(al) => Surface::Cone { frame, half_angle: geom::HalfAngle::fixture(al + dr) },
            Kind::Torus(big, r) => Surface::Torus { frame, ring: geom::RingTorus::fixture(big, r + dr, tol()) },
        }
    }
    /// A point's distance from the surface (a cone: its `v > 0` nappe if
    /// `nappe`, else the double cone).
    fn distance(s: &Surface<f64>, p: Point3<f64>, nappe: bool) -> f64 {
        match *s {
            Surface::Plane { frame } => (p - frame.origin()).dot(frame.axis()).abs(),
            Surface::Cylinder { frame, radius } => ((p - frame.origin()).cross(frame.axis()).norm() - radius.get()).abs(),
            Surface::Sphere { frame, radius } => ((p - frame.origin()).norm() - radius.get()).abs(),
            Surface::Cone { frame, half_angle } => {
                let d = p - frame.origin();
                let z = d.dot(frame.axis());
                let rho = d.cross(frame.axis()).norm();
                let al: f64 = half_angle.get();
                let z = if nappe { z } else { z.abs() };
                let along = rho * al.sin() + z * al.cos();
                if along <= 0.0 { d.norm() } else { (rho * al.cos() - z * al.sin()).abs() }
            }
            Surface::Torus { frame, ring } => {
                let d = p - frame.origin();
                let z = d.dot(frame.axis());
                let rho = d.cross(frame.axis()).norm();
                (((rho - ring.major().get()).powi(2) + z * z).sqrt() - ring.minor().get()).abs()
            }
            _ => unreachable!(),
        }
    }
    fn derived(c: &Curve3<f64>, (t0, t1): (f64, f64), s: &Surface<f64>) -> (Option<f64>, f64) {
        let at = |t: f64| Interval::from_bounds(t, t);
        let arc = (geom_core::scalar_map::Reads::read_brackets(c), (at(t0), at(t1)));
        let lifted = geom_core::scalar_map::Reads::read_brackets(s);
        let t = std::time::Instant::now();
        let got = super::EdgeErrors::derived(&arc, &lifted, band());
        (got, t.elapsed().as_secs_f64())
    }
    fn sampled(c: &Curve3<f64>, (t0, t1): (f64, f64), s: &Surface<f64>, nappe: bool) -> f64 {
        (0..=4000_u32)
            .map(|i| distance(s, c.eval(t0 + (t1 - t0) * f64::from(i) / 4000.0), nappe))
            .fold(0.0, f64::max)
    }
    fn line(a: [f64; 3], b: [f64; 3]) -> (Curve3<f64>, f64) {
        let (l, len) = geom::Line::chord(Point3::new(a[0], a[1], a[2]), Point3::new(b[0], b[1], b[2]));
        (Curve3::Line(l), len)
    }
    fn spline(n: usize, f: impl Fn(f64) -> Point3<f64>) -> (Curve3<f64>, (f64, f64)) {
        let pts: Vec<_> = (0..=n).map(|i| f(i as f64 / n as f64)).collect();
        let net = geom::NurbsCurve3::interpolate(&pts, 3).unwrap();
        let d = net.domain();
        (Curve3::Nurbs(std::sync::Arc::new(net)), d)
    }

    type Case = (&'static str, Curve3<f64>, (f64, f64), Kind, bool);

    fn cases() -> Vec<Case> {
        let (x, y, z) = (Vec3::<f64>::unit_x(), Vec3::<f64>::unit_y(), Vec3::<f64>::unit_z());
        let o = Point3::<f64>::origin();
        let size = |r: f64| geom_core::Size::fixture(r);
        let circ = |c: Point3<f64>, r: f64| Curve3::circle(c, z, size(r), x);
        let tau = core::f64::consts::TAU;
        let mut v: Vec<Case> = Vec::new();
        let (l, len) = line([0.0; 3], [1.0, 0.0, 0.0]);
        v.push(("line/plane", l.clone(), (0.0, len), Kind::Plane, false));
        v.push(("long line/plane", l, (-50.0, 50.0), Kind::Plane, false));
        let (l, len) = line([1.0, 0.0, 0.0], [1.0, 0.0, 1.0]);
        v.push(("ruling/cyl", l, (0.0, len), Kind::Cyl(1.0), false));
        let al = 0.5_f64;
        let (l, _) = line([0.0; 3], [al.sin(), 0.0, al.cos()]);
        v.push(("ruling/cone", l.clone(), (0.5, 1.5), Kind::Cone(al), true));
        v.push(("ruling from apex/cone", l.clone(), (0.0, 1.0), Kind::Cone(al), true));
        v.push(("ruling near apex/cone", l.clone(), (1e-7, 1e-3), Kind::Cone(al), true));
        v.push(("ruling through apex/cone", l, (-1.0, 1.0), Kind::Cone(al), false));
        for (name, span) in [("arc", (0.2, 1.7)), ("wrapping arc", (5.5, 7.5)), ("full", (0.0, tau)), ("short arc", (1.0, 1.001)), ("negative arc", (-7.0, -5.5))] {
            let _ = name;
            v.push(("circle/plane", circ(o, 1.0), span, Kind::Plane, false));
            v.push(("circle/cyl", circ(Point3::new(0.0, 0.0, 0.3), 1.0), span, Kind::Cyl(1.0), false));
            v.push(("great circle/sphere", circ(o, 1.0), span, Kind::Sphere(1.0), false));
            v.push(("small circle/sphere", circ(Point3::new(0.0, 0.0, 0.6), 0.8), span, Kind::Sphere(1.0), false));
            v.push(("polar cap circle/sphere", circ(Point3::new(0.0, 0.0, (1.0f64 - 1e-8).sqrt()), 1e-4), span, Kind::Sphere(1.0), false));
            v.push(("circle/cone", circ(Point3::new(0.0, 0.0, 1.0), al.tan()), span, Kind::Cone(al), true));
            v.push(("outer equator/torus", circ(o, 4.0), span, Kind::Torus(3.0, 1.0), false));
            v.push(("inner equator/torus", circ(o, 2.0), span, Kind::Torus(3.0, 1.0), false));
            v.push(("top circle/torus", circ(Point3::new(0.0, 0.0, 1.0), 3.0), span, Kind::Torus(3.0, 1.0), false));
            v.push(("meridian/torus", Curve3::circle(Point3::new(3.0, 0.0, 0.0), y, size(1.0), x), span, Kind::Torus(3.0, 1.0), false));
            // A meridian great circle through both poles of a sphere.
            v.push(("meridian/sphere", Curve3::circle(o, y, size(1.0), x), span, Kind::Sphere(1.0), false));
            let th = 0.4_f64;
            let e = Curve3::ellipse(o, Vec3::new(-th.sin(), 0.0, th.cos()), size(1.0 / th.cos()), size(1.0), Vec3::new(th.cos(), 0.0, th.sin())).unwrap();
            v.push(("ellipse/cyl", e.clone(), span, Kind::Cyl(1.0), false));
            v.push(("ellipse/plane", Curve3::ellipse(o, z, size(2.0), size(1.0), x).unwrap(), span, Kind::Plane, false));
            let (m, k) = (al.tan(), 0.3_f64);
            let q = 1.0 - m * m * k * k;
            let xc = m * m * k / q;
            let b2 = m * m + q * xc * xc;
            let nrm = (1.0 + k * k).sqrt();
            let e = Curve3::ellipse(Point3::new(xc, 0.0, 1.0 + k * xc), Vec3::new(-k, 0.0, 1.0), size((b2 / q).sqrt() * nrm), size(b2.sqrt()), Vec3::new(1.0, 0.0, k)).unwrap();
            v.push(("ellipse/cone", e, span, Kind::Cone(al), true));
        }
        v
    }

    /// Each case's surface perturbed at scales of ε; a derived error under
    /// the sampled distance is a violation.
    #[test]
    fn derived_error_bounds_the_sampled_distance() {
        let eps = band().zero();
        let (x, z) = (Vec3::<f64>::unit_x(), Vec3::<f64>::unit_z());
        let o = Point3::<f64>::origin();
        let mut rng = Rng(0x9e3779b97f4a7c15);
        let mut violations = Vec::new();
        let mut tally: std::collections::BTreeMap<(&str, u32), (u32, u32, f64, f64)> = Default::default();
        for (name, curve, span, kind, nappe) in cases() {
            // The unperturbed pair is on the surface.
            let s0 = build(kind, o, z, x, 0.0);
            let d0 = sampled(&curve, span, &s0, nappe);
            assert!(d0 < 1e-12, "{name} {span:?}: the fixture stands {d0:e} off");
            for (si, scale) in [0.0, 0.3, 0.8, 0.98, 1.02, 1.3, 2.0, 5.0, 9.5, 12.0].into_iter().enumerate() {
                for mode in 0..6 {
                    let s = scale * eps;
                    let (shift, tilt, dr) = match mode {
                        0 => (Vec3::new(0.0, 0.0, s), Vec3::new(0.0, 0.0, 0.0), 0.0),
                        1 => (Vec3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 0.0, 0.0), s),
                        2 => (Vec3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 0.0, 0.0), -s),
                        3 => (rng.vec() * s, Vec3::new(0.0, 0.0, 0.0), 0.0),
                        4 => (Vec3::new(0.0, 0.0, 0.0), rng.vec() * s, 0.0),
                        _ => (rng.vec() * s, rng.vec() * s, rng.sym() * s),
                    };
                    let surface = build(kind, o + shift, z + tilt, x, dr);
                    let d = sampled(&curve, span, &surface, nappe);
                    let (got, secs) = derived(&curve, span, &surface);
                    let slot = tally.entry((name, si as u32)).or_insert((0, 0, 0.0, 0.0));
                    slot.3 = slot.3.max(secs);
                    match got {
                        Some(m) => {
                            slot.0 += 1;
                            slot.2 = slot.2.max(d / m);
                            if d > m * (1.0 + 1e-7) {
                                violations.push(format!("{name} {span:?} scale {scale} mode {mode}: error {m:e} under distance {d:e}"));
                            }
                        }
                        None => slot.1 += 1,
                    }
                }
            }
        }
        for ((name, si), (some, none, ratio, secs)) in &tally {
            eprintln!("TALLY {name} scale#{si}: certified {some} band {none} worst d/m {ratio:.4} slowest {secs:.4}s");
        }
        for v in &violations {
            eprintln!("VIOLATION {v}");
        }
        assert!(violations.is_empty(), "{} violations", violations.len());
    }

    /// A short chord of a curved surface: its ends on it, its middle a
    /// sag inside. A line edge drawn on a sphere, a cylinder, a torus.
    #[test]
    fn a_chord_sagging_inside_a_curved_face() {
        let eps = band().zero();
        let (x, z) = (Vec3::<f64>::unit_x(), Vec3::<f64>::unit_z());
        let o = Point3::<f64>::origin();
        let mut bad = Vec::new();
        for (kind, r) in [(Kind::Sphere(1.0), 1.0), (Kind::Cyl(1.0), 1.0), (Kind::Torus(3.0, 1.0), 4.0), (Kind::Cone(0.5), 0.5f64.tan())] {
            let surface = build(kind, o, z, x, 0.0);
            let zc = if matches!(kind, Kind::Cone(_)) { 1.0 } else { 0.0 };
            for sag in [0.3, 0.9, 1.1, 1.5, 3.0, 8.0, 15.0] {
                for (a, b) in [(1.0, 1.0), (1.0, 0.2), (0.37, 1.0), (0.05, 1.0), (1.0, 0.0)] {
                    let half = (2.0 * r * sag * eps).sqrt();
                    let (l, len) = line([r - sag * eps, -a * half, zc], [r - sag * eps, b * half, zc]);
                    let d = sampled(&l, (0.0, len), &surface, true);
                    let (got, _) = derived(&l, (0.0, len), &surface);
                    eprintln!("CHORD {kind:?} sag {sag} ({a},{b}): sampled {:.4}ε derived {:?}", d / eps, got.map(|m| m / eps));
                    if let Some(m) = got {
                        if d > m * (1.0 + 1e-7) {
                            bad.push(format!("{kind:?} sag {sag} ({a},{b}): error {m:e} under {d:e}"));
                        }
                    }
                }
            }
        }
        assert!(bad.is_empty(), "{bad:#?}");
    }

    /// Fitted splines on curved faces, and what a reading costs.
    #[test]
    fn a_fitted_spline_on_a_curved_face() {
        let eps = band().zero();
        let (x, z) = (Vec3::<f64>::unit_x(), Vec3::<f64>::unit_z());
        let o = Point3::<f64>::origin();
        let mut bad = Vec::new();
        for n in [24usize, 40, 56, 80, 160] {
            let rows: Vec<(&str, Kind, Box<dyn Fn(f64) -> Point3<f64>>)> = vec![
                ("helix/cyl", Kind::Cyl(1.0), Box::new(|t| Point3::new(t.cos(), t.sin(), 0.5 * t))),
                ("loxodrome/sphere", Kind::Sphere(1.0), Box::new(|t| { let v = 0.2 + 0.6 * t; Point3::new(v.cos() * t.cos(), v.cos() * t.sin(), v.sin()) })),
                ("to the pole/sphere", Kind::Sphere(1.0), Box::new(|t| { let v = core::f64::consts::FRAC_PI_2 * (0.4 + 0.6 * t); Point3::new(v.cos() * (2.0 * t).cos(), v.cos() * (2.0 * t).sin(), v.sin()) })),
                ("spiral/cone", Kind::Cone(0.5), Box::new(|t| { let h = 0.5 + t; let r = h * 0.5f64.tan(); Point3::new(r * t.cos(), r * t.sin(), h) })),
                ("winding/torus", Kind::Torus(3.0, 1.0), Box::new(|t| { let rho = 3.0 + (2.0 * t).cos(); Point3::new(rho * t.cos(), rho * t.sin(), (2.0 * t).sin()) })),
                ("inner winding/torus", Kind::Torus(3.0, 1.0), Box::new(|t| { let w = 2.6 + t; let rho = 3.0 + w.cos(); Point3::new(rho * t.cos(), rho * t.sin(), w.sin()) })),
                ("wave/plane", Kind::Plane, Box::new(|t| Point3::new(t, (3.0 * t).sin(), 0.0))),
            ];
            for (name, kind, f) in rows {
                let (c, span) = spline(n, f);
                let surface = build(kind, o, z, x, 0.0);
                let d = sampled(&c, span, &surface, true);
                let (got, secs) = derived(&c, span, &surface);
                eprintln!("SPLINE {name} n={n}: sampled {:.4}ε derived {:?} in {secs:.3}s", d / eps, got.map(|m| m / eps));
                if let Some(m) = got {
                    if d > m * (1.0 + 1e-7) {
                        bad.push(format!("{name} n={n}: error {m:e} under {d:e}"));
                    }
                }
            }
        }
        assert!(bad.is_empty(), "{bad:#?}");
    }
}

/// Reviewer probe (PR 9992): cells beside every edge of fixture bodies,
/// against the side read well past the band.
#[cfg(test)]
#[allow(clippy::all, clippy::pedantic, clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::disallowed_methods)]
mod review_verdicts {
    use super::{BoundaryMember, CellRegion, cell_region};
    use crate::{Body, FaceKey};
    use geom::Surface;
    use geom_core::{Band, Point3, Tol, Vec3};

    fn tol() -> Tol {
        Tol::witness()
    }
    fn band() -> Band {
        Band::linear(tol()).unwrap()
    }
    fn uv(s: &Surface<f64>, p: Point3<f64>) -> Option<(f64, f64)> {
        let got = match *s {
            Surface::Plane { frame } => {
                let d = p - frame.origin();
                (d.dot(frame.u_ref()), d.dot(frame.v_ref()))
            }
            Surface::Cylinder { frame, .. } => {
                let d = p - frame.origin();
                (d.dot(frame.v_ref()).atan2(d.dot(frame.u_ref())), d.dot(frame.axis()))
            }
            Surface::Sphere { frame, .. } => {
                let d = p - frame.origin();
                let z = d.dot(frame.axis());
                let rho = (d.dot(frame.u_ref()).powi(2) + d.dot(frame.v_ref()).powi(2)).sqrt();
                (d.dot(frame.v_ref()).atan2(d.dot(frame.u_ref())), z.atan2(rho))
            }
            Surface::Cone { frame, half_angle } => {
                let d = p - frame.origin();
                let al: f64 = half_angle.get();
                (d.dot(frame.v_ref()).atan2(d.dot(frame.u_ref())), d.dot(frame.axis()) / al.cos())
            }
            _ => return None,
        };
        // Only where the chart round-trips near the point.
        ((s.eval_at(got.0, got.1) - p).norm() < 1e-7).then_some(got)
    }

    fn sweep(name: &str, body: &Body<f64>, out: &mut Vec<String>, bad: &mut Vec<String>) {
        let eps = band().zero();
        let faces: Vec<FaceKey> = body.faces().map(|(k, _)| k).collect();
        for (fi, face) in faces.into_iter().enumerate() {
            let f = body.face(face).unwrap();
            let Ok(surface) = f.surface() else { continue };
            let surface = surface.clone();
            let mut edges = Vec::new();
            for member in f.boundary() {
                if let BoundaryMember::Edge { edge: e, .. } = member {
                    if let Some(curve) = e.certified() {
                        edges.push((curve.carrier().clone(), curve.params(), curve.certificate().locus().is_some(), format!("{:?}", curve.description()).chars().take(14).collect::<String>()));
                    }
                }
            }
            for (ei, (carrier, (t0, t1), locus, desc)) in edges.iter().enumerate() {
                for frac in [0.13, 0.5, 0.81] {
                    let t = t0 + (t1 - t0) * frac;
                    let p = carrier.eval(t);
                    let dt = (t1 - t0) * 1e-6;
                    let tan = carrier.eval(t + dt) - carrier.eval(t - dt);
                    let Some((u, v)) = uv(&surface, p) else { continue };
                    let n = (surface.eval_at(u + 1e-6, v) - surface.eval_at(u - 1e-6, v))
                        .cross(surface.eval_at(u, v + 1e-6) - surface.eval_at(u, v - 1e-6));
                    let d = n.cross(tan);
                    if !(d.norm() > 0.0) {
                        continue;
                    }
                    let d: Vec3<f64> = d * (1.0 / d.norm());
                    let at = |k: f64| {
                        let (qu, qv) = uv(&surface, p + d * (k * eps))?;
                        let h = 5e-14;
                        Some(cell_region(body, face, (qu - h, qu + h), (qv - h, qv + h), band()))
                    };
                    for sign in [-1.0, 1.0] {
                        let Some(far) = at(sign * 40.0) else { continue };
                        for k in [0.5, 1.5, 3.0, 6.0] {
                            let Some(got) = at(sign * k) else { continue };
                            out.push(format!(
                                "{name} face{fi} {:?} edge{ei} {:?} locus={locus} {desc} frac {frac} {}{k}ε: {got:?} (far {far:?})",
                                surface.kind(), carrier.kind(), if sign > 0.0 { '+' } else { '-' }
                            ));
                            if got != CellRegion::Undecided && far != CellRegion::Undecided && got != far {
                                bad.push(out.last().unwrap().clone());
                            }
                            if k < 1.0 && got != CellRegion::Undecided {
                                bad.push(format!("WITHIN THE ERROR {}", out.last().unwrap()));
                            }
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn cells_beside_every_edge() {
        use crate::test_support_fixtures as fx;
        let mut out = Vec::new();
        let mut bad = Vec::new();
        let bodies: Vec<(&str, Body<f64>)> = vec![
            ("scaffold cube", fx::geometric_cube::<f64>(tol()).body),
            ("drum", fx::seamless_drum::<f64>(1.0, 2.0, tol())),
            ("holed block", fx::holed_block::<f64>(4.0, &[1.0, 3.0], tol())),
            ("sphere cap", fx::sphere_cap(0.3, tol()).0),
            ("cone cap", fx::cone_cap(0.5, 1.0, tol()).0),
            ("oblique rim", fx::oblique_rim_wall(0.3).0),
            ("half disc off", fx::half_disc_cap(0.3 * band().zero(), tol()).0),
            ("spiric cap", fx::spiric_cap(3.0, 1.0, 1.0, (0.2, 1.2), tol()).0),
            ("domed cube", fx::domed_cube().0),
            ("bezier sheet", fx::bezier_arc_sheet(1.0, 0.5, tol()).0),
            ("two cubes spline", fx::two_cubes_on_one_spline_edge(tol()).0),
        ];
        for (name, body) in &bodies {
            sweep(name, body, &mut out, &mut bad);
        }
        for line in &out {
            eprintln!("CELL {line}");
        }
        for line in &bad {
            eprintln!("BAD {line}");
        }
        assert!(bad.is_empty(), "{} wrong", bad.len());
    }
}
