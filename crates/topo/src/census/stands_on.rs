//! **A face touching another's plane where its touches are on record, and
//! nowhere else.** Arm 1 clears a cross-solid pair that meets by it
//! ([`touches_as_recorded`]), and the split and the Boolean read by it which
//! side of a plane a spline wall stands on ([`stands_beside`]).
//!
//! No reading parts two faces that touch, and a record of one touch names
//! that touch and not the pair: a tube whose wall leaves its seat and comes
//! back through the plate has a corner of its foot on record all the same.
//! So the wall is read whole against the plate's plane.
//!
//! **The reading.** Let `F` be a planar face on the plane `P`, `h` the
//! height over `P` along `F`'s outward normal, and `W` a face, of another
//! solid or, beside a split's plane, of the solid it cuts. Every quantity that a decision reads is a length, and a Zero is a
//! height within `z` (the band's zero threshold) of nought. A spline's rise is
//! read as the height it makes over its cell, whatever the cell's weights, and
//! what the whole of a spline may fall below its ends has one allowance
//! ([`rises`]).
//!
//! What is shown: a point of `W` within `z` of `P` is joined to a touch on
//! record by a way on `W` that stays within `3z` of `P`.
//!
//! `W` is compact, so each connected part of `W` where `h ≤ z` holds a
//! local minimum of `h` on `W`. A local minimum is on `W`'s boundary, or at
//! a critical point of `h` inside `W`, and every one has to be decided above
//! `P` or lie on a touch on record; a spline's lead to one ([`rises`]). The
//! parts read are:
//!
//! - **An edge of `W`** ([`edge_held`]). One that lies in `P` is a touch
//!   along its length, and has to be on record as an edge ([`Held::edges`]).
//!   Elsewhere its least height is at an end, or at the one trough of a
//!   conic, which is an end's touch where an end is on `P` too
//!   ([`trough_held`]); a spline's inside has none where [`rises`] proves it.
//! - **The carrier's crests** toward `P` ([`crate::cover::crests_toward`]),
//!   for a kind that has them, each off `W`, above `P`, on `W`'s boundary,
//!   which the edges answer for, or joined to a touch of that boundary
//!   ([`crests_held`]).
//! - **A spline's inside**, by [`rises`].
//!
//! A planar `W` has neither: its height is least on its boundary, and it
//! lies in `P` whole where no edge of it rises, which is refused.
//!
//! Two sets are critical along a curve and not at a point: the lowest
//! ruling of a cylinder or a cone lying on `P`, and the lowest circle of a
//! torus whose axis is square to `P`. Such a set crosses `W` between two
//! boundary points, both at height nought, so between every two points of
//! `W`'s boundary on `P` the ruling's middle ([`ruling_between`]) and the
//! two arcs' middles ([`circle_between`]) have to be off the carrier, off
//! `W`, or on an edge on record.
//!
//! **What it does not read.** The height is over the whole of `P`, so a wall
//! that goes below it beside `F` is not cleared, and neither is a wall on an
//! approximating surface, an edge of a kind with no trough read that is not
//! above `P` or on record, or a spline edge on record that touches `P` inside
//! itself and does not lie in it. Nor is a spline that leaves `P` so level
//! that the far side of the cell at its foot is not decided above `P`: under
//! `Kε`, as `0.3·u⁴` is over the first of 80 cells or more. `false` says only
//! that: arm 1 refuses the pair unless something else parts it, and a
//! caller told no side reads the wall by its own reading.

use geom::Surface;
use geom_brep::{ChartAxis, ChartEnd, ChartSide};
use geom_core::k_stats::{self, AttemptEnd, Ended, Wanting, one_sided};
use geom_core::{
    Band, Decide, Indeterminate, Margin, NonzeroSign, Point3, Real, Sign, SizedPass, UnitVec3, Vec3,
};
use std::collections::{BTreeMap, BTreeSet};

use crate::body::Body;
use crate::contain::FaceContainment;
use crate::cover::{Trough, conic_trough, edge_cover, edge_end_point, trough_of};
use crate::entity::{EdgeKey, EntityId, FaceKey, VertexKey};
use crate::live::{BoundaryMember, proven};
use crate::pcurves::chart_side_bounds;
use crate::separating::planar_axis;
use crate::spline_trim::{
    CellSide as Side, Cut, Patch, SidedCell as Cell, Trim, bezier_cells, curve_cells, sides_along,
};
use crate::validate::decide;

geom_core::decisions! {
    /// Where a face touches another's plane.
    pub enum StandsOnRead {
        /// The face stands on the plane's outward side and touches it on
        /// record alone.
        Stands,
        /// Which side of a plane a spline face stands on, touching it only
        /// along its own edges ([`stands_beside`]).
        Beside,
        /// The height of a point of the face over the plane.
        Height,
        /// Whether a crest is on a spindle's sheet at all.
        Sheet,
        /// The least height of an edge.
        EdgeLeast,
        /// The greatest height of an edge.
        EdgeMost,
        /// How far a conic's trough is off its edge, or two touches from
        /// opposite each other.
        Trough,
        /// How far a chord's middle is from the carrier.
        Ruling,
        /// Whether a torus's axis leans off the plane's normal.
        Lean,
        /// A control height of a spline, or its rise.
        Rise,
    }
}

/// The cells of one spline that [`rises`] reads before it gives up. It says
/// nothing of the wall, which may stand clear.
// work-bound: cap — the pair is not cleared: arm 1 refuses it (`Undecidable::MayOverlap`) unless something else parts it, and `stands_beside` tells its caller no side
const MOST_CELLS: usize = 4096;

