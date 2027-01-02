//! **The authored-step → profile-edge map** (DM8,
//! `ProfileProgram::profile_edges_of`).
//!
//! The door answers "which profile edges did this authored step
//! become", composing the replay's per-step segment span with the
//! permutation canonicalization recorded. Two independent things can be
//! wrong with that answer, and the sections below are one apiece.
//!
//! **1. The ANCHORING** (§2). A ref the door answers must land on the
//! wall the step's own segment swept. Published refs are CANONICAL —
//! the loop's authored start kept, its sense normalized — so the
//! mutant is a door that answers the program's own index: it names the
//! wrong wall on exactly the loops authored against their canonical
//! sense. The prisms build both senses, from a lexicographic-minimum
//! corner and from another one, and each asserts that it IS the case it
//! claims to be before it asserts anything about the door. Measured in
//! 3-space against the extruded body, never by re-doing the door's
//! index arithmetic here: a ref is read back to its program segment
//! through canonicalization's own record ([`Records::prog`]), not the
//! anchor the door reads.
//!
//! **2. The ATTRIBUTION** (§3). Which STEP a segment is credited to.
//! §2 cannot see this at all: it reads `e.segment` and the wall that
//! segment swept, which is a property of the anchor and holds whatever
//! the per-step spans say. Neither can the partition check,
//! which holds by construction (`profile`'s `assert_spans_partition`
//! says so in its own words). So §3 reads each step's OWN AUTHORED
//! ARGUMENTS — the point a `line_to` names, the length a `line` names,
//! the centre and radius a carrier form names — and asks whether the
//! segments the door credited it with are the ones that geometry
//! describes. A mutant that shifts every step's attribution one step
//! along passes §1 and §2 and reds here.
//!
//! **3. The PAIRING** (§5 and §5b), for the door's one built
//! consumer: `ProfileProgram::segment_radii` reads the replay's
//! per-radius emission record and answers which radius each EDGE is
//! drawn at — every radius argument of every step, at the segment the
//! record says its arc became. That is a third thing that can be
//! wrong independently — the refs can be right and the expression
//! beside one of them belong to another step, or to another of the
//! same step's three roles — so it has its own rows. §5b adds the
//! cases §5's fixtures cannot reach: a fillet on an anchor hop that
//! is not the identity, a record of somebody else's program at each
//! of the doors that check one, and the two mode vocabularies that
//! decide whether a spec carries a radius at all.

// Panicking is a test's failure mechanism (workspace lint note).
#![allow(clippy::expect_used)]
#![allow(clippy::panic)]
#![allow(clippy::unwrap_used)]

use std::collections::BTreeSet;

use crate::corpus;
use crate::fixture;

use editor_core::test_support::evaluate;
use editor_core::{
    CancelToken, CanonicalSegment, CapEnd, EvalOptions, Evaluation, Formula, LoftRim, LoopProgram,
    Node, ProfileDoc, ProfileProgram, ProgramArcData, ProgramStep, ProgramTarget, RecipeNodeId,
    RoleSeg, StepSegmentsError, ValuePayload, WrittenAt, names::EntityKey, names::Entry,
};
use fixture::{insert, len, len2, on_frame, tol};
use geom_core::{Point2, Vec2};
use profile::{CanonicalStructure, DirectedTarget, ProfileStructure, SketchPlane, Step, Target};
use topo::{Body, EdgeKey, FaceKey};

fn run(doc: &ProfileDoc) -> Evaluation<f64> {
    evaluate::<f64>(
        doc,
        None,
        &CancelToken::new(),
        &EvalOptions::default(),
        tol(),
    )
}

/// One profile node's records, rebuilt through the SAME public doors
/// the evaluation's pre-pass runs: resolve at `f64`, replay each loop
/// recording, validate the assembly recording.
///
/// The plane is the conventional one because no decision below reads
/// it — validation is 2-D and the naming anchor is loop-derived — and
/// the replayed loops are the profile's own 2-D chains either way.
///
/// **Why this is a REBUILD and not the evaluation's own record.**
/// Measured: nothing public carries it. The pre-pass's
/// `profile::ProfileStructure` lives on `eval::anchor::ProfilePre`,
/// which is `pub(crate)`; `ProfileValue` — the payload a `Profile`
/// node's value carries — holds the validated profile, the naming
/// anchor and the per-edge radii derived from the record, but not the
/// record, so from outside the crate there is no path to the one the
/// geometry was actually made from. That is exactly the gap
/// `work/doctail/section-of-re-derives-the-whole-f64-precompute-the-profile-node-already-made.md`
/// records, and the same one that keeps the door from having a caller
/// outside these rows and the in-crate one that reads those radii. So
/// these rows read a rebuilt structure, and the door reads its anchor
/// off that structure as the evaluation reads its own: what holds a
/// rebuild that drifted from the evaluation to account is §2, which
/// checks the answers against the geometry the evaluation drew.
fn records(doc: &editor_core::ProfileDoc, program: &ProfileProgram) -> Records {
    let env = doc.var_env::<f64>();
    let resolved = program.resolve::<f64>(&env).expect("the corpus resolves");
    let mut loops = Vec::new();
    let mut replay = Vec::new();
    for steps in &resolved.loops {
        let (lp, record) = profile::replay_recording(steps, tol()).expect("the corpus replays");
        loops.push(lp.into_loop());
        replay.push(record);
    }
    let assembled = profile::Profile::new(SketchPlane::xy(), loops);
    let verts = assembled
        .loops
        .iter()
        .map(|lp| {
            lp.vertices()
                .iter()
                .zip(lp.segments())
                .map(|(&v, s)| (v, matches!(s, profile::Segment::Arc(_))))
                .collect()
        })
        .collect();
    let (validated, canonical) = assembled
        .validate_recording(tol())
        .expect("the corpus validates");
    // Which canonical loop each program loop became, read off the
    // GEOMETRY — the loop whose vertex set is the program loop's — so
    // the rows below check the door's loop index against something the
    // door does not compute.
    let bits = |p: Point2<f64>| (p.x.to_bits(), p.y.to_bits());
    let canonical_loop = assembled
        .loops
        .iter()
        .map(|lp| {
            let mut want: Vec<_> = lp.vertices().iter().map(|&v| bits(v)).collect();
            want.sort_unstable();
            let found = validated.loops().position(|cl| {
                let mut got: Vec<_> = cl.vertices().iter().map(|&v| bits(v)).collect();
                got.sort_unstable();
                got == want
            });
            u32::try_from(found.expect("every program loop is a canonical loop")).unwrap()
        })
        .collect();
    Records {
        structure: ProfileStructure { replay, canonical },
        steps: resolved.loops,
        written: resolved.written,
        verts,
        canonical_loop,
    }
}

/// One profile node's records, in the PROGRAM anchoring: the structure
/// the door reads, the authored steps §3 reads back, and the replayed
/// chains both are about.
struct Records {
    structure: ProfileStructure,
    steps: Vec<Vec<Step<f64>>>,
    /// Where each kernel loop and step was written.
    written: WrittenAt,
    /// Per loop, per vertex: where it sits and whether the segment
    /// LEAVING it is stored as an arc. Segment `k` leaves vertex `k`.
    verts: Vec<Vec<(Point2<f64>, bool)>>,
    /// Per program loop, the canonical loop it became.
    canonical_loop: Vec<u32>,
}

impl Records {
    /// The PROGRAM segment a published ref names on program loop `li`.
    ///
    /// Published refs are canonical, and the canonical start is the
    /// authored one, so the hop is read off canonicalization's OWN
    /// record of the loop — its `reversed` bit — rather than the naming
    /// anchor the door reads: identity for a loop authored in its
    /// canonical sense, `k ↦ n − 1 − k` for one authored against it.
    /// The ref's loop is checked against the canonical loop the
    /// program loop's geometry is.
    fn prog(&self, li: usize, e: &CanonicalSegment) -> usize {
        assert_eq!(
            e.loop_index, self.canonical_loop[li],
            "program loop {li}'s ref names canonical loop {}, the loop its geometry is",
            self.canonical_loop[li]
        );
        let c = &self.structure.canonical.loops[li];
        let n = self.verts[li].len();
        let k = e.segment as usize;
        if c.reversed { n - 1 - k } else { k }
    }
}

/// The door's answer for every step of one loop, in program order.
///
/// **Answers only.** The partition is [`assert_partition`]'s claim, and
/// the two are separate so that a row can say which of them it is
/// making: four rows share this walk, and a helper that asserted as
/// well as answered would have made all four the same check.
fn edges_by_step(
    program: &ProfileProgram,
    structure: &ProfileStructure,
    written: &WrittenAt,
    loop_: u32,
    steps: usize,
    what: &str,
) -> Vec<Vec<CanonicalSegment>> {
    (0..steps)
        .map(|step| {
            program
                .profile_edges_of(structure, written, loop_, step as u32)
                .unwrap_or_else(|e| panic!("{what} loop {loop_} step {step}: {e}"))
        })
        .collect()
}

/// **The answers partition the loop**: every segment claimed by exactly
/// one step, in program order, and no segment left unclaimed.
///
/// What this can catch is narrower than it reads, and the profile
/// side's `assert_spans_partition` documents why: contiguity and cover
/// are what reading the spans off the walk's schedule makes true by
/// construction. Here it is
/// also a statement about the DOOR — that the refs it mints are its
/// loop's own and that no step's span was dropped or duplicated on the
/// way through the permutation check — which the profile-side row
/// cannot see.
fn assert_partition(r: &Records, per_step: &[Vec<CanonicalSegment>], li: usize, what: &str) {
    let mut seen: Vec<usize> = Vec::new();
    for edges in per_step {
        for e in edges {
            seen.push(r.prog(li, e));
        }
    }
    let want: Vec<usize> = (0..r.verts[li].len()).collect();
    assert_eq!(
        seen, want,
        "{what} loop {li}: the steps' segments, in program order, are the loop's own — \
         a segment claimed twice, or by nobody, is a map that cannot be read"
    );
}

/// A step out of range, and a loop out of range, refuse rather than
/// answering.
fn assert_refuses_off_the_program(
    program: &ProfileProgram,
    structure: &ProfileStructure,
    written: &WrittenAt,
    loops: usize,
    steps: usize,
) {
    assert_eq!(
        program.profile_edges_of(structure, written, 0, steps as u32),
        Err(StepSegmentsError::NoSuchStep { steps })
    );
    assert_eq!(
        program.profile_edges_of(structure, written, loops as u32, 0),
        Err(StepSegmentsError::NoSuchLoop { loops })
    );
}

/// The point of every vertex the face touches — a LIST, not the set
/// `fixture::face_vertices` answers with: `Point3<f64>` is not
/// hashable, and the one caller matches a point within a tolerance
/// rather than by equality.
fn face_vertex_points(body: &Body<f64>, face: FaceKey) -> Vec<geom_core::Point3<f64>> {
    fixture::face_vertices(body, face)
        .into_iter()
        .map(|v| fixture::point(body, v))
        .collect()
}

/// The face a lateral name addresses, `None` where the table has no
/// such name.
fn lateral(
    ev: &Evaluation<f64>,
    node: RecipeNodeId,
    pieces: &editor_core::ProfilePieces,
    e: CanonicalSegment,
) -> Option<FaceKey> {
    let piece = pieces.edge(e.loop_index as usize, e.segment as usize)?;
    let name = fixture::fname(node, RoleSeg::Lateral(piece.into()));
    match ev.table_at(node)?.lookup(&name)? {
        Entry::Unique(r) => match r.key {
            EntityKey::Face(f) => Some(f),
            _ => None,
        },
        Entry::Tied(_) => None,
    }
}

/// Whether some vertex of the face sits within `eps` of `p`.
fn touches(pts: &[geom_core::Point3<f64>], p: geom_core::Point3<f64>, eps: f64) -> bool {
    pts.iter().any(|q| (*q - p).norm_squared() <= eps * eps)
}

// ------------------------------------------------------------------
// 1. The corpus: every step of every profile program
// ------------------------------------------------------------------

/// **Every authored step of every corpus profile is answered, and the
/// answers partition its loop.**
///
/// The partition is what a consumer reads the map through: a segment
/// claimed twice, or by nobody, is a map that cannot be used at all.
/// It is NOT a check on attribution — §3 is — and it is not a check on
/// the span arithmetic either, which makes it true by construction; it
/// is a check that the door minted a ref for every segment of every
/// loop of every document the corpus has, without refusing.
///
/// The walk holds itself honest against a count that MOVES WITH THE
/// CORPUS rather than a literal: every profile node the corpus
/// evaluates is counted as the walk passes it, and the row asserts that
/// every one of them was answered. A filter that stopped matching drops
/// the answered count without dropping the node count, and a corpus
/// that grew or shrank moves both together.
#[test]
fn every_corpus_step_is_answered_and_the_answers_partition_the_loop() {
    let mut answered = 0_usize;
    let mut loops_seen = 0_usize;
    let mut profile_nodes = 0_usize;
    let mut answered_nodes = 0_usize;
    let documents = corpus::documents();
    for d in &documents {
        let ev = run(&d.doc);
        for &id in &ev.order {
            let Some(Node::Profile(program)) = d.doc.node(id) else {
                continue;
            };
            profile_nodes += 1;
            let Some(value) = ev.value(id) else { continue };
            let ValuePayload::Profile(_) = &value.payload else {
                continue;
            };
            answered_nodes += 1;
            let r = records(&d.doc, program);
            for li in 0..r.verts.len() {
                let steps = r.structure.replay[li].step_count;
                let per_step =
                    edges_by_step(program, &r.structure, &r.written, li as u32, steps, d.name);
                assert_partition(&r, &per_step, li, d.name);
                answered += per_step.len();
                loops_seen += 1;
            }
            assert_refuses_off_the_program(
                program,
                &r.structure,
                &r.written,
                program.loops.len(),
                r.structure.replay[0].step_count,
            );
        }
    }
    assert_eq!(
        answered_nodes, profile_nodes,
        "the corpus has {profile_nodes} profile nodes and the walk answered \
         {answered_nodes} — a profile node that evaluates to something else, or \
         not at all, is not a node this row may skip in silence"
    );
    // Every profile node has at least one loop and every loop at least
    // an entry verb and a close, so these move with the corpus too.
    assert!(
        profile_nodes >= documents.len()
            && loops_seen >= profile_nodes
            && answered >= 2 * loops_seen,
        "the corpus walk reached {profile_nodes} profile nodes, {loops_seen} loops \
         and {answered} steps over {} documents — too few to be the corpus, so the \
         filter above stopped matching",
        documents.len()
    );
}

// ------------------------------------------------------------------
// 2. The geometry: the refs name the walls the step's segments bound
// ------------------------------------------------------------------

/// A polygonal loop on the xy plane, extruded 1 unit. `points` is
/// authored exactly as given, so a caller can hand it clockwise.
fn prism(id: &str, points: Vec<(f64, f64)>) -> (ProfileDoc, RecipeNodeId, RecipeNodeId) {
    let doc = ProfileDoc::empty_derived(id, tol());
    let (doc, profile) = on_frame(
        doc,
        [0.0, 0.0, 0.0],
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        vec![points],
    );
    let (doc, ext) = insert(
        doc,
        Node::Extrude {
            profile: profile.into(),
            distance: len(1.0),
            slide: editor_core::straight(),
        },
    );
    (doc, profile, ext)
}

/// Which permutation canonicalization applied to a fixture's loop.
///
/// A row names the one it is written to exercise and the body checks
/// the fixture IS that case before it asserts anything about the door:
/// a row whose permutation turned out to be the identity cannot see a
/// permuted answer, and would pass while proving nothing.
///
/// The canonical start is always the authored one, so the only
/// permutation there is to apply is the reversal.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Perm {
    /// Authored in the loop's canonical sense: canonical = program.
    Identity,
    /// Authored against it: canonical segment `k` is program segment
    /// `n − 1 − k`.
    Reversed,
}

/// Which permutation canonicalization applied to program loop `li` of
/// `r`, read off its own record.
fn perm_of(r: &Records, li: usize) -> Perm {
    let canonical = &r.structure.canonical.loops[li];
    if canonical.reversed {
        Perm::Reversed
    } else {
        Perm::Identity
    }
}

