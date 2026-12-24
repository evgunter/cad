//! **The shell naming emitter** — the hollowing verb's output, named
//! from BIRTH data, under the shelling node's id.
//!
//! The kernel hands over [`ShellNaming`]: rows written by the doors
//! themselves as they act, each naming the SOURCE entity the mint was
//! made for. This pass is a mechanical translation of those rows into
//! [`RoleSeg`]s — no geometry is read, nothing is matched. The record's
//! own reading order is the translation:
//!
//! | record row | result entity | role |
//! |---|---|---|
//! | `outer` (survivors keep operand keys) | outer wall face | [`RoleSeg::From`] |
//! | `inner`, `inner_edges`, `inner_vertices` | cavity twin | [`RoleSeg::Inner`] |
//! | `rims[i].ends[j].face`, on the whole outside of the opening | the rim | [`RoleSeg::Rim`] of `sources[0]`'s name — `RimNaming::sources` preserves designation order, which is what makes "the first designated face" a fact of the record |
//! | any other `rims[i].ends[j].face` | a face that some of the walls end in, or a hole's rim | [`RoleSeg::RimEnd`] of the names of the edges it stands on |
//! | an end on no edge, `rims[i].risers`, `rims[i].high_vertices` | the step where two walls end at different heights | [`RoleSeg::RimStep`] of the corner's name, a face, an edge and a vertex |
//! | `rims[i].struts` | an edge across the rim | [`RoleSeg::RimStrut`] of its corner's name and of the edges there whose ends it bounds |
//! | `rims[i].kept_corners` | the piece of an edge that a flat wall's end takes at a corner, and the vertex it ends at | [`RoleSeg::RimCorner`] of the corner's name |
//! | `rims[i].cut_edges` | what is left of that edge | [`RoleSeg::From`] of its own name |
//! | `rims[i].ring_edges` / `ring_vertices` | the rim's inner side | rows of `inner_edges` / `inner_vertices` verbatim, so `Inner` of the boundary edge — no second role |
//! | `dead` | nothing | nothing — a designated face's own name VANISHES |
//! | `edge_joins` | an edge the closing join made | its input edges' names: the one it covers, or a [`RoleSeg::Merged`] set of each covered edge's name by the rows above |
//!
//! Every surviving edge and vertex is a source entity carried through
//! ([`RoleSeg::From`]): the edges round an opening are the walls' own.
//!
//! # Covariance
//!
//! Every shell segment carries the source entity's OWN name from the
//! target's table, so a shell name is a function of the target's names.
//! When an upstream bump moves the target's names, these move with
//! them; when the bump changes nothing upstream, these are
//! bit-identical. The emitter contributes no independent judgment.
//!
//! # The provenance channels, and the totality that closes them
//!
//! An output entity is either a recorded mint or a survivor keeping its
//! source arena key. A would-be survivor whose key the record lists as
//! RETIRED panics: the arenas are slotmaps whose keys carry a version,
//! so a retired key is never reissued, and the guard is kept for the
//! reason `emit_blend` keeps its own — the property rests on another
//! crate's container choice. It sees only a retired key that is IN the
//! output; a retirement naming a key the construction minted with no
//! row and killed is in neither arena walked here, nor is a retired key
//! that a row mints and the result still carries, since the retired set
//! is consulted only for a key no row mints. The check of both is
//! `topo::shell_open`'s closing postcondition (`record_rooted`), which
//! still holds the operand: a `debug_assertions` one, which the release
//! profile keeps on (`Cargo.toml`). A survivor face
//! must additionally be an `outer` row: the record lists every
//! non-designated source face there, so a face that is neither minted
//! nor listed has no provenance and panics the same way. Anything that
//! is neither a survivor nor a recorded mint is
//! [`NamingError::MissingUpstream`], loudly; the final totality check ([`super::emit::finish`])
//! closes the other direction.
//!
//! # An upstream tie PROPAGATES (B1)
//!
//! Every upstream name comes through [`super::defer::upstream_name`],
//! and a name built from a tied upstream is deferred into
//! [`super::defer::TieRows`] rather than inserted one member at a time
//! — the blend emitter's rule, for the blend emitter's reason: tied
//! members carry the SAME name, so the flush hands the whole candidate
//! list to [`super::defer::narrow_into`] at once and `Duplicate` keeps
//! meaning what it says.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use topo::{Body, EdgeKey, FaceKey, ShellNaming, VertexKey};

use super::canonical::sorted_set;
use super::defer::{TieRows, put as put_row, upstream_name};
use super::emit::{NamingError, ent, name1};
use super::role::{EntityKind, RoleSeg, StableName};
use super::table::{EntityKey, NameTable};
use crate::node::RecipeNodeId;