/// **What is on record of `W`'s touches with `F`.**
#[derive(Default)]
pub(crate) struct Held {
    /// The vertices of `W` whose touch with `F` is on record.
    pub(crate) vertices: BTreeSet<VertexKey>,
    /// The edges of `W` bounding a face that rests on `F` over an area: each
    /// lies in the plane.
    pub(crate) seats: BTreeSet<EdgeKey>,
    /// The edges of `W` whose touches with `F` are on record.
    pub(crate) edges: BTreeSet<EdgeKey>,
}

impl Held {
    /// Whether nothing is on record.
    pub(super) fn is_empty(&self) -> bool {
        self.vertices.is_empty() && self.seats.is_empty() && self.edges.is_empty()
    }
}

/// **Why a face is not shown to stand on a plane as recorded.**
pub(crate) enum Unshown {
    /// A touch off the record, a part below the plane, or a kind that is not
    /// read.
    No,
    /// A reading in band.
    Undecided(Indeterminate),
}

impl From<geom_core::Escalation<StandsOnRead>> for Unshown {
    fn from(cause: geom_core::Escalation<StandsOnRead>) -> Self {
        Self::Undecided(cause.erased())
    }
}

impl Unshown {
    /// How an attempt that met this ends.
    pub(super) fn ending(self) -> AttemptEnd {
        match self {
            Self::No => AttemptEnd::Unread,
            Self::Undecided(cause) => cause.into(),
        }
    }
}

/// What is shown, or why it is not.
type Shown<X = ()> = Result<X, Unshown>;

/// `shown`, or [`Unshown::No`].
fn show(shown: bool) -> Shown {
    if shown { Ok(()) } else { Err(Unshown::No) }
}

/// The plane read against: a point of it, and `F`'s outward unit normal.
#[derive(Clone, Copy)]
struct Over<T: Real> {
    origin: Point3<T>,
    up: Vec3<T>,
}

impl<T: Decide> Over<T> {
    fn height(&self, p: Point3<T>) -> T {
        (p - self.origin).dot(self.up)
    }

    /// The plane at the scalar the splines' cells are cut at.
    fn values(&self) -> Over<T::Value> {
        let (o, u) = (self.origin, self.up);
        Over {
            origin: Point3::new(o.x, o.y, o.z).map(T::without_tangent),
            up: u.map(T::without_tangent),
        }
    }

    fn sign(&self, p: Point3<T>, band: Band) -> Shown<Sign> {
        Ok(decide(
            StandsOnRead::Height,
            Margin::of(self.height(p)),
            band,
        )?)
    }
}

/// `W`'s boundary where it is on the plane: its vertices there, the edges
/// lying in the plane, and the troughs on record that are no vertex.
struct OnPlane<T: Real> {
    vertices: BTreeMap<VertexKey, Point3<T>>,
    edges: BTreeSet<EdgeKey>,
    troughs: Vec<Point3<T>>,
    /// A height that no point of the boundary read so far is below.
    least: Option<T::Value>,
}

impl<T: Decide> OnPlane<T> {
    /// Takes in a part of the boundary that is nowhere below `height`.
    fn lowers_to(&mut self, height: T::Value) {
        self.least = Some(self.least.map_or(height, |least| least.min(height)));
    }

    fn points(&self) -> Vec<Point3<T>> {
        (self.vertices.values().copied())
            .chain(self.troughs.iter().copied())
            .collect()
    }

    /// Whether `p`, a point of `W`'s carrier on the plane, is off the face or
    /// on an edge or a vertex of it that is on record.
    fn answers_for(&self, body: &Body<T>, face: FaceKey, p: Point3<T>, band: Band) -> Shown
    where
        T: geom_brep::ScalarLanes,
    {
        // cover-reader: namesake — a point's placement in the face, and no cover
        show(match crate::cover::placement_in_face(body, face, p, band) {
            Some(FaceContainment::Out) => true,
            Some(FaceContainment::OnEdge(e)) => self.edges.contains(&e),
            Some(FaceContainment::OnVertex(v)) => self.vertices.contains_key(&v),
            Some(FaceContainment::In) | None => false,
        })
    }
}

/// **That `w` stands on the outward side of the planar face `f`'s plane and
/// touches it only where `held` says** (module docs).
///
/// # Errors
///
/// [`Unshown`], where that is not proven.
pub(crate) fn touches_as_recorded<T: geom_brep::ScalarLanes>(
    (x, w): (&Body<T>, FaceKey),
    (y, f): (&Body<T>, FaceKey),
    held: &Held,
    band: Band,
) -> Shown {
    let Ok(&Surface::Plane { frame }) = y.proven_face(f).surface() else {
        return Err(Unshown::No);
    };
    let up = planar_axis(y, f, band).ok_or(Unshown::No)?.get();
    let over = Over {
        origin: frame.origin(),
        up,
    };
    stands((x, w), over, held, band)
}