/// The shared body of the anchoring rows: every step's refs name walls
/// whose boundary carries that step's own segment endpoints, placed
/// into 3-space.
///
/// Measured against the solid: the wall the ref addresses is looked up
/// by name and its vertices are compared with the segment's endpoints
/// through the profile's placement. Nothing here recomputes the door's
/// arithmetic, so a door that permuted its answer would have to be
/// wrong about the geometry too in order to pass.
fn assert_steps_bound_their_walls(id: &str, points: Vec<(f64, f64)>, want: Perm) {
    let (doc, profile, ext) = prism(id, points);
    let ev = run(&doc);
    let Some(Node::Profile(program)) = doc.node(profile) else {
        panic!("{id}: the profile node is a program");
    };
    let value = ev.value(profile).expect("the profile evaluates");
    let ValuePayload::Profile(pv) = &value.payload else {
        panic!("{id}: the profile node carries a profile");
    };
    let r = records(&doc, program);
    let n = r.verts[0].len();

    let found = perm_of(&r, 0);
    assert_eq!(
        found, want,
        "{id}: the fixture is the {found:?} case, not the {want:?} one it is written to be"
    );

    let ValuePayload::Body(body) = &ev.value(ext).expect("the extrude evaluates").payload else {
        panic!("{id}: the extrude carries a body");
    };
    let placement = pv.validated.plane().placement();
    let place = |p: Point2<f64>| placement.transform_point(geom_core::Point3::new(p.x, p.y, 0.0));

    let steps = r.structure.replay[0].step_count;
    let per_step = edges_by_step(program, &r.structure, &r.written, 0, steps, id);
    assert_partition(&r, &per_step, 0, id);
    let mut walls = BTreeSet::new();
    for (step, edges) in per_step.iter().enumerate() {
        for e in edges {
            let face = lateral(&ev, ext, &pv.pieces, *e)
                .unwrap_or_else(|| panic!("{id}: step {step}'s ref {e:?} names no wall"));
            walls.insert(face);
            let pts = face_vertex_points(body.body(), face);
            let s = r.prog(0, e);
            for end in [r.verts[0][s].0, r.verts[0][(s + 1) % n].0] {
                assert!(
                    touches(&pts, place(end), 1e-9),
                    "{id}: step {step}'s wall for {e:?} does not touch \
                     the endpoint {end:?} of the segment that step produced — \
                     the map names a wall the step's geometry does not bound"
                );
            }
        }
    }
    assert_eq!(
        walls.len(),
        n,
        "{id}: the steps between them name every wall exactly once"
    );
}

/// The identity case: authored counterclockwise, so canonicalization
/// changes nothing and every reading agrees.
#[test]
fn a_ccw_loop_names_the_walls_its_steps_bound() {
    assert_steps_bound_their_walls(
        "step-segments-ccw",
        vec![(0.0, 0.0), (2.0, 0.0), (2.0, 1.0), (0.0, 1.0)],
        Perm::Identity,
    );
}

/// **Reversed.** The same rectangle authored clockwise: canonicalization
/// orients an outer loop counterclockwise, so it reverses the chain and
/// the published refs are the program's reflected, `s ↦ n − 1 − s`. A
/// door that handed back the program's own indices would name the walls
/// in the reversed order here and the endpoints would not match.
#[test]
fn a_reversed_loop_names_the_walls_its_steps_bound() {
    assert_steps_bound_their_walls(
        "step-segments-cw",
        vec![(0.0, 0.0), (0.0, 1.0), (2.0, 1.0), (2.0, 0.0)],
        Perm::Reversed,
    );
}

/// **Authored from another corner.** Counterclockwise, but starting
/// from a corner that is not the lexicographic minimum: the canonical
/// form keeps the authored start, so this is the identity case too, and
/// a door that rotated its answer to a geometric start would name the
/// walls shifted by that rotation.
#[test]
fn a_loop_authored_from_any_corner_keeps_its_start() {
    assert_steps_bound_their_walls(
        "step-segments-rot",
        vec![(2.0, 1.0), (0.0, 1.0), (0.0, 0.0), (2.0, 0.0)],
        Perm::Identity,
    );
}

/// **Reversed, from a corner that is not the lexicographic minimum.**
/// A convex pentagon authored clockwise: canonicalization reverses it
/// to reach the outer role's winding and keeps the authored start, so
/// the answer is the reflection alone, on an odd `n` where the
/// reflection fixes a segment (`2`) and moves the rest.
#[test]
fn a_reversed_loop_from_any_corner_names_the_walls_its_steps_bound() {
    assert_steps_bound_their_walls(
        "step-segments-cw-rot",
        vec![(0.0, 0.0), (-1.0, 1.0), (1.0, 2.0), (3.0, 1.0), (2.0, 0.0)],
        Perm::Reversed,
    );
}

// ------------------------------------------------------------------
// 2b. A loft: every section's steps name the walls they bound
// ------------------------------------------------------------------
//
// A loft publishes ONE ref per wall, and matched in order wall `k` lies
// on canonical segment `k` of every section. The canonical form keeps
// each loop's authored start and hole order, so wall `k` is every
// section's own canonical segment `k`, and the ordinary door — asked
// with each section's OWN naming anchor — answers any section. The rows
// author sections in both senses, with holes, with the hole first, and
// with a section 0 whose anchor is not the identity; each fixture is a
// straight prism, so a wall carries every section's segment at that
// segment's plan position.

/// A loft of `sections[i]`'s loops (outer and holes, in the order the
/// section authors them), section `i` at `z = i` up the first's own z.
fn loft_of_loops(
    id: &str,
    sections: &[Vec<Vec<(f64, f64)>>],
) -> (ProfileDoc, Vec<RecipeNodeId>, RecipeNodeId) {
    let mut doc = ProfileDoc::empty_derived(id, tol());
    let mut ids = Vec::new();
    for loops in sections {
        let (d, s) = on_frame(
            doc,
            [0.0; 3],
            [1.0, 0.0, 0.0],
            [0.0, 1.0, 0.0],
            loops.clone(),
        );
        doc = d;
        ids.push(s);
    }
    let then = ids[1..]
        .iter()
        .enumerate()
        .map(|(i, &s)| editor_core::LoftSection {
            id: None,
            profile: s.into(),
            station: vec![editor_core::StationMove::Slide {
                along: editor_core::Axis3::Z,
                by: len((i + 1) as f64),
            }],
        })
        .collect();
    let (doc, loft) = insert(
        doc,
        Node::Loft {
            first: ids[0].into(),
            then,
            matching: editor_core::LoftMatch::InOrder,
            v_degree: Formula::count(1),
            first_id: None,
        },
    );
    (doc, ids, loft)
}

/// The edge a rim name addresses, `None` where the table has no such
/// name.
fn rim(
    ev: &Evaluation<f64>,
    node: RecipeNodeId,
    end: CapEnd,
    pieces: &editor_core::ProfilePieces,
    e: CanonicalSegment,
) -> Option<EdgeKey> {
    let piece = pieces.edge(e.loop_index as usize, e.segment as usize)?;
    let name = fixture::ename(node, RoleSeg::RimEdge(end, piece.into()));
    match ev.table_at(node)?.lookup(&name)? {
        Entry::Unique(r) => match r.key {
            EntityKey::Edge(k) => Some(k),
            _ => None,
        },
        Entry::Tied(_) => None,
    }
}

/// The degree-1 loft's wall at canonical segment `e` across slab
/// `slab`: named by the slab's two sections, each by its id (`sids`)
/// with the piece it draws there. `None` where a section draws none or
/// the table has no such name.
fn loft_wall(
    ev: &Evaluation<f64>,
    loft: RecipeNodeId,
    (sections, sids): (&[RecipeNodeId], &[editor_core::SectionId]),
    e: CanonicalSegment,
    slab: usize,
) -> Option<FaceKey> {
    let piece = |s: RecipeNodeId| match &ev.value(s)?.payload {
        ValuePayload::Profile(pv) => pv.pieces.edge(e.loop_index as usize, e.segment as usize),
        _ => None,
    };
    let seg = RoleSeg::LoftWall(
        (slab..=slab + 1)
            .map(|k| Some((sids[k], LoftRim::Side(piece(sections[k])?))))
            .collect::<Option<Vec<_>>>()?,
    );
    match ev.table_at(loft)?.lookup(&fixture::fname(loft, seg))? {
        Entry::Unique(r) => match r.key {
            EntityKey::Face(f) => Some(f),
            _ => None,
        },
        Entry::Tied(_) => None,
    }
}

/// The edge of the interior section `sid`'s ring over canonical
/// segment `e`, `None` where the table has no such name.
fn section_edge(
    ev: &Evaluation<f64>,
    node: RecipeNodeId,
    sid: editor_core::SectionId,
    pieces: &editor_core::ProfilePieces,
    e: CanonicalSegment,
) -> Option<EdgeKey> {
    let piece = pieces.edge(e.loop_index as usize, e.segment as usize)?;
    let name = fixture::ename(node, RoleSeg::LoftSectionEdge(sid, piece));
    match ev.table_at(node)?.lookup(&name)? {
        Entry::Unique(r) => match r.key {
            EntityKey::Edge(k) => Some(k),
            _ => None,
        },
        Entry::Tied(_) => None,
    }
}

/// How far up the first section's own `z` section `si` of `loft`
/// stands: the sum of its station's slides along `z`, each a typed
/// length.
fn station_z(doc: &ProfileDoc, loft: RecipeNodeId, si: usize) -> f64 {
    let Some(Node::Loft { then, .. }) = doc.node(loft) else {
        panic!("{loft:?} is a loft");
    };
    let Some(section) = si.checked_sub(1).map(|i| &then[i]) else {
        return 0.0;
    };
    section
        .station
        .iter()
        .map(|m| match m {
            editor_core::StationMove::Slide {
                along: editor_core::Axis3::Z,
                by,
            } => match doc.free(*by) {
                Some(editor_core::FreeVar::Continuous { value, .. }) => *value,
                other => panic!("a station slide is a typed length, got {other:?}"),
            },
            other => panic!("a straight-prism loft's station slides along z, got {other:?}"),
        })
        .sum()
}

/// For EACH section of an evaluated straight-prism loft (v-degree 1, so
/// one wall per segment per slab), every step of every program loop,
/// asked through the ordinary door with the section's own program,
/// records and naming anchor:
///
/// - names the wall of each slab the section bounds that carries the
///   step's segment, its placed endpoints among the wall's corners;
/// - names the `Start` / `End` rim on the first and last sections, and
///   the section's ring edge on a middle one, whose two endpoints ARE
///   that segment's, placed.
///
/// The segment a step produced is read off its own recorded span, never
/// off the ref, so nothing here re-does the door's arithmetic. Between
/// them each section's steps name every wall of the slabs it bounds
/// exactly once.
fn assert_sections_bound_their_walls(
    id: &str,
    doc: &ProfileDoc,
    ev: &Evaluation<f64>,
    ids: &[RecipeNodeId],
    loft: RecipeNodeId,
    want: &[Vec<Perm>],
) {
    let value = ev
        .value(loft)
        .unwrap_or_else(|| panic!("{id}: the loft evaluates: {:?}", ev.node_error(loft)));
    let ValuePayload::Body(body) = &value.payload else {
        panic!("{id}: the loft carries a body");
    };
    let last = ids.len() - 1;
    let sids = fixture::section_ids(doc, loft);
    let mut every_wall = BTreeSet::new();
    for (si, &section) in ids.iter().enumerate() {
        let Some(Node::Profile(program)) = doc.node(section) else {
            panic!("{id}: section {si} is a program");
        };
        let ValuePayload::Profile(pv) = &ev.value(section).expect("the section evaluates").payload
        else {
            panic!("{id}: section {si} carries a profile");
        };
        let r = records(doc, program);
        let placement = pv.validated.plane().placement();
        let up = station_z(doc, loft, si);
        let place = |p: Point2<f64>| {
            placement.transform_point(geom_core::Point3::new(p.x, p.y, 0.0))
                + geom_core::Vec3::new(0.0, 0.0, up)
        };
        let mut walls = BTreeSet::new();
        assert_eq!(want[si].len(), r.verts.len(), "{id}: one case per loop");
        for (li, want) in want[si].iter().enumerate() {
            let found = perm_of(&r, li);
            assert_eq!(
                found, *want,
                "{id}: section {si} loop {li} is the {found:?} case, not the {want:?} one it \
                 is written to be"
            );
            let n = r.verts[li].len();
            let steps = r.structure.replay[li].step_count;
            let per_step = edges_by_step(program, &r.structure, &r.written, li as u32, steps, id);
            for (step, edges) in per_step.iter().enumerate() {
                let owned: Vec<usize> = r.structure.replay[li].owned(step).collect();
                assert_eq!(
                    edges.len(),
                    owned.len(),
                    "{id}: section {si} loop {li} step {step} answers one ref per segment"
                );
                for (e, &s) in edges.iter().zip(&owned) {
                    let ends = [r.verts[li][s].0, r.verts[li][(s + 1) % n].0];
                    // The slabs section `si` bounds: the one below it
                    // and the one above it.
                    for slab in si.saturating_sub(1)..si.min(last - 1) + 1 {
                        let face =
                            loft_wall(ev, loft, (ids, &sids), *e, slab).unwrap_or_else(|| {
                                panic!(
                                    "{id}: section {si} loop {li} step {step}: {e:?} names no wall \
                                 of slab {slab}"
                                )
                            });
                        walls.insert(face);
                        let pts = face_vertex_points(body.body(), face);
                        for end in ends {
                            assert!(
                                touches(&pts, place(end), 1e-9),
                                "{id}: section {si} loop {li} step {step}'s slab-{slab} wall \
                                 for {e:?} does not carry {end:?}, an endpoint of the segment \
                                 that step produced (wall vertices {pts:?})"
                            );
                        }
                    }
                    let cap = match si {
                        0 => Some(CapEnd::Start),
                        i if i == last => Some(CapEnd::End),
                        _ => None,
                    };
                    let edge = match cap {
                        Some(cap) => rim(ev, loft, cap, &pv.pieces, *e).unwrap_or_else(|| {
                            panic!(
                                "{id}: section {si} step {step}'s ref {e:?} names no {cap:?} rim"
                            )
                        }),
                        None => {
                            section_edge(ev, loft, sids[si], &pv.pieces, *e).unwrap_or_else(|| {
                                panic!(
                                    "{id}: section {si} step {step}'s ref {e:?} names no ring edge"
                                )
                            })
                        }
                    };
                    let [a, b] = fixture::ends(body.body(), edge);
                    let got = [
                        fixture::point(body.body(), a),
                        fixture::point(body.body(), b),
                    ];
                    for end in ends {
                        assert!(
                            touches(&got, place(end), 1e-9),
                            "{id}: section {si} step {step}'s rim for {e:?} does not end \
                         at {end:?} (rim ends {got:?})"
                        );
                    }
                }
            }
        }
        let total: usize = r.verts.iter().map(Vec::len).sum();
        let slabs = if si == 0 || si == last { 1 } else { 2 };
        assert_eq!(
            walls.len(),
            total * slabs,
            "{id}: section {si}'s steps name every wall of the slabs it bounds exactly once"
        );
        every_wall.extend(walls);
    }
    assert_eq!(
        every_wall.len(),
        body.body().faces().count() - 2,
        "{id}: every section names the same walls — the loft's, and no others"
    );
}

/// [`assert_sections_bound_their_walls`] on a freshly evaluated loft.
fn assert_loft_bounds_its_walls(id: &str, sections: &[Vec<Vec<(f64, f64)>>], want: &[Vec<Perm>]) {
    let (doc, ids, loft) = loft_of_loops(id, sections);
    let ev = run(&doc);
    assert_sections_bound_their_walls(id, &doc, &ev, &ids, loft, want);
}

/// The 2 × 1 rectangle, counterclockwise from `(0, 0)`.
fn rect_ccw() -> Vec<(f64, f64)> {
    vec![(0.0, 0.0), (2.0, 0.0), (2.0, 1.0), (0.0, 1.0)]
}

/// The same rectangle, CLOCKWISE from the same corner.
fn rect_cw() -> Vec<(f64, f64)> {
    vec![(0.0, 0.0), (0.0, 1.0), (2.0, 1.0), (2.0, 0.0)]
}

/// **A section authored CLOCKWISE**, from the same corner as a
/// counterclockwise section 0: canonicalization reverses it and keeps
/// its start, so its walls are section 0's, and the door answers its
/// steps through its own anchor — the reflection — with no data about
/// any other section.
#[test]
fn a_loft_section_authored_clockwise_names_the_walls_its_steps_bound() {
    use Perm::{Identity as I, Reversed as R};
    assert_loft_bounds_its_walls(
        "loft-section-cw",
        &[vec![rect_ccw()], vec![rect_cw()]],
        &[vec![I], vec![R]],
    );
}

/// **Section 0 clockwise, section 1 counterclockwise** — the case a
/// table published in section 0's program numbering got wrong.
#[test]
fn a_loft_whose_first_section_is_clockwise_names_the_walls_every_section_bounds() {
    use Perm::{Identity as I, Reversed as R};
    assert_loft_bounds_its_walls(
        "loft-section0-cw",
        &[vec![rect_cw()], vec![rect_ccw()]],
        &[vec![R], vec![I]],
    );
}

/// **Three sections, a clockwise middle.** The middle section carries
/// no rim and no body vertex, so it is the one whose answer only a wall
/// can check; the last is the `End` cap's.
#[test]
fn a_three_section_loft_names_the_walls_every_section_bounds() {
    use Perm::{Identity as I, Reversed as R};
    assert_loft_bounds_its_walls(
        "loft-three",
        &[vec![rect_ccw()], vec![rect_cw()], vec![rect_cw()]],
        &[vec![I], vec![R], vec![R]],
    );
}

