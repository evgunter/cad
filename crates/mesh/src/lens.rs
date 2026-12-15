//! **The chord's lens** (`crates/mesh/README.md` `[mesh.sizing]`, *rim
//! chords use the face's grid step*, its last paragraph): on a plane,
//! cylinder or cone face no boundary point stands in the lens of a chord
//! of the same face, between the chord and its arc. Where one does, the
//! chord takes a point at its foot on the arc.
//!
//! The read is today's means of that principle. A boundary point `P` of
//! face `f` stands in the lens of a chord `A → B` of `f` (in the loop's
//! order, so the face is on its left) when all four hold:
//!
//! 1. **the triangle `(A, B, P)` is wound against `f`**, by the one fold
//!    read (`crate::validate::folded`, a tie read as a fold);
//! 2. **`P`'s foot `F` on the chord's arc is strictly inside the arc**:
//!    the foot is found by the arc's parameter ([`foot_on`]) and clamped to
//!    the arc's span, so a foot at or past an end is that end exactly.
//!    A foot that rounding moves a hair inside an end belongs to a point
//!    on that end's normal to the arc, which the fold read (1) finds on
//!    the face's side of the chord by the chord's own angle, far past the
//!    triangle's rounding: a rim whose points stand square to another
//!    rim's chord ends is not cut by where the foot rounds;
//! 3. **`P` is on the face's side of the arc at the foot**, past the
//!    rounding: `(P − F)·(n(F) × T(F))` exceeds the rounding allowance at
//!    the triangle's coordinate scale (`crate::cert::rounding_allowance`),
//!    with `n` the face's outward normal and `T` the arc's tangent in the
//!    loop's order;
//! 4. **`P` is nearer its foot than the chord's sagitta** ([`sagitta`]),
//!    the arc's greatest distance from the chord.
//!
//! (4) is a necessary condition for standing in the lens: every point
//! between a chord and its arc is within the sagitta of the arc. On a
//! plane the first three imply it. On a curved face they do not, since a
//! triangle long beside the face's curvature reads folded at its far
//! corner: on an oblique cut of a cylinder of radius 0.5 about
//! `(1, 1, 1)/√3`, the chord `(0.683, 0.183, 0.866) → (0.254, 0.254,
//! 0.866)` and the point `(0.394, −0.106, −0.289)` 1.19 below it, under
//! the arc, read a dot of +0.46 at the chord's start and −0.044 at the
//! point, and the point is no nearer the lens than the length of the
//! wall.
//!
//! `P` is any boundary point of `f` that is not the chord's own end by
//! identity (a topology vertex, or one chord point of one edge): a point
//! of another edge at the same position is read.
//!
//! A round reads every face against the same chords and applies its cuts
//! together, so no order of faces or edges is read: a chord a round finds
//! in several lenses takes the one foot nearest its arc's parametric
//! middle, the lesser parameter on a tie. Rounds repeat until none stands
//! in a lens, at most [`MAX_LENS_ROUNDS`], past which the face refuses
//! ([`TessellateError::ChordLensUncut`]).
//!
//! **Its cost.** A round reads each face against its own chords: a box
//! tree over the face's `n` boundary points (`bvh::Bvh`, `O(n log n)` to
//! build), queried by each of its `c` curved chords with that chord's
//! lens region (`O(log n)` each, plus the `k` points the regions hold,
//! each then read against its chord once). A point outside a chord's
//! region fails condition (4), so the region drops no point the read
//! would find. On a face whose chords are short beside the distances
//! between its loops, `k` is about the chords' own neighbours, and a
//! round costs `O((n + c) log n)`: linear in the holes of a perforated
//! plate, where reading every point against every arc is quadratic
//! (`tests::the_lens_read_grows_with_the_holes_not_their_square`).
//!
//! The rounds run after the chord pass's floors (`crate::chords`). A cut
//! only adds points, so every chord it leaves spans no more of a lattice
//! than the chord it split, and every floor still holds.

use std::collections::{BTreeMap, HashMap, HashSet};