/// **Which side of the plane through `origin` with unit `normal` the spline
/// face `w` stands on, touching it only along edges of its own that lie in
/// it**: `Positive` the side `normal` points to. `None` where that is not
/// shown, where no edge of `w` lies in the plane, or where `w` lies in it.
///
/// It is the module's reading with the edges that lie in the plane as the
/// record, so what it shows of a point of `w` within the band's zero of the
/// plane is that a way on `w` joins it to such an edge and stays within three
/// zeros of the plane:
///
/// - **The strip.** A wall tangent to the plane leaves it slowly, and stands
///   within the band for `√(2rz)` beside its edge at a bend of radius `r`.
///   The strip has no width asked of it. It ends inside the wall: every cell
///   it enters is decided off the plane at its far side ([`rises`]).
/// - **What else could stand in it.** A vertex of `w`'s boundary that reads
///   on the plane and ends no edge lying in it is off the record, a hole's
///   corner in the strip say, and the wall is not shown. A second edge that
///   lies in the plane is on the record as the first is.
///
/// A refusal leaves nothing on the record: a caller that is not told a side
/// reads the wall as it would have.
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, a-ladder-that-answers-past-a-kept-rung-leaves-the-kept-rungs-verdicts-on-the-node: a caller told no side reads the wall by its own reading, past what is undecided here"
)]
pub(crate) fn stands_beside<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    w: FaceKey,
    (origin, normal): (Point3<T>, UnitVec3<T>),
    band: Band,
) -> Option<NonzeroSign> {
    if body.proven_face(w).surface().ok()?.kind() != geom::SurfaceKind::Nurbs {
        return None;
    }
    k_stats::sealed(|| beside(body, w, (origin, normal.get()), band))
        .splice_where(|side| side.is_some())
}

/// [`stands_beside`]'s reading: the two sides asked in turn, of which one at
/// most can be shown, since some point of `w` is decided off the plane.
fn beside<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    w: FaceKey,
    (origin, up): (Point3<T>, Vec3<T>),
    band: Band,
) -> Option<NonzeroSign> {
    let over = Over { origin, up };
    let mut held = Held::default();
    for member in body.proven_face(w).boundary() {
        if let BoundaryMember::Edge { edge, .. } = member
            && ends(body, edge.key())
                .iter()
                .all(|&(_, p)| matches!(over.sign(p, band), Ok(Sign::Zero)))
            && matches!(level_least(body, edge.key(), over, band), Ok(Some(_)))
        {
            held.edges.insert(edge.key());
        }
    }
    if held.is_empty() {
        return None;
    }
    let sides = [
        (Sign::Positive, over),
        (Sign::Negative, Over { origin, up: -up }),
    ];
    let read = k_stats::read_in_turn(StandsOnRead::Beside, sides, |(side, over)| {
        Ok::<_, core::convert::Infallible>(match stands((body, w), over, &held, band) {
            Ok(()) => Ok(side),
            Err(why) => Err(Ended {
                ending: why.ending(),
                report: (),
            }),
        })
    });
    match read {
        Ok(Ok(Sign::Positive)) => Some(NonzeroSign::Positive),
        Ok(Ok(Sign::Negative)) => Some(NonzeroSign::Negative),
        Ok(Ok(Sign::Zero) | Err(_)) => None,
    }
}

/// [`touches_as_recorded`], over any plane.
fn stands<T: geom_brep::ScalarLanes>(
    (x, w): (&Body<T>, FaceKey),
    over: Over<T>,
    held: &Held,
    band: Band,
) -> Shown {
    let (on, rises) = boundary(x, w, over, held, band)?;
    let Ok(surface) = x.proven_face(w).surface() else {
        return Err(Unshown::No);
    };
    let joined = !on.points().is_empty() && low_in_one_piece(surface, over, band)?;
    match surface {
        // Its height is least on its boundary, and level where that is.
        Surface::Plane { .. } => show(rises),
        Surface::Sphere { .. } => crests_held(x, w, over, joined, band),
        Surface::Cylinder { .. } | Surface::Cone { .. } => {
            crests_held(x, w, over, joined, band)?;
            ruling_between(x, w, surface, &on, band)
        }
        Surface::Torus { .. } | Surface::Spindle { .. } => {
            crests_held(x, w, over, joined, band)?;
            circle_between(x, w, surface, over, &on, band)
        }
        Surface::Nurbs(chart) => {
            let least = on.least.ok_or(Unshown::No)?;
            inside_rises(x, w, (surface, chart), (over.values(), least), band)
        }
        // Where a spheroid crests toward a plane is not read yet.
        Surface::Spheroid { .. } | Surface::Approx(_) => Err(Unshown::No),
    }
}

/// `face`'s boundary read against the plane, refused where a part of it that
/// is not on record is on the plane or below it, or does not read; and whether
/// any of it is above.
fn boundary<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    face: FaceKey,
    over: Over<T>,
    held: &Held,
    band: Band,
) -> Shown<(OnPlane<T>, bool)> {
    let mut on = OnPlane {
        vertices: BTreeMap::new(),
        edges: BTreeSet::new(),
        troughs: Vec::new(),
        least: None,
    };
    let mut edges = BTreeSet::new();
    let mut lone = Vec::new();
    for (_, members, _) in body.proven_face(face).boundary_by_loop() {
        for member in members {
            match member {
                BoundaryMember::Isolated { vertex, point } => lone.push((vertex, point)),
                BoundaryMember::Edge { edge, .. } => {
                    edges.insert(edge.key());
                }
            }
        }
    }
    // The seats first: their ends are on record with them.
    for &e in edges.intersection(&held.seats) {
        on.edges.insert(e);
        on.vertices.extend(ends(body, e));
        // cover-reader: refuses — a seat's edge is no lower than its cover's support: a looser cover lowers what the inside may fall to and leaves the pair refused
        let cover = edge_cover(body, e).map_err(|_| Unshown::No)?;
        on.lowers_to(cover.range_along(over.origin, over.up).0.without_tangent());
    }
    // Then every other edge that lies in the plane on record, for the same: an
    // edge that ends on one is read with that end on record, whichever comes
    // first.
    for &e in edges.intersection(&held.edges) {
        if on.edges.contains(&e) {
            continue;
        }
        if let Some(least) = level_least(body, e, over, band)? {
            on.edges.insert(e);
            on.vertices.extend(ends(body, e));
            on.lowers_to(least);
        }
    }
    let mut rises = false;
    for &e in &edges {
        if !on.edges.contains(&e) {
            edge_held(body, e, over, held, &mut on, band)?;
            rises = true;
        }
    }
    for (v, p) in lone {
        rises |= vertex_held((v, p), over, held, &mut on, band)?;
    }
    Ok((on, rises))
}

