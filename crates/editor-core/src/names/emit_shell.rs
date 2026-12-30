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
//! | `outer` (survivors keep operand keys) | outer wall face | its own name, passed on (N1) |
//! | `inner`, `inner_edges`, `inner_vertices` | cavity twin | [`RoleSeg::Inner`] |
//! | `inner`, a [`FaceOrigin::Whole`] | the one twin of several faces | a [`RoleSeg::Merged`] set of their `Inner` names |
//! | `inner`, a [`FaceOrigin::PartOf`] | a piece of a face the inset parted, or of several run together | their name, one `Inner` or a `Merged` set, + `Fragment(Keeps)` over the lines of the piece's own edges |
//! | a source face in no row of `inner` | nothing, the inset used it up | nothing |
//! | `rims[i].parts[j].face`, a part of the opened face | the rim there | [`RoleSeg::Rim`] or [`RoleSeg::HoleRim`] of `sources[0]`'s name, or a [`RoleSeg::RimStrip`] of its edges' names (the hollow's by their `Inner`), by the outline it stands at, `parts[j].place`: [`RoleSeg::Rim`] has the rule. `RimNaming::sources` preserves designation order, which is what makes "the first designated face" a fact of the record |
//! | `rims[i].parts[j].face`, any other part | the end of a wall that rises beside the opened face | [`RoleSeg::WallEnd`] of the same names |
//! | `inner_edges`, an [`EdgeOrigin::Whole`] | the one twin of several edges | a [`RoleSeg::Merged`] set of their `Inner` names |
//! | `inner_edges`, an [`EdgeOrigin::PartOf`] | a piece of a run the inset parted anew | the run's name, one `Inner` or a `Merged` set, + `Fragment(Ends)` |
//! | `inner_edges`, an [`EdgeOrigin::Met`] | an edge where two walls meet over a face that the wall used up | the [`RoleSeg::Seam`] of the two walls' twins, + `Fragment(Ends)` where another edge has the same two beside it |
//! | `inner_vertices`, a [`VertexOrigin::Met`] | a corner such an edge ends at | the [`RoleSeg::EdgeCrossing`] of the lines of the old edges' twins that end there, the seams among them where there is one such edge, or the run of the seams alone where there is none |
//! | `inner_vertices`, a [`VertexOrigin::Crossing`] | a corner only the cavity has | [`RoleSeg::Crossing`] of the cut's `Inner` name and the face's, the whole `Merged` set where the face is several; the cut [`Sense::Enters`] what lies across where it ends, and [`Sense::Leaves`] it where it starts |
//! | `rims[i].sources[1..]`, where live | a seamed band's other branch faces | [`RoleSeg::Rim`] of each one's own name |
//! | `rims[i].parts[j].hollow_edges` / `hollow_vertices` | the hollow's boundary of a part | rows of `inner_edges` / `inner_vertices` verbatim, or pieces of one — no second role |
//! | `rims[i].seam_pieces` | the pieces a band's divided seam became | each the divided edge's own name (or its twin's `Inner` on a void) as a piece: its line + `Fragment(Ends)` (`emit_topo::name_edge_pieces`) |
//! | `rims[i].crossings` | a vertex where two outlines cross | [`RoleSeg::RimCrossing`] of its two edges' names |
//! | `rims[i].cut_edges`, `rims[i].cut_twins` | the pieces that the crossings divide an edge into | as `seam_pieces`, on the divided edge's own name or its twin's `Inner` |
//! | `dead` | nothing | nothing — a designated face's own name VANISHES |
//! | `edge_joins` | an edge the closing join made | its input edges' names: the one it covers, or a [`RoleSeg::Merged`] set of each covered edge's name by the rows above |
//!
//! Every surviving edge and vertex is a source entity under its own
//! name: the opened face's own boundary bounds the rim, so those edges are
//! the operand's, and every other surviving edge or vertex is the outer
//! wall's — save a divided edge's
//! pieces, which its `seam_pieces` or `cut_edges` row names as pieces.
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

use topo::{Body, EdgeKey, EdgeOrigin, FaceKey, FaceOrigin, ShellNaming, VertexKey, VertexOrigin};

