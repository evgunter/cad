//! **What a finish carries** (`[topology.tiers]`): the embedding
//! certificate is one fact per pair of faces, of the two faces and the
//! cells they share, so a finish handed the finished bodies it was built
//! from ([`crate::Built::built_from`]) keeps the fact of every pair it
//! finds unchanged in one of them and asks the rest.
//!
//! **Unchanged is compared, never declared.** A face is its operand
//! face's where every value the two bodies and tier 3 keep of it is the
//! same ([`same_face`], which says what is compared, what is left out and
//! what nothing holds it to). A pair of two such faces of one solid of one
//! operand is unchanged where the two share, place for place, the edges,
//! vertices and points they shared there, and still wear one surface record
//! where they wore one, and its answer is the operand's.
//!
//! **A pair from two operands is asked.** Each face is matched within
//! each operand alone, and a pair is carried only from the operand both
//! its faces match in. A face bit-identical to faces of both operands is
//! each operand's, and a pair both of whose faces lie in one operand is
//! that operand's pair, wherever the door took the faces from.
//!
//! **Two things are called a tie.** A *kept tie* is a tier-3 fact: two
//! edges leaving one vertex along one ray ([`crate::TiedVertex`]); a face
//! with one is not matched, nor one at whose vertex an edge leaves along a
//! face ([`crate::EdgeAlongFace`]). A *record tie* is a contact a record states
//! between two cells of one solid, which the question reads as one shared
//! cell ([`crate::rest_facts::RecordTies`]). A face the operand's question
//! read under a record tie matches none either
//! ([`crate::rest_facts::RecordTies::faces_read`]): its answers were given
//! beside that tie, and only a solid with no record tie of its own reaches
//! the carry (`validate`'s at-rest gate asks a tied solid whole).
//!
//! **A finished body's image under an isometry** keeps every keyed cell
//! of its source ([`FinishedOperand::image_of`]): its faces are compared
//! by key and boundary keys, the shape up to isometry keeping the verdict.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use geom_core::Real;

use crate::clearance::Asked;
use crate::rest_facts::FaceFacts;
use crate::{Body, EdgeKey, FaceKey, HalfEdgeKey, LoopBoundary, PointKey, Tier3Facts, VertexKey};

/// **A finished body as a later finish reads it**: its body and tier 3's
/// facts on it. Handed to a finish through [`crate::Built::built_from`];
/// opaque.
#[derive(Clone)]
pub struct FinishedOperand<T: Real> {
    body: Arc<Body<T>>,
    facts: Arc<Tier3Facts<T>>,
    /// Read by key: the body being finished is this one's image under an
    /// isometry, every key kept ([`Self::image_of`]).
    image: bool,
}

// MEASUREMENT ONLY: a face by its surface, sense, loops, and each slot's
// point and edge carrier, in walk order; bit for bit, by value, no key.
fn measure_face<T: Real>(body: &Body<T>, face: FaceKey, b: &Boundary) -> u64 {
    use core::hash::{Hash as _, Hasher as _};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    format!("{:?}", body.face_surface(face)).hash(&mut h);
    (b.sense, &b.loops).hash(&mut h);
    for slot in &b.slots {
        if let Some(v) = body.get_vertex(slot.vertex) {
            format!("{:?}", body.point_of(slot.vertex, v)).hash(&mut h);
        }
        if let Some(c) = slot.edge.and_then(|e| body.edge(e)).and_then(|e| e.certified()) {
            format!("{:?}", c.carrier()).hash(&mut h);
        }
    }
    h.finish()
}

fn measure_faces<T: Real>(body: &Body<T>) -> BTreeMap<FaceKey, (u64, Boundary)> {
    body.faces()
        .filter_map(|(k, _)| {
            let b = boundary_of(body, k)?;
            Some((k, (measure_face(body, k, &b), b)))
        })
        .collect()
}

// MEASUREMENT ONLY: a body by its faces' prints.
pub(crate) fn measure_print<T: Real>(body: &Body<T>) -> u64 {
    use core::hash::{Hash as _, Hasher as _};
    let mut prints: Vec<u64> = measure_faces(body).values().map(|f| f.0).collect();
    prints.sort_unstable();
    let mut h = std::collections::hash_map::DefaultHasher::new();
    (core::any::type_name::<T>(), prints).hash(&mut h);
    h.finish()
}

// MEASUREMENT ONLY: of `pairs`, how many this process has met before: the
// two faces' prints and how their boundaries share.
pub(crate) fn measure_repeats<T: Real>(
    body: &Body<T>,
    pairs: impl Iterator<Item = (FaceKey, FaceKey)>,
) -> usize {
    use core::hash::{Hash as _, Hasher as _};
    static SEEN: std::sync::Mutex<BTreeSet<u64>> = std::sync::Mutex::new(BTreeSet::new());
    let faces = measure_faces(body);
    let mut again = 0;
    for (a, b) in pairs {
        let (Some(x), Some(y)) = (faces.get(&a), faces.get(&b)) else { continue };
        let (x, y) = if x.0 <= y.0 { (x, y) } else { (y, x) };
        let mut h = std::collections::hash_map::DefaultHasher::new();
        (core::any::type_name::<T>(), a == b, x.0, y.0, shares(&x.1.slots, &y.1.slots)).hash(&mut h);
        if let Ok(mut seen) = SEEN.lock() {
            again += usize::from(!seen.insert(h.finish()));
        }
    }
    again
}

