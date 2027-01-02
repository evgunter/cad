//! **Name → geometry** (LIB-U5): the forward twin of hit-testing.
//!
//! `resolve/hit.rs` inverts an arena key to a [`StableName`]. This
//! module runs the other way — a name a caller STORED, plus the
//! evaluation it should be read against, to the geometry that name
//! denotes — and it is the door that lets a library consumer ask
//! "where is the face I selected?" without ever holding an arena key.
//!
//! # Why this module has to exist (G1)
//!
//! `EntityRef`/`EntityKey` wrap `topo` arena keys, which are
//! body-lineage-scoped and meaningful only against the evaluation
//! that built the table — `names::table`'s own rule says they never
//! leave editor-core. Before this module the only route from a name
//! to a coordinate was to leak them anyway: index `Evaluation.nodes`,
//! match the payload, index the output body, unwrap the key, then
//! reach into the body's arenas. That is precisely the laundering
//! LIBRARY-DESIGN §L3 says a consumer must never do, and it was the
//! only route on offer. These doors close it: names in, values out,
//! keys confined.
//!
//! # What comes back
//!
//! `topo::readback`'s [`Pose`] — the carrier's own stored frame,
//! copied out, with the face's orientation sense beside it — and a
//! carrier KIND on either side: a face's stored [`SurfaceKind`] tag,
//! an edge's stored [`CurveKind`] tag. The rules that
//! module states hold verbatim here: values never verdicts (no door
//! answers a NUMERIC predicate — "is this at z ≈ 1" stays deferred;
//! "is this face planar" is a comparison of the tag [`face_carrier_kind`]
//! hands out, and "is this edge straight" the same comparison on the
//! tag [`edge_carrier_kind`] hands out, decided by nothing here),
//! definitional re-reads carry no pad, and no convention is invented
//! where the geometry fixes none.
//! This layer adds only the name resolution and the typed refusals
//! that go with it.

use crate::say;
use geom::SurfaceKind;
use geom_core::Decide;
use topo::readback::{self, Pose, ReadbackError};
use topo::{Body, CurveKind};

use crate::eval::{Evaluation, NodeStanding, SplitSide, ValuePayload};
use crate::names::{EntityKey, EntityKind, Entry, SplitHalf, StableName};
use crate::node::RecipeNodeId;

/// **What a name denotes**, without the keys it denotes — the
/// N2 tie made visible at the library surface.
///
/// A tie is a naming success and a REFERENCING failure: the name is
/// well-formed and several entities answer to it equally, so a door
/// that must pick one refuses with [`InterrogateError::Ambiguous`].
/// A door handed a name of a kind it does not read is not a door that
/// must pick one, and refuses [`InterrogateError::WrongKind`] instead
/// — the kind question is asked first, so the two refusals do not
/// depend on which one the name happened to be.
/// This type is how a caller finds that out before asking, and it
/// deliberately carries a COUNT rather than the candidates: the
/// candidates are arena keys, and those do not leave this crate.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Denotation {
    /// Exactly one entity answers to this name.
    Unique,
    /// The recorded tie: this many equally-admissible candidates.
    Tied {
        /// How many entities answer to the name.
        candidates: usize,
    },
}

/// Typed refusal of a name→geometry read (closed enum, D4 ¶3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InterrogateError {
    /// The node has no value in this evaluation, so there is no table
    /// to read.
    Standing(NodeStanding),
    /// The node evaluated, and nothing in it answers to this name —
    /// a stale selection (the upstream edit removed what it named) or
    /// a name from another node.
    NoSuchName,
    /// The N2 tie: the name is well-formed and several entities
    /// answer to it, so there is no single geometry to report. Asked
    /// AFTER the kind, so every candidate of the tie is of the kind
    /// the door reads; a tied name of another kind is
    /// [`Self::WrongKind`].
    Ambiguous {
        /// How many entities answer.
        candidates: usize,
    },
    /// The name denotes an entity of a different kind than the door
    /// asked for (a face door handed an edge name).
    WrongKind {
        /// What the door reads.
        wanted: EntityKind,
        /// What the name denotes.
        found: EntityKind,
    },
    /// The name denotes a WHOLE BODY, which has no single frame — ask
    /// about one of its faces, edges, or vertices instead.
    WholeBody,
    /// The node's value carries no bodies at all (a pose, a profile,
    /// a declaration list, or a boolean whose regularized result was
    /// empty), so there is no geometry to read.
    NoBodies {
        /// The payload family, for the message.
        payload: &'static str,
    },
    /// The name's output-body index is not present in this node's
    /// value (an emission/value disagreement, surfaced loudly).
    NoSuchBody {
        /// The index the name carries.
        index: u32,
    },
    /// The node was named alone and defines several outputs that carry
    /// names (a split's two halves): a name is scoped by the variable
    /// that holds its body (NAMES N1), so the read names the output.
    SeveralOutputs {
        /// The node named.
        node: RecipeNodeId,
    },
    /// The geometry read itself refused — see [`ReadbackError`].
    Readback(
        /// The kernel-side refusal, unaltered.
        ReadbackError,
    ),
}

