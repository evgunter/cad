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
//! carrier, range, direction, turn and certified residual, its pcurve row
//! and joint, and each vertex's point; how the face meets itself (a seam's two uses, a closed
//! edge, a vertex met twice); and tier 3's facts on that boundary (each
//! edge's class and run, the edges read on its plane, each vertex's run,
//! its singular vertices, no kept tie). A pair of two such faces of one solid of one operand is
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
        edges,
        // Compared by content in `same_face`.
        points: _,
        surfaces: _,
        curves,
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
    let crate::Edge {
        he_plus,
        he_minus: _, // the other of the two: `he_plus` tells which `half` is
        curve,
    } = *edges.get(edge)?;
    Some(Stored {
        curve: curves.get(curve)?.certified()?,
        plus: he_plus == half,
        row: pcurves.get(half),
        joint: joints.get(half),
    })
}

/// **Whether two faces read as one to the embedding question** (module
/// docs): everything the two bodies store of either, place for place, one
/// value each, but what is left out by name where it is read
/// ([`boundary_of`], [`stored_of`], [`geom_brep::EdgeCurve::reads_as`],
/// [`FaceFacts::same_as`]).
///
/// Tier 3's facts reach the question only through [`FaceFacts`], so it can
/// read none this does not compare. The body it is handed whole: a reader
/// that starts to take a field left out here, or that walks to another
/// face, is caught by nothing
/// (`work/embedgate/the-embedding-question-reads-a-body-where-it-should-read-one-face.md`).
fn same_face<T: geom_core::CertifiedEnclosure>(x: &Side<'_, T>, y: &Side<'_, T>) -> bool {
    let same = T::same_value;
    let (Ok(sx), Ok(sy)) = (x.body.face_surface(x.face), y.body.face_surface(y.face)) else {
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
        && sx.shares_content_by(sy, same)
        // How the face meets itself (a seam's two uses, a closed edge): with
        // every place's geometry equal, it differs only where a door
        // re-keys one face's own edge into two of one curve, which none
        // does today.
        && shares(&x.boundary.slots, &x.boundary.slots)
            == shares(&y.boundary.slots, &y.boundary.slots)
        && slots().all(|(a, b)| places_agree(a, b))
        && FaceFacts::of(x.facts, x.face).same_as(
            &FaceFacts::of(y.facts, y.face),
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
    /// read over the facts tier 3 keeps on `operand`: the bodies hold the
    /// same keys, and nothing but what they store tells them apart.
    fn asked_beside(body: &Body<f64>, operand: &Body<f64>) -> Vec<FaceKey> {
        let facts = crate::geometric(operand, tol())
            .expect("the operand passes tier 3")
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

    /// **A crossing between a carried face and a new one refuses.** A base,
    /// a post and a plate over the base, with an arm hanging from the plate
    /// short of the base: united, and finished. Then the arm's tip is moved
    /// down through the base's top by hand, as no door would, which leaves
    /// every face but the arm's five as it was. Alone it refuses, and
    /// beside the finished body it refuses the same: the base's top is
    /// carried against every face it was apart from, and asked against the
    /// arm, whose sides keep their carriers and grow past the operand's.
    /// Red (it finishes) if a face is matched on its carrier and sense.
    #[cfg(debug_assertions)] // the counts
    #[test]
    fn a_crossing_of_a_carried_face_with_a_new_one_refuses() {
        use crate::test_support::{asking, pairs};
        use crate::{AtRestBody, BooleanResult, Built};
        let block = |x: (f64, f64), y: (f64, f64), z: (f64, f64)| {
            let b = crate::test_support::brick::<f64>(x, y, z, tol());
            crate::finish(Built::of(b), tol()).expect("a block finishes")
        };
        let unite = |a: AtRestBody<f64>, b: AtRestBody<f64>| match crate::union(&a, &b, tol()) {
            Ok(BooleanResult::Body(r)) => r.body,
            other => panic!("the union builds: {other:?}"),
        };
        let whole = [
            block((0.0, 0.5), (0.2, 0.8), (-0.5, 2.0)),
            block((0.1, 3.0), (0.1, 0.9), (1.5, 2.2)),
            block((2.0, 2.5), (0.3, 0.7), (0.5, 1.7)),
        ]
        .into_iter()
        .fold(block((-0.2, 3.2), (0.0, 1.0), (-1.0, 0.0)), unite);

        let mut body: Body<f64> = (*whole).clone();
        let height = |body: &Body<f64>, f: FaceKey| match body.face_surface(f) {
            Ok(geom::Surface::Plane { frame }) if frame.axis().z.abs() > 0.5 => {
                Some(frame.origin().z)
            }
            _ => None,
        };
        let at = |z: f64| {
            let mut found = (body.faces()).filter(|&(f, _)| height(&body, f) == Some(z));
            let (face, _) = found.next().expect("a face at that height");
            assert!(found.next().is_none(), "one face at {z}");
            face
        };
        let (tip, top) = (at(0.5), at(0.0));
        let down = geom_core::Vec3::new(0.0, 0.0, -0.8);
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
            body.points[key] = body.points[key] + down;
        }
        let surface = body.faces[tip].surface;
        let Ok(&geom::Surface::Plane { frame }) = body.face_surface(tip) else {
            panic!("the tip is a plane");
        };
        body.surfaces[surface] = crate::SurfaceSlot::plain(geom::Surface::Plane {
            frame: geom::Frame::new(frame.origin() + down, frame.axis(), frame.u_ref()),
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
                line.origin = line.origin + down;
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

        let crosses = |r: &Result<AtRestBody<f64>, crate::NotFinished>| {
            r.as_ref().err().is_some_and(|e| {
                e.as_slice().iter().any(|f| {
                    matches!(f, crate::ValidationError::BoundaryMeetsItself { faces, .. }
                        if faces.contains(&top))
                })
            })
        };
        let alone = crate::finish(Built::of(body.clone()), tol());
        assert!(crosses(&alone), "alone: {alone:?}");
        let n = body.faces().count();
        let (beside, asked) = asking(|| crate::finish(Built::of(body).built_from([&whole]), tol()));
        assert!(crosses(&beside), "beside its operand: {beside:?}");
        assert_eq!(
            asked,
            pairs(n) - pairs(n - 5),
            "of {n} faces, the pairs with the arm's five are asked, and no other"
        );
    }
}
