//! Persistent naming (M4 PR 3; NAMING-DESIGN N1–N4 made concrete —
//! ratified #74, binding).
//!
//! A [`StableName`] is a **derivation path**: the minting recipe node
//! plus an op-typed [`RolePath`] of closed-enum [`RoleSeg`]s (N1).
//! Names contain no floats, no arena keys, no bare enumeration
//! indices — geometry enters only as margined predicate VERDICTS
//! recorded in [`Qualifier`]s (N2), and the only integer payloads are
//! recipe-structural data (pattern `Instance(i)`) or a profile's own
//! combinatorial identities (locators — see [`role`](self), which
//! says which anchoring a published locator carries).
//!
//! The per-node [`NameTable`] (N4) is emitted EAGERLY by the wire
//! layer during evaluation — a mechanical, linear pass over each op's
//! output driven by kernel birth data (`Extruded`/`Revolved` maps,
//! `SplitNaming`, `BooleanNaming`, D5 provenance); nothing is ever
//! reconstructed by matching. Resolution (PR 4) is a table lookup.
//!
//! Layering (D1, G1): the kernel never sees a `StableName` — ops emit
//! birth facts; THIS module (editor-core) names things.

pub(crate) mod attribute;
mod borders;
mod canonical;
mod defer;
mod discriminate;
mod emit;
mod emit_blend;
mod emit_import;
mod emit_shell;
mod emit_sweep;
mod emit_topo;
mod emit_union;
mod geompred;
mod groups;
pub mod imported;
pub(crate) mod interrogate;
mod join_names;
mod least_root;
pub(crate) mod merged;
mod nest;
#[cfg(test)]
mod nest_reference;
mod placed;
mod plane_pieces;
pub(crate) mod role;
mod seam_pair;
mod select;
pub(crate) mod shared_lines;
mod split_crossings;
mod successor;
mod table;
mod tool_edges;
pub(crate) mod words;

pub use attribute::{CarriedAs, NameOrigin, SegOrigin, attribute, origin};
pub(crate) use defer::CarriedRows;
pub(crate) use discriminate::DECISION_WORDS;
pub use discriminate::NameRead;
#[cfg(debug_assertions)]
pub(crate) use emit::assert_own_bodies;
pub(crate) use emit::{AssembledMember, GRAFT_TOTAL, name_assemble, name_copy};
pub use emit::{
    CrossingSensesShape, DisagreeShape, JoinShape, NamingError, Numbered, RimShare, SeamSidesShape,
    SeamVertexShape, UnionNameShape, WayShape,
};
pub(crate) use emit::{
    binds, empty, finish, finish_shared, held_refusal_text, name_family, name_member, narrow,
    resolves_as, to_u32,
};
pub(crate) use emit_blend::name_blend;
pub(crate) use emit_import::name_import;
pub(crate) use emit_shell::name_shell;
pub(crate) use emit_sweep::{
    edge_at, name_extrude, name_loft, name_path_sweep, name_revolve, name_screw_sweep,
};
pub(crate) use emit_topo::{OperandCtx, Seat, name_boolean, name_split};
pub(crate) use emit_union::{
    Fold as UnionFold, Member as UnionMember, MemberCell, PairSenses as UnionPairSenses,
    collapse_name, collapse_table, cut_piece_view, flat, member_cells, member_slots, member_view,
    name_lone_member, name_union, pass_on_kept, repeated_member_view, try_member_cells,
};
pub use geompred::{
    Cmp, CurveKind, CurveKindSet, EdgeTurn, EdgeTurnSet, GeomPred, Lean, LeanSet, LeanUnread,
    SelectRefusal, SelectionRead, SurfaceKindSet, TurnUnread,
};
pub use groups::FragmentGroups;
pub use imported::ImportedCell;
pub use interrogate::{
    BoundaryEdge, Denotation, InterrogateError, boundary_corners, denotation, edge_carrier_kind,
    edge_facing, edge_frame, entity_measure, entity_pose, entity_pose_beside, face_carrier_kind,
    face_frame, faces_share_area, family_entity, member_entity, member_table, vertex_position,
};
pub(crate) use nest::HoldMut;
pub use nest::NameTextError;
pub(crate) use nest::{read_door, write_door};
pub use placed::PlacedPart;
pub(crate) use placed::{LeftOut, left_out, marked_through};
pub(crate) use role::Level;
#[cfg(any(test, feature = "test-support"))]
pub(crate) use role::read_edge;
pub use role::{
    CapEnd, EdgeTurnTo, EntityKind, FaceName, LoftFacing, LoftRim, MemberAt, MeridianEnd, NameRef,
    NotAFaceName, PartEnd, PieceRole, PieceRun, ProfileEdgeRef, ProfileVertexRef, Qualifier,
    RegionRef, RimSupport, RolePath, RoleSeg, RunLine, SectionCircle, Sense, SplitHalf, StableName,
    band, band_rim, carried, meridian_vertex,
};
pub(crate) use role::{
    Carry, PieceRoleWire, Referent, SegRewrite, SpelledIds, inert_seg, locator_seg, strut_seg,
};
pub(crate) use role::{FOLD_A, FOLD_B, FOLD_KEPT};
pub use role::{VerbatimEdge, verbatim_edge};
pub(crate) use role::{edge_line, fragment_tail_start, name_free_seg, wrapped_edge};
pub use select::{
    NamePat, OpGroup, SegPat, SegTag, Selector, Side, TagPat, one_body, select, select_member,
    select_where, select_where_member,
};
pub use successor::successors;
pub(crate) use successor::{Carries, recarried};
pub(crate) use table::EdgeDescent;
pub use table::{
    DuplicateName, EntityKey, EntityNamed, EntityRef, Entry, KindMismatch, NameTable,
    SeatingRefusal, ShortTie,
};
/// The kernel's contact vocabulary, re-exported so a refusal the recipe
/// layer renders quotes the kernel's own words.
pub use topo::{CONTACT_RECOURSE, ContactPair, ContactReach, ContactRefusal};
pub(crate) use words::said_at;
pub use words::{LeafRole, leaf_role, role_leaf};