// The human-readable rendering (LIB-DOORS F6 shape): each arm states
// the PROBLEM in the name-door's own vocabulary — the node, the name,
// the kind — plus the recourse where a caller has one, and names no
// door: the door is its carrier's to prefix. So the `Standing` and
// `Readback` arms forward their payload's own words. Kinds render
// through `EntityKind::noun`, never `Debug`.
impl crate::spoken::Say for InterrogateError {
    fn say(&self, f: &mut crate::Sentence, by: crate::spoken::Speaker<'_>) -> core::fmt::Result {
        use crate::sentence::Recourse;
        match self {
            Self::Standing(standing) => say!(f, crate::spoken::Said(standing, by)),
            Self::NoSuchName => write!(
                f,
                "nothing in this node answers to that name — the selection is stale (an \
                 upstream edit removed what it named) or the name belongs to another node. {}",
                Recourse("rebind the selection, or read the name at its own node")
            ),
            Self::Ambiguous { candidates } => write!(
                f,
                "{candidates} entities answer to that name equally well, so there is no single \
                 geometry to report — a tie is recorded, never broken silently. {}",
                Recourse(crate::sentence::REFINE_THE_TIE)
            ),
            Self::WrongKind { wanted, found } => write!(
                f,
                "kind mismatch — this door reads {}, and the name denotes {}. {}",
                wanted.noun(),
                found.noun(),
                Recourse(format_args!(
                    "name {} {} here, or ask for the {} it names",
                    wanted.article(),
                    wanted.noun(),
                    found.noun()
                ))
            ),
            Self::WholeBody => write!(
                f,
                "the name denotes a whole body, which has no single frame. {}",
                Recourse("ask about one of its faces, edges, or vertices instead")
            ),
            Self::NoBodies { payload } => write!(
                f,
                "this node's value {}, so there is no geometry to read. {}",
                crate::sentence::CarriesNoBodies(payload),
                Recourse("name an entity of a node whose value is a body")
            ),
            Self::NoSuchBody { index } => write!(
                f,
                "the name carries output-body index {index}, which this node's \
                 value does not have — the emission and the value disagree. {}",
                geom_core::KERNEL_DEFECT_ENDING
            ),
            Self::SeveralOutputs { node } => say!(
                f,
                by.node(*node),
                format_args!(
                    " defines several outputs, each with names of its own. {}",
                    Recourse("read one by its output (a split's half by its port)")
                )
            ),
            Self::Readback(error) => write!(f, "{error}"),
        }
    }
}

/// The sentence where no document is at hand: each node by its tag.
impl core::fmt::Display for InterrogateError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        crate::spoken::display_said(self, crate::spoken::Speaker::TAG, f)
    }
}

impl InterrogateError {
    /// **The refusal as the frame holding the evaluated document says it**:
    /// each node as `doc` holds it now ([`crate::Doc::spoken`]). The door
    /// reads an evaluation alone, so the refusal holds ids, never a label.
    #[must_use]
    pub fn spoken<P: crate::program::ProfilePayload>(
        &self,
        doc: &crate::doc::Doc<P>,
    ) -> crate::Sentence {
        crate::spoken::spoken_by(self, doc)
    }
}

impl core::error::Error for InterrogateError {}

impl From<NodeStanding> for InterrogateError {
    fn from(standing: NodeStanding) -> Self {
        Self::Standing(standing)
    }
}

impl From<ReadbackError> for InterrogateError {
    fn from(e: ReadbackError) -> Self {
        Self::Readback(e)
    }
}

/// **How does this name resolve — uniquely, or as a tie?** The
/// referencing question, answered without exposing what it resolves
/// to.
///
/// # Errors
///
/// The node's standing ([`InterrogateError::Standing`]) and [`InterrogateError::NoSuchName`].
pub fn denotation<T: topo::AtRestPolicy + Decide>(
    ev: &Evaluation<T>,
    at: impl Into<crate::At>,
    name: &StableName,
) -> Result<Denotation, InterrogateError> {
    match table_at(ev, at)?.1.denotes(name) {
        None => Err(InterrogateError::NoSuchName),
        Some(Entry::Unique(_)) => Ok(Denotation::Unique),
        Some(Entry::Tied(candidates)) => Ok(Denotation::Tied {
            candidates: candidates.len(),
        }),
    }
}

/// **Where is the face I selected?** — the named face's carrier
/// frame, as of THIS evaluation, with the face's orientation sense
/// beside it ([`Pose::sense`]: `axis` stays the chart's, and the
/// outward normal is `OutwardNormal::from_chart(axis, sense)`).
///
/// Analytic carriers answer from their stored origin and axes (a
/// definitional re-read: no pad); a NURBS face has no canonical frame
/// and says so.
///
/// # Errors
///
/// Every [`InterrogateError`]: the node's standing, `NoSuchName`,
/// `WrongKind` for a non-face name, `Ambiguous` for an N2 tie among
/// FACES, and the wrapped [`ReadbackError`]. The kind is asked first,
/// so a non-face name is refused `WrongKind` whether or not it is
/// tied ([`key_in`]).
pub fn face_frame<T: topo::AtRestPolicy + Decide>(
    ev: &Evaluation<T>,
    at: impl Into<crate::At>,
    name: &StableName,
) -> Result<Pose<T>, InterrogateError> {
    read(ev, at.into(), name, readback::face_pose)
}

/// **What kind of carrier is the face I selected?** — the named
/// face's [`SurfaceKind`] tag, as of THIS evaluation, through the same
/// node ladder [`face_frame`] walks.
///
/// A tag read, never a verdict: "is this face planar" is
/// `face_carrier_kind(..)? == SurfaceKind::Plane`, the exact comparison
/// `select_where`'s surface-kind filter already makes, with no number
/// consulted. Every carrier has a kind, so the only kernel refusal is
/// a dangling key (see [`readback::face_carrier_kind`]).
///
/// # Errors
///
/// As [`face_frame`]: the node's standing, `NoSuchName`, `WrongKind` for
/// a non-face name, `Ambiguous`, and the wrapped [`ReadbackError`].
pub fn face_carrier_kind<T: topo::AtRestPolicy + Decide>(
    ev: &Evaluation<T>,
    at: impl Into<crate::At>,
    name: &StableName,
) -> Result<SurfaceKind, InterrogateError> {
    read(ev, at.into(), name, readback::face_carrier_kind)
}

/// **Where is the edge I selected?** — the named edge's certified
/// carrier frame, as of THIS evaluation. A straight edge answers with
/// no reference perpendicular (see [`Pose::u_ref`]).
///
/// # Errors
///
/// As [`face_frame`], with `WrongKind` for a non-edge name.
pub fn edge_frame<T: topo::AtRestPolicy + Decide>(
    ev: &Evaluation<T>,
    at: impl Into<crate::At>,
    name: &StableName,
) -> Result<Pose<T>, InterrogateError> {
    read(ev, at.into(), name, readback::edge_pose)
}

