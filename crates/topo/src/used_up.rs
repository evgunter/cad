//! **A flat face that a wall uses up, taken off the body before it moves.**
//!
//! Where the walls on either side of a narrow flat move in past each other,
//! the hollow has no such face (`crates/geom-brep/README.md`, O4). An offset
//! door keeps the faces it is handed, so it refuses. [`take_off`] hands it a
//! body without the face: the walls on either side are carried on until they
//! meet, which puts a chamfer's sharp edge back, and the door moves that.
//!
//! **What comes off is read of the moved planes.** The face `F` lies between
//! two walls. In the plane of the moved `F`, each end of the side it has with
//! one of them is past the other, and so for both ([`strip`]). A face that is
//! used up along part of its length only is not such a face, and is left.
//!
//! **All of it comes off together.** Used-up faces that touch are a chain
//! round a corner, or a flat between three of them ([`Taken::facets`]). Every
//! edge of theirs but a strip's two long sides shrinks to a corner, a corner
//! goes to where the walls that are kept meet, and a strip's two sides, then
//! alone round it, become one edge.
//!
//! **That the hollow is the right one is asked of the result**
//! ([`Taken::stands_clear`]). Call the body `B`, the body with the sharp edges
//! `H`, and what was filled in `W`, so `H = B ∪ W`. The hollow `h` was made
//! of `H`, so it stands `t` from the boundary of `H` everywhere and its own
//! boundary exactly so. Where `h` stands `t` or more from all of `W`:
//!
//! - it stands `t` or more from the boundary of `B`, which is part of that of
//!   `H` and part of `W`;
//! - each point of its boundary stands exactly `t` from the boundary of `B`:
//!   the way to its foot on `H` either ends on `B`, or enters `W` through the
//!   boundary of `B` before.
//!
//! So `h` is a hollow of `B`, whole. **The boundary of `h` is all that has to
//! be asked**: `W` is in one piece and reaches the boundary of `H`, which `h`
//! does not, so were a point of `h` nearer to `W` than its boundary is, `W`
//! would run into `h` through that boundary. The faces of `h` are therefore
//! each held apart from a hull of `W`, and not its new edge alone: a wall
//! elsewhere on a body that is not convex can come near `F` too.
//!
//! What this does not show is a second hollow apart from `h`. A move that
//! would leave two is refused by the door, which keeps the solid in one piece.

use std::collections::{BTreeMap, BTreeSet};

use geom::{Curve3, Line, Surface};
use geom_brep::{CurveSelector, EdgeCurveSpec, EdgeDescriptionSpec, StatedCurve, SurfacePair};
use geom_core::k_stats::decide;
use geom_core::{Band, Decide, Margin, Point3, Sign, Tol, Vec3};

use crate::attach::Redescription;
use crate::body::Body;
use crate::entity::{EdgeKey, EntityId, FaceKey, HalfEdgeKey, VertexKey};
use crate::live::proven;
use crate::moved_cells::Dropped;
use crate::offset_together::{corner_arms, solve_planar_corner};

geom_core::decisions! {
    /// How the walls beside a flat face stand to it as they move in.
    pub enum UsedUpRead {
        /// An end of the side it has with one wall is past the other wall.
        Past,
        /// The sharp corner stands outside the face.
        Outside,
        /// An edge that is carried on still runs its own way.
        RunsOn,
        /// The hollow stands a wall's thickness from what was filled in.
        Clear,
    }
}

/// A flat face's plane, its normal out of the material.
#[derive(Clone, Copy)]
struct Flat<T: geom_core::Real> {
    out: Vec3<T>,
    at: Point3<T>,
}

impl<T: geom_core::Real> Flat<T> {
    fn of(body: &Body<T>, face: FaceKey) -> Option<Self> {
        let data = body.proven_face(face);
        let Ok(&Surface::Plane { frame }) = body.get_surface(data.record().surface) else {
            return None;
        };
        let normal: Vec3<T> = frame.axis().into();
        let out = if data.record().sense.same_sense() {
            normal
        } else {
            -normal
        };
        Some(Self {
            out,
            at: frame.origin(),
        })
    }

    fn moved_in(self, by: T) -> Self {
        Self {
            at: self.at - self.out * by,
            ..self
        }
    }