impl<T: Real> core::fmt::Debug for FinishedOperand<T> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("FinishedOperand")
            .field("faces", &self.body.faces().count())
            .field("image", &self.image)
            .finish()
    }
}

impl<T: Real> FinishedOperand<T> {
    // MEASUREMENT ONLY.
    pub(crate) fn measured(&self) -> u64 {
        measure_print(&self.body)
    }

    /// A finished body and tier 3's facts on it.
    pub(crate) fn of(body: Arc<Body<T>>, facts: Arc<Tier3Facts<T>>) -> Self {
        Self {
            body,
            facts,
            image: false,
        }
    }

    /// This operand read by key: the body finished beside it is its image
    /// under an isometry, with every key kept. Its one caller is
    /// [`crate::Built::image_of`], whose one caller is
    /// [`crate::LeafBody::moved_by`] handing the source of its own image.
    #[must_use]
    pub(crate) fn image_of(self) -> Self {
        Self {
            image: true,
            ..self
        }
    }
}

/// **One place on a face's boundary**: a half-edge, or a loop's lone
/// vertex, with the vertex and point it starts at.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Slot {
    half: Option<HalfEdgeKey>,
    edge: Option<EdgeKey>,
    vertex: VertexKey,
    point: PointKey,
}

/// A face's boundary: its sense, each loop's role (outer or not) and
/// length, outer first, and its slots in that order, each loop from its
/// stored first.
#[derive(Debug)]
struct Boundary {
    sense: bool,
    loops: Vec<(bool, usize)>,
    slots: Vec<Slot>,
}

fn boundary_of<T: Real>(body: &Body<T>, face: FaceKey) -> Option<Boundary> {
    let f = body.face(face)?;
    let crate::Face {
        surface: _, // compared by content (`same_face`)
        sense,
        outer: _, // walked below, each loop with its role
        rings: _,
        shell: _, // back-pointer: the pair is of one solid (`Carry::asked`)
    } = f.record();
    let place = |half: Option<HalfEdgeKey>, edge, vertex| {
        let crate::Vertex {
            point,
            emanating: _, // any one half-edge at the vertex, no reading
        } = *body.get_vertex(vertex)?;
        Some(Slot {
            half,
            edge,
            vertex,
            point,
        })
    };
    let (mut loops, mut slots) = (Vec::new(), Vec::new());
    for (_, l, role) in f.loops() {
        let before = slots.len();
        let crate::Loop {
            boundary,
            face: _, // back-pointer to `face`
        } = *l;
        match boundary {
            LoopBoundary::Empty { vertex } => slots.push(place(None, None, vertex)?),
            LoopBoundary::Cycle { first } => {
                for he in body.loop_cycle(first)? {
                    let crate::HalfEdge {
                        edge,
                        start,
                        parent_loop: _, // back-pointer to the loop walked
                        next: _,        // the walk itself
                        prev: _,
                    } = *body.get_half_edge(he)?;
                    slots.push(place(Some(he), Some(edge), start)?);
                }
            }
        }
        loops.push((role.is_outer(), slots.len() - before));
    }
    Some(Boundary {
        sense: sense.same_sense(),
        loops,
        slots,
    })
}

/// **How two boundaries share**: each pair of places, one on each,
/// holding one edge, one vertex or one point, and which. Of a face with
/// itself, how it meets itself.
fn shares(a: &[Slot], b: &[Slot]) -> Vec<(usize, usize, [bool; 3])> {
    let mut out = Vec::new();
    for (i, x) in a.iter().enumerate() {
        for (j, y) in b.iter().enumerate() {
            let how = [
                x.edge.is_some() && x.edge == y.edge,
                x.vertex == y.vertex,
                x.point == y.point,
            ];
            if how.iter().any(|&h| h) {
                out.push((i, j, how));
            }
        }
    }
    out
}

/// Whether two faces of `body` wear one surface record.
fn one_record<T: Real>(body: &Body<T>, a: FaceKey, b: FaceKey) -> bool {
    let surface = |f| body.get_face(f).map(|f| f.surface);
    (surface(a).zip(surface(b)))
        .is_some_and(|(a, b)| Body::one_surface_record((body, a), (body, b)))
}

/// One side of a face comparison: a body, its facts, a face and its
/// boundary.
struct Side<'a, T: Real> {
    body: &'a Body<T>,
    facts: &'a Tier3Facts<T>,
    face: FaceKey,
    boundary: &'a Boundary,
}

/// What a body stores of one half-edge beside its topology ([`stored_of`]).
struct Stored<'a, T: Real> {
    /// Its edge's certified curve.
    curve: &'a geom_brep::EdgeCurve<T>,
    /// Whether it runs with the edge.
    plus: bool,
    row: Option<&'a geom_brep::PcurveCache<T>>,
    /// The joint into it.
    joint: Option<&'a crate::JointElement>,
}

