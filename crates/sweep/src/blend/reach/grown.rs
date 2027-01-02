//! **The reach of a band with no axis**: a blend grown from its edges
//! ([`geom_brep::growth`]), read against the rest of the body.
//!
//! The band's region and its two strips are held in boxes, each about a
//! piece of the growth: a range of stations, of radii and of places along
//! the arc. A box is clear of an obstacle where a lower bound of the
//! distance between them is positive; one that is not is halved, until it
//! is clear, or too fine, or the obstacle's budget is spent ([`budget`]). So
//! nothing is read at a sample, and what is not shown clear refuses as a
//! bound.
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
//!   cone ([`spoken_for`]).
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
//!   Where an open run ends nothing is left out either: some edge that is
//!   no cut goes on from its last vertex, and touches the strip there, so it
//!   refuses. That refusal is what stands for the end. The region stops
//!   near the plane square to the edge, and a band that runs into a leaning
//!   face goes past it, so whoever lets an open run through has to read
//!   what is past it first.
//! - **Other bands of the request are read against each other**, region
//!   against region, which reads their strips as well. One read in closed
//!   form is carved before, so here it is a face, and its trim an edge of the
//!   support ([`fitted`](super::super::fitted)).
//!
//! - **A face of another solid refuses nothing.** The blend of an assembly is
//!   the assembly of the pieces' blends (`docs/DESIGN.md`,
//!   `[operations.operators]`). Beside a band that takes material off it is
//!   not read; one that a band adding material is not shown clear of is that
//!   band's neighbour ([`Neighbour`]), whose overlap the blend settles or
//!   says it did not decide.
//! - **Two bands of two solids are read against each other where both add
//!   material**, since two fills can overlap with no wall of either solid in
//!   the other's fill. Two that are not shown clear are neighbours, as above.
//!
//! **Each reading is clear, or refuses as a bound; none is too close to
//! call.** What crosses the band at a point is cut down to boxes as small as
//! the tolerance, and a bound over those is as near nought as that of
//! something that only touches ([`or_a_bound`]). A refusal over a face or
//! another band says whether more work might have cleared it, as the exact
//! reach's does ([`Stop`](super::Stop)).
//!
//! **It is read on the value channel** ([`Real::Value`]): it ends in
//! selections, and a box's corners are places ([`box_corner`]). A face's
//! cover is the body's own, so its nearest is asked at the body's scalar and
//! read down.
//!
//! *Not yet*: an open run, and a chain that changes its supports, whose
//! bands each meet the next one's supports, refuse as a bound; a chamfer's
//! band has no region to read (`Growth::region`) and refuses; and nothing
//! reads whether one band runs into a far part of itself
//! (`work/canal/a-grown-bands-far-parts-are-not-read-against-each-other.md`).

use geom::Surface;
use geom_brep::Convexity;
use geom_brep::growth::{Growth, Piece, Region, Stretch};
use geom_core::k_stats::{CandidateRead, TestSite, mark_search, try_candidate};
use geom_core::scalar_map::MapScalar;
use geom_core::work::{Allowed, Cap, Counted};
use geom_core::{
    Band, Bounds, BracketHalf, Decide, Interval, Margin, Point3, Real, Sign, Tol, Vec3,
};
use topo::{Body, EdgeKey, EntityId, FaceBoxes, FaceKey, VertexKey};

use super::super::battery::ball_side;
use super::super::chain::Meet;
use super::super::grown::{end_of, run};
use super::super::surgery::{ring_clearance, unbuilt_geometry, unresolved, unwalked};
use super::super::trihedron::faces_of;
use super::super::{BlendDecision, BlendError, BlendSite, classify};
use super::Neighbour;
use super::{
    CELL_BUDGET, Cell, Cleared, Corners, FACE_CELL_FINE, Reading, STRIP_BANDS, STRIP_FACES,
    Unclear, box_corner, carrier_value, certified_hi, clearance, fine, off_surface, surface_key,
    surface_of, uncertified,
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
/// over one pair of surfaces, and what the whole of it grows into.
#[derive(Clone, Debug)]
pub struct GrownBand<'a> {
    region: &'a Region,
    /// The run's edge that a refusal names.
    named: EdgeKey,
    edges: Vec<EdgeKey>,
    /// The faces it rests on, those on each surface together, in the
    /// growth's order of supports.
    supports: [Vec<FaceKey>; 2],
    convexity: Convexity,
}

