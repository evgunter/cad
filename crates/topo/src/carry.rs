//! **What a finish carries** (`[topology.tiers]`): the embedding
//! certificate is one fact per pair of faces, of the two faces and the
//! cells they share, so a finish handed the finished bodies it was built
//! from ([`crate::Built::built_from`]) keeps the fact of every pair it
//! finds unchanged in one of them and asks the rest.
//!
//! **Unchanged is compared, never declared.** A face is its operand
//! face's where every input the embedding question reads of it is the
//! same value ([`Real::same_value`]): its carrier and sense; its loops,
//! each with its role, half-edge by half-edge in cycle order, each edge's
//! carrier, range and direction, its pcurve row and joint, and each
//! vertex's point; how the face meets itself (a seam's two uses, a closed
//! edge, a vertex met twice); and tier 3's facts on that boundary (each
//! edge's class and run, each vertex's run, its singular vertices, no
//! kept tie). A pair of two such faces of one solid of one operand is
//! unchanged where the two share, place for place, the edges, vertices
//! and points they shared there. The question asked of a pair reads only
//! those, so its answer is the operand's.
//!
//! **A pair from two operands is asked.** Each face is matched within
//! each operand alone, and a pair is carried only from the operand both
//! its faces match in. A face bit-identical to faces of both operands is
//! each operand's, and a pair both of whose faces lie in one operand is
//! that operand's pair, wherever the door took the faces from.
//!
//! **Two things are called a tie.** A *kept tie* is a tier-3 fact: two
//! edges leaving one vertex along one ray ([`crate::TiedVertex`]); a face
//! with one is not matched. A *record tie* is a contact a record states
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

use std::collections::BTreeMap;
use std::sync::Arc;

use geom_core::Real;

use crate::clearance::Asked;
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

impl<T: Real> core::fmt::Debug for FinishedOperand<T> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("FinishedOperand")
            .field("faces", &self.body.faces().count())
            .field("image", &self.image)
            .finish()
    }
}