/// **Which plane, axis, point or direction does the entity I selected
/// give?** — what a pose definition reading it alone
/// ([`crate::pose::PoseDef::Plane`], [`crate::pose::PoseDef::Axis`],
/// [`crate::pose::PoseDef::Point`]) evaluates to, by the evaluator's own
/// read, in the space of the variable `at` names; a direction is a flat
/// face's normal, or any other entity's axis's direction. `Ok(None)`
/// where the entity has no such pose: a face on a curved carrier has no
/// plane, a plane no axis.
///
/// What an authoring surface shows of a pick before it is written: the
/// pose drawn is the pose the written definition has.
///
/// # Errors
///
/// The outer refusal is the name's, as [`face_frame`]'s, for a name of any
/// kind but a whole body's. The inner one is the evaluator's, unaltered:
/// what a definition reading the entity would fail with though its
/// carrier has the pose — a read-back fault
/// ([`crate::pose::PoseReadFault::Readback`]), or a direction too close
/// to call.
#[allow(clippy::type_complexity)]
pub fn entity_pose<T: topo::AtRestPolicy + crate::mate::SolveScalar>(
    ev: &Evaluation<T>,
    at: impl Into<crate::At>,
    name: &StableName,
    kind: crate::VarKind,
    tol: geom_core::Tol,
) -> Result<Result<Option<crate::pose::PoseValue<T>>, crate::NodeErrorKind>, InterrogateError> {
    let (body, ent) = entity_in(ev, at, name)?;
    Ok(crate::eval::entity_pose(body, ent.key, kind, tol))
}

/// **Which flag or pivot does the flat face I selected give with the
/// entity beside it?** — what a pose definition reading the two evaluates
/// to, by the evaluator's own read, in the first one's space: a flag off a
/// face and its edge ([`crate::pose::PoseDef::Flag`]) or off two faces, the
/// first cut by the second ([`crate::pose::PoseDef::Cut`]), and a pivot off
/// a face and its vertex ([`crate::pose::PoseDef::PivotAt`]). `Ok(None)`
/// where no definition of `kind` reads two such entities.
///
/// As [`entity_pose`], what an authoring surface shows of a pick before it
/// is written. The two are entities of one space, as for
/// [`entity_measure`].
///
/// # Errors
///
/// The outer refusal is a name's, as [`entity_pose`]'s, the first's before
/// the second's. The inner one is what the definition would fail with: a
/// curved face ([`crate::pose::PoseReadFault::NotPlanar`]), an edge or a
/// vertex that is none of the face's
/// ([`crate::pose::PoseReadFault::NotOfTheFace`]), or two parallel planes
/// ([`crate::NodeErrorKind::PoseDegenerate`]).
#[allow(clippy::type_complexity)]
pub fn entity_pose_beside<T: topo::AtRestPolicy + crate::mate::SolveScalar>(
    ev: &Evaluation<T>,
    [(face, face_name), (beside, beside_name)]: [(crate::At, &StableName); 2],
    kind: crate::VarKind,
    tol: geom_core::Tol,
) -> Result<Result<Option<crate::pose::PoseValue<T>>, crate::NodeErrorKind>, InterrogateError> {
    let (framed, face_in) = entity_in(ev, face, face_name)?;
    let (other, cell_in) = entity_in(ev, beside, beside_name)?;
    // One variable's one body, as the evaluator holds it: two copies of a
    // body share its cells, and an edge of one bounds no face of the other.
    let read = |at, body| Ok::<_, InterrogateError>((table_at(ev, at)?.0, body));
    let one_body = read(face, face_in.body)? == read(beside, cell_in.body)?;
    let cells = [(framed, face_in.key), (other, cell_in.key)];
    Ok(crate::eval::entity_pose_beside(cells, one_body, kind, tol))
}

/// **Which way does the flat face this edge bounds face?** — its outward
/// normal, in the variable's space, beside the edge's own axis
/// ([`edge_frame`]), where exactly one of the two faces the edge bounds is
/// flat; `None` where neither is, or both are.
///
/// What an authoring surface sets two rims against each other by.
///
/// # Errors
///
/// As [`edge_frame`]'s.
pub fn edge_facing<T: topo::AtRestPolicy + Decide>(
    ev: &Evaluation<T>,
    at: impl Into<crate::At>,
    name: &StableName,
) -> Result<Option<geom_core::Vec3<T>>, InterrogateError> {
    let (framed, edge) = entity_in(ev, at, name)?;
    let Some(edge) = EntityKey::edge(edge.key) else {
        return Ok(None);
    };
    let body = framed.body();
    let (a, b) = readback::edge_sides(body, edge)?.faces();
    let mut flat = Vec::new();
    for face in [a, b] {
        if readback::face_carrier_kind(body, face)? == geom::SurfaceKind::Plane {
            flat.push(face);
        }
    }
    let [face] = flat[..] else {
        return Ok(None);
    };
    let at = readback::face_pose(body, face)?;
    let normal = geom_brep::OutwardNormal::from_chart(at.axis, at.sense).vec();
    Ok(Some(match framed.frame().map() {
        None => normal,
        Some(map) => map.transform_vec(normal),
    }))
}