/// An edge's two ends, each vertex with its point.
fn ends<T: Real>(body: &Body<T>, e: EdgeKey) -> [(VertexKey, Point3<T>); 2] {
    let edge = proven(&body.edges, e, EntityId::Edge);
    [edge.he_plus, edge.he_minus].map(|he| {
        let start = proven(&body.half_edges, he, EntityId::HalfEdge).start;
        (start, edge_end_point(body, e, he, "end"))
    })
}

/// Whether the vertex is decided above the plane, refused where it is not and
/// is not on record.
fn vertex_held<T: Decide>(
    (v, p): (VertexKey, Point3<T>),
    over: Over<T>,
    held: &Held,
    on: &mut OnPlane<T>,
    band: Band,
) -> Shown<bool> {
    on.lowers_to(over.height(p).without_tangent());
    match over.sign(p, band)? {
        Sign::Positive => Ok(true),
        Sign::Zero if on.vertices.contains_key(&v) || held.vertices.contains(&v) => {
            on.vertices.insert(v, p);
            Ok(false)
        }
        Sign::Zero | Sign::Negative => Err(Unshown::No),
    }
}

/// The least height of an edge that lies in the plane: `None` where it does
/// not.
fn level_least<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    e: EdgeKey,
    over: Over<T>,
    band: Band,
) -> Shown<Option<T::Value>> {
    // cover-reader: namesake — the critical points of an edge's height, and no cover
    if let Some(Trough::Spline(curve, (t0, t1))) = trough_of(body, e) {
        let span = (t0.value_channel(), t1.value_channel());
        let cells = curve_cells(&curve.value_view(), span).ok_or(Unshown::No)?;
        let over = over.values();
        if !cells.iter().all(|c| c.is_level(over, band)) {
            return Ok(None);
        }
        // Its inside may be lower than its ends are.
        let heights = (cells.iter()).flat_map(|c| Heights::of(&c.patch, over).heights());
        return Ok(heights.reduce(T::Value::min));
    }
    // cover-reader: refuses — a level edge's whole cover must be on the plane: a looser cover leaves the edge to be read as any other, which asks more of it
    let cover = edge_cover(body, e).map_err(|_| Unshown::No)?;
    let (lo, hi) = cover.range_along(over.origin, over.up);
    let level = decide(StandsOnRead::EdgeLeast, Margin::of(lo), band)? == Sign::Zero
        && decide(StandsOnRead::EdgeMost, Margin::of(hi), band)? == Sign::Zero;
    Ok(level.then(|| lo.without_tangent()))
}

/// **An edge that does not lie in the plane on record, read against it**:
/// a point of it is above, and every least point of it is above or on record.
fn edge_held<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    e: EdgeKey,
    over: Over<T>,
    held: &Held,
    on: &mut OnPlane<T>,
    band: Band,
) -> Shown {
    // cover-reader: namesake — the critical points of an edge's height, and no cover
    let trough = trough_of(body, e);
    let both = ends(body, e);
    if let Some(Trough::Spline(curve, (t0, t1))) = trough {
        // The curve's own cells say more than its cover, which goes below a
        // plane that the curve stands on.
        let least = both.map(|end| over.height(end.1).without_tangent());
        for end in both {
            vertex_held(end, over, held, on, band)?;
        }
        let span = (t0.value_channel(), t1.value_channel());
        let cells = curve_cells(&curve.value_view(), span).ok_or(Unshown::No)?;
        let least = least.into_iter().reduce(T::Value::min);
        let least = least.ok_or(Unshown::No)?;
        let least = rises(cells, (over.values(), least), band).ok_or(Unshown::No)?;
        on.lowers_to(least);
        return Ok(());
    }
    // cover-reader: refuses — an edge's cover's support must lie off the plane, or its whole range on it: a looser cover asks more of the edge and leaves the pair refused
    let cover = edge_cover(body, e).map_err(|_| Unshown::No)?;
    let (lo, hi) = cover.range_along(over.origin, over.up);
    on.lowers_to(lo.without_tangent());
    match decide(StandsOnRead::EdgeLeast, Margin::of(lo), band)? {
        Sign::Positive => return Ok(()),
        Sign::Zero => {}
        Sign::Negative => return Err(Unshown::No),
    }
    // One that lies in the plane is off the record here.
    show(decide(StandsOnRead::EdgeMost, Margin::of(hi), band)? == Sign::Positive)?;
    let mut stands_on_an_end = false;
    for end in both {
        stands_on_an_end |= !vertex_held(end, over, held, on, band)?;
    }
    if let Trough::Conic(conic) = trough.ok_or(Unshown::No)? {
        // cover-reader: namesake — a conic's least point, and no cover
        let trough = conic_trough(conic, over.up);
        if over.sign(trough, band)? == Sign::Zero && !stands_on_an_end {
            trough_held(body, e, trough, held, on, band)?;
        }
    }
    Ok(())
}

