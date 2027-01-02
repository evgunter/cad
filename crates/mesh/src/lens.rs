//! **The chord's lens** (`crates/mesh/README.md` `[mesh.sizing]`, *rim
//! chords use the face's grid step*, its last paragraph): on a face the
//! rule reads ([`reads`]) no boundary point stands in the lens of a chord
//! of the same face, between the chord and its arc. Where one does, the
//! chord takes a point at its foot on the arc.
//!
//! The read is today's means of that principle. A boundary point `P` of
//! face `f` stands in the lens of a chord `A → B` of `f` (in the loop's
//! order, so the face is on its left) when all three hold:
//!
//! 1. **the triangle `(A, B, P)` is wound against `f`**, by the one fold
//!    read (`chart_table::AnalyticRow::folded` on a curved face,
//!    `validate::folded` on a plane), a tie read as a fold;
//! 2. **`P`'s foot `F` on the chord's arc is strictly inside the arc**
//!    ([`foot_on`]): a foot at an end is that end;
//! 3. **`P` is within the chord's sagitta of its foot** ([`sagitta`], the
//!    arc's greatest distance from the chord), to the triangle's rounding,
//!    so a point on the chord itself, which (1) reads as a tie, is read.
//!
//! Every point of the closed lens meets (3). On a curved face (1) and (2)
//! do not imply it: a triangle long beside the face's curvature reads
//! folded at its far corner, though its point is a wall's length from the
//! lens.
//!
//! `P` is any boundary point of `f` that does not stand, bitwise, on an
//! end of the chord: the end itself, or another vertex at its position,
//! where the body is pinched and holds one vertex per cone. No cut takes
//! such a point out of a lens. That is read rather than left to (2): the
//! point's foot, read back through the carrier's parameter, can land a
//! rounding inside the arc, where (1) reads its degenerate triangle as a
//! tie; every row that meshes a cut body goes wrong without it. (2) is
//! strict: a foot at an end bitwise is that end's; no body read places
//! another point's foot there, so no row holds the strictness.
//!
//! A round reads every face against the same chords and applies its cuts
//! together, so no order of faces or edges is read: a chord a round finds
//! in several lenses takes the one foot nearest its arc's parametric
//! middle, the lesser parameter on a tie, which halves the lens about the
//! point that stands deepest along it
//! (`tests::forty_holes_in_one_lens_clear_in_four_rounds`). Rounds repeat
//! until none stands in a lens, at most [`MAX_LENS_ROUNDS`], past which
//! the face refuses ([`TessellateError::ChordLensUncut`]).
//!
//! **Its cost.** A round reads each face against its own chords: a box
//! tree over the face's `n` boundary points, in runs along their edges
//! ([`Boundary`], `O(n log n)` to build), queried by each of its `c`
//! curved chords with that chord's lens region ([`lens_region`],
//! `O(log n)` each, plus the `k` points the regions hold, each then read
//! against its chord once). A face with no curved chord is not read. A
//! point outside a chord's region fails (3), so the region drops no point
//! the read would find; the region is a cull derived from (3), and (3) is
//! the rule. Where chords are short beside the distances between loops,
//! `k` is about the chords' own neighbours and a round costs
//! `O((n + c) log n)`
//! (`tests::the_lens_read_grows_with_the_holes_not_their_square`).
//!
//! The rounds run after the chord pass's floors (`crate::chords`). A cut
//! only adds points, so every chord it leaves spans no more of a lattice
//! than the chord it split, and every floor still holds.

use std::collections::{BTreeMap, HashMap, HashSet};

use geom::{Curve3, Nearest, Surface};
use geom_core::{Band, Point3};
use topo::{Body, EdgeKey, FaceKey, VertexKey};

use crate::chart_table::AnalyticRow;
use crate::types::TessellateError;

