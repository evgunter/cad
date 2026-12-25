//! **A face touching another's plane where its touches are on record, and
//! nowhere else** — arm 1's clear for a cross-solid pair that meets.
//!
//! No reading parts two faces that touch, and a record of one touch names
//! that touch and not the pair: a tube whose wall leaves its seat and comes
//! back through the plate has a corner of its foot on record all the same.
//! So the wall is read whole against the plate's plane.
//!
//! **The reading.** Let `F` be a planar face on the plane `P`, `h` the
//! height over `P` along `F`'s outward normal, and `W` a face of another
//! solid. Every decision is the band's: a Zero is a height within `z` (the
//! band's zero threshold) of nought.
//!
//! `W` is compact, so each connected part of `W` where `h ≤ z` holds a
//! local minimum of `h` on `W`. A local minimum is on `W`'s boundary, or at
//! a critical point of `h` inside `W`. Where every one is decided above `P`
//! or lies on a touch on record, every part of `W` within the band of `P`
//! holds a touch on record. The parts read are:
//!
//! - **An edge of `W`** ([`edge_held`]). One that lies in `P` is a touch
//!   along its length, and has to be on record as an edge ([`Held::edges`]).
//!   Elsewhere its least height is at an end, or at the one trough of a
//!   conic; a spline's inside has none where [`rises`] proves it.
//! - **The carrier's crests** toward `P` ([`crate::cover::crests_toward`]),
//!   for a kind that has them, each off `W`, above `P`, or on `W`'s
//!   boundary, which the edges answer for.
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
//! itself and does not lie in it. `false` says only that: arm 1 refuses the
//! pair unless something else parts it.

use geom::Surface;
use geom_core::k_stats::{AttemptEnd, Wanting, one_sided};
use geom_core::{Band, Decide, Indeterminate, Margin, Point3, Real, Sign, Vec3};
use std::collections::{BTreeMap, BTreeSet};

use crate::body::Body;
use crate::contain::FaceContainment;
use crate::cover::{Trough, edge_cover, edge_end_point, trough_along};
use crate::entity::{EdgeKey, EntityId, FaceKey, VertexKey};
use crate::live::{BoundaryMember, proven};
use crate::separating::planar_axis;
use crate::spline_trim::{Cut, Patch, Trim, bezier_cells, curve_cells};
use crate::validate::decide;

geom_core::decisions! {
    /// Where a face touches another's plane.
    pub enum StandsOnRead {
        /// The face stands on the plane's outward side and touches it on
        /// record alone.
        Stands,
        /// The height of a point of the face over the plane.
        Height,
        /// Whether a crest is on a spindle's sheet at all.
        Sheet,
        /// The least height of an edge.
        EdgeLeast,
        /// The greatest height of an edge.
        EdgeMost,
        /// How far a conic's trough is from a touch.
        Trough,
        /// How far a chord's middle is from the carrier.
        Ruling,
        /// Whether a torus's axis leans off the plane's normal.
        Lean,
        /// A control height of a spline, or its rise.
        Rise,
        /// Whether a spline chart's opposite sides meet, or one closes to a
        /// point.
        ChartSide,
    }
}

/// The cells of one spline that [`rises`] reads before it gives up. It says
/// nothing of the wall, which may stand clear.
// work-bound: cap — the pair is not cleared: arm 1 refuses it (`Undecidable::MayOverlap`) unless something else parts it
const MOST_CELLS: usize = 4096;