impl<'a> GrownBand<'a> {
    /// The solid whose edges it is over.
    fn solid<T: Real>(&self, body: &Body<T>) -> Option<topo::SolidKey> {
        body.solid_of_face(self.supports[0][0])
    }

    /// The band of `edges`, a run of `body` that `growth` went over, `named`
    /// the one among them that a refusal names.
    ///
    /// # Errors
    ///
    /// [`BlendError::UnsupportedGeometry`] where the edges are not one run,
    /// where the growth is of any other stretch, support or side than
    /// theirs, and for a chamfer's growth, whose region is not kept.
    // bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: reads no
    // bracket, and carries the bound to the run and the growth that do
    pub fn of<T: geom_brep::ScalarLanes + topo::AtRestPolicy + Bounds>(
        body: &Body<T>,
        (named, edges): (EdgeKey, &[EdgeKey]),
        growth: &'a Growth,
        band: Band,
    ) -> Result<Self, BlendError> {
        let at = EntityId::Edge(named);
        let region = growth.region().ok_or_else(|| {
            unbuilt_geometry(at, "the reach of a chamfer's band with no closed form")
        })?;
        let meets: Vec<Meet> = edges.iter().copied().map(Meet::Edge).collect();
        let (footing, parts) = run(body, &meets, named, band)
            .filter(|(_, parts)| {
                let held = |e: &EdgeKey| parts.iter().any(|p| p.edge == *e);
                parts.len() == edges.len() && edges.iter().all(held)
            })
            .ok_or_else(|| unbuilt_geometry(at, "a band over edges that are not one run"))?;
        // The places the growth may have started from, and gone to: either
        // end of an open run, and any vertex of a closed one, as the carrier
        // of either edge there says it.
        let ends = parts
            .iter()
            .map(|part| end_of(body, part, false).zip(end_of(body, part, true)))
            .collect::<Option<Vec<_>>>()
            .ok_or_else(|| unresolved(EntityId::Edge(named), "a run's edge's carrier"))?;
        let place = |p: Point3<T>| p.map(|x| x.without_tangent());
        let stretch = |(from, toward): (Point3<T>, Vec3<T>), to: Option<Point3<T>>| Stretch {
            from: place(from),
            toward: toward.map(|x| x.without_tangent()),
            to: to.map(place),
        };
        let closed = parts.first().map(|p| p.ends[0]) == parts.last().map(|p| p.ends[1]);
        let told: Vec<Stretch<T::Value>> = match (ends.first(), ends.last()) {
            _ if closed => ends
                .iter()
                .flat_map(|&(a, b)| [a, b])
                .map(|at| stretch(at, None))
                .collect(),
            (Some(&(first, _)), Some(&(_, last))) => vec![
                stretch(first, Some(last.0)),
                stretch((last.0, -last.1), Some(first.0)),
            ],
            _ => Vec::new(),
        };
        let surfaces = [
            surface_of(body, parts[0].faces[0])?,
            surface_of(body, parts[0].faces[1])?,
        ];
        let sides = footing.senses.map(|s| ball_side(footing.convexity, s));
        let views = surfaces.each_ref().map(Surface::value_view);
        // The run's order of the two supports, or the other.
        let order = [[0, 1], [1, 0]]
            .into_iter()
            .find(|&[i, j]| {
                let supports = [&*views[i], &*views[j]];
                told.iter()
                    .any(|&edge| T::went_over(region, supports, [sides[i], sides[j]], edge))
            })
            .ok_or_else(|| {
                unbuilt_geometry(at, "a band whose growth went over other edges than its run")
            })?;
        let supports = order.map(|i| {
            let mut faces: Vec<FaceKey> = Vec::new();
            for part in &parts {
                if !faces.contains(&part.faces[i]) {
                    faces.push(part.faces[i]);
                }
            }
            faces
        });
        Ok(Self {
            region,
            named,
            edges: edges.to_vec(),
            supports,
            convexity: footing.convexity,
        })
    }