/// That the trough of a conic edge, the one inner point its height can be
/// least at, is no touch off the record: a touch of an edge on record, or off
/// the edge. It is asked where the trough is on the plane and neither end is.
///
/// Below the plane the edge's own least height puts the trough off the edge.
/// With an end on the plane, and so on record, the trough is that end's touch
/// (C5's end rule), and none of the edge is asked for: a conic's height
/// only rises from its trough to its top, either way round, so on the way along
/// the edge from the trough to that end it stays between their two heights.
/// Where that way goes over the top, the edge's other end is met first on the
/// other way round, no higher than this one, and so is on the plane and on
/// record too, and the way to it does not go over the top.
fn trough_held<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    e: EdgeKey,
    trough: Point3<T>,
    held: &Held,
    on: &mut OnPlane<T>,
    band: Band,
) -> Shown {
    if held.edges.contains(&e) {
        on.troughs.push(trough);
        return Ok(());
    }
    // cover-reader: refuses — the trough must lie off the edge's cover: a looser cover holds more of the carrier and leaves the pair refused
    let cover = edge_cover(body, e).map_err(|_| Unshown::No)?;
    let off = cover.nearest_from(&geom::cover::Site::Point(trough));
    show(decide(StandsOnRead::Trough, Margin::of(off), band)? == Sign::Positive)
}

/// Whether the points of `surface` at or below any height are in one piece: a
/// property of the whole carrier, and of no face on it.
fn low_in_one_piece<T: Decide>(surface: &Surface<T>, over: Over<T>, band: Band) -> Shown<bool> {
    Ok(match surface {
        // A cap, or a sphere's under the spheroid's stretch.
        Surface::Sphere { .. } | Surface::Spheroid { .. } => true,
        // A ring whose axis leans has one lowest point, one highest and two
        // saddles. A piece of what is below a height has a lowest point of its
        // own, so there is one piece. So has a level ring, but it is lowest
        // along a circle, and a touch along one has to be on record itself and
        // not by a corner. [`circle_between`] refuses it without that: the
        // circle is on the face whole, or in arcs that end on the boundary, and
        // the middle of each is asked for. So this says what is so of a level
        // ring, and clears or refuses nothing that is not decided there.
        Surface::Torus { .. } => leans(surface, over, band)?,
        // A plane, a cylinder and a cone have no crest that is one point, a
        // spindle meets itself at its axis, and nothing is said of a spline.
        Surface::Plane { .. }
        | Surface::Cylinder { .. }
        | Surface::Cone { .. }
        | Surface::Spindle { .. }
        | Surface::Nurbs(_)
        | Surface::Approx(_) => false,
    })
}

/// Whether the axis of a torus or a spindle is decided off the plane's normal,
/// by how far its tilt lifts the larger of its two circles.
fn leans<T: Decide>(surface: &Surface<T>, over: Over<T>, band: Band) -> Shown<bool> {
    let (Surface::Torus { frame, .. } | Surface::Spindle { frame, .. }) = surface else {
        return Err(Unshown::No);
    };
    let (major, minor) = surface.revolved_radii();
    let lean = frame.axis().cross(over.up).norm() * major.abs().max(minor.abs());
    Ok(decide(StandsOnRead::Lean, Margin::of(lean), band)? != Sign::Zero)
}

/// That every crest of `face`'s carrier toward the plane is above it, off
/// the face, or on its boundary, which the edges answer for; or on the plane
/// and `joined` to a touch on record.
///
/// `joined` is told where the carrier is [`low_in_one_piece`] and the face's
/// own boundary, read by now over every loop and refused nowhere, has a touch
/// of the same plane on record. A way on the carrier then goes from the crest
/// to that touch nowhere above the band. While it is on the face it is not
/// below the band either: the face's least height is on its boundary or at a
/// crest inside it, and one below the band is refused at both. So the touch at
/// the crest is the recorded one's where the way stays on the face, as an
/// edge's is its end's (C5's end rule), and where it first leaves the face it
/// crosses the boundary in the band, where [`boundary`] has asked for a record
/// already.
fn crests_held<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    face: FaceKey,
    over: Over<T>,
    joined: bool,
    band: Band,
) -> Shown {
    // cover-reader: namesake — the carrier's critical points, and no cover
    let crests = crate::cover::crests_toward(body, face, -over.up).ok_or(Unshown::No)?;
    for (crest, off_axis) in crests {
        if let Some(rho) = off_axis {
            // question-mark: not-a-search — every crest has to stand
            match decide(StandsOnRead::Sheet, Margin::of(rho), band)? {
                Sign::Negative => continue,
                Sign::Positive => {}
                Sign::Zero => return Err(Unshown::No),
            }
        }
        // cover-reader: namesake — a point's placement in the face, and no cover
        let inside = match crate::cover::placement_in_face(body, face, crest, band) {
            Some(FaceContainment::In) | None => true,
            Some(_) => false,
        };
        if inside {
            show(match over.sign(crest, band)? {
                Sign::Positive => true,
                Sign::Zero => joined,
                Sign::Negative => false,
            })?;
        }
    }
    Ok(())
}

/// That no ruling of a cylinder or a cone runs through the face between
/// two points of its boundary on the plane: a chord of either lies on it
/// only along a ruling, so its middle is off the carrier, or
/// [`OnPlane::answers_for`] it.
fn ruling_between<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    face: FaceKey,
    surface: &Surface<T>,
    on: &OnPlane<T>,
    band: Band,
) -> Shown {
    let points = on.points();
    for (p, q) in pairs(&points) {
        let middle = p.mid(q);
        let off = geom_brep::implicit_residual(surface, middle);
        // question-mark: not-a-search — every two points have to be read
        if decide(StandsOnRead::Ruling, Margin::of(off), band)? == Sign::Zero {
            on.answers_for(body, face, middle, band)?;
        }
    }
    Ok(())
}

