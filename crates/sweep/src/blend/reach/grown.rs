//! **The reach of a band with no axis**: a blend grown from its edges
//! ([`geom_brep::growth`]), read against the rest of the body.
//!
//! The band's region and its two strips are held in boxes, each about a
//! piece of the growth: a range of stations, of radii and of places along
//! the arc. A box is clear of an obstacle where a lower bound of the
//! distance between them is positive; one that is not is halved, until it
//! is clear, or too fine, or the [`super::CELL_BUDGET`] of the readings
//! that settle one refusal is spent ([`super::clearance`]). So nothing is
//! read at a sample, and what is not shown clear refuses as a bound.
//!
//! It ends in selections alone, so it runs on the value channel, where a
//! box's corners are places ([`super::box_corner`]).
//!
//! # What is read, and what is not
//!
//! - **Every face, but the supports.** The region lies on the ball's side
//!   of the whole of each support, and meets it in the strip its contacts
//!   sweep and nowhere else ([`geom_brep::growth::Region`]). So a face on a
//!   support's surface, a support across a wall seam or another stretch of
//!   the same wall, is met by the region in the strip or not at all, however
//!   it comes back, and whether the strip stays on the supports is the
//!   strips' own question, next. The one surface that has another part is a
//!   cone, whose far nappe no distance here speaks for: beside a cone only
//!   the supports themselves are left out, each on the edge's own nappe.
//! - **Every edge of the supports against the strip on it, but the run's
//!   own.** A strip begins at the run's edges, inside the supports, and
//!   meets the other support nowhere else. If it is clear of every other
//!   edge that bounds the supports, it never leaves them.
//! - **A cut that ends on the run is read past the trim alone.** It is an
//!   edge between two of the supports, or a slit in one: a wall's seam. The
//!   strip crosses it by construction, and passes from support to support.
//!   So its stretch from there to the trim is left out, and it has to be
//!   clear from there on. One that never leaves the strip, or comes back,
//!   refuses.
//! - **The edges of a run are not told apart.** They go on into each other
//!   over the same two surfaces, so one growth goes through the vertices
//!   between them, and there is no neighbouring region to leave out.
//!   Where an open run ends nothing is left out either: the faces it ends in
//!   touch its region, and it refuses.
//! - **Other bands of the request are read against each other**, region
//!   against region, which reads their strips as well.
//!
//! *Not yet*: an open run, and a chain that changes its supports, whose
//! bands each meet the next one's supports, refuse as a bound; a chamfer's
//! band has no region to read (`Growth::region`) and refuses; and nothing
//! reads whether one band runs into a far part of itself
//! (`work/canal/a-grown-bands-far-parts-are-not-read-against-each-other.md`).

use geom::cover::{BoxAxes, Cover, ParamWindow, Site};
use geom::{Curve3, Surface};
use geom_brep::Convexity;
use geom_brep::growth::{Growth, Piece, Region};
use geom_core::interval::{certified_hi, certified_lo};
use geom_core::k_stats::TestSite;
use geom_core::scalar_map::MapScalar;
use geom_core::work::{Allowed, Counter};
use geom_core::{Band, Bounds, Decide, Interval, Point3, Real, Sign, Vec3};
use topo::{Body, EdgeKey, EntityId, FaceBoxes, FaceKey, VertexKey};

use super::super::BlendError;
use super::super::surgery::{ring_clearance, unbuilt_geometry, unresolved, unwalked};
use super::super::trihedron::faces_of;
use super::{
    CELL_BUDGET, Cell, Cleared, FACE_CELL_FINE, Reading, STRIP_FACES, Unclear, carrier_value,
    clearance, clearance_sign, fine, off_surface, point_value, surface_key, surface_of,
    uncertified,
};

const PAST_THE_TRIM: TestSite = TestSite::new(
    "blend_reach_past_the_trim",
    "a piece of a support's edge lies surely past the trim",
);
const EDGE_PIECE_FINE: TestSite = TestSite::new(
    "blend_reach_edge_piece_fine",
    "a piece of a support's edge is too fine to halve",
);