/// **The cut's round budget.** A round cuts each chord it finds at one
/// point's foot, and that point's foot is then an end of both new chords,
/// so each round clears at least one point of every lens it cuts, and the
/// rounds are at most the most points standing in one chord's lens. The
/// suites' deepest pass takes four rounds
/// (`tests::forty_holes_in_one_lens_clear_in_four_rounds`); no body read
/// reaches the budget, which its row reaches by passing a smaller one
/// (`tests::the_lens_budget_refuses_typed_when_it_is_spent`).
pub(crate) const MAX_LENS_ROUNDS: usize = 16;

/// **The faces the rule reads**: a plane, a cylinder of either kind and a
/// cone, the surfaces `[mesh.sizing]`'s rim-chord rule names, on its
/// measurement (an elliptic cylinder is a circular one stretched, and a
/// stretch keeps which side of a chord a point is on).
/// Reading every surface changes no body the suites read, so no row holds
/// the list; it is the rule's scope.
pub(crate) fn reads(surface: &Surface<f64>) -> bool {
    matches!(
        surface,
        Surface::Plane { .. }
            | Surface::Cylinder { .. }
            | Surface::EllipticCylinder { .. }
            | Surface::Cone(_)
    )
}

/// One edge's chain as the rounds read and cut it: the carrier, its
/// parameters (ends included, `he_plus`-forward) and their points (the
/// ends the topology vertices' own, bitwise; a corner that rests on the edge
/// ([`Chain::rest`]) at its own position, bitwise; every other the carrier's
/// at its parameter, the point the chord pass mints).
#[derive(Clone)]
pub(crate) struct Chain<'a> {
    carrier: &'a Curve3<f64>,
    ends: (VertexKey, VertexKey),
    ts: Vec<f64>,
    points: Vec<Point3<f64>>,
}

impl<'a> Chain<'a> {
    /// The chain of an edge on `carrier` at parameters `ts` (ends
    /// included), its ends at `ends`' vertices, whose points are `at`.
    pub(crate) fn new(
        carrier: &'a Curve3<f64>,
        ends: (VertexKey, VertexKey),
        ts: Vec<f64>,
        at: (Point3<f64>, Point3<f64>),
    ) -> Self {
        let last = ts.len() - 1;
        let points = ts
            .iter()
            .enumerate()
            .map(|(i, &t)| match i {
                0 => at.0,
                i if i == last => at.1,
                _ => carrier.eval(t),
            })
            .collect();
        Self {
            carrier,
            ends,
            ts,
            points,
        }
    }

    /// The same edge's chain at the interior parameters `interior`, in
    /// order, its ends kept. Every interior point is the carrier's, so a
    /// corner laid by [`Self::rest`] is not kept: the division lays rims
    /// again by this, and corners are laid on straight edges, which are none.
    pub(crate) fn at(&self, interior: impl IntoIterator<Item = f64>) -> Self {
        let last = self.ts.len() - 1;
        let mut ts = vec![self.ts[0]];
        ts.extend(interior);
        ts.push(self.ts[last]);
        Self::new(
            self.carrier,
            self.ends,
            ts,
            (self.points[0], self.points[last]),
        )
    }

    /// The parameters, ends included, in order.
    pub(crate) fn ts(&self) -> &[f64] {
        &self.ts
    }

    /// The points, ends included, in order.
    pub(crate) fn points(&self) -> &[Point3<f64>] {
        &self.points
    }

