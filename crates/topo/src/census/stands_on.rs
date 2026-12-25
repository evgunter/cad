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
//! approximating surface, or an edge of a kind with no trough read that is
//! not above `P` or on record. `false` says only that: arm 1 refuses the
//! pair unless something else parts it.

use geom::{Curve3, Surface};
use geom_core::k_stats::{Wanting, one_sided};
use geom_core::{Band, Decide, Margin, Point3, Real, Sign, Vec3};
use std::collections::{BTreeMap, BTreeSet};

use crate::body::Body;
use crate::contain::FaceContainment;
use crate::cover::{edge_cover, edge_end_point};
use crate::entity::{EdgeKey, EntityId, FaceKey, VertexKey};
use crate::live::{BoundaryMember, proven};
use crate::separating::planar_axis;
use crate::spline_trim::{Cut, Patch, Trim, bezier_cells, curve_cells};
use crate::validate::decide;

geom_core::decisions! {
    /// Where a face touches another's plane.
    pub enum StandsOnRead {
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
pub(super) struct Held {
    /// The vertices of `W` recorded on `F`.
    pub(super) vertices: BTreeSet<VertexKey>,
    /// The edges of `W` lying in a face that a confirmed pair holds against
    /// `F`: each lies in the plane.
    pub(super) seats: BTreeSet<EdgeKey>,
    /// The edges of `W` recorded against `F`.
    pub(super) edges: BTreeSet<EdgeKey>,
}

impl Held {
    /// Whether nothing is on record.
    pub(super) fn is_empty(&self) -> bool {
        self.vertices.is_empty() && self.seats.is_empty() && self.edges.is_empty()
    }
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

    fn sign(&self, p: Point3<T>, band: Band) -> Option<Sign> {
        decide(StandsOnRead::Height, Margin::of(self.height(p)), band).ok()
    }
}

/// `W`'s boundary where it is on the plane: its vertices there, the edges
/// lying in the plane, and the troughs on record that are no vertex.
struct OnPlane<T: Real> {
    vertices: BTreeMap<VertexKey, Point3<T>>,
    edges: BTreeSet<EdgeKey>,
    troughs: Vec<Point3<T>>,
}

impl<T: Decide> OnPlane<T> {
    fn points(&self) -> Vec<Point3<T>> {
        (self.vertices.values().copied())
            .chain(self.troughs.iter().copied())
            .collect()
    }

    /// Whether `p`, a point of `W`'s carrier on the plane, is off the face or
    /// on an edge or a vertex of it that is on record.
    fn answers_for(&self, body: &Body<T>, face: FaceKey, p: Point3<T>, band: Band) -> bool
    where
        T: geom_brep::ScalarLanes,
    {
        match crate::cover::placed(body, face, p, band) {
            Some(FaceContainment::Out) => true,
            Some(FaceContainment::OnEdge(e)) => self.edges.contains(&e),
            Some(FaceContainment::OnVertex(v)) => self.vertices.contains_key(&v),
            Some(FaceContainment::In) | None => false,
        }
    }
}

/// **Whether `w` stands on the outward side of the planar face `f`'s plane
/// and touches it only where `held` says** (module docs). `false` where that
/// is not proven.
pub(super) fn touches_as_recorded<T: geom_brep::ScalarLanes>(
    (x, w): (&Body<T>, FaceKey),
    (y, f): (&Body<T>, FaceKey),
    held: &Held,
    band: Band,
) -> bool {
    let Ok(&Surface::Plane { frame }) = y.proven_face(f).surface() else {
        return false;
    };
    let Some(up) = planar_axis(y, f, band) else {
        return false;
    };
    let over = Over {
        origin: frame.origin(),
        up: up.get(),
    };
    let Some(on) = boundary(x, w, over, held, band) else {
        return false;
    };
    let Ok(surface) = x.proven_face(w).surface() else {
        return false;
    };
    match surface {
        Surface::Plane { .. } | Surface::Sphere { .. } => crests_held(x, w, over, band),
        Surface::Cylinder { .. } | Surface::Cone { .. } => {
            crests_held(x, w, over, band) && ruling_between(x, w, surface, &on, band)
        }
        Surface::Torus { .. } | Surface::Spindle { .. } => {
            crests_held(x, w, over, band) && circle_between(x, w, surface, over, &on, band)
        }
        Surface::Nurbs(chart) => inside_rises(x, w, chart, over.values(), band),
        Surface::Approx(_) => false,
    }
}

/// `face`'s boundary read against the plane: `None` where a part of it that
/// is not on record is on the plane or below it, or does not read. A planar
/// face lying in the plane whole is `None` too: its inside is no boundary's.
fn boundary<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    face: FaceKey,
    over: Over<T>,
    held: &Held,
    band: Band,
) -> Option<OnPlane<T>> {
    let mut on = OnPlane {
        vertices: BTreeMap::new(),
        edges: BTreeSet::new(),
        troughs: Vec::new(),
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
    }
    let mut rises = false;
    for &e in edges.difference(&held.seats) {
        rises |= edge_held(body, e, over, held, &mut on, band)?;
    }
    for (v, p) in lone {
        rises |= vertex_held((v, p), over, held, &mut on, band)?;
    }
    rises.then_some(on)
}

/// An edge's two ends, each vertex with its point.
fn ends<T: Real>(body: &Body<T>, e: EdgeKey) -> [(VertexKey, Point3<T>); 2] {
    let edge = proven(&body.edges, e, EntityId::Edge);
    [edge.he_plus, edge.he_minus].map(|he| {
        let start = proven(&body.half_edges, he, EntityId::HalfEdge).start;
        (start, edge_end_point(body, e, he, "end"))
    })
}

/// Whether the vertex is decided above the plane; `None` where it is not,
/// and not on record.
fn vertex_held<T: Decide>(
    (v, p): (VertexKey, Point3<T>),
    over: Over<T>,
    held: &Held,
    on: &mut OnPlane<T>,
    band: Band,
) -> Option<bool> {
    match over.sign(p, band)? {
        Sign::Positive => Some(true),
        Sign::Zero if on.vertices.contains_key(&v) || held.vertices.contains(&v) => {
            on.vertices.insert(v, p);
            Some(false)
        }
        Sign::Zero | Sign::Negative => None,
    }
}

/// **An edge that is no seat, read against the plane**: `Some(true)` where a
/// point of it is above and every least point of it is above or on record,
/// `Some(false)` where it lies in the plane on record, `None` otherwise.
fn edge_held<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    e: EdgeKey,
    over: Over<T>,
    held: &Held,
    on: &mut OnPlane<T>,
    band: Band,
) -> Option<bool> {
    // cover-reader: refuses — an edge's cover's support must lie off the plane, or its whole range on it: a looser cover asks more of the edge and leaves the pair refused
    let (lo, hi) = edge_cover(body, e).ok()?.range_along(over.origin, over.up);
    let certified = body.edge(e)?.certified()?;
    let carrier = certified.carrier();
    let least = decide(StandsOnRead::EdgeLeast, Margin::of(lo), band);
    if matches!(least, Ok(Sign::Positive)) {
        return Some(true);
    }
    let spline = matches!(carrier, Curve3::Nurbs(_)) && super::edge_line(body, e).is_none();
    // A conic's or a line's range is its own, so one that goes below is no
    // cover's looseness; a spline's may be.
    if !spline && !matches!(least, Ok(Sign::Zero)) {
        return None;
    }
    let both = ends(body, e);
    if matches!(least, Ok(Sign::Zero)) {
        match decide(StandsOnRead::EdgeMost, Margin::of(hi), band) {
            Ok(Sign::Zero) => {
                if !held.edges.contains(&e) {
                    return None;
                }
                on.edges.insert(e);
                on.vertices.extend(both);
                return Some(false);
            }
            Ok(Sign::Positive) => {}
            Ok(Sign::Negative) | Err(_) => return None,
        }
    }
    for end in both {
        vertex_held(end, over, held, on, band)?;
    }
    let clear = match carrier {
        _ if super::edge_line(body, e).is_some() => true,
        Curve3::Nurbs(curve) => {
            let (t0, t1) = certified.params();
            curve_cells(
                &curve.value_view(),
                (t0.value_channel(), t1.value_channel()),
            )
            .is_some_and(|cells| rises(cells, over.values(), band))
        }
        Curve3::Circle(c) => {
            let (frame, r) = (c.frame(), c.radius());
            let basis = ((frame.u_ref(), r), (frame.v_ref(), r));
            trough_held(body, e, (frame.origin(), basis), over, held, on, band)?
        }
        Curve3::Ellipse(c) => {
            let ((u, v), (a, b)) = (c.plane_basis(), c.semi_axes());
            let basis = ((u, a), (v, b));
            trough_held(
                body,
                e,
                (c.centre().coordinates(), basis),
                over,
                held,
                on,
                band,
            )?
        }
        _ => return None,
    };
    clear.then_some(true)
}