/// **What `body` stores of `half` beside its topology.** Every arena of a
/// [`Body`] is named here, so a new one is read here or left out by name
/// before it compiles.
fn stored_of<T: Real>(body: &Body<T>, half: HalfEdgeKey, edge: EdgeKey) -> Option<Stored<'_, T>> {
    let Body {
        // Topology: walked by `boundary_of`.
        solids: _,
        shells: _,
        faces: _,
        loops: _,
        half_edges: _,
        vertices: _,
        edges: _,
        // Read through the edge's view.
        curves: _,
        // Compared by content in `same_face`.
        points: _,
        surfaces: _,
        pcurves,
        joints,
        // Construction state: a finished body holds no null face.
        null_faces: _,
        // Where a cell came from, which no reading of its shape takes.
        solid_provenance: _,
        shell_provenance: _,
        face_provenance: _,
        loop_provenance: _,
        half_edge_provenance: _,
        edge_provenance: _,
        vertex_provenance: _,
        #[cfg(debug_assertions)]
            surgery: _,
    } = body;
    let view = body.edge(edge)?;
    let crate::Edge {
        he_plus,
        // Read for its start, the next place of its loop, and for its face:
        // whether both halves are this face's, which `shares` compares.
        he_minus: _,
        curve: _, // through the view
    } = *view.record();
    Some(Stored {
        curve: view.certified()?,
        plus: he_plus == half,
        row: pcurves.get(half),
        joint: joints.get(half),
    })
}

/// A side's facts at its face's own cells.
fn facts_of<'a, T: Real>(s: &Side<'a, T>) -> FaceFacts<'a, T> {
    let slots = &s.boundary.slots;
    FaceFacts::of(
        s.facts,
        s.face,
        slots.iter().filter_map(|slot| slot.edge),
        slots.iter().map(|slot| slot.vertex),
    )
}

/// **Whether two faces read as one to the embedding question**: everything
/// the two bodies store of either, place for place, each scalar by
/// [`Real::same_value`], but what is left out by name.
///
/// **Compared**, each record taken apart by field, so a new field does not
/// compile until it is compared or left out: the face, its loops,
/// half-edges and vertices ([`boundary_of`]); an edge's row, joint and
/// certified curve ([`stored_of`], [`geom_brep::EdgeCurve::reads_as`],
/// [`geom_brep::PcurveCache::same_as`]); tier 3's facts at the face's cells
/// ([`FaceFacts::same_as`]). A surface and a carrier compare by the values
/// that state them (`shares_content_by`, `same_content_by`).
///
/// **Left out inside those two**, with nothing that asks again when they
/// grow: a frame's third axis, the cross of the two compared; and an
/// approximating slot's fit certificate, which no reading of a face takes
/// (its fit is compared by identity).
///
/// **What nothing catches.** `injective::Facts::of` is handed
/// [`FaceFacts`] and can read no fact off it. Its caller
/// (`clearance::Windows::reading`) holds the whole [`Tier3Facts`], and the
/// readers of a face's shape hold the whole body: one that starts to take a
/// field left out here, or walks to another face, makes a carried answer
/// stale with nothing red
/// (`work/embedgate/the-embedding-question-reads-a-body-where-it-should-read-one-face.md`).
fn same_face<T: geom_core::CertifiedEnclosure>(x: &Side<'_, T>, y: &Side<'_, T>) -> bool {
    let same = T::same_value;
    // Each side's face is one its body listed and [`boundary_of`] resolved.
    let (Ok(sx), Ok(sy)) = (
        x.body.proven_face(x.face).surface(),
        y.body.proven_face(y.face).surface(),
    ) else {
        return false;
    };
    let point = |b: &Body<T>, k: PointKey| b.get_point(k).copied();
    let places_agree = |sa: &Slot, sb: &Slot| -> bool {
        let (Some(pa), Some(pb)) = (point(x.body, sa.point), point(y.body, sb.point)) else {
            return false;
        };
        if !(same(pa.x, pb.x) && same(pa.y, pb.y) && same(pa.z, pb.z)) {
            return false;
        }
        match (sa.half.zip(sa.edge), sb.half.zip(sb.edge)) {
            (None, None) => true,
            (Some((ha, ea)), Some((hb, eb))) => {
                let (Some(a), Some(b)) = (stored_of(x.body, ha, ea), stored_of(y.body, hb, eb))
                else {
                    return false;
                };
                // A row is the image of the edge compared here on the
                // chart compared below, so two rows differ only where one
                // was stored by another door (fitted against closed form);
                // no door reached here stores one so today.
                let rows = match (a.row, b.row) {
                    (None, None) => true,
                    (Some(ra), Some(rb)) => ra.same_as(rb),
                    _ => false,
                };
                a.plus == b.plus && a.curve.reads_as(sx, b.curve, sy) && rows && a.joint == b.joint
            }
            _ => false,
        }
    };
    let slots = || x.boundary.slots.iter().zip(&y.boundary.slots);
    // A loop added or lengthened also changes how the face meets itself
    // (below); what this alone tells apart, the loops' roles and split
    // over equal places, no door changes on a face it leaves today.
    x.boundary.sense == y.boundary.sense
        && x.boundary.loops == y.boundary.loops
        // Where an edge certifies a locus on the face, a surface that moved
        // moves that too; alone, a face of plain chords tells it.
        && sx.shares_content_by(sy, same)
        // How the face meets itself (a seam's two uses, a closed edge): with
        // every place's geometry equal, it differs only where a door
        // re-keys one face's own edge into two of one curve, which none
        // does today.
        && shares(&x.boundary.slots, &x.boundary.slots)
            == shares(&y.boundary.slots, &y.boundary.slots)
        && slots().all(|(a, b)| places_agree(a, b))
        && facts_of(x).same_as(
            &facts_of(y),
            &slots()
                .filter_map(|(a, b)| a.edge.zip(b.edge))
                .collect::<Vec<_>>(),
            &slots().map(|(a, b)| (a.vertex, b.vertex)).collect::<Vec<_>>(),
        )
}

