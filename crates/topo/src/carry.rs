//! **What a finish carries** (`[topology.tiers]`): the embedding
//! certificate is one fact per pair of faces, of the two faces and the
//! cells they share, so a finish handed the finished bodies it was built
//! from ([`crate::Built::built_from`]) keeps the fact of every pair it
//! finds unchanged in one of them and asks the rest.
//!
//! **Unchanged is compared, never declared.** A face is its operand
//! face's where every input the embedding question reads of it is the
//! same value ([`Real::same_value`]): its carrier and sense; its loops,
//! half-edge by half-edge in cycle order, each edge's carrier, range and
//! direction, its pcurve row and joint, and each vertex's point; and tier
//! 3's facts on that boundary (each edge's class and run, each vertex's
//! run, its singular vertices, no tie). A pair of two such faces of one
//! solid of one operand is unchanged where the two share, place for
//! place, the edges, vertices and points they shared there. The question
//! asked of a pair reads only those, so its answer is the operand's.
//!
//! **A finished body's image under an isometry** keeps every keyed cell
//! of its source ([`FinishedOperand::image_of`]): its faces are compared by key
//! and boundary keys, the shape up to isometry keeping the verdict.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use geom_core::{Band, Bounds, Real};

use crate::{Body, EdgeKey, FaceKey, HalfEdgeKey, LoopBoundary, PointKey, Tier3Facts, VertexKey};

/// **A finished body as a later finish reads it**: its body, tier 3's
/// facts on it and the band its embedding question was asked at. Handed
/// to a finish through [`crate::Built::built_from`]; opaque.
#[derive(Clone)]
pub struct FinishedOperand<T: Real> {
    body: Arc<Body<T>>,
    facts: Arc<Tier3Facts<T>>,
    band: Band,
    /// Read by key: the body being finished is this one's image under an
    /// isometry, every key kept.
    image: bool,
}

impl<T: Real> core::fmt::Debug for FinishedOperand<T> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("FinishedOperand")
            .field("faces", &self.body.faces().count())
            .field("band", &self.band)
            .field("image", &self.image)
            .finish()
    }
}

impl<T: Real> FinishedOperand<T> {
    /// A finished body whose embedding question held at `band`.
    pub(crate) fn of(body: Arc<Body<T>>, facts: Arc<Tier3Facts<T>>, band: Band) -> Self {
        Self {
            body,
            facts,
            band,
            image: false,
        }
    }

    /// The band its embedding question held at.
    pub(crate) fn band(&self) -> Band {
        self.band
    }