/// A 4 × 4 outer square counterclockwise from `(0, 0)`.
fn outer_ccw() -> Vec<(f64, f64)> {
    vec![(0.0, 0.0), (4.0, 0.0), (4.0, 4.0), (0.0, 4.0)]
}
/// The same square, clockwise from `(0, 0)`.
fn outer_cw() -> Vec<(f64, f64)> {
    vec![(0.0, 0.0), (0.0, 4.0), (4.0, 4.0), (4.0, 0.0)]
}
/// A triangular hole, counterclockwise from `(1, 1)` — against a
/// hole's canonical (clockwise) sense.
fn tri_ccw() -> Vec<(f64, f64)> {
    vec![(1.0, 1.0), (3.0, 1.0), (2.0, 3.0)]
}
/// The same hole, clockwise from `(1, 1)` — in its canonical sense.
fn tri_cw() -> Vec<(f64, f64)> {
    vec![(1.0, 1.0), (2.0, 3.0), (3.0, 1.0)]
}

/// **A hole, in a later section that authors it FIRST and both loops
/// against section 0's senses**: the section's program loop numbering
/// differs from its canonical one (outer first), and every loop is
/// answered through its own anchor.
#[test]
fn a_loft_with_a_hole_authored_first_in_a_later_section_names_its_walls() {
    use Perm::{Identity as I, Reversed as R};
    assert_loft_bounds_its_walls(
        "loft-hole",
        &[vec![outer_ccw(), tri_ccw()], vec![tri_cw(), outer_cw()]],
        &[vec![I, R], vec![I, R]],
    );
}

/// **Section 0 itself is not the identity** (the hole first, the outer
/// clockwise), on three sections.
#[test]
fn a_loft_whose_first_section_is_not_the_identity_names_its_walls() {
    use Perm::{Identity as I, Reversed as R};
    assert_loft_bounds_its_walls(
        "loft-s0-perm",
        &[
            vec![tri_ccw(), outer_cw()],
            vec![outer_ccw(), tri_ccw()],
            vec![outer_ccw(), tri_cw()],
        ],
        &[vec![R, R], vec![I, R], vec![I, I]],
    );
}

/// The 2 × 1 rectangle, counterclockwise from `(2, 1)` — a corner
/// that is not its lexicographic minimum `(0, 0)`.
fn rect_ccw_from_2_1() -> Vec<(f64, f64)> {
    vec![(2.0, 1.0), (0.0, 1.0), (0.0, 0.0), (2.0, 0.0)]
}
/// The same rectangle, clockwise from `(2, 1)`.
fn rect_cw_from_2_1() -> Vec<(f64, f64)> {
    vec![(2.0, 1.0), (2.0, 0.0), (0.0, 0.0), (0.0, 1.0)]
}
/// The 4 × 4 outer square, counterclockwise from `(4, 4)` — not its
/// lexicographic minimum.
fn outer_ccw_from_4_4() -> Vec<(f64, f64)> {
    vec![(4.0, 4.0), (0.0, 4.0), (0.0, 0.0), (4.0, 0.0)]
}
/// The same square, clockwise from `(4, 4)`.
fn outer_cw_from_4_4() -> Vec<(f64, f64)> {
    vec![(4.0, 4.0), (4.0, 0.0), (0.0, 0.0), (0.0, 4.0)]
}
/// The triangular hole, counterclockwise from `(3, 1)` — not its
/// lexicographic minimum `(1, 1)`.
fn tri_ccw_from_3_1() -> Vec<(f64, f64)> {
    vec![(3.0, 1.0), (2.0, 3.0), (1.0, 1.0)]
}
/// The same hole, clockwise from `(3, 1)`.
fn tri_cw_from_3_1() -> Vec<(f64, f64)> {
    vec![(3.0, 1.0), (1.0, 1.0), (2.0, 3.0)]
}

/// **Sections authored from a corner that is NOT the lexicographic
/// minimum**, in both senses. The rows above start every loop at its
/// lexicographic minimum, where the authored start and a geometric one
/// agree and no row can tell them apart. Here every section starts at
/// `(2, 1)`: under the authored start the loft is the straight prism and
/// each step's ref names the wall it bounds; a canonical form that
/// re-started the loop at `(0, 0)` would pair and number the walls from
/// another corner, and every wall check below would name a neighbour.
#[test]
fn a_loft_authored_from_a_non_lex_min_corner_names_its_walls() {
    use Perm::{Identity as I, Reversed as R};
    assert_loft_bounds_its_walls(
        "loft-non-lex-min",
        &[
            vec![rect_ccw_from_2_1()],
            vec![rect_cw_from_2_1()],
            vec![rect_ccw_from_2_1()],
        ],
        &[vec![I], vec![R], vec![I]],
    );
}

/// **An outer loop and a hole both authored from a non-lex-min corner**,
/// the hole first and both senses flipped in the second section — the
/// start rule on a hole, where the canonical loop order and the
/// reflection both enter as well.
#[test]
fn a_loft_whose_outer_and_hole_start_off_their_lex_min_names_its_walls() {
    use Perm::{Identity as I, Reversed as R};
    assert_loft_bounds_its_walls(
        "loft-non-lex-min-hole",
        &[
            vec![outer_ccw_from_4_4(), tri_ccw_from_3_1()],
            vec![tri_cw_from_3_1(), outer_cw_from_4_4()],
        ],
        &[vec![I, R], vec![I, R]],
    );
}

/// **Memo: re-authoring a section re-derives its answer.** Section 1
/// re-authored clockwise (the same point set, by `SetProgram`) against
/// a prior evaluation: its anchor changes, the loft is recomputed, and
/// the door asked with the NEW section's naming names the walls its
/// steps bound.
#[test]
fn a_reauthored_section_is_answered_after_a_memoized_reevaluation() {
    let before = [vec![rect_ccw()], vec![rect_ccw()]];
    let (a, ids, loft) = loft_of_loops("loft-memo", &before);
    let loops = crate::fixture::desc(vec![rect_cw()]).loops;
    let fresh = loops
        .iter()
        .map(|lp| vec![None; lp.authored_steps()])
        .collect();
    let (b, _) = crate::fixture::step(
        a.clone(),
        editor_core::DocEdit::SetProgram {
            node: ids[1],
            loops,
            ids: fresh,
            fresh: Vec::new(),
        },
    );
    let ea = run(&a);
    let again = evaluate::<f64>(
        &a,
        Some(&ea),
        &CancelToken::new(),
        &EvalOptions::default(),
        tol(),
    );
    assert!(again.reused > 0, "control: an unchanged document reuses");
    let eb = evaluate::<f64>(
        &b,
        Some(&ea),
        &CancelToken::new(),
        &EvalOptions::default(),
        tol(),
    );
    let naming = |ev: &Evaluation<f64>| match &ev.value(ids[1]).expect("section 1").payload {
        ValuePayload::Profile(pv) => pv.naming.clone(),
        _ => panic!("section 1 carries a profile"),
    };
    assert_ne!(
        naming(&ea),
        naming(&eb),
        "the re-authoring changes section 1's anchor"
    );
    use Perm::{Identity as I, Reversed as R};
    assert_sections_bound_their_walls("loft-memo", &b, &eb, &ids, loft, &[vec![I], vec![R]]);
}

/// `canonical_segment` inverts `segment`, and `canonical_vertex`
/// inverts `vertex`, for both anchor shapes and every n.
#[test]
fn canonical_segment_inverts_segment_everywhere() {
    for n in 1..=9u32 {
        for reversed in [false, true] {
            let a = editor_core::eval::LoopAnchor {
                kernel_loop: 0,
                reversed,
                len: n,
            };
            for k in 0..n {
                assert_eq!(a.canonical_segment(a.segment(k)), k, "{a:?} k={k}");
                assert_eq!(a.segment(a.canonical_segment(k)), k, "{a:?} s={k}");
                assert_eq!(a.canonical_vertex(a.vertex(k)), k, "{a:?} v={k}");
            }
        }
    }
}

/// **The twist is the author's.** Section 0 is the centred square;
/// section 1, one unit up, is the same square rotated +30° about its
/// centre, written vertex for vertex as the images of section 0's. The
/// loft pairs each vertex with its own image: every strut runs from a
/// section-0 corner to that corner rotated +30°, and the volume is the
/// +30° solid's.
///
/// The volume is exact for the ruled walls: a cross-section at height
/// `t` is the polygon of the interpolated corners, so its area is
/// quadratic in `t` and Simpson's rule is exact. The mid-section's
/// corners are `(p + R₃₀ p) / 2 = cos 15° · R₁₅ p`, so
/// `A(½) = 4 cos² 15°` and `V = (4 + 4 + 16 cos² 15°) / 6 ≈ 3.8214`. The
/// −60° solid a geometric start pairs this fixture into has
/// `A(½) = 4 cos² 30° = 3` and `V = 20 / 6 ≈ 3.3333`.
#[test]
fn a_twisted_loft_takes_the_twist_the_author_wrote() {
    let square = vec![(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)];
    let (sn, cs) = core::f64::consts::FRAC_PI_6.sin_cos();
    let rotated: Vec<(f64, f64)> = square
        .iter()
        .map(|&(x, y)| (cs * x - sn * y, sn * x + cs * y))
        .collect();
    let (doc, sections, loft) =
        loft_of_loops("loft-twist", &[vec![square.clone()], vec![rotated.clone()]]);
    let ev = run(&doc);
    let ValuePayload::Body(body) = &ev
        .value(loft)
        .unwrap_or_else(|| panic!("the twisted loft builds: {:?}", ev.node_error(loft)))
        .payload
    else {
        panic!("the loft carries a body");
    };
    for (k, (&(x0, y0), &(x1, y1))) in square.iter().zip(&rotated).enumerate() {
        let name = fixture::ename(
            loft,
            RoleSeg::LoftSeam(
                sections
                    .iter()
                    .zip(fixture::section_ids(&doc, loft))
                    .map(|(&s, sid)| (sid, fixture::vpiece(&doc, s, 0, k)))
                    .collect(),
            ),
        );
        let strut = fixture::edge_of(ev.table_at(loft).unwrap(), "strut", &name);
        let [a, b] = fixture::ends(body.body(), strut);
        let got = [
            fixture::point(body.body(), a),
            fixture::point(body.body(), b),
        ];
        for want in [
            geom_core::Point3::new(x0, y0, 0.0),
            geom_core::Point3::new(x1, y1, 1.0),
        ] {
            assert!(
                touches(&got, want, 1e-9),
                "strut {k} runs {got:?}; the author paired corner {k} with its own image, \
                 so it ends at {want:?}"
            );
        }
    }
    let volume = topo::test_support::pinned_volume(
        "mass properties",
        &topo::test_support::finished("the measured body", topo::Body::clone(body.body()), tol()),
        tol(),
    )
    .volume;
    let c15 = (core::f64::consts::PI / 12.0).cos();
    let want = (8.0 + 16.0 * c15 * c15) / 6.0;
    assert!(
        (volume - want).abs() <= 1e-6 * want,
        "the +30° twisted loft's volume is {want}; measured {volume} (the −60° solid's is {})",
        20.0 / 6.0
    );
}

// ------------------------------------------------------------------
// 3. The attribution: read back against the step's own arguments
// ------------------------------------------------------------------

/// What ONE step's own authored arguments claim about the segments it
/// produced — the reading §2 cannot make, because §2 never looks at the
/// step at all.
#[derive(Debug, Clone, Copy)]
enum Claim {
    /// An entry verb: it seeds the chain at this authored point and
    /// produces no segment of its own.
    Seeds(Point2<f64>),
    /// A tip-state verb — a direction, a declared tangency, a binder
    /// resolving a corner — which owns no segment.
    Binds,
    /// A `fillet`: it owns its arc and, where the run into it is drawn,
    /// the straight run before it, though the step that resolves its
    /// corner fills them.
    Rounds,
    /// The step's LAST segment arrives at this authored point.
    EndsAt(Point2<f64>),
    /// The step's LAST segment arrives where this coordinate is this.
    EndsWhere(profile::CoordinateAxis, f64),
    /// The step targets `Start`: its last segment arrives at vertex 0.
    Closes,
    /// A straight leg of this authored length: one segment, no bulge.
    Straight(f64),
    /// A one-step complete-loop carrier form: every segment of the
    /// loop, every vertex on the circle it authored.
    Carrier(Point2<f64>, f64),
    /// An `ellipse`: one segment, whose one vertex is the end of the
    /// semi-axis `a` along this direction from this centre.
    Ellipse(Point2<f64>, Vec2<f64>, f64),
    /// A `rectangle`: every segment of the loop, every vertex a corner
    /// of the rectangle of this width and height about this centre.
    Rectangle(Point2<f64>, f64, f64),
    /// The step's arguments say nothing this row knows how to read
    /// back. The fused fillet verbs are here: what they emit depends on
    /// the arrival spec's own completion story, so an endpoint read off
    /// the spec is not necessarily the end of THIS step's span. They
    /// are read through their neighbours instead, which is enough to
    /// catch a shifted attribution.
    Unread,
}

/// The claim, read off the step and its position in the program.
fn claim(step: &Step<f64>) -> Claim {
    let of_target = |t: &Target<f64>| match t {
        Target::Point(p) => Claim::EndsAt(*p),
        Target::Start | Target::StartArriving => Claim::Closes,
    };
    let of_spec = |s: &profile::ArcData<f64>| match s.target() {
        Some(t) => of_target(t),
        None => Claim::Unread,
    };
    match step {
        // `start` seeds; an `at` binds an arrival anchor, and the pieces
        // a corner it resolves fills are the fillet's.
        Step::Start(p) => Claim::Seeds(*p),
        Step::At(_)
        | Step::Angle(_)
        | Step::Toward { .. }
        | Step::Tangent
        | Step::Cusp
        | Step::Turn(_) => Claim::Binds,
        Step::Fillet { .. } => Claim::Rounds,
        Step::Line(len) => Claim::Straight(*len),
        Step::LineTo(t) | Step::EllipseTo { target: t, .. } => of_target(t),
        Step::ArcOnto(t) => match t {
            DirectedTarget::Point { p, .. } => Claim::EndsAt(*p),
            DirectedTarget::Start { .. } | DirectedTarget::StartArriving => Claim::Closes,
        },
        Step::LineToCoordinate { axis, at } => Claim::EndsWhere(*axis, *at),
        Step::ArcTo(spec) => of_spec(spec),
        Step::FarEndTo(p) => Claim::EndsAt(*p),
        Step::CloseTo => Claim::Closes,
        Step::Circle { centre, radius } => Claim::Carrier(*centre, *radius),
        Step::CircleSplit { centre, radius, .. } => Claim::Carrier(*centre, *radius),
        Step::Ellipse {
            centre, along, a, ..
        } => Claim::Ellipse(*centre, *along, *a),
        Step::Rectangle {
            centre,
            width,
            height,
        } => Claim::Rectangle(*centre, *width, *height),
        Step::FilletArc { .. }
        | Step::ArcFillet { .. }
        | Step::ArcFilletArc { .. }
        | Step::FilletOne(_) => Claim::Unread,
    }
}

/// Whether `step` opens a fillet, whose resolution the record holds a
/// decision for.
fn opens_a_fillet(step: &Step<f64>) -> bool {
    matches!(
        step,
        Step::Fillet { .. }
            | Step::FilletArc { .. }
            | Step::ArcFillet { .. }
            | Step::ArcFilletArc { .. }
            | Step::FilletOne(_)
    )
}

/// How many steps of each shape one walk reached, so a row can refuse
/// to pass on a corpus that stopped containing the cases it is about.
#[derive(Default, Debug)]
struct Tally {
    seeds: usize,
    binds: usize,
    rounds: usize,
    ends_at: usize,
    closes: usize,
    straight: usize,
    carrier: usize,
    unread: usize,
    /// Steps credited with TWO OR MORE segments — a fillet's run in
    /// and its arc, the `k != 1` case.
    multi: usize,
    /// Steps credited with at least one ARC segment.
    arcs: usize,
}