/// A face's bucket among an operand's faces: its sense and its carrier's
/// kind, which [`same_face`] compares first. Two faces it reads as one
/// share it.
type Bucket = (bool, geom::SurfaceKind);

/// `face`'s bucket, `b` its boundary as [`boundary_of`] resolved it, so the
/// face is live.
fn bucket<T: Real>(body: &Body<T>, face: FaceKey, b: &Boundary) -> Option<Bucket> {
    Some((b.sense, body.proven_face(face).surface().ok()?.kind()))
}

/// One operand read once for a finish: the boundaries of its faces that
/// read no record tie, bucketed.
struct Read<'a, T: Real> {
    operand: &'a FinishedOperand<T>,
    faces: BTreeMap<FaceKey, Boundary>,
    buckets: BTreeMap<Bucket, Vec<FaceKey>>,
}

/// **A finish's carry** (module docs): the body being finished, tier 3's
/// facts on it and its operands, each read once.
pub(crate) struct Carry<'a, T: Real> {
    body: &'a Body<T>,
    facts: &'a Tier3Facts<T>,
    operands: Vec<Read<'a, T>>,
}

impl<'a, T: geom_core::CertifiedEnclosure> Carry<'a, T> {
    /// `body`'s carry from `operands`.
    pub(crate) fn new(
        body: &'a Body<T>,
        facts: &'a Tier3Facts<T>,
        operands: &'a [FinishedOperand<T>],
    ) -> Self {
        let operands = operands
            .iter()
            .map(|operand| {
                // Per face, not per solid. A record tie enters the question
                // where `PointTies` names the cells of one face's lifted
                // boundary, and in the runs tier 3' keeps at the tie; both
                // bear on the faces `RecordTies::reaches` states and on no
                // other, and a pair of two others reads no third face.
                let tied = operand.facts.record_ties().faces_read(&operand.body);
                let faces: BTreeMap<FaceKey, Boundary> = operand
                    .body
                    .faces()
                    .filter(|(k, _)| !tied.contains(k))
                    .filter_map(|(k, _)| Some((k, boundary_of(&operand.body, k)?)))
                    .collect();
                let mut buckets: BTreeMap<Bucket, Vec<FaceKey>> = BTreeMap::new();
                for (&k, b) in &faces {
                    if let Some(key) = bucket(&operand.body, k, b) {
                        buckets.entry(key).or_default().push(k);
                    }
                }
                Read {
                    operand,
                    faces,
                    buckets,
                }
            })
            .collect();
        Self {
            body,
            facts,
            operands,
        }
    }

    /// `face`'s matches: the operand faces it is, each with its operand.
    fn matches(&self, face: FaceKey, b: &Boundary) -> Vec<(usize, FaceKey)> {
        let mine = Side {
            body: self.body,
            facts: self.facts,
            face,
            boundary: b,
        };
        let mut found = Vec::new();
        for (n, read) in self.operands.iter().enumerate() {
            if read.operand.image {
                // Keys alone are compared: sound only because an image
                // operand is minted by `Built::image_of` alone, whose one
                // caller hands the source of the body's own image under an
                // isometry, every key kept.
                if read
                    .faces
                    .get(&face)
                    .is_some_and(|t| t.loops == b.loops && t.slots == b.slots)
                {
                    found.push((n, face));
                }
                continue;
            }
            let Some(candidates) = bucket(self.body, face, b).and_then(|k| read.buckets.get(&k))
            else {
                continue;
            };
            for &k in candidates {
                let other = Side {
                    body: &read.operand.body,
                    facts: &read.operand.facts,
                    face: k,
                    boundary: &read.faces[&k],
                };
                if same_face(&mine, &other) {
                    found.push((n, k));
                }
            }
        }
        found
    }

    /// **The face pairs of one solid's `faces` this finish asks**: each
    /// pair, a face against itself too, that no operand holds unchanged.
    pub(crate) fn asked(&self, faces: &[FaceKey]) -> Asked {
        if self.operands.is_empty() {
            return Asked::Every;
        }
        let here: Vec<Option<Boundary>> =
            faces.iter().map(|&f| boundary_of(self.body, f)).collect();
        let matches: Vec<Vec<(usize, FaceKey)>> = faces
            .iter()
            .zip(&here)
            .map(|(&f, b)| b.as_ref().map_or_else(Vec::new, |b| self.matches(f, b)))
            .collect();
        let mut asked = std::collections::BTreeSet::new();
        for i in 0..faces.len() {
            for j in i..faces.len() {
                let carried = match (&here[i], &here[j]) {
                    (Some(bi), Some(bj)) if !matches[i].is_empty() && !matches[j].is_empty() => {
                        let mine = shares(&bi.slots, &bj.slots);
                        matches[i].iter().any(|&(n, fi)| {
                            matches[j].iter().any(|&(m, fj)| {
                                let read = &self.operands[n];
                                let solid = |f| read.operand.body.solid_of_face(f);
                                // Row point 3: one operand holds both faces;
                                // a pair from two operands is asked.
                                n == m
                                    // A face against itself is carried from
                                    // that face's own pair; two faces never
                                    // match one operand face in a body that
                                    // passed tier 3 (two coincident faces),
                                    // so for `i ≠ j` this holds today.
                                    && (i == j) == (fi == fj)
                                    // The operand asked only pairs of one
                                    // solid.
                                    && solid(fi).is_some()
                                    && solid(fi) == solid(fj)
                                    // What the two share, place for place.
                                    // With both faces equal place for place,
                                    // it differs only where one body holds
                                    // two edges on one curve or two vertices
                                    // at one point between them, which tier 3
                                    // refuses; no pin reaches it today.
                                    && mine == shares(&read.faces[&fi].slots, &read.faces[&fj].slots)
                                    // Two faces on one surface record are
                                    // read in one chart, which equal values
                                    // on two records do not allow
                                    // (`clearance::one_sphere`): an answer
                                    // may rest on the record they shared.
                                    // One way alone: an answer given
                                    // without the record holds with it.
                                    && (one_record(self.body, faces[i], faces[j])
                                        || !one_record(&read.operand.body, fi, fj))
                            })
                        })
                    }
                    _ => false,
                };
                if !carried {
                    asked.insert((faces[i].min(faces[j]), faces[i].max(faces[j])));
                }
            }
        }
        if asked.is_empty() {
            Asked::Nothing
        } else {
            Asked::These(asked)
        }
    }
}