/// **Every edge name of a node's output body, as of THIS evaluation**
/// — the materializer for an every-edge fillet selection (M6-5, the
/// F-a ruling).
///
/// [`crate::Node::Fillet`] has no "all edges" variant on purpose: a
/// selection is a frozen commitment, and a live "all" would silently
/// grow when an upstream edit adds an edge. This helper closes the gap
/// the honest way — it hands back the set as it stands, the caller
/// STORES it, and from then on it behaves like any other selection
/// (the growth path is [`crate::DocEdit::Rebind`]).
///
/// Returns the names in canonical order, ready for
/// [`crate::Node::fillet`]. Empty if `node` has no value, no table, or
/// no edges — the fillet's insert refuses an empty selection, so the
/// emptiness surfaces there rather than here.
pub fn all_edges<T: topo::AtRestPolicy + geom_core::Decide>(
    ev: &crate::eval::Evaluation<T>,
    at: impl Into<crate::At>,
) -> Vec<StableName> {
    all_of_kind(ev, at.into(), EntityKind::Edge)
}

/// **Every face name of a node's output body, as of THIS evaluation**
/// — [`all_edges`]'s sibling (LIB-U7 deliverable 1), same contract:
/// filter, sort, dedup; empty for a node with no value or no table.
pub fn all_faces<T: topo::AtRestPolicy + geom_core::Decide>(
    ev: &crate::eval::Evaluation<T>,
    at: impl Into<crate::At>,
) -> Vec<StableName> {
    all_of_kind(ev, at.into(), EntityKind::Face)
}

/// **Every vertex name of a node's output body, as of THIS
/// evaluation** — [`all_edges`]'s sibling, same contract.
pub fn all_vertices<T: topo::AtRestPolicy + geom_core::Decide>(
    ev: &crate::eval::Evaluation<T>,
    at: impl Into<crate::At>,
) -> Vec<StableName> {
    all_of_kind(ev, at.into(), EntityKind::Vertex)
}

/// **Every body name a node's evaluation carries, as of THIS
/// evaluation** — [`all_edges`]'s sibling, same contract. Usually one
/// row (a body-producing op mints one [`RoleSeg::OutputBody`]); a
/// family's members are the plural case. A split's halves are two
/// reads with a row each, and a split named alone has none.
pub fn all_bodies<T: topo::AtRestPolicy + geom_core::Decide>(
    ev: &crate::eval::Evaluation<T>,
    at: impl Into<crate::At>,
) -> Vec<StableName> {
    all_of_kind(ev, at.into(), EntityKind::Body)
}

/// The one body of all four materializers (they differ only in the
/// kind they keep): the node's table, filtered, in canonical order.
fn all_of_kind<T: topo::AtRestPolicy + geom_core::Decide>(
    ev: &crate::eval::Evaluation<T>,
    at: crate::At,
    kind: EntityKind,
) -> Vec<StableName> {
    // No value, no names: `select::select`'s doc.
    let Some(table) = ev.table_at(at) else {
        return Vec::new();
    };
    let mut out: Vec<StableName> = table
        .iter()
        .filter(|(name, _)| name.kind == kind && binds(name))
        .map(|(name, _)| name.clone())
        .collect();
    out.sort();
    out.dedup();
    out
}