    /// This operand read by key: the body finished beside it is its image
    /// under an isometry, with every key kept.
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

/// A face's boundary: its sense, each loop's length (outer, then rings)
/// and its slots in that order, each loop from its stored first.
#[derive(Debug)]
struct Boundary {
    sense: bool,
    loops: Vec<usize>,
    slots: Vec<Slot>,
}

fn boundary_of<T: Real>(body: &Body<T>, face: FaceKey) -> Option<Boundary> {
    let f = body.get_face(face)?;
    let (mut loops, mut slots) = (Vec::new(), Vec::new());
    for lk in core::iter::once(f.outer).chain(f.rings.iter().copied()) {
        let before = slots.len();
        match body.get_loop(lk)?.boundary {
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
        loops.push(slots.len() - before);
    }
    Some(Boundary {
        sense: f.sense,
        loops,
        slots,
    })
}

/// **How two faces' boundaries share**: each pair of places, one on
/// each, holding one edge, one vertex or one point, and which.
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
/// docs): every input it reads of either, place for place, one value.
fn same_face<T: Real>(x: &Side<'_, T>, y: &Side<'_, T>) -> bool {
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
    x.boundary.sense == y.boundary.sense
        && x.boundary.loops == y.boundary.loops
        && sx.same_content_by(sy, same)
        && x.boundary
            .slots
            .iter()
            .zip(&y.boundary.slots)
            .all(|(a, b)| places_agree(a, b))
        && singular(x).is_some_and(|a| singular(y).is_some_and(|b| a == b))
}

/// A face's bucket among an operand's faces: its sense, its loops'
/// lengths and its first point's lower ends' bits. Two faces
/// [`same_face`] reads as one share it.
type Bucket = (bool, Vec<usize>, [u64; 3]);

fn bucket<T: Real + Bounds>(body: &Body<T>, b: &Boundary) -> Option<Bucket> {
    let p = body.get_point(b.slots.first()?.point)?;
    Some((
        b.sense,
        b.loops.clone(),
        [p.x.lo().to_bits(), p.y.lo().to_bits(), p.z.lo().to_bits()],
    ))
}

/// **The face pairs of one solid a finish asks** (module docs): each
/// pair of `faces`, a face against itself too, that no operand holding
/// its fact at `band` holds unchanged. `None` where no operand was asked
/// at `band`: the finish asks every pair.
pub(crate) fn asked<T: Real + Bounds>(
    body: &Body<T>,
    facts: &Tier3Facts<T>,
    band: Band,
    operands: &[FinishedOperand<T>],
    faces: &[FaceKey],
) -> Option<BTreeSet<(FaceKey, FaceKey)>> {
    let operands: Vec<&FinishedOperand<T>> = operands.iter().filter(|o| o.band == band).collect();
    if operands.is_empty() {
        return None;
    }
    let here: Vec<Option<Boundary>> = faces.iter().map(|&f| boundary_of(body, f)).collect();
    // Each operand's faces, read once, bucketed for the bit compare.
    let theirs: Vec<BTreeMap<FaceKey, Boundary>> = operands
        .iter()
        .map(|o| {
            o.body
                .faces()
                .filter_map(|(k, _)| Some((k, boundary_of(&o.body, k)?)))
                .collect()
        })
        .collect();
    let buckets: Vec<BTreeMap<Bucket, Vec<FaceKey>>> = operands
        .iter()
        .zip(&theirs)
        .map(|(o, faces)| {
            let mut by: BTreeMap<Bucket, Vec<FaceKey>> = BTreeMap::new();
            for (&k, b) in faces {
                if let Some(key) = bucket(&o.body, b) {
                    by.entry(key).or_default().push(k);
                }
            }
            by
        })
        .collect();
    // Each face's matches: the operand faces it is, by operand.
    let matches: Vec<Vec<(usize, FaceKey)>> = faces
        .iter()
        .zip(&here)
        .map(|(&f, b)| {
            let Some(b) = b else { return Vec::new() };
            let mine = Side {
                body,
                facts,
                face: f,
                boundary: b,
            };
            let mut found = Vec::new();
            for (n, o) in operands.iter().enumerate() {
                if o.image {
                    if theirs[n]
                        .get(&f)
                        .is_some_and(|t| t.loops == b.loops && t.slots == b.slots)
                    {
                        found.push((n, f));
                    }
                    continue;
                }
                let Some(candidates) = bucket(body, b).and_then(|k| buckets[n].get(&k)) else {
                    continue;
                };
                for &k in candidates {
                    let other = Side {
                        body: &o.body,
                        facts: &o.facts,
                        face: k,
                        boundary: &theirs[n][&k],
                    };
                    if same_face(&mine, &other) {
                        found.push((n, k));
                    }
                }
            }
            found
        })
        .collect();
    let mut asked = BTreeSet::new();
    for i in 0..faces.len() {
        for j in i..faces.len() {
            let carried = match (&here[i], &here[j]) {
                (Some(bi), Some(bj)) => matches[i].iter().any(|&(n, fi)| {
                    matches[j].iter().any(|&(m, fj)| {
                        let o = operands[n];
                        let mine = shares(&bi.slots, &bj.slots);
                        n == m
                            && (i == j) == (fi == fj)
                            && o.body.solid_of_face(fi).is_some()
                            && o.body.solid_of_face(fi) == o.body.solid_of_face(fj)
                            && mine == shares(&theirs[n][&fi].slots, &theirs[n][&fj].slots)
                    })
                }),
                _ => false,
            };
            if !carried {
                asked.insert((faces[i].min(faces[j]), faces[i].max(faces[j])));
            }
        }
    }
    Some(asked)
}