use super::defer::{Lineage, TieRows, put as put_row, upstream_name};
use super::emit::{NamingError, ent, name1};
use super::role::{EntityKind, NameRef, Qualifier, RoleSeg, RunLine, Sense, StableName, edge_line};
use super::table::{EntityKey, NameTable, Stretch};
use crate::node::RecipeNodeId;

/// The one segment of a twin's name, or of a set of twins'.
fn sole_seg(name: &StableName) -> RoleSeg {
    let [seg] = name.path.as_slice() else {
        unreachable!("a twin's name is one `Inner`, and a run's one `Merged` set of them")
    };
    seg.clone()
}

/// **`Keeps` of a piece of a face that the inset parted** (N2): the lines of
/// the edges that bound it, each as `line` reads it. A hole's grown wall can be
/// what parts it, and an edge of the piece one that a neighbour of the face
/// had. The two pieces beside a hole both border its one wall, so the walls
/// that `Borders` cites would tie them, and the edges tell them apart.
fn keeps<T: geom_core::Real>(
    body: &Body<T>,
    piece: FaceKey,
    line: impl Fn(EdgeKey) -> Result<NameRef, NamingError>,
) -> Result<Qualifier, NamingError> {
    let mut lines = BTreeSet::new();
    for he in super::emit::face_half_edges(body, piece) {
        let Some(half) = body.get_half_edge(he) else {
            unreachable!("half-edge {he:?} was walked off a loop of {piece:?}")
        };
        lines.insert((*edge_line(&line(half.edge)?)).clone());
    }
    Ok(Qualifier::Keeps(lines.into_iter().collect()))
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
    let mut minted: BTreeMap<EntityKey, (NameRef, Lineage)> = BTreeMap::new();
    let mut put = |key: EntityKey, seg: RoleSeg, tied: bool| -> Result<(), NamingError> {
        // Two records for one key is an emission bug, not a tie: the
        // doors mint each entity once.
        let name = NameRef::new(name1(key.kind(), node, seg));
        if minted.insert(key, (name, Lineage::minted(tied))).is_some() {
            unreachable!(
                "the shell's record mints {key:?} twice, though the shell door mints each \
                 entity once and records it as it mints"
            );
        }
        Ok(())
    };

    // The names made of edges' names. Two entities under one are a tie (N2).
    let mut by_edges: Vec<(EntityKey, RoleSeg, bool)> = Vec::new();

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
                rim.parts
            );
        };
        let f = up_f(*first)?;
        // What is left of the opened face. On a void the hollow is round it,
        // and the rim is of the hollow's section.
        let rim_of = match rim.side {
            topo::RimShell::Outer => topo::RimOutline::Opened,
            topo::RimShell::Void => topo::RimOutline::Hollow,
        };
        for part in &rim.parts {
            let key = EntityKey::Face(part.face);
            if part.of == rim_of {
                match part.place {
                    topo::RimPlace::Hole => {
                        let (of, hole) = (f.name.clone(), 0);
                        put(key, RoleSeg::HoleRim { of, hole }, f.tied)?;
                        continue;
                    }
                    topo::RimPlace::Between => {}
                    topo::RimPlace::Round => {
                        put(key, RoleSeg::Rim(f.name.clone()), f.tied)?;
                        continue;
                    }
                }
            }
            let mut names = Vec::new();
            let mut tied = false;
            for &(_, source) in &part.edges {
                let e = up_e(source)?;
                tied |= e.tied;
                names.push((*e.name).clone());
            }
            for (_, origin) in &part.hollow_edges {
                let (name, of_tie) = twin_run(origin.edges())?;
                tied |= of_tie;
                names.push(name);
            }
            let seg = if part.of == rim_of {
                RoleSeg::RimStrip(names)
            } else {
                RoleSeg::WallEnd(names)
            };
            by_edges.push((key, super::canonical::minted_segment(seg), tied));
        }
        for at in &rim.crossings {
            let edge = up_e(at.edge)?;
            let run = at.hollow.edges().iter().map(|&of| {
                let of = up_e(of)?;
                Ok(((*of.name).clone(), of.tied))
            });
            let run = run.collect::<Result<Vec<_>, NamingError>>()?;
            let (hollow, tied) = super::join_names::joined_name(node, run);
            let seg = RoleSeg::RimCrossing {
                edge: edge.name,
                hollow: NameRef::new(hollow),
                enters: at.enters,
            };
            by_edges.push((EntityKey::Vertex(at.vertex), seg, edge.tied || tied));
        }
        // A seamed band keeps every face of its chart: each designated
        // face that survives besides the first is a branch of the same
        // rim, named for its own source.
        for &branch in &rim.sources[1..] {
            let part = rim.parts.iter().any(|part| part.face == branch);
            if !part && body.get_face(branch).is_some() {
                let b = up_f(branch)?;
                put(EntityKey::Face(branch), RoleSeg::Rim(b.name), b.tied)?;
            }
        }
    }
    let mut held: BTreeMap<RoleSeg, usize> = BTreeMap::new();
    for (_, seg, _) in &by_edges {
        *held.entry(seg.clone()).or_default() += 1;
    }
    for (key, seg, tied) in by_edges {
        let tied = tied || held.get(&seg).is_some_and(|&n| n > 1);
        put(key, seg, tied)?;
    }
    // The twins. A designated face's twin is listed here too and dies
    // in the rim surgery; it never appears in the body, so its row is
    // read and never consulted. On a void designation the rim IS a
    // twin, and its rim role, minted above, is the one it carries.
    let rim_faces: BTreeSet<FaceKey> = rec
        .rims
        .iter()
        .flat_map(|rim| rim.parts.iter().map(|part| part.face))
        .collect();
    // What the twin of `sources` is called: one face's twin, or the flat set
    // of several.
    let twin_faces = |sources: &[FaceKey]| -> Result<(StableName, bool), NamingError> {
        let mut tied = false;
        let mut twins = Vec::with_capacity(sources.len());
        for &f in sources {
            let s = up_f(f)?;
            tied |= s.tied;
            twins.push(name1(EntityKind::Face, node, RoleSeg::Inner(s.name)));
        }
        let name = match <[StableName; 1]>::try_from(twins) {
            Ok([one]) => one,
            Err(twins) => super::merged::entity_set(EntityKind::Face, node, twins),
        };
        Ok((name, tied))
    };
    // A face the inset parted: its pieces are named once its edges are, below.
    let mut parted_faces: BTreeMap<&[FaceKey], Vec<FaceKey>> = BTreeMap::new();
    for (twin, origin) in &rec.inner {
        if rim_faces.contains(twin) {
            continue;
        }
        if let FaceOrigin::PartOf(of) = origin {
            if body.get_face(*twin).is_some() {
                parted_faces.entry(of).or_default().push(*twin);
            }
            continue;
        }
        let (name, tied) = twin_faces(origin.faces())?;
        put(EntityKey::Face(*twin), sole_seg(&name), tied)?;
    }
    // The name of what the twin at `v` of `face` is of: `face`, and those it is
    // one with. A corner on an edge has one face across it, but where a second
    // cut comes to it from there. Of two it is the first by name, which no order
    // of the arena changes.
    let twin_at = |v: VertexKey, face: FaceKey| -> Result<(StableName, bool), NamingError> {
        let there = body.faces_of_vertex(v).unwrap_or_default();
        let rows = (rec.inner.iter())
            .filter(|(twin, origin)| origin.faces().contains(&face) && there.contains(twin));
        let names = rows.map(|(_, origin)| twin_faces(origin.faces()));
        let names = names.collect::<Result<BTreeSet<_>, _>>()?;
        names
            .into_iter()
            .next()
            .map_or_else(|| twin_faces(&[face]), Ok)
    };
    // The seam of the twins of two walls.
    let seam_of = |walls: &[FaceKey; 2]| -> Result<(RoleSeg, bool), NamingError> {
        let [(a, a_tied), (b, b_tied)] = [twin_faces(&walls[..1])?, twin_faces(&walls[1..])?];
        let (a, b) = (NameRef::new(a), NameRef::new(b));
        let seam = super::canonical::minted_segment(RoleSeg::Seam { a, b });
        Ok((seam, a_tied || b_tied))
    };
    // Whether another edge has the two faces beside `edge` too, and so lies
    // along the line that their seam names.
    let walls_of = |edge: EdgeKey| {
        let mut faces = topo::edge_faces(body, edge);
        faces.sort_unstable();
        faces
    };
    let runs_beside = |edge: EdgeKey| {
        let own = walls_of(edge);
        body.edges().any(|(e, _)| e != edge && walls_of(e) == own)
    };
    // The new edges that do, named once their ends are, below.
    let mut met_pieces: BTreeMap<RoleSeg, (bool, Vec<EdgeKey>)> = BTreeMap::new();
    let origin_of: BTreeMap<EdgeKey, &EdgeOrigin> =
        (rec.inner_edges.iter()).map(|(twin, origin)| (*twin, origin)).collect();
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
        if let EdgeOrigin::Met(walls) = origin {
            // Two walls that did not meet: the seam of their twins (N2).
            let (seam, tied) = seam_of(walls)?;
            if body.get_edge(*twin).is_none() {
                continue;
            }
            if runs_beside(*twin) {
                met_pieces.entry(seam).or_insert((tied, Vec::new())).1.push(*twin);
            } else {
                put(EntityKey::Edge(*twin), seam, tied)?;
            }
            continue;
        }
        let (name, tied) = twin_run(origin.edges())?;
        put(EntityKey::Edge(*twin), sole_seg(&name), tied)?;
    }
    // Each corner where only new edges meet, by its run of seams (N1).
    let mut junctions: Vec<(VertexKey, StableName, bool)> = Vec::new();
    for (twin, origin) in &rec.inner_vertices {
        let (seg, tied) = match origin {
            &VertexOrigin::Vertex(src) => {
                let s = up_v(src)?;
                (RoleSeg::Inner(s.name), s.tied)
            }
            // The cut's twin meets a wall's twin, where the source's cut and
            // wall do not meet.
            &VertexOrigin::Crossing { edge, face, starts } => {
                let (edge, tied) = twin_run(&[edge])?;
                let (face, face_tied) = twin_at(*twin, face)?;
                let seg = RoleSeg::Crossing {
                    edge: NameRef::new(edge),
                    face: NameRef::new(face),
                    sense: if starts { Sense::Leaves } else { Sense::Enters },
                };
                (seg, tied || face_tied)
            }
            // The lines that meet there (N2): the twins of the edges that end
            // there now, and where that is one alone, the seams beside it.
            VertexOrigin::Met(_) => {
                if body.get_vertex(*twin).is_none() {
                    continue;
                }
                let mut tied = false;
                let (mut lines, mut seams) = (Vec::new(), Vec::new());
                let around = body.edges_of_vertex(*twin).unwrap_or_default();
                for edge in around.into_iter().collect::<BTreeSet<_>>() {
                    let Some(origin) = origin_of.get(&edge) else {
                        unreachable!("{edge:?} ends at the cavity's {twin:?} and is no twin")
                    };
                    let starts = body.edge_vertices(edge).is_some_and(|(from, _)| from == *twin);
                    let sense = if starts { Sense::Leaves } else { Sense::Enters };
                    if let EdgeOrigin::Met(walls) = origin {
                        let (seam, seam_tied) = seam_of(walls)?;
                        tied |= seam_tied;
                        seams.push((seam, sense));
                    } else {
                        let (line, line_tied) = twin_run(origin.edges())?;
                        tied |= line_tied;
                        let line = edge_line(&NameRef::new(line));
                        lines.push(RunLine { line, sense });
                    }
                }
                if lines.is_empty() {
                    let mut run: Vec<RoleSeg> = seams.into_iter().map(|(seam, _)| seam).collect();
                    run.sort();
                    let name = StableName {
                        kind: EntityKind::Vertex,
                        node,
                        path: run,
                    };
                    junctions.push((*twin, name, tied));
                    continue;
                }
                if lines.len() == 1 {
                    lines.extend(seams.into_iter().map(|(seam, sense)| {
                        let line = NameRef::new(name1(EntityKind::Edge, node, seam));
                        RunLine { line, sense }
                    }));
                }
                let run = super::canonical::minted_segment(RoleSeg::EdgeCrossing(lines));
                (run, tied)
            }
        };
        put(EntityKey::Vertex(*twin), seg, tied)?;
    }

    for (vertex, name, tied) in junctions {
        minted.insert(
            EntityKey::Vertex(vertex),
            (NameRef::new(name), Lineage::minted(tied)),
        );
    }

    // ---- The joins (`ShellNaming::edge_joins`). ----
    // The shell ends with the join, so an edge it made is named by the
    // input edges it covers (`join_names`), each read by the rows above:
    // `Inner` of its source for a cavity twin, the operand's own name for
    // a survivor. The killed vertex and the absorbed edge are no longer
    // in the body, so their rows are never consulted.
    // A piece of an edge that a crossing divides lies along that edge.
    let own = rec.rims.iter().flat_map(|rim| &rim.cut_edges);
    let cut_edges: BTreeMap<EdgeKey, EdgeKey> = own.copied().collect();
    let twins = rec.rims.iter().flat_map(|rim| &rim.cut_twins);
    let cut_twins: BTreeMap<EdgeKey, &EdgeOrigin> = twins.map(|(piece, of)| (*piece, of)).collect();
    // A piece of a run that the inset parted anew is one of that run's, whatever
    // parts it.
    for (&piece, origin) in &cut_twins {
        if let EdgeOrigin::PartOf(run) = origin {
            let run = parted.entry(run).or_default();
            if !run.contains(&piece) {
                run.push(piece);
            }
        }
    }
    let joined = super::join_names::name_joins(node, body, &rec.edge_joins, |m| {
        if let Some(&of) = cut_edges.get(&m) {
            let u = up_e(of)?;
            return Ok(super::join_names::Member::Image {
                lineage: Lineage::minted(u.tied),
                name: u.name,
            });
        }
        if let Some(origin @ (EdgeOrigin::Edge(_) | EdgeOrigin::Whole(_))) = cut_twins.get(&m) {
            let (name, tied) = twin_run(origin.edges())?;
            return Ok(super::join_names::Member::Image {
                lineage: Lineage::minted(tied),
                name: NameRef::new(name),
            });
        }
        Ok(match minted.get(&EntityKey::Edge(m)) {
            Some((name, lineage)) => super::join_names::Member::Image {
                name: name.clone(),
                lineage: *lineage,
            },
            None
                if parted.values().any(|run| run.contains(&m))
                    || met_pieces.values().any(|(_, edges)| edges.contains(&m)) =>
            {
                super::join_names::Member::Outright
            }
            None => {
                let u = up_e(m)?;
                super::join_names::Member::Image {
                    lineage: u.passed(),
                    name: u.name,
                }
            }
        })
    })?;
    // A piece that a join took is named by the join.
    let taken: BTreeSet<EdgeKey> = topo::join_covers(&rec.edge_joins)
        .into_iter()
        .flat_map(|(kept, cover)| core::iter::once(kept).chain(cover))
        .collect();
    // The joined names replace whatever the rows gave the kept edge.
    minted.extend(joined);

    // ---- What each edge of the target came to. ----
    let mut edges = super::join_names::kept_edges(&rec.edge_joins, &minted, |m| {
        target.name_ref_of(&ent(0, EntityKey::Edge(m)))
    });
    for rim in &rec.rims {
        if rim.side == topo::RimShell::Outer {
            for &(piece, source) in &rim.seam_pieces {
                edges.push(source, Stretch::Part(piece));
            }
        }
        for &(piece, source) in &rim.cut_edges {
            if !taken.contains(&piece) {
                edges.push(source, Stretch::Part(piece));
            }
        }
    }

    // ---- The table: the body row, then every output entity. ----
    let mut t = NameTable::new();
    let mut tie = TieRows::default();
    t.insert(
        name1(EntityKind::Body, node, RoleSeg::OutputBody),
        ent(0, EntityKey::Body),
    )?;
    let mut rows: Vec<EntityKey> = Vec::new();
    rows.extend(body.faces().map(|(k, _)| EntityKey::Face(k)));
    rows.extend(body.edges().map(|(k, _)| EntityKey::Edge(k)));
    rows.extend(body.vertices().map(|(k, _)| EntityKey::Vertex(k)));
    // A DIVIDED edge's pieces are named as pieces once their ends are
    // named, below; the row pass skips them. Each source edge's pieces, or
    // its twin's, and the name the divided edge carried.
    let mut divided: BTreeMap<(Vec<EdgeKey>, bool), Vec<EdgeKey>> = BTreeMap::new();
    for rim in &rec.rims {
        let on_void = rim.side == topo::RimShell::Void;
        let seams = rim.seam_pieces.iter();
        let seams = seams.map(|&(piece, of)| (piece, (vec![of], on_void)));
        let own = rim.cut_edges.iter();
        let own = own.map(|&(piece, of)| (piece, (vec![of], false)));
        let twins = rim
            .cut_twins
            .iter()
            .filter_map(|(piece, origin)| match origin {
                EdgeOrigin::PartOf(_) => None,
                whole => Some((*piece, (whole.edges().to_vec(), true))),
            });
        let cuts = own.chain(twins).filter(|(piece, _)| !taken.contains(piece));
        for (piece, of) in seams.chain(cuts) {
            divided.entry(of).or_default().push(piece);
        }
    }
    // A twin that is part of a run is in the second, however it is divided, so
    // no edge is in both.
    let pieces: BTreeSet<EdgeKey> = divided
        .values()
        .flatten()
        .chain(parted.values().flatten())
        .chain(met_pieces.values().flat_map(|(_, edges)| edges))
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
    let face_pieces: BTreeSet<FaceKey> = parted_faces.values().flatten().copied().collect();
    for key in rows {
        if matches!(key, EntityKey::Edge(e) if pieces.contains(&e))
            || matches!(key, EntityKey::Face(f) if face_pieces.contains(&f))
        {
            continue;
        }
        let (name, lineage) = match minted.get(&key) {
            Some((name, lineage)) => (name.clone(), *lineage),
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
                (u.name.clone(), u.passed())
            }
        };
        put_row(&mut t, &mut tie, lineage, name, ent(0, key))?;
    }
    // Two stages: the pieces read their end vertices' names off the
    // table the first flush fills, and the second must precede the
    // totality check, which reads the table it drains into.
    tie.flush(&mut t)?;
    for (of, faces) in &parted_faces {
        let (base, tied) = twin_faces(of)?;
        let line = |e: EdgeKey| -> Result<NameRef, NamingError> {
            if let Some((name, _)) = minted.get(&EntityKey::Edge(e)) {
                return Ok(name.clone());
            }
            let cut = divided.iter().find(|(_, edges)| edges.contains(&e));
            if let Some(((of, twin), _)) = cut
                && (*twin || of.len() > 1)
            {
                return Ok(NameRef::new(twin_run(of)?.0));
            }
            let run = parted.iter().find(|(_, edges)| edges.contains(&e));
            if let Some((run, _)) = run {
                return Ok(NameRef::new(twin_run(run)?.0));
            }
            Ok(up_e(cut.map_or(e, |((of, _), _)| of[0]))?.name)
        };
        let pieces = faces
            .iter()
            .map(|&f| Ok((keeps(body, f, line)?, ent(0, EntityKey::Face(f)))))
            .collect::<Result<Vec<_>, NamingError>>()?;
        super::emit_topo::mint_qualified(&mut t, &mut tie, tied, &base, pieces)?;
    }
    let mut named_pieces = super::emit_topo::EdgePieces::default();
    for ((of, twin), edges) in divided {
        let (name, tied) = match of[..] {
            [of] if !twin => {
                let of = up_e(of)?;
                (of.name, of.tied)
            }
            _ => {
                let (name, tied) = twin_run(&of)?;
                (NameRef::new(name), tied)
            }
        };
        super::emit_topo::name_edge_pieces(
            &mut named_pieces,
            &t,
            tied,
            &name,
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
            &NameRef::new(base),
            (body, 0),
            &edges,
            super::emit_topo::Lone::Piece,
        );
    }
    for (seam, (tied, edges)) in met_pieces {
        super::emit_topo::name_edge_pieces(
            &mut named_pieces,
            &t,
            tied,
            &NameRef::new(name1(EntityKind::Edge, node, seam)),
            (body, 0),
            &edges,
            super::emit_topo::Lone::Piece,
        );
    }
    named_pieces.mint(&mut t, &mut tie)?;
    tie.flush(&mut t)?;
    t.keep_left(target, &edges);
    let t = super::emit::finish(t, body, 0)?;
    Ok(Arc::new(t))
}