/// **What does `measure` read between the two entities I selected?** —
/// the number a [`crate::Node::Measure`] over them evaluates to, by the
/// evaluator's own read at the same tolerance, in the order given.
///
/// What an authoring surface asks before a measure is written: whether
/// the pair has a reading at all, and what it is.
///
/// The two are entities of one space, as the edit door holds a
/// measure's references to be
/// ([`Doc::space_of`](crate::Doc::space_of)): an evaluation does not say
/// which space a body is in, so the caller asks the document.
///
/// # Errors
///
/// The outer refusal is a name's, as [`entity_pose`]'s, the first's
/// before the second's. The inner one is the measure's, unaltered: what
/// its node would fail with, two planes that are not parallel
/// ([`crate::NodeErrorKind::MeasureNotParallel`]) among them.
#[allow(clippy::type_complexity)]
pub fn entity_measure<T: topo::AtRestPolicy + crate::mate::SolveScalar>(
    ev: &Evaluation<T>,
    measure: crate::PairMeasure,
    [(a, a_name), (b, b_name)]: [(crate::At, &StableName); 2],
    tol: geom_core::Tol,
) -> Result<Result<T, crate::NodeErrorKind>, InterrogateError> {
    let cells = [entity_in(ev, a, a_name)?, entity_in(ev, b, b_name)?];
    Ok(crate::eval::measure_between(measure, cells, tol))
}

/// **How far apart do the axes of the two round faces I selected stand?**,
/// beside the first: the number a [`crate::MeasurePrimitive::axes_apart`]
/// over them evaluates to, by the evaluator's own read, as
/// [`entity_measure`] asks a measure of two cells.
///
/// # Errors
///
/// As [`entity_measure`]'s: a name's, and inside it the measure's.
#[allow(clippy::type_complexity)]
pub fn entity_axes_apart<T: topo::AtRestPolicy + crate::mate::SolveScalar>(
    ev: &Evaluation<T>,
    [(of, of_name), (from, from_name)]: [(crate::At, &StableName); 2],
    tol: geom_core::Tol,
) -> Result<Result<T, crate::NodeErrorKind>, InterrogateError> {
    let cells = [entity_in(ev, of, of_name)?, entity_in(ev, from, from_name)?];
    Ok(crate::eval::axes_apart_between(cells, tol))
}

/// **Whether two faces I selected would share area, once the body of the
/// first is moved by `motion`**: asked of two that then lie on one carrier,
/// whether they face one way, as two sides brought level do, or each other,
/// as a foot and what it rests on. Each body lies behind its own face, so two
/// that face one way and share area put one body in the other.
///
/// Holes and curved edges are read as they are ([`topo::region_meeting`]).
/// `motion` moves `a`'s body in the space that it is read in, which is `b`'s
/// too. `None` where the two do not lie on one carrier, or the tolerance or a
/// reading decides neither.
///
/// # Errors
///
/// As [`face_frame`]'s, for either name.
pub fn faces_share_area(
    ev: &Evaluation<f64>,
    (a, a_name): (impl Into<crate::At>, &StableName),
    (b, b_name): (impl Into<crate::At>, &StableName),
    motion: &geom_core::RigidMotion<f64>,
    tol: geom_core::Tol,
) -> Result<Option<bool>, InterrogateError> {
    let face = |entity: crate::names::EntityRef, name: &StableName| match entity.key {
        EntityKey::Face(face) => Ok(face),
        _ => Err(InterrogateError::WrongKind {
            wanted: EntityKind::Face,
            found: name.kind,
        }),
    };
    let (own, entity) = entity_in(ev, a, a_name)?;
    let own_face = face(entity, a_name)?;
    let (met, entity) = entity_in(ev, b, b_name)?;
    let met_face = face(entity, b_name)?;
    let read = || {
        let band = geom_core::Band::linear(tol).ok()?;
        let into = met.relative(&own.moved(motion).ok()?).ok()?;
        let held = match into {
            Some(into) => own.holding().moved(&into, tol).ok()?,
            None => own.holding().clone(),
        };
        let lie = topo::boolean::rest_pair_verdict(&held, own_face, met.body(), met_face, band);
        let opposed = match lie.ok()? {
            topo::RestVerdict::Rest(_) => true,
            topo::RestVerdict::Ruled(by) if by.row == topo::RestRow::SensesAligned => false,
            topo::RestVerdict::Ruled(_) => return None,
        };
        topo::region_meeting(
            topo::CarrierRegion::new(&held, topo::RegionCell::Face(own_face), opposed),
            topo::CarrierRegion::face(met.body(), met_face),
            band,
        )
        .ok()?
        .at_least(topo::RegionMeets::Area)
        .ok()
    };
    Ok(read())
}

/// The face, edge or vertex `name` names in the table `at` names, and
/// the body it is in.
///
/// # Errors
///
/// As [`face_frame`]'s, for a name of any kind but a whole body's.
fn entity_in<'e, T: topo::AtRestPolicy + Decide>(
    ev: &'e Evaluation<T>,
    at: impl Into<crate::At>,
    name: &StableName,
) -> Result<(&'e crate::eval::Framed<T>, crate::names::EntityRef), InterrogateError> {
    let (var, table) = table_at(ev, at)?;
    let keyed = match name.kind {
        EntityKind::Face => key_in::<topo::FaceKey>(table, name).map(|(i, k)| (i, k.entity())),
        EntityKind::Edge => key_in::<topo::EdgeKey>(table, name).map(|(i, k)| (i, k.entity())),
        EntityKind::Vertex => key_in::<topo::VertexKey>(table, name).map(|(i, k)| (i, k.entity())),
        EntityKind::Body => return Err(InterrogateError::WholeBody),
    };
    let (body, key) = keyed.map_err(|refusal| refusal.at(name.kind))?;
    let framed = ev.read_body(var, body)??;
    Ok((framed, crate::names::EntityRef { body, key }))
}