/// **One band of a request**: a run of edges that go on into each other
/// over one pair of surfaces.
#[derive(Clone, Copy, Debug)]
#[cfg_attr(
    not(any(test, feature = "test-support")),
    allow(
        unreachable_pub,
        reason = "`pub` for the test support's re-export, which the feature opens"
    )
)]
pub struct GrownBand<'a> {
    /// What the whole run grows into.
    pub growth: &'a Growth,
    /// The edge that a refusal of the band names.
    pub named: EdgeKey,
    /// The run's edges.
    pub edges: &'a [EdgeKey],
    /// The faces it rests on, those on each surface together, in the
    /// growth's order of supports.
    pub supports: [&'a [FaceKey]; 2],
    /// Its convexity.
    pub convexity: Convexity,
}

impl GrownBand<'_> {
    fn region(&self) -> Result<&Region, BlendError> {
        self.growth.region().ok_or_else(|| {
            unbuilt_geometry(
                EntityId::Edge(self.named),
                "the reach of a chamfer's band with no closed form",
            )
        })
    }
}

/// The corners of a piece's box; poison, which nothing clears, where it
/// has none.
fn corners(x: Point3<Interval>) -> ([f64; 3], [f64; 3]) {
    let ends = [x.x, x.y, x.z].map(|x| x.ends().map_or((f64::NAN, f64::NAN), |e| (e.lo(), e.hi())));
    (ends.map(|e| e.0), ends.map(|e| e.1))
}

/// **A piece of a region as one obstacle's walk reads it**, `gap` a lower
/// bound of their distance over a cell.
// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: the reach
// meter, deciding only the meter's own question
fn reading<T: Real<Value = T> + Bounds>(
    region: &Region,
    piece: &Piece,
    gap: impl FnOnce(&Cell<T>) -> T,
) -> Reading<T, Piece> {
    let (lo, hi) = corners(region.hold(piece));
    let cell = Cell::<T>::new(lo, hi);
    let gap = gap(&cell);
    let halves = region.halves(piece);
    Reading {
        inner: gap,
        off: None,
        clear: gap,
        width: certified_hi(cell.lever),
        narrower: true,
        halves,
    }
}

/// What a strip has to be clear of: a point, or a piece of an edge, `None`
/// where that has no cover, which nothing clears.
enum Obstacle<T: Real> {
    Point(Point3<T>),
    Edge(Option<Cover<T>>),
}

impl<T: Decide> Obstacle<T> {
    fn gap(&self, cell: &Cell<T>) -> T {
        match self {
            Self::Point(p) => super::nearest(*p, cell),
            Self::Edge(None) => T::zero() - cell.lever,
            Self::Edge(Some(c)) => c.distance_range(&Site::Point(cell.c)).0 - cell.lever,
        }
    }
}

/// **The windows of an edge of `support` not shown past the trim** by
/// [`Region::beyond`], in order. `leaves` says at which of the edge's ends
/// it runs out of the strip it crosses: the stretch from there to the first
/// piece past the trim is left out, where there is one.
// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: the reach
// meter, deciding only the meter's own question
fn beside_the_trim<T: Decide + Bounds>(
    region: &Region,
    support: usize,
    (carrier, window): (&Curve3<T>, (T, T)),
    leaves: [bool; 2],
    band: Band,
) -> Vec<(T, T)> {
    // Depth first and from the front, so that what is left is in order.
    let mut stack = vec![window];
    let mut left = Vec::new();
    let mut work = Counter::new(Allowed::fixed(CELL_BUDGET));
    // Where, in `left`, the pieces past the trim fall.
    let mut past: Vec<usize> = Vec::new();
    while let Some((a, b)) = stack.pop() {
        // A support's edge piece read past the trim over its box: a looser box reads fewer pieces past it, which go on to the strip's own reading
        let boxed = carrier
            .cover_over(ParamWindow::new(a, b))
            .ok()
            .map(|c| c.box_in(&BoxAxes::World));
        let (reads, fine_here) = boxed.map_or((None, true), |(lo, hi)| {
            let x = [(lo.x, hi.x), (lo.y, hi.y), (lo.z, hi.z)]
                .map(|(lo, hi)| Interval::from_bounds(certified_lo(lo), certified_hi(hi)));
            let x = Point3::new(x[0], x[1], x[2]);
            let long = certified_hi((hi - lo).norm());
            (
                Some(region.beyond(support, x)),
                fine(EDGE_PIECE_FINE, long, band),
            )
        });
        if reads.is_some_and(|m| super::sure(PAST_THE_TRIM, m, band)) {
            past.push(left.len());
            continue;
        }
        if work.admits(1) {
            work.spend(1);
        }
        let short = reads.is_some_and(|m| m.ends().is_some_and(|m| m.hi() < 0.0));
        if short || fine_here || !work.admits(1) {
            left.push((a, b));
            continue;
        }
        let mid = geom::mid_param(a, b);
        stack.push((mid, b));
        stack.push((a, mid));
    }
    if let (Some(&first), Some(&last)) = (past.first(), past.last()) {
        let to = if leaves[1] { last } else { left.len() };
        let from = if leaves[0] { first } else { 0 };
        left.truncate(to);
        left.drain(..from.min(to));
    }
    // Windows that meet are one: the strip is cut against it, and not it.
    left.into_iter().fold(Vec::new(), |mut runs, (a, b)| {
        match runs.last_mut() {
            Some((_, end)) if certified_hi(a - *end) <= 0.0 => *end = b,
            _ => runs.push((a, b)),
        }
        runs
    })
}