/// Whether the trough of a conic edge, the one inner point its height can be
/// least at, is no touch off the record: below the plane, where the edge's
/// own least height puts it off the edge; at an end, whose vertex answers for
/// it; off the edge; or a touch of an edge on record.
fn trough_held<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    e: EdgeKey,
    (centre, ((u, a), (v, b))): (Point3<T>, ((Vec3<T>, T), (Vec3<T>, T))),
    over: Over<T>,
    held: &Held,
    on: &mut OnPlane<T>,
    band: Band,
) -> Option<bool> {
    let (p, q) = (a * u.dot(over.up), b * v.dot(over.up));
    let swing = (p.powi(2) + q.powi(2)).sqrt();
    let trough = centre - (u * (a * p) + v * (b * q)) / swing;
    match over.sign(trough, band)? {
        Sign::Positive | Sign::Negative => return Some(true),
        Sign::Zero => {}
    }
    let at = |p: Point3<T>| decide(StandsOnRead::Trough, Margin::norm3(trough - p), band);
    let ends = ends(body, e);
    if (ends.iter()).any(|&(v, p)| on.vertices.contains_key(&v) && at(p) == Ok(Sign::Zero)) {
        return Some(true);
    }
    if held.edges.contains(&e) {
        on.troughs.push(trough);
        return Some(true);
    }
    // cover-reader: refuses — the trough must lie off the edge's cover: a looser cover holds more of the carrier and leaves the pair refused
    let off = edge_cover(body, e)
        .ok()?
        .nearest_from(&geom::cover::Site::Point(trough));
    Some(decide(StandsOnRead::Trough, Margin::of(off), band) == Ok(Sign::Positive))
}