/// That no arc of a torus's lowest circle runs through the face between
/// two points of its boundary on the plane, where that circle lies in it:
/// the middles of both arcs between every two are [`OnPlane::answers_for`]ed,
/// and the point opposite one that is alone.
fn circle_between<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    face: FaceKey,
    surface: &Surface<T>,
    over: Over<T>,
    on: &OnPlane<T>,
    band: Band,
) -> Shown {
    let (Surface::Torus { frame, .. } | Surface::Spindle { frame, .. }) = surface else {
        return Err(Unshown::No);
    };
    let (major, minor) = surface.revolved_radii();
    let centre = frame.origin() - over.up * minor;
    // Where it is above the plane or below it, the crests and the edges read
    // what the face has of it.
    if leans(surface, over, band)? || over.sign(centre, band)? != Sign::Zero {
        return Ok(());
    }
    show(!matches!(surface, Surface::Spindle { .. }))?;
    let points = on.points();
    let answered = |d: Vec3<T>| on.answers_for(body, face, centre + d.normalize() * major, band);
    if let [p] = points[..] {
        return answered(centre - p);
    }
    for (p, q) in pairs(&points) {
        let between = (p - centre) + (q - centre);
        // Opposite each other, the two middles are square to them.
        // question-mark: not-a-search — every two points have to be read
        let toward = match decide(StandsOnRead::Trough, Margin::norm3(between), band)? {
            Sign::Zero => over.up.cross(p - centre),
            Sign::Positive | Sign::Negative => between,
        };
        answered(toward)?;
        answered(-toward)?;
    }
    Ok(())
}

/// Every two of `points`.
fn pairs<T: Real>(points: &[Point3<T>]) -> impl Iterator<Item = (Point3<T>, Point3<T>)> + '_ {
    (points.iter().enumerate()).flat_map(|(i, &p)| points[i + 1..].iter().map(move |&q| (p, q)))
}

/// That the height has no least point inside a face on a spline chart
/// ([`rises`]), read over the window its trim lies in; over the whole chart
/// where the trim does not read.
fn inside_rises<T: Decide>(
    body: &Body<T>,
    face: FaceKey,
    (surface, chart): (&Surface<T>, &geom::NurbsSurface<T>),
    over: (Over<T::Value>, T::Value),
    band: Band,
) -> Shown {
    let values = chart.value_view();
    let Some(patches) = bezier_cells(&values) else {
        return Err(Unshown::No);
    };
    let (ku, kv) = (values.knot_values_u(), values.knot_values_v());
    let ends = |fixed| {
        [ChartEnd::Low, ChartEnd::High].map(|end| {
            // A side that the chart closes on, or a pole, has inner points
            // of a face on it.
            if chart_side_bounds(surface, ChartSide { fixed, end }, band) {
                Side::End
            } else {
                Side::Crease
            }
        })
    };
    let (ends_u, ends_v) = (ends(ChartAxis::U), ends(ChartAxis::V));
    let (su, sv) = (sides_along(ku, ends_u), sides_along(kv, ends_v));
    if patches.len() != su.len() * sv.len() {
        return Err(Unshown::No);
    }
    let window = Trim::of(
        body,
        face,
        chart,
        &patches,
        crate::pcurves::PIECE_VISITS,
        band,
    )
    .map(|trim| trim.window().padded());
    let cells = patches.iter().enumerate().filter_map(|(k, patch)| {
        let ([ulo, uhi], [vlo, vhi]) = (su[k / sv.len()], sv[k % sv.len()]);
        let Some(window) = window else {
            return Some(Cell {
                patch: patch.clone(),
                sides: [ulo, uhi, vlo, vhi],
            });
        };
        let part = patch.rect.overlap(window)?;
        // No point inside the face lies on a side that the window cuts.
        let cut = |own: f64, at: f64, side: Side| if own == at { side } else { Side::End };
        let (r, patch) = (patch.rect, patch.restricted(part));
        Some(Cell {
            sides: [
                cut(r.u.0, part.u.0, ulo),
                cut(r.u.1, part.u.1, uhi),
                cut(r.v.0, part.v.0, vlo),
                cut(r.v.1, part.v.1, vhi),
            ],
            patch,
        })
    });
    show(rises(cells.collect(), over, band).is_some())
}

/// **The least height inside a spline**, a chart or a curve (a cell of
/// degree nought along `v`), over its Bézier `cells`, where its [`Side::End`]s
/// are nowhere below `ends`: a height that no point is below, itself no more
/// than the band's zero below the plane, and `None` where that is not shown,
/// or where an inner point may touch the plane off the ends.
///
/// A cell answers for its inner points in one of three ways ([`Cell::least`]).
/// A coefficient read Zero is at most the band's zero `z`, and one read
/// Positive is above it.
///
/// - **High**: its control heights are none below the plane, and along one
///   channel they are Zero from an [`Side::End`], one line across it mixed at
///   most, then Positive to the far side ([`stops`]). The signs of the height
///   less `z` change once at most on every line along that channel, so what is
///   within `z` there is one run from the end, and it stops inside the cell.
///   All Positive, there is none, which is the one way for a cell with no end.
/// - **Passed through**: the height rises strictly along one channel, all over
///   the cell, so no point of it is a least one. That holds across a
///   [`Side::Smooth`] side; on a [`Side::Crease`] only the rise along it is
///   read, which both cells share.
/// - **Down to an end**: the height rises along one channel from an end, but
///   for falls that the band takes for nought. A point of it is no lower than
///   the end is, less the whole of the fall, and its way to the end climbs by
///   no more than that. The far side is High itself, along its own channel, so
///   no line within the band crosses the cell.
///
/// A coefficient read Zero says no more than that: a cell whose control
/// heights are Zero between two that are Positive can touch the plane there.
///
/// **So what is within the band runs to an end.** The least point of a part
/// of the wall within `z` is in a High cell, or in one that goes down to an
/// end, or on an end. From there an end is reached within two zeros, and
/// along a spline edge its vertex within three.
///
/// **One allowance for the whole wall.** Only the last way allows a fall, and
/// what is read against the band is one height, the end's less one cell's
/// fall, however many cells there are.
///
/// A cell that none answers for is halved, down to the band and up to
/// [`MOST_CELLS`].
fn rises<T: Decide<Value = T>>(
    mut open: Vec<Cell<T>>,
    (over, ends): (Over<T>, T),
    band: Band,
) -> Option<T> {
    let mut visits = 0;
    let mut wanting = Wanting::default();
    let why = "a proof: a spline whose ends are not shown on the plane or above it is not shown to \
               stand on it, and rests on this; read at one number alone, it has no other member";
    let ground = one_sided(StandsOnRead::Rise, Margin::of(ends), band, why);
    if ground.prunes(SizedPass::NonNegative).is_none() {
        wanting.note(&ground);
        wanting.rests();
        return None;
    }
    let mut lows = vec![ends];
    while let Some(cell) = open.pop() {
        visits += 1;
        if visits > MOST_CELLS {
            wanting.rests();
            return None;
        }
        if let Some(height) = cell.least((over, ends), band, &mut wanting) {
            lows.push(height);
            continue;
        }
        let extent = cell.patch.extent();
        if extent.is_nan() || extent <= band.escalate() {
            wanting.rests();
            return None;
        }
        open.extend(cell.halved());
    }
    lows.into_iter().reduce(T::min)
}