    fn at(&self) -> EntityId {
        EntityId::Edge(self.named)
    }
}

/// **What the cells of one reading may cost**: more with the edge's length
/// over the ball's radius, since an obstacle that runs beside the band is as
/// near all along it, and each stretch of it is cut as far as a short
/// band's. And room to go down once to each of `pieces`, since a growth is
/// cut finely where its supports are close, whatever stands beside it.
fn budget(region: &Region, pieces: usize) -> Allowed {
    let share = (region.slenderness() / SLENDER).clamp(1.0, MOST);
    // cast: a small count times at most `MOST`; a length that is no number
    // gives nought, and what is not read refuses
    let cells = (CELL_BUDGET.size() as f64 * share) as usize + 2 * pieces;
    Allowed::fixed(Cap::new(&PIECES, cells))
}

/// What [`budget`] counts.
const PIECES: Counted = Counted {
    name: "blend_grown_reach_pieces",
    unit: "pieces of a band beside an obstacle",
};

/// An edge this many radii long is read within one [`CELL_BUDGET`].
const SLENDER: f64 = 32.0;
/// The most [`CELL_BUDGET`]s an edge is read within.
const MOST: f64 = 128.0;

/// The corners of a piece's box; poison, which nothing clears, where it
/// has none.
fn corners(x: Point3<Interval>) -> Corners {
    let ends = [x.x, x.y, x.z].map(|x| x.ends().map_or((f64::NAN, f64::NAN), |e| (e.lo(), e.hi())));
    (ends.map(|e| e.0), ends.map(|e| e.1))
}

/// How far two boxes are apart along the axis they are furthest apart on:
/// at most the distance between them.
fn apart<T: Real>(a: &Corners, b: &Corners) -> T {
    let [alo, ahi, blo, bhi] = [a.0, a.1, b.0, b.1].map(box_corner::<T>);
    let (p, q) = (alo - bhi, blo - ahi);
    (p.x.max(q.x)).max(p.y.max(q.y)).max(p.z.max(q.z))
}

/// **A run of a region's pieces**, halved down to each piece, with a box
/// about it, so that what is far from all of them is cleared in one read.
struct Run {
    hull: Corners,
    pieces: usize,
    of: Of,
}

/// A region's own pieces, with the region they are read of.
#[derive(Clone, Copy)]
struct Swept<'a> {
    region: &'a Region,
    run: &'a Run,
}

impl Swept<'_> {
    fn budget(&self) -> Allowed {
        budget(self.region, self.run.pieces)
    }
}

enum Of {
    Piece(Box<Piece>),
    Runs(Box<[Run; 2]>),
}

impl Run {
    /// [`Self::of`], `at` what a refusal names.
    fn at(at: EntityId, region: &Region, pieces: &[Piece]) -> Result<Self, BlendError> {
        Self::of(region, pieces).ok_or_else(|| unresolved(at, "a band's region"))
    }

    /// `None` for no pieces.
    fn of(region: &Region, pieces: &[Piece]) -> Option<Self> {
        let (hull, of) = match pieces {
            [] => return None,
            [one] => (corners(region.hold(one)), Of::Piece(Box::new(*one))),
            _ => {
                let (a, b) = pieces.split_at(pieces.len() / 2);
                let (a, b) = (Self::of(region, a)?, Self::of(region, b)?);
                (about(&a.hull, &b.hull), Of::Runs(Box::new([a, b])))
            }
        };
        Some(Self {
            hull,
            pieces: pieces.len(),
            of,
        })
    }
}

/// A run, or a piece cut from one.
#[derive(Clone)]
enum Part<'a> {
    Run(&'a Run),
    Cut(Box<Piece>),
}

impl<'a> Part<'a> {
    fn hull(&self, region: &Region) -> Corners {
        match self {
            Self::Run(run) => run.hull,
            Self::Cut(piece) => corners(region.hold(piece)),
        }
    }

    fn halves(&self, region: &Region) -> [Self; 2] {
        let cut = |p: &Piece| region.halves(p).map(|p| Part::Cut(Box::new(p)));
        match self {
            Self::Run(run) => match &run.of {
                Of::Piece(piece) => cut(piece),
                Of::Runs(two) => {
                    let two: &'a [Run; 2] = two;
                    [Self::Run(&two[0]), Self::Run(&two[1])]
                }
            },
            Self::Cut(piece) => cut(piece),
        }
    }
}