/// **What kind of carrier is the edge I selected?** — the named
/// edge's [`CurveKind`] tag, as of THIS evaluation, through the same
/// node ladder [`edge_frame`] walks, and [`face_carrier_kind`]'s
/// edge-side twin.
///
/// A tag read, never a verdict: "is this edge straight" is
/// `edge_carrier_kind(..)? == CurveKind::Line`, the exact comparison
/// `select_where`'s curve-kind filter already makes, with no number
/// consulted. It answers where [`edge_frame`] cannot — a NURBS
/// carrier fixes no frame and still has a kind — and the kernel
/// refusals are a dangling key and null-edge scaffolding (see
/// [`readback::edge_carrier_kind`]).
///
/// # Errors
///
/// As [`face_frame`]: the node's standing, `NoSuchName`, `WrongKind` for
/// a non-edge name, `Ambiguous`, and the wrapped [`ReadbackError`].
pub fn edge_carrier_kind<T: topo::AtRestPolicy + Decide>(
    ev: &Evaluation<T>,
    at: impl Into<crate::At>,
    name: &StableName,
) -> Result<CurveKind, InterrogateError> {
    read(ev, at.into(), name, readback::edge_carrier_kind)
}

/// **Where is the vertex I selected?** — the named vertex's stored
/// position, as of THIS evaluation.
///
/// # Errors
///
/// As [`face_frame`], with `WrongKind` for a non-vertex name.
pub fn vertex_position<T: topo::AtRestPolicy + Decide>(
    ev: &Evaluation<T>,
    at: impl Into<crate::At>,
    name: &StableName,
) -> Result<geom_core::Point3<T>, InterrogateError> {
    read(ev, at.into(), name, readback::vertex_point)
}

/// A named vertex, with its stored position.
type Corner<T> = (StableName, geom_core::Point3<T>);

/// One edge of a boundary ([`boundary_corners`]).
#[derive(Debug, Clone)]
pub struct BoundaryEdge<T: geom_core::Real> {
    /// Its two ends, each with its position.
    pub ends: [Corner<T>; 2],
    /// The centre of the circle it runs along; `None` for any other
    /// curve.
    pub centre: Option<geom_core::Point3<T>>,
}

/// **The boundary of the face or the edge I selected, edge by edge**:
/// the two ends of each edge round a face in its loops' order, or of the
/// edge itself, as of THIS evaluation; a closed edge's two ends are one.
/// An edge with an end that has no name of its own (none, or one of a
/// tie) is left out: no reference could name it.
///
/// `member` reads one member of the family `at` names, at its index
/// values, `of` and the ends in the member's own names
/// ([`member_table`]); empty reads `at` itself. A position is in the
/// variable's space, as [`vertex_position`]'s is.
///
/// # Errors
///
/// As [`face_frame`], with [`InterrogateError::NoSuchName`] where no
/// member stands at `member`.
pub fn boundary_corners<T: topo::AtRestPolicy + Decide>(
    ev: &Evaluation<T>,
    at: impl Into<crate::At>,
    member: &[u32],
    of: &StableName,
) -> Result<Vec<BoundaryEdge<T>>, InterrogateError> {
    let at = at.into();
    let (var, place, table) = if member.is_empty() {
        let (var, table) = table_at(ev, at)?;
        (var, None, table)
    } else {
        let (var, place, table) =
            member_table(ev, at, member).ok_or(InterrogateError::NoSuchName)?;
        (var, Some(place), table)
    };
    // One of the two is read, by the kind of `of`.
    let (index, edge, face) = if of.kind == EntityKind::Edge {
        let (index, key) = key_in::<topo::entity::EdgeKey>(table, of)
            .map_err(|refusal| refusal.at(EntityKind::Edge))?;
        (index, Some(key), None)
    } else {
        let (index, key) = key_in::<topo::entity::FaceKey>(table, of)
            .map_err(|refusal| refusal.at(EntityKind::Face))?;
        (index, None, Some(key))
    };
    let framed = ev.read_body(var, place.unwrap_or(index))??;
    let body = framed.body();
    let round = face
        .into_iter()
        .flat_map(|face| super::emit::face_half_edges(body, face))
        .filter_map(|half| Some(body.get_half_edge(half)?.edge));
    let edges: Vec<_> = edge
        .into_iter()
        .chain(round)
        .map(|edge| {
            let ends = <[topo::entity::VertexKey; 2]>::from(super::emit::edge_ends(body, edge));
            (edge, ends)
        })
        .collect();
    let named = |vertex| {
        let name = table.name_of(&crate::names::EntityRef {
            body: index,
            key: EntityKey::Vertex(vertex),
        })?;
        (!table.is_tied(name)).then(|| name.clone())
    };
    let carried = |at| match framed.frame().map() {
        None => at,
        Some(map) => map.transform_point(at),
    };
    let placed = |vertex| Ok::<_, InterrogateError>(carried(readback::vertex_point(body, vertex)?));
    let centre = |edge| {
        let round = readback::edge_carrier_kind(body, edge)? == CurveKind::Circle;
        let at = round.then(|| readback::edge_pose(body, edge)).transpose()?;
        Ok::<_, InterrogateError>(at.map(|pose| carried(pose.origin)))
    };
    edges
        .into_iter()
        .filter_map(|(edge, [a, b])| Some((edge, [(named(a)?, a), (named(b)?, b)])))
        .map(|(edge, [(a, at_a), (b, at_b)])| {
            Ok(BoundaryEdge {
                ends: [(a, placed(at_a)?), (b, placed(at_b)?)],
                centre: centre(edge)?,
            })
        })
        .collect()
}