impl<T: Decide<Value = T>> Cell<T> {
    /// Whether every control height is on the plane.
    fn is_level(&self, over: Over<T>, band: Band) -> bool {
        Heights::of(&self.patch, over).heights().iter().all(|&h| {
            let why = "a proof: an edge on record that is not shown level is read for its rise; read \
                       at one number alone, it has no other member";
            let level = one_sided(StandsOnRead::Rise, Margin::of(h), band, why);
            level.prunes(SizedPass::Zero).is_some()
        })
    }

    /// A height that no point of the cell is below, but for points with a
    /// lower one in the cell next to it, where the cell answers for its inner
    /// points ([`rises`]).
    fn least(&self, (over, ends): (Over<T>, T), band: Band, wanting: &mut Wanting) -> Option<T> {
        let (pu, pv) = (self.patch.pu, self.patch.pv);
        let net = Heights::of(&self.patch, over);
        let [ulo, uhi, vlo, vhi] = self.sides;
        let mut sign = |x: T| {
            let why = "a proof: a cell not shown clear by its height or its rise is halved; read at \
                       one number alone, it has no other member";
            let read = one_sided(StandsOnRead::Rise, Margin::of(x), band, why);
            wanting.note(&read);
            read.prunes(SizedPass::AnySign)
        };
        let heights = net.heights();
        let signs: Vec<_> = heights.iter().map(|&h| sign(h)).collect();
        let lowest = heights.into_iter().reduce(T::min)?;
        let (rows, columns) = lines(&signs, pv + 1);
        if matches!(sign(lowest), Some(Sign::Zero | Sign::Positive))
            && (stops(&rows, [ulo, uhi]) || stops(&columns, [vlo, vhi]))
        {
            return Some(lowest);
        }
        for (along_u, degree, [low, high]) in [(true, pu, [ulo, uhi]), (false, pv, [vlo, vhi])] {
            if degree == 0 || low == Side::Crease || high == Side::Crease {
                continue;
            }
            let (form, _) = net.rise(along_u);
            for (from, up) in [(low, true), (high, false)] {
                let form = form.iter().map(|&x| if up { x } else { -x });
                let climbs: Vec<T> = form.map(|x| net.climb(x)).collect();
                let rising: Vec<_> = climbs.iter().map(|&x| sign(x)).collect();
                if (rising.iter()).all(|&s| s == Some(Sign::Positive)) {
                    return Some(ends);
                }
                let across = if along_u { &columns } else { &rows };
                let far = across.iter().map(|line| match up {
                    true => vec![line[line.len() - 1]],
                    false => vec![line[0]],
                });
                let ends_across = if along_u { [vlo, vhi] } else { [ulo, uhi] };
                if from != Side::End || !stops(&far.collect::<Vec<_>>(), ends_across) {
                    continue;
                }
                let fall = climbs.into_iter().fold(T::zero(), |fall, x| fall.max(-x));
                if sign(fall) == Some(Sign::Zero)
                    && matches!(sign(ends - fall), Some(Sign::Zero | Sign::Positive))
                {
                    return Some(ends - fall);
                }
            }
        }
        None
    }

    /// The cell's halves along each channel it has a degree in.
    fn halved(&self) -> Vec<Self> {
        let [ulo, uhi, vlo, vhi] = self.sides;
        let (low, high) = self.patch.split(true, Cut::Half);
        let halves = [
            (low, [ulo, Side::Smooth, vlo, vhi]),
            (high, [Side::Smooth, uhi, vlo, vhi]),
        ];
        halves
            .into_iter()
            .flat_map(|(patch, sides)| {
                if patch.pv == 0 {
                    return vec![Self { patch, sides }];
                }
                let [ulo, uhi, vlo, vhi] = sides;
                let (low, high) = patch.split(false, Cut::Half);
                vec![
                    Self {
                        patch: low,
                        sides: [ulo, uhi, vlo, Side::Smooth],
                    },
                    Self {
                        patch: high,
                        sides: [ulo, uhi, Side::Smooth, vhi],
                    },
                ]
            })
            .collect()
    }
}