/// **Whether each strip stays on its supports** (module docs): the strip
/// against every edge of them but the run's.
// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: the reach
// meter, deciding only the meter's own question
fn strips<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    b: &GrownBand<'_>,
    region: &Region,
    band: Band,
) -> Result<(), BlendError>
where
    T::Value: Bounds,
{
    let mut on_the_run: Vec<VertexKey> = Vec::new();
    for &e in b.edges {
        let (v0, v1) = body
            .edge_vertices(e)
            .ok_or_else(|| unresolved(EntityId::Edge(e), "a run's edge's ends"))?;
        on_the_run.extend([v0, v1]);
    }
    for (i, faces) in b.supports.iter().enumerate() {
        let mut seen: Vec<EdgeKey> = Vec::new();
        for &face in *faces {
            let f = body
                .face(face)
                .ok_or_else(|| unresolved(EntityId::Face(face), "a band's support"))?;
            let mut obstacles: Vec<Obstacle<T::Value>> = Vec::new();
            for (lp, l, _) in f.loops() {
                let first = match l.boundary {
                    topo::LoopBoundary::Cycle { first } => first,
                    topo::LoopBoundary::Empty { vertex } => {
                        obstacles.push(Obstacle::Point(point_value(body, vertex)?));
                        continue;
                    }
                };
                for he in body
                    .loop_cycle(first)
                    .ok_or_else(|| unwalked(EntityId::Loop(lp), "a support's cycle"))?
                {
                    let edge = body
                        .get_half_edge(he)
                        .ok_or_else(|| unresolved(EntityId::HalfEdge(he), "a support's boundary"))?
                        .edge;
                    if b.edges.contains(&edge) || seen.contains(&edge) {
                        continue;
                    }
                    seen.push(edge);
                    let (carrier, t0, t1) = carrier_value(body, edge)?;
                    let across = faces_of(body, edge)?;
                    let cut = across.iter().all(|f| faces.contains(f));
                    let (v0, v1) = body
                        .edge_vertices(edge)
                        .ok_or_else(|| unresolved(EntityId::Edge(edge), "a support edge's ends"))?;
                    let leaves = [v0, v1].map(|v| cut && on_the_run.contains(&v));
                    for (a, b) in beside_the_trim(region, i, (&carrier, (t0, t1)), leaves, band) {
                        // A support's edge read against the strip: a looser cover stands nearer and refuses as a bound
                        let cover = carrier.cover_over(ParamWindow::new(a, b)).ok();
                        obstacles.push(Obstacle::Edge(cover));
                    }
                }
            }
            let strip = region.strip(i);
            let roots = (0..obstacles.len()).flat_map(|o| strip.iter().map(move |p| (o, *p)));
            let read = |&(o, piece): &(usize, Piece)| {
                let r = reading(region, &piece, |cell| obstacles[o].gap(cell));
                Reading {
                    inner: r.inner,
                    off: r.off,
                    clear: r.clear,
                    width: r.width,
                    halves: r.halves.map(|h| (o, h)),
                    narrower: r.narrower,
                }
            };
            let cells = Allowed::fixed(CELL_BUDGET);
            let clear = clearance(roots, FACE_CELL_FINE, |p| *p, read, cells, band);
            ring_clearance(face, b.convexity, clear.bound, true, band)?;
        }
    }
    Ok(())
}