/// **Every step the door answered is answered with the segments its own
/// authored geometry describes.**
fn assert_attribution(
    r: &Records,
    li: usize,
    per_step: &[Vec<CanonicalSegment>],
    what: &str,
    tally: &mut Tally,
) {
    let steps = &r.steps[li];
    let verts = &r.verts[li];
    let seg = |e: &CanonicalSegment| r.prog(li, e);
    let n = verts.len();
    let near = |a: Point2<f64>, b: Point2<f64>| (a - b).norm_squared() <= 1e-18;
    for (j, step) in steps.iter().enumerate() {
        let edges = &per_step[j];
        let arrives = |edges: &[CanonicalSegment]| {
            let e = edges.last().unwrap_or_else(|| {
                panic!(
                    "{what} step {j} ({:?}) names where it ends, so it produced \
                     a segment; the door credited it with none",
                    step.verb()
                )
            });
            verts[(seg(e) + 1) % n].0
        };
        match claim(step) {
            Claim::Seeds(p) => {
                tally.seeds += 1;
                assert!(
                    edges.is_empty(),
                    "{what} step {j} is the entry verb and lays down no segment, \
                     but the door credited it with {edges:?}"
                );
                assert!(
                    near(verts[0].0, p),
                    "{what} step {j} authored the chain's start at {p:?}; vertex 0 \
                     is at {:?} — the record's first boundary is not the entry's",
                    verts[0].0
                );
            }
            Claim::Binds => {
                tally.binds += 1;
                assert!(
                    edges.is_empty(),
                    "{what} step {j} ({:?}) binds tip state and owns nothing, but \
                     the door credited it with {edges:?}",
                    step.verb()
                );
            }
            Claim::Rounds => {
                tally.rounds += 1;
                // The record holds one fillet decision per fillet, in
                // program order: one corner is open at a time.
                let fillet = steps[..j].iter().filter(|s| opens_a_fillet(s)).count();
                let fit_in = r.structure.replay[li].fillets[fillet].fit_in;
                let shapes: Vec<bool> = edges.iter().map(|e| verts[seg(e)].1).collect();
                assert!(
                    match shapes[..] {
                        [false, true] => true,
                        // A run in at a `Zero` fit is not drawn, except
                        // where it trails a bound arrival.
                        [true] => fit_in != geom_core::Sign::Positive,
                        _ => false,
                    },
                    "{what} step {j} is a fillet whose run in fits {fit_in:?}: it owns its \
                     arc, after the straight run into it where that fits; the door credited \
                     it with {edges:?}, arcs {shapes:?}"
                );
            }
            Claim::EndsAt(p) => {
                tally.ends_at += 1;
                let end = arrives(edges);
                assert!(
                    near(end, p),
                    "{what} step {j} authored an arrival at {p:?}; the last segment \
                     the door gave it ({edges:?}) ends at {end:?} instead"
                );
            }
            Claim::EndsWhere(axis, at) => {
                tally.ends_at += 1;
                let end = arrives(edges);
                let got = match axis {
                    profile::CoordinateAxis::X => end.x,
                    profile::CoordinateAxis::Y => end.y,
                };
                assert!(
                    (got - at).abs() < 1e-9,
                    "{what} step {j} authored an arrival at {axis} = {at}; the last segment \
                     the door gave it ({edges:?}) ends at {end:?} instead"
                );
            }
            Claim::Closes => {
                tally.closes += 1;
                let end = arrives(edges);
                assert!(
                    near(end, verts[0].0),
                    "{what} step {j} targets Start, so its last segment arrives at \
                     vertex 0 ({:?}); the door gave it {edges:?}, ending at {end:?}",
                    verts[0].0
                );
            }
            Claim::Straight(want) => {
                tally.straight += 1;
                assert_eq!(
                    edges.len(),
                    1,
                    "{what} step {j} is a `line` of one straight leg; the door gave \
                     it {edges:?}"
                );
                let s = seg(&edges[0]);
                assert!(
                    !verts[s].1,
                    "{what} step {j} is a `line`, so the segment it produced is \
                     stored straight"
                );
                let got = (verts[(s + 1) % n].0 - verts[s].0).norm_squared();
                assert!(
                    (got - want * want).abs() <= 1e-9,
                    "{what} step {j} authored a leg of length {want}; the segment the \
                     door gave it is {} long",
                    got.sqrt()
                );
            }
            Claim::Carrier(centre, radius) => {
                tally.carrier += 1;
                assert_eq!(j, 0, "{what}: a carrier form authors one step, numbered 0");
                assert_eq!(
                    edges.len(),
                    n,
                    "{what}: the carrier's one step produced the whole loop"
                );
                for e in edges {
                    let v = verts[seg(e)].0;
                    let d = (v - centre).norm_squared();
                    assert!(
                        (d - radius * radius).abs() <= 1e-9,
                        "{what}: the carrier authored radius {radius} about {centre:?}, \
                         and segment {} leaves {v:?}, which is not on it",
                        e.segment
                    );
                }
            }
            Claim::Ellipse(centre, along, a) => {
                tally.carrier += 1;
                assert_eq!(
                    (j, edges.len(), n),
                    (0, 1, 1),
                    "{what}: one step, one segment"
                );
                let want = centre + along * (a / along.norm());
                let v = verts[seg(&edges[0])].0;
                assert!(
                    v.distance(want) <= 1e-9,
                    "{what}: the ellipse starts at {want:?}, not {v:?}"
                );
            }
            Claim::Rectangle(centre, width, height) => {
                tally.carrier += 1;
                assert_eq!(j, 0, "{what}: a rectangle authors one step, numbered 0");
                assert_eq!(
                    (edges.len(), n),
                    (4, 4),
                    "{what}: the rectangle's one step produced the whole loop"
                );
                for e in edges {
                    let v = verts[seg(e)].0;
                    let off = v - centre;
                    assert!(
                        (off.x.abs() - width / 2.0).abs() <= 1e-9
                            && (off.y.abs() - height / 2.0).abs() <= 1e-9,
                        "{what}: the rectangle authored {width} by {height} about {centre:?}, \
                         and segment {} leaves {v:?}, which is no corner of it",
                        e.segment
                    );
                }
            }
            Claim::Unread => tally.unread += 1,
        }
        if edges.len() >= 2 {
            tally.multi += 1;
        }
        if edges.iter().any(|e| verts[seg(e)].1) {
            tally.arcs += 1;
        }
    }
}

/// **Every authored step of every corpus profile is answered with the
/// segments its own arguments describe.**
///
/// This is the row a shifted ATTRIBUTION reds on, and it is the only
/// one: §1's partition and §2's walls both hold under a door that
/// credits every step with its neighbour's segments. The reading is
/// each step's own authored geometry — the point a `line_to` names, the
/// length a `line` names, the circle a carrier form names — never the
/// span the record carries or the door's own arithmetic.
///
/// The tally at the end is what makes "every step kind" a claim rather
/// than a hope: the corpus must still contain an entry verb, a
/// state-binding verb, an arrival at an authored point, a close, a
/// length-authored leg, a carrier form, a step credited with several
/// segments, and a step credited with an arc.
#[test]
fn every_corpus_step_is_answered_against_its_own_authored_geometry() {
    let mut tally = Tally::default();
    for d in corpus::documents() {
        let ev = run(&d.doc);
        for &id in &ev.order {
            let Some(Node::Profile(program)) = d.doc.node(id) else {
                continue;
            };
            let Some(value) = ev.value(id) else { continue };
            let ValuePayload::Profile(_) = &value.payload else {
                continue;
            };
            let r = records(&d.doc, program);
            for li in 0..r.verts.len() {
                let per_step = edges_by_step(
                    program,
                    &r.structure,
                    &r.written,
                    li as u32,
                    r.steps[li].len(),
                    d.name,
                );
                assert_attribution(&r, li, &per_step, d.name, &mut tally);
            }
        }
    }
    for (what, got) in [
        ("an entry verb", tally.seeds),
        ("a state-binding verb", tally.binds),
        ("a fillet", tally.rounds),
        ("an arrival at an authored point", tally.ends_at),
        ("a close", tally.closes),
        ("a length-authored leg", tally.straight),
        ("a carrier form", tally.carrier),
        ("a step credited with several segments", tally.multi),
        ("a step credited with an arc", tally.arcs),
    ] {
        assert!(
            got > 0,
            "the corpus walk reached no {what}, so this row is not the check it \
             says it is: {tally:?}"
        );
    }
}

/// **A `line_to(p)` step is answered with the one segment that ends at
/// `p`** — bit for bit, on a fixture small enough to name every step.
///
/// The corpus row above reads the same property over everything; this
/// one pins it exactly, because a straight leg stores its target
/// VERBATIM and so the arrival is not merely near `p`, it IS `p`.
/// Adopted from the `stepmap-rv` review probe.
#[test]
fn a_line_to_step_is_answered_with_the_segment_that_ends_where_it_says() {
    let (doc, profile, _) = prism(
        "step-segments-attribution",
        vec![(0.0, 0.0), (2.0, 0.0), (2.0, 1.0), (0.0, 1.0)],
    );
    let ev = run(&doc);
    let Some(Node::Profile(program)) = doc.node(profile) else {
        panic!("the profile node is a program");
    };
    let ValuePayload::Profile(_) = &ev.value(profile).expect("evaluates").payload else {
        panic!("carries a profile");
    };
    let r = records(&doc, program);
    let n = r.verts[0].len();
    let mut checked = 0_usize;
    for (j, step) in r.steps[0].iter().enumerate() {
        let Step::LineTo(Target::Point(p)) = step else {
            continue;
        };
        let edges = program
            .profile_edges_of(&r.structure, &r.written, 0, j as u32)
            .expect("the door answers");
        assert_eq!(
            edges.len(),
            1,
            "step {j} is a plain line_to: it produced exactly one segment, \
             the door gave it {edges:?}"
        );
        let s = r.prog(0, &edges[0]);
        let end = r.verts[0][(s + 1) % n].0;
        assert_eq!(
            (end.x.to_bits(), end.y.to_bits()),
            (p.x.to_bits(), p.y.to_bits()),
            "step {j} authored line_to({p:?}); the segment it was given \
             ({s}) ends at {end:?} instead"
        );
        checked += 1;
    }
    assert!(checked >= 2, "the walk reached {checked} line_to steps");
}

// ------------------------------------------------------------------
// 4. The refusals
// ------------------------------------------------------------------

/// **The door reads the kernel's records through the written address
/// map.** One written loop is drawn as two kernel loops, an outer
/// pentagon and a quadrilateral hole, and its first three steps are
/// drawn again in each: kernel steps 3..6 of the pentagon draw written
/// steps 0..2. A written step is answered with every segment a kernel
/// step drawing it drew, in both kernel loops; a door that read a
/// written step as a kernel one would answer written step 0 with the
/// entry's empty span in one loop. The two kernel loops differ in
/// length, so a door reading kernel loop 1's records at its written
/// loop's index reads the pentagon's six-step record against a
/// five-step map and refuses.
#[test]
fn a_written_step_is_answered_with_every_kernel_step_the_map_says_drew_it() {
    let origin = ([0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]);
    let (kdoc, kernel) = on_frame(
        ProfileDoc::empty_derived("written-map-kernel", tol()),
        origin.0,
        origin.1,
        origin.2,
        vec![
            vec![(0.0, 0.0), (6.0, 0.0), (8.0, 4.0), (3.0, 7.0), (-2.0, 4.0)],
            vec![(2.0, 2.0), (4.0, 2.0), (4.0, 4.0), (2.0, 4.0)],
        ],
    );
    let Some(Node::Profile(kernel)) = kdoc.node(kernel) else {
        panic!("the kernel's profile node is a program");
    };
    let r = records(&kdoc, kernel);
    // Each kernel loop is `start`, its legs and the closing leg, kernel
    // step `i ≥ 1` drawing kernel segment `i − 1`.
    for (k, n) in [(0, 6), (1, 5)] {
        let spans: Vec<(usize, usize)> = (r.structure.replay[k].spans())
            .expect("each step's pieces lie together")
            .iter()
            .map(|s| (s.start(), s.end()))
            .collect();
        let want: Vec<(usize, usize)> = (0..n).map(|i| (i.max(1) - 1, i)).collect();
        assert_eq!(
            spans, want,
            "kernel loop {k} is the {n}-step polygon the map below is written over"
        );
    }
    // The written program: one loop of four steps (a triangle's `start`,
    // two legs and the closing leg).
    let (wdoc, written) = on_frame(
        ProfileDoc::empty_derived("written-map-written", tol()),
        origin.0,
        origin.1,
        origin.2,
        vec![vec![(0.0, 0.0), (1.0, 0.0), (0.0, 1.0)]],
    );
    let Some(Node::Profile(written)) = wdoc.node(written) else {
        panic!("the written profile node is a program");
    };
    let map = WrittenAt::new(
        vec![4],
        vec![
            (0, Vec::new(), vec![0, 1, 2, 0, 1, 2]),
            (0, Vec::new(), vec![0, 1, 2, 0, 1]),
        ],
    )
    .expect("every kernel step names one of the written loop's four steps");
    // Per written step, the (kernel loop, kernel segment) pairs it drew.
    let answered = |step: u32| -> BTreeSet<(usize, usize)> {
        written
            .profile_edges_of(&r.structure, &map, 0, step)
            .unwrap_or_else(|e| panic!("written step {step}: {e}"))
            .iter()
            .map(|e| {
                let k = (0..2)
                    .find(|&k| r.canonical_loop[k] == e.loop_index)
                    .unwrap_or_else(|| panic!("{e:?} names a canonical loop no kernel loop is"));
                (k, r.prog(k, e))
            })
            .collect()
    };
    for (step, want) in [
        (0, vec![(0, 2), (1, 2)]),
        (1, vec![(0, 0), (0, 3), (1, 0), (1, 3)]),
        (2, vec![(0, 1), (0, 4), (1, 1)]),
        // The closing leg: a step of the written loop no kernel step
        // draws, under a map made for this program.
        (3, vec![]),
    ] {
        assert_eq!(
            answered(step),
            want.into_iter().collect::<BTreeSet<_>>(),
            "written step {step} is answered with the segments of every kernel step drawing it"
        );
    }
    assert_eq!(
        written.profile_edges_of(&r.structure, &map, 0, 4),
        Err(StepSegmentsError::NoSuchStep { steps: 4 }),
        "a step past the written loop is refused at the written loop's length"
    );
}

/// **A record and its map from another program refuse**, though they
/// agree with each other: the map counts the written loop's steps, and
/// the program authors a different count. A record carried over an
/// edit that added a step is the case; answering it would name
/// segments of the program before the edit.
#[test]
fn a_record_and_map_of_another_program_refuse_together() {
    let origin = ([0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]);
    let (before, square) = on_frame(
        ProfileDoc::empty_derived("stale-map-before", tol()),
        origin.0,
        origin.1,
        origin.2,
        vec![vec![(0.0, 0.0), (2.0, 0.0), (2.0, 2.0), (0.0, 2.0)]],
    );
    let Some(Node::Profile(square)) = before.node(square) else {
        panic!("the profile node is a program");
    };
    let stale = records(&before, square);
    let (after, pentagon) = on_frame(
        ProfileDoc::empty_derived("stale-map-after", tol()),
        origin.0,
        origin.1,
        origin.2,
        vec![vec![
            (0.0, 0.0),
            (2.0, 0.0),
            (3.0, 1.0),
            (2.0, 2.0),
            (0.0, 2.0),
        ]],
    );
    let Some(Node::Profile(pentagon)) = after.node(pentagon) else {
        panic!("the profile node is a program");
    };
    let want = Err(StepSegmentsError::RecordShape {
        loop_: 0,
        authored: 6,
        recorded: 5,
    });
    assert_eq!(
        pentagon.profile_edges_of(&stale.structure, &stale.written, 0, 0),
        want.clone(),
        "the per-step door refuses the square's record and map for the pentagon"
    );
    assert_eq!(
        pentagon
            .segment_radii(&stale.structure, &stale.written, 0)
            .map(|v| v.len()),
        want.map(|_: Vec<CanonicalSegment>| 0),
        "and so does the per-edge door"
    );
}

/// **A structure record that orders no loops refuses typed.**
///
/// The anchor the door answers through is read off the record's own
/// canonicalization, which orders each hole after the loop just outside
/// it. A record that calls a loop a hole with no loop outside it orders
/// none; it is the caller's record,
/// not the evaluation's, so the door answers the caller rather than
/// panicking.
#[test]
fn a_record_whose_hole_has_no_loop_outside_it_refuses() {
    let (doc, profile, _) = prism(
        "step-segments-loop-order",
        vec![(0.0, 0.0), (2.0, 0.0), (2.0, 1.0), (0.0, 1.0)],
    );
    let ev = run(&doc);
    let Some(Node::Profile(program)) = doc.node(profile) else {
        panic!("the profile node is a program");
    };
    ev.value(profile).expect("evaluates");
    let r = records(&doc, program);
    let mut no_outer = r.structure.clone();
    no_outer.canonical.loops[0].inside = vec![0];
    assert_eq!(
        program.profile_edges_of(&no_outer, &r.written, 0, 0),
        Err(StepSegmentsError::LoopOrder { loop_index: 0 })
    );
    assert_eq!(
        program.segment_radii(&no_outer, &r.written, 0),
        Err(StepSegmentsError::LoopOrder { loop_index: 0 })
    );
}

/// **A record that does not reach this loop, a record of the wrong
/// shape, and a span that runs off the end of the loop each refuse
/// typed.**
///
/// The three are the arms that stand between a FOREIGN record and an
/// out-of-range `CanonicalSegment`. A consumer holds a structure and a
/// naming that it believes go with this program, and nothing in the
/// types says they do; `SpanOffTheLoop` in particular is the last guard
/// before the door mints refs for segments the loop does not have.
#[test]
fn a_record_that_is_not_this_programs_refuses_rather_than_naming_segments() {
    let (doc, profile, _) = prism(
        "step-segments-foreign-record",
        vec![(0.0, 0.0), (2.0, 0.0), (2.0, 1.0), (0.0, 1.0)],
    );
    let ev = run(&doc);
    let Some(Node::Profile(program)) = doc.node(profile) else {
        panic!("the profile node is a program");
    };
    let ValuePayload::Profile(_) = &ev.value(profile).expect("evaluates").payload else {
        panic!("carries a profile");
    };
    let r = records(&doc, program);
    let n = r.verts[0].len();

    // A record that reaches no loop at all.
    let empty = ProfileStructure {
        replay: Vec::new(),
        canonical: CanonicalStructure { loops: Vec::new() },
    };
    assert_eq!(
        program.profile_edges_of(&empty, &r.written, 0, 0),
        Err(StepSegmentsError::NoRecord { loop_: 0 })
    );

    // A record about a program with a different number of steps: every
    // step index would then be about somebody else's program.
    let authored = r.steps[0].len();
    let mut short = r.structure.clone();
    short.replay[0].step_count -= 1;
    assert_eq!(
        program.profile_edges_of(&short, &r.written, 0, 0),
        Err(StepSegmentsError::RecordShape {
            loop_: 0,
            authored,
            recorded: authored - 1,
        })
    );

    // A piece past the loop's last segment. The step count is left
    // alone, so the shape check passes and this is the arm that fires.
    let mut off = r.structure.clone();
    let last = off.replay[0].step_count - 1;
    off.replay[0].pieces.push(profile::Piece {
        step: last,
        role: profile::PieceRole::Leg,
    });
    assert_eq!(
        program.profile_edges_of(&off, &r.written, 0, last as u32),
        Err(StepSegmentsError::SpanOffTheLoop {
            step: last as u32,
            end: n + 1,
            segments: n,
        })
    );
}