    /// The interior points with their parameters, in order.
    pub(crate) fn interior(&self) -> impl Iterator<Item = (f64, Point3<f64>)> + '_ {
        let last = self.ts.len() - 1;
        (1..last).map(|i| (self.ts[i], self.points[i]))
    }

    /// **Lays `points`, corners that rest on this chain's inside, on it**
    /// (`crate::rests`), each at its own position to the bit and at its foot's
    /// parameter. A scheduled point within rounding of one
    /// ([`Self::one_place`]) gives way to it. One that close to an end, or
    /// whose foot is not inside the chain, is that end's place, and of two
    /// that close to each other the nearer to the start serves both.
    pub(crate) fn rest(&mut self, points: Vec<Point3<f64>>) {
        let last = self.ts.len() - 1;
        let (t0, t1) = (self.ts[0], self.ts[last]);
        let (start, end) = (self.points[0], self.points[last]);
        let mid = geom_core::mid_param(t0, t1);
        let mut rests: Vec<(f64, Point3<f64>)> = points
            .into_iter()
            .filter_map(|p| match self.carrier.nearest(p, mid) {
                Nearest::At(t) => (t > t0 && t < t1).then_some((t, p)),
                Nearest::Every { .. } | Nearest::Unread => None,
            })
            .filter(|&(_, p)| !Self::one_place(p, start) && !Self::one_place(p, end))
            .collect();
        rests.sort_by(|(s, p), (t, q)| {
            let along = s.total_cmp(t);
            let place = |a: &Point3<f64>, b: &Point3<f64>| {
                (a.x.total_cmp(&b.x))
                    .then(a.y.total_cmp(&b.y))
                    .then(a.z.total_cmp(&b.z))
            };
            along.then_with(|| place(p, q))
        });
        rests.dedup_by(|next, kept| Self::one_place(next.1, kept.1));
        if rests.is_empty() {
            return;
        }
        let mut laid: Vec<(f64, Point3<f64>)> = self
            .interior()
            .filter(|&(_, p)| !rests.iter().any(|&(_, q)| Self::one_place(p, q)))
            .chain(rests.iter().copied())
            .collect();
        laid.sort_by(|a, b| a.0.total_cmp(&b.0));
        self.ts = core::iter::once(t0)
            .chain(laid.iter().map(|l| l.0))
            .chain([t1])
            .collect();
        self.points = core::iter::once(start)
            .chain(laid.iter().map(|l| l.1))
            .chain([end])
            .collect();
    }

    /// Whether `p` and `q` stand too near each other for a triangle between
    /// them to be read: the distance within which two lines of a run are one
    /// ([`crate::division::LINE_RESOLUTION`]).
    fn one_place(p: Point3<f64>, q: Point3<f64>) -> bool {
        let scale = crate::validate::coordinate_scale([p, q, q]);
        let reach = crate::division::LINE_RESOLUTION * crate::validate::rounding_allowance(scale);
        (p - q).norm() <= reach
    }

    /// Point `i`'s identity.
    fn id(&self, ek: EdgeKey, i: usize) -> Id {
        match i {
            0 => Id::Vertex(self.ends.0),
            i if i == self.ts.len() - 1 => Id::Vertex(self.ends.1),
            i => Id::Chord(ek, i),
        }
    }
}

/// A boundary point's identity: a topology vertex, or the `i`th point of
/// one edge's chain.
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
enum Id {
    Vertex(VertexKey),
    Chord(EdgeKey, usize),
}

/// What a pass made: each round's cuts, in order, and the (chord,
/// boundary point) pairs its lens regions handed to the read.
#[derive(Debug, Default)]
pub(crate) struct Pass {
    pub(crate) cuts: Vec<usize>,
    pub(crate) read: usize,
}

impl Pass {
    /// The rounds that cut.
    pub(crate) fn rounds(&self) -> usize {
        self.cuts.len()
    }
}

/// One chord's cut in a round: the foot's distance from its arc's
/// parametric middle, and the foot.
type Cut = (f64, f64);