/// **Where an entity IS**, in ONE point, for any entity kind — the
/// position the geometric selector's decided
/// [`PlaneDistance`](super::GeomPred::PlaneDistance) atom measures.
///
/// It nominates nothing new: a vertex answers with its stored
/// position, an edge and a face with their carrier frame ORIGIN —
/// the same points [`vertex_position`], [`edge_frame`] and
/// [`face_frame`] already hand out. The U5 refusals travel with them
/// (a NURBS face has no canonical frame and refuses; a whole-body
/// name has no point at all), which is what keeps an unreadable
/// candidate a typed refusal instead of a silent drop from a result
/// set.
///
/// Takes the resolved `(body, key)` rather than a name, because the
/// tied-name rule (GS-Q4) must measure EVERY candidate of a tie —
/// which the name-level doors deliberately refuse to do.
///
/// The point is the pose's `origin`, which is the CARRIER's
/// distinguished point and need not lie on the entity: a spiric edge
/// answers its torus's centre, `≥ R − r − |offset|` off the curve
/// (`readback::edge_pose`), exactly as a planar face answers its
/// plane's origin.
///
/// # Errors
///
/// [`InterrogateError::WholeBody`] for a body key; the wrapped
/// [`ReadbackError`] for an uncertified or frameless carrier.
pub(crate) fn entity_point<T: Decide>(
    body: &Body<T>,
    key: EntityKey,
) -> Result<geom_core::Point3<T>, InterrogateError> {
    match key {
        EntityKey::Vertex(v) => Ok(readback::vertex_point(body, v)?),
        EntityKey::Edge(e) => Ok(readback::edge_pose(body, e)?.origin),
        EntityKey::Face(f) => Ok(readback::face_pose(body, f)?.origin),
        EntityKey::Body => Err(InterrogateError::WholeBody),
    }
}

/// **Name → the one kernel read** — the body every door above is,
/// with the door's own kernel function as its only argument.
///
/// The five public names each resolve a name, check that what it
/// denotes is the kind that door reads, and hand the arena key to one
/// `topo::readback` function. That is one shape, and it is written
/// here once: a sixth read door is a delegate line, not a sixth copy
/// of the ladder, and the `WrongKind` refusal cannot drift between
/// doors because there is one site that builds it. The TABLE's half
/// of the ladder ([`key_in`]) is its own door, for a reader that holds
/// a table and a body but no evaluation node (a mated part's cached
/// product, read for a face-based mate frame).
///
/// # Errors
///
/// The node's standing, then `NoSuchName`/`WrongKind`/`WholeBody`/`Ambiguous`
/// through [`key_in`], which asks them in that order, then the output
/// body, and the wrapped [`ReadbackError`] the kernel door refuses with.
fn read<T: topo::AtRestPolicy + Decide, K: Denoted, R: InItsSpace<T>>(
    ev: &Evaluation<T>,
    at: crate::At,
    name: &StableName,
    door: fn(&Body<T>, K) -> Result<R, ReadbackError>,
) -> Result<R, InterrogateError> {
    let (var, table) = table_at(ev, at)?;
    let (index, key) = key_in::<K>(table, name).map_err(|refusal| refusal.at(K::KIND))?;
    let body = ev.read_body(var, index)??;
    let answer = door(body.body(), key)?;
    Ok(match body.frame().map() {
        None => answer,
        Some(map) => answer.moved_by(map),
    })
}

/// **A readback's answer in its variable's space**: a position or a pose
/// moved by the body's frame, a kind as it is. A door answers where the
/// variable's body stands, whatever frame it computed in.
pub(crate) trait InItsSpace<T: geom_core::Real> {
    /// The answer, read in the body's coordinates, moved by `map` into
    /// its space's.
    #[must_use]
    fn moved_by(self, map: &geom_core::RigidMotion<T>) -> Self;
}

impl<T: geom_core::Real> InItsSpace<T> for geom_core::Point3<T> {
    fn moved_by(self, map: &geom_core::RigidMotion<T>) -> Self {
        map.transform_point(self)
    }
}

impl<T: geom_core::Real> InItsSpace<T> for Pose<T> {
    fn moved_by(self, map: &geom_core::RigidMotion<T>) -> Self {
        Self {
            origin: map.transform_point(self.origin),
            axis: map.transform_vec(self.axis),
            u_ref: self.u_ref.map(|u| map.transform_vec(u)),
            sense: self.sense,
        }
    }
}

impl<T: geom_core::Real> InItsSpace<T> for SurfaceKind {
    fn moved_by(self, _: &geom_core::RigidMotion<T>) -> Self {
        self
    }
}

impl<T: geom_core::Real> InItsSpace<T> for CurveKind {
    fn moved_by(self, _: &geom_core::RigidMotion<T>) -> Self {
        self
    }
}

/// **The table `at` names, and its variable** — the readers' one way
/// to a table ([`Evaluation::table`]).
///
/// # Errors
///
/// The node's standing; [`InterrogateError::SeveralOutputs`] for a node
/// named alone whose outputs carry names apart; `NoSuchName` for a read
/// no output of the evaluated document defines.
pub(crate) fn table_at<T: topo::AtRestPolicy + Decide>(
    ev: &Evaluation<T>,
    at: impl Into<crate::At>,
) -> Result<(crate::VarId, &super::NameTable), InterrogateError> {
    let at = at.into();
    let node = match at {
        crate::At::Node(node) => node,
        crate::At::Read(var) => ev.read_port(var).ok_or(InterrogateError::NoSuchName)?.0,
    };
    // A family evaluated once per member answers through its variable:
    // the family of bodies its port yields.
    ev.built(node)?;
    let var = ev
        .at_var(at)
        .ok_or(InterrogateError::SeveralOutputs { node })?;
    let table = ev.table(var).ok_or(InterrogateError::NoSuchName)?;
    Ok((var, table))
}

/// **One member of the family `at` names, at the index values
/// `member`** (REFERENCES DM3, `xs[i]`): the family's variable, the
/// member's place among the family's bodies, and the member's own
/// table, whose names are the member's — the names a read of the
/// member answers. `None` where `at` names no family, or no member
/// stands at `member`.
pub fn member_table<'e, T: topo::AtRestPolicy + Decide>(
    ev: &'e Evaluation<T>,
    at: impl Into<crate::At>,
    member: &[u32],
) -> Option<(crate::VarId, u32, &'e super::NameTable)> {
    let (var, place, own) = member_value(ev, at, member)?;
    let (_, port) = ev.read_port(var)?;
    Some((var, place, own.output(port)?.table()))
}