// ------------------------------------------------------------------
// 5. The per-edge radius door
//
// `ProfileProgram::segment_radii` answers which radius each of a
// loop's edges is drawn at, from the replay's record of which segment
// each authored radius drew and through the permutation
// `profile_edges_of` checks. The rows here are about the PAIRING —
// that the expression handed back with a ref is the one the wall that
// ref names is drawn from — which §2 and §3 say nothing about,
// because neither reads a step's radius. The sharp case is the one
// the spans cannot answer: the step a radius is AUTHORED on is not
// the step its arc is credited to.
//
// Measured against the extruded solid: an answered ref's wall must be a
// CYLINDER at the answered expression's own radius, and every wall the
// door did not answer for must not be one. A door that paired the
// loop's first radius with every edge, or that answered in canonical
// indices, names a plane on the reversed and two-arc fixtures and reds
// here without any index arithmetic being re-done.
// ------------------------------------------------------------------

/// A chain of straight-then-arc legs, closed back to its start, on the
/// xy plane and extruded 1 unit. Answers the authored radius
/// expressions alongside, in program-step order.
///
/// `side` is what makes a fixture's winding: `Left` turns the chain
/// counterclockwise and canonicalization leaves it alone, `Right` turns
/// it clockwise and canonicalization reverses it. `radii` is one
/// quarter-turn arc apiece, each after a straight leg.
fn arc_prism(
    id: &str,
    side: profile::ArcSide,
    radii: &[f64],
) -> (ProfileDoc, RecipeNodeId, RecipeNodeId, Vec<Formula>) {
    let mut exprs = Vec::new();
    let mut steps = vec![
        ProgramStep::Start([len(0.0), len(0.0)].into()),
        ProgramStep::Toward {
            dx: fixture::scl(1.0),
            dy: fixture::scl(0.0),
        },
    ];
    for (i, &r) in radii.iter().enumerate() {
        if i > 0 {
            steps.push(ProgramStep::Tangent);
        }
        steps.push(ProgramStep::Line(len(if i == 0 { 4.0 } else { 2.0 })));
        steps.push(ProgramStep::Tangent);
        let expr = len(r);
        exprs.push(expr.clone());
        steps.push(ProgramStep::ArcTo(ProgramArcData::Sweep {
            r: expr,
            side,
            angle: fixture::ang(core::f64::consts::FRAC_PI_2),
        }));
    }
    steps.push(ProgramStep::LineTo(ProgramTarget::Start));
    let doc = ProfileDoc::empty_derived(id, tol());
    let (doc, profile) = insert(
        doc,
        Node::Profile(ProfileProgram {
            loops: vec![LoopProgram::Chain(steps).into()],
            ids: Vec::new(),
            on: None,
        }),
    );
    let (doc, ext) = insert(
        doc,
        Node::Extrude {
            profile: profile.into(),
            distance: len(1.0),
            slide: editor_core::straight(),
        },
    );
    (doc, profile, ext, exprs)
}

/// The radius the wall named by `e` stores, `None` where that wall is
/// not a cylinder at all.
fn wall_radius(
    ev: &Evaluation<f64>,
    ext: RecipeNodeId,
    pieces: &editor_core::ProfilePieces,
    e: CanonicalSegment,
) -> Option<f64> {
    let face = lateral(ev, ext, pieces, e)?;
    let ValuePayload::Body(body) = &ev.value(ext)?.payload else {
        return None;
    };
    match body.body().face_surface(face).ok()? {
        geom::Surface::Cylinder { radius, .. } => Some(radius.get()),
        _ => None,
    }
}

/// **Every edge the door answered for is an arc at the answered
/// radius, and every edge it did not answer for is not an arc's.**
///
/// The shared body of the chain rows. The answer is checked to hold one
/// pair per authored arc, each carrying that arc's own expression and
/// naming a cylindrical wall at that expression's radius; the walls
/// left over are checked not to be cylinders, which is the half that
/// catches a door answering too widely.
fn assert_arcs_are_answered(id: &str, side: profile::ArcSide, radii: &[f64], want_reversed: bool) {
    let (doc, profile, ext, exprs) = arc_prism(id, side, radii);
    let ev = run(&doc);
    let Some(Node::Profile(program)) = doc.node(profile) else {
        panic!("{id}: the profile node is a program");
    };
    let ValuePayload::Profile(pv) = &ev.value(profile).expect("evaluates").payload else {
        panic!("{id}: the profile node carries a profile");
    };
    let r = records(&doc, program);
    assert_eq!(
        r.structure.canonical.loops[0].reversed,
        want_reversed,
        "{id}: the fixture is written to be the {} case",
        if want_reversed {
            "reversed"
        } else {
            "identity"
        }
    );
    let answer = program
        .segment_radii(&r.structure, &r.written, 0)
        .unwrap_or_else(|e| panic!("{id}: the door answers: {e}"));
    assert_eq!(
        answer.len(),
        radii.len(),
        "{id}: one arc step, one answer — got {answer:?}"
    );
    let mut answered = BTreeSet::new();
    for (k, ((e, expr), want)) in answer.iter().zip(&exprs).enumerate() {
        assert_eq!(
            written(&doc, **expr),
            *want,
            "{id}: the edges are answered in program-step order, so pair {k} carries \
             arc {k}'s own expression"
        );
        let got = wall_radius(&ev, ext, &pv.pieces, *e).unwrap_or_else(|| {
            panic!("{id}: {e:?} names no cylindrical wall, so it is not an arc's edge")
        });
        assert!(
            (got - radii[k]).abs() < 1e-9,
            "{id}: {e:?} was paired with the radius {} and its wall stores {got}",
            radii[k]
        );
        answered.insert(e.segment);
    }
    let n = r.verts[0].len();
    for segment in 0..n as u32 {
        if answered.contains(&segment) {
            continue;
        }
        let e = CanonicalSegment {
            loop_index: 0,
            segment,
        };
        assert_eq!(
            wall_radius(&ev, ext, &pv.pieces, e),
            None,
            "{id}: {e:?} was answered for by nobody, so its wall must not be an arc's"
        );
    }
}

/// **Two arcs of one chain are answered with two different radii, each
/// on the edge its own step drew.**
///
/// The mutant this reds is a door that hands every edge the loop's
/// FIRST radius — the shape the carrier forms' one-radius-per-loop rule
/// invites. It reds twice over: the second pair carries the wrong
/// expression, and the wall it names stores the wrong radius.
#[test]
fn each_arc_step_is_answered_with_the_edge_it_drew() {
    assert_arcs_are_answered(
        "segment-radii-two-arcs",
        profile::ArcSide::Left,
        &[1.0, 0.25],
        false,
    );
}

/// **The answer is in PROGRAM indices, on a loop canonicalization
/// REVERSED.**
///
/// Authored clockwise, so canonicalization reverses the chain to reach
/// the outer role's winding and canonical segment `k` is a different
/// segment from program segment `k`. A door that answered in canonical
/// indices — or a consumer that paired the program's radii with
/// canonical positions — names the wrong wall here and reds, while
/// every identity-permutation row above still passes.
#[test]
fn a_reversed_chains_arcs_are_answered_in_program_indices() {
    assert_arcs_are_answered(
        "segment-radii-reversed",
        profile::ArcSide::Right,
        &[1.0, 0.25],
        true,
    );
}

/// **A carrier loop answers its one radius on EVERY edge**, which is
/// what makes one door serve both loop shapes.
///
/// `circle_split` at n = 3 is the fixture, because a plain `circle`'s
/// two segments cannot tell "every edge" from "the first two". The
/// carrier form's single step replays to the whole loop, so the answer
/// is that step's radius repeated — not one pair, which is what a door
/// that treated every loop as a chain would give.
#[test]
fn a_carrier_loop_is_answered_at_every_edge() {
    let doc = ProfileDoc::empty_derived("segment-radii-carrier", tol());
    let radius = len(0.5);
    let (doc, profile) = insert(
        doc,
        Node::Profile(ProfileProgram {
            loops: vec![
                LoopProgram::CircleSplit {
                    centre: [len(0.0), len(0.0)].into(),
                    radius: radius.clone(),
                    n: 3,
                    phase: fixture::ang(0.3),
                }
                .into(),
            ],
            ids: Vec::new(),
            on: None,
        }),
    );
    let ev = run(&doc);
    let Some(Node::Profile(program)) = doc.node(profile) else {
        panic!("the profile node is a program");
    };
    let ValuePayload::Profile(_) = &ev.value(profile).expect("evaluates").payload else {
        panic!("carries a profile");
    };
    let r = records(&doc, program);
    let answer = program
        .segment_radii(&r.structure, &r.written, 0)
        .expect("the door answers");
    let segments: Vec<u32> = answer.iter().map(|(e, _)| e.segment).collect();
    assert_eq!(
        segments,
        vec![0, 1, 2],
        "a split carrier's every edge is drawn at the loop's one radius"
    );
    for (_, expr) in &answer {
        assert_eq!(
            written(&doc, **expr),
            radius,
            "every edge carries the loop's own expression"
        );
    }
}

/// **A step carrying more than one radius answers EACH of them**, in
/// its own argument order, and a straight step answers nothing.
///
/// Read off the program alone, because that is where the rule lives:
/// `arc_fillet_arc` authors three radii — the incoming spec's, the
/// fillet's, the arrival spec's — and every one of them is a spelling
/// this program can lower onto a wall, so every one of them must reach
/// the content key. WHICH segment each drew is not a question the
/// program can answer and is not asked here; that is the replay's
/// emission record, read by [`ProfileProgram::segment_radii`].
///
/// The program is never replayed here, so the fused step's arguments
/// need not be a geometry that closes: what is under test is which
/// arguments the enumeration calls radii.
#[test]
fn a_step_with_several_radii_answers_each_of_them() {
    let spec = || ProgramArcData::Radius {
        r: len(1.0),
        side: profile::ArcSide::Left,
    };
    let fillet = len(0.5);
    let fused = LoopProgram::Chain(vec![
        ProgramStep::Start([len(0.0), len(0.0)].into()),
        ProgramStep::Line(len(1.0)),
        ProgramStep::ArcFilletArc {
            spec: spec(),
            radius: fillet.clone(),
            spec2: spec(),
        },
    ]);
    let answer = fused.step_radii();
    assert_eq!(
        answer.len(),
        3,
        "three radius arguments, three answers — got {answer:?}"
    );
    assert!(
        answer.iter().all(|(step, _)| *step == 2),
        "all three are the fused step's, and the straight leg beside it has none: \
         {answer:?}"
    );
    assert_eq!(
        *answer[1].1, fillet,
        "in the step's own argument order: incoming spec, fillet, arrival spec"
    );
    let one = LoopProgram::Chain(vec![ProgramStep::ArcTo(spec())]);
    assert_eq!(
        one.step_radii().len(),
        1,
        "the same spec ALONE carries exactly one radius and is answered, or the row \
         above is passing because the shape was never reached"
    );
}

/// Which authored step of loop 0 OWNS the canonical segment `edge`: the
/// step its piece names.
fn owner_of(r: &Records, edge: &CanonicalSegment) -> usize {
    r.structure.replay[0].pieces[r.prog(0, edge)].step
}

/// The span of loop 0's segments step `step` owns.
fn span(r: &Records, step: usize) -> profile::StepSpan {
    r.structure.replay[0]
        .spans()
        .expect("each step's pieces lie together")[step]
}

/// **A `fillet(r)`'s radius reaches the wall its arc drew**, though
/// the step that resolves its corner fills it.
///
/// `fillet` holds the radius and owns its run in and its arc, which
/// the ARRIVAL step fills. Its span holds both, so the pairing cannot
/// come from the span alone, and it does not: the replay records which
/// segment each authored radius drew, and the door reads that. The row
/// measures the answer against the extruded solid — the answered
/// edge's wall is a cylinder at the authored radius — so a door
/// answering the run in, or shifting the segment by one, names a plane
/// here and reds.
#[test]
fn a_fillets_radius_reaches_its_arcs_wall() {
    let radius = len(0.5);
    let filleted = LoopProgram::Chain(vec![
        ProgramStep::Start(len2([0.0, 0.0]).into()),
        ProgramStep::LineTo(ProgramTarget::Point(len2([3.0, 0.0]).into())),
        ProgramStep::LineTo(ProgramTarget::Point(len2([3.0, 1.0]).into())),
        ProgramStep::Toward {
            dx: fixture::scl(-1.0),
            dy: fixture::scl(0.0),
        },
        ProgramStep::Fillet(radius.clone()),
        ProgramStep::Toward {
            dx: fixture::scl(0.0),
            dy: fixture::scl(1.0),
        },
        ProgramStep::FarEndTo(len2([1.0, 3.0]).into()),
        ProgramStep::LineTo(ProgramTarget::Point(len2([0.0, 3.0]).into())),
        ProgramStep::LineTo(ProgramTarget::Start),
    ]);
    assert_eq!(
        filleted.step_radii(),
        vec![(4, &radius)],
        "the program answers the fillet's radius at the step that holds it"
    );
    let doc = ProfileDoc::empty_derived("segment-radii-fillet", tol());
    let (doc, profile) = insert(
        doc,
        Node::Profile(ProfileProgram {
            loops: vec![filleted.into()],
            ids: Vec::new(),
            on: None,
        }),
    );
    let (doc, ext) = insert(
        doc,
        Node::Extrude {
            profile: profile.into(),
            distance: len(1.0),
            slide: editor_core::straight(),
        },
    );
    let ev = run(&doc);
    let Some(Node::Profile(program)) = doc.node(profile) else {
        panic!("the profile node is a program");
    };
    let ValuePayload::Profile(pv) = &ev.value(profile).expect("evaluates").payload else {
        panic!("carries a profile");
    };
    let r = records(&doc, program);
    assert_eq!(
        span(&r, 4).len(),
        2,
        "the fixture's fillet owns its run in and its arc: {}",
        span(&r, 4)
    );
    assert!(
        span(&r, 6).len() == 1,
        "and the far-end arrival that fills them owns only its own leg: {}",
        span(&r, 6)
    );
    let answer = program
        .segment_radii(&r.structure, &r.written, 0)
        .expect("the door answers");
    let [(edge, expr)] = answer[..] else {
        panic!("one radius, one arc, one pair — got {answer:?}");
    };
    assert_eq!(
        written(&doc, *expr),
        radius,
        "the pair carries the fillet's own spelling"
    );
    assert_eq!(
        owner_of(&r, &edge),
        4,
        "the arc it names is the fillet's own piece"
    );
    let got = wall_radius(&ev, ext, &pv.pieces, edge)
        .unwrap_or_else(|| panic!("{edge:?} names no cylindrical wall, so it is not the arc's"));
    assert!(
        (got - 0.5).abs() < 1e-9,
        "and that wall is a cylinder at the authored radius, not {got}"
    );
    let attached: Vec<editor_core::Formula> = pv.edge_radii[0]
        .iter()
        .flatten()
        .map(|v| written(&doc, *v))
        .collect();
    assert_eq!(
        attached,
        vec![radius.clone()],
        "the attach carries it too, on exactly one canonical segment"
    );
}