impl<T: Real> FinishedOperand<T> {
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
    let (mut loops, mut slots) = (Vec::new(), Vec::new());
    for (_, l, role) in f.loops() {
        let before = slots.len();
        match l.boundary {
            LoopBoundary::Empty { vertex } => slots.push(Slot {
                half: None,
                edge: None,
                vertex,
                point: body.get_vertex(vertex)?.point,
            }),
            LoopBoundary::Cycle { first } => {
                for he in body.loop_cycle(first)? {
                    let h = body.get_half_edge(he)?;
                    slots.push(Slot {
                        half: Some(he),
                        edge: Some(h.edge),
                        vertex: h.start,
                        point: body.get_vertex(h.start)?.point,
                    });
                }
            }
        }
        loops.push((role.is_outer(), slots.len() - before));
    }
    Some(Boundary {
        sense: f.sense().same_sense(),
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

/// One side of a face comparison: a body, its facts, a face and its
/// boundary.
struct Side<'a, T: Real> {
    body: &'a Body<T>,
    facts: &'a Tier3Facts<T>,
    face: FaceKey,
    boundary: &'a Boundary,
}

/// An edge's plus half-edge and its certified curve.
fn curve<T: Real>(b: &Body<T>, e: EdgeKey) -> Option<(HalfEdgeKey, &geom_brep::EdgeCurve<T>)> {
    let edge = b.get_edge(e)?;
    Some((edge.he_plus, b.get_curve_geom(edge.curve)?.certified()?))
}

/// **Whether two faces read as one to the embedding question** (module
/// docs): the inputs listed there, place for place, one value each. The
/// list is kept by hand
/// (`work/embedgate/the-carrys-face-comparison-is-a-second-list-of-what-the-embedding-question-reads.md`),
/// and a record tie is none of them: [`Carry::new`] leaves the faces that
/// read one out before any is compared.
fn same_face<T: geom_core::CertifiedEnclosure>(x: &Side<'_, T>, y: &Side<'_, T>) -> bool {
    let same = T::same_value;
    let (Ok(sx), Ok(sy)) = (x.body.face_surface(x.face), y.body.face_surface(y.face)) else {
        return false;
    };
    let point = |b: &Body<T>, k: PointKey| b.get_point(k).copied();
    let lever = |a: Option<geom_core::Lever<T>>, b: Option<geom_core::Lever<T>>| match (a, b) {
        (None, None) => true,
        (Some(a), Some(b)) => same(a.length(), b.length()),
        _ => false,
    };
    let places_agree = |sa: &Slot, sb: &Slot| -> bool {
        let (Some(pa), Some(pb)) = (point(x.body, sa.point), point(y.body, sb.point)) else {
            return false;
        };
        if !(same(pa.x, pb.x) && same(pa.y, pb.y) && same(pa.z, pb.z)) {
            return false;
        }
        // A face's run from a vertex is read off its own boundary, or off
        // the vertex's fan; no door here changes a fan and leaves every
        // face at it as it was (a blend or a cut at a vertex trims each),
        // so no pin reaches a difference today.
        if !(lever(
            x.facts.vertex_run(x.face, sa.vertex),
            y.facts.vertex_run(y.face, sb.vertex),
        ) && x.facts.ties(sa.vertex).is_empty()
            && y.facts.ties(sb.vertex).is_empty())
        {
            return false;
        }
        match (sa.half.zip(sa.edge), sb.half.zip(sb.edge)) {
            (None, None) => true,
            (Some((ha, ea)), Some((hb, eb))) => {
                let (Some((plus_a, ca)), Some((plus_b, cb))) =
                    (curve(x.body, ea), curve(y.body, eb))
                else {
                    return false;
                };
                let ((a0, a1), (b0, b1)) = (ca.params(), cb.params());
                // A row is the image of the edge compared above on the
                // chart compared below, so two rows differ only where one
                // was stored by another door (fitted against closed form);
                // no door reached here stores one so today.
                let rows = match (x.body.pcurve(ha), y.body.pcurve(hb)) {
                    (None, None) => true,
                    (Some(ra), Some(rb)) => ra.same_as(rb),
                    _ => false,
                };
                (plus_a == ha) == (plus_b == hb)
                    && ca.carrier().same_content_by(cb.carrier(), same)
                    && same(a0, b0)
                    && same(a1, b1)
                    && rows
                    && x.body.joint(ha) == y.body.joint(hb)
                    && x.facts.class(ea) == y.facts.class(eb)
                    // A face's run from its edge is read off its own
                    // boundary stations, compared above, so it differs
                    // only with them today; it is compared as an input
                    // the question reads.
                    && lever(x.facts.edge_run(x.face, ea), y.facts.edge_run(y.face, eb))
            }
            _ => false,
        }
    };
    let singular = |s: &Side<'_, T>| -> Option<Vec<usize>> {
        let mut at: Vec<usize> = s
            .facts
            .singular(s.face)
            .iter()
            .map(|v| s.boundary.slots.iter().position(|slot| slot.vertex == *v))
            .collect::<Option<_>>()?;
        at.sort_unstable();
        Some(at)
    };
    // A loop added or lengthened also changes how the face meets itself
    // (below); what this alone tells apart, the loops' roles and split
    // over equal places, no door changes on a face it leaves today.
    x.boundary.sense == y.boundary.sense
        && x.boundary.loops == y.boundary.loops
        && sx.shares_content_by(sy, same)
        // How the face meets itself (a seam's two uses, a closed edge): with
        // every place's geometry equal, it differs only where a door
        // re-keys one face's own edge into two of one curve, which none
        // does today.
        && shares(&x.boundary.slots, &x.boundary.slots)
            == shares(&y.boundary.slots, &y.boundary.slots)
        && x.boundary
            .slots
            .iter()
            .zip(&y.boundary.slots)
            .all(|(a, b)| places_agree(a, b))
        && singular(x).is_some_and(|a| singular(y).is_some_and(|b| a == b))
}

/// A face's bucket among an operand's faces: its sense and its carrier's
/// kind, which [`same_face`] compares first. Two faces it reads as one
/// share it.
type Bucket = (bool, geom::SurfaceKind);

fn bucket<T: Real>(body: &Body<T>, face: FaceKey, b: &Boundary) -> Option<Bucket> {
    Some((b.sense, body.face_surface(face).ok()?.kind()))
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
                // at one place: `PointTies::of_tied`, handed through
                // `windows_tied` to `boundary_of`, which lifts one face. It
                // changes that face's edges by a tie on an edge of the face
                // (a class, a cut, a span) or on the face (a slit, a
                // puncture), and its names by a vertex's class. The runs
                // tier 3' keeps at a tie (`keep_record_ties`) are of the
                // faces at the tie. So a face none of whose edges, vertices
                // or points a tie names, and which no tie names, has the
                // boundary, names and facts it has with no tie, and a pair
                // of two such faces reads no third face.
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
