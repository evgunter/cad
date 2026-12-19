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
//!    and then piece by piece). An edge's 3-D box is never read: a
//!    long diagonal edge's box covers every cell beside it. So is every
//!    singular point of the carrier, which a patch can be connected
//!    through without being connected in the face: a cone's apex, and
//!    on a torus the axis, where a spindle or horn torus meets itself.
//! 2. **Witness.** A connected patch that meets no point of the face's
//!    boundary and no singular point of its carrier lies wholly in one
//!    component of the carrier minus the boundary, so wholly in the face
//!    or wholly out of it. A seam is no boundary: the face lies on both
//!    sides of it. The centre station, placed by the face's
//!    point-in-face door ([`crate::contfp`] on a plane,
//!    [`crate::contain::station_placement`] on a curved carrier, whose
//!    sphere and torus regions read a boundary arc on a spline, and
//!    whose ring torus region reads the station at its own coordinates,
//!    off the axis by the ring's decision), says which; a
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
/// `Positive` clears.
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
            &stored.map_scalar(geom_core::lift::Certified),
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
    if !(clear_of_singular(surface, station, &clear_as)
        && clear_of_boundary_as(boundary, station, &clear_as))
    {
        return CellRegion::Undecided;
    }
    let station = Station::of(body, face, (mu, mv));
    match station.and_then(|station| place(body, stored, station, band)) {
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
    place(body, surface, Station::of(body, face, (u, v))?, band)
}

fn place<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    surface: &Surface<T>,
    station: Station<T>,
    band: Band,
) -> Option<FaceContainment> {
    let face = station.face();
    crate::held::Held::constructed(station.point(), "a station of the face's own stored chart")
        .check(surface, band);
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

/// **A cell's ball**: a station of the cell's patch, and a radius about
/// it that holds the patch's enclosure. Both are interval arithmetic, so
/// a feature this decides clear of the ball meets no point of the patch.
///
/// It reads features already lifted to [`Interval`], on the same rows
/// [`cell_region`] clears them on, so the two readings of "this cell
/// meets no point of that edge" are one reading.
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
/// what [`clear_of_boundary_as`] decides, in the order it decides it.
#[derive(Debug, Clone)]
pub(crate) enum BoundaryStop {
    /// A vertex's point.
    Vertex(Point3<Interval>),
    /// A non-seam edge's carrier and parameter span.
    Arc(Box<(geom::Curve3<Interval>, (Interval, Interval))>),
    /// A face that does not resolve: never clear.
    Unreadable,
}

/// Every vertex of `face`, and every edge of it that is not a seam, in
/// walk order and lifted, ending at the first thing the walk could not
/// read. A sweep lifts a face's boundary once and asks it of every
/// cell; the lift reads no bracket and decides nothing. A face that does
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
    let on_face = |he| body.face_of_linked(he) == face;
    for member in f.boundary() {
        stops.push(BoundaryStop::Vertex(
            body.member_point(&member).map(Interval::from_certified),
        ));
        // loop-discard: audited — the lone vertex's point is a stop already, pushed on the line
        // before, and it has no edge to lift
        let BoundaryMember::Edge { edge: e, .. } = member else {
            continue;
        };
        if on_face(e.record().he_plus) && on_face(e.record().he_minus) {
            continue;
        }
        // Null scaffolding has no carrier: its locus is its vertex, read
        // above.
        let Some(curve) = e.certified() else {
            continue;
        };
        let (t0, t1) = curve.params();
        stops.push(BoundaryStop::Arc(Box::new((
            curve.carrier().map_scalar(geom_core::lift::Certified),
            (Interval::from_certified(t0), Interval::from_certified(t1)),
        ))));
    }
    stops
}

/// Is every stop of a face's lifted boundary decided clear of the
/// ball? The first stop that is not ends the walk.
fn clear_of_boundary_as(
    stops: &[BoundaryStop],
    station: Point3<Interval>,
    clear_as: &dyn Fn(&'static str, Interval) -> bool,
) -> bool {
    stops.iter().all(|stop| match stop {
        BoundaryStop::Vertex(p) => clear_as(CELL_REGION_VERTEX, (*p - station).norm()),
        BoundaryStop::Arc(arc) => arc_distance_floor(&arc.0, arc.1, station)
            .is_some_and(|floor| floor.clears_as(ARC_ROWS, clear_as)),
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