/// **A closed chain whose fillet arc is authored by the ARRIVAL
/// step** — the one shape of the finding nothing pinned.
///
/// `fillet_arc(r, spec)` owns the fillet arc AND the arrival spec's
/// arc, so its span is longer than one segment and the old "one
/// radius, one segment" rule dropped it. Here the arrival is a `Via`
/// close: the fillet arc is credited to the fused step and carries
/// `r`, and the `Via` arc carries nothing, because a through-point is
/// not a radius argument. The filed row could not author this shape
/// inside its budget — its attempts refused `NoCornerForFillet` — and
/// the geometry that meets is a straight incoming ray east off the
/// chain's corner closing onto the circle about the origin through
/// (√2, √2).
#[test]
fn an_arrival_steps_fillet_arc_is_answered_and_its_via_arc_is_not() {
    let h = 2.0_f64.sqrt();
    let radius = len(0.5);
    let chain = LoopProgram::Chain(vec![
        ProgramStep::Start(len2([0.0, 2.0]).into()),
        ProgramStep::LineTo(ProgramTarget::Point(len2([0.0, 0.0]).into())),
        ProgramStep::Toward {
            dx: fixture::scl(2.0),
            dy: fixture::scl(0.0),
        },
        ProgramStep::FilletArc {
            radius: radius.clone(),
            spec: ProgramArcData::Via {
                q: len2([h, h]).into(),
                target: ProgramTarget::Start,
            },
        },
        ProgramStep::Toward {
            dx: fixture::scl(-1.0),
            dy: fixture::scl(0.0),
        },
    ]);
    assert_eq!(
        chain.step_radii(),
        vec![(3, &radius)],
        "the arrival step holds one radius: its own fillet's, the Via spec carrying \
         a through-point instead"
    );
    let doc = ProfileDoc::empty_derived("segment-radii-via-arrival", tol());
    let (doc, profile) = insert(
        doc,
        Node::Profile(ProfileProgram {
            loops: vec![chain.into()],
            ids: Vec::new(),
            on: None,
        }),
    );
    let (doc, ext) = insert(
        doc,
        Node::Extrude {
            profile: profile.into(),
            distance: len(1.0),
            slide: editor_core::straight(),
        },
    );
    let ev = run(&doc);
    let Some(Node::Profile(program)) = doc.node(profile) else {
        panic!("the profile node is a program");
    };
    let ValuePayload::Profile(pv) = &ev.value(profile).expect("evaluates").payload else {
        panic!("carries a profile");
    };
    let r = records(&doc, program);
    let answer = program
        .segment_radii(&r.structure, &r.written, 0)
        .expect("the door answers");
    let [(edge, expr)] = answer[..] else {
        panic!("one of the step's two arcs was drawn by a radius — got {answer:?}");
    };
    assert_eq!(written(&doc, *expr), radius);
    let owner = owner_of(&r, &edge);
    assert!(
        owner == 3 && span(&r, owner).len() > 1,
        "the fused step 3 owns the fillet arc AND the Via arc — telling those two \
         apart is what this row is about, and step {owner} owns {}",
        span(&r, owner)
    );
    let got = wall_radius(&ev, ext, &pv.pieces, edge)
        .unwrap_or_else(|| panic!("{edge:?} names no cylindrical wall"));
    assert!(
        (got - 0.5).abs() < 1e-9,
        "the answered edge is the FILLET arc's wall, at its own radius, not {got}"
    );
    // The Via arc is a cylinder too — at the carrier's radius, which
    // no argument of this program spells — so a door answering the
    // step's whole span would stamp it with the fillet's radius.
    let others: Vec<u32> = (0..r.verts[0].len() as u32)
        .filter(|s| *s != edge.segment)
        .filter(|s| {
            wall_radius(
                &ev,
                ext,
                &pv.pieces,
                CanonicalSegment {
                    loop_index: 0,
                    segment: *s,
                },
            )
            .is_some()
        })
        .collect();
    assert_eq!(
        others.len(),
        1,
        "the Via arc is the loop's other cylindrical wall: {others:?}"
    );
    assert_eq!(
        pv.edge_radii[0].iter().flatten().count(),
        1,
        "and nothing is attached to it: {:?}",
        pv.edge_radii[0]
    );
}

/// **The per-edge door's refusals are the map's own**, unaltered.
///
/// It composes [`ProfileProgram::profile_edges_of`] and adds no
/// question of its own, so it owes no refusal of its own either: a loop
/// this program does not have, and a record that does not describe it,
/// come back exactly as the map states them. The row pins that the
/// composition does not swallow one into an EMPTY answer, which is the
/// failure that would leave a caller attaching nothing and calling it a
/// profile with no radii.
#[test]
fn the_per_edge_door_refuses_where_the_map_does() {
    let (doc, profile, _, _) = arc_prism("segment-radii-refusal", profile::ArcSide::Left, &[1.0]);
    let ev = run(&doc);
    let Some(Node::Profile(program)) = doc.node(profile) else {
        panic!("the profile node is a program");
    };
    let ValuePayload::Profile(_) = &ev.value(profile).expect("evaluates").payload else {
        panic!("carries a profile");
    };
    let r = records(&doc, program);
    assert_eq!(
        program.segment_radii(&r.structure, &r.written, 1),
        Err(StepSegmentsError::NoSuchLoop { loops: 1 })
    );
    let empty = ProfileStructure {
        replay: Vec::new(),
        canonical: CanonicalStructure { loops: Vec::new() },
    };
    assert_eq!(
        program.segment_radii(&empty, &r.written, 0),
        Err(StepSegmentsError::NoRecord { loop_: 0 })
    );
    let mut short = r.structure.clone();
    let authored = short.replay[0].step_count;
    short.replay[0].step_count -= 1;
    assert_eq!(
        program.segment_radii(&short, &r.written, 0),
        Err(StepSegmentsError::RecordShape {
            loop_: 0,
            authored,
            recorded: authored - 1,
        })
    );
}

/// **A radius emission that does not describe this program refuses
/// typed**, in the three ways it can be wrong, and the sentence each
/// refusal writes is read once here.
///
/// The record arrives as a second argument, so nothing in the types
/// says it belongs to this program. An emission crediting a segment
/// the loop does not have would mint an out-of-range
/// [`CanonicalSegment`]; one crediting an argument the step it names
/// does not hold — a different role — would pair an edge with
/// somebody else's expression, and one crediting a step past the steps
/// the record holds has no written step to read an argument at. Each
/// refuses where it is read, and none guesses.
///
/// The RENDERING is compared whole rather than by substrings,
/// because the way this sentence went wrong was a duplicated word:
/// every radius role's label already ends in "radius"
/// (`StepArg::label`), so a template appending one of its own said
/// "carrier radius radius" and every substring a census could name
/// was still in it.
#[test]
fn a_radius_emission_that_is_not_this_programs_refuses_typed() {
    let (doc, profile, _, _) =
        arc_prism("segment-radii-bad-emission", profile::ArcSide::Left, &[1.0]);
    let ev = run(&doc);
    let Some(Node::Profile(program)) = doc.node(profile) else {
        panic!("the profile node is a program");
    };
    let ValuePayload::Profile(_) = &ev.value(profile).expect("evaluates").payload else {
        panic!("carries a profile");
    };
    let r = records(&doc, program);
    let n = r.verts[0].len();
    assert_eq!(
        r.structure.replay[0].radii.len(),
        1,
        "the fixture's one arc step recorded one emission"
    );

    // A segment the loop does not have.
    let mut off = r.structure.clone();
    off.replay[0].radii[0].segment = n;
    let step = off.replay[0].radii[0].step as u32;
    assert_eq!(
        program.segment_radii(&off, &r.written, 0),
        Err(StepSegmentsError::EmissionOffTheLoop {
            step,
            arg: editor_core::StepArg::CarrierRadius,
            segment: n,
            segments: n,
        }),
        "an emission names ONE segment, so it draws the emission arm and not the \
         span arm, whose payload would be a range the record never carried"
    );
    assert_eq!(
        program
            .segment_radii(&off, &r.written, 0)
            .expect_err("it refuses")
            .to_string(),
        format!(
            "the record says step {step}'s carrier radius drew segment {n} on a loop with {n} of them"
        )
    );

    // A role the step it names does not hold: the `Sweep` spec is an
    // incoming carrier, and no argument of that step is an ARRIVAL
    // spec's radius.
    let mut role = r.structure.clone();
    role.replay[0].radii[0].role = profile::RadiusRole::Carrier2;
    assert_eq!(
        program.segment_radii(&role, &r.written, 0),
        Err(StepSegmentsError::RadiusNotAnArgument {
            step,
            arg: editor_core::StepArg::CarrierRadius2,
        })
    );
    assert_eq!(
        program
            .segment_radii(&role, &r.written, 0)
            .expect_err("it refuses")
            .to_string(),
        format!(
            "the record says step {step}'s arrival carrier radius drew a segment, \
             and that step holds no such argument"
        )
    );

    // A step past the end of the record's steps, which no step drew,
    // so it has no written step to hold an argument at. The STEP-COUNT
    // guard cannot see it — the record's own step list is the right
    // length, and only the emission is wrong.
    let mut gone = r.structure.clone();
    let past = gone.replay[0].step_count;
    gone.replay[0].radii[0].step = past;
    assert_eq!(
        program.segment_radii(&gone, &r.written, 0),
        Err(StepSegmentsError::EmissionOffTheSteps {
            loop_: 0,
            step: past,
            steps: past,
        })
    );
}

/// A closed chain whose lexicographic-minimum vertex is NOT its
/// program start — the start a geometric canonical form would move it
/// to, and the one the authored-start form keeps; `side` reverses it
/// as well. `Right` mirrors the whole chain in y, so its arcs close the
/// same shape the `Left` ones do.
///
/// [`arc_prism`]'s chains all begin at their own minimum, so a door
/// that re-started a loop at its minimum could not be told apart from
/// one that kept the author's start on them. This one tells them
/// apart.
fn rotated_arc_prism(
    id: &str,
    side: profile::ArcSide,
) -> (ProfileDoc, RecipeNodeId, RecipeNodeId, Vec<Formula>) {
    let s = if matches!(side, profile::ArcSide::Left) {
        1.0
    } else {
        -1.0
    };
    let r1 = len(1.0);
    let r2 = len(0.25);
    let pt = |x: f64, y: f64| [len(x), len(y * s)];
    let steps = vec![
        ProgramStep::Start(pt(2.0, 2.0).into()),
        ProgramStep::Toward {
            dx: fixture::scl(1.0),
            dy: fixture::scl(0.0),
        },
        ProgramStep::Line(len(3.0)),
        ProgramStep::Tangent,
        ProgramStep::ArcTo(ProgramArcData::Sweep {
            r: r1.clone(),
            side,
            angle: fixture::ang(core::f64::consts::FRAC_PI_2),
        }),
        ProgramStep::Tangent,
        ProgramStep::Line(len(2.0)),
        ProgramStep::Tangent,
        ProgramStep::ArcTo(ProgramArcData::Sweep {
            r: r2.clone(),
            side,
            angle: fixture::ang(core::f64::consts::FRAC_PI_2),
        }),
        ProgramStep::LineTo(ProgramTarget::Point(pt(0.0, 5.0).into())),
        ProgramStep::LineTo(ProgramTarget::Point(pt(0.0, 0.0).into())),
        ProgramStep::LineTo(ProgramTarget::Point(pt(2.0, 0.0).into())),
        ProgramStep::LineTo(ProgramTarget::Start),
    ];
    let doc = ProfileDoc::empty_derived(id, tol());
    let (doc, profile) = insert(
        doc,
        Node::Profile(ProfileProgram {
            loops: vec![LoopProgram::Chain(steps).into()],
            ids: Vec::new(),
            on: None,
        }),
    );
    let (doc, ext) = insert(
        doc,
        Node::Extrude {
            profile: profile.into(),
            distance: len(1.0),
            slide: editor_core::straight(),
        },
    );
    (doc, profile, ext, vec![r1, r2])
}

/// The shared body of the any-corner rows: the door's answer AND the
/// attach's own list are both read against the geometry, on a loop
/// authored from a corner that is not its lexicographic minimum.
///
/// Two claims, because the start can be lost at either end. The door
/// answers in canonical indices, checked by the wall each answered ref
/// names being a cylinder at the answered expression's radius. The
/// value's `edge_radii` is that answer laid out by CANONICAL position,
/// checked position by position against the wall canonical segment `j`
/// swept: a consumer that re-started the loop at a geometric vertex
/// names a different wall here.
fn assert_rotated_arcs_are_answered(id: &str, side: profile::ArcSide, want_reversed: bool) {
    let (doc, profile, ext, exprs) = rotated_arc_prism(id, side);
    let ev = run(&doc);
    let Some(Node::Profile(program)) = doc.node(profile) else {
        panic!("{id}: the profile node is a program");
    };
    let ValuePayload::Profile(pv) = &ev.value(profile).expect("evaluates").payload else {
        panic!("{id}: carries a profile");
    };
    let r = records(&doc, program);
    let c = &r.structure.canonical.loops[0];
    assert_eq!(c.reversed, want_reversed, "{id}: the winding case");
    let answer = program
        .segment_radii(&r.structure, &r.written, 0)
        .unwrap_or_else(|e| panic!("{id}: the door answers: {e}"));
    assert_eq!(answer.len(), 2, "{id}: two arc steps, two answers");
    let radii = [1.0, 0.25];
    for (k, ((e, expr), want)) in answer.iter().zip(&exprs).enumerate() {
        assert_eq!(
            written(&doc, **expr),
            *want,
            "{id}: pair {k} carries arc {k}'s expression"
        );
        let got = wall_radius(&ev, ext, &pv.pieces, *e)
            .unwrap_or_else(|| panic!("{id}: {e:?} names no cylindrical wall"));
        assert!(
            (got - radii[k]).abs() < 1e-9,
            "{id}: {e:?} paired with {} and its wall stores {got}",
            radii[k]
        );
    }
    for (j, slot) in pv.edge_radii[0].iter().enumerate() {
        let e = CanonicalSegment {
            loop_index: 0,
            segment: u32::try_from(j).unwrap(),
        };
        let wall = wall_radius(&ev, ext, &pv.pieces, e);
        match (slot, wall) {
            (Some(expr), Some(got)) => {
                let want = if written(&doc, *expr) == exprs[0] {
                    1.0
                } else {
                    0.25
                };
                assert!(
                    (got - want).abs() < 1e-9,
                    "{id}: canonical segment {j} carries {expr:?} and its wall stores {got}"
                );
            }
            (None, None) => {}
            (radius, wall) => {
                panic!("{id}: canonical segment {j}: radius {radius:?} but wall {wall:?}")
            }
        }
    }
}

/// **The answer is in canonical indices on a loop authored from a
/// corner that is not its lexicographic minimum**, counterclockwise.
///
/// The canonical form keeps that start, so canonical segment `k` IS
/// program segment `k`; the row asserts the fixture is that case — the
/// start kept — before it asserts anything about the door, per §2's
/// rule.
#[test]
fn a_chain_authored_from_any_corner_is_answered_in_canonical_indices() {
    assert_rotated_arcs_are_answered("segment-radii-rot", profile::ArcSide::Left, false);
}

/// **Reversed, from a corner that is not the lexicographic minimum**
/// — the anchor hop is the reflection, and the start the author wrote
/// is kept: a consumer that re-started the loop at its lexicographic
/// minimum names the wrong wall, at both ends the start can be lost —
/// the door's own answer and the canonical layout
/// `ProfileValue::edge_radii` carries.
#[test]
fn a_reversed_chain_from_any_corner_is_answered_in_canonical_indices() {
    assert_rotated_arcs_are_answered("segment-radii-rot-rev", profile::ArcSide::Right, true);
}

/// **Every expression the ATTACH carries was written by the KEY's feed
/// first**, over every profile the corpus holds.
///
/// This is the inclusion the memo's stale-token guard rests on, read
/// mechanically rather than argued: `ProfileValue::edge_radii` is what
/// `param_source::profile_radius_tokens` lowers onto walls, and
/// `LoopProgram::step_radii` is what `eval::content_key` feeds, so a
/// spelling that appears in the first and not the second is one a wall
/// could carry while the document's key never named it.
///
/// The STRICT side is asserted too — at least one spelling that is
/// keyed and never attached — because an inclusion that happened to be
/// an equality would make the row pass while saying nothing about the
/// direction. Its instance is AUTHORED here rather than found in the
/// corpus: now that the emission record pairs a fillet's radius with
/// the arc it drew, the corpus's fillets are all attached, and the
/// remaining shape is a radius argument that draws NO segment — an
/// `arc_fillet`'s incoming carrier whose run the fillet trims to no
/// length at all.
#[test]
fn every_attached_radius_was_keyed_first() {
    let mut attached = 0_usize;
    let mut keyed_only = 0_usize;
    let mut check = |name: &str, doc: &ProfileDoc| {
        let ev = run(doc);
        for &id in &ev.order {
            let Some(Node::Profile(program)) = doc.node(id) else {
                continue;
            };
            let Some(value) = ev.value(id) else { continue };
            let ValuePayload::Profile(pv) = &value.payload else {
                continue;
            };
            assert_eq!(
                pv.edge_radii.len(),
                pv.naming.loops.len(),
                "{name}: one canonical row per anchor"
            );
            for (ci, row) in pv.edge_radii.iter().enumerate() {
                let anchor = &pv.naming.loops[ci];
                assert_eq!(
                    row.len() as u32,
                    anchor.len,
                    "{name}: canonical loop {ci} has one slot per segment"
                );
                let written = pv.written.loops()[anchor.kernel_loop as usize].loop_();
                let fed: Vec<&editor_core::VarId> = program.loops[written as usize]
                    .step_radii()
                    .into_iter()
                    .map(|(_, e)| e)
                    .collect();
                for slot in row.iter().flatten() {
                    attached += 1;
                    assert!(
                        fed.contains(&slot),
                        "{name}: canonical loop {ci} attaches {slot:?}, which its \
                         program loop's key feed never wrote"
                    );
                }
            }
            let attached_here: Vec<&editor_core::VarId> =
                pv.edge_radii.iter().flatten().flatten().collect();
            for lp in &program.loops {
                for (_, e) in lp.step_radii() {
                    if !attached_here.contains(&e) {
                        keyed_only += 1;
                    }
                }
            }
        }
    };
    for d in &corpus::documents() {
        check(d.name, &d.doc);
    }
    check("segment-radii-zero-fit", &keyed_but_never_attached());
    assert!(attached > 0, "the corpus exercises the attach at all");
    assert!(
        keyed_only > 0,
        "the rows exercise the STRICT side of the inclusion too — a spelling that \
         is keyed and never attached, which is what makes the direction a claim"
    );
}

