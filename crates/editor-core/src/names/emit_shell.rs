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
//! | `inner_edges`, an [`EdgeOrigin::Whole`] | the one twin of several edges | a [`RoleSeg::Merged`] set of their `Inner` names |
//! | `inner_edges`, an [`EdgeOrigin::PartOf`] | a piece of a run the inset parted anew | the run's name, one `Inner` or a `Merged` set, + `Fragment(Ends)` |
//! | `inner_vertices`, a [`VertexOrigin::Crossing`] | a corner only the cavity has | [`RoleSeg::Crossing`] of the cut's `Inner` name and the face's; the cut [`Sense::Enters`] what lies across where it ends, and [`Sense::Leaves`] it where it starts |
//! | `rims[i].rim` | the chart's annular rim face | [`RoleSeg::Rim`] of `sources[0]`'s name — `RimNaming::sources` preserves designation order, which is what makes "the first designated face" a fact of the record |
//! | `rims[i].sources[1..]`, where live | a seamed band's other branch faces | [`RoleSeg::Rim`] of each one's own name |
//! | `rims[i].ring_edges` / `ring_vertices` | the rim's ring | rows of `inner_edges` / `inner_vertices` verbatim, so `Inner` of the boundary edge — no second role |
//! | `rims[i].holes[j].face` | a promoted hole annulus, or the second band of a chart that wraps between two boundaries | [`RoleSeg::HoleRim`], `j` in pairing order |
//! | `rims[i].seam_pieces` | the pieces a band's divided seam became | each the divided edge's own name (its `From`, or its twin's `Inner` on a void) as a piece: its line + `Fragment(Ends)` (`emit_topo::name_edge_pieces`) |
//! | `dead` | nothing | nothing — a designated face's own name VANISHES |
//! | `edge_joins` | an edge the closing join made | its input edges' names: the one it covers, or a [`RoleSeg::Merged`] set of each covered edge's name by the rows above |
//!
//! Every surviving edge and vertex is a source entity carried through
//! ([`RoleSeg::From`]): the rim face keeps its designated face's
//! outer loop, so those edges are the operand's, and every other
//! surviving edge or vertex is the outer wall's — save a divided seam's
//! pieces, which its `seam_pieces` row names as pieces.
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

use topo::{Body, EdgeKey, EdgeOrigin, FaceKey, ShellNaming, VertexKey, VertexOrigin};

use super::defer::{TieRows, put as put_row, upstream_name};
use super::emit::{NamingError, ent, name1};
use super::role::{EntityKind, NameRef, RoleSeg, Sense, StableName};
use super::table::{EntityKey, NameTable};
use crate::node::RecipeNodeId;