    /// How far `p` stands outside it.
    fn above(&self, p: Point3<T>) -> T {
        self.out.dot(p - self.at)
    }
}

/// A used-up face between two walls that are kept, and its side with each.
struct Strip {
    face: FaceKey,
    sides: [HalfEdgeKey; 2],
}

/// What a face that came off filled in: points whose hull holds it, and the
/// directions that a wall is asked along.
struct Filled<T: geom_core::Real> {
    corners: Vec<Point3<T>>,
    ways: Vec<Vec3<T>>,
}

/// What [`take_off`] took off.
pub(crate) struct Taken<T: geom_core::Real> {
    filled: Vec<Filled<T>>,
    /// What each cell it made is, and the cells that are gone.
    pub(crate) cells: Dropped,
}

impl<T: Decide> Taken<T> {
    /// **Whether every one of `faces` of `hollow` stands `wall` or more from
    /// what was filled in** (module docs), each along some one direction. A
    /// face that no direction parts from it so is not shown to, and nor is one
    /// whose boundary does not hold it: a sphere, a torus, a spline.
    pub(crate) fn stands_clear(
        &self,
        hollow: &Body<T>,
        faces: impl Iterator<Item = FaceKey>,
        wall: T,
        band: Band,
    ) -> bool {
        let faces: Vec<FaceKey> = faces.collect();
        // question-mark: not-a-search — every face has to stand clear.
        self.filled.iter().all(|filled| {
            faces
                .iter()
                .all(|&face| filled.is_clear_of(hollow, face, wall, band))
        })
    }
}

impl<T: Decide> Filled<T> {
    fn is_clear_of(&self, hollow: &Body<T>, face: FaceKey, wall: T, band: Band) -> bool {
        let surface = hollow.get_surface(hollow.proven_face(face).record().surface);
        // A plane's face, and one on rulings, is in the hull of its boundary.
        let held = matches!(
            surface,
            Ok(Surface::Plane { .. } | Surface::Cylinder { .. } | Surface::Cone { .. })
        );
        let Some(&from) = self.corners.first() else {
            return false;
        };
        held && self.ways.iter().any(|&way| {
            let Some([(low, high)]) = crate::shell::reach_along(hollow, face, from, [way]) else {
                return false;
            };
            let own = self.corners.iter().map(|&p| (p - from).dot(way));
            let (least, most) = own.fold((T::zero(), T::zero()), |(a, b), x| (a.min(x), b.max(x)));
            [low - most, least - high].into_iter().any(|gap| {
                let read = decide(UsedUpRead::Clear, Margin::of(gap - wall), band);
                matches!(read, Ok(Sign::Positive | Sign::Zero))
            })
        })
    }
}

/// The half-edges of `face`'s one loop, in order: `None` where it has holes,
/// or meets an edge twice.
fn ring<T: Decide>(body: &Body<T>, face: FaceKey) -> Option<Vec<HalfEdgeKey>> {
    if !body.proven_face(face).record().rings.is_empty() {
        return None;
    }
    let ring: Vec<HalfEdgeKey> = body.proven_face(face).half_edges().into_iter().collect();
    let edges: BTreeSet<EdgeKey> = ring.iter().map(|&he| edge_of(body, he)).collect();
    (edges.len() == ring.len()).then_some(ring)
}

fn edge_of<T: Decide>(body: &Body<T>, he: HalfEdgeKey) -> EdgeKey {
    proven(&body.half_edges, he, EntityId::HalfEdge).edge
}

fn start_of<T: Decide>(body: &Body<T>, he: HalfEdgeKey) -> VertexKey {
    proven(&body.half_edges, he, EntityId::HalfEdge).start
}

/// The face across `he`.
fn across<T: Decide>(body: &Body<T>, he: HalfEdgeKey) -> Option<FaceKey> {
    body.face_of_half_edge(body.mate(he)?)
}

fn is_positive(read: Result<Sign, impl Sized>) -> bool {
    matches!(read, Ok(Sign::Positive))
}