/// The document whose program authors a radius that draws no segment:
/// an `arc_fillet(Radius { r: 2, .. })` off the directed leg end (2, 0)
/// heading +y, whose r = 1 fillet against the arrival y = 1 touches the
/// carrier at that leg end itself — an exact incoming fit, so the
/// incoming run has no length and is not emitted. The spelling reaches
/// the content key, as every authored radius does, and no wall carries
/// it.
fn keyed_but_never_attached() -> ProfileDoc {
    let program = LoopProgram::Chain(vec![
        ProgramStep::Start(len2([2.0, -1.0]).into()),
        ProgramStep::Toward {
            dx: fixture::scl(0.0),
            dy: fixture::scl(1.0),
        },
        ProgramStep::Line(len(1.0)),
        ProgramStep::Tangent,
        ProgramStep::ArcFillet {
            spec: ProgramArcData::Radius {
                r: len(2.0),
                side: profile::ArcSide::Left,
            },
            radius: len(1.0),
        },
        ProgramStep::Toward {
            dx: fixture::scl(-1.0),
            dy: fixture::scl(0.0),
        },
        ProgramStep::At(len2([-1.0, 1.0]).into()),
        ProgramStep::Line(len(1.0)),
        ProgramStep::LineTo(ProgramTarget::Point(len2([-2.0, -1.0]).into())),
        ProgramStep::LineTo(ProgramTarget::Start),
    ]);
    let doc = ProfileDoc::empty_derived("segment-radii-zero-fit", tol());
    let (doc, _) = insert(
        doc,
        Node::Profile(ProfileProgram {
            loops: vec![program.into()],
            ids: Vec::new(),
            on: None,
        }),
    );
    doc
}

/// **A bare `fillet(r)` BINDER has exactly one authorable position**:
/// mid-chain, with an arrival step of its own after it.
///
/// This is what bounds [`a_fillets_radius_reaches_its_arcs_wall`] to
/// the whole of `ProgramStep::Fillet`'s case rather than to one shape
/// of it. `Fillet` exists only inside `LoopProgram::Chain` — the
/// carrier forms hold no steps — and the loop's closer is refused in
/// the tip state a bare fillet leaves behind.
///
/// **Scope: `ProgramStep::Fillet` and nothing else.** A fillet arc
/// CAN be a loop's closing segment — the fused arrival verbs close
/// on one at [`an_exact_fit_closing_fillet_arc_reaches_its_wall`] and
/// at the seam — and those are `FilletArc`/`ArcFilletArc` steps,
/// which author their own arrival rather than leaving the tip for a
/// later step to bind. What has no authorable position is the BARE
/// binder followed directly by the closer.
#[test]
fn a_fillet_cannot_be_a_loops_closing_corner() {
    let head = |closer: ProgramStep<Formula>| {
        LoopProgram::Chain(vec![
            ProgramStep::Start(len2([0.0, 0.0]).into()),
            ProgramStep::LineTo(ProgramTarget::Point(len2([3.0, 0.0]).into())),
            ProgramStep::LineTo(ProgramTarget::Point(len2([3.0, 3.0]).into())),
            ProgramStep::Toward {
                dx: fixture::scl(-1.0),
                dy: fixture::scl(0.0),
            },
            ProgramStep::Fillet(len(0.5)),
            ProgramStep::Toward {
                dx: fixture::scl(0.0),
                dy: fixture::scl(-1.0),
            },
            closer,
        ])
    };
    {
        let closer = ProgramStep::LineTo(ProgramTarget::Start);
        let doc = ProfileDoc::empty_derived("segment-radii-closing-fillet", tol());
        let (doc, id) = insert(
            doc,
            Node::Profile(ProfileProgram {
                loops: vec![head(closer.clone()).into()],
                ids: Vec::new(),
                on: None,
            }),
        );
        let ev = run(&doc);
        let kind = fixture::own_failure(&ev, id).map(|e| &e.kind);
        assert!(
            matches!(
                kind,
                Some(editor_core::NodeErrorKind::ProfileReplay { error, .. })
                    if error.raised_at() == 6 && !error.is_unfinished()
            ),
            "a fillet whose arrival is the loop closer is refused at the closer, so there is \
             no closing-fillet position a per-edge pairing would have to answer for: {kind:?}"
        );
    }
}

/// **A fused step holds one radius ROLE per radius-bearing spec, and
/// three of the six arc specs bear none.**
///
/// `Radius`, `Sweep` and `ArcLen` hold a `CarrierRadius`; `Bulge`,
/// `Via` and `Center` hold a bulge, a through-point or a centre and no
/// radius at all. So a fused step over one of those three holds exactly
/// the fillet's own `StepArg::Radius`, `LoopProgram::step_radii`
/// answers one entry for it, and its spelling reaches the content key
/// like any other one-radius step's. What decides which SEGMENT that
/// radius reaches is the emission record — which is why
/// [`a_one_radius_fused_step_attaches_to_its_fillet_arc`] is a
/// separate row and not a corollary of
/// [`a_step_with_several_radii_answers_each_of_them`]: the count of
/// radius ROLES a step holds says nothing about which of its arcs each
/// one drew.
#[test]
fn a_fused_step_over_a_radius_less_spec_holds_one_radius() {
    let bulge = || ProgramArcData::Bulge {
        target: ProgramTarget::Point([len(1.0), len(1.0)].into()),
        b: fixture::scl(0.4),
    };
    let radius = len(0.5);
    let fused = LoopProgram::Chain(vec![
        ProgramStep::Start([len(0.0), len(0.0)].into()),
        ProgramStep::Line(len(1.0)),
        ProgramStep::ArcFillet {
            spec: bulge(),
            radius: radius.clone(),
        },
    ]);
    assert_eq!(
        fused.step_radii(),
        vec![(2, &radius)],
        "an arc_fillet over a BULGE spec holds exactly one radius role, so the \
         multi-radius filter does not reach it"
    );
    let three = LoopProgram::Chain(vec![
        ProgramStep::Start([len(0.0), len(0.0)].into()),
        ProgramStep::Line(len(1.0)),
        ProgramStep::ArcFilletArc {
            spec: bulge(),
            radius: radius.clone(),
            spec2: bulge(),
        },
    ]);
    assert_eq!(
        three.step_radii(),
        vec![(2, &radius)],
        "nor an arc_fillet_arc over two of them"
    );
}

/// **A one-radius FUSED step attaches to its fillet arc**, one of the
/// two arcs it owns.
///
/// `arc_fillet(spec, r)` authors an incoming arc carrier AND opens a
/// fillet off it in one act: it owns the incoming arc and the fillet
/// arc, which a later step fills. The emission record is what pairs
/// the radius with the one of those segments it drew.
///
/// The fixture's incoming spec is a BULGE, which bears no radius role
/// at all — so the step holds exactly one radius and the row is about
/// WHICH of the step's arcs that radius drew, not about how many
/// radii it holds. The bulge's own arc is answered by nobody, because
/// no argument of this program is its radius.
#[test]
fn a_one_radius_fused_step_attaches_to_its_fillet_arc() {
    let radius = len(0.2);
    let program = LoopProgram::Chain(vec![
        ProgramStep::Start([len(0.0), len(0.0)].into()),
        ProgramStep::ArcFillet {
            spec: ProgramArcData::Bulge {
                target: ProgramTarget::Point([len(3.0), len(0.0)].into()),
                b: fixture::scl(0.2),
            },
            radius: radius.clone(),
        },
        ProgramStep::Toward {
            dx: fixture::scl(0.0),
            dy: fixture::scl(1.0),
        },
        ProgramStep::FarEndTo([len(3.3), len(4.0)].into()),
        ProgramStep::LineTo(ProgramTarget::Point([len(0.0), len(4.0)].into())),
        ProgramStep::LineTo(ProgramTarget::Start),
    ]);
    assert_eq!(
        program.step_radii(),
        vec![(1, &radius)],
        "the program answers the fused step's one radius, so its spelling reaches \
         the content key"
    );
    let doc = ProfileDoc::empty_derived("segment-radii-fused-bulge", tol());
    let applied = doc
        .apply(
            &editor_core::DocEdit::InsertNode {
                node: Box::new(Node::Profile(ProfileProgram {
                    loops: vec![program.into()],
                    ids: Vec::new(),
                    on: None,
                })),
                fresh: Vec::new(),
            },
            tol(),
        )
        .expect("a fused step over a bulge spec is authorable and replays");
    let doc = applied.doc;
    let profile = *doc.ids().last().expect("the inserted profile node");
    let (doc, ext) = insert(
        doc,
        Node::Extrude {
            profile: profile.into(),
            distance: len(1.0),
            slide: editor_core::straight(),
        },
    );
    let ev = run(&doc);
    let Some(Node::Profile(program)) = doc.node(profile) else {
        panic!("the profile node is a program");
    };
    let ValuePayload::Profile(pv) = &ev.value(profile).expect("evaluates").payload else {
        panic!("carries a profile");
    };
    let r = records(&doc, program);
    assert_eq!(
        span(&r, 1).len(),
        2,
        "the fused step owns its incoming arc and its fillet arc: {}",
        span(&r, 1)
    );
    let answer = program
        .segment_radii(&r.structure, &r.written, 0)
        .expect("the door answers");
    let [(edge, expr)] = answer[..] else {
        panic!("the step's one radius drew one arc — got {answer:?}");
    };
    assert_eq!(written(&doc, *expr), radius);
    assert_eq!(
        owner_of(&r, &edge),
        1,
        "and the step whose radius drew it owns it"
    );
    let got = wall_radius(&ev, ext, &pv.pieces, edge)
        .unwrap_or_else(|| panic!("{edge:?} names no cylindrical wall"));
    assert!(
        (got - 0.2).abs() < 1e-9,
        "the answered wall is the fillet arc's, at its own radius, not {got}"
    );
    assert_eq!(
        pv.edge_radii[0]
            .iter()
            .flatten()
            .map(|v| written(&doc, *v))
            .collect::<Vec<_>>(),
        vec![radius.clone()],
        "the attach carries exactly that one: {:?}",
        pv.edge_radii[0]
    );
}

/// **Three radii on one step, three segments, three addresses.**
///
/// `arc_fillet_arc(Sweep, r, Radius)` authors the incoming arc
/// carrier, the fillet off it and the arrival arc carrier in one act,
/// each from its own argument — and, because a `Radius` arrival binds
/// its anchor and its director on later steps, ALL THREE arcs are
/// filled by a step that holds no radius at all. Every wall is
/// measured against the extruded solid, so a record that swapped the
/// incoming and arrival roles, or shifted a segment by one, stamps two
/// walls with the wrong expression and reds here.
#[test]
fn a_fused_steps_three_radii_each_reach_their_own_wall() {
    let side = profile::ArcSide::Left;
    let (carrier, fillet, carrier2) = (len(2.0), len(0.25), len(3.0));
    let program = LoopProgram::Chain(vec![
        ProgramStep::Start(len2([0.0, 0.0]).into()),
        ProgramStep::Angle(fixture::ang(0.0)),
        ProgramStep::Line(len(4.0)),
        ProgramStep::Tangent,
        ProgramStep::ArcFilletArc {
            spec: ProgramArcData::Sweep {
                r: carrier.clone(),
                side,
                angle: fixture::ang(0.6),
            },
            radius: fillet.clone(),
            spec2: ProgramArcData::Radius {
                r: carrier2.clone(),
                side,
            },
        },
        ProgramStep::At(len2([2.0, 6.0]).into()),
        ProgramStep::Toward {
            dx: fixture::scl(-1.0),
            dy: fixture::scl(0.0),
        },
        ProgramStep::Tangent,
        ProgramStep::Line(len(2.0)),
        ProgramStep::LineTo(ProgramTarget::Start),
    ]);
    assert_eq!(
        program.step_radii(),
        vec![(4, &carrier), (4, &fillet), (4, &carrier2)],
        "the key's feed takes all three spellings"
    );
    let doc = ProfileDoc::empty_derived("segment-radii-three", tol());
    let (doc, profile) = insert(
        doc,
        Node::Profile(ProfileProgram {
            loops: vec![program.into()],
            ids: Vec::new(),
            on: None,
        }),
    );
    let (doc, ext) = insert(
        doc,
        Node::Extrude {
            profile: profile.into(),
            distance: len(1.0),
            slide: editor_core::straight(),
        },
    );
    let ev = run(&doc);
    let Some(Node::Profile(program)) = doc.node(profile) else {
        panic!("the profile node is a program");
    };
    let ValuePayload::Profile(pv) = &ev.value(profile).expect("evaluates").payload else {
        panic!("carries a profile");
    };
    let r = records(&doc, program);
    assert_eq!(
        span(&r, 4).len(),
        3,
        "the fused step owns its three arcs, though the `Radius` arrival's binders \
         fill them: {}",
        span(&r, 4)
    );
    let answer = program
        .segment_radii(&r.structure, &r.written, 0)
        .expect("the door answers");
    assert_eq!(answer.len(), 3, "three radii, three arcs — got {answer:?}");
    for ((edge, expr), want) in answer.iter().zip([2.0, 0.25, 3.0]) {
        let got = wall_radius(&ev, ext, &pv.pieces, *edge)
            .unwrap_or_else(|| panic!("{edge:?} names no cylindrical wall"));
        assert!(
            (got - want).abs() < 1e-9,
            "{edge:?} was paired with {expr:?} and its wall stores {got}, not {want}"
        );
    }
    let mut segments: Vec<u32> = answer.iter().map(|(e, _)| e.segment).collect();
    segments.sort_unstable();
    segments.dedup();
    assert_eq!(segments.len(), 3, "three DIFFERENT segments");
    assert_eq!(
        pv.edge_radii[0].iter().flatten().count(),
        3,
        "and the attach carries all three: {:?}",
        pv.edge_radii[0]
    );
}

// ------------------------------------------------------------------
// 5b. The permutation, the record's own shape, and the two mode
//     vocabularies
//
// §5's rows above are all authored counter-clockwise from the
// lexicographic minimum, so the identity map `segment_radii` applies
// is exercised against a fillet only where the anchor hop IS the
// identity. The rows here put a fillet on the hops that are not, read
// the record's own shape back at the two doors that check it, and
// hold the two vocabularies that decide "does this spec carry a
// radius" to one answer.
// ------------------------------------------------------------------

/// A closed chain with a `fillet(r)` BINDER, authored from a vertex
/// that is not its lexicographic minimum ((0,0) is not vertex 0) and,
/// under `s = -1` (a mirror in y), REVERSED as well. The fillet owns
/// its run in and its arc, which the far-end arrival fills, so the
/// emission record is the only thing pairing the radius with the arc.
fn rotated_fillet_prism(id: &str, s: f64) -> (fixture::Swept, Formula) {
    let pt = |x: f64, y: f64| [len(x), len(y * s)];
    let radius = len(0.5);
    let steps = vec![
        ProgramStep::Start(pt(2.0, 2.0).into()),
        ProgramStep::Toward {
            dx: fixture::scl(1.0),
            dy: fixture::scl(0.0),
        },
        ProgramStep::Line(len(2.0)),
        ProgramStep::Tangent,
        ProgramStep::Fillet(radius.clone()),
        ProgramStep::Toward {
            dx: fixture::scl(0.0),
            dy: fixture::scl(s),
        },
        ProgramStep::FarEndTo(pt(5.0, 5.0).into()),
        ProgramStep::LineTo(ProgramTarget::Point(pt(0.0, 6.0).into())),
        ProgramStep::LineTo(ProgramTarget::Point(pt(0.0, 0.0).into())),
        ProgramStep::LineTo(ProgramTarget::Point(pt(2.0, 0.0).into())),
        ProgramStep::LineTo(ProgramTarget::Start),
    ];
    (
        fixture::wall_row(id, vec![LoopProgram::Chain(steps).into()]),
        radius,
    )
}