#[cfg(test)]
#[allow(clippy::expect_used, clippy::panic)]
mod tests {
    use super::{Carry, FinishedOperand};
    use crate::clearance::Asked;
    use crate::{Body, FaceKey};
    use geom_core::{Band, Tol};
    use std::sync::Arc;

    fn tol() -> Tol {
        Tol::witness()
    }

    /// The faces of `body` whose own pair is asked beside `operand`, both
    /// read over the facts tier 3 keeps on `passes`: the three hold the same
    /// keys, and nothing but what the first two store tells them apart.
    fn asked_over(body: &Body<f64>, operand: &Body<f64>, passes: &Body<f64>) -> Vec<FaceKey> {
        let facts = crate::geometric(passes, tol())
            .expect("the body passes tier 3")
            .facts()
            .clone();
        let operands = [FinishedOperand::of(
            Arc::new(operand.clone()),
            Arc::new(facts.clone()),
        )];
        let faces: Vec<FaceKey> = body.faces().map(|(f, _)| f).collect();
        match Carry::new(body, &facts, &operands).asked(&faces) {
            Asked::Every => faces,
            Asked::Nothing => Vec::new(),
            Asked::These(pairs) => (faces.into_iter())
                .filter(|&f| pairs.contains(&(f, f)))
                .collect(),
        }
    }

    /// [`asked_over`] the operand's own facts.
    fn asked_beside(body: &Body<f64>, operand: &Body<f64>) -> Vec<FaceKey> {
        asked_over(body, operand, operand)
    }

    /// **A face whose surface, a corner's point or an edge's direction
    /// alone is another is asked**: a cube of plain chords, whose edges
    /// certify no locus, so nothing else of a face moves with any of them.
    /// Red if that value is left out of [`super::same_face`].
    #[test]
    fn a_face_with_one_stored_value_changed_is_asked() {
        let plain = crate::test_support_fixtures::geometric_cube::<f64>(tol()).body;
        let passes = described();
        assert!(asked_over(&plain, &plain, &passes).is_empty(), "itself");
        let faces_where = |hold: &dyn Fn(&crate::live::FaceView<'_, f64>) -> bool| -> Vec<_> {
            (plain.face_views())
                .filter(|f| hold(f))
                .map(|f| f.key())
                .collect()
        };
        let by = geom_core::Vec3::new(0.0, 0.0, 1e-3);

        let (face, record) = plain.faces().next().expect("a face");
        let Ok(&geom::Surface::Plane { frame }) = plain.proven_face(face).surface() else {
            panic!("a plane");
        };
        let mut body = plain.clone();
        body.surfaces[record.surface] = crate::SurfaceSlot::plain(geom::Surface::Plane {
            frame: geom::Frame::new(frame.origin() + by, frame.axis(), frame.u_ref()),
        })
        .expect("a plane is no approximation");
        assert_eq!(asked_over(&body, &plain, &passes), [face], "the surface");

        let (vertex, record) = plain.vertices.iter().next().expect("a vertex");
        let mut body = plain.clone();
        body.points[record.point] = body.points[record.point] + by;
        let at = faces_where(&|f| f.boundary().any(|m| m.vertex() == vertex));
        assert_eq!(at.len(), 3, "a cube's corner");
        assert_eq!(asked_over(&body, &plain, &passes), at, "a corner's point");

        let (edge, record) = plain.edges().next().expect("an edge");
        let mut body = plain.clone();
        (body.edges[edge].he_plus, body.edges[edge].he_minus) = (record.he_minus, record.he_plus);
        let on = faces_where(&|f| f.edge_set().contains(&edge));
        assert_eq!(on.len(), 2, "an edge's two faces");
        assert_eq!(
            asked_over(&body, &plain, &passes),
            on,
            "an edge's direction"
        );
    }

    /// A cube, each edge described as its faces' intersection.
    fn described() -> Body<f64> {
        let mut body = crate::test_support_fixtures::geometric_cube::<f64>(tol()).body;
        crate::test_support_fixtures::describe_as_intersections(&mut body, tol());
        body
    }