/// **Every band of a request against the rest of the body** (module docs),
/// before any mutation: each one's strips on its supports, its region
/// against every face that is not one, and against the other bands.
///
/// # Errors
///
/// [`BlendError::RingClearance`] for a support without shown room for its
/// trim; [`BlendError::FaceClearance`] for a face, or another band, not
/// shown clear of the region; each as a bound. [`BlendError::Escalated`]
/// for an in-band margin, [`BlendError::ReachSpent`] for either of these
/// where a cap left the reading open, and [`BlendError::BodyNotIntact`] for a
/// body the reach cannot read.
// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: the reach
// meter, deciding only the meter's own question
#[cfg_attr(
    not(any(test, feature = "test-support")),
    allow(
        unreachable_pub,
        reason = "`pub` for the test support's re-export, which the feature opens"
    )
)]
pub fn grown_reach<T: geom_brep::ScalarLanes + Bounds>(
    body: &Body<T>,
    bands: &[GrownBand<'_>],
    band: Band,
) -> Result<(), BlendError> {
    T::on_value(BandReadings {
        body,
        bands,
        boxes: FaceBoxes::of(body, band),
        band,
    })
}

/// [`grown_reach`]'s readings, on the value channel.
struct BandReadings<'a, T: Real> {
    body: &'a Body<T>,
    bands: &'a [GrownBand<'a>],
    boxes: FaceBoxes,
    band: Band,
}

impl<T: geom_brep::ScalarLanes> geom_core::BracketHalf<T::Value> for BandReadings<'_, T> {
    type Out = Result<(), BlendError>;

    fn run(self) -> Self::Out
    where
        T::Value: Bounds,
    {
        read_bands(self)
    }
}

// The reach meter, deciding only the meter's own question, on the value channel of
// `grown_reach`'s scalar.
fn read_bands<T: geom_brep::ScalarLanes>(
    BandReadings {
        body,
        bands,
        boxes,
        band,
    }: BandReadings<'_, T>,
) -> Result<(), BlendError>
where
    T::Value: Bounds,
{
    let regions = bands
        .iter()
        .map(GrownBand::region)
        .collect::<Result<Vec<_>, _>>()?;
    for (b, region) in bands.iter().zip(&regions) {
        strips(body, b, region, band)?;
    }
    let mut unclear = Unclear::new();
    let mut settle =
        |clear: Cleared<'_, T::Value>, at: EntityId, chain: Convexity| -> Result<(), BlendError> {
            let bound = clear.bound;
            let (sign, open) = clearance_sign(clear, at, chain, band)?;
            if sign != Sign::Positive {
                let out = unclear.told(open);
                unclear.bound(bound, uncertified(bound, sign, out, (at, chain), band));
            }
            Ok(())
        };
    for (k, (b, region)) in bands.iter().zip(&regions).enumerate() {
        // The support surfaces that have no other part (module docs).
        let mut whole = Vec::new();
        for &f in b.supports.iter().copied().flatten() {
            if !matches!(surface_of(body, f)?, Surface::Cone { .. }) {
                whole.push(surface_key(body, f)?);
            }
        }
        let hull = hull(region);
        for (_, face, fbox) in boxes.meeting(STRIP_FACES, hull.0, hull.1) {
            if b.supports.iter().any(|s| s.contains(&face))
                || whole.contains(&surface_key(body, face)?)
            {
                continue;
            }
            let surface = surface_of(body, face)?.projected();
            // cover-reader: refuses — a face against a band's region: a looser cover stands nearer and refuses as a bound
            let cover = topo::face_cover(body, face, band).ok();
            let gap = |cell: &Cell<T::Value>| {
                let near = off_box(cell, &fbox);
                let near = off_surface(&surface, cell).map_or(near, |off| off.max(near));
                if super::sure(super::CELL_CLEAR, near, band) {
                    return near;
                }
                cover.as_ref().map_or(near, |c| {
                    // cover-reader: refuses — as above
                    let (at, lever) = beside(cell);
                    let site = Site::Point(super::box_corner::<T>(at));
                    let from = topo::face_nearest(body, face, c, &site, band);
                    near.max(from.without_tangent() - lever)
                })
            };
            let read = |piece: &Piece| reading(region, piece, gap);
            let cells = Allowed::fixed(CELL_BUDGET);
            let clear = clearance(region.pieces(), FACE_CELL_FINE, |p| *p, read, cells, band);
            settle(clear, EntityId::Face(face), b.convexity)?;
        }
        for (other, their) in bands.iter().zip(&regions).skip(k + 1) {
            settle(
                regions_clear(region, their, band),
                EntityId::Edge(other.named),
                b.convexity,
            )?;
        }
    }
    unclear.verdict().map(|_| ())
}