/// **What is on record of `W`'s touches with `F`.**
#[derive(Default)]
pub(crate) struct Held {
    /// The vertices of `W` recorded on `F`.
    pub(crate) vertices: BTreeSet<VertexKey>,
    /// The edges of `W` lying in a face that a confirmed pair holds against
    /// `F`: each lies in the plane.
    pub(crate) seats: BTreeSet<EdgeKey>,
    /// The edges of `W` recorded against `F`.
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
    let (on, rises) = boundary(x, w, over, held, band)?;
    let Ok(surface) = x.proven_face(w).surface() else {
        return Err(Unshown::No);
    };
    match surface {
        // Its height is least on its boundary, and level where that is.
        Surface::Plane { .. } => show(rises),
        Surface::Sphere { .. } => crests_held(x, w, over, band),
        Surface::Cylinder { .. } | Surface::Cone { .. } => {
            crests_held(x, w, over, band)?;
            ruling_between(x, w, surface, &on, band)
        }
        Surface::Torus { .. } | Surface::Spindle { .. } => {
            crests_held(x, w, over, band)?;
            circle_between(x, w, surface, over, &on, band)
        }
        Surface::Nurbs(chart) => {
            let least = on.least.ok_or(Unshown::No)?;
            inside_rises(x, w, chart, (over.values(), least), band)
        }
        Surface::Approx(_) => Err(Unshown::No),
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
    let mut rises = false;
    for &e in edges.difference(&held.seats) {
        rises |= edge_held(body, e, over, held, &mut on, band)?;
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

/// **An edge that is no seat, read against the plane**: `true` where a point
/// of it is above and every least point of it is above or on record, `false`
/// where it lies in the plane on record, and refused otherwise.
fn edge_held<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    e: EdgeKey,
    over: Over<T>,
    held: &Held,
    on: &mut OnPlane<T>,
    band: Band,
) -> Shown<bool> {
    // cover-reader: namesake — the critical points of an edge's height, and no cover
    let trough = trough_along(body, e, over.up);
    let both = ends(body, e);
    if let Some(Trough::Spline(curve, (t0, t1))) = trough {
        // The curve's own cells say more than its cover, which goes below a
        // plane that the curve stands on.
        let mut above = false;
        let mut least = None;
        for end in both {
            let height = over.height(end.1).without_tangent();
            least = Some(least.map_or(height, |l: T::Value| l.min(height)));
            above |= vertex_held(end, over, held, on, band)?;
        }
        let cells = curve_cells(
            &curve.value_view(),
            (t0.value_channel(), t1.value_channel()),
        );
        let level = |cells: &Vec<Cell<T::Value>>| {
            held.edges.contains(&e) && cells.iter().all(|c| c.is_level(over.values(), band))
        };
        let cells = cells.ok_or(Unshown::No)?;
        if !above && level(&cells) {
            on.edges.insert(e);
            return Ok(false);
        }
        let least = least.ok_or(Unshown::No)?;
        let least = rises(cells, (over.values(), least), band).ok_or(Unshown::No)?;
        on.lowers_to(least);
        return Ok(true);
    }
    // cover-reader: refuses — an edge's cover's support must lie off the plane, or its whole range on it: a looser cover asks more of the edge and leaves the pair refused
    let cover = edge_cover(body, e).map_err(|_| Unshown::No)?;
    let (lo, hi) = cover.range_along(over.origin, over.up);
    on.lowers_to(lo.without_tangent());
    match decide(StandsOnRead::EdgeLeast, Margin::of(lo), band)? {
        Sign::Positive => return Ok(true),
        Sign::Zero => {}
        Sign::Negative => return Err(Unshown::No),
    }
    match decide(StandsOnRead::EdgeMost, Margin::of(hi), band)? {
        Sign::Zero => {
            show(held.edges.contains(&e))?;
            on.edges.insert(e);
            on.vertices.extend(both);
            return Ok(false);
        }
        Sign::Positive => {}
        Sign::Negative => return Err(Unshown::No),
    }
    for end in both {
        vertex_held(end, over, held, on, band)?;
    }
    if let Trough::At(trough) = trough.ok_or(Unshown::No)? {
        trough_held(body, e, trough, over, held, on, band)?;
    }
    Ok(true)
}

/// That the trough of a conic edge, the one inner point its height can be
/// least at, is no touch off the record: below the plane, where the edge's
/// own least height puts it off the edge; at an end, whose vertex answers for
/// it; off the edge; or a touch of an edge on record.
fn trough_held<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    e: EdgeKey,
    trough: Point3<T>,
    over: Over<T>,
    held: &Held,
    on: &mut OnPlane<T>,
    band: Band,
) -> Shown {
    if over.sign(trough, band)? != Sign::Zero {
        return Ok(());
    }
    for (v, p) in ends(body, e) {
        let from = Margin::norm3(trough - p);
        // question-mark: which — an end in band of the trough may be the one that holds it
        let at_end = decide(StandsOnRead::Trough, from, band)? == Sign::Zero;
        if at_end && on.vertices.contains_key(&v) {
            return Ok(());
        }
    }
    if held.edges.contains(&e) {
        on.troughs.push(trough);
        return Ok(());
    }
    // cover-reader: refuses — the trough must lie off the edge's cover: a looser cover holds more of the carrier and leaves the pair refused
    let cover = edge_cover(body, e).map_err(|_| Unshown::No)?;
    let off = cover.nearest_from(&geom::cover::Site::Point(trough));
    show(decide(StandsOnRead::Trough, Margin::of(off), band)? == Sign::Positive)
}

/// That every crest of `face`'s carrier toward the plane is above it, off
/// the face, or on its boundary, which the edges answer for.
fn crests_held<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    face: FaceKey,
    over: Over<T>,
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
        show(!inside || over.sign(crest, band)? == Sign::Positive)?;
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
    let lean = frame.axis().cross(over.up).norm() * major.abs().max(minor.abs());
    let centre = frame.origin() - over.up * minor;
    // Where it is above the plane or below it, the crests and the edges read
    // what the face has of it.
    if decide(StandsOnRead::Lean, Margin::of(lean), band)? != Sign::Zero
        || over.sign(centre, band)? != Sign::Zero
    {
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
    chart: &geom::NurbsSurface<T>,
    over: (Over<T::Value>, T::Value),
    band: Band,
) -> Shown {
    let values = chart.value_view();
    let Some(patches) = bezier_cells(&values) else {
        return Err(Unshown::No);
    };
    let (ku, kv) = (values.knot_values_u(), values.knot_values_v());
    let (nu, nv) = values.control_counts();
    let row = |i: usize, along_u: bool| -> Vec<Point3<T::Value>> {
        if along_u {
            (0..nv).map(|j| values.control()[i * nv + j]).collect()
        } else {
            (0..nu).map(|j| values.control()[j * nv + i]).collect()
        }
    };
    let ends_u = chart_ends(&row(0, true), &row(nu - 1, true), band);
    let ends_v = chart_ends(&row(0, false), &row(nv - 1, false), band);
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

/// **What a side of a cell is to the inside of the curve or the face.**
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Side {
    /// The chart runs on across it with one derivative.
    Smooth,
    /// The chart runs on across it, or closes on it, with a crease or with no
    /// derivative told.
    Crease,
    /// No inner point lies on it: the end of an edge, or a side of an open
    /// chart.
    End,
}

/// One Bézier cell and what its sides are: `u` low and high, `v` low and
/// high.
#[derive(Clone, Debug)]
pub(crate) struct Cell<T: Real> {
    pub(crate) patch: Patch<T>,
    pub(crate) sides: [Side; 4],
}

/// What the two end sides of a chart are along one channel, from its first
/// and last control rows: ends where the rows are decided apart somewhere
/// and neither closes to a point.
fn chart_ends<T: Decide>(first: &[Point3<T>], last: &[Point3<T>], band: Band) -> [Side; 2] {
    let apart = |p: Point3<T>, q: Point3<T>| {
        one_sided(
            StandsOnRead::ChartSide,
            Margin::norm3(p - q),
            band,
            "a chart's sides not shown apart are read as a crease, which asks more of its cells",
        )
        .shows_positive()
    };
    let open = first.iter().zip(last).any(|(&p, &q)| apart(p, q));
    [first, last].map(|row| {
        if open && row.iter().any(|&p| apart(p, row[0])) {
            Side::End
        } else {
            Side::Crease
        }
    })
}

/// The two sides of each Bézier cell along one channel: a crease at a knot
/// of full multiplicity.
pub(crate) fn sides_along<T: Decide>(
    knots: &geom_core::spline::Knots<T>,
    [first, last]: [Side; 2],
) -> Vec<[Side; 2]> {
    let runs: Vec<usize> = knots.runs().map(|(_, m)| m).collect();
    let mut at = vec![first];
    for &m in runs.iter().skip(1).take(runs.len().saturating_sub(2)) {
        at.push(if m >= knots.degree() {
            Side::Crease
        } else {
            Side::Smooth
        });
    }
    at.push(last);
    at.windows(2).map(|w| [w[0], w[1]]).collect()
}

/// **The least height inside a spline**, a chart or a curve (a cell of
/// degree nought along `v`), over its Bézier `cells`, where its [`Side::End`]s
/// are nowhere below `ends`: a height that no point is below, itself no more
/// than the band's zero below the plane, and `None` where that is not shown,
/// or where an inner point may touch the plane off the ends.
///
/// A cell answers for its inner points in one of three ways ([`Cell::least`]):
///
/// - **High**: its control heights are none below the plane, and enough of
///   them above it that the height is nought on its ends alone.
/// - **Passed through**: the height rises strictly along one channel, all over
///   the cell, so no point of it is a least one. That holds across a
///   [`Side::Smooth`] side; on a [`Side::Crease`] only the rise along it is
///   read, which both cells share.
/// - **Down to an end**: the height rises along one channel from an end, but
///   for falls that the band takes for nought. A point of it is no lower than
///   the end is, less the whole of the fall.
///
/// **One allowance for the whole wall.** Only the last way allows a fall, and
/// it is the last cell of any way down: the least point of the wall is in a
/// high cell, or in a cell at an end, or on an end. So what is read against
/// the band is one height, the end's less one cell's fall, however many cells
/// there are.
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
    let why =
        "a spline whose ends are not shown on the plane or above it is not shown to stand on it";
    let ground = one_sided(StandsOnRead::Rise, Margin::of(ends), band, why);
    if !matches!(ground.shows(), Some(Sign::Zero | Sign::Positive)) {
        wanting.note(&ground);
        wanting.rests();
        return None;
    }
    let mut least = ends;
    while let Some(cell) = open.pop() {
        visits += 1;
        if visits > MOST_CELLS {
            wanting.rests();
            return None;
        }
        if let Some(height) = cell.least((over, ends), band, &mut wanting) {
            least = least.min(height);
            continue;
        }
        let extent = cell.patch.extent();
        if extent.is_nan() || extent <= band.escalate() {
            wanting.rests();
            return None;
        }
        open.extend(cell.halved());
    }
    Some(least)
}

impl<T: Decide<Value = T>> Cell<T> {
    /// Whether every control height is on the plane.
    fn is_level(&self, over: Over<T>, band: Band) -> bool {
        Heights::of(&self.patch, over).heights().iter().all(|&h| {
            let why = "an edge on record that is not shown level is read for its rise";
            one_sided(StandsOnRead::Rise, Margin::of(h), band, why).shows() == Some(Sign::Zero)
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
            let why = "a cell not shown clear by its height or its rise is halved";
            let read = one_sided(StandsOnRead::Rise, Margin::of(x), band, why);
            wanting.note(&read);
            read.shows()
        };
        let heights = net.heights();
        let signs: Vec<_> = heights.iter().map(|&h| sign(h)).collect();
        if self.one_way(&signs, (pu + 1, pv + 1)) {
            return heights.into_iter().reduce(T::min);
        }
        for (along_u, degree, [low, high]) in [(true, pu, [ulo, uhi]), (false, pv, [vlo, vhi])] {
            if degree == 0 || low == Side::Crease || high == Side::Crease {
                continue;
            }
            let (form, size) = net.rise(along_u);
            for (from, up) in [(low, true), (high, false)] {
                let form = form.iter().map(|&x| if up { x } else { -x });
                let climbs: Vec<T> = form.map(|x| net.climb(x)).collect();
                let signs: Vec<_> = climbs.iter().map(|&x| sign(x)).collect();
                if signs.iter().all(|&s| s == Some(Sign::Positive)) {
                    return Some(ends);
                }
                if from != Side::End || !self.one_way(&signs, size) {
                    continue;
                }
                let fall = climbs.into_iter().fold(T::zero(), |fall, x| fall.max(-x));
                if matches!(sign(ends - fall), Some(Sign::Zero | Sign::Positive)) {
                    return Some(ends - fall);
                }
            }
        }
        None
    }

    /// Whether the Bernstein form of `signs`, `n` by `m` and row-major in
    /// `u`, is above nought at every point of the cell off its
    /// [`Side::End`]s, a coefficient read Zero taken for nought.
    fn one_way(&self, signs: &[Option<Sign>], (n, m): (usize, usize)) -> bool {
        let way = Sign::Positive;
        let at = |i: usize, j: usize| signs[i * m + j];
        if signs
            .iter()
            .any(|&s| s != Some(Sign::Zero) && s != Some(way))
        {
            return false;
        }
        if !signs.contains(&Some(way)) {
            return false;
        }
        let [ulo, uhi, vlo, vhi] = self.sides.map(|side| side != Side::End);
        let (last_u, last_v) = (n - 1, m - 1);
        let row = |i: usize| (0..m).any(|j| at(i, j) == Some(way));
        let column = |j: usize| (0..n).any(|i| at(i, j) == Some(way));
        let corner = |i: usize, j: usize| at(i, j) == Some(way);
        (!ulo || row(0))
            && (!uhi || row(last_u))
            && (!vlo || column(0))
            && (!vhi || column(last_v))
            && (!(ulo && vlo) || corner(0, 0))
            && (!(ulo && vhi) || corner(0, last_v))
            && (!(uhi && vlo) || corner(last_u, 0))
            && (!(uhi && vhi) || corner(last_u, last_v))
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
mod rows;
