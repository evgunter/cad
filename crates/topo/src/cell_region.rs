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
//! ([`near_is_free`], then [`witness`]): every carrier point within a reach of a
//! piece (an edge's carrier over a span, or a point), the piece lying
//! within that reach of the carrier ([`Near`]). It takes the same two
//! steps, the set's cover in place of a ball: each stop is cleared by
//! the piece's own distance to it from below, less the reach, and one
//! station says on which side the set lies.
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
use geom_core::{Band, CertifiedBounds, Decide, Margin, Point3, Sign, Vec3};

use crate::Body;
use crate::clearance::{longest_between, piece_farthest_from_carrier, piece_off_plane};
use crate::contain::{CurvedPlacement, FaceContainment, contfp, curved_face_placement};
use crate::containment::held_arc_floor;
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
pub(crate) fn witness<T: geom_brep::ScalarLanes + CertifiedBounds>(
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
/// cone. A cone's door reads which nappe the centre is on, by the sign of
/// its height over the apex, and refuses where that height is within the
/// band returned. The centre lies on the carrier, so past any rounding that
/// sign is the nappe, and the band's bottom is half an edge's certified
/// error, never under half the `ε` it was certified at. An edge's nappe is
/// read past the band's top, no less than the edge's own distance from the
/// carrier. So the apex is not asked to be far:
/// - a cell and a set about a piece hold no point within `band` of it
///   ([`clear_of_singular`], [`cuts_in_one_piece`]), though on a flat cone
///   the centre's height may be;
/// - a path's station ([`path_on_face`]) may be as near the apex as the
///   apex's own error as a stop. The door reads a point against the face's
///   vertices first, and the apex is one wherever the face holds it (tier
///   3's `ChartSingularityNotAVertex`). So a station within the band
///   returned of it is read on the trim, or refused, and never on a side.
///
/// The other carriers are [`placed_at_the_band`].
pub(crate) fn placement_band<T: geom_core::Real>(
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

    /// Is the edge decided clear of the ball?
    pub(crate) fn clear_of_edge(self, edge: &RunEdge<Interval>, band: Band) -> bool {
        held_arc_floor(edge, self.centre)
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
    let mut edges: Vec<Option<(Option<RunEdge<Interval>>, StopError)>> = Vec::new();
    for member in f.boundary() {
        let BoundaryMember::Edge { edge: e, .. } = member else {
            edges.push(None);
            continue;
        };
        let (start, end) = crate::query::edge_ends(body, e.key());
        // Null scaffolding has no carrier: its locus is its vertex.
        let arc = e.certified().map(|curve| {
            let (t0, t1) = curve.params();
            RunEdge::new(
                geom_core::scalar_map::Reads::read_brackets(curve.carrier()).with_span_memo(),
                (Interval::from_certified(t0), Interval::from_certified(t1)),
            )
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
            *held = held.worst(errors.at_ends);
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
///   ([`crate::containment::held_arc_floor`] reads the same), so the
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

/// The greatest magnitude `x` encloses, where it is certified and
/// bounded: a certified bracket holds no NaN, and may be unbounded.
fn magnitude(x: Interval) -> Option<f64> {
    geom_core::CertifiedEnclosure::certified_bracket(x)
        .map(|(lo, hi)| hi.max(-lo))
        .filter(|hi| hi.is_finite())
}

/// **How far a certificate lets its carrier lie from what it certifies**,
/// in metres: the greater of what its schedule measured
/// (`Certificate::max_residual`) and what its limbs left
/// (`Certificate::limb_sup`). `None` where either is not finite, which
/// bounds nothing.
///
/// [`EdgeErrors::of`] reads it on an edge with a locus certificate, an
/// `Intersection` of two analytic surfaces, on which no limb that records
/// a bound runs today; it reads both numbers, so an edge kind that comes
/// to carry both is not read at the smaller.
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

    /// **The errors of an edge that carries a locus certificate**, an
    /// `Intersection`'s between analytic surfaces; every other edge reads
    /// the band. The bound between the carrier and the face's is read off
    /// the certificate where the edge and the face are its support, value
    /// for value ([`geom_brep::LocusCertificate::reads`]), and derived on
    /// the two as they are stored where they are not ([`Self::derived`];
    /// `[topology.tiers]`): on a moved body, whose certificate keeps the
    /// support it had, and at `Sym` and the probe, where no two values are
    /// the same. Both bound the distance ([`geom_brep::distance_within`]).
    ///
    /// The ends add how far the vertices lie from them: the certificate's
    /// `max_residual` and `limb_sup`, or on a derived edge the measured
    /// distances. `arc` is `curve` lifted, and `ends` its vertices in
    /// `he_plus`-forward order ([`crate::query::edge_ends`]), the order the
    /// edge's certification pins its parameters in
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
        let Some(locus) = certificate.locus() else {
            return Self::BAND;
        };
        let lifted = geom_core::scalar_map::Reads::read_brackets(surface);
        let [s1, s2] = locus.pair();
        let own = [[surface, s2], [s1, surface]]
            .into_iter()
            .any(|pair| locus.reads(curve.carrier(), curve.params(), pair, band));
        let (miss, pin) = if own {
            (
                geom_brep::distance_within(&lifted, locus.decided_miss()),
                certified_error(certificate),
            )
        } else {
            let (carrier, (t0, t1)) = (arc.carrier(), arc.span());
            let pin = [t0, t1]
                .into_iter()
                .zip(ends)
                .map(|(t, end)| magnitude((carrier.eval(t) - end?).norm()))
                .try_fold(0.0_f64, |worst, off| off.map(|off| worst.max(off)));
            (Self::derived(arc, &lifted, band), pin)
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
        arc: &RunEdge<Interval>,
        surface: &geom::Surface<Interval>,
        band: Band,
    ) -> Option<f64> {
        let (read, _) = geom_core::k_stats::detached(|| {
            geom_brep::edge_operand(arc.carrier(), arc.span(), surface, band)
        });
        match read {
            Ok(geom_brep::BandReading::Within { .. }) => {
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
        BoundaryStop::Arc(arc, error) => held_arc_floor(arc, station).is_some_and(|floor| {
            floor.clears_as(ARC_ROWS, |row, d| {
                stop_clear(row, d, ball.reach, *error, band)
            })
        }),
        BoundaryStop::Unreadable => false,
    })
}

/// A stop read against a set of the carrier about a piece
/// ([`clears_every_stop`]): metres from the piece to the stop, from
/// below, less the set's reach. The distance is the stop's own, or first one
/// the caller holds of the whole trim ([`Reach::apart`]): a margin recorded
/// here for that one is no single stop's, and is the lesser.
const CELL_REGION_NEAR: &str = "cell_region_near_gap";

/// A cone's apex plane, through the apex square to the axis, read against
/// a piece ([`cuts_in_one_piece`]): metres from the piece to the plane,
/// from below, less the set's reach.
const CELL_REGION_APEX_PLANE: &str = "cell_region_apex_plane_gap";

/// **The cuts a stop's near run may spend** ([`clears_every_stop`]): each
/// stop's distance to the piece is refined until its low end clears the
/// stop or these are spent, and the first stop that does not clear ends the
/// step. So a set costs its face at most this many cuts per stop, beside a
/// part's `1.5 · RUN_CUTS` (`injective::near_run`). Most stops that clear do
/// so at their first reading, with no cut; the budget is for a
/// pair whose first low end is loose. No row varies it: 64 is a
/// sixty-fourth of `RUN_CUTS`, a share a face of a few dozen stops
/// spends without passing the part's own.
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
        let decided = length
            .structure_bracket()
            .is_some_and(|(lo, hi)| lo > 0.5 * hi);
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

    /// The length of a [`Self::chord`], from below; zero of a point.
    fn length_floor(&self) -> f64 {
        match self {
            Self::Span(edge) => {
                let (t0, t1) = edge.span();
                geom_core::CertifiedEnclosure::certified_bracket(t1 - t0).map_or(0.0, |(lo, _)| lo)
            }
            Self::Point(_) => 0.0,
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
}

/// **A connected set of a face's carrier, read about a piece**: every
/// point of the carrier within `reach.within` metres of `piece`.
///
/// **Premise: every point of the piece lies within `within` of the
/// carrier, and its ball of radius `within` cuts the carrier in one
/// piece** ([`cuts_in_one_piece`]). Then the cuts, moving continuously
/// along the connected piece, make one connected set. A piece that
/// leaves the carrier by more than `within` has points whose ball cuts
/// nothing, and the set can fall into parts on both sides of the trim.
/// [`near_is_free`] checks both halves, the first from above
/// ([`piece_farthest_from_carrier`]), and answers no where either is
/// not shown.
#[derive(Clone, Debug)]
pub(crate) struct Near {
    pub(crate) piece: NearPiece,
    pub(crate) reach: Reach,
}

/// **How far a set read about a piece reaches, and how far the trim is
/// known to stand from that piece** ([`clears_every_stop`]), both in metres.
/// The two are of ONE piece: a distance known of some other piece (an edge,
/// where the set is read about its projection) bounds nothing here.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Reach {
    /// Every point of the set lies this near the piece.
    pub(crate) within: f64,
    /// A distance from the piece to every stop of the trim, from below,
    /// that the caller already holds: zero where it holds none.
    pub(crate) apart: f64,
    /// Whether a stop that `apart` does not clear is read by a near run of
    /// its own. Without it a set is cleared for the price of a comparison.
    pub(crate) runs: bool,
}

impl Reach {
    /// A set within `within` of its piece, nothing known of the trim.
    pub(crate) fn of(within: f64) -> Self {
        Self {
            within,
            apart: 0.0,
            runs: true,
        }
    }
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
///   Asked of a carrier with a reach above zero
///   (`geom_brep::curve_face::carrier_distance::reach`): a radius not shown
///   to be one is not read.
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
pub(crate) fn cuts_in_one_piece(
    surface: &Surface<Interval>,
    piece: &NearPiece,
    within: f64,
    band: Band,
) -> bool {
    use geom::SurfaceKind;
    use geom_brep::curve_face::carrier_distance::{MedialDistance, reach};
    match surface.kind() {
        SurfaceKind::Plane | SurfaceKind::Cylinder | SurfaceKind::Sphere | SurfaceKind::Torus => {
            match reach(surface) {
                Some(MedialDistance::Unbounded) => true,
                Some(MedialDistance::Bounded(r)) => {
                    geom_core::CertifiedEnclosure::certified_bracket(r)
                        .is_some_and(|(low, _)| low > 0.0)
                }
                None => false,
            }
        }
        SurfaceKind::Cone => {
            let radius = Interval::from_bounds(within, within);
            surface
                .frame()
                .and_then(|frame| piece_off_plane((frame.origin(), frame.axis_unit()), piece))
                .is_some_and(|height| clear_at_band(CELL_REGION_APEX_PLANE, height, radius, band))
        }
        SurfaceKind::Spindle | SurfaceKind::Nurbs | SurfaceKind::Approx => false,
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
/// `false` where the piece is not shown within the set's reach of the
/// carrier, where the carrier is not shown cut in one piece at that reach
/// ([`cuts_in_one_piece`]), and where a stop does not clear.
pub(crate) fn near_is_free(
    (surface, boundary): (&Surface<Interval>, &[BoundaryStop]),
    near: &Near,
    band: Band,
) -> bool {
    let within = near.reach.within;
    piece_farthest_from_carrier(surface, &near.piece).is_some_and(|off| off <= within)
        && cuts_in_one_piece(surface, &near.piece, within, band)
        && clears_every_stop(&near.piece, boundary, near.reach, band)
}

/// **Whether every stop of a face's trim is farther than `reach.within` from
/// a piece, past the stop's error**: then no point that near the
/// piece is a point of the trim, and a connected set of the face's carrier
/// all that near it lies on one side of the trim, so one station of the set
/// places it ([`witness`]). What makes the caller's set connected,
/// and within that reach, is the caller's ([`near_is_free`]).
///
/// A stop that `reach.apart` clears is not read again, and one that it does
/// not is read only where `reach.runs`. An edge with the face on both its
/// sides (a seam, a slit's edge, a strut) changes no side and is no stop; its
/// end vertices are stops all the same ([`lift_boundary`]).
///
/// **No row tells a vertex's stop left out**, for a set crosses the trim
/// only over an edge, whose own stop holds its ends. A vertex is read for its
/// error, which may be the greater, and first of all as what most often
/// lies in a set that does not clear.
pub(crate) fn clears_every_stop(
    piece: &NearPiece,
    boundary: &[BoundaryStop],
    reach: Reach,
    band: Band,
) -> bool {
    if !meas::on("NEARCHECK") {
        return clears_as_mode(piece, boundary, reach, band);
    }
    let (old, _) = geom_core::k_stats::detached(|| {
        meas::FORCE.with(|f| f.set(Some(0)));
        clears_as_mode(piece, boundary, reach, band)
    });
    meas::FORCE.with(|f| f.set(Some(2)));
    let new = clears_as_mode(piece, boundary, reach, band);
    meas::FORCE.with(|f| f.set(None));
    use std::io::Write as _;
    let line = if old == new {
        format!("SAME {new}\n")
    } else {
        format!("DIFF old {old} new {new} {reach:?} {piece:?} test {:?}\n", std::thread::current().name())
    };
    let _ = std::fs::OpenOptions::new().create(true).append(true).open(std::env::var("NEARCHECK").unwrap()).unwrap().write_all(line.as_bytes());
    new
}

fn clears_as_mode(
    piece: &NearPiece,
    boundary: &[BoundaryStop],
    Reach {
        within,
        apart,
        runs,
    }: Reach,
    band: Band,
) -> bool {
    use geom_brep::{NearRun, RunPart};
    let reach = Interval::from_bounds(within, within);
    let apart = Interval::from_bounds(apart, apart);
    let clear = |target: RunPart<'_, Interval>, error: StopError| {
        // The caller's own distance first: a stop it clears is not run to.
        if stop_clear(CELL_REGION_NEAR, apart, reach, error, band) {
            return true;
        }
        if !runs {
            return false;
        }
        let t0 = std::time::Instant::now();
        let Some(mut run) = NearRun::of(piece.run_from(), &[target]) else {
            return false;
        };
        meas::add(|m| { m.runs += 1; m.start += t0.elapsed().as_secs_f64(); });
        let t0 = std::time::Instant::now();
        let _g = meas::Steps(t0);
        loop {
            if stop_clear(CELL_REGION_NEAR, run.low(), reach, error, band) {
                let far = match piece { NearPiece::Point(_) => 0.0, NearPiece::Span(e) => e.kept_cover().map_or(f64::NAN, |c| geom_core::CertifiedEnclosure::certified_bracket(c.range_about(&geom::cover::Around::Point(piece.middle())).1).map_or(f64::NAN,|b| b.1)) };
                let low = geom_core::CertifiedEnclosure::certified_bracket(run.low()).map_or(0.0, |b| b.0);
                let k = if far == 0.0 { 9 } else { ((low / far).log2().floor() + 4.0).clamp(0.0, 8.0) as usize };
                meas::add(|m| { m.hist[k] += 1; m.cuts += run.cuts(); });
                return true;
            }
            // A point of the stop found within the set's reach of the piece
            // is in the set, and no cut parts them.
            let met = run
                .high()
                .and_then(|(h, _)| geom_core::CertifiedEnclosure::certified_bracket(h))
                .is_some_and(|(_, h)| h <= within)
                || meas::mode() >= 2 && run.high().is_some_and(|(h, _)| !stop_clear(CELL_REGION_NEAR, h, reach, error, band));
            if met || run.cuts() >= NEAR_CUTS || !run.step() {
                meas::add(|m| m.failcuts += run.cuts());
                if meas::on("NEARLOG") && run.cuts() > 0 { eprintln!("FAIL met {met} cuts {} low {:?} high {:?} within {within:e} err {error:?} dt {:.4} span {:?} target {}", run.cuts(), geom_core::CertifiedEnclosure::certified_bracket(run.low()), run.high().and_then(|(h, _)| geom_core::CertifiedEnclosure::certified_bracket(h)), t0.elapsed().as_secs_f64(), match piece { NearPiece::Span(e) => format!("{:?} {}", e.span(), format!("{:?}", e.carrier()).chars().take(8).collect::<String>()), NearPiece::Point(_) => "pt".into() }, match target { RunPart::Edge(e) => format!("{:?}", e.carrier()).chars().take(8).collect::<String>(), _ => "vertex".into() }); }
                return false;
            }
        }
    };
    // A stop's vertex within the set's reach of the piece's middle is in
    // the set: read first, for it is what most sets that do not clear hold.
    let middle = piece.middle();
    let held = runs && meas::mode() >= 2 && boundary.iter().any(|stop| matches!(stop, BoundaryStop::Vertex(p, error) if !stop_clear(CELL_REGION_NEAR, (*p - middle).norm(), reach, *error, band)))
        || runs
        && boundary.iter().any(|stop| {
            matches!(stop, BoundaryStop::Vertex(p, _)
            if geom_core::CertifiedEnclosure::certified_bracket((*p - middle).norm())
                .is_some_and(|(_, far)| far <= within))
        });
    if held {
        return false;
    }
    let ball = (runs && meas::mode() >= 1).then(|| {
        let t0 = std::time::Instant::now();
        let far = match piece {
            NearPiece::Point(_) => Some(Interval::from_bounds(0.0, 0.0)),
            NearPiece::Span(edge) => edge.kept_cover().map(|c| c.range_about(&geom::cover::Around::Point(middle)).1),
        };
        meas::add(|m| m.ball += t0.elapsed().as_secs_f64());
        far.map(|far| Ball { centre: middle, reach: reach + far })
    }).flatten();
    let far_off = |stop: &BoundaryStop| ball.is_some_and(|ball| {
        let t0 = std::time::Instant::now();
        let c = clear_of_boundary(std::slice::from_ref(stop), ball, band);
        meas::add(|m| { m.balls += 1; m.dropped += u32::from(c); m.ball += t0.elapsed().as_secs_f64(); });
        c
    });
    boundary.iter().filter(|stop| !far_off(stop)).all(|stop| match stop {
        BoundaryStop::Vertex(p, error) => clear(RunPart::Vertex(*p), *error),
        BoundaryStop::Arc(edge, error) => clear(RunPart::Edge(edge), *error),
        BoundaryStop::Unreadable => false,
    })
}

pub(crate) mod meas {
    #[derive(Clone, Copy, Debug, Default)]
    pub(crate) struct M { pub(crate) runs: u32, pub(crate) cuts: u32, pub(crate) failcuts: u32, pub(crate) start: f64, pub(crate) steps: f64, pub(crate) ball: f64, pub(crate) balls: u32, pub(crate) dropped: u32, pub(crate) hist: [u32; 10], pub(crate) feet: f64, pub(crate) pieces: u32, pub(crate) trim: f64 }
    std::thread_local! { static MM: std::cell::Cell<M> = std::cell::Cell::new(M::default()); }
    pub(crate) fn add(f: impl FnOnce(&mut M)) { MM.with(|c| { let mut m = c.get(); f(&mut m); c.set(m); }) }
    pub(crate) fn take() -> M { MM.with(|c| c.replace(M::default())) }
    std::thread_local! { pub(crate) static FORCE: std::cell::Cell<Option<u32>> = const { std::cell::Cell::new(None) }; }
    pub(crate) fn mode() -> u32 { if let Some(m) = FORCE.with(std::cell::Cell::get) { return m; } static X: std::sync::OnceLock<u32> = std::sync::OnceLock::new(); *X.get_or_init(|| std::env::var("NEARMODE").ok().and_then(|v| v.parse().ok()).unwrap_or(0)) }
    pub(crate) fn on(k: &str) -> bool { std::env::var_os(k).is_some() }
    pub(crate) struct Steps(pub(crate) std::time::Instant);
    impl Drop for Steps { fn drop(&mut self) { let s = self.0.elapsed().as_secs_f64(); add(|m| m.steps += s); } }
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
    use geom_core::spline::SpanLocate as _;
    let net = surface.spline_chart()?;
    let inner = |(start, end): (Interval, Interval)| {
        Some((start.structure_bracket()?.1, end.structure_bracket()?.0))
    };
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

/// **How many times a path is led on** to place it ([`path_on_face`]),
/// each lead twice as long as the last. The first is about a band long, so
/// eight reach some hundred bands: the point door's margin is short of the
/// trim's true distance by how unevenly the chart runs there, and a
/// station that many times farther off is past it on any chart but one
/// that all but collapses beside the trim. A chart slanted by a thirtieth
/// takes four (`path_rows`); no row takes the last four.
const LEADS: i32 = 8;

/// **Whether a path of a face's chart lies in the face** ([`FacePath`]):
/// the cell reading's two steps with the path in place of a cell's patch.
///
/// 1. **It misses the trim.** Every point within `bow` of the chord, so
///    every point of the path, is clear of every stop past its error
///    ([`clears_every_stop`]).
/// 2. **One of its points is in the face**, read by its chart point: an
///    end of the path, either. Where neither is placed (a station close
///    beside the trim, which the point door leaves undecided on a spline
///    chart that runs unevenly), the path is led on: a longer path from one
///    of its ends, straight on in the chart, that misses the trim too and
///    ends at a point in the face. The two share that end, so they are one
///    connected path.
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
    body: &Body<T>,
    face: FaceKey,
    (stored, surface, boundary): (&Surface<T>, &Surface<Interval>, &[BoundaryStop]),
    path: &FacePath,
    band: Band,
) -> bool {
    let clear =
        |path: &FacePath| clears_every_stop(&path.chord, boundary, Reach::of(path.bow), band);
    let holds = |uv: (f64, f64)| {
        side_of_station(body, face, (stored, boundary), uv, band) == CellRegion::Inside
    };
    let [from, to] = path.places;
    let both_nappes = from.1.min(to.1) < 0.0 && from.1.max(to.1) > 0.0;
    if surface.kind() == geom::SurfaceKind::Cone && both_nappes || !clear(path) {
        return false;
    }
    if holds(to) || from != to && holds(from) {
        return true;
    }
    // Straight on from an end, the first lead about a band long.
    let long = path.chord.length_floor();
    let Some([us, vs]) = spline_domain(surface).filter(|_| long > 0.0) else {
        return false;
    };
    let in_domain = |(u, v): (f64, f64)| (us.0..=us.1).contains(&u) && (vs.0..=vs.1).contains(&v);
    let first = (band.escalate() / long).max(1.0);
    [(from, to), (to, from)].into_iter().any(|(from, to)| {
        (0..LEADS)
            .map(|k| {
                let on = first * 2.0_f64.powi(k);
                (to.0 + (to.0 - from.0) * on, to.1 + (to.1 - from.1) * on)
            })
            .take_while(|&end| in_domain(end))
            .map(|end| (end, FacePath::between(surface, [to, end])))
            .take_while(|(_, lead)| clear(lead))
            .any(|(end, _)| holds(end))
    })
}

/// **Which side of the face's trim a path's station `uv` lies on**
/// ([`path_on_face`]), at the trim's error ([`placement_band`]).
///
/// The station is a chart point and is placed as one. An analytic chart is
/// one-to-one off its singular points, up to its turns, so the point in
/// space says it ([`witness`]). A spline's carrier may meet itself, and a
/// point in space is in the face where any sheet within the band of it is,
/// so there the trim is read in the chart
/// ([`crate::spline_region::spline_chart_placement`]).
// bounds: quadrature — M5 PR 11, the certified-quadrature plumbing: the clearance engine's door
// (its own ledger paragraph in real.rs), lifting through Interval::from_certified
fn side_of_station<T: geom_brep::ScalarLanes + CertifiedBounds>(
    body: &Body<T>,
    face: FaceKey,
    (stored, boundary): (&Surface<T>, &[BoundaryStop]),
    uv: (f64, f64),
    band: Band,
) -> CellRegion {
    if stored.spline_chart().is_none() {
        return witness(body, face, (stored, boundary), uv, band);
    }
    let at = placement_band(stored, boundary, band);
    match crate::spline_region::spline_chart_placement(body, face, uv, at) {
        Ok(Some(FaceContainment::In)) => CellRegion::Inside,
        Ok(Some(FaceContainment::Out)) => CellRegion::Outside,
        Ok(_) | Err(_) => CellRegion::Undecided,
    }
}

/// **Placement's margin is the trim's certified error** ([`StopError`]):
/// rows on the unit cube's top face `z = 1`, a cell `1e-13` across
/// centred `δ` off its edge `y = 0` (outside at `y = −δ`, inside at
/// `y = δ`, `x = ½`), at the witness band (`ε`, `K·ε`).
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
pub(crate) mod margin_rows {
    use geom::Surface;
    use geom_brep::RunEdge;
    use geom_core::{Band, CertifiedBounds, Interval, Point3, Tol, Vec3};

    use super::{
        Ball, BoundaryStop, CellRegion, Near, Reach, StopError, cell_region, clear_of_boundary,
        lift_boundary, near_is_free, placement_band, stop_clear, witness,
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
    /// one set and its station at `uv`. The set is read out to the station's
    /// distance to the piece.
    // bounds: quadrature — M5 PR 11, the certified-quadrature plumbing: test support that reads no
    // bracket; the bound carries the rows' bodies to the two doors, which read it
    pub(crate) fn set_side<T: geom_brep::ScalarLanes + CertifiedBounds>(
        body: &Body<T>,
        face: FaceKey,
        (stored, surface, boundary): (&Surface<T>, &Surface<Interval>, &[BoundaryStop]),
        near: &Near,
        uv: (f64, f64),
        band: Band,
    ) -> CellRegion {
        use geom_brep::{NearRun, RunPart};
        // The station's distance to the piece, from above: the set read is
        // every carrier point within the greater of it and `within`.
        let Some(off) = NearRun::of(
            near.piece.run_from(),
            &[RunPart::Vertex(surface.eval_at(uv.0, uv.1))],
        )
        .and_then(|run| run.high())
        .and_then(|(h, _)| geom_core::CertifiedEnclosure::certified_bracket(h)) else {
            return CellRegion::Undecided;
        };
        let holding = Near {
            piece: near.piece.clone(),
            reach: Reach::of(near.reach.within.max(off.1)),
        };
        if !near_is_free((surface, boundary), &holding, band) {
            return CellRegion::Undecided;
        }
        witness(body, face, (stored, boundary), uv, band)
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
    /// ([`geom::Curve3::with_span_memo`] in [`lift_boundary`]).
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
                &Near {
                    piece: {
                        let (line, span) = exact_segment(a, z);
                        NearPiece::over(line, span)
                    },
                    reach: Reach::of(within),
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
            set_side(
                body,
                face,
                (stored, &surface, &boundary),
                &Near {
                    piece,
                    reach: Reach::of(within),
                },
                (d.dot(frame.u_ref()), d.dot(frame.v_ref())),
                band(),
            )
        }
    }

    /// **A stop's edge is started at the first set that is run to it, and
    /// not before, and the set's piece with it** ([`RunEdge`]): on the
    /// cube's top face, whose four edges are its stops, a set the caller's
    /// own distance clears of every stop starts neither them nor its piece,
    /// and one it does not clear starts all five, each kept where the
    /// caller holds it. Red where a boundary's lift starts its edges, where
    /// the caller's distance is read after the run is made, or where a run
    /// is handed an edge of its own and not the one that is held.
    #[test]
    fn a_stops_edge_is_started_at_the_first_set_run_to_it() {
        use super::NearPiece;
        let body = cube(true);
        let boundary = lift_boundary(&body, top(&body), band());
        let started = || {
            boundary
                .iter()
                .filter(
                    |stop| matches!(stop, super::BoundaryStop::Arc(edge, _) if edge.is_started()),
                )
                .count()
        };
        let piece = segment([0.4, 0.5, 1.0], [0.6, 0.5, 1.0]);
        let NearPiece::Span(of_the_piece) = &piece else {
            unreachable!("a segment is a span")
        };
        let clears = |apart, runs| {
            let reach = super::Reach {
                within: 1e-9,
                apart,
                runs,
            };
            super::clears_every_stop(&piece, &boundary, reach, band())
        };
        assert!(clears(0.4, true), "every stop is 0.4 off");
        assert!(!clears(0.0, false), "nothing known, and no run asked");
        assert_eq!(started(), 0, "no run was made");
        assert!(!of_the_piece.is_started(), "nor one from the piece");
        assert!(
            clears(0.0, true),
            "the runs find what the caller did not say"
        );
        assert_eq!(started(), 4, "each edge was run to");
        assert!(of_the_piece.is_started(), "each run was from the piece");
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
        let placed = placement_band(&surface, &lift_boundary(&described, face, band()), band());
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
            let mut body = cube(true);
            let face = top(&body);
            let geom::Surface::Plane { frame } = *body.face(face).unwrap().surface().unwrap()
            else {
                unreachable!()
            };
            let lifted = geom::Frame::new(
                frame.origin() + Vec3::new(0.0, 0.0, h * eps),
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
            let (t0, t1) = curve.params();
            let at = |t: f64| Interval::from_bounds(t, t);
            let arc = RunEdge::new(
                geom_core::scalar_map::Reads::read_brackets(curve.carrier()),
                (at(t0), at(t1)),
            );
            let ends = [t0, t1].map(|t| Some(arc.carrier().eval(at(t))));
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