/// **The pairs of sides between which `face` is used up** (module docs), as
/// places in its `ring`, where every wall round it moves in by `wall`.
fn strip<T: Decide>(
    body: &Body<T>,
    face: FaceKey,
    ring: &[HalfEdgeKey],
    (wall, band): (T, Band),
) -> Option<Vec<[usize; 2]>> {
    let own = Flat::of(body, face)?.moved_in(wall);
    let beside: Vec<Flat<T>> = ring
        .iter()
        .map(|&he| Some(Flat::of(body, across(body, he)?)?.moved_in(wall)))
        .collect::<Option<_>>()?;
    let n = ring.len();
    // The moved corner that each side starts at, where it is read.
    let corners: Vec<Option<Point3<T>>> = (0..n)
        .map(|i| {
            let vertex = start_of(body, ring[i]);
            let here = body.point_of(vertex, proven(&body.vertices, vertex, EntityId::Vertex));
            let planes = [own, beside[(i + n - 1) % n], beside[i]].map(|p| (p.out, p.at));
            let arms = corner_arms(body, vertex).ok()?;
            solve_planar_corner(here, &planes, &arms, band).ok()
        })
        .collect();
    let past = |side: usize, wall: usize| {
        [corners[side], corners[(side + 1) % n]].iter().all(|p| {
            p.is_some_and(|p| {
                let by = Margin::of(beside[wall].above(p));
                is_positive(decide(UsedUpRead::Past, by, band))
            })
        })
    };
    let mut pairs = Vec::new();
    for i in 0..n {
        for j in i + 2..n {
            if (i, j) != (0, n - 1) && past(i, j) && past(j, i) {
                pairs.push([i, j]);
            }
        }
    }
    Some(pairs)
}

/// **Takes every flat face that a wall of `wall` uses up off `body`**, among
/// `faces`, those of one solid (module docs). `moves_in` says which of them
/// move in: a face beside one that stays is left.
///
/// `None`, with `body` as it was, where there is none, or where one of them
/// does not come off: its walls do not meet outside it, or it is a shape that
/// is not read. The refusal of the move then stands.
pub(crate) fn take_off<T: Decide + crate::props::AtRestPolicy>(
    body: &mut Body<T>,
    faces: &[FaceKey],
    moves_in: impl Fn(FaceKey) -> bool,
    wall: T,
    (band, tol): (Band, Tol),
) -> Option<Taken<T>> {
    let mut rings: BTreeMap<FaceKey, Vec<HalfEdgeKey>> = BTreeMap::new();
    let mut charts: BTreeMap<crate::SurfaceKey, usize> = BTreeMap::new();
    for &face in faces {
        *charts
            .entry(body.proven_face(face).record().surface)
            .or_default() += 1;
    }
    for &face in faces {
        let alone = charts[&body.proven_face(face).record().surface] == 1;
        let Some(ring) = ring(body, face).filter(|_| alone && moves_in(face)) else {
            continue;
        };
        let moved = |&he: &HalfEdgeKey| across(body, he).is_some_and(&moves_in);
        if ring.iter().all(moved) {
            rings.insert(face, ring);
        }
    }
    let read: BTreeMap<FaceKey, Vec<[usize; 2]>> = rings
        .iter()
        .filter_map(|(&face, ring)| Some((face, strip(body, face, ring, (wall, band))?)))
        .filter(|(_, pairs)| !pairs.is_empty())
        .collect();
    let mut strips = Vec::new();
    for (&face, pairs) in &read {
        let ring = &rings[&face];
        let kept = |i: usize| across(body, ring[i]).is_some_and(|f| !read.contains_key(&f));
        let mut between = pairs.iter().filter(|p| p.iter().all(|&i| kept(i)));
        // Between two pairs of walls, neither is told to be the one.
        let (Some(&[i, j]), None) = (between.next(), between.next()) else {
            return None;
        };
        strips.push(Strip {
            face,
            sides: [ring[i], ring[j]],
        });
    }
    if strips.is_empty() {
        return None;
    }
    // A flat between strips alone, at their short ends: a face that a strip runs
    // along is a wall, whatever else is round it.
    let sides: BTreeSet<HalfEdgeKey> = strips.iter().flat_map(|s| s.sides).collect();
    let ends_a_strip = |he: HalfEdgeKey| {
        across(body, he).is_some_and(|f| read.contains_key(&f))
            && body.mate(he).is_some_and(|mate| !sides.contains(&mate))
    };
    let facets: Vec<FaceKey> = rings
        .iter()
        .filter(|&(&face, ring)| {
            !read.contains_key(&face)
                && Flat::of(body, face).is_some()
                && ring.iter().all(|&he| ends_a_strip(he))
        })
        .map(|(&face, _)| face)
        .collect();
    let mut staged = body.clone();
    let taken = without(body, &mut staged, (&rings, &strips, &facets), (band, tol))?;
    body.adopt(staged);
    Some(taken)
}