/// Names one shell result.
///
/// `target` is the shell's single operand's table (body index 0),
/// `body` the shell output, `rec` its birth record.
///
/// # Errors
///
/// [`NamingError::MissingUpstream`] when a record (or a survivor) names
/// a source entity the target's table does not carry — a wiring bug;
/// [`NamingError::Duplicate`] on aliasing at insertion;
/// [`NamingError::Unnamed`] if the result is not covered.
///
/// # Panics
///
/// Where `rec` contradicts itself or `body`: an entity recorded twice, a
/// rim with no opened face, a step beside no strut, or an output entity that is
/// neither minted nor a survivor the record lists. `rec` is the shell
/// door's own record of `body`, written as it mutated, so each is a
/// kernel bug.
pub(crate) fn name_shell<T: geom_core::Real>(
    node: RecipeNodeId,
    target_node: RecipeNodeId,
    target_read: crate::VarId,
    target: &NameTable,
    body: &Body<T>,
    rec: &ShellNaming,
) -> Result<Arc<NameTable>, NamingError> {
    // Every upstream read goes through the deferral's own reader, so
    // the tie bit travels with the name it belongs to.
    let up = |key: EntityKey| upstream_name(target, target_node, ent(0, key));
    let up_f = |k: FaceKey| up(EntityKey::Face(k));
    let up_e = |k: EdgeKey| up(EntityKey::Edge(k));
    let up_v = |k: VertexKey| up(EntityKey::Vertex(k));

    // ---- The mints, by role. ----
    let mut minted: BTreeMap<EntityKey, (RoleSeg, bool)> = BTreeMap::new();
    let mut put = |key: EntityKey, seg: RoleSeg, tied: bool| -> Result<(), NamingError> {
        // Two records for one key is an emission bug, not a tie: the
        // doors mint each entity once.
        if minted.insert(key, (seg, tied)).is_some() {
            unreachable!(
                "the shell's record mints {key:?} twice, though the shell door mints each \
                 entity once and records it as it mints"
            );
        }
        Ok(())
    };

    // The rims come first: an end can wear an opened face's key or its
    // twin's, and the rim's role is the one it carries.
    let step = |corner: VertexKey| -> Result<(RoleSeg, bool), NamingError> {
        let v = up_v(corner)?;
        Ok((RoleSeg::RimStep { vertex: v.name }, v.tied))
    };
    // The names of a set of source edges, and whether any of them is tied.
    let up_edges = |edges: &[EdgeKey]| -> Result<(Vec<StableName>, bool), NamingError> {
        let mut names = Vec::with_capacity(edges.len());
        let mut tied = false;
        for &edge in edges {
            let u = up_e(edge)?;
            names.push((*u.name).clone());
            tied |= u.tied;
        }
        Ok((sorted_set(names), tied))
    };
    for rim in &rec.rims {
        let Some(&first) = rim.sources.first() else {
            unreachable!(
                "the shell recorded a rim with no opened face, though a rim row is written per \
                 opening and lists its faces: {rim:?}"
            );
        };
        // Each step's corner: the one its face shares with two struts.
        let corner_of = |face: FaceKey| {
            let on = |edge: EdgeKey| {
                body.get_edge(edge).is_some_and(|e| {
                    [e.he_plus, e.he_minus]
                        .into_iter()
                        .any(|he| body.face_of_half_edge(he) == Some(face))
                })
            };
            rim.struts.iter().find(|s| on(s.edge)).map(|s| s.corner)
        };
        for end in &rim.ends {
            let (seg, tied) = if end.outside {
                let f = up_f(first)?;
                (RoleSeg::Rim(f.name), f.tied)
            } else if end.edges.is_empty() {
                let Some(corner) = corner_of(end.face) else {
                    unreachable!(
                        "the shell recorded the step {end:?} beside no strut, though a step \
                         stands between two"
                    );
                };
                step(corner)?
            } else {
                let (edges, tied) = up_edges(&end.edges)?;
                (RoleSeg::RimEnd(edges), tied)
            };
            put(EntityKey::Face(end.face), seg, tied)?;
        }
        for &(edge, corner) in &rim.risers {
            let (seg, tied) = step(corner)?;
            put(EntityKey::Edge(edge), seg, tied)?;
        }
        for &(vertex, corner) in &rim.high_vertices {
            let (seg, tied) = step(corner)?;
            put(EntityKey::Vertex(vertex), seg, tied)?;
        }
        for strut in &rim.struts {
            let v = up_v(strut.corner)?;
            let (beside, tied) = up_edges(&strut.beside)?;
            put(
                EntityKey::Edge(strut.edge),
                RoleSeg::RimStrut {
                    vertex: v.name,
                    beside,
                },
                v.tied || tied,
            )?;
        }
        for kept in &rim.kept_corners {
            let v = up_v(kept.corner)?;
            let seg = RoleSeg::RimCorner { vertex: v.name };
            put(EntityKey::Edge(kept.edge), seg.clone(), v.tied)?;
            put(EntityKey::Vertex(kept.vertex), seg, v.tied)?;
        }
        for &(rest, source) in &rim.cut_edges {
            let e = up_e(source)?;
            let seg = RoleSeg::From {
                read: target_read,
                of: e.name,
            };
            put(EntityKey::Edge(rest), seg, e.tied)?;
        }
    }
    // The twins. A designated face's twin is listed here too and dies
    // in the rim surgery, or keeps its key as one of the rim's ends, whose
    // role, minted above, is the one it carries.
    let ends = rec.rims.iter().flat_map(|rim| &rim.ends);
    let rim_faces: BTreeSet<FaceKey> = ends.map(|end| end.face).collect();
    for (twin, src) in &rec.inner {
        if rim_faces.contains(twin) {
            continue;
        }
        let s = up_f(*src)?;
        put(EntityKey::Face(*twin), RoleSeg::Inner(s.name), s.tied)?;
    }
    for (twin, src) in &rec.inner_edges {
        let s = up_e(*src)?;
        put(EntityKey::Edge(*twin), RoleSeg::Inner(s.name), s.tied)?;
    }
    for (twin, src) in &rec.inner_vertices {
        let s = up_v(*src)?;
        put(EntityKey::Vertex(*twin), RoleSeg::Inner(s.name), s.tied)?;
    }

    // ---- The joins (`ShellNaming::edge_joins`). ----
    // The shell ends with the join, so an edge it made is named by the
    // input edges it covers (`join_names`), each read by the rows above:
    // `Inner` of its source for a cavity twin, the operand's own name for
    // a survivor. The killed vertex and the absorbed edge are no longer
    // in the body, so their rows are never consulted.
    let joined = super::join_names::name_joins(node, body, &rec.edge_joins, |m| {
        Ok(match minted.get(&EntityKey::Edge(m)) {
            Some((seg, tied)) => super::join_names::Member::Image {
                seg: seg.clone(),
                tied: *tied,
            },
            None => {
                let u = up_e(m)?;
                super::join_names::Member::Image {
                    seg: RoleSeg::From {
                        read: target_read,
                        of: u.name,
                    },
                    tied: u.tied,
                }
            }
        })
    })?;
    // The joined names replace whatever the rows gave the kept edge.
    minted.extend(joined);

    // ---- The table: the body row, then every output entity. ----
    let mut t = NameTable::new();
    let mut tie = TieRows::default();
    t.insert(
        name1(EntityKind::Body, node, RoleSeg::OutputBody),
        ent(0, EntityKey::Body),
    )?;
    let mut rows: Vec<(EntityKind, EntityKey)> = Vec::new();
    rows.extend(
        body.faces()
            .map(|(k, _)| (EntityKind::Face, EntityKey::Face(k))),
    );
    rows.extend(
        body.edges()
            .map(|(k, _)| (EntityKind::Edge, EntityKey::Edge(k))),
    );
    rows.extend(
        body.vertices()
            .map(|(k, _)| (EntityKind::Vertex, EntityKey::Vertex(k))),
    );
    // The retired set, as a lookup: a key the construction RETIRED can
    // never be a survivor, whatever its arena says.
    let retired_f: BTreeSet<FaceKey> = rec.dead.faces.iter().copied().collect();
    let retired_e: BTreeSet<EdgeKey> = rec.dead.edges.iter().copied().collect();
    let retired_v: BTreeSet<VertexKey> = rec.dead.vertices.iter().copied().collect();
    // A surviving FACE has a row of its own to answer to: `outer`
    // lists every non-designated source face, result key first.
    let outer: BTreeSet<FaceKey> = rec.outer.iter().map(|&(result, _)| result).collect();
    for (kind, key) in rows {
        let (seg, from_tie) = match minted.get(&key) {
            Some((seg, tied)) => (seg.clone(), *tied),
            None => {
                let (dead, listed) = match key {
                    EntityKey::Face(k) => (retired_f.contains(&k), outer.contains(&k)),
                    EntityKey::Edge(k) => (retired_e.contains(&k), true),
                    EntityKey::Vertex(k) => (retired_v.contains(&k), true),
                    EntityKey::Body => (false, true),
                };
                if dead {
                    unreachable!(
                        "output entity {key:?} is neither minted nor a survivor: the shell \
                         recorded its key as RETIRED, and a versioned arena never reissues one"
                    );
                }
                if !listed {
                    unreachable!(
                        "output face {key:?} is neither minted nor an `outer` row of the \
                         shell's record, which lists every face it did not designate"
                    );
                }
                let u = up(key)?;
                (
                    RoleSeg::From {
                        read: target_read,
                        of: u.name,
                    },
                    u.tied,
                )
            }
        };
        put_row(
            &mut t,
            &mut tie,
            from_tie,
            name1(kind, node, seg),
            ent(0, key),
        )?;
    }
    tie.flush(&mut t)?;
    let t = super::emit::finish(t, body, 0)?;
    Ok(Arc::new(t))
}