/// **The rounds** (module docs), over `chains`, every edge's: each round
/// reads every face [`reads`] names whose route meshes it against the
/// chains as they stand, then cuts, until a round finds no point in a
/// lens; `budget` rounds that cut at most ([`MAX_LENS_ROUNDS`] in a run).
///
/// # Errors
///
/// [`TessellateError::ChordLensUncut`] on the first face, in arena order,
/// whose read still finds a point in a lens once `budget` rounds have
/// cut; a missing entity or a face's chart row refused, as the
/// tessellator names them.
pub(crate) fn cut(
    body: &Body<f64>,
    routes: &crate::tessellate::Routes,
    chains: &mut HashMap<EdgeKey, Chain<'_>>,
    budget: usize,
) -> Result<Pass, TessellateError> {
    let faces = faces_read(body, routes)?;
    let mut pass = Pass::default();
    loop {
        let mut cuts: BTreeMap<(EdgeKey, usize), Cut> = BTreeMap::new();
        let mut first = None;
        for face in &faces {
            if let Some(edge) = read_face(face, chains, &mut cuts, &mut pass.read) {
                first.get_or_insert((face.key, edge));
            }
        }
        let Some((face, edge)) = first else {
            return Ok(pass);
        };
        if pass.rounds() == budget {
            return Err(TessellateError::ChordLensUncut { face, edge });
        }
        pass.cuts.push(cuts.len());
        // Applied together, each edge's from its far end, so an index the
        // round read stays its chord's.
        for (&(ek, j), &(_, t)) in cuts.iter().rev() {
            let chain = chains.get_mut(&ek).ok_or(TessellateError::MissingEntity {
                what: "edge chords",
            })?;
            chain.ts.insert(j + 1, t);
            chain.points.insert(j + 1, chain.carrier.eval(t));
        }
    }
}

/// A face the rule reads: its key, surface, sense, chart row (`None` on a
/// plane, which has none), the band its row decides singular points at,
/// and its loops' traversals `(edge, forward)`.
struct Face<'a> {
    key: FaceKey,
    surface: &'a Surface<f64>,
    sense: geom_brep::FaceSense,
    row: Option<AnalyticRow<'a>>,
    band: Band,
    walk: Vec<(EdgeKey, bool)>,
}

impl Face<'_> {
    /// Whether the triangle `tri` is wound against the face, by the one
    /// fold read: the chart row's, which does not read a corner on a
    /// singular point where the surface has no normal there (a cone's
    /// apex), and on a plane, which has no row and no singular point,
    /// `validate::folded`'s. A corner whose place on a singular point the
    /// band does not decide is not read: its normal is not the one the
    /// fold read holds a corner to.
    fn folded(&self, tri: [Point3<f64>; 3]) -> bool {
        let [a, b, p] = tri;
        let normal = (b - a).cross(p - a);
        match &self.row {
            None => crate::validate::folded(self.surface, self.sense, normal, tri, [false; 3]),
            Some(row) => {
                let singular = tri.map(|q| row.is_singular(q, self.band).unwrap_or(true));
                row.folded(self.sense, normal, tri, singular)
            }
        }
    }
}

/// Every face [`reads`] names whose route meshes it, in arena order.
fn faces_read<'a>(
    body: &'a Body<f64>,
    routes: &crate::tessellate::Routes,
) -> Result<Vec<Face<'a>>, TessellateError> {
    let mut faces = Vec::new();
    for (fk, record) in body.faces() {
        let surface = crate::tessellate::face_surface(body, fk)?;
        if !reads(surface) || routes.lane(fk)?.is_none() {
            continue;
        }
        let Some(view) = body.face(fk) else { continue };
        let mut walk = Vec::new();
        for (lk, _, _) in view.loops() {
            walk.extend(crate::boundary::loop_edges(body, lk, fk)?);
        }
        // The chord pass's lattice read has built this row for every
        // routed cylinder and cone face already (`chords::FaceLattice::of`,
        // through `ChartRow::of`), so the lens refuses nothing new here.
        let row = match surface {
            Surface::Plane { .. } => None,
            _ => Some(AnalyticRow::of(body, fk, surface)?),
        };
        faces.push(Face {
            key: fk,
            surface,
            sense: record.sense,
            row,
            band: routes.band(),
            walk,
        });
    }
    Ok(faces)
}

/// The query site of a face's boundary points under a chord's lens
/// region ([`read_face`]).
const LENS_SITE: geom_core::k_stats::QuerySite = geom_core::k_stats::QuerySite::new(
    "mesh::lens::read_face",
    "the boundary points of a face whose boxes meet a chord's lens region",
);

/// The most points one box of a [`Boundary`]'s tree holds.
const RUN: usize = 8;