/// The signs of one line of coefficients across a channel.
type Line = Vec<Option<Sign>>;

/// The rows of `signs`, row-major in `u` and `m` long, and its columns.
fn lines(signs: &[Option<Sign>], m: usize) -> (Vec<Line>, Vec<Line>) {
    let rows: Vec<Line> = signs.chunks(m).map(<[_]>::to_vec).collect();
    let columns = (0..m).map(|j| rows.iter().map(|row| row[j]).collect());
    let columns = columns.collect();
    (rows, columns)
}

/// Whether the lines, in order along a channel between two sides, are
/// Positive whole, or from a side that is a [`Side::End`] Zero whole, then at
/// most one that is mixed, then Positive whole to the other side. The one
/// mixed keeps the change of sign on every line along the channel to one.
fn stops(lines: &[Line], [low, high]: [Side; 2]) -> bool {
    let whole = |line: &Line, sign| line.iter().all(|&s| s == Some(sign));
    let from = |side: Side, lines: &mut dyn Iterator<Item = &Line>| {
        let mut left = lines.skip_while(|line| side == Side::End && whole(line, Sign::Zero));
        let Some(next) = left.next() else {
            return false;
        };
        let mut left = left.peekable();
        (whole(next, Sign::Positive) || (side == Side::End && left.peek().is_some()))
            && left.all(|line| whole(line, Sign::Positive))
    };
    from(low, &mut lines.iter()) || from(high, &mut lines.iter().rev())
}

/// A whole number as a constant.
fn count<T: Real>(n: usize) -> T {
    T::integer(n)
}

/// A cell's height as a rational Bernstein form: `up` its control heights
/// each times its weight, over `weights`, both over the first weight.
struct Heights<T> {
    up: Vec<T>,
    weights: Vec<T>,
    /// Every weight is the one point.
    even: bool,
    degrees: (usize, usize),
}

impl<T: Decide<Value = T>> Heights<T> {
    fn of(patch: &Patch<T>, over: Over<T>) -> Self {
        let base = over.height(Point3::origin() + patch.centre);
        let first = patch.net[0][3];
        let point = first.point_value();
        let even = point.is_some() && patch.net.iter().all(|h| h[3].point_value() == point);
        let (up, weights) = (patch.net.iter())
            .map(|&[x, y, z, w]| {
                let up = Vec3::new(x, y, z).dot(over.up) + base * w;
                (up / first, if even { T::one() } else { w / first })
            })
            .unzip();
        Self {
            up,
            weights,
            even,
            degrees: (patch.pu, patch.pv),
        }
    }

    /// The control heights.
    fn heights(&self) -> Vec<T> {
        (self.up.iter().zip(&self.weights))
            .map(|(&h, &w)| h / w)
            .collect()
    }

    /// **A coefficient of [`Self::rise`] as a height**: no more than the rise
    /// it stands for where it is above nought, and no less than the fall where
    /// it is below. The form is the rise times the squared weight, so it is
    /// over the greatest weight squared, or the least: the rise across the
    /// whole cell, or the fall, is what the coefficients bound.
    fn climb(&self, coefficient: T) -> T {
        let of = |pick: fn(T, T) -> T| {
            let w = (self.weights.iter().copied()).fold(self.weights[0], pick);
            coefficient / w.powi(2)
        };
        of(T::max).min(of(T::min))
    }

    /// **The height's rise across the cell along `u` or `v`**, times the
    /// squared weight, which is above nought: `h′w² = H′w − Hw′` for the
    /// form `H/w`, and its size. Over even weights it is `H′`, which no
    /// product widens.
    fn rise(&self, along_u: bool) -> (Vec<T>, (usize, usize)) {
        let (pu, pv) = self.degrees;
        let size = |along: usize, across: usize| {
            if along_u {
                (along, across)
            } else {
                (across, along)
            }
        };
        let (p, q) = if along_u { (pu, pv) } else { (pv, pu) };
        // Entry `(i, j)`, `i` along the rise.
        let of = |form: &[T], i: usize, j: usize| {
            let (a, b) = size(i, j);
            form[a * (pv + 1) + b]
        };
        let step = |form: &[T], i: usize, j: usize| of(form, i + 1, j) - of(form, i, j);
        let (n, m) = if self.even {
            (p, q + 1)
        } else {
            (2 * p, 2 * q + 1)
        };
        let mut out = vec![T::zero(); n * m];
        let (rows, columns) = size(n, m);
        debug_assert_eq!(rows * columns, out.len());
        let index = |i: usize, j: usize| {
            let (a, b) = size(i, j);
            a * columns + b
        };
        let scale = count(p);
        if self.even {
            for i in 0..p {
                for j in 0..=q {
                    out[index(i, j)] = step(&self.up, i, j) * scale;
                }
            }
            return (out, (rows, columns));
        }
        let choose = |n: usize, k: usize| -> T {
            (0..k).fold(T::one(), |c, i| c * count(n - i) / count(i + 1))
        };
        for i in 0..p {
            for k in 0..=p {
                let along = choose(p - 1, i) * choose(p, k) / choose(2 * p - 1, i + k);
                for j in 0..=q {
                    for l in 0..=q {
                        let across = choose(q, j) * choose(q, l) / choose(2 * q, j + l);
                        let term = step(&self.up, i, j) * of(&self.weights, k, l)
                            - of(&self.up, k, l) * step(&self.weights, i, j);
                        let at = &mut out[index(i + k, j + l)];
                        *at = *at + term * along * across * scale;
                    }
                }
            }
        }
        (out, (rows, columns))
    }
}

#[cfg(test)]
#[path = "stands_on_rows.rs"]
pub(super) mod rows;