/// **The value of one member of the family `at` names, at the index
/// values `member`**: the family's variable, the member's place among
/// its bodies, and the member's value — its body, its own table, its
/// motion. The one lookup of a member read (`xs[i]`); `None` where `at`
/// names no family, or no member stands at `member`.
pub(crate) fn member_value<'e, T: topo::AtRestPolicy + Decide>(
    ev: &'e Evaluation<T>,
    at: impl Into<crate::At>,
    member: &[u32],
) -> Option<(crate::VarId, u32, &'e crate::eval::NodeValue<T>)> {
    let (var, _) = table_at(ev, at).ok()?;
    let members = &ev.stand(ev.read_port(var)?.0).ok()?.family()?.members;
    let place = members.position(member)?;
    Some((var, u32::try_from(place).ok()?, &members.members[place].1))
}

/// **The member of the family `at` names that an entity of its table
/// is in, and the member's own name for it**: the entity `name` names
/// in the family's table, found by its key in the own table of the
/// member at its place ([`member_table`]). What a read of one member
/// selects it by: the member's index values, `xs[i]`, and that name.
/// `None` where `at` names no family, or `name` no one entity of it.
pub fn member_entity<T: topo::AtRestPolicy + Decide>(
    ev: &Evaluation<T>,
    at: impl Into<crate::At>,
    name: &StableName,
) -> Option<(Vec<u32>, StableName)> {
    let (var, table) = table_at(ev, at).ok()?;
    let Some(Entry::Unique(ent)) = table.denotes(name) else {
        return None;
    };
    let (node, port) = ev.read_port(var)?;
    let (values, own) = ev
        .stand(node)
        .ok()?
        .family()?
        .members
        .members
        .get(ent.body as usize)?;
    let own = own
        .output(port)?
        .table()
        .name_of(&crate::names::EntityRef {
            body: 0,
            key: ent.key,
        })?;
    Some((values.clone(), own.clone()))
}

/// **The family's name for the entity a member's own name names**:
/// [`member_entity`]'s inverse, the entity `own` names in the own table
/// of the member at `member` ([`member_table`]), found by its key at the
/// member's place in the family's table. `None` where no member stands
/// there, or `own` names no one entity of it.
pub fn family_entity<T: topo::AtRestPolicy + Decide>(
    ev: &Evaluation<T>,
    at: impl Into<crate::At>,
    member: &[u32],
    own: &StableName,
) -> Option<StableName> {
    let (var, place, table) = member_table(ev, at, member)?;
    let Some(Entry::Unique(ent)) = table.denotes(own) else {
        return None;
    };
    ev.table(var)?
        .name_of(&crate::names::EntityRef {
            body: place,
            key: ent.key,
        })
        .cloned()
}

/// **What a name table answers a read door, where it answers no key**
/// — the table's rungs of [`read`]'s ladder, without the node's: the
/// kind that differs between two readers is the one they each ask for,
/// so it is handed in ([`TableRefusal::at`]) rather than stored.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum TableRefusal {
    /// The name denotes nothing in the table
    /// ([`NameTable::denotes`](crate::names::NameTable::denotes)).
    NoSuchName,
    /// The name, or the row's key, is of another kind than the door
    /// reads.
    Kind {
        /// What it is instead.
        found: EntityKind,
    },
    /// The name is an N2 tie.
    Ambiguous {
        /// How many entities answer to it.
        candidates: usize,
    },
}

impl TableRefusal {
    /// The refusal in [`InterrogateError`]'s voice, for a door that
    /// reads `wanted`.
    fn at(self, wanted: EntityKind) -> InterrogateError {
        match self {
            Self::NoSuchName => InterrogateError::NoSuchName,
            Self::Kind { found } => kind_mismatch(wanted, found),
            Self::Ambiguous { candidates } => InterrogateError::Ambiguous { candidates },
        }
    }
}

/// **Name → (the output body's index, the key of the kind a door
/// reads)** in one name table — the table's half of every read door's
/// ladder, and the door a reader holding a table but no evaluation node
/// takes (`eval`'s face pose over a mated part's cached product). The
/// arena key is produced and consumed inside this crate — that
/// confinement is the whole point of the module.
///
/// **KIND BEFORE MULTIPLICITY.** A name that denotes another kind
/// than the door reads is refused `Kind` before the tie is looked at:
/// an edge name handed to a face door is not readable however few
/// entities answer to it, so narrowing it is no recourse and
/// `Ambiguous` would be the wrong word for the fault. The kind is the
/// NAME's, which the table makes every candidate's kind — every
/// `NameTable` door that seats a row refuses one whose name's kind is
/// not its key's — so a tie answers this as readily as a unique row
/// does.
/// `NoSuchName` still outranks it: nothing is said about what a name
/// denotes here until the table answers to it.
///
/// A unique row's KEY of another kind than its name's is that seating
/// rule broken: asserted in debug, and answered in release as what the
/// key is, the one place the two can disagree.
pub(crate) fn key_in<K: Denoted>(
    table: &crate::names::NameTable,
    name: &StableName,
) -> Result<(u32, K), TableRefusal> {
    let Some(entry) = table.denotes(name) else {
        return Err(TableRefusal::NoSuchName);
    };
    if name.kind != K::KIND {
        return Err(TableRefusal::Kind { found: name.kind });
    }
    let ent = match entry {
        Entry::Unique(e) => *e,
        Entry::Tied(candidates) => {
            return Err(TableRefusal::Ambiguous {
                candidates: candidates.len(),
            });
        }
    };
    match K::of(ent.key) {
        Some(k) => Ok((ent.body, k)),
        None => {
            debug_assert!(
                false,
                "the table holds a key whose kind is not its name's: \
                 every `NameTable` door that seats a row admits it only at \
                 its name's kind"
            );
            Err(TableRefusal::Kind {
                found: ent.key.kind(),
            })
        }
    }
}