/// **A face's boundary points**, each once, in the walk's order, and the
/// tree a chord's lens region finds them through. The tree's items are
/// runs of at most [`RUN`] consecutive points, so it is built over a
/// fraction of the points. A run stays within one edge's chain, whose
/// consecutive points are near one another, so its box is small; the next
/// edge of the walk may be on another loop, across the face. What a region
/// is answered with is read off each point's own box, so no run is seen
/// from outside.
struct Boundary {
    points: Vec<(Id, Point3<f64>)>,
    /// Each point's box: itself, or the poison box where a coordinate does
    /// not certify, which every region meets.
    boxes: Vec<bvh::Aabb>,
    /// The runs, consecutive over `points`, one an item of `tree`.
    runs: Vec<core::ops::Range<usize>>,
    tree: bvh::Bvh,
}

impl Boundary {
    /// The points of `walk`'s edges on `chains`. A chain's interior points
    /// are that edge's alone, so an edge walked again adds none, and only
    /// the vertices are looked up one by one.
    fn of(walk: &[(EdgeKey, bool)], chains: &HashMap<EdgeKey, Chain<'_>>) -> Self {
        let mut points = Vec::new();
        let mut runs = Vec::new();
        let (mut edges, mut vertices) = (HashSet::new(), HashSet::new());
        for &(ek, _) in walk {
            let Some(chain) = chains.get(&ek) else {
                continue;
            };
            if !edges.insert(ek) {
                continue;
            }
            let from = points.len();
            for (i, &p) in chain.points.iter().enumerate() {
                let id = chain.id(ek, i);
                let new = match id {
                    Id::Vertex(vk) => vertices.insert(vk),
                    Id::Chord(..) => true,
                };
                if new {
                    points.push((id, p));
                }
            }
            runs.extend(
                (from..points.len())
                    .step_by(RUN)
                    .map(|at| at..(at + RUN).min(points.len())),
            );
        }
        let boxes: Vec<bvh::Aabb> = points
            .iter()
            .map(|&(_, p)| bvh::Aabb::from_points([p]).unwrap_or_else(bvh::Aabb::poison))
            .collect();
        let hulls: Vec<bvh::Aabb> = runs
            .iter()
            .map(|run| {
                boxes[run.clone()]
                    .iter()
                    .copied()
                    .reduce(|hull, b| hull.hull(&b))
                    .unwrap_or_else(bvh::Aabb::poison)
            })
            .collect();
        Self {
            points,
            boxes,
            runs,
            tree: bvh::Bvh::build(&hulls),
        }
    }

    /// The points whose boxes meet `region`, ascending, marked under
    /// [`LENS_SITE`].
    fn meeting(&self, region: &bvh::Aabb) -> Vec<usize> {
        self.tree.overlapping_members(LENS_SITE, region, |run| {
            self.runs[run]
                .clone()
                .filter(|&k| self.boxes[k].overlaps(region))
        })
    }
}

/// Reads one face's chords against its boundary points, noting each
/// chord a point stands in the lens of in `cuts` and the pairs read in
/// `read`; the first such chord's edge. A point is read against a chord
/// only where it lies in the chord's lens region ([`lens_region`]),
/// found through the face's [`Boundary`].
fn read_face(
    face: &Face<'_>,
    chains: &HashMap<EdgeKey, Chain<'_>>,
    cuts: &mut BTreeMap<(EdgeKey, usize), Cut>,
    read: &mut usize,
) -> Option<EdgeKey> {
    // A straight chord is its own arc, so a face of them has no lens.
    let curved = |ek| chains.get(ek).is_some_and(|c| c.carrier.is_curved());
    if !face.walk.iter().any(|(ek, _)| curved(ek)) {
        return None;
    }
    let mut fired = None;
    let boundary = Boundary::of(&face.walk, chains);
    let mut walked = HashSet::new();
    for &(ek, forward) in &face.walk {
        let Some(chain) = chains.get(&ek) else {
            continue;
        };
        if !chain.carrier.is_curved() || !walked.insert((ek, forward)) {
            continue;
        }
        for j in 0..chain.ts.len() - 1 {
            let sag = sagitta(chain, j);
            let candidates = boundary.meeting(&lens_region(chain, j, sag));
            *read += candidates.len();
            for k in candidates {
                let (_, p) = boundary.points[k];
                if [j, j + 1]
                    .iter()
                    .any(|&i| at_bits(p) == at_bits(chain.points[i]))
                {
                    continue;
                }
                let Some(t) = foot_on(chain, j, p, face.band) else {
                    continue;
                };
                if in_lens(face, chain, j, forward, p, t, sag) {
                    fired.get_or_insert(ek);
                    let (a, b) = (chain.ts[j], chain.ts[j + 1]);
                    let off = (t - geom_core::mid_param(a, b)).abs();
                    let entry = cuts.entry((ek, j)).or_insert((off, t));
                    if (off, t) < *entry {
                        *entry = (off, t);
                    }
                }
            }
        }
    }
    fired
}