    /// **An edge's certificate is compared where the question reads it**
    /// (`cell_region::StopError`): a face's trim is placed at the error its
    /// edges certify, so a face is not its operand's where that error
    /// moved, though every carrier and point is the operand's.
    ///
    /// - A cube of plain chords, which certify no locus, beside the same
    ///   cube described as intersections: every face asked.
    /// - The described cube with one face's plane moved `0.45ε` outward and
    ///   its edges certified again: the four faces beside it are asked,
    ///   their edges' residual moved, and the face across is carried.
    ///
    /// Red if the locus, or the residual, is left out of
    /// `EdgeCurve::reads_as`.
    #[test]
    fn a_face_whose_edges_certify_another_error_is_asked() {
        let operand = described();
        assert!(
            asked_beside(&operand, &operand).is_empty(),
            "beside itself: nothing asked"
        );
        let plain = crate::test_support_fixtures::geometric_cube::<f64>(tol()).body;
        assert_eq!(
            asked_beside(&plain, &operand).len(),
            6,
            "plain chords certify no locus"
        );

        let mut moved = operand.clone();
        let (face, _) = operand.faces().next().expect("a face");
        let view = operand.proven_face(face);
        let Ok(geom::Surface::Plane { frame }) = view.surface() else {
            panic!("a plane");
        };
        let by = 0.45 * Band::linear(tol()).expect("a band").zero();
        let frame = geom::Frame::new(
            frame.origin() + frame.axis() * by,
            frame.axis(),
            frame.u_ref(),
        );
        moved
            .set_face_surface_unvouched_for_tests(
                face,
                crate::construction::FaceSurface::New {
                    surface: geom::Surface::Plane { frame },
                    sense: view.sense(),
                },
            )
            .expect("the plane moves");
        for e in view.edge_set() {
            let (s1, s2) = crate::readback::edge_sides(&moved, e)
                .expect("two sides")
                .surfaces();
            let curve = moved.proven_edge(e).certified().expect("certified").clone();
            // Its faces' intersection still, so only the residual moves.
            let mut description = curve.restated_description();
            let geom_brep::EdgeDescriptionSpec::Intersection { pair, .. } = &mut description else {
                panic!("the described cube's edges are intersections");
            };
            *pair = geom_brep::SurfacePair::new(s1, s2);
            let (param_start, param_end) = curve.params();
            let spec = geom_brep::EdgeCurveSpec {
                description,
                carrier: curve.carrier().clone(),
                param_start,
                param_end,
            };
            moved
                .set_edge_curve(e, spec, tol())
                .expect("certifies again");
        }
        let edges = view.edge_set();
        let across: Vec<FaceKey> = (operand.face_views())
            .filter(|f| f.key() != face && f.edge_set().is_disjoint(&edges))
            .map(|f| f.key())
            .collect();
        let asked = asked_beside(&moved, &operand);
        assert_eq!(asked.len(), 5, "the moved face and the four beside it");
        assert!(
            across.len() == 1 && !asked.contains(&across[0]),
            "the face across is carried: {asked:?}"
        );
    }

    /// `body` with the face `tip`, the plane end of an arm, moved by `by`
    /// along the arm: its corners and edges with it, and the arm's edges
    /// longer on the carriers they had. No door does this.
    fn pushed(body: &Body<f64>, tip: FaceKey, by: geom_core::Vec3<f64>) -> Body<f64> {
        let mut body = body.clone();
        let tip_edges = body.proven_face(tip).edge_set();
        let vertices: Vec<_> = (body.proven_face(tip).boundary())
            .map(|m| m.vertex())
            .collect();
        let edges: Vec<_> = (body.edges())
            .map(|(e, _)| e)
            .filter(|&e| {
                let (a, b) = crate::query::edge_ends(&body, e);
                vertices.contains(&a) || vertices.contains(&b)
            })
            .collect();
        for &v in &vertices {
            let key = body.vertices[v].point;
            body.points[key] = body.points[key] + by;
        }
        let Ok(&geom::Surface::Plane { frame }) = body.proven_face(tip).surface() else {
            panic!("the tip is a plane");
        };
        let surface = body.faces[tip].surface;
        body.surfaces[surface] = crate::SurfaceSlot::plain(geom::Surface::Plane {
            frame: geom::Frame::new(frame.origin() + by, frame.axis(), frame.u_ref()),
        })
        .expect("a plane is no approximation");
        for e in edges {
            let mut spec = (body.proven_edge(e).certified())
                .expect("certified")
                .restated_spec();
            let geom::Curve3::Line(line) = &mut spec.carrier else {
                panic!("a line edge");
            };
            let geom_brep::EdgeDescriptionSpec::Intersection {
                selector: geom_brep::CurveSelector::Witness(witness),
                ..
            } = &mut spec.description
            else {
                panic!("an intersection of its faces, at a witness");
            };
            if tip_edges.contains(&e) {
                line.origin = line.origin + by;
            } else {
                let (a, b) = crate::query::edge_ends(&body, e);
                let place = |v: crate::VertexKey| body.points[body.vertices[v].point];
                (spec.param_start, spec.param_end) = (line.param(place(a)), line.param(place(b)));
            }
            // The carrier's mid-parameter point.
            *witness = line.origin + line.dir.get() * (0.5 * (spec.param_start + spec.param_end));
            body.set_edge_curve(e, spec, tol())
                .expect("the moved edge certifies");
        }
        body
    }