/// A box about a region.
fn hull(region: &Region) -> ([f64; 3], [f64; 3]) {
    region
        .pieces()
        .iter()
        .map(|p| corners(region.hold(p)))
        .reduce(|(alo, ahi), (blo, bhi)| {
            // `<` keeps a poison corner, which prunes nothing.
            let pick = |a: f64, b: f64, take: bool| if take || b.is_nan() { b } else { a };
            (
                core::array::from_fn(|k| pick(alo[k], blo[k], blo[k] < alo[k])),
                core::array::from_fn(|k| pick(ahi[k], bhi[k], bhi[k] > ahi[k])),
            )
        })
        .unwrap_or(([f64::NAN; 3], [f64::NAN; 3]))
}

/// The place in the middle of a cell, and how far from it any point of the
/// cell is at most: for a reading of the body's own numbers, which is at
/// their scalar and not the cell's.
// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: the reach
// meter, deciding only the meter's own question
fn beside<T: Real<Value = T> + Bounds>(cell: &Cell<T>) -> ([f64; 3], T) {
    let (lo, hi) = (cell.lo.to_array(), cell.hi.to_array());
    let at: [f64; 3] =
        core::array::from_fn(|k| geom::mid_param(certified_lo(lo[k]), certified_hi(hi[k])));
    let middle = super::box_corner::<T>(at);
    let far = |lo: T, hi: T, at: T| (at - lo).max(hi - at);
    let lever = Vec3::new(
        far(cell.lo.x, cell.hi.x, middle.x),
        far(cell.lo.y, cell.hi.y, middle.y),
        far(cell.lo.z, cell.hi.z, middle.z),
    );
    (at, lever.norm())
}

/// How far a cell is from a box, along the axis they are furthest apart on:
/// at most the distance between them.
fn off_box<T: Real<Value = T>>(cell: &Cell<T>, (lo, hi): &([f64; 3], [f64; 3])) -> T {
    let (lo, hi) = (super::box_corner::<T>(*lo), super::box_corner::<T>(*hi));
    let along = |lo: T, hi: T, to: (T, T)| (lo - to.1).max(to.0 - hi);
    along(cell.lo.x, cell.hi.x, (lo.x, hi.x))
        .max(along(cell.lo.y, cell.hi.y, (lo.y, hi.y)))
        .max(along(cell.lo.z, cell.hi.z, (lo.z, hi.z)))
}

/// **The least bound of the distance between two regions**, over pairs of
/// their pieces, the longer of a pair halved. A piece of `a` clear of the
/// whole of `b`'s box is read against that alone.
// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: the reach
// meter, deciding only the meter's own question
fn regions_clear<'a, T: Real<Value = T> + Bounds>(
    a: &'a Region,
    b: &'a Region,
    band: Band,
) -> Cleared<'a, T> {
    let whole = hull(b);
    let theirs = b.pieces();
    let against = |p: &Piece, q: &([f64; 3], [f64; 3])| {
        let (lo, hi) = corners(a.hold(p));
        let cell = Cell::<T>::new(lo, hi);
        (off_box(&cell, q), certified_hi(cell.lever))
    };
    let mut far: Option<T> = None;
    let mut roots = Vec::new();
    for p in a.pieces() {
        let (gap, _) = against(&p, &whole);
        if super::sure(super::CELL_CLEAR, gap, band) {
            far = Some(far.map_or(gap, |f| f.min(gap)));
        } else {
            roots.extend(theirs.iter().map(|q| (p, *q)));
        }
    }
    let read = move |&(p, q): &(Piece, Piece)| {
        let their = corners(b.hold(&q));
        let (gap, mine) = against(&p, &their);
        let other = certified_hi(Cell::<T>::new(their.0, their.1).lever);
        Reading {
            inner: gap,
            off: None,
            clear: gap,
            width: mine.max(other),
            halves: if other > mine {
                b.halves(&q).map(|q| (p, q))
            } else {
                a.halves(&p).map(|p| (p, q))
            },
            narrower: true,
        }
    };
    let cells = Allowed::fixed(CELL_BUDGET);
    let near = clearance(roots, FACE_CELL_FINE, |p| *p, read, cells, band);
    Cleared {
        bound: far.map_or(near.bound, |f| f.min(near.bound)),
        open: near.open,
    }
}