/// Where `p` stands, to the bit: the vertices of a pinch store one point.
fn at_bits(p: Point3<f64>) -> [u64; 3] {
    p.to_array().map(f64::to_bits)
}

/// The rounding allowance at the coordinate scale of `points`.
fn rounding(points: [Point3<f64>; 3]) -> f64 {
    crate::validate::rounding_allowance(crate::validate::coordinate_scale(points))
}

/// **Chord `j`'s lens region**: a box that holds every point within
/// `sagitta` and the read's rounding of a point of the chord's arc, so
/// every point condition (3) can admit. It is the cull the read is found
/// through, derived from (3), and axis-aligned: a read by the box alone
/// would turn with the body's frame, which (3) does not.
///
/// - A circle's arc of at most half a turn (every chord the pass makes,
///   under the angular cap) has every point within its sagitta of the
///   chord between the carrier's own points at its ends, so its box is
///   that chord's, and a point within `sagitta` of the arc is within
///   twice it of the chord.
/// - Any other arc's box is its cover's (`geom::Curve3::cover_over_at`
///   over the chord's span); an arc with no cover reads the poison box,
///   which every point meets.
///
/// The box is grown by that reach and by twice the rounding allowance
/// (the read's, and the evaluation's of the foot), at a scale that bounds
/// the read's: the read's is at the largest of `|A|`, `|B|` and `|P|`, and
/// `|P| ≤ s + r + a` for `s` the box's largest coordinate norm, `r` the
/// reach and `a` the read's own allowance, which is the allowance's factor
/// `k` times its scale, so `a ≤ k·(s + r)/(1 − k)`.
fn lens_region(chain: &Chain<'_>, j: usize, sagitta: f64) -> bvh::Aabb {
    let (a, b) = (chain.ts[j], chain.ts[j + 1]);
    let (arc, reach) = if chain.carrier.as_circle().is_some() && b - a <= core::f64::consts::PI {
        // An interior chain point is the carrier's own; a vertex is only
        // within ε of it.
        let last = chain.ts.len() - 1;
        let at = |i: usize| match i {
            0 => chain.carrier.eval(a),
            i if i == last => chain.carrier.eval(b),
            i => chain.points[i],
        };
        let Some(chord) = bvh::Aabb::from_points([at(j), at(j + 1)]) else {
            return bvh::Aabb::poison();
        };
        (chord, 2.0 * sagitta)
    } else {
        match chain.carrier.cover_over_at(a, b) {
            Ok(cover) => (cover.aabb(0.0), sagitta),
            Err(_) => return bvh::Aabb::poison(),
        }
    };
    let far = |lo: f64, hi: f64| lo.abs().max(hi.abs());
    let farthest = Point3::new(
        far(arc.min_x, arc.max_x),
        far(arc.min_y, arc.max_y),
        far(arc.min_z, arc.max_z),
    );
    let scale = crate::validate::coordinate_scale([farthest, chain.points[j], chain.points[j + 1]]);
    let k = crate::validate::rounding_allowance(1.0);
    let allowance = k * (scale + reach) / (1.0 - k);
    arc.padded(reach + 2.0 * allowance)
}