    /// Asserts that `whole` with its arm's `tip` pushed by `by` is refused
    /// as meeting itself at `crossed`, alone and beside `whole`, where only
    /// the pairs of the arm's five faces are asked. The counts are kept in a
    /// build with debug assertions alone, as every gate run is; without them
    /// this shows the refusals, not that anything was carried.
    fn assert_a_pushed_arm_refuses(
        whole: &crate::AtRestBody<f64>,
        (tip, crossed): (FaceKey, FaceKey),
        by: geom_core::Vec3<f64>,
    ) {
        use crate::Built;
        let body = pushed(whole, tip, by);
        let crosses = |r: &Result<crate::AtRestBody<f64>, crate::NotFinished>| {
            r.as_ref().err().is_some_and(|e| {
                e.as_slice().iter().any(|f| {
                    matches!(f, crate::ValidationError::BoundaryMeetsItself { faces, .. }
                        if faces.contains(&crossed))
                })
            })
        };
        let alone = crate::finish(Built::of(body.clone()), tol());
        assert!(crosses(&alone), "alone: {alone:?}");
        let beside = || crate::finish(Built::of(body.clone()).built_from([whole]), tol());
        #[cfg(debug_assertions)]
        let (refused, asked) = crate::test_support::asking(beside);
        #[cfg(not(debug_assertions))]
        let refused = beside();
        assert!(crosses(&refused), "beside its operand: {refused:?}");
        #[cfg(debug_assertions)]
        {
            use crate::test_support::pairs;
            let n = body.faces().count();
            assert_eq!(
                asked,
                pairs(n) - pairs(n - 5),
                "of {n} faces, the pairs with the arm's five are asked, and no other"
            );
        }
    }

    fn block(x: (f64, f64), y: (f64, f64), z: (f64, f64)) -> crate::AtRestBody<f64> {
        let b = crate::test_support::brick::<f64>(x, y, z, tol());
        crate::finish(crate::Built::of(b), tol()).expect("a block finishes")
    }

    /// `first ∪` each of `rest`, in order.
    fn united<const N: usize>(
        first: crate::AtRestBody<f64>,
        rest: [crate::AtRestBody<f64>; N],
    ) -> crate::AtRestBody<f64> {
        rest.into_iter().fold(first, |a, b| {
            // engine-leaves: row work/onecopy/contact-records-are-declared-under-boolean-while-the-finished-body-at-the-root-holds-them
            match crate::union(&a, &b, tol()) {
                // engine-leaves: row work/onecopy/contact-records-are-declared-under-boolean-while-the-finished-body-at-the-root-holds-them
                Ok(crate::BooleanResult::Body(r)) => r.body,
                other => panic!("the union builds: {other:?}"),
            }
        })
    }

    /// The one plane face of `body` across `axis` at `at` on it.
    fn plane_at(body: &Body<f64>, axis: geom_core::Vec3<f64>, at: f64) -> FaceKey {
        let mut found = (body.faces()).map(|(f, _)| f).filter(|&f| {
            matches!(body.proven_face(f).surface(), Ok(geom::Surface::Plane { frame })
                if frame.axis().dot(axis).abs() > 0.5
                    && (frame.origin() - geom_core::Point3::origin()).dot(axis) == at)
        });
        let face = found.next().expect("a face there");
        assert!(found.next().is_none(), "one face at {at}");
        face
    }

    /// **A crossing between a carried plane and an arm grown through it
    /// refuses.** A base, a post and a plate over the base, with an arm
    /// hanging from the plate short of the base; then the arm's tip is
    /// pushed down through the base's top ([`pushed`]). The faces that
    /// cross it are no new carriers: they are the operand's own four sides
    /// of the arm, trimmed further down. Red (it finishes) if a face is
    /// matched on its carrier and sense.
    #[test]
    fn a_crossing_of_a_carried_face_with_a_new_one_refuses() {
        let whole = united(
            block((-0.2, 3.2), (0.0, 1.0), (-1.0, 0.0)),
            [
                block((0.0, 0.5), (0.2, 0.8), (-0.5, 2.0)),
                block((0.1, 3.0), (0.1, 0.9), (1.5, 2.2)),
                block((2.0, 2.5), (0.3, 0.7), (0.5, 1.7)),
            ],
        );
        let z = geom_core::Vec3::unit_z();
        let faces = (plane_at(&whole, z, 0.5), plane_at(&whole, z, 0.0));
        assert_a_pushed_arm_refuses(&whole, faces, z * -0.8);
    }

    /// The cylinder face of `body`.
    fn curved_face(body: &Body<f64>) -> FaceKey {
        (body.faces())
            .map(|(f, _)| f)
            .find(|&f| {
                matches!(
                    body.proven_face(f).surface(),
                    Ok(geom::Surface::Cylinder { .. })
                )
            })
            .expect("a cylinder face")
    }

    /// A drum sunk into a base narrower than it, beside a post with an arm pointing at the
    /// drum's wall and stopping short of it; and the wall.
    fn drum_and_arm() -> (crate::AtRestBody<f64>, FaceKey) {
        let drum = crate::test_support_fixtures::seamless_drum::<f64>(1.0, 1.0, tol());
        let drum = crate::finish(crate::Built::of(drum), tol()).expect("the drum finishes");
        let whole = united(
            block((-1.5, 4.0), (-0.5, 0.5), (-0.5, 0.25)),
            [
                drum,
                block((3.0, 3.5), (-0.3, 0.3), (-0.2, 0.9)),
                block((1.5, 3.2), (-0.15, 0.15), (0.4, 0.6)),
            ],
        );
        let wall = curved_face(&whole);
        (whole, wall)
    }