/// The box about two; poison, which nothing clears, where either is.
fn about(a: &Corners, b: &Corners) -> Corners {
    let pick = |x: f64, y: f64, y_out: bool| {
        if y_out || y.is_nan() { y } else { x }
    };
    (
        core::array::from_fn(|k| pick(a.0[k], b.0[k], b.0[k] < a.0[k])),
        core::array::from_fn(|k| pick(a.1[k], b.1[k], b.1[k] > a.1[k])),
    )
}

/// **A run read against one obstacle**, `gap` a lower bound of their
/// distance over a cell.
// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: the reach
// meter, deciding only the meter's own question
fn least_gap<'a, T: Decide<Value = T> + Bounds>(
    swept: Swept<'a>,
    gap: impl Fn(&Corners, &Cell<T>) -> T + 'a,
    band: Band,
) -> Cleared<'a, T> {
    let Swept { region, run } = swept;
    let read = move |part: &Part<'a>| {
        let hull = part.hull(region);
        let cell = Cell::<T>::new(hull.0, hull.1);
        reading(
            gap(&hull, &cell),
            certified_hi(cell.lever),
            part.halves(region),
        )
    };
    let all = Part::Run(run);
    clearance(all, FACE_CELL_FINE, Part::clone, read, swept.budget(), band)
}

/// What the walk takes of a cell `gap` away from the obstacle. A piece is cut
/// below any band's width long before the `f64` grid gives it back.
fn reading<T: Copy, P>(gap: T, width: f64, halves: [P; 2]) -> Reading<T, P> {
    Reading {
        inner: gap,
        off: None,
        clear: gap,
        width,
        halves,
        narrower: true,
    }
}

