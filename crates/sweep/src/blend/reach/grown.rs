//! **The reach of a band with no axis**: a blend grown from its edges
//! ([`geom_brep::growth`]), read against the rest of the body.
//!
//! The band's region and its two strips are held in boxes, each about a
//! piece of the growth: a range of stations, of radii and of places along
//! the arc. A box is clear of an obstacle where a lower bound of the
//! distance between them is positive; one that is not is halved, until it
//! is clear, or too fine, or the obstacle's budget is spent. So nothing is read at a sample, and what is not shown clear
//! refuses as a bound.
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
//!   Where an open run ends nothing is left out either: some edge of a
//!   support goes on from its last vertex, and touches the strip there, so
//!   it refuses. That refusal is what stands for the end. The region stops
//!   near the plane square to the edge, and a band that runs into a leaning
//!   face goes past it, so whoever lets an open run through has to read
//!   what is past it first.
//! - **Other bands of the request are read against each other**, region
//!   against region, which reads their strips as well.
//!
//! *Not yet*: an open run, and a chain that changes its supports, whose
//! bands each meet the next one's supports, refuse as a bound; a chamfer's
//! band has no region to read (`Growth::region`) and refuses; and nothing
//! reads whether one band runs into a far part of itself
//! (`work/canal/a-grown-bands-far-parts-are-not-read-against-each-other.md`).

use std::collections::VecDeque;

use geom::Surface;
use geom_brep::Convexity;
use geom_brep::growth::{Growth, Piece, Region};
use geom_core::k_stats::TestSite;
use geom_core::{Band, Bounds, Interval, Margin, Point3, Sign};
use topo::{Body, EdgeKey, EntityId, FaceBoxes, FaceKey, VertexKey};

use super::super::surgery::{ring_clearance, unbuilt_geometry, unresolved, unwalked};
use super::super::trihedron::faces_of;
use super::super::{BlendDecision, BlendError, BlendSite, classify};
use super::{
    CELL_BUDGET, Cell, FACE_CELL_FINE, Least, STRIP_FACES, Unclear, carrier_of, certified_hi,
    classified, fine, off_surface, surface_key, surface_of,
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

    fn run(&self, region: &Region, pieces: &[Piece]) -> Result<Run, BlendError> {
        Run::of(region, pieces)
            .ok_or_else(|| unresolved(EntityId::Edge(self.named), "a band's region"))
    }
}

/// The corners of a piece's box; poison, which nothing clears, where it
/// has none.
fn corners(x: Point3<Interval>) -> Bounding {
    let ends = [x.x, x.y, x.z].map(|x| x.ends().map_or((f64::NAN, f64::NAN), |e| (e.lo(), e.hi())));
    (ends.map(|e| e.0), ends.map(|e| e.1))
}

/// How far two boxes are apart along the axis they are furthest apart on:
/// at most the distance between them.
fn apart(a: &Bounding, b: &Bounding) -> f64 {
    (0..3)
        .map(|k| (a.0[k] - b.1[k]).max(b.0[k] - a.1[k]))
        .fold(f64::NEG_INFINITY, f64::max)
}

type Bounding = ([f64; 3], [f64; 3]);

/// **A run of a region's pieces**, halved down to each piece, with a box
/// about it, so that what is far from all of them is cleared in one read.
struct Run {
    hull: Bounding,
    pieces: usize,
    of: Of,
}

enum Of {
    Piece(Box<Piece>),
    Runs(Box<[Run; 2]>),
}

