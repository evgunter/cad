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
//!    [`crate::contain::curved_face_placement`] on a curved carrier, whose
//!    sphere and torus regions read a boundary arc on a spline), says
//!    which; a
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
        && clear_of_boundary_as(boundary, ball, &clear_as))
    {
        return CellRegion::Undecided;
    }
    let at = stored.eval_at(mu, mv);
    match place(body, face, stored, at, placement_band(boundary, band)) {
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
    place(body, face, surface, station, band)
}

fn place<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    face: FaceKey,
    surface: &Surface<T>,
    station: Point3<T>,
    band: Band,
) -> Option<FaceContainment> {
    crate::held::Held::constructed(station, "a station of the face's own stored chart")
        .check(surface, band);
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
/// at**: the trim's certified error where every stop carries one
/// ([`Trim::Certified`]), its greatest as the band's top and half of it
/// as its zero; else `band`. The cell's ball is already decided clear of
/// every stop past that stop's error, so the centre lies off the trim on
/// the face's carrier, and the point door decides only which side.
fn placement_band(boundary: &[BoundaryStop], band: Band) -> Band {
    let mut worst = 0.0_f64;
    for stop in boundary {
        match stop {
            BoundaryStop::Vertex(_, Trim::Certified(m))
            | BoundaryStop::Arc(_, Trim::Certified(m)) => {
                worst = worst.max(*m);
            }
            _ => return band,
        }
    }
    if worst > 0.0 && worst < band.escalate() {
        if mutant("step2_zero_bottom") {
            return Band::new(worst * 1e-6, worst).unwrap_or(band);
        }
        if mutant("step2_top_half") {
            return Band::new(worst / 4.0, worst / 2.0).unwrap_or(band);
        }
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
    /// A vertex's point, and the trim's certified error there
    /// ([`Trim`]).
    Vertex(Point3<Interval>, Trim),
    /// A non-seam edge's carrier and parameter span, and its certified
    /// error from the face's carrier ([`Trim`]).
    Arc(Box<(geom::Curve3<Interval>, (Interval, Interval))>, Trim),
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
    let surface = f.surface().ok();
    let on_face = |he| body.face_of_linked(he) == face;
    for member in f.boundary() {
        let point = body.member_point(&member).map(Interval::from_certified);
        // A lone vertex's point is a stop at the band: no edge of it
        // certifies where it lies.
        let BoundaryMember::Edge { edge: e, .. } = member else {
            stops.push(BoundaryStop::Vertex(point, Trim::Band));
            continue;
        };
        // Null scaffolding has no carrier: its locus is its vertex, read
        // at the band.
        let Some(curve) = e.certified() else {
            stops.push(BoundaryStop::Vertex(point, Trim::Band));
            continue;
        };
        let trim = surface.map_or(Trim::Band, |surface| Trim::of(curve, surface));
        // The vertex starts this edge: it lies within the edge's pinned
        // residual of the carrier's end, which lies within the trim's
        // error of the face's carrier.
        stops.push(BoundaryStop::Vertex(point, trim.pinned(curve)));
        if on_face(e.record().he_plus) && on_face(e.record().he_minus) {
            continue;
        }
        let (t0, t1) = curve.params();
        stops.push(BoundaryStop::Arc(
            Box::new((
                curve.carrier().map_scalar(geom_core::lift::Certified),
                (Interval::from_certified(t0), Interval::from_certified(t1)),
            )),
            trim,
        ));
    }
    stops
}

/// REVIEW MUTANT SWITCH (probe branch only): `PM_MUTANT` names one mutant.
fn mutant(name: &str) -> bool {
    static M: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    cfg!(test) && M.get_or_init(|| std::env::var("PM_MUTANT").unwrap_or_default()) == name
}

/// **How far a stop of a face's trim may lie from the face's carrier**,
/// as the edge certifies it: the margin placement decides the stop at.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Trim {
    /// No certified bound is carried: the stop is decided at the band,
    /// as every reading that carries no error is.
    Band,
    /// The stop lies within this many metres of the face's carrier,
    /// certified by its edge.
    Certified(f64),
}

impl Trim {
    /// **The edge's own certified error from the face's carrier**: an
    /// edge whose certificate holds a locus part (limb 2 of an
    /// `Intersection` between analytic surfaces) whose support holds the
    /// face's carrier passed limb 2 against it only where the carrier's
    /// distance bound from it over the whole interval was decided
    /// coincident with zero, so it lies within that band's zero of the
    /// face's carrier. Any other edge carries no such bound (its
    /// residuals are read at samples), and is read at the band.
    // bounds: quadrature — M5 PR 11, the certified-quadrature plumbing: reads no bracket; the bound
    // reaches the edge's held certificate record (CertifiedEnclosure::held) and its locus band
    fn of<T: Decide + geom_core::CertifiedEnclosure>(
        curve: &geom_brep::EdgeCurve<T>,
        surface: &geom::Surface<T>,
    ) -> Self {
        if mutant("of_always_band") {
            return Self::Band;
        }
        let certificate = T::held(curve.certificate());
        let Some(locus) = certificate.locus() else {
            if mutant("every_edge_certified") {
                return Self::Certified(1e-9);
            }
            return Self::Band;
        };
        if !mutant("shares_always")
            && !locus
                .pair()
                .iter()
                .any(|s| s.shares_content_by(surface, T::same_value))
        {
            return Self::Band;
        }
        if mutant("m_doubled") {
            return Self::Certified(2.0 * locus.band().zero());
        }
        if mutant("m_halved") {
            return Self::Certified(0.5 * locus.band().zero());
        }
        if mutant("m_tenth") {
            return Self::Certified(0.1 * locus.band().zero());
        }
        Self::Certified(locus.band().zero())
    }

    /// The margin of the vertex that starts `curve`: this one plus the
    /// edge's own residuals, its pinned ends among them, read at the
    /// certified scalar's upper end.
    // bounds: quadrature — M5 PR 11, the certified-quadrature plumbing: the clearance engine's door,
    // lifting the edge's certified residual through Interval::from_certified as lift_boundary does
    fn pinned<T: Decide + CertifiedBounds>(self, curve: &geom_brep::EdgeCurve<T>) -> Self {
        match self {
            Self::Band => Self::Band,
            Self::Certified(miss) => {
                if mutant("no_pin") {
                    return self;
                }
                let pin = Interval::from_certified(T::held(curve.certificate()).max_residual);
                let pin = geom_core::CertifiedEnclosure::certified_bracket(pin).map(|(_, hi)| hi);
                match pin {
                    Some(pin) if pin.is_finite() => Self::Certified(miss + pin),
                    _ => Self::Band,
                }
            }
        }
    }

    /// Whether `distance` (from below, a stop's distance from a ball's
    /// surface) clears this trim: past its certified error, decided by
    /// the distance's certified low end; at the
    /// band through `band_clear` where none is carried.
    fn clears(self, distance: Interval, band_clear: impl FnOnce(Interval) -> bool) -> bool {
        match self {
            Self::Band => band_clear(distance),
            Self::Certified(miss) => geom_core::CertifiedEnclosure::certified_bracket(distance)
                .is_some_and(|(lo, _)| lo > if mutant("clear_at_zero") { 0.0 } else { miss }),
        }
    }
}

/// Is every stop of a face's lifted boundary decided clear of the
/// ball? The first stop that is not ends the walk.
fn clear_of_boundary_as(
    stops: &[BoundaryStop],
    ball: Ball,
    clear_as: &dyn Fn(&'static str, Interval) -> bool,
) -> bool {
    let station = ball.centre;
    stops.iter().all(|stop| match stop {
        BoundaryStop::Vertex(p, trim) => {
            let d = (*p - station).norm();
            trim.clears(d - ball.reach, |_| clear_as(CELL_REGION_VERTEX, d))
        }
        BoundaryStop::Arc(arc, trim) => {
            arc_distance_floor(&arc.0, arc.1, station).is_some_and(|floor| {
                floor.clears_as(ARC_ROWS, |row, d| {
                    trim.clears(d - ball.reach, |_| clear_as(row, d))
                })
            })
        }
        BoundaryStop::Unreadable => false,
    })
}

/// **Placement's margin is the trim's certified error** ([`Trim`]): rows
/// on the unit cube's top face `z = 1`, a cell `1e-13` across centred a
/// distance `δ` off its edge `y = 0` (outside at `y = −δ`, inside at
/// `y = δ`, `x = ½`), at the witness band (`ε`, `K·ε`).
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod margin_rows {
    use geom_core::{Band, Point3, Tol, Vec3};

    use super::{BoundaryStop, CellRegion, Trim, cell_region, lift_boundary};
    use crate::{Body, FaceKey};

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

    /// The face holding `(½, ½, 1)`.
    fn top(body: &Body<f64>) -> FaceKey {
        body.faces()
            .map(|(k, _)| k)
            .find(|&k| match body.face(k).unwrap().surface().unwrap() {
                geom::Surface::Plane { frame } => {
                    let n = frame.axis_unit().get();
                    n.z.abs() > 0.9 && (frame.origin().z - 1.0).abs() < 1e-12
                }
                _ => false,
            })
            .expect("the top face")
    }

    /// The region of the cell centred at `(½, y, 1)`, `1e-13` across.
    fn region_at(body: &Body<f64>, face: FaceKey, y: f64) -> CellRegion {
        let h = 5e-14;
        let geom::Surface::Plane { frame } = *body.face(face).unwrap().surface().unwrap() else {
            unreachable!()
        };
        let p = Point3::new(0.5, y, 1.0) - frame.origin();
        let (u, v) = (p.dot(frame.u_ref()), p.dot(frame.v_ref()));
        cell_region(body, face, (u - h, u + h), (v - h, v + h), band())
    }

    /// **A described cube's trim is decided at its certified error, a
    /// scaffolded one's at the band.** With `δ = 3ε`, past the edge's
    /// certified error (its locus band's zero, `ε`) and inside the band:
    /// a described cube decides the cell outside and its mirror inside;
    /// a scaffolded one, whose chords carry no locus part, decides
    /// neither. With `δ = ε/2`, within the certified error, neither cube
    /// decides either cell: a cell is never decided off a trim it may
    /// touch. Red if the margin is read where no certificate carries it,
    /// if a cell within the error is decided, or if the mend is not in.
    #[test]
    fn placement_decides_at_the_trims_certified_error_and_only_there() {
        let eps = band().zero();
        let described = cube(true);
        let face = top(&described);
        assert!(
            lift_boundary(&described, face)
                .iter()
                .filter_map(|s| match s {
                    BoundaryStop::Arc(_, t) => Some(*t),
                    _ => None,
                })
                .all(|t| t == Trim::Certified(eps)),
            "every described chord's trim is certified at ε"
        );
        assert_eq!(
            region_at(&described, face, -3.0 * eps),
            CellRegion::Outside,
            "described, 3ε out"
        );
        assert_eq!(
            region_at(&described, face, 3.0 * eps),
            CellRegion::Inside,
            "described, 3ε in"
        );
        assert_eq!(
            region_at(&described, face, -0.5 * eps),
            CellRegion::Undecided,
            "described, ε/2 out"
        );
        assert_eq!(
            region_at(&described, face, 0.5 * eps),
            CellRegion::Undecided,
            "described, ε/2 in"
        );
        let scaffold = cube(false);
        let face = top(&scaffold);
        assert_eq!(
            region_at(&scaffold, face, -3.0 * eps),
            CellRegion::Undecided,
            "scaffold, 3ε out"
        );
        assert_eq!(
            region_at(&scaffold, face, 3.0 * eps),
            CellRegion::Undecided,
            "scaffold, 3ε in"
        );
        assert_eq!(
            region_at(&scaffold, face, -30.0 * eps),
            CellRegion::Outside,
            "scaffold, past the band"
        );
    }

    /// **A stop is cleared past its certified error, and only past it**
    /// ([`Trim::clears`]): a distance from the ball decided within the
    /// error is not cleared though it is decided positive; one past it
    /// is; a stop with no certified error is read at the band. Red where
    /// the ball's step decides at anything finer than the trim's error,
    /// which the centre's own placement would not catch for a cell
    /// whose ball, not its centre, comes within the error.
    #[test]
    fn a_stop_is_cleared_past_its_certified_error_and_only_past_it() {
        let eps = band().zero();
        let d = |lo: f64, hi: f64| geom_core::Interval::from_bounds(lo, hi);
        let trim = Trim::Certified(eps);
        assert!(
            !trim.clears(d(0.5 * eps, 0.6 * eps), |_| true),
            "within the error"
        );
        assert!(
            !trim.clears(d(0.9 * eps, 3.0 * eps), |_| true),
            "straddling it"
        );
        assert!(trim.clears(d(1.5 * eps, 1.6 * eps), |_| false), "past it");
        assert!(
            Trim::Band.clears(d(0.5 * eps, 0.6 * eps), |_| true),
            "the band's own reading"
        );
        assert!(
            !Trim::Band.clears(d(1.5 * eps, 1.6 * eps), |_| false),
            "the band's own reading"
        );
    }

    /// **A trim that misses its true locus by 0.4ε is decided at its
    /// certified error, and the miss is inside it.** The described cube
    /// with its top face's edge on `y = 0` restated as a line `0.4ε`
    /// outward (still its faces' intersection, which limb 2 passes within
    /// ε): its trim reads `Certified(ε)`, the bound the certificate
    /// decided, not the miss itself, which no certificate keeps. A cell
    /// `0.4ε` past the stored line (`0.8ε` past the true one) is not
    /// decided; one `3ε` past it is decided outside.
    #[test]
    fn a_trim_off_its_locus_by_less_than_its_error_is_decided_at_its_error() {
        let eps = band().zero();
        let mut body = cube(true);
        let face = top(&body);
        let edge = body
            .edges()
            .map(|(k, _)| k)
            .find(|&e| {
                let (a, b) = crate::query::edge_ends(&body, e);
                let at = |v| *body.get_point(body.get_vertex(v).unwrap().point).unwrap();
                let (p, q): (Point3<f64>, Point3<f64>) = (at(a), at(b));
                p.y.abs() < 1e-12
                    && q.y.abs() < 1e-12
                    && (p.z - 1.0).abs() < 1e-12
                    && (q.z - 1.0).abs() < 1e-12
            })
            .expect("the top face's edge on y = 0");
        let curve = body.edge(edge).and_then(|e| e.certified()).unwrap().clone();
        let off = Vec3::new(0.0, -0.4 * eps, 0.0);
        let carrier = match curve.carrier() {
            geom::Curve3::Line(l) => geom::Curve3::Line(geom::Line {
                origin: l.origin + off,
                dir: l.dir,
            }),
            other => panic!("a line: {other:?}"),
        };
        let (t0, t1) = curve.params();
        let spec = geom_brep::EdgeCurveSpec {
            description: curve.restated_description(),
            carrier,
            param_start: t0,
            param_end: t1,
        };

        body.set_edge_curve(edge, spec, tol())
            .expect("a line 0.4ε off its locus certifies");
        let trims: Vec<Trim> = lift_boundary(&body, face)
            .iter()
            .filter_map(|s| match s {
                BoundaryStop::Arc(_, t) => Some(*t),
                _ => None,
            })
            .collect();
        assert!(
            trims.iter().all(|t| *t == Trim::Certified(eps)),
            "{trims:?}"
        );
        assert_eq!(
            region_at(&body, face, -0.8 * eps),
            CellRegion::Undecided,
            "0.4ε past the stored line"
        );
        assert_eq!(
            region_at(&body, face, -3.4 * eps),
            CellRegion::Outside,
            "3ε past the stored line"
        );
    }
}