/// **The foot of `p` strictly inside chord `j` of `chain`**, through
/// `geom`'s doors: a circle's nearest point in closed form
/// (`Curve3::nearest`, read near the chord's middle; a point on the axis
/// has none), and any other carrier's root of the along-residual inside a
/// bracket the search proved to hold one (`geom::one_foot::search` over
/// the chord's span, seeded at its middle, `band` deciding a shallow
/// bracket's ends; a caller holding a band passes the session box as its
/// rounding reach). A held end, an unproved iterate and a farthest point
/// are no foot, and a foot at either end is that end's.
fn foot_on(chain: &Chain<'_>, j: usize, p: Point3<f64>, band: Band) -> Option<f64> {
    let (a, b) = (chain.ts[j], chain.ts[j + 1]);
    let mid = geom_core::mid_param(a, b);
    let t = match chain.carrier.nearest(p, mid) {
        Nearest::At(t) => t,
        Nearest::Every { .. } => return None,
        Nearest::Unread => {
            let found = geom::one_foot::with_reads(chain.carrier, |reads| {
                geom::one_foot::search(
                    reads,
                    p,
                    mid,
                    Some((a, b)),
                    band,
                    geom_core::tolerance::SESSION_BOX_EXTENT,
                )
            });
            match found {
                geom::one_foot::FootSearch::Root(root) => root.candidate(),
                _ => return None,
            }
        }
    };
    (t > a && t < b).then_some(t)
}

/// Whether `p`, whose foot on chord `j` of `chain` is at `t` strictly
/// inside its span, stands in that chord's lens on `face` (module docs),
/// `sagitta` its chord's ([`sagitta`]), the chain traversed `forward`
/// (`he_plus`'s way) or against it.
fn in_lens(
    face: &Face<'_>,
    chain: &Chain<'_>,
    j: usize,
    forward: bool,
    p: Point3<f64>,
    t: f64,
    sagitta: f64,
) -> bool {
    let (s, e) = (chain.points[j], chain.points[j + 1]);
    let (a, b) = if forward { (s, e) } else { (e, s) };
    let tri = [a, b, p];
    let reach = (p - chain.carrier.eval(t)).norm();
    // A NaN reach or sagitta reaches nothing.
    let within = reach
        .partial_cmp(&(sagitta + rounding(tri)))
        .is_some_and(|o| o != core::cmp::Ordering::Greater);
    within && face.folded(tri)
}

/// **The chord's sagitta**: the greatest distance of its arc from the
/// chord.
///
/// - A circle's is `sizing::circle_sagitta` over its span.
/// - An ellipse's is the distance from the chord of its point at the
///   chord's parametric middle: an ellipse is an affine image of a
///   circle, which keeps the tangent parallel to the chord at the image of
///   the circle's middle.
/// - Any other arc's (a spline's, a spiric's) is the greatest distance
///   from the chord of 31 points of the arc evenly spaced in its
///   parameter, a figure at or below the true one: (3) may then fail for
///   a point the true sagitta admits, and the face meets the refusal the
///   uncut lens leads to (a fold, or loops that do not bound it) rather
///   than a cut.
fn sagitta(chain: &Chain<'_>, j: usize) -> f64 {
    let (t0, t1) = (chain.ts[j], chain.ts[j + 1]);
    if let Some(circle) = chain.carrier.as_circle() {
        return crate::sizing::circle_sagitta(circle.radius(), t1 - t0);
    }
    let (a, b) = (chain.points[j], chain.points[j + 1]);
    let ab = b - a;
    let length2 = ab.dot(ab);
    let from_chord = |q: Point3<f64>| {
        let s = ((q - a).dot(ab) / length2).clamp(0.0, 1.0);
        (q - (a + ab * s)).norm()
    };
    if chain.carrier.as_ellipse().is_some() {
        return from_chord(chain.carrier.eval(geom_core::mid_param(t0, t1)));
    }
    (1..32)
        .map(|i| from_chord(chain.carrier.eval(t0 + (t1 - t0) * f64::from(i) / 32.0)))
        .fold(0.0, f64::max)
}

#[cfg(test)]
#[path = "lens_rows.rs"]
pub(crate) mod tests;