/// Whether every crest of `face`'s carrier toward the plane is above it, off
/// the face, or on its boundary, which the edges answer for.
fn crests_held<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    face: FaceKey,
    over: Over<T>,
    band: Band,
) -> bool {
    let Some(crests) = crate::cover::crests_toward(body, face, -over.up) else {
        return false;
    };
    crests.into_iter().all(|(crest, off_axis)| {
        match off_axis.map(|rho| decide(StandsOnRead::Sheet, Margin::of(rho), band)) {
            Some(Ok(Sign::Negative)) => return true,
            None | Some(Ok(Sign::Positive)) => {}
            Some(Ok(Sign::Zero) | Err(_)) => return false,
        }
        over.sign(crest, band) == Some(Sign::Positive)
            || matches!(
                crate::cover::placed(body, face, crest, band),
                Some(
                    FaceContainment::Out
                        | FaceContainment::OnEdge(_)
                        | FaceContainment::OnVertex(_)
                )
            )
    })
}

/// Whether no ruling of a cylinder or a cone runs through the face between
/// two points of its boundary on the plane: a chord of either lies on it
/// only along a ruling, so its middle is off the carrier, or
/// [`OnPlane::answers_for`] it.
fn ruling_between<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    face: FaceKey,
    surface: &Surface<T>,
    on: &OnPlane<T>,
    band: Band,
) -> bool {
    let points = on.points();
    pairs(&points).all(|(p, q)| {
        let middle = p + (q - p) * T::from_f64(0.5);
        let off = geom_brep::implicit_residual(surface, middle);
        match decide(StandsOnRead::Ruling, Margin::of(off), band) {
            Ok(Sign::Positive | Sign::Negative) => true,
            Ok(Sign::Zero) => on.answers_for(body, face, middle, band),
            Err(_) => false,
        }
    })
}

/// Whether no arc of a torus's lowest circle runs through the face between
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
) -> bool {
    let (Surface::Torus { frame, .. } | Surface::Spindle { frame, .. }) = surface else {
        return false;
    };
    let (major, minor) = surface.revolved_radii();
    let lean = frame.axis().cross(over.up).norm() * major.abs().max(minor.abs());
    match decide(StandsOnRead::Lean, Margin::of(lean), band) {
        Ok(Sign::Positive) => return true,
        Ok(Sign::Zero) => {}
        Ok(Sign::Negative) | Err(_) => return false,
    }
    let centre = frame.origin() - over.up * minor;
    match over.sign(centre, band) {
        // Above the plane, or below it, where the crests and the edges read
        // what of the face holds it.
        Some(Sign::Positive | Sign::Negative) => return true,
        Some(Sign::Zero) => {}
        None => return false,
    }
    if matches!(surface, Surface::Spindle { .. }) {
        return false;
    }
    let points = on.points();
    let answered = |toward: Vec3<T>| {
        [toward, -toward]
            .into_iter()
            .all(|d| on.answers_for(body, face, centre + d.normalize() * major, band))
    };
    if let [p] = points[..] {
        return on.answers_for(body, face, centre + (centre - p).normalize() * major, band);
    }
    pairs(&points).all(|(p, q)| {
        let between = (p - centre) + (q - centre);
        match decide(StandsOnRead::Trough, Margin::norm3(between), band) {
            Ok(Sign::Positive) => answered(between),
            // Opposite each other: the two middles are square to them.
            Ok(Sign::Zero) => answered(over.up.cross(p - centre)),
            Ok(Sign::Negative) | Err(_) => false,
        }
    })
}