/// **The windows of an edge of `support` not shown past the trim** by
/// [`Region::beyond`], in order. `leaves` says at which of the edge's ends
/// it runs out of the strip it crosses: the stretch from there to the first
/// piece past the trim is left out, where there is one. Nothing is left out
/// once the edge's budget is spent: a window kept whole then may hold a
/// stretch that leaves the strip and comes back.
// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: the reach
// meter, deciding only the meter's own question
fn beside_the_trim<T: Decide<Value = T> + Bounds>(
    region: &Region,
    support: usize,
    (carrier, window): (&geom::Curve3<T>, (T, T)),
    leaves: [bool; 2],
    band: Band,
) -> Vec<(T, T)> {
    // Depth first and from the front, so that what is left is in order.
    let mut stack = vec![window];
    let (mut left, mut spent) = (Vec::new(), 0);
    // Where, in `left`, the pieces past the trim fall.
    let mut past: Vec<usize> = Vec::new();
    let search = geom_core::work::Search::open();
    while let Some((a, b)) = stack.pop() {
        search.round();
        // A support's edge piece read past the trim over its box: a looser
        // box reads fewer pieces past it, which go on to the strip's own
        // reading.
        let boxed = carrier
            .cover_over(geom::cover::ParamWindow::new(a, b))
            .ok()
            .map(|c| c.box_in(&super::BoxAxes::World));
        let (reads, fine_here) = boxed.map_or((None, true), |(lo, hi)| {
            let x = [(lo.x, hi.x), (lo.y, hi.y), (lo.z, hi.z)]
                .map(|(lo, hi)| Interval::from_bounds(super::certified_lo(lo), certified_hi(hi)));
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
        spent += 1;
        let short = reads.is_some_and(|m| m.ends().is_some_and(|m| m.hi() < 0.0));
        if short || fine_here || spent >= CELL_BUDGET.size() {
            left.push((a, b));
            continue;
        }
        let mid = geom::mid_param(a, b);
        stack.push((mid, b));
        stack.push((a, mid));
    }
    if spent < CELL_BUDGET.size()
        && let (Some(&first), Some(&last)) = (past.first(), past.last())
    {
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
    band: Band,
) -> Result<(), BlendError>
where
    T::Value: Bounds,
{
    let region = b.region;
    let mut on_the_run: Vec<VertexKey> = Vec::new();
    for &e in &b.edges {
        let (v0, v1) = body
            .edge_vertices(e)
            .ok_or_else(|| unresolved(EntityId::Edge(e), "a run's edge's ends"))?;
        on_the_run.extend([v0, v1]);
    }
    for (i, faces) in b.supports.iter().enumerate() {
        let mut seen: Vec<EdgeKey> = Vec::new();
        let strip = Run::at(b.at(), region, &region.strip(i))?;
        let strip = Swept {
            region,
            run: &strip,
        };
        for &face in faces {
            let f = body
                .face(face)
                .ok_or_else(|| unresolved(EntityId::Face(face), "a band's support"))?;
            let read = |gap: &dyn Fn(&Cell<T::Value>) -> T::Value| {
                let clear = least_gap(strip, |_: &Corners, cell: &Cell<_>| gap(cell), band);
                let bound = or_a_bound(clear.bound, band);
                ring_clearance(face, b.convexity, bound, true, band)
            };
            for (lp, l, _) in f.loops() {
                let first = match l.boundary {
                    topo::LoopBoundary::Cycle { first } => first,
                    topo::LoopBoundary::Empty { vertex } => {
                        let p = super::point_value(body, vertex)?;
                        read(&|cell| super::nearest(p, cell))?;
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
                        // A support's edge read against the strip: a looser
                        // cover stands nearer and refuses as a bound.
                        let cover = carrier.cover_over(geom::cover::ParamWindow::new(a, b)).ok();
                        read(&|cell| {
                            cover.as_ref().map_or_else(
                                || T::Value::zero() - cell.lever,
                                |c| {
                                    c.distance_range(&geom::cover::Site::Point(cell.c)).0
                                        - cell.lever
                                },
                            )
                        })?;
                    }
                }
            }
        }
    }
    Ok(())
}

/// A lower bound of a distance, as it is told: itself where it shows the
/// distance clear, and else no better than a definite shortfall, of which it
/// is as true. What refuses is that nothing was shown, however near nought
/// the bound came.
// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: the reach
// meter, deciding only the meter's own question
fn or_a_bound<T: Decide<Value = T> + Bounds>(bound: T, band: Band) -> T {
    if super::sure(super::CELL_CLEAR, bound, band) {
        return bound;
    }
    let width = band.escalate_width().at::<T>();
    bound.min(-(width + width))
}

/// A region's distance from `at`, from below, joins the request's verdict,
/// and is clear or left unread there.
// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: the reach
// meter, deciding only the meter's own question
fn settle<T: Decide<Value = T> + Bounds>(
    unclear: &mut Unclear<T>,
    clear: Cleared<'_, T>,
    (at, chain): (EntityId, Convexity),
    band: Band,
) -> Result<CandidateRead, BlendError> {
    let reached = clear.bound;
    let bound = or_a_bound(reached, band);
    let margin = Margin::of(bound);
    let sign = classify(BlendSite::Chain, BlendDecision::FaceClearance, margin, band)?;
    if sign == Sign::Positive {
        return Ok(CandidateRead::Clear);
    }
    let out = unclear.told(clear.open);
    // Out of work, what is told is where the work stopped.
    let told = if out.is_some() { reached } else { bound };
    unclear.bound(bound, uncertified(told, sign, out, (at, chain), band));
    Ok(CandidateRead::Unread)
}

/// **Every band of a request against the rest of the body** (module docs),
/// before any mutation: each one's strips on its supports, its region
/// against every face that is not one, and against the other bands.
///
/// # Errors
///
/// [`BlendError::RingClearance`] for a support without shown room for its
/// trim; [`BlendError::FaceClearance`] for a face, or another band, not
/// shown clear of the region, and [`BlendError::ReachSpent`] for one that
/// more work might have cleared; each as a bound. [`BlendError::Escalated`]
/// for a reading that is no number, and [`BlendError::BodyNotIntact`] for a
/// body the reach cannot read.
// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: the reach
// meter, deciding only the meter's own question
pub(crate) fn grown_neighbours<T: geom_brep::ScalarLanes + topo::AtRestPolicy + Bounds>(
    body: &Body<T>,
    bands: &[GrownBand<'_>],
    (band, tol): (Band, Tol),
) -> Result<Vec<Neighbour>, BlendError> {
    let met = T::on_value(BandReadings {
        body,
        boxes: FaceBoxes::of(body, band),
        bands,
        band,
    })?;
    let mut out: Vec<Neighbour> = Vec::new();
    for (b, met) in bands.iter().zip(met) {
        let own = b.solid(body);
        let mut note = |solid, face, overlaps| {
            let of_it = |n: &Neighbour| n.band == Meet::Edge(b.named) && n.solid == solid;
            if !out.iter().any(of_it) {
                out.push(Neighbour {
                    band: Meet::Edge(b.named),
                    solid,
                    face,
                    overlaps,
                });
            }
        };
        for face in met {
            if let Some(solid) = body.solid_of_face(face) {
                note(solid, face, false);
            }
        }
        // A solid none of whose faces is met holds the fill whole or none of
        // it, and the crease with it.
        if b.convexity == Convexity::Convex {
            continue;
        }
        let corner = body.edge_vertices(b.named).map(|(from, _)| from);
        let Some(at) = corner
            .and_then(|v| body.get_vertex(v))
            .and_then(|v| body.get_point(v.point))
        else {
            return Err(unresolved(
                EntityId::Edge(b.named),
                "a run's edge's first point",
            ));
        };
        for (solid, _) in body.solids().filter(|&(solid, _)| Some(solid) != own) {
            let overlaps = match topo::point_in_solid_of(body, solid, *at, band, tol) {
                Ok(topo::SolidContainment::Out) => continue,
                Ok(topo::SolidContainment::In) => true,
                Ok(topo::SolidContainment::OnBoundary) | Err(_) => false,
            };
            let faces = body.faces_of_solid(solid).unwrap_or_default();
            if let Some(&face) = faces.first() {
                note(solid, face, overlaps);
            }
        }
    }
    Ok(out)
}

/// [`grown_neighbours`], for a row that asks only whether the bands are clear.
///
/// # Errors
///
/// As there.
// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: as there
#[cfg(any(test, feature = "test-support"))]
pub fn grown_reach<T: geom_brep::ScalarLanes + topo::AtRestPolicy + Bounds>(
    body: &Body<T>,
    bands: &[GrownBand<'_>],
    at: (Band, Tol),
) -> Result<(), BlendError> {
    grown_neighbours(body, bands, at).map(|_| ())
}

/// [`grown_neighbours`]'s readings, on the value channel (module docs): for
/// each band, the faces of other solids that its fill is not clear of.
struct BandReadings<'a, T: Real> {
    body: &'a Body<T>,
    boxes: FaceBoxes,
    bands: &'a [GrownBand<'a>],
    band: Band,
}

impl<T: geom_brep::ScalarLanes> BracketHalf<T::Value> for BandReadings<'_, T> {
    type Out = Result<Vec<Vec<FaceKey>>, BlendError>;

    fn run(self) -> Self::Out
    where
        T::Value: Bounds,
    {
        read_bands((self.body, &self.boxes), self.bands, self.band)
    }
}

// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: the reach
// meter, deciding only the meter's own question, on the value channel of `grown_reach`'s scalar
fn read_bands<T: geom_brep::ScalarLanes>(
    (body, boxes): (&Body<T>, &FaceBoxes),
    bands: &[GrownBand<'_>],
    band: Band,
) -> Result<Vec<Vec<FaceKey>>, BlendError>
where
    T::Value: Bounds,
{
    let mut met: Vec<Vec<FaceKey>> = bands.iter().map(|_| Vec::new()).collect();
    for b in bands {
        strips(body, b, band)?;
    }
    let mut unclear = Unclear::new();
    let runs = bands
        .iter()
        .map(|b| Run::at(b.at(), b.region, &b.region.pieces()))
        .collect::<Result<Vec<_>, _>>()?;
    let swept: Vec<Swept<'_>> = bands
        .iter()
        .zip(&runs)
        .map(|(b, run)| Swept {
            region: b.region,
            run,
        })
        .collect();
    for (k, (b, &mine)) in bands.iter().zip(&swept).enumerate() {
        // The support surfaces left out whole (module docs).
        let mut whole = Vec::new();
        for &f in b.supports.iter().flatten() {
            if spoken_for(&surface_of(body, f)?) {
                whole.push(surface_key(body, f)?);
            }
        }
        let own = b.solid(body);
        let asked = |face| {
            if b.supports.iter().any(|s| s.contains(&face)) {
                return Ok(Read::Not);
            }
            if body.solid_of_face(face) != own {
                // What a band takes off its piece is no other piece's.
                return Ok(match b.convexity {
                    Convexity::Convex => Read::Not,
                    Convexity::Concave => Read::Beside,
                });
            }
            Ok(if whole.contains(&surface_key(body, face)?) {
                Read::Not
            } else {
                Read::Own
            })
        };
        faces(
            (body, boxes),
            (k, mine),
            &asked,
            (&mut unclear, &mut met[k], b.convexity),
            band,
        )?;
        mark_search(STRIP_BANDS);
        for (at_other, (other, &theirs)) in bands.iter().zip(&swept).enumerate().skip(k + 1) {
            try_candidate(STRIP_BANDS, [k, at_other], || {
                let two = other.solid(body) != own;
                let fills = [b, other].map(|b| b.convexity == Convexity::Concave);
                if two && fills != [true; 2] {
                    return Ok((CandidateRead::Clear, ()));
                }
                let clear = regions_gap::<T::Value>(mine, theirs, band);
                if two {
                    // question-mark: not-a-search — every pair of fills is read, and one whose
                    // distance is no number refuses the request
                    if is_clear(&clear, band)? {
                        return Ok((CandidateRead::Clear, ()));
                    }
                    met[k].push(other.supports[0][0]);
                    return Ok((CandidateRead::Unread, ()));
                }
                settle(&mut unclear, clear, (other.at(), b.convexity), band).map(|read| (read, ()))
            })?;
        }
    }
    unclear.verdict().map(|_| met)
}

/// How a face joins a band's reading.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Read {
    /// Not at all.
    Not,
    /// As one of the band's own solid, which the band has to be clear of.
    Own,
    /// As one of another solid, which the band's material may overlap.
    Beside,
}

/// Whether a bound shows its distance clear.
// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: the reach
// meter, deciding only the meter's own question
fn is_clear<T: Decide<Value = T> + Bounds>(
    clear: &Cleared<'_, T>,
    band: Band,
) -> Result<bool, BlendError> {
    let margin = Margin::of(or_a_bound(clear.bound, band));
    let sign = classify(BlendSite::Chain, BlendDecision::FaceClearance, margin, band)?;
    Ok(sign == Sign::Positive)
}

/// **A region alone against every face of a body** that it did not grow in,
/// none of which is its support.
///
/// # Errors
///
/// [`grown_reach`]'s of a face.
// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: the reach
// meter, deciding only the meter's own question
#[cfg(any(test, feature = "test-support"))]
pub fn region_reach<T: geom_brep::ScalarLanes + Bounds>(
    body: &Body<T>,
    region: &Region,
    band: Band,
) -> Result<(), BlendError>
where
    T::Value: Bounds,
{
    let Some(run) = Run::of(region, &region.pieces()) else {
        unreachable!("a growth goes up by at least one cell")
    };
    let mut unclear = Unclear::new();
    faces(
        (body, &FaceBoxes::of(body, band)),
        (0, Swept { region, run: &run }),
        &|_| Ok(Read::Own),
        (&mut unclear, &mut Vec::new(), Convexity::Convex),
        band,
    )?;
    unclear.verdict().map(|_| ())
}

/// The region of the `k`th band against every face of a body, each as
/// `asked` says. One of another solid that it is not shown clear of is `met`.
// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: the reach
// meter, deciding only the meter's own question
fn faces<T: geom_brep::ScalarLanes>(
    (body, boxes): (&Body<T>, &FaceBoxes),
    (k, swept): (usize, Swept<'_>),
    asked: &dyn Fn(FaceKey) -> Result<Read, BlendError>,
    (unclear, met, chain): (&mut Unclear<T::Value>, &mut Vec<FaceKey>, Convexity),
    band: Band,
) -> Result<(), BlendError>
where
    T::Value: Bounds,
{
    // A face whose box misses the region's own is clear of it, and is not read.
    let (lo, hi) = swept.run.hull;
    for (at_face, face, fbox) in boxes.meeting(STRIP_FACES, lo, hi) {
        let asked = asked(face)?;
        if asked == Read::Not {
            continue;
        }
        try_candidate(STRIP_FACES, [k, at_face], || {
            read_face(body, swept, (face, fbox), band, |clear| {
                if asked == Read::Own {
                    let at = (EntityId::Face(face), chain);
                    return settle(&mut *unclear, clear, at, band);
                }
                // question-mark: not-a-search — every face is read, and one whose
                // distance is no number refuses the request
                if is_clear(&clear, band)? {
                    return Ok(CandidateRead::Clear);
                }
                met.push(face);
                Ok(CandidateRead::Unread)
            })
            .map(|read| (read, ()))
        })?;
    }
    Ok(())
}

/// Whether a support's distance speaks for the whole of its surface. A
/// cone's is of one nappe and says nothing of the other, which the region
/// may reach, so beside a cone only the supports themselves are left out.
///
/// No body is known that turns on it: faces share a surface where one face
/// was cut, and a face stays on one nappe. That is the faces' to keep, and
/// the surface itself is the whole double cone, so it is not relied on.
fn spoken_for<T: geom_core::Real>(s: &Surface<T>) -> bool {
    !matches!(s, Surface::Cone { .. })
}

/// **`told` of the least distance of one face from a region**, over
/// each cell the greatest of three: how far the face's box is from it, how
/// far its surface is, and how far its cover is.
// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: the reach
// meter, deciding only the meter's own question
fn read_face<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    swept: Swept<'_>,
    (face, fbox): (FaceKey, topo::FaceBox),
    band: Band,
    told: impl FnOnce(Cleared<'_, T::Value>) -> Result<CandidateRead, BlendError>,
) -> Result<CandidateRead, BlendError>
where
    T::Value: Bounds,
{
    let surface = surface_of(body, face)?.projected();
    // cover-reader: refuses — a face against a band's region: a looser cover stands nearer and refuses as a bound
    let cover = topo::face_cover(body, face, band).ok();
    let gap = |hull: &Corners, cell: &Cell<T::Value>| {
        let boxed: T::Value = apart(hull, &fbox);
        let near = off_surface(&surface, cell).map_or(boxed, |off| off.max(boxed));
        if super::sure(super::CELL_CLEAR, near, band) {
            return near;
        }
        cover.as_ref().map_or(near, |c| {
            // The cell's centre, at the body's scalar.
            let (lo, hi) = (box_corner::<T>(hull.0), box_corner(hull.1));
            let at = geom::cover::Site::Point(lo.mid(hi));
            // cover-reader: refuses — as above
            let from = topo::face_nearest(body, face, c, &at, band).without_tangent();
            near.max(from - cell.lever)
        })
    };
    told(least_gap(swept, gap, band))
}

/// **The least bound of the distance between two regions**, over pairs of
/// their pieces, the longer of a pair halved.
// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: the reach
// meter, deciding only the meter's own question
fn regions_gap<'a, T: Decide<Value = T> + Bounds>(
    a: Swept<'a>,
    b: Swept<'a>,
    band: Band,
) -> Cleared<'a, T> {
    let long = |x: &Corners| (0..3).map(|k| x.1[k] - x.0[k]).fold(0.0, f64::max);
    let read = move |(p, q): &(Part<'a>, Part<'a>)| {
        let (x, y) = (p.hull(a.region), q.hull(b.region));
        let halves = if long(&y) > long(&x) {
            q.halves(b.region).map(|q| (p.clone(), q))
        } else {
            p.halves(a.region).map(|p| (p, q.clone()))
        };
        reading(apart(&x, &y), long(&x).max(long(&y)), halves)
    };
    let cells = a.budget().limit() + b.budget().limit();
    let cells = Allowed::fixed(Cap::new(&PIECES, cells));
    let all = (Part::Run(a.run), Part::Run(b.run));
    clearance(all, FACE_CELL_FINE, Clone::clone, read, cells, band)
}