use geom::{Curve3, Surface};
use geom_core::{Point3, Vec3};
use topo::{Body, EdgeKey, FaceKey, VertexKey};

use crate::types::TessellateError;

/// **The cut's round budget.** A round cuts each chord it finds at one
/// point's foot, and that point's foot is then an end of both new chords,
/// so each round clears at least one point of every lens it cuts; on a
/// plane a sub-chord's lens lies inside its chord's, so no point enters
/// one (inferred, not proven, on a cylinder or cone). The rounds are
/// therefore at most the most points standing in one chord's lens. The
/// suites' deepest pass takes one round
/// (`tests::a_hole_in_a_rim_chords_lens_is_open_once_the_chord_is_cut`);
/// the budget is a ceiling on that count that no body read approaches.
pub(crate) const MAX_LENS_ROUNDS: usize = 16;

/// One edge's chain as the rounds read and cut it: the carrier, its
/// parameters (ends included, `he_plus`-forward) and their points (the
/// ends the topology vertices' own, bitwise).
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

    /// The interior parameters, in order.
    pub(crate) fn interior(&self) -> &[f64] {
        &self.ts[1..self.ts.len() - 1]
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

/// Whether the rule reads face `surface`'s chords: a plane, cylinder or
/// cone.
fn read_on(surface: &Surface<f64>) -> bool {
    matches!(
        surface,
        Surface::Plane { .. } | Surface::Cylinder { .. } | Surface::Cone { .. }
    )
}

/// One chord's cut in a round: the foot's distance from its arc's
/// parametric middle, and the foot.
type Cut = (f64, f64);

/// **The rounds** (module docs), over `chains`, every edge's: each round
/// reads every face the rule reads and the chart lanes mesh against the
/// chains as they stand, then cuts. Answers the rounds that cut.
///
/// # Errors
///
/// [`TessellateError::ChordLensUncut`] on the first face, in arena order,
/// still holding a point in a lens after [`MAX_LENS_ROUNDS`] rounds; a
/// missing entity as the tessellator names it.
pub(crate) fn cut(
    body: &Body<f64>,
    routes: &crate::tessellate::Routes,
    chains: &mut HashMap<EdgeKey, Chain<'_>>,
) -> Result<usize, TessellateError> {
    let faces = faces_read(body, routes)?;
    for round in 0..=budget() {
        let mut cuts: BTreeMap<(EdgeKey, usize), Cut> = BTreeMap::new();
        let mut first = None;
        for face in &faces {
            if let Some(edge) = read_face(face, chains, &mut cuts) {
                first.get_or_insert((face.key, edge));
            }
        }
        if cuts.is_empty() {
            #[cfg(test)]
            tests::record(round);
            return Ok(round);
        }
        if round == budget() {
            let Some((face, edge)) = first else {
                unreachable!("a round with a cut read it on a face")
            };
            return Err(TessellateError::ChordLensUncut { face, edge });
        }
        #[cfg(test)]
        tests::note(cuts.len());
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
    unreachable!("the last round returns")
}

/// A face the rule reads: its key, surface and sense, and its loops'
/// traversals `(edge, forward)`.
struct Face<'a> {
    key: FaceKey,
    surface: &'a Surface<f64>,
    sense: bool,
    walk: Vec<(EdgeKey, bool)>,
}

/// Every face of a kind the rule reads whose route meshes it, in arena
/// order.
fn faces_read<'a>(
    body: &'a Body<f64>,
    routes: &crate::tessellate::Routes,
) -> Result<Vec<Face<'a>>, TessellateError> {
    let mut faces = Vec::new();
    for (fk, record) in body.faces() {
        let surface = crate::tessellate::face_surface(body, fk)?;
        if !read_on(surface) || routes.lane(fk)?.is_none() {
            continue;
        }
        let Some(view) = body.face(fk) else { continue };
        let mut walk = Vec::new();
        for (lk, _, _) in view.loops() {
            walk.extend(crate::boundary::loop_edges(body, lk, fk)?);
        }
        faces.push(Face {
            key: fk,
            surface,
            sense: record.sense,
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

/// Reads one face's chords against its boundary points, noting each
/// chord a point stands in the lens of in `cuts`; the first such chord's
/// edge.
///
/// A point is read against a chord only where it lies in the chord's
/// **lens region** ([`lens_region`]): a point outside it is no nearer
/// the arc than the sagitta, so condition (4) fails there. The points
/// are found through a box tree over the face's boundary points
/// (`bvh::Bvh`), so a face of `n` boundary points and `c` curved chords
/// costs `O(n log n)` to build the tree and `O(c log n + k)` to query it,
/// for the `k` points the regions hold, each read once against its chord.
fn read_face(
    face: &Face<'_>,
    chains: &HashMap<EdgeKey, Chain<'_>>,
    cuts: &mut BTreeMap<(EdgeKey, usize), Cut>,
) -> Option<EdgeKey> {
    let mut fired = None;
    let mut seen = HashSet::new();
    let mut points = Vec::new();
    for &(ek, _) in &face.walk {
        let Some(chain) = chains.get(&ek) else {
            continue;
        };
        for (i, &p) in chain.points.iter().enumerate() {
            let id = chain.id(ek, i);
            if seen.insert(id) {
                points.push((id, p));
            }
        }
    }
    let boxes: Vec<bvh::Aabb> = points
        .iter()
        .map(|&(_, p)| bvh::Aabb::from_points([p]).unwrap_or_else(bvh::Aabb::poison))
        .collect();
    let tree = bvh::Bvh::build(&boxes);
    let mut read = HashSet::new();
    for &(ek, forward) in &face.walk {
        let Some(chain) = chains.get(&ek) else {
            continue;
        };
        if !chain.carrier.is_curved() || !read.insert((ek, forward)) {
            continue;
        }
        for j in 0..chain.ts.len() - 1 {
            let sag = sagitta(chain, j);
            let candidates = tree.overlapping(LENS_SITE, &lens_region(chain, j, sag));
            #[cfg(test)]
            tests::note_read(candidates.len());
            for k in candidates {
                let (id, p) = points[k];
                if id == chain.id(ek, j) || id == chain.id(ek, j + 1) {
                    continue;
                }
                let Some(t) = foot_on(chain, j, p) else {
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

/// **Chord `j`'s lens region**: a box every point of the chord's lens
/// read lies in. A point in the lens is within `sagitta` of its foot
/// (condition 4), a point the carrier evaluates on the arc; so the region
/// is the arc's box grown by `sagitta` and by the rounding allowance at
/// the box's coordinate scale.
///
/// - A circle's arc of at most half a turn (every chord the pass makes,
///   under the angular cap) has every point within its sagitta of the
///   chord between the carrier's own points at its ends, so its box is
///   that chord's grown by the sagitta.
/// - Any other arc's box is its cover's (`geom::Curve3::cover_over_at`
///   over the chord's span), the sagitta of an arc not a circle being
///   sampled; an arc with no cover reads the poison box, which every
///   point meets.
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
        let ends = [at(j), at(j + 1)];
        let Some(chord) = bvh::Aabb::from_points(ends) else {
            return bvh::Aabb::poison();
        };
        (chord, 2.0 * sagitta)
    } else {
        match chain.carrier.cover_over_at(a, b) {
            Ok(cover) => (cover.aabb(0.0), sagitta),
            Err(_) => return bvh::Aabb::poison(),
        }
    };
    let corner = |x: f64, y: f64, z: f64| Point3::new(x, y, z);
    let scale = crate::cert::coordinate_scale([
        corner(arc.min_x, arc.min_y, arc.min_z),
        corner(arc.max_x, arc.max_y, arc.max_z),
        chain.points[j],
    ]);
    arc.padded(reach + crate::cert::rounding_allowance(scale))
}

/// **The foot of `p` strictly inside chord `j` of `chain`**, its
/// parameter strictly between the chord's.
///
/// A circle's foot is `p`'s azimuth about it, read within half a turn of
/// the chord's middle, and a point on the axis has none (every point of
/// the circle is as near). Another curve's foot is the root of
/// `(C(t) − p)·C′(t)` where it falls from negative at the chord's start
/// to positive at its end, found by bisection: the nearest point of the
/// arc wherever the distance has one minimum along it, which an arc short
/// beside its curvature has for every point near it.
fn foot_on(chain: &Chain<'_>, j: usize, p: Point3<f64>) -> Option<f64> {
    let (a, b) = (chain.ts[j], chain.ts[j + 1]);
    if chain.carrier.as_circle().is_some() {
        let Some(azimuth) = chain.carrier.azimuth(p) else {
            unreachable!("a circle reads an azimuth")
        };
        if azimuth.is_undirected() {
            return None;
        }
        let t = azimuth.near(geom_core::mid_param(a, b));
        return (t > a && t < b).then_some(t);
    }
    let slope = |t: f64| (chain.carrier.eval(t) - p).dot(chain.carrier.deriv(t));
    let falls = slope(a).partial_cmp(&0.0) == Some(core::cmp::Ordering::Less);
    let rises = slope(b).partial_cmp(&0.0) == Some(core::cmp::Ordering::Greater);
    if !(falls && rises) {
        return None;
    }
    let (mut lo, mut hi) = (a, b);
    loop {
        let mid = geom_core::mid_param(lo, hi);
        if mid <= lo || mid >= hi {
            break;
        }
        if slope(mid) < 0.0 {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    let t = if slope(hi).abs() < slope(lo).abs() {
        hi
    } else {
        lo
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
    let allowance = crate::cert::rounding_allowance(crate::cert::coordinate_scale(tri));
    let foot = chain.carrier.eval(t);
    let outward =
        |q: Point3<f64>| geom_brep::implicit_outward_normal(face.surface, face.sense, q).vec();
    let tangent = chain.carrier.deriv(t);
    let tangent = if forward { tangent } else { -tangent };
    let left: Vec3<f64> = outward(foot).cross(tangent);
    // Each test passes only on a number that decides it: a NaN fails.
    let above = |x: f64, bound: f64| x.partial_cmp(&bound) == Some(core::cmp::Ordering::Greater);
    if !above((p - foot).dot(left), allowance * left.norm()) {
        return false;
    }
    if !above(sagitta, (p - foot).norm()) {
        return false;
    }
    let normal = (b - a).cross(p - a);
    // A corner with no outward normal (a cone's apex) is not read.
    let no_normal = tri.map(|q| !outward(q).norm().is_finite());
    crate::validate::folded(face.surface, face.sense, normal, tri, no_normal)
}

/// **The chord's sagitta**: the greatest distance of its arc from the
/// chord. A circle's is `ρ·(1 − cos(Δt/2))` over its span `Δt`; any other
/// arc's is the greatest distance from the chord of 31 points of the arc
/// evenly spaced in its parameter, a figure at or below the true one, so
/// the bound it sets is at worst stricter than the lens's own.
fn sagitta(chain: &Chain<'_>, j: usize) -> f64 {
    let (t0, t1) = (chain.ts[j], chain.ts[j + 1]);
    if let Curve3::Circle(c) = chain.carrier {
        return c.radius() * (1.0 - geom_core::Real::cos(0.5 * (t1 - t0)));
    }
    let (a, b) = (chain.points[j], chain.points[j + 1]);
    let ab = b - a;
    let length2 = ab.dot(ab);
    (1..32)
        .map(|i| {
            let q = chain.carrier.eval(t0 + (t1 - t0) * f64::from(i) / 32.0);
            let s = ((q - a).dot(ab) / length2).clamp(0.0, 1.0);
            (q - (a + ab * s)).norm()
        })
        .fold(0.0, f64::max)
}

/// The round budget: [`MAX_LENS_ROUNDS`], or under `cfg(test)` an
/// override a row sets to reach the refusal through the real call path
/// (`tests::BUDGET`).
fn budget() -> usize {
    #[cfg(test)]
    if let Some(k) = tests::BUDGET.with(std::cell::Cell::get) {
        return k;
    }
    MAX_LENS_ROUNDS
}

#[cfg(test)]
#[path = "lens_rows.rs"]
pub(crate) mod tests;