/// The one answered edge is the fillet arc's wall, a cylinder at `r`,
/// on a loop authored from a non-minimal vertex (and reversed); and
/// the canonical layout `edge_radii` carries lands on that same wall.
fn assert_rotated_fillet_is_answered(id: &str, s: f64, want_reversed: bool) {
    let (row, radius) = rotated_fillet_prism(id, s);
    let program = row.program();
    let pv = row.profile_value();
    let r = records(&row.doc, program);
    let c = &r.structure.canonical.loops[0];
    assert_eq!(c.reversed, want_reversed, "{id}: the winding case");
    assert_eq!(
        span(&r, 4).len(),
        2,
        "{id}: the fillet owns its run in and its arc"
    );
    let answer = program
        .segment_radii(&r.structure, &r.written, 0)
        .unwrap_or_else(|e| panic!("{id}: the door answers: {e}"));
    let [(edge, expr)] = answer[..] else {
        panic!("{id}: one binder, one arc, one pair — got {answer:?}");
    };
    assert_eq!(written(&row.doc, *expr), radius);
    assert_eq!(
        owner_of(&r, &edge),
        4,
        "{id}: credited to the fillet, which owns it"
    );
    let got = wall_radius(&row.ev, row.ext, &pv.pieces, edge)
        .unwrap_or_else(|| panic!("{id}: {edge:?} names no cylindrical wall — the neighbour"));
    assert!((got - 0.5).abs() < 1e-9, "{id}: the wall stores {got}");
    let mut cylinders = 0;
    for (j, slot) in pv.edge_radii[0].iter().enumerate() {
        let e = CanonicalSegment {
            loop_index: 0,
            segment: u32::try_from(j).unwrap(),
        };
        match (slot, wall_radius(&row.ev, row.ext, &pv.pieces, e)) {
            (Some(expr), Some(got)) => {
                cylinders += 1;
                assert_eq!(written(&row.doc, *expr), radius);
                assert!((got - 0.5).abs() < 1e-9, "{id}: canonical {j} stores {got}");
            }
            (None, None) => {}
            (slot, wall) => {
                panic!("{id}: canonical segment {j}: radius {slot:?} but wall {wall:?}")
            }
        }
    }
    assert_eq!(cylinders, 1, "{id}: exactly one wall is the fillet arc's");
}

/// **A `fillet(r)` binder on a loop authored from any corner reaches
/// its own wall.**
#[test]
fn a_fillet_binder_on_a_loop_authored_from_any_corner_reaches_its_arcs_wall() {
    assert_rotated_fillet_is_answered("fillet-rot", 1.0, false);
}

/// **A `fillet(r)` binder on a REVERSED loop authored from any corner
/// reaches its own wall** — the reflection from recorded segment to
/// published ref.
#[test]
fn a_fillet_binder_on_a_reversed_loop_from_any_corner_reaches_its_arcs_wall() {
    assert_rotated_fillet_is_answered("fillet-rot-rev", -1.0, true);
}

/// **An arrival step's fillet arc on a REVERSED loop** —
/// [`an_arrival_steps_fillet_arc_is_answered_and_its_via_arc_is_not`]
/// mirrored in x: the chain runs clockwise from a vertex that is not
/// its lexicographic minimum, so the hop is the reflection and the
/// start is the author's.
#[test]
fn a_reversed_via_closes_fillet_arc_reaches_its_wall() {
    let s = -1.0;
    let pt = |x: f64, y: f64| [len(x * s), len(y)];
    let h = 2.0_f64.sqrt();
    let radius = len(0.5);
    let chain = LoopProgram::Chain(vec![
        ProgramStep::Start(pt(0.0, 2.0).into()),
        ProgramStep::LineTo(ProgramTarget::Point(pt(0.0, 0.0).into())),
        ProgramStep::Toward {
            dx: fixture::scl(2.0 * s),
            dy: fixture::scl(0.0),
        },
        ProgramStep::FilletArc {
            radius: radius.clone(),
            spec: ProgramArcData::Via {
                q: pt(h, h).into(),
                target: ProgramTarget::Start,
            },
        },
        ProgramStep::Toward {
            dx: fixture::scl(-s),
            dy: fixture::scl(0.0),
        },
    ]);
    let row = fixture::wall_row("via-rot-rev", vec![chain.into()]);
    let program = row.program();
    let pv = row.profile_value();
    let r = records(&row.doc, program);
    let c = &r.structure.canonical.loops[0];
    assert!(c.reversed, "the mirrored chain is clockwise");
    let answer = program
        .segment_radii(&r.structure, &r.written, 0)
        .expect("the door answers");
    let [(edge, expr)] = answer[..] else {
        panic!("one radius — got {answer:?}");
    };
    assert_eq!(written(&row.doc, *expr), radius);
    let got = wall_radius(&row.ev, row.ext, &pv.pieces, edge)
        .unwrap_or_else(|| panic!("{edge:?} names no cylinder"));
    assert!(
        (got - 0.5).abs() < 1e-9,
        "the FILLET arc's wall, not the Via arc's: {got}"
    );
    let attached: Vec<usize> = pv.edge_radii[0]
        .iter()
        .enumerate()
        .filter_map(|(j, s)| s.as_ref().map(|_| j))
        .collect();
    let [j] = attached[..] else {
        panic!("one canonical slot: {attached:?}");
    };
    let e = CanonicalSegment {
        loop_index: 0,
        segment: u32::try_from(j).unwrap(),
    };
    let got =
        wall_radius(&row.ev, row.ext, &pv.pieces, e).expect("the attached slot is a cylinder");
    assert!(
        (got - 0.5).abs() < 1e-9,
        "the attach lands on the fillet arc's wall: {got}"
    );
}

/// **An exact-fit closing fillet arc reaches its wall**, credited to
/// the arrival step at the closing segment.
///
/// `family::resolve_arc_close`'s exact-fit arm: the fillet arc is the
/// whole arrival side and IS the closing segment (three vertices, no
/// carrier run). The entry sits exactly at the tangent point of the
/// r = 0.5 fillet between the ray y = 0 from the origin and the circle
/// of radius 2 about the origin.
#[test]
fn an_exact_fit_closing_fillet_arc_reaches_its_wall() {
    let radius = len(0.5);
    let tp = (2.0_f64.sqrt() * 4.0 / 3.0, 2.0 / 3.0);
    let chain = LoopProgram::Chain(vec![
        ProgramStep::Start(len2([tp.0, tp.1]).into()),
        ProgramStep::LineTo(ProgramTarget::Point(len2([0.0, 0.0]).into())),
        ProgramStep::Toward {
            dx: fixture::scl(2.0),
            dy: fixture::scl(0.0),
        },
        ProgramStep::FilletArc {
            radius: radius.clone(),
            spec: ProgramArcData::Center {
                c: len2([0.0, 0.0]).into(),
                winding: profile::ArcSweep::Ccw,
                target: ProgramTarget::Start,
            },
        },
    ]);
    let row = fixture::wall_row("exact-fit", vec![chain.into()]);
    let program = row.program();
    let pv = row.profile_value();
    let r = records(&row.doc, program);
    assert_eq!(
        r.verts[0].len(),
        3,
        "exact fit: no carrier run was emitted, the fillet arc closes: {:?}",
        r.verts[0]
    );
    let rec: Vec<(usize, profile::RadiusRole, usize)> = r.structure.replay[0]
        .radii
        .iter()
        .map(|e| (e.step, e.role, e.segment))
        .collect();
    assert_eq!(rec, vec![(3, profile::RadiusRole::Fillet, 2)]);
    let answer = program
        .segment_radii(&r.structure, &r.written, 0)
        .expect("the door answers");
    let [(edge, expr)] = answer[..] else {
        panic!("one radius — got {answer:?}");
    };
    assert_eq!(written(&row.doc, *expr), radius);
    assert_eq!(edge.segment, 2, "the closing segment");
    let got = wall_radius(&row.ev, row.ext, &pv.pieces, edge)
        .unwrap_or_else(|| panic!("{edge:?} names no cylinder"));
    assert!(
        (got - 0.5).abs() < 1e-9,
        "a cylinder at the fillet's radius: {got}"
    );
    assert_eq!(pv.edge_radii[0].iter().flatten().count(), 1);
}

/// **A `fillet_arc(r, Radius spec)` reaches BOTH its walls** — the
/// fillet arc at `r` and the arrival carrier's arc at the spec's own
/// radius, two roles on one step.
///
/// The arrival `Radius` spec is the only one of the six that carries a
/// radius in second position, and the two rows that reach it today are
/// both `arc_fillet_arc(Sweep, r, Radius)`, where a THIRD radius is in
/// play. This is the two-role shape on its own, so a `Carrier`/
/// `Carrier2` confusion has nowhere to hide behind the incoming
/// spec's own carrier.
#[test]
fn a_fillet_arcs_two_radii_each_reach_their_own_wall() {
    let fillet = len(0.25);
    let carrier = len(3.0);
    let chain = LoopProgram::Chain(vec![
        ProgramStep::Start(len2([0.0, 0.0]).into()),
        ProgramStep::Angle(fixture::ang(0.0)),
        ProgramStep::Line(len(4.0)),
        ProgramStep::Tangent,
        ProgramStep::FilletArc {
            radius: fillet.clone(),
            spec: ProgramArcData::Radius {
                r: carrier.clone(),
                side: profile::ArcSide::Left,
            },
        },
        ProgramStep::At(len2([2.0, 5.0]).into()),
        ProgramStep::Toward {
            dx: fixture::scl(-1.0),
            dy: fixture::scl(0.0),
        },
        ProgramStep::Tangent,
        ProgramStep::Line(len(2.0)),
        ProgramStep::LineTo(ProgramTarget::Start),
    ]);
    assert_eq!(
        chain.step_radii(),
        vec![(4, &fillet), (4, &carrier)],
        "one step, two radius arguments, in slot order"
    );
    let row = fixture::wall_row("fillet-arc-radius", vec![chain.into()]);
    let program = row.program();
    let pv = row.profile_value();
    let r = records(&row.doc, program);
    let answer = program
        .segment_radii(&r.structure, &r.written, 0)
        .expect("the door answers");
    assert_eq!(answer.len(), 2, "two radii, two arcs — got {answer:?}");
    for (edge, expr) in &answer {
        let want = if written(&row.doc, **expr) == fillet {
            0.25
        } else {
            3.0
        };
        assert!(
            written(&row.doc, **expr) == fillet || written(&row.doc, **expr) == carrier,
            "each pair carries one of the step's own two radii"
        );
        let got = wall_radius(&row.ev, row.ext, &pv.pieces, *edge)
            .unwrap_or_else(|| panic!("{edge:?} names no cylindrical wall"));
        assert!(
            (got - want).abs() < 1e-9,
            "{edge:?} was paired with {want} and its wall stores {got}"
        );
    }
    assert_ne!(
        answer[0].0, answer[1].0,
        "the two radii drew two DIFFERENT segments"
    );
}

/// **A carrier loop's record is checked at the same two doors a
/// chain's is.**
///
/// `segment_radii`'s carrier arm answers per LOOP, and the shape that
/// invites is an enumeration of its own — `0..segments` off the
/// canonical record, reading neither the recorded span nor the
/// emission list. Then a record this program did not produce is
/// refused by `profile_edges_of` and answered by `segment_radii`,
/// which is the divergence factoring `checked_records` out was for,
/// one arm further out. Both halves are measured: step 0's span is
/// the one walk both doors take, and a record carrying emissions is a
/// chain's record under a carrier program.
#[test]
fn a_carrier_loops_record_is_checked_at_the_same_doors_a_chains_is() {
    let row = fixture::wall_row(
        "carrier-record-shape",
        vec![
            LoopProgram::CircleSplit {
                centre: [len(0.0), len(0.0)].into(),
                radius: len(1.0),
                n: 4,
                phase: editor_core::Formula::zero(editor_core::Dimension::Angle),
            }
            .into(),
        ],
    );
    let program = row.program();
    let r = records(&row.doc, program);
    let structure = r.structure.clone();
    let segments = structure.canonical.loops[0].segments.len();
    assert_eq!(segments, 4, "the split loop has four segments");
    assert_eq!(
        program
            .segment_radii(&structure, &r.written, 0)
            .expect("the door answers")
            .len(),
        segments,
        "and every one of them is answered at the loop's one radius"
    );

    // Step 0 owning pieces past the loop — a record of a DIFFERENT
    // program with the right step count, which is what
    // `profile_edges_of`'s segment bound exists to refuse.
    let mut short = structure.clone();
    let extra = short.replay[0].pieces[0];
    short.replay[0].pieces.extend([extra; 3]);
    let want = Err(StepSegmentsError::SpanOffTheLoop {
        step: 0,
        end: segments + 1,
        segments,
    });
    assert_eq!(
        program.profile_edges_of(&short, &r.written, 0, 0),
        want.map(|()| Vec::new()),
        "the per-step door refuses a span off the loop"
    );
    assert_eq!(
        program
            .segment_radii(&short, &r.written, 0)
            .map(|v| v.len()),
        want.map(|()| 0),
        "and so does the per-edge radius door, through the same walk"
    );

    // A record carrying emissions. A carrier form emits none — its
    // radius is the whole boundary's — so this record is a chain's.
    let mut emitting = structure.clone();
    emitting.replay[0].radii.push(profile::RadiusEmission {
        step: 0,
        role: profile::RadiusRole::Fillet,
        segment: 0,
    });
    assert_eq!(
        program.segment_radii(&emitting, &r.written, 0),
        Err(StepSegmentsError::CarrierRecordsEmissions {
            loop_: 0,
            emissions: 1,
        }),
        "read before the answer, not after the arm has returned"
    );
}

/// **The two vocabularies that decide whether an arc spec carries a
/// radius agree, mode for mode, in both positions.**
///
/// `profile::ArcData::carries_radius` decides whether an emitted arc
/// records a `Carrier`/`Carrier2` address at all; `editor-core`'s
/// `spec_roles` decides whether the same spec holds a
/// `CarrierRadius`/`CarrierRadius2` argument for that address to be
/// read against. They are two total matches over one six-mode
/// vocabulary deciding one fact, in two crates, and the only thing
/// that notices a disagreement in a running kernel is
/// `eval::wire::edge_radii`'s `unreachable!` — after the emission has
/// already been recorded with nowhere to land.
///
/// The array below is total over [`ProgramArcData`]: the match that
/// names each mode's answer binds every variant, so a mode the
/// vocabulary gains is an E0004 here rather than a silent gap.
#[test]
fn every_arc_mode_carries_a_radius_in_both_vocabularies_or_in_neither() {
    let h = 2.0_f64.sqrt();
    let modes = [
        ProgramArcData::Radius {
            r: len(2.0),
            side: profile::ArcSide::Left,
        },
        ProgramArcData::Bulge {
            target: ProgramTarget::Point([len(2.0), len(1.0)].into()),
            b: fixture::scl(0.3),
        },
        ProgramArcData::Via {
            q: [len(h), len(h)].into(),
            target: ProgramTarget::Point([len(2.0), len(1.0)].into()),
        },
        ProgramArcData::Center {
            c: [len(0.0), len(0.0)].into(),
            winding: profile::ArcSweep::Ccw,
            target: ProgramTarget::Point([len(2.0), len(1.0)].into()),
        },
        ProgramArcData::Sweep {
            r: len(2.0),
            side: profile::ArcSide::Left,
            angle: fixture::ang(0.6),
        },
        ProgramArcData::ArcLen {
            r: len(2.0),
            side: profile::ArcSide::Left,
            len: len(1.5),
        },
        ProgramArcData::End {
            target: ProgramTarget::Point([len(2.0), len(1.0)].into()),
        },
    ];
    for spec in modes {
        let carries = match &spec {
            ProgramArcData::Radius { .. }
            | ProgramArcData::Sweep { .. }
            | ProgramArcData::ArcLen { .. } => true,
            ProgramArcData::Bulge { .. }
            | ProgramArcData::Via { .. }
            | ProgramArcData::Center { .. }
            | ProgramArcData::End { .. } => false,
        };

        // `profile`'s side, read off the resolved spec itself. No
        // geometry: the question is about the spec's own vocabulary,
        // and every mode is resolvable in every position whether or
        // not the lattice admits it there.
        for (position, step) in [
            ("incoming", ProgramStep::ArcTo(spec.clone())),
            (
                "arrival",
                ProgramStep::FilletArc {
                    radius: len(0.5),
                    spec: spec.clone(),
                },
            ),
        ] {
            let mut written = editor_core::test_support::scratch(geom_core::Tol::witness());
            let resolved = editor_core::test_support::stored_loop(
                &mut written,
                &LoopProgram::Chain(vec![step]),
            )
            .resolve::<f64>(&written.var_env(), 0)
            .expect("a literal spec resolves")
            .0;
            let wire = match &resolved[0] {
                Step::ArcTo(w) => w,
                Step::FilletArc { spec, .. } => spec,
                other => panic!("{position}: the step resolved to {other:?}"),
            };
            assert_eq!(
                wire.carries_radius(),
                carries,
                "{spec:?} in {position} position: `ArcData::carries_radius` and this \
                 row disagree, so the emission record's Carrier roles and the \
                 document's CarrierRadius arguments are two different sets"
            );
        }

        // `editor-core`'s side, read through the public argument
        // enumerator rather than a second copy of `spec_roles`.
        assert_eq!(
            LoopProgram::Chain(vec![ProgramStep::ArcTo(spec.clone())])
                .step_args()
                .contains(&(0, editor_core::StepArg::CarrierRadius)),
            carries,
            "{spec:?}: the incoming position's argument enumeration"
        );
        assert_eq!(
            LoopProgram::Chain(vec![ProgramStep::FilletArc {
                radius: len(0.5),
                spec: spec.clone(),
            }])
            .step_args()
            .contains(&(0, editor_core::StepArg::CarrierRadius2)),
            carries,
            "{spec:?}: the arrival position's argument enumeration"
        );
    }
}

/// What a program argument reading `var` was written as.
fn written(doc: &editor_core::ProfileDoc, var: editor_core::VarId) -> editor_core::Formula {
    doc.written(&editor_core::Expr::var(var, editor_core::Dimension::Length))
}