impl Run {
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
    fn hull(&self, region: &Region) -> Bounding {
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
fn about(a: &Bounding, b: &Bounding) -> Bounding {
    let pick = |x: f64, y: f64, y_out: bool| {
        if y_out || y.is_nan() { y } else { x }
    };
    (
        core::array::from_fn(|k| pick(a.0[k], b.0[k], b.0[k] < a.0[k])),
        core::array::from_fn(|k| pick(a.1[k], b.1[k], b.1[k] > a.1[k])),
    )
}

/// **Read a run against one obstacle** into `least`, `gap` a lower bound of
/// their distance over a cell. Readings that settle one refusal share a
/// `least`, and with it a budget: once it is spent the refusal is certain,
/// and what is left is read without being cut.
// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: the reach
// meter, deciding only the meter's own question
fn least_gap<T: geom_core::Decide + Bounds>(
    region: &Region,
    run: &Run,
    gap: &dyn Fn(&Cell<T>) -> T,
    least: &mut Least<T>,
    band: Band,
) {
    // Breadth first, as `face_bound`.
    let mut queue = VecDeque::from([Part::Run(run)]);
    while let Some(part) = queue.pop_front() {
        let (lo, hi) = part.hull(region);
        let cell = Cell::<T>::new(lo, hi);
        let small = fine(FACE_CELL_FINE, certified_hi(cell.lever), band);
        if least.read(gap(&cell), None, small, band) {
            queue.extend(part.halves(region));
        }
    }
}

/// **The windows of an edge of `support` not shown past the trim** by
/// [`Region::beyond`], in order. `leaves` says at which of the edge's ends
/// it runs out of the strip it crosses: the stretch from there to the first
/// piece past the trim is left out, where there is one.
// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: the reach
// meter, deciding only the meter's own question
fn beside_the_trim<T: geom_brep::ScalarLanes + Bounds>(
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
    while let Some((a, b)) = stack.pop() {
        // A support's edge piece read past the trim over its box: a looser box reads fewer pieces past it, which go on to the strip's own reading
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
        if short || fine_here || spent >= CELL_BUDGET {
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
fn strips<T: geom_brep::ScalarLanes + Bounds>(
    body: &Body<T>,
    b: &GrownBand<'_>,
    region: &Region,
    band: Band,
) -> Result<(), BlendError> {
    let mut on_the_run: Vec<VertexKey> = Vec::new();
    for &e in b.edges {
        let (v0, v1) = body
            .edge_vertices(e)
            .ok_or_else(|| unresolved(EntityId::Edge(e), "a run's edge's ends"))?;
        on_the_run.extend([v0, v1]);
    }
    for (i, faces) in b.supports.iter().enumerate() {
        let mut seen: Vec<EdgeKey> = Vec::new();
        let strip = b.run(region, &region.strip(i))?;
        for &face in *faces {
            let f = body
                .face(face)
                .ok_or_else(|| unresolved(EntityId::Face(face), "a band's support"))?;
            let mut least = Least::beside(strip.pieces);
            let mut read = |gap: &dyn Fn(&Cell<T>) -> T| {
                least_gap(region, &strip, gap, &mut least, band);
            };
            for (lp, l, _) in f.loops() {
                let first = match l.boundary {
                    topo::LoopBoundary::Cycle { first } => first,
                    topo::LoopBoundary::Empty { vertex } => {
                        let p = super::point_of(body, vertex)?;
                        read(&|cell| super::nearest(p, cell));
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
                    let (carrier, t0, t1) = carrier_of(body, edge)?;
                    let across = faces_of(body, edge)?;
                    let cut = across.iter().all(|f| faces.contains(f));
                    let (v0, v1) = body
                        .edge_vertices(edge)
                        .ok_or_else(|| unresolved(EntityId::Edge(edge), "a support edge's ends"))?;
                    let leaves = [v0, v1].map(|v| cut && on_the_run.contains(&v));
                    for (a, b) in beside_the_trim(region, i, (&carrier, (t0, t1)), leaves, band) {
                        // A support's edge read against the strip: a looser cover stands nearer and refuses as a bound
                        let cover = carrier.cover_over(geom::cover::ParamWindow::new(a, b)).ok();
                        read(&|cell| {
                            cover.as_ref().map_or_else(
                                || T::zero() - cell.lever,
                                |c| {
                                    c.distance_range(&geom::cover::Site::Point(cell.c)).0
                                        - cell.lever
                                },
                            )
                        });
                    }
                }
            }
            ring_clearance(face, b.convexity, least.done(band), true, band)?;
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
/// for an in-band margin, and [`BlendError::BodyNotIntact`] for a body the
/// reach cannot read.
// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: the reach
// meter, deciding only the meter's own question
pub fn grown_reach<T: geom_brep::ScalarLanes + Bounds>(
    body: &Body<T>,
    bands: &[GrownBand<'_>],
    band: Band,
) -> Result<(), BlendError> {
    let regions = bands
        .iter()
        .map(GrownBand::region)
        .collect::<Result<Vec<_>, _>>()?;
    for (b, region) in bands.iter().zip(&regions) {
        strips(body, b, region, band)?;
    }
    let runs = bands
        .iter()
        .zip(&regions)
        .map(|(b, region)| b.run(region, &region.pieces()))
        .collect::<Result<Vec<_>, _>>()?;
    // A face whose box misses the region's own is clear of it, and is not read.
    let boxes = FaceBoxes::of(body, band);
    let mut unclear = Unclear::new();
    let mut settle = |bound: T, at: EntityId, chain: Convexity| -> Result<(), BlendError> {
        let decision = BlendDecision::FaceClearance;
        let sign = classify(BlendSite::Chain, decision, Margin::of(bound), band)?;
        if sign != Sign::Positive {
            unclear.bound(
                bound,
                BlendError::FaceClearance {
                    at,
                    chain,
                    margin: classified(decision, bound, band, sign),
                    bounded: true,
                },
            );
        }
        Ok(())
    };
    for (k, ((b, region), run)) in bands.iter().zip(&regions).zip(&runs).enumerate() {
        // The support surfaces left out whole (module docs).
        let mut whole = Vec::new();
        for &f in b.supports.iter().copied().flatten() {
            if spoken_for(&surface_of(body, f)?) {
                whole.push(surface_key(body, f)?);
            }
        }
        let (lo, hi) = run.hull;
        for (face, fbox) in boxes.meeting(STRIP_FACES, lo, hi) {
            if b.supports.iter().any(|s| s.contains(&face))
                || whole.contains(&surface_key(body, face)?)
            {
                continue;
            }
            let bound = face_gap(body, (region, run), face, fbox, band)?;
            settle(bound, EntityId::Face(face), b.convexity)?;
        }
        for ((other, their), theirs) in bands.iter().zip(&regions).zip(&runs).skip(k + 1) {
            let bound = regions_gap((region, run), (their, theirs), band);
            settle(bound, EntityId::Edge(other.named), b.convexity)?;
        }
    }
    unclear.verdict().map(|_| ())
}

/// Whether a support's distance speaks for the whole of its surface: a
/// cone's says nothing of its far nappe.
fn spoken_for<T: geom_core::Real>(s: &Surface<T>) -> bool {
    !matches!(s, Surface::Cone { .. })
}

/// **The least bound of the distance between a region and one face**, over
/// each cell the greatest of three: how far the face's box is from it, how
/// far its surface is, and how far its cover is.
// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: the reach
// meter, deciding only the meter's own question
fn face_gap<T: geom_brep::ScalarLanes + Bounds>(
    body: &Body<T>,
    (region, run): (&Region, &Run),
    face: FaceKey,
    fbox: topo::FaceBox,
    band: Band,
) -> Result<T, BlendError> {
    let surface = surface_of(body, face)?;
    // cover-reader: refuses — a face against a band's region: a looser cover stands nearer and refuses as a bound
    let cover = topo::face_cover(body, face, band).ok();
    let gap = |cell: &Cell<T>| {
        let to = |x: f64| {
            // from_computed: owed(a-place-read-inside-a-reading-held-at-t-needs-the-reading-on-the-value-channel) — face_gap:
            //   a box corner read at T
            T::from_computed(x)
        };
        let boxed = [
            (cell.lo.x, cell.hi.x),
            (cell.lo.y, cell.hi.y),
            (cell.lo.z, cell.hi.z),
        ]
        .into_iter()
        .enumerate()
        .map(|(k, (lo, hi))| (lo - to(fbox.1[k])).max(to(fbox.0[k]) - hi))
        .reduce(|m, g| m.max(g))
        .unwrap_or_else(T::zero);
        let near = off_surface(&surface, cell).map_or(boxed, |off| off.max(boxed));
        if super::sure(super::CELL_CLEAR, near, band) {
            return near;
        }
        cover.as_ref().map_or(near, |c| {
            // cover-reader: refuses — as above
            let from = topo::face_nearest(body, face, c, &geom::cover::Site::Point(cell.c), band);
            near.max(from - cell.lever)
        })
    };
    let mut least = Least::beside(run.pieces);
    least_gap(region, run, &gap, &mut least, band);
    Ok(least.done(band))
}

/// **The least bound of the distance between two regions**, over pairs of
/// their pieces, the longer of a pair halved.
// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: the reach
// meter, deciding only the meter's own question
fn regions_gap<T: geom_brep::ScalarLanes + Bounds>(
    (a, mine): (&Region, &Run),
    (b, theirs): (&Region, &Run),
    band: Band,
) -> T {
    let long = |x: &Bounding| (0..3).map(|k| x.1[k] - x.0[k]).fold(0.0, f64::max);
    let mut queue = VecDeque::from([(Part::Run(mine), Part::Run(theirs))]);
    let mut least = Least::beside(mine.pieces + theirs.pieces);
    while let Some((p, q)) = queue.pop_front() {
        let (x, y) = (p.hull(a), q.hull(b));
        // from_computed: owed(a-place-read-inside-a-reading-held-at-t-needs-the-reading-on-the-value-channel) — regions_gap:
        //   a gap of two boxes read at T
        let gap = T::from_computed(apart(&x, &y));
        let (m, o) = (long(&x), long(&y));
        let small = fine(FACE_CELL_FINE, m.max(o), band);
        if least.read(gap, None, small, band) {
            if o > m {
                queue.extend(q.halves(b).map(|q| (p.clone(), q)));
            } else {
                queue.extend(p.halves(a).map(|p| (p, q.clone())));
            }
        }
    }
    least.done(band)
}