/// **An arena key kind a read door takes**, and the two facts [`read`]
/// needs about it: which [`EntityKind`] a name must denote to reach
/// that door, and the key itself where a resolved [`EntityKey`] holds
/// one.
///
/// The projections are exhaustive with no wildcard arm, so a fifth
/// entity kind fails to compile here rather than resolving to `None`
/// and refusing at run time.
pub(crate) trait Denoted: Copy {
    /// The kind a door reading this key asks for.
    const KIND: EntityKind;
    /// This kind's key, where the resolved entity is of this kind.
    fn of(key: EntityKey) -> Option<Self>;
    /// The key as an entity key, the inverse of [`Self::of`].
    fn entity(self) -> EntityKey;
}

impl Denoted for topo::FaceKey {
    const KIND: EntityKind = EntityKind::Face;
    fn of(key: EntityKey) -> Option<Self> {
        match key {
            EntityKey::Face(f) => Some(f),
            EntityKey::Body | EntityKey::Edge(_) | EntityKey::Vertex(_) => None,
        }
    }
    fn entity(self) -> EntityKey {
        EntityKey::Face(self)
    }
}

impl Denoted for topo::EdgeKey {
    const KIND: EntityKind = EntityKind::Edge;
    fn of(key: EntityKey) -> Option<Self> {
        match key {
            EntityKey::Edge(e) => Some(e),
            EntityKey::Body | EntityKey::Face(_) | EntityKey::Vertex(_) => None,
        }
    }
    fn entity(self) -> EntityKey {
        EntityKey::Edge(self)
    }
}

impl Denoted for topo::VertexKey {
    const KIND: EntityKind = EntityKind::Vertex;
    fn of(key: EntityKey) -> Option<Self> {
        match key {
            EntityKey::Vertex(v) => Some(v),
            EntityKey::Body | EntityKey::Face(_) | EntityKey::Edge(_) => None,
        }
    }
    fn entity(self) -> EntityKey {
        EntityKey::Vertex(self)
    }
}

/// The kind refusal, with `Body` broken out: a whole body has no
/// frame at all, which is a different fact from "wrong kind of
/// entity".
fn kind_mismatch(wanted: EntityKind, found: EntityKind) -> InterrogateError {
    match found {
        EntityKind::Body => InterrogateError::WholeBody,
        other => InterrogateError::WrongKind {
            wanted,
            found: other,
        },
    }
}

/// **The node `at`'s output body at `index`**, read as a selection's
/// index reads it: a value's by [`output_body`], a family's by
/// [`family_output_body`]. The outer `Err` is the node's standing where
/// it built nothing.
pub(crate) fn node_output_body<T: topo::AtRestPolicy + Decide>(
    ev: &Evaluation<T>,
    at: RecipeNodeId,
    index: u32,
) -> Result<Result<&crate::eval::Framed<T>, InterrogateError>, NodeStanding> {
    match ev.usable(at) {
        Ok(value) => Ok(output_body(&value.payload, index)),
        Err(NodeStanding::Members { node }) => match ev.stand(node) {
            Ok(crate::eval::Stand::Family(family)) => Ok(family_output_body(family, index)),
            _ => unreachable!("a `Members` standing stands as a family"),
        },
        Err(standing) => Err(standing),
    }
}

/// **A family's output body at `index`**: the body at the place and the
/// port that index is at ([`crate::eval::FamilyResult::read_at`]), of the
/// family of bodies that port yields through the one door
/// ([`crate::eval::FamilyResult::bodies`]) — a family of bodies' members
/// by member index, a family of splits' halves member by member, as
/// [`output_body`] orders a value's bodies. A measure's members hold no
/// body, so its family carries none an index reads. An empty member holds
/// no body at its place, as an empty half holds none at its port.
pub(crate) fn family_output_body<T: topo::AtRestPolicy + Decide>(
    family: &crate::eval::FamilyResult<T>,
    index: u32,
) -> Result<&crate::eval::Framed<T>, InterrogateError> {
    let none = || InterrogateError::NoBodies {
        payload: family.kind_name(),
    };
    let (port, place) = family.read_at(index).ok_or_else(none)?;
    family
        .bodies(port)
        .map_err(|_| none())?
        .body_at(place)
        .ok_or(InterrogateError::NoSuchBody { index })
}

/// The node's output body at `index` — the same body ordering the
/// naming emission used (single-body ops: 0; a split's halves by
/// [`SplitHalf::output_body`]; a family's by [`family_output_body`]).
pub(crate) fn output_body<T: topo::AtRestPolicy + Decide>(
    payload: &ValuePayload<T>,
    index: u32,
) -> Result<&crate::eval::Framed<T>, InterrogateError> {
    let missing = || InterrogateError::NoSuchBody { index };
    let none = |payload| Err(InterrogateError::NoBodies { payload });
    match payload.one_body() {
        Some(Some(body)) if index == 0 => return Ok(body),
        Some(Some(_)) => return Err(missing()),
        Some(None) => return none("empty boolean"),
        None => {}
    }
    match payload {
        ValuePayload::Body(_) | ValuePayload::Boolean(_) => {
            unreachable!("`one_body` answers every one-body value")
        }
        // The half that owns `index` by `SplitHalf::output_body` (the
        // one definition of that mapping), if either does.
        ValuePayload::Split { above, below } => {
            let side = match SplitHalf::of_output_body(index) {
                Some(SplitHalf::Above) => above,
                Some(SplitHalf::Below) => below,
                None => return Err(missing()),
            };
            match side {
                SplitSide::Body(b) => Ok(b),
                SplitSide::Empty => Err(missing()),
            }
        }
        // The families that denote no body at all. A mate denotes
        // none, and interrogating one for geometry is the same category
        // error as interrogating a declaration — as is interrogating a
        // measurement or its verdict. The word is the payload's own
        // family word, so this arm cannot drift from the vocabulary
        // `ValuePayload::kind_name` speaks.
        ValuePayload::Profile(_)
        | ValuePayload::Path(_)
        | ValuePayload::Measure { .. }
        | ValuePayload::Assertion(_)
        | ValuePayload::Datum(_) => none(payload.kind_name()),
    }
}