    /// **A crossing between a carried cylinder and an arm grown through it
    /// refuses**: the arm of [`drum_and_arm`] pushed into the drum. The
    /// wall is carried with the rows, joints and turns of its whole top rim
    /// and of the boundary the base cut in it. Red as the planar one is.
    #[test]
    fn a_crossing_of_a_carried_curved_face_with_a_new_one_refuses() {
        let (whole, wall) = drum_and_arm();
        let x = geom_core::Vec3::unit_x();
        let whole_rims = (whole.proven_face(wall).edge_set().into_iter())
            .filter(|&e| {
                let (a, b) = crate::query::edge_ends(&whole, e);
                a == b
            })
            .count();
        assert_eq!(whole_rims, 1, "the base cut the lower rim, not the top one");
        let tip = plane_at(&whole, x, 1.5);
        assert_a_pushed_arm_refuses(&whole, (tip, wall), x * -1.0);
    }

    /// **Two faces that no longer wear one surface record are asked**: a
    /// block's top, cut in two by a slot through it, beside the same body
    /// with one half on a second record of equal values. Every face is its
    /// operand's, and the pair alone is asked. The other way round, where
    /// the operand's halves wore two records, nothing is: an answer given
    /// without the record holds with it. Red if the record is left out of
    /// [`Carry::asked`].
    #[test]
    fn two_faces_off_their_shared_record_are_asked() {
        let slotted = crate::subtract(
            &block((0.0, 3.0), (0.0, 1.0), (0.0, 1.0)),
            &block((1.0, 2.0), (-1.0, 2.0), (0.5, 2.0)),
            tol(),
        )
        .expect("the slot is cut")
        .body()
        .expect("a body")
        .body
        .clone();
        let up = geom_core::Vec3::unit_z();
        let halves: Vec<FaceKey> = (slotted.face_views())
            .filter(|f| {
                matches!(f.surface(), Ok(geom::Surface::Plane { frame })
                    if frame.axis().dot(up) > 0.5 && frame.origin().z == 1.0)
            })
            .map(|f| f.key())
            .collect();
        let [a, b] = halves[..] else {
            panic!("the slot parts the top in two: {halves:?}");
        };
        assert!(
            super::one_record(&slotted, a, b),
            "the cut keeps one record"
        );
        let mut parted: Body<f64> = (*slotted).clone();
        let twin = parted.add_surface(parted.proven_face(b).surface().expect("a plane").clone());
        let sense = parted.proven_face(b).record().sense.same_sense();
        parted.rechart_in_place(b, (twin, sense));

        let facts = crate::geometric(&slotted, tol()).expect("tier 3 passes it");
        let facts = facts.facts().clone();
        let asked = |body: &Body<f64>, operand: &Body<f64>| {
            let operands = [FinishedOperand::of(
                Arc::new(operand.clone()),
                Arc::new(facts.clone()),
            )];
            let faces: Vec<FaceKey> = body.faces().map(|(f, _)| f).collect();
            Carry::new(body, &facts, &operands).asked(&faces)
        };
        assert!(matches!(asked(&slotted, &slotted), Asked::Nothing));
        let Asked::These(pairs) = asked(&parted, &slotted) else {
            panic!("the halves' pair is asked, and it alone");
        };
        assert_eq!(
            pairs.into_iter().collect::<Vec<_>>(),
            [(a.min(b), a.max(b))]
        );
        assert!(matches!(asked(&slotted, &parted), Asked::Nothing));
    }

    /// **A curved face with a row or a joint changed is asked**: a drum's
    /// wall beside the same drum with its top rim's row mirrored or dropped,
    /// or the joint into it dropped. The top rim is at `v = 1`, so the mirror
    /// moves its row. Red if the row or the joint is left out of
    /// [`super::same_face`].
    #[test]
    fn a_curved_face_with_a_row_or_a_joint_changed_is_asked() {
        type Change = fn(&mut Body<f64>, crate::HalfEdgeKey);
        let drum = crate::test_support_fixtures::seamless_drum::<f64>(1.0, 1.0, tol());
        let drum = crate::finish(crate::Built::of(drum), tol()).expect("the drum finishes");
        let wall = curved_face(&drum);
        let rim = (drum.proven_face(wall).half_edges().into_iter())
            .find(|&he| drum.points[drum.vertices[drum.half_edges[he].start].point].z == 1.0)
            .expect("the top rim");
        assert!(asked_beside(&drum, &drum).is_empty(), "beside itself");
        let changes: [(&str, Change); 3] = [
            ("the row mirrored", |b, he| {
                b.pcurves[he] = b.pcurves[he].mirrored_v().expect("a mirror row");
            }),
            ("the row dropped", |b, he| {
                b.pcurves.remove(he);
            }),
            ("the joint dropped", |b, he| {
                assert!(b.joints.remove(he).is_some(), "a joint into the rim");
            }),
        ];
        for (what, change) in changes {
            let mut body: Body<f64> = (*drum).clone();
            change(&mut body, rim);
            assert_eq!(asked_beside(&body, &drum), [wall], "{what}");
        }
    }
}