/// The one segment of a twin's name, or of a set of twins'.
fn sole_seg(name: StableName) -> RoleSeg {
    let Ok([seg]) = <[RoleSeg; 1]>::try_from(name.path) else {
        unreachable!("a twin's name is one `Inner`, and a run's one `Merged` set of them")
    };
    seg
}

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
/// rim chart with no designated face, or an output entity that is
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

    // The rims come first so a designated face's twin — listed in
    // `inner` and then killed by the rim surgery — cannot claim the
    // rim's key: the rim IS the designated face's own key, and the
    // twin's key is a different, retired one, so neither collides; the
    // order only makes the read the record's own.
    for rim in &rec.rims {
        let Some(first) = rim.sources.first() else {
            unreachable!(
                "the shell recorded rim {:?} with no designated face, though a rim row is \
                 written per designated chart and lists the chart's faces",
                rim.rim
            );
        };
        let f = up_f(*first)?;
        put(
            EntityKey::Face(rim.rim),
            RoleSeg::Rim(f.name.clone()),
            f.tied,
        )?;
        // A seamed band keeps every face of its chart: each designated
        // face that survives besides the first is a branch of the same
        // rim, named for its own source.
        for &branch in &rim.sources[1..] {
            if branch != rim.rim && body.get_face(branch).is_some() {
                let b = up_f(branch)?;
                put(EntityKey::Face(branch), RoleSeg::Rim(b.name), b.tied)?;
            }
        }
        for (j, hole) in rim.holes.iter().enumerate() {
            put(
                EntityKey::Face(hole.face),
                RoleSeg::HoleRim {
                    of: f.name.clone(),
                    hole: super::emit::to_u32(
                        j,
                        "a shell rim's hole index, one per hole face of the body",
                    ),
                },
                f.tied,
            )?;
        }
    }
    // The twins. A designated face's twin is listed here too and dies
    // in the rim surgery; it never appears in the body, so its row is
    // read and never consulted. On a void designation the rim IS a
    // twin, and its rim role, minted above, is the one it carries.
    let rim_faces: BTreeSet<FaceKey> = rec.rims.iter().map(|rim| rim.rim).collect();
    for (twin, src) in &rec.inner {
        if rim_faces.contains(twin) {
            continue;
        }
        let s = up_f(*src)?;
        put(EntityKey::Face(*twin), RoleSeg::Inner(s.name), s.tied)?;
    }
    // The run of twins `sources` make: one edge's twin, or the flat set of
    // several.
    let twin_run = |sources: &[EdgeKey]| -> Result<(StableName, bool), NamingError> {
        let twins = sources
            .iter()
            .map(|&e| {
                let s = up_e(e)?;
                Ok((
                    name1(EntityKind::Edge, node, RoleSeg::Inner(s.name)),
                    s.tied,
                ))
            })
            .collect::<Result<Vec<_>, NamingError>>()?;
        Ok(super::join_names::joined_name(node, twins))
    };
    // A run the inset parted anew: its pieces are named once their ends
    // are, below.
    let mut parted: BTreeMap<&[EdgeKey], Vec<EdgeKey>> = BTreeMap::new();
    for (twin, origin) in &rec.inner_edges {
        if let EdgeOrigin::PartOf(run) = origin {
            if body.get_edge(*twin).is_some() {
                parted.entry(run).or_default().push(*twin);
            }
            continue;
        }
        let (name, tied) = twin_run(origin.edges())?;
        put(EntityKey::Edge(*twin), sole_seg(name), tied)?;
    }
    for (twin, origin) in &rec.inner_vertices {
        let (seg, tied) = match *origin {
            VertexOrigin::Vertex(src) => {
                let s = up_v(src)?;
                (RoleSeg::Inner(s.name), s.tied)
            }
            // The cut's twin meets a wall's twin, where the source's cut and
            // wall do not meet.
            VertexOrigin::Crossing { edge, face, starts } => {
                let (edge, tied) = twin_run(&[edge])?;
                let f = up_f(face)?;
                let face = name1(EntityKind::Face, node, RoleSeg::Inner(f.name));
                let seg = RoleSeg::Crossing {
                    edge: NameRef::new(edge),
                    face: NameRef::new(face),
                    sense: if starts { Sense::Leaves } else { Sense::Enters },
                };
                (seg, tied || f.tied)
            }
        };
        put(EntityKey::Vertex(*twin), seg, tied)?;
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
            None if parted.values().any(|run| run.contains(&m)) => {
                super::join_names::Member::Outright
            }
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
    // A DIVIDED seam's pieces are named as pieces once their ends are
    // named, below; the row pass skips them. Each source seam's pieces,
    // in the record's order, and the name the divided edge carried.
    let mut divided: BTreeMap<EdgeKey, (RoleSeg, bool, Vec<EdgeKey>)> = BTreeMap::new();
    for rim in &rec.rims {
        for &(piece, source) in &rim.seam_pieces {
            let entry = match divided.entry(source) {
                std::collections::btree_map::Entry::Occupied(o) => o.into_mut(),
                std::collections::btree_map::Entry::Vacant(v) => {
                    let u = up_e(source)?;
                    let seg = match rim.side {
                        topo::RimShell::Outer => RoleSeg::From {
                            read: target_read,
                            of: u.name,
                        },
                        topo::RimShell::Void => RoleSeg::Inner(u.name),
                    };
                    v.insert((seg, u.tied, Vec::new()))
                }
            };
            entry.2.push(piece);
        }
    }
    // A band's divided seam is one twin of its own already, so no edge is in
    // both.
    let pieces: BTreeSet<EdgeKey> = divided
        .values()
        .flat_map(|d| &d.2)
        .chain(parted.values().flatten())
        .copied()
        .collect();
    // The retired set, as a lookup: a key the construction RETIRED can
    // never be a survivor, whatever its arena says.
    let retired_f: BTreeSet<FaceKey> = rec.dead.faces.iter().copied().collect();
    let retired_e: BTreeSet<EdgeKey> = rec.dead.edges.iter().copied().collect();
    let retired_v: BTreeSet<VertexKey> = rec.dead.vertices.iter().copied().collect();
    // A surviving FACE has a row of its own to answer to: `outer`
    // lists every non-designated source face, result key first.
    let outer: BTreeSet<FaceKey> = rec.outer.iter().map(|&(result, _)| result).collect();
    for (kind, key) in rows {
        if matches!(key, EntityKey::Edge(e) if pieces.contains(&e)) {
            continue;
        }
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
    // Two stages: the pieces read their end vertices' names off the
    // table the first flush fills, and the second must precede the
    // totality check, which reads the table it drains into.
    tie.flush(&mut t)?;
    let mut named_pieces = super::emit_topo::EdgePieces::default();
    for (seg, tied, edges) in divided.into_values() {
        super::emit_topo::name_edge_pieces(
            &mut named_pieces,
            &t,
            tied,
            &name1(EntityKind::Edge, node, seg),
            (body, 0),
            &edges,
            super::emit_topo::Lone::Piece,
        );
    }
    for (run, edges) in parted {
        let (base, tied) = twin_run(run)?;
        super::emit_topo::name_edge_pieces(
            &mut named_pieces,
            &t,
            tied,
            &base,
            (body, 0),
            &edges,
            super::emit_topo::Lone::Piece,
        );
    }
    named_pieces.mint(&mut t, &mut tie)?;
    tie.flush(&mut t)?;
    let t = super::emit::finish(t, body, 0)?;
    Ok(Arc::new(t))
}