/// The vertices that come to one place, each under the first of them.
struct Places(BTreeMap<VertexKey, VertexKey>);

impl Places {
    fn of(&self, mut v: VertexKey) -> VertexKey {
        while let Some(&up) = self.0.get(&v).filter(|&&up| up != v) {
            v = up;
        }
        v
    }

    /// Whether `a` and `b` were not one place already.
    fn join(&mut self, a: VertexKey, b: VertexKey) -> bool {
        let (a, b) = (self.of(a), self.of(b));
        self.0.insert(a.max(b), a.min(b));
        a != b
    }
}

fn without<T: Decide + crate::props::AtRestPolicy>(
    body: &Body<T>,
    staged: &mut Body<T>,
    (rings, strips, facets): (
        &BTreeMap<FaceKey, Vec<HalfEdgeKey>>,
        &[Strip],
        &[FaceKey],
    ),
    (band, tol): (Band, Tol),
) -> Option<Taken<T>> {
    let off: BTreeSet<FaceKey> = strips.iter().map(|s| s.face).chain(facets.iter().copied()).collect();
    let sides: BTreeSet<HalfEdgeKey> = strips.iter().flat_map(|s| s.sides).collect();
    let point = |v: VertexKey| body.point_of(v, proven(&body.vertices, v, EntityId::Vertex));

    // ---- Decide: what shrinks to what, and where that is. ----
    let own = || off.iter().flat_map(|f| &rings[f]).copied();
    let mut places = Places(own().map(|he| start_of(body, he)).map(|v| (v, v)).collect());
    let shrinks: BTreeSet<EdgeKey> = own()
        .filter(|he| !sides.contains(he))
        .map(|he| edge_of(body, he))
        .collect();
    let mut tree = Vec::new();
    let mut closing = Vec::new();
    for &edge in &shrinks {
        let (a, b) = crate::query::edge_ends(body, edge);
        if places.join(a, b) {
            tree.push(edge);
        } else {
            closing.push(edge);
        }
    }
    let mut groups: BTreeMap<VertexKey, Vec<VertexKey>> = BTreeMap::new();
    for v in places.0.keys().copied().collect::<Vec<_>>() {
        groups.entry(places.of(v)).or_default().push(v);
    }
    let mut corners: BTreeMap<VertexKey, (Point3<T>, Vec<FaceKey>)> = BTreeMap::new();
    for (&at, group) in &groups {
        let kept: BTreeSet<FaceKey> = group
            .iter()
            .flat_map(|&v| body.faces_of_vertex_linked(v))
            .filter(|f| !off.contains(f))
            .collect();
        let mut planes: Vec<(crate::SurfaceKey, Flat<T>)> = Vec::new();
        for &face in &kept {
            let surface = body.proven_face(face).record().surface;
            // Two faces of one plane part along an edge that no two planes
            // place.
            if planes.iter().any(|&(s, _)| s == surface) {
                return None;
            }
            planes.push((surface, Flat::of(body, face)?));
        }
        let planes: Vec<_> = planes.iter().map(|(_, p)| (p.out, p.at)).collect();
        let mut arms = Vec::new();
        for &v in group {
            arms.extend(corner_arms(body, v).ok()?);
        }
        let placed = solve_planar_corner(point(at), &planes, &arms, band).ok()?;
        corners.insert(at, (placed, kept.into_iter().collect()));
    }
    let lands = |v: VertexKey| corners.get(&places.of(v)).map_or_else(|| point(v), |c| c.0);
    let mut filled = Vec::new();
    for &face in &off {
        let flat = Flat::of(body, face)?;
        let was = rings[&face].iter().map(|&he| point(start_of(body, he)));
        let mut hull: Vec<Point3<T>> = was.clone().collect();
        let mut ways = vec![flat.out];
        for (i, from) in was.clone().enumerate() {
            let to = lands(start_of(body, rings[&face][i]));
            let outside = decide(UsedUpRead::Outside, Margin::of(flat.above(to)), band);
            // question-mark: not-a-search — every corner has to be outside.
            if !is_positive(outside) {
                return None;
            }
            let next = hull[(i + 1) % rings[&face].len()];
            ways.push((next - from).cross(flat.out).normalize());
            hull.push(to);
        }
        filled.push(Filled {
            corners: hull,
            ways,
        });
    }

    // ---- Mutation. ----
    let mut work = staged.begin_surgery();
    // An edge that closes a ring of those that shrink goes with the facet
    // inside the ring.
    for &edge in &closing {
        let record = proven(&work.edges, edge, EntityId::Edge).clone();
        let inside = [record.he_plus, record.he_minus]
            .into_iter()
            .find(|&he| work.face_of_half_edge(he).is_some_and(|f| facets.contains(&f)))?;
        work.kef_minting(inside, tol).ok()?;
    }
    for &edge in &tree {
        let he = proven(&work.edges, edge, EntityId::Edge).he_plus;
        let members = work.kev_merged_members(he).ok()?;
        let chords: Vec<_> = members
            .iter()
            .map(|m| (m.edge, EdgeCurveSpec::line_between(m.start, m.end)))
            .collect();
        work.kev_describing(he, &chords, tol).ok()?;
    }
    let mut made: Vec<EdgeKey> = Vec::new();
    for s in strips {
        let left: Vec<HalfEdgeKey> = work.proven_face(s.face).half_edges().into_iter().collect();
        if left.len() != 2 || !s.sides.iter().all(|he| left.contains(he)) {
            return None;
        }
        work.kef_minting(s.sides[1], tol).ok()?;
        made.push(edge_of(&work, s.sides[0]));
    }
    let mut at: BTreeMap<VertexKey, Vec<FaceKey>> = BTreeMap::new();
    for (place, group) in &groups {
        let live = group.iter().find(|&&v| work.get_vertex(v).is_some())?;
        let (point, kept) = &corners[place];
        work.move_vertices(&[*live], *point)?;
        at.insert(*live, kept.clone());
    }
    let mut specs: Vec<(EdgeKey, Redescription<T>)> = Vec::new();
    let carried: BTreeSet<EdgeKey> = at
        .keys()
        .flat_map(|&v| work.vertex_orbit_linked(v))
        .map(|he| edge_of(&work, he))
        .collect();
    for edge in carried {
        let (start, end) = crate::query::edge_ends(&work, edge);
        let p = [start, end].map(|v| work.point_of(v, proven(&work.vertices, v, EntityId::Vertex)));
        let (from, to) = crate::query::edge_ends(body, edge);
        let ran = (point(to) - point(from)).normalize();
        let runs = decide(UsedUpRead::RunsOn, Margin::of((p[1] - p[0]).dot(ran)), band);
        // question-mark: not-a-search — every edge has to run on.
        if !is_positive(runs) {
            return None;
        }
        let [a, b] = crate::wedge_reach::edge_faces(&work, edge)
            .map(|f| work.proven_face(f).record().surface);
        let (line, length) = Line::chord(p[0], p[1]);
        let middle = line.at(length / T::integer(2));
        specs.push((
            edge,
            Redescription::TakesCurve(EdgeCurveSpec {
                description: EdgeDescriptionSpec::Intersection {
                    pair: SurfacePair::new(a, b),
                    selector: CurveSelector::Witness(middle),
                },
                carrier: StatedCurve::new(Curve3::Line(line)),
                param_start: T::zero(),
                param_end: length,
            }),
        ));
    }
    work.set_face_surfaces_describing(Vec::new(), &specs, tol).ok()?;
    let mut cells = Dropped::default();
    for edge in made {
        let mut met = crate::wedge_reach::edge_faces(&work, edge);
        met.sort_unstable();
        cells.edges.insert(edge, met);
    }
    work.close_gated("used_up::take_off").ok()?;
    cells.corners = at;
    cells.gone = off
        .iter()
        .map(|&f| crate::Cell::Face(f))
        .chain(own().map(|he| crate::Cell::Edge(edge_of(body, he))))
        .chain(places.0.keys().map(|&v| crate::Cell::Vertex(v)))
        .collect();
    Some(Taken { filled, cells })
}