/// Every two of `points`.
fn pairs<T: Real>(points: &[Point3<T>]) -> impl Iterator<Item = (Point3<T>, Point3<T>)> + '_ {
    (points.iter().enumerate()).flat_map(|(i, &p)| points[i + 1..].iter().map(move |&q| (p, q)))
}

/// Whether the height has no least point inside a face on a spline chart
/// ([`rises`]), read over the window its trim lies in; over the whole chart
/// where the trim does not read.
fn inside_rises<T: Decide>(
    body: &Body<T>,
    face: FaceKey,
    chart: &geom::NurbsSurface<T>,
    over: Over<T::Value>,
    band: Band,
) -> bool {
    let values = chart.value_view();
    let Some(patches) = bezier_cells(&values) else {
        return false;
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
        return false;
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
    rises(cells.collect(), over, band)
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

/// **Whether the height has no least point at or below the plane inside a
/// spline**, a chart or a curve (a cell of degree nought along `v`), over
/// its Bézier `cells`.
///
/// A cell answers for its inner points in one of two ways:
///
/// - its control heights are none below the plane, and enough of them above
///   it that the height is nought on its [`Side::End`]s alone;
/// - the height's rise along one channel keeps one sign, and is nought on
///   the ends alone, so no point has a level tangent. That holds across a
///   [`Side::Smooth`] side. On a crease only the rise along it is read,
///   which both cells share.
///
/// Each is a Bernstein form with no coefficient past nought the wrong way:
/// inside the cell it is above nought where one coefficient is, and on a side
/// or at a corner where one there is. A cell that neither answers for is
/// halved, down to the band and up to [`MOST_CELLS`].
fn rises<T: Decide<Value = T>>(mut open: Vec<Cell<T>>, over: Over<T>, band: Band) -> bool {
    let mut visits = 0;
    let mut wanting = Wanting::default();
    while let Some(cell) = open.pop() {
        visits += 1;
        if visits > MOST_CELLS {
            wanting.rests();
            return false;
        }
        if cell.is_clear(over, band, &mut wanting) {
            continue;
        }
        let extent = cell.patch.extent();
        if extent.is_nan() || extent <= band.escalate() {
            wanting.rests();
            return false;
        }
        open.extend(cell.halved());
    }
    true
}

impl<T: Decide<Value = T>> Cell<T> {
    fn is_clear(&self, over: Over<T>, band: Band, wanting: &mut Wanting) -> bool {
        let (pu, pv) = (self.patch.pu, self.patch.pv);
        let net = Heights::of(&self.patch, over);
        let [ulo, uhi, vlo, vhi] = self.sides;
        let crease = |a: Side, b: Side| a == Side::Crease || b == Side::Crease;
        let mut keeps = |form: &[T], (n, m): (usize, usize), either: bool| {
            let read = |&x: &T| {
                let read = one_sided(
                    StandsOnRead::Rise,
                    Margin::of(x),
                    band,
                    "a cell not shown clear by its height or its rise is halved",
                );
                wanting.note(&read);
                read.shows()
            };
            let signs: Vec<Option<Sign>> = form.iter().map(read).collect();
            self.one_way(&signs, (n, m), Sign::Positive)
                || (either && self.one_way(&signs, (n, m), Sign::Negative))
        };
        keeps(&net.heights(), (pu + 1, pv + 1), false)
            || (pu > 0 && !crease(ulo, uhi) && {
                let (form, size) = net.rise(true);
                keeps(&form, size, true)
            })
            || (pv > 0 && !crease(vlo, vhi) && {
                let (form, size) = net.rise(false);
                keeps(&form, size, true)
            })
    }

    /// Whether the Bernstein form of `signs`, `n` by `m` and row-major in
    /// `u`, is of sign `way` at every point of the cell off its
    /// [`Side::End`]s.
    fn one_way(&self, signs: &[Option<Sign>], (n, m): (usize, usize), way: Sign) -> bool {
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
    T::from_f64(n as f64)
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
