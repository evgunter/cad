//! What a frame MARKS, over an index someone else built.
//!
//! # The marks
//!
//! Each is a pure function of a built
//! [`crate::pickindex::PickIndex`] and what is selected or held, and
//! each answers *what should be lit* — a different question from
//! *what is under the cursor*, which is [`crate::pickindex`]'s and
//! stays there. Nothing here decides anything about picking, holds
//! state, or builds an index.
//!
//! - [`highlight`] — the patch ids a selection and a hover light, as
//!   a pure function of what is drawn and what is selected;
//! - [`edge_overlay`], with [`edge_segments`] and
//!   [`edge_id_segments`] under it — the same question for edges,
//!   which have no area to shade, so the answer is line geometry
//!   rather than a set of ids, and which therefore settles
//!   selected-over-hovered here rather than leaving it to the shader
//!   the way [`highlight`] does;
//! - [`compose`] — both of the above with the picks a form or tool
//!   HOLDS ([`Held`]) added: everything a frame marks about picks, as
//!   the one value the viewport draws them from. A relation's entities
//!   are lit by the role each fills ([`Paired`], [`PairRole`]), one mark
//!   on both bodies, and the vertices the next pick may name are dots
//!   ([`Held::candidates`]);
//! - [`given`] — **the plane, axis or point an entity gives the seat
//!   that reads it** ([`Gives`]), drawn beside the entity: a cylinder's
//!   wall lights as a wall, and what a mate takes of it is a line no part
//!   of the wall. The pose is the evaluator's own read
//!   ([`pncad::select::entity_pose`]), so what is drawn is what the mate
//!   would equate;
//! - [`plane_across`] — **the plane a split, a mirror or a draft takes**, in
//!   the same look and sized to the body it is taken for, since it cuts,
//!   reflects or leans the body and not the face it was read off;
//! - [`stand_in_said`] — what a hover over a stand-in says: the node
//!   with no value it stands in for. The stand-in's own tint is the
//!   scene's (`SceneMesh::FLAG_STAND_IN`, read off
//!   `PickIndex::stands_in_for`), not a lane here.
//! - [`site`] — **what a failure's site is lit on.** Each failed
//!   node's site (`NodeErrorKind::site`) names entities on the bodies it
//!   reads; [`site`] lights each named one on every drawn part that
//!   carries that read's body — a stand-in or a body drawn as itself,
//!   through the drawn map (`Evaluation::body_read_of`) — in a lane of
//!   its own (`SceneMesh::FLAG_SITE` for a face, [`EdgeOverlay::site`]
//!   for an edge or a vertex). The failed node's status says every entry, and why
//!   one lights nothing (`crate::nodes::site_lines`, [`SiteMark::unlit`]);
//!   [`site_said`] is what a hover on a lit entity says. **A broken
//!   requirement is marked by the same lane**: the faces it is about
//!   ([`BrokenSite`]) light, anchor its callout and are hovered as a
//!   failure's are.
//! - [`focus`] — **not a cursor question at all**: which drawn
//!   patches the side panel's selection is RESPONSIBLE for, which for
//!   a variable means walking `doc.ids()` for the nodes it drives.
//!   It reaches for an index because that is where the ids live, not
//!   because it is about a pick. [`step_focus`] narrows it to the walls
//!   ONE profile step swept, while the panel edits that step
//!   ([`panel_focus`]).
//!
//! **They read the index through its public doors only** —
//! `ids`, `name_of`, `ids_of_node`, `ids_of_target`, `edges_of_target`,
//! `edge_names_in`, `edge_polyline_for`, `vertex_legs_for`, `vertex_at_for`,
//! `drawn_outline`, `parts`, `copy_carry`,
//! `stands_in_for`, `stand_in_site` and `run_standing` — so no layout
//! inside `PickIndex` is reachable from here and none of these answers
//! can be tightened by reaching past one. That property is what made
//! the module separable, and keeping it is what keeps the two files independent.
//!
//! # A mark is a value, recomputed, and never retained
//!
//! Every answer here is a plain value computed from state that lives
//! in exactly one place, so no widget and no renderer holds a
//! "currently highlighted" field to fall out of step with the
//! session. That is what lets a test assert which patches a selection
//! lights, and which segments, without a window or a GPU
//! (`tests/focus_highlight.rs`, `tests/edge_pick.rs`).
//!
//! **What a mark MEANS is here; what colour it comes out is
//! `crate::theme`'s.** The two enumerate DIFFERENT lists and neither
//! checks the other: `Theme::marks` answers the palette question for
//! four semantic marks — selected, hovered, probe, focus — and only
//! the last of those is also a door here. One door feeds several of
//! the theme's marks (an [`EdgeOverlay`] carries a selected lane, a
//! hovered lane, a held lane and a probe flag on each), so the two
//! lists correspond many-to-many and a reader should not expect to
//! line them up. The held mark's colour is `Theme::held` and a pair's
//! `Theme::pair`, which are not among the four.
//!
//! Module kind: **vocabulary** (`crates/viewer/README.md`, Module
//! boundaries). It names no driver type and no `app`-only crate.

use std::collections::{BTreeMap, BTreeSet};

use editor_core::At;
use editor_core::names::{CarriedAs, SegOrigin, origin};
use pncad::document::pose::{PoseRole, PoseValue};
use pncad::document::{
    Doc, Evaluation, Node, PassedOn, ProfileProgram, RecipeNodeId, StepId, VarId, VarKind,
};
use pncad::geom_core::{Affine3, Point3, Real, Tol, Vec3};
use pncad::prelude::{ProfileEdgeRef, RoleSeg, StableName, attribute};
use pncad::select::Whose;

use crate::display::DisplayView;
use crate::narrowing::Narrow;
use crate::pickindex::{EdgeId, EdgeNamesRefused, IdMap, PickIndex};
use crate::session::{EdgeSelection, FaceSelection, Hovered, Selection, VertexSelection};
use crate::vocab::vocabulary;

/// **What hovering a stand-in says**: what it is drawn in place of, in
/// the words of its caption ([`crate::pickindex::InPlace::said`]). `None`
/// for no hover, and for a hover on anything else.
pub fn stand_in_said(
    index: &PickIndex,
    doc: &Doc<ProfileProgram>,
    hover: Option<&Hovered>,
) -> Option<String> {
    let hover = hover?;
    let stand_in = index.stands_in_for(hover.node(), hover.body()?)?;
    Some(crate::nodes::said_in(doc, &stand_in.said(doc)?))
}

/// **A failure's site, marked on the picture**
/// (`crates/viewer/README.md`, *What the picture shows*: "a site lane of
/// its own"): the patches, edges and vertices the failed nodes' sites
/// light, which failed nodes each lit entity is the site of, and why
/// each named entry that lights nothing does not.
///
/// Computed once per frame from the landed run and the index
/// (`ViewerApp::sync_scene`) and handed to every reader: the scene takes
/// [`Self::faces`], the edge lane [`Self::segments`] under the frame's
/// own display (so a free-move or a placement draft moves the legs with
/// the body), the hover [`site_said`] and the failed node's status [`Self::unlit`].
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SiteMark {
    /// The lit patches' ids.
    pub faces: BTreeSet<u32>,
    /// The lit edges.
    pub edges: BTreeSet<EdgeId>,
    /// The lit vertices.
    pub vertices: Vec<VertexSelection>,
    /// Each lit entity, by the drawn body it is lit on, and the failed
    /// nodes whose sites name it.
    pub lit: std::collections::BTreeMap<(RecipeNodeId, u32, StableName), BTreeSet<RecipeNodeId>>,
    /// Each named operand entry that lights nothing, by its failed node
    /// and its place in that node's site, and why.
    pub unlit: std::collections::BTreeMap<(RecipeNodeId, usize), Unlit>,
    /// **Where each failed node's callout stands**: on the first entity
    /// its site lights, as drawn: a face's centre
    /// ([`PickIndex::patch_centre`]), the middle of an edge's polyline, a
    /// vertex itself; or, for a profile standing in as its loops, the
    /// failing place on them ([`PickIndex::stand_in_site`]). A failed
    /// node with none docks its callout at the viewport's edge.
    pub anchors: std::collections::BTreeMap<RecipeNodeId, [f64; 3]>,
    /// The failed profiles drawn as the loops they wrote with a place
    /// lit on them ([`PickIndex::stand_in_site`]): what a hover on
    /// their outline says ([`site_said`]).
    pub stand_ins: BTreeSet<RecipeNodeId>,
    /// Which of the nodes above are broken requirements
    /// ([`BrokenSite`]), which evaluated, and not failures.
    pub broken: BTreeSet<RecipeNodeId>,
}

/// **What a broken requirement is about**, for [`site`] to mark
/// (`crate::session::DocSession::broken_sites`).
#[derive(Clone, Debug, PartialEq)]
pub struct BrokenSite {
    /// The requirement.
    pub requirement: RecipeNodeId,
    /// What it is about, the entities its answer names first.
    pub entities: Vec<SiteEntity>,
}

/// One thing a [`BrokenSite`] is about.
#[derive(Clone, Debug, PartialEq)]
pub struct SiteEntity {
    /// The output whose body it is on: a node, and its port.
    pub output: Option<(RecipeNodeId, u8)>,
    /// The entity, or `None` for the whole body.
    pub name: Option<StableName>,
}

/// **Why a named site entry lights nothing** ([`SiteMark::unlit`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unlit {
    /// It names the whole body, which the site lane lights no part of.
    WholeBody,
    /// Every drawn part carrying its body is hidden.
    Hidden,
    /// The picture draws no part carrying its body.
    NotDrawn,
    /// A drawn part carries its body, and its name resolves to nothing
    /// there.
    NotOnTheBody,
}

impl Unlit {
    /// The words the failed node's status says it in.
    pub fn words(self) -> &'static str {
        match self {
            Unlit::WholeBody => "lit nowhere: it names the whole body",
            Unlit::Hidden => "lit nowhere: the body it lies on is hidden",
            Unlit::NotDrawn => "lit nowhere: the picture does not draw the body it lies on",
            Unlit::NotOnTheBody => "lit nowhere: the drawn body does not hold it",
        }
    }
}

impl SiteMark {
    /// The lit edges' and vertices' legs, two positions per segment,
    /// under `display`, through the display seam as every edge mark is
    /// ([`edge_id_segments`], [`vertex_segments`]).
    pub fn segments(&self, index: &PickIndex, display: &DisplayView) -> Vec<[f32; 3]> {
        let mut out: Vec<[f32; 3]> = self
            .edges
            .iter()
            .flat_map(|id| edge_id_segments(index, display, *id))
            .collect();
        for vertex in &self.vertices {
            out.extend(vertex_segments(index, display, vertex));
        }
        out
    }
}

/// **Where every failure's site is lit**: for each node of `doc` that
/// failed in `run` (as its row draws it,
/// [`crate::nodes::standing_as_drawn`]), each entry its site names on an
/// operand is lit on every drawn, unhidden part whose body is that
/// operand's read (`Evaluation::body_read_of`): a face as its patches,
/// an edge as its legs, a vertex as its cross. A poisoned reader lights
/// nothing of its own: the failure it is poisoned through is lit where
/// that failure reads.
///
/// **A broken requirement is lit the same way** (`broken`): each entity
/// it is about, on every drawn part whose body is the one it names, on
/// that body's drawn copies, and on a stand-in it is a copy of, which is
/// drawn where the copy is and could cover its mark. The
/// failures come first, so where both are at one place the failure's
/// callout is placed first.
///
/// `run` and `doc` are the landed pair the index stands for, and
/// `broken` that run's.
pub fn site(
    index: &PickIndex,
    doc: &Doc<ProfileProgram>,
    run: &pncad::document::Evaluation<f64>,
    broken: &[BrokenSite],
    display: &DisplayView,
) -> SiteMark {
    use pncad::document::{NodeStanding, SiteName, SiteOn};
    let mut mark = SiteMark::default();
    for failed in doc.ids() {
        let own = !run.unfinished(failed)
            && matches!(
                run.usable(failed)
                    .map_err(|standing| crate::nodes::standing_as_drawn(standing, run)),
                Err(NodeStanding::Failed { node }) if node == failed
            );
        // failure-read: admitted — `site` reads which failed node's site to light, and `say_unlit`
        // writes why an entry lights nothing into the row the status draws; neither says the words
        let Some(error) = run.node_error(failed).filter(|_| own) else {
            continue;
        };
        for (at_entry, entry) in error.kind.site().iter().enumerate() {
            let (SiteOn::Operand(at), SiteName::Named(name)) = (&entry.on, &entry.cited) else {
                continue;
            };
            light(
                (index, display),
                &mut mark,
                (failed, at_entry),
                &carrying(index, run, run.read_port(at.read)),
                Some(name),
            );
        }
        // A profile standing in as its loops has its failing place on
        // them, which no site entry names.
        if let Some(at) = index.stand_in_site(failed, display) {
            mark.anchors.entry(failed).or_insert([at.x, at.y, at.z]);
            mark.stand_ins.insert(failed);
        }
    }
    for site in broken {
        mark.broken.insert(site.requirement);
        for (at_entry, entity) in site.entities.iter().enumerate() {
            let mut parts = carrying(index, run, entity.output);
            parts.extend(copying(index, doc, entity.output));
            parts.extend(stand_ins_copied(index, doc, run, entity.output));
            light(
                (index, display),
                &mut mark,
                (site.requirement, at_entry),
                &parts,
                entity.name.as_ref(),
            );
        }
    }
    mark
}

/// The drawn parts whose body is `output`'s, each by its node and body.
fn carrying(
    index: &PickIndex,
    run: &Evaluation<f64>,
    output: Option<(RecipeNodeId, u8)>,
) -> Vec<(RecipeNodeId, u32)> {
    index
        .parts()
        .iter()
        .map(|part| (part.node(), part.body()))
        .filter(|&(node, body)| output.is_some() && output_of(run, node, body) == output)
        .collect()
}

/// **The drawn parts that are copies of `output`'s body**
/// ([`crate::world::copy_source`]), at any depth. A body that is placed
/// is drawn as its copies, and a requirement asked of the original reads
/// no copy, so its faces are marked on them: a copy carries the names of
/// what it copies, and a rigid copy meets what its original meets.
fn copying(
    index: &PickIndex,
    doc: &Doc<ProfileProgram>,
    output: Option<(RecipeNodeId, u8)>,
) -> Vec<(RecipeNodeId, u32)> {
    index
        .parts()
        .iter()
        .map(|part| (part.node(), part.body()))
        .filter(|&(node, body)| {
            let mut at = (node, body);
            while let Some(source) = crate::world::copy_source(doc, at.0, at.1) {
                if Some((source.operation, source.port)) == output {
                    return true;
                }
                at = (source.operation, source.body);
            }
            false
        })
        .collect()
}

/// **The drawn stand-ins that `output`'s body is a copy of**, at any
/// depth.
fn stand_ins_copied(
    index: &PickIndex,
    doc: &Doc<ProfileProgram>,
    run: &Evaluation<f64>,
    output: Option<(RecipeNodeId, u8)>,
) -> Vec<(RecipeNodeId, u32)> {
    let originals = core::iter::successors(output, |&(node, _)| {
        crate::world::copy_source(doc, node, 0).map(|source| (source.operation, source.port))
    });
    originals
        .skip(1)
        .flat_map(|original| carrying(index, run, Some(original)))
        .filter(|&(node, body)| index.stands_in_for(node, body).is_some())
        .collect()
}

/// **One entity `node`'s mark names, lit in `mark`** ([`site`]):
/// `name`, or the whole body where it is `None`, on every unhidden one
/// of the drawn parts `carrying` it; or why it lights nothing
/// ([`SiteMark::unlit`], under `at_entry`).
fn light(
    (index, display): (&PickIndex, &DisplayView),
    mark: &mut SiteMark,
    (of, at_entry): (RecipeNodeId, usize),
    carrying: &[(RecipeNodeId, u32)],
    name: Option<&StableName>,
) {
    use pncad::prelude::EntityKind;
    let Some(name) = name.filter(|name| name.kind != EntityKind::Body) else {
        mark.unlit.insert((of, at_entry), Unlit::WholeBody);
        return;
    };
    let shown: Vec<(RecipeNodeId, u32)> = carrying
        .iter()
        .copied()
        .filter(|&(node, body)| !display.hides(node, body))
        .collect();
    let mut any = false;
    for (node, body) in shown.iter().copied() {
        let lit = match name.kind {
            EntityKind::Face => {
                let ids = index.ids_of_target(&FaceSelection {
                    name: name.clone(),
                    node,
                    body,
                });
                let lit = !ids.is_empty();
                if let Some(centre) = ids.first().and_then(|&id| index.patch_centre(id, display)) {
                    mark.anchors
                        .entry(of)
                        .or_insert([centre.x, centre.y, centre.z]);
                }
                mark.faces.extend(ids);
                lit
            }
            EntityKind::Edge => {
                let ids = index.edges_of_target(&EdgeSelection {
                    name: name.clone(),
                    node,
                    body,
                });
                let lit = !ids.is_empty();
                // The middle of its drawn polyline.
                if let Some(middle) = ids.first().and_then(|&id| {
                    let drawn = index.edge_polyline_for(id, display);
                    drawn.get(drawn.len() / 2).copied()
                }) {
                    mark.anchors
                        .entry(of)
                        .or_insert([middle.x, middle.y, middle.z]);
                }
                mark.edges.extend(ids);
                lit
            }
            EntityKind::Vertex => {
                let vertex = VertexSelection {
                    name: name.clone(),
                    node,
                    body,
                };
                let legs = index.vertex_legs_for(&vertex, display);
                let lit = !legs.is_empty();
                // Every leg starts at the drawn vertex.
                if let Some([at, _]) = legs.first() {
                    mark.anchors.entry(of).or_insert([at.x, at.y, at.z]);
                }
                if lit && !mark.vertices.contains(&vertex) {
                    mark.vertices.push(vertex);
                }
                lit
            }
            EntityKind::Body => false,
        };
        if lit {
            mark.lit
                .entry((node, body, name.clone()))
                .or_default()
                .insert(of);
            any = true;
        }
    }
    if !any {
        let why = if carrying.is_empty() {
            Unlit::NotDrawn
        } else if shown.is_empty() {
            Unlit::Hidden
        } else {
            Unlit::NotOnTheBody
        };
        mark.unlit.insert((of, at_entry), why);
    }
}

/// **Why the picture does not mark all a broken requirement is about**,
/// said in its status: `None` for one it marks whole, for a node that is
/// no broken requirement, and for one about a whole body, which no lane
/// lights.
pub fn requirement_unlit(mark: &SiteMark, node: RecipeNodeId) -> Option<String> {
    if !mark.broken.contains(&node) {
        return None;
    }
    let why = mark
        .unlit
        .range((node, 0)..=(node, usize::MAX))
        .map(|(_, why)| *why)
        .find(|why| *why != Unlit::WholeBody)?;
    Some(format!("a place it is about is {}", why.words()))
}

/// **Why each named site entry lights nothing, said in its failed
/// node's status**: each `RowStatus::Failed` row's site entry that
/// `mark` holds as unlit ([`SiteMark::unlit`]) takes its
/// [`Unlit::words`]. The graph builds rows off the run alone and leaves
/// these `None`; the status section (`crate::pane::status`) fills them
/// from the frame's mark before it draws.
pub fn say_unlit(rows: &mut [crate::nodes::NodeRow], mark: &SiteMark) {
    for row in rows {
        // failure-read: admitted — `site` reads which failed node's site to light, and `say_unlit`
        // writes why an entry lights nothing into the row the status draws; neither says the words
        if let crate::nodes::RowStatus::Failed { site, .. } = &mut row.status {
            for (entry, said) in site.iter_mut().enumerate() {
                said.unlit = mark.unlit.get(&(row.id, entry)).map(|why| why.words());
            }
        }
    }
}

/// **What hovering a lit site entity says**: that a failure stands
/// there, or a broken requirement, naming each node whose site it is as
/// `doc` says it — where, never what. The failure's words are its node's status
/// (`crate::pane::status`), the one place they are said. A hover on a
/// failed profile's own outline ([`SiteMark::stand_ins`]) says the same
/// of it. `None` for no hover, and for a hover on anything else.
pub fn site_said(
    mark: &SiteMark,
    doc: &Doc<ProfileProgram>,
    hover: Option<&Hovered>,
) -> Option<String> {
    let hover = hover?;
    // A failed profile's outline is its own stand-in, lit where it failed.
    if let Hovered::Outline(profile) = hover
        && mark.stand_ins.contains(profile)
    {
        return Some(format!(
            "where {} failed: drawn as far as it was written",
            crate::nodes::name_of(doc, *profile)
        ));
    }
    let key = (hover.node(), hover.body()?, hover.name()?.clone());
    let said: Vec<String> = mark
        .lit
        .get(&key)?
        .iter()
        .map(|&at| {
            let name = crate::nodes::name_of(doc, at);
            if mark.broken.contains(&at) {
                format!("where {name} is {}", crate::nodes::Judged::Broken.word())
            } else {
                format!("where {name} failed")
            }
        })
        .collect();
    (!said.is_empty()).then(|| said.join("; "))
}

/// Which drawn patches the viewport should mark, and how.
///
/// **A pure function of (index, selection, hover)** — see
/// [`highlight`] — and of the held picks, through [`compose`]. Nothing
/// is retained: the value is recomputed each
/// frame from state that lives in exactly one place, which is the
/// discipline the panels established and the reason no widget here
/// holds a "currently highlighted" field.
///
/// Every field is [`IdMap::NOTHING`] when nothing is marked, so the
/// GPU consumes them as plain uniforms with no branch for absence.
///
/// **No field is narrowed against another.** One id may sit in two
/// fields — a hover on the selection, a held face that is also
/// selected — and which mark it wears is settled where the fragment
/// sees every lane at once, `crate::gpu`'s `fs_main`, in the order
/// [`Held`] states; so every producer of this value gets the same
/// ruling, and these fields are public, so this module is not the only
/// producer. [`EdgeOverlay`] carries the OPPOSITE convention;
/// [`edge_overlay`] states why.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Highlight {
    /// The selected patch's id, or [`IdMap::NOTHING`].
    pub selected: u32,
    /// The hovered patch's id, or [`IdMap::NOTHING`].
    pub hovered: u32,
    /// **A second patch the selection lights**, or [`IdMap::NOTHING`]:
    /// a selected clearance row lights both faces of its witness pair
    /// ([`witness`]), the first in [`Self::selected`].
    pub selected_second: u32,
    /// A second patch the hover lights: a hovered clearance row's
    /// second witness face, as [`Self::selected_second`] is.
    pub hovered_second: u32,
    /// The held faces' patch ids, slot for slot with [`Held::faces`],
    /// each [`IdMap::NOTHING`] where its slot holds nothing drawn.
    pub held: [u32; HELD_FACES],
    /// The faces a pair's roles light ([`Held::pairs`]), a row per role
    /// in [`PairRole::ALL`]'s order, [`IdMap::NOTHING`] past the ones
    /// lit.
    pub pairs: [[u32; PAIR_FACES]; PairRole::ALL.len()],
}

/// The highlight for a selection and a hover, against the index that
/// describes what is drawn.
///
/// **Scoped to the selection's own (node, body)**, not merely to its
/// name. A name drawn twice — a name table that is not the picture's
/// bijection — would make "the first id of the name" light the OTHER
/// copy, which is the
/// deliverable failing at exactly the shape it is hardest to notice.
/// [`PickIndex::ids_of_target`] does the narrowing, and it narrows to
/// at most one id because a node's name table is a bijection.
///
/// A selection whose name is not drawn in this index — the vanished
/// case — yields [`IdMap::NOTHING`], which is how "nothing lights up"
/// falls out of the resolution-failure semantics rather than being a
/// second implementation of them. So does a selection whose name IS
/// drawn but not on the body it was picked from, which is the same
/// statement said about a stale index.
pub fn highlight(index: &PickIndex, selection: &Selection, hover: Option<&Hovered>) -> Highlight {
    let mark = |face: &FaceSelection| face_id(index, face);
    Highlight {
        selected: selection.face().map_or(IdMap::NOTHING, mark),
        hovered: hover.and_then(Hovered::face).map_or(IdMap::NOTHING, mark),
        // A face pick is one face; only a clearance row lights two.
        selected_second: IdMap::NOTHING,
        hovered_second: IdMap::NOTHING,
        // Nothing a SELECTION implies: a held pick is held by a form
        // or a tool, so [`compose`] adds it from [`Held`].
        held: [IdMap::NOTHING; HELD_FACES],
        pairs: [[IdMap::NOTHING; PAIR_FACES]; PairRole::ALL.len()],
    }
}

/// **One face pick's patch id**: the id [`PickIndex::ids_of_target`]
/// narrows it to on its own (node, body), or [`IdMap::NOTHING`] — the
/// rule [`highlight`]'s doc states.
fn face_id(index: &PickIndex, face: &FaceSelection) -> u32 {
    index
        .ids_of_target(face)
        .first()
        .copied()
        .unwrap_or(IdMap::NOTHING)
}

/// **The patch a face pick is drawn as, if the picture draws it**:
/// its id on its own (node, body) ([`highlight`]'s narrowing), on a
/// body the display does not hide — the rule
/// [`PickIndex::edge_polyline_for`] applies to an edge.
///
/// The one answer to "is this pick in the picture": the held mark
/// lights what this answers.
pub fn drawn_patch(index: &PickIndex, display: &DisplayView, face: &FaceSelection) -> Option<u32> {
    if display.hides(face.node, face.body) {
        return None;
    }
    Some(face_id(index, face)).filter(|&id| id != IdMap::NOTHING)
}

/// **How many held face picks a frame can mark at once** — the length
/// of [`Held::faces`] and of [`Highlight::held`].
///
/// A count of held faces, not a tuning: the driver that gathers
/// [`Held`] writes its slots as one array literal, so a slot added
/// there without this count does not compile, and `crate::gpu` refuses
/// at compile time a count its uniform lane cannot carry.
pub const HELD_FACES: usize = 3;

/// **How many faces one role of a pair can light at once** — a row of
/// [`Highlight::pairs`]. A seat reads one entity, so the two sides of a
/// role light two; four is a side written as the line two planes meet
/// in, on both sides. The faces of a side written of more are lit up to
/// it, and its row's hover says them all.
pub const PAIR_FACES: usize = 4;

vocabulary! {
    /// **Which of a relation's roles an entity fills**, the first or the
    /// second, and so which of the two pair marks it wears: the entities
    /// of one role are what the relation brings together, so they wear one
    /// mark on both bodies. What fills which is the relation's to say (a
    /// mate's, `crate::placement`).
    ///
    /// The two are told apart by colour (`Theme::pair`) and by shape
    /// (`crate::gpu`): the first is striped on a face and dashed on an
    /// edge, the second dotted on a face and solid on an edge, and a
    /// vertex of either is a dot with a cross through it.
    #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
    pub enum PairRole {
        /// The relation's first role.
        First,
        /// Its second, where it has two.
        Second,
    }

    /// Both roles, first first.
    pub const ALL;
}

/// **What one role of a pair names on the picture.**
#[derive(Clone, Debug, PartialEq)]
pub enum Referent {
    /// An entity of a drawn body.
    Entity(StableName, crate::nodes::DrawnBody),
    /// A datum, by its drawn square.
    Datum(RecipeNodeId),
}

impl Referent {
    /// Whether `selection` is this very entity.
    fn is(&self, selection: &Selection) -> bool {
        let (name, node, body) = match selection {
            Selection::Face(face) => (&face.name, face.node, face.body),
            Selection::Edge(edge) => (&edge.name, edge.node, edge.body),
            Selection::Vertex(vertex) => (&vertex.name, vertex.node, vertex.body),
            Selection::Node(node) => return *self == Self::Datum(*node),
            _ => return false,
        };
        matches!(self, Self::Entity(own, on)
            if own == name && (on.node(), on.body()) == (node, body))
    }
}

/// **One entity a pair lights, and the role it fills** — a mate's seat
/// today. What is lit is the whole of it: a relation that names faces of
/// drawn bodies in its roles hands the marks a list of these and nothing
/// else.
#[derive(Clone, Debug, PartialEq)]
pub struct Paired {
    /// The role.
    pub role: PairRole,
    /// What fills it.
    pub what: Referent,
    /// What the role takes of it, drawn beside it ([`given`]); `None`
    /// where it is taken whole, or built into another pose.
    pub gives: Option<Gives>,
}

impl Paired {
    /// **Drawn as the pose of `kind` it makes beside `first`**, the flat
    /// face the same side reads first: a flag's line, a pivot's axis. A
    /// frame's two are each what they give alone.
    pub fn beside(&mut self, kind: VarKind, first: &Self) {
        if matches!(kind, VarKind::Flag | VarKind::Pivot) && first.gives.is_some() {
            self.gives = Some(Gives::Beside(kind, Box::new(first.what.clone())));
        }
    }
}

/// **What a seat takes of the entity it reads.**
#[derive(Clone, Debug, PartialEq)]
pub enum Gives {
    /// A flat face's plane.
    Plane,
    /// A round face's or an edge's axis.
    Axis,
    /// A vertex, or a round face's or a circle's centre.
    Point,
    /// A flat face's normal, or a round face's or an edge's axis,
    /// wherever it stands.
    Direction,
    /// This role of a datum's frame: one of its axes or planes, or its
    /// origin.
    Role(PoseRole),
    /// A rim's, a cone's or a ring's axis with the point on it.
    Pivot,
    /// The pose of this kind it makes beside this flat face
    /// ([`pncad::select::entity_pose_beside`]): a flag, whose line is
    /// drawn the way it runs, or a pivot.
    Beside(VarKind, Box<Referent>),
}

/// **The picks a form or a tool HOLDS**: the second source of marks
/// beside the live selection.
///
/// A held pick outlives the selection that made it. The profile-on-a-face
/// form latches the faces it reads so that an author can click the recipe graph
/// without losing it, and a modal tool keeps its picks until it
/// commits. Nothing in the selection says so, so a picture that marked
/// the selection alone would show no sign of a pick the next click
/// commits against.
///
/// **What the held mark means: a choice a form or tool is holding,
/// which is not the live selection.** It wears the selection's colour
/// (`Theme::held`) and is told from the selection by shape — stripes
/// on a face, a hollow line on an edge (`crate::gpu`).
///
/// **Precedence:** selected over hovered over a pair over held.
/// A held pick that is also the selection or the hover wears that
/// mark; `crate::gpu`'s `fs_main` rules it for faces and
/// [`EdgeLane::DRAW_ORDER`] for edges. The one exception is a pair's:
/// the click that seats an entity leaves it selected, and
/// [`compose`] marks it as the seat it fills.
///
/// A value built per frame from the holders' own state and never
/// kept. Which holders there are is the viewport's to gather, in one
/// place; each held face is narrowed by [`drawn_patch`], so one whose
/// body is not in the picture marks nothing rather than another copy
/// of its name.
#[derive(Clone, Copy, Debug)]
pub struct Held<'a> {
    /// The held face picks, a slot per held face, `None` where that
    /// slot holds nothing.
    pub faces: [Option<&'a FaceSelection>; HELD_FACES],
    /// A held edge SET, if a tool holds one.
    pub edges: Option<HeldEdges<'a>>,
    /// The entities a relation names, each in its role: the focused mate
    /// row's seats.
    pub pairs: &'a [Paired],
    /// The vertices the next pick may name
    /// (`PlacementEditor::point_candidates`), each a dot.
    pub candidates: &'a [VertexSelection],
}

/// **A held edge set, as the marks read it**: the drawn body the edges
/// are on and their names — what a tool holding a set hands over
/// (`crate::blend::BlendTool::held_edges`).
#[derive(Clone, Copy, Debug)]
pub struct HeldEdges<'a> {
    /// The node whose drawn body the edges were picked on.
    pub node: RecipeNodeId,
    /// The output body index within that node's value.
    pub body: u32,
    /// The held edges' names.
    pub names: &'a BTreeSet<StableName>,
}

impl HeldEdges<'_> {
    /// **The held mark**: the drawn segments of the whole set, from one
    /// pass over the body's drawn edges testing membership per edge —
    /// and the index's refusal when some of those edges have no name.
    ///
    /// Not one [`edge_segments`] search per held name, which looks the
    /// name up in the index's name map and then scans the body's whole
    /// edge window for its ids each time — `O(E²)` id comparisons every
    /// frame on a body with `E` edges. The narrowing is a single
    /// selection's: scoped to (node, body), empty for a body this index
    /// does not draw or the display hides, and silent about a held name
    /// with no drawn edge.
    ///
    /// **The refusal is not silent**: a drawn edge with no name cannot
    /// be told held or not, so the segments may be short by it, and
    /// [`EdgeOverlay::held_refused`] carries it to the chrome.
    pub fn mark(
        &self,
        index: &PickIndex,
        display: &DisplayView,
    ) -> (Vec<[f32; 3]>, Option<EdgeNamesRefused>) {
        let drawn = index.edge_names_in(self.node, self.body);
        let mut out = Vec::new();
        for (id, name) in drawn.named {
            if self.names.contains(name) {
                out.extend(edge_id_segments(index, display, id));
            }
        }
        (out, drawn.refused)
    }
}

/// **Everything a frame marks about picks**: the selection and the
/// hover ([`highlight`], [`edge_overlay`]) with every [`Held`] pick
/// added — the held faces' ids in [`Highlight::held`] through
/// [`drawn_patch`], the held edges in [`EdgeOverlay::held`]
/// through [`HeldEdges::mark`], flagged off the set's one body for
/// [`EdgeOverlay::selected_probed`]'s reason, each pair's entity in its
/// role's lane, and each candidate vertex as a dot.
///
/// **An entity a pair lights is not marked selected as well**: picking
/// it is what seated it, and the selection's mark over it would hide
/// which seat it went to until something else was picked.
pub fn compose(
    index: &PickIndex,
    display: &DisplayView,
    selection: &Selection,
    hover: Option<&Hovered>,
    held: &Held<'_>,
) -> (Highlight, EdgeOverlay) {
    let selection = if held.pairs.iter().any(|pair| pair.what.is(selection)) {
        &Selection::None
    } else {
        selection
    };
    let mut pair_faces = [[IdMap::NOTHING; PAIR_FACES]; PairRole::ALL.len()];
    let mut pair_legs = [const { Vec::new() }; PairRole::ALL.len()];
    for Paired { role, what, .. } in held.pairs {
        let at = *role as usize;
        let drawn = lit(index, display, what);
        pair_legs[at].extend(drawn.legs);
        if let Some(id) = drawn.patch
            && !pair_faces[at].contains(&id)
            && let Some(free) = pair_faces[at].iter_mut().find(|id| **id == IdMap::NOTHING)
        {
            *free = id;
        }
    }
    let mut candidates = LegLane::default();
    for vertex in held.candidates {
        if let Some(at) = index.vertex_at_for(vertex, display) {
            candidates.leg(at, at);
        }
    }
    let highlight = Highlight {
        pairs: pair_faces,
        held: held.faces.map(|face| {
            face.and_then(|face| drawn_patch(index, display, face))
                .unwrap_or(IdMap::NOTHING)
        }),
        ..highlight(index, selection, hover)
    };
    let (held_segments, held_refused) = held
        .edges
        .map(|set| set.mark(index, display))
        .unwrap_or_default();
    let edges = EdgeOverlay {
        held: held_segments,
        held_refused,
        held_probed: held.edges.is_some_and(|set| moved(display, set.node)),
        pairs: pair_legs,
        candidates: candidates.into_segments(),
        ..edge_overlay(index, display, selection, hover)
    };
    (highlight, edges)
}

/// How many sides the circle of a plane is drawn with.
const CIRCLE_SIDES: usize = 64;

/// The circle a face's plane is drawn as, where nothing is in its way, as a
/// share of how far the face reaches from its middle: inside the reach, so
/// that the circle of a round face is not its rim, nor the circle of a
/// square one through its corners.
const PLANE_INSET: f64 = 0.8;

/// How far that circle stands off the edges that run along it, as a share
/// of the reach, where the face has the room ([`clear_radius`]).
const PLANE_CLEAR: f64 = 0.08;

/// The least that circle is, as a share of the reach.
const PLANE_LEAST: f64 = 0.3;

/// **How far a side may turn off a circle and still run along it**, as the
/// tangent of the angle between them ([`along_circles`]): about 20 degrees.
const ALONG: f64 = 0.36;

/// How near two runs round a face's middle are, as a share of the reach,
/// to be one ([`rounds`]): the arcs of one circle stand at slightly
/// different distances from a middle that is measured.
const ONE_ROUND: f64 = 0.01;

/// The difference in how far off two circles stand, as a share of the
/// reach, that is rounding and no difference ([`radius_off`]).
const AS_FAR: f64 = 1.0e-6;

/// How far past the body an axis is drawn at each end, as a share of the
/// body's reach along it and across it: enough that the axis of a solid
/// part stands clear of it.
const AXIS_OVERSHOOT: f64 = 0.25;

/// How far past the body a plane drawn across it reaches
/// ([`plane_across`]), as a share of the body's reach over the plane.
const PLANE_OVERSHOOT: f64 = 0.15;

/// How long an axis's arrowhead is, as a share of the overshoot it stands
/// in, and half as wide.
const ARROWHEAD: f64 = 0.35;

/// How long the arrowhead of a plane's normal is, as a share of the reach of
/// what the plane is drawn for, and half as wide.
const NORMAL_HEAD: f64 = 0.15;

/// How long an arm of the cross at a short face's point is ([`undercut`]),
/// as a share of how far the body reaches from it.
const SHORT_ARM: f64 = 0.03;

/// How long the normal of a plane drawn across a body is
/// ([`plane_across`]), as a share of the body's reach over it. A face's own
/// is as long as the face's reach, which is the shorter.
const ACROSS_NORMAL: f64 = 0.5;

/// **The body `on` as a name read on it is scoped**: a node's one output,
/// or, of a node with several (a split's two halves), the variable of the
/// output drawn. `None` for an output the node does not have.
#[must_use]
pub fn named_at(eval: &Evaluation<f64>, on: crate::nodes::DrawnBody) -> Option<At> {
    match eval.named_outputs(on.node()).as_slice() {
        [_] | [] => Some(At::Node(on.node())),
        _ => eval
            .body_read_of(on.node(), on.body())
            .map(|(var, _)| At::Read(var)),
    }
}

/// **The plane, axis, point or direction `what` gives a seat that takes
/// `gives` of it, as legs** where the picture draws the body it is on: a
/// plane as a circle on the face with its normal standing off it, an axis
/// as a line past both ends of the body with an arrowhead at the end it
/// points to and a dot at each, a point as a dot, a direction as the
/// normal or the axis it runs along, a flag's line as an axis is, the way
/// the line runs, and a pivot as its axis and its point. Empty where the picture does not draw
/// `what`, and where it gives none.
///
/// A pose that does not read draws nothing here: a mate that reads it is
/// refused with why, on its row.
///
/// `eval` is the evaluation `index` was built from.
#[must_use]
pub fn given(
    index: &PickIndex,
    display: &DisplayView,
    eval: &Evaluation<f64>,
    tol: Tol,
    what: &Referent,
    gives: &Gives,
) -> Vec<[f32; 3]> {
    let (name, on) = match (what, gives) {
        (Referent::Datum(node), Gives::Role(role)) => {
            return datum_given(&index.drawn_outline(*node, display), *role);
        }
        (Referent::Datum(_), _) | (Referent::Entity(..), Gives::Role(_)) => return Vec::new(),
        (Referent::Entity(name, on), _) => (name, *on),
    };
    let (node, body) = (on.node(), on.body());
    if display.hides(node, body) {
        return Vec::new();
    }
    let map = display.display_map(node);
    let point = |at: Point3<f64>| map.map_or(at, |map| map.transform_point(at));
    let turn = |dir: Vec3<f64>| map.map_or(dir, |map| map.transform_vec(dir));
    let pose = |kind| {
        let at = named_at(eval, on)?;
        // The mate that reads it states a refusal on its row.
        pncad::select::entity_pose(eval, at, name, kind, tol)
            .ok()?
            .ok()?
    };
    let plane = |rim: bool| match pose(VarKind::Plane)? {
        PoseValue::Plane { normal, .. } => {
            let (name, node, body) = (name.clone(), node, body);
            let id = drawn_patch(index, display, &FaceSelection { name, node, body })?;
            let corners = index.patch_corners(id, display);
            let normal = turn(normal.get());
            let (centre, reach) = middle(&corners, normal)?;
            let round =
                rim.then(|| clear_radius(centre, normal, reach, &index.patch_loops(id, display)));
            Some(plane_legs(centre, normal * reach, reach, round))
        }
        _ => None,
    };
    let along = |foot, dir: Vec3<f64>| {
        axis_legs(
            point(foot),
            turn(dir),
            &index.body_points(node, body, display),
        )
    };
    let axis = || match pose(VarKind::Axis)? {
        PoseValue::Axis(line) => Some(along(line.foot(), line.dir().get())),
        _ => None,
    };
    let beside = |kind, face: &Referent| {
        let Referent::Entity(face, of) = face else {
            return None;
        };
        let read = [(named_at(eval, *of)?, face), (named_at(eval, on)?, name)];
        pncad::select::entity_pose_beside(eval, read, kind, tol)
            .ok()?
            .ok()?
    };
    let two_part = |pose: PoseValue<f64>| match pose {
        PoseValue::Flag(flag) => Some(along(flag.line().foot(), flag.line().dir().get())),
        PoseValue::Pivot { point: at, dir } => {
            let mut legs = along(at, dir.get());
            legs.extend(dot(point(at)));
            Some(legs)
        }
        _ => None,
    };
    match gives {
        Gives::Plane => plane(true),
        Gives::Axis => axis(),
        Gives::Point => match pose(VarKind::Point) {
            Some(PoseValue::Point { position }) => Some(dot(point(position))),
            _ => None,
        },
        Gives::Direction => plane(false).or_else(axis),
        Gives::Pivot => pose(VarKind::Pivot).and_then(two_part),
        Gives::Beside(kind, face) => beside(*kind, face).and_then(two_part),
        Gives::Role(_) => None,
    }
    .unwrap_or_default()
}

/// **The plane a split, a mirror or a draft takes, drawn across the body it
/// is taken for** (`body`: its node, and its read): the circle and the normal
/// a mate's plane is drawn as ([`given`]), about the middle of the body as
/// it stands over the plane and [`PLANE_OVERSHOOT`] past its reach there,
/// wherever the plane lies along the normal. So it runs past the face it
/// was read off, and shows clear of the body from any side.
///
/// It is drawn where the picture draws the body: across the body itself,
/// or, where only copies of it are drawn, across each of them, carried as
/// the copy is. A body drawn as neither (it went into another, or is
/// hidden), or none held, leaves it across what is drawn of the plane's
/// space, by the same rule. Empty where nothing of that space is drawn, and where the body and
/// the plane are in different spaces, which the commit refuses.
///
/// `landed` is the pair `index` was built from.
#[must_use]
pub fn plane_across(
    index: &PickIndex,
    display: &DisplayView,
    landed: (&Doc<ProfileProgram>, &Evaluation<f64>),
    plane: &crate::session::TakenPlane,
    body: Option<&(RecipeNodeId, pncad::document::Operand)>,
) -> Vec<[f32; 3]> {
    let (doc, eval) = landed;
    if body.is_some_and(|(_, read)| doc.operand_space(read) != plane.space) {
        return Vec::new();
    }
    let shown =
        |of: &dyn Fn(RecipeNodeId, u32) -> bool| drawings(index, display, landed, plane.space, of);
    let mut across = body.map_or_else(Vec::new, |(held, read)| {
        let read = crate::session::as_body(doc, read.clone());
        match crate::world::read_var(doc, &read).and_then(|var| eval.read_port(var)) {
            Some(output) => shown(&|node, body| output_of(eval, node, body) == Some(output)),
            // A split whose half is still to choose: both halves.
            None => shown(&|node, _| node == *held),
        }
    });
    if across.is_empty() {
        across = shown(&|node, _| doc.node_space(node) == plane.space);
    }
    let mut legs = Vec::new();
    for Drawing { map, mut points } in across {
        let foot = map.map_or(plane.foot, |map| map.transform_point(plane.foot));
        let normal = map.map_or(plane.normal, |map| map.transform_vec(plane.normal));
        for at in &mut points {
            *at = *at - normal * (*at - foot).dot(normal);
        }
        if let Some((centre, reach)) = middle(&points, normal) {
            let radius = reach * (1.0 + PLANE_OVERSHOOT);
            let normal = normal * (ACROSS_NORMAL * reach);
            legs.extend(plane_legs(centre, normal, reach, Some(radius)));
        }
    }
    legs
}

/// **The line a leaning extrude runs along**, through the middle of its
/// profile and past both ends of the body, an arrow towards its far end:
/// drawn while the extrude is the selection. It is drawn where the picture
/// draws the body, by [`plane_across`]'s rule: across the body itself or
/// each drawn copy of it, and a body drawn as neither (it went into
/// another) across what is drawn of its space. Empty for a straight
/// extrude, whose profile already shows the way it runs, and for any other
/// node.
///
/// `landed` is the pair `index` was built from.
#[must_use]
pub fn slant_line(
    index: &PickIndex,
    display: &DisplayView,
    landed: (&Doc<ProfileProgram>, &Evaluation<f64>),
    node: RecipeNodeId,
) -> Vec<[f32; 3]> {
    let Some((foot, dir)) = slant(landed, node) else {
        return Vec::new();
    };
    let (doc, eval) = landed;
    let space = doc.node_space(node);
    let shown =
        |of: &dyn Fn(RecipeNodeId, u32) -> bool| drawings(index, display, landed, space, of);
    let mut along = shown(&|at, body| output_of(eval, at, body) == Some((node, 0)));
    if along.is_empty() {
        along = shown(&|at, _| doc.node_space(at) == space);
    }
    along
        .into_iter()
        .flat_map(|Drawing { map, points }| {
            let foot = map.map_or(foot, |map| map.transform_point(foot));
            let dir = map.map_or(dir, |map| map.transform_vec(dir));
            axis_legs(foot, dir, &points)
        })
        .collect()
}

/// The middle of a leaning extrude's profile and the unit direction the
/// extrude runs in, in its space's coordinates; `None` where `node` is no
/// extrude or runs along its profile's normal, and where its profile has
/// no value to stand on.
fn slant(
    (doc, eval): (&Doc<ProfileProgram>, &Evaluation<f64>),
    node: RecipeNodeId,
) -> Option<(Point3<f64>, Vec3<f64>)> {
    let held = doc.node(node)?;
    let Node::Extrude { profile, .. } = held else {
        return None;
    };
    let by = pncad::document::extrude_translation(held, doc.nominal_env())?;
    if by.x == 0.0 && by.y == 0.0 {
        return None;
    }
    let (drawn, _) = eval.read_port(*profile)?;
    let pncad::document::ValuePayload::Profile(drawn) = &eval.value(drawn)?.payload else {
        return None;
    };
    let [lo, hi] = crate::sketch::extent(&drawn.validated)?;
    let mid = |k: usize| pncad::geom::mid_param(lo[k], hi[k]);
    let middle = Point3::new(mid(0), mid(1), 0.0);
    let dir = by.direction_and_length().0;
    Some(match drawn.drawn_frame() {
        Some(frame) => (frame.transform_point(middle), frame.transform_vec(dir)),
        None => (middle, dir),
    })
}

/// **Bodies drawn together**, and the map that takes the coordinates of the
/// space they are written in to where they are drawn; `None` where that is
/// no map.
struct Drawing {
    map: Option<Affine3<f64>>,
    points: Vec<Point3<f64>>,
}

/// **Where the picture draws the bodies of `space` that `of` takes**: as
/// themselves, all in one drawing, or, where it draws none of them, as
/// their copies at any depth ([`crate::world::copy_source`]), each copy a
/// drawing of its own.
fn drawings(
    index: &PickIndex,
    display: &DisplayView,
    (doc, eval): (&Doc<ProfileProgram>, &Evaluation<f64>),
    space: Option<VarId>,
    of: &dyn Fn(RecipeNodeId, u32) -> bool,
) -> Vec<Drawing> {
    let parts = || index.parts().iter().map(|part| (part.node(), part.body()));
    let points: Vec<_> = parts()
        .filter(|&(node, body)| of(node, body))
        .flat_map(|(node, body)| index.body_points(node, body, display))
        .collect();
    if !points.is_empty() {
        let map = space.and_then(|space| display.outline_map(space.into(), None));
        return vec![Drawing { map, points }];
    }
    // One placement moves all of what it copies as one, but a repeating
    // one, each of whose bodies is a copy of its own.
    let mut copies = std::collections::BTreeMap::new();
    for (node, body) in parts() {
        let mut at = (node, body);
        while let Some(source) = crate::world::copy_source(doc, at.0, at.1) {
            at = (source.operation, source.body);
            if of(at.0, at.1) {
                break;
            }
        }
        if at == (node, body) || !of(at.0, at.1) {
            continue;
        }
        let points = index.body_points(node, body, display);
        if let Some(carry) = index.copy_carry(eval, (node, body), at)
            && !points.is_empty()
        {
            let member = crate::world::repeats(doc, node).then_some(body);
            let drawing = copies.entry((node, member)).or_insert_with(|| Drawing {
                map: crate::scene::composed(display.display_map(node), Some(carry)),
                points: Vec::new(),
            });
            drawing.points.extend(points);
        }
    }
    copies.into_values().collect()
}

/// The operation and the port that body `body` of `node` is read at.
fn output_of(eval: &Evaluation<f64>, node: RecipeNodeId, body: u32) -> Option<(RecipeNodeId, u8)> {
    let (var, _) = eval.body_read_of(node, body)?;
    eval.read_port(var)
}

/// **What the picture draws of `what`, whole**: the legs of an edge, a
/// vertex or a datum's square and axes, which a seat taking it whole
/// takes. A face has none.
#[must_use]
pub fn drawn_legs(index: &PickIndex, display: &DisplayView, what: &Referent) -> Vec<[f32; 3]> {
    lit(index, display, what).legs
}

/// [`given`] of a datum's frame through `role`, off its drawing
/// ([`crate::sketch::ShownDatum`]): its square, its x and y axes from its
/// origin, and its z axis twice as long. A role of no frame gives none.
fn datum_given(drawing: &[Vec<Point3<f64>>], role: PoseRole) -> Vec<[f32; 3]> {
    let [_, x, y, z] = drawing else {
        return Vec::new();
    };
    let along = |line: &[Point3<f64>]| match line {
        [origin, tip] => Some((*origin, *tip - *origin)),
        _ => None,
    };
    let (Some((origin, x)), Some((_, y)), Some((_, z))) = (along(x), along(y), along(z)) else {
        return Vec::new();
    };
    let half = x.norm();
    let unit = |v: Vec3<f64>| v.direction_and_length().0 * half;
    let axis = |v: Vec3<f64>| {
        let v = unit(v);
        arrow(origin - v * 2.0, origin + v * 3.0, half * 0.5)
    };
    match role {
        PoseRole::X => axis(x),
        PoseRole::Y => axis(y),
        PoseRole::Z => axis(z),
        PoseRole::Xy => plane_legs(origin, unit(z), half, Some(half * PLANE_INSET)),
        PoseRole::Yz => plane_legs(origin, unit(x), half, Some(half * PLANE_INSET)),
        PoseRole::Zx => plane_legs(origin, unit(y), half, Some(half * PLANE_INSET)),
        PoseRole::Origin => dot(origin),
        PoseRole::Normal
        | PoseRole::Direction
        | PoseRole::Axis
        | PoseRole::Point
        | PoseRole::Plane
        | PoseRole::Line => Vec::new(),
    }
}

/// A point as a leg of no length, which the renderer draws as a dot.
fn dot(at: Point3<f64>) -> Vec<[f32; 3]> {
    LegLane::of_polyline(&[at, at]).into_segments()
}

/// The middle of what `corners` span across `normal`, and how far they
/// reach from it.
fn middle(corners: &[Point3<f64>], normal: Vec3<f64>) -> Option<(Point3<f64>, f64)> {
    let mut centre = *corners.first()?;
    for side in across(normal) {
        let (low, high) = corners
            .iter()
            .map(|&at| (at - centre).dot(side))
            .fold((f64::INFINITY, f64::NEG_INFINITY), |(low, high), along| {
                (low.min(along), high.max(along))
            });
        centre = centre + side * (0.5 * (low + high));
    }
    let reach = corners
        .iter()
        .map(|&at| (at - centre).norm())
        .fold(0.0, f64::max);
    Some((centre, reach))
}

/// Two directions square to `along` and to each other, as long as it.
fn across(along: Vec3<f64>) -> [Vec3<f64>; 2] {
    let (dir, length) = along.direction_and_length();
    // Any direction off the line turns to one square to it.
    let off = if dir.x.abs() < 0.5 {
        Vec3::new(1.0, 0.0, 0.0)
    } else {
        Vec3::new(0.0, 1.0, 0.0)
    };
    let (u, _) = dir.cross(off).direction_and_length();
    let u = u * length;
    [u, dir.cross(u)]
}

/// **The radius of a face's circle about its middle, so that it lies along
/// no edge of the face** ([`radius_off`] what [`rounds`] finds). `loops` are
/// the face's outline and its holes, a side at a time. The circle is
/// outside a hole that the middle is in, and otherwise at least
/// [`PLANE_LEAST`] of the reach.
fn clear_radius(
    centre: Point3<f64>,
    normal: Vec3<f64>,
    reach: f64,
    loops: &[Vec<[Point3<f64>; 2]>],
) -> f64 {
    let far = |sides: &Vec<[Point3<f64>; 2]>| {
        let reaches = sides.iter().flatten().map(|&at| (at - centre).norm());
        reaches.fold(0.0, f64::max)
    };
    // The outline is the loop that reaches furthest.
    let outline = loops
        .iter()
        .enumerate()
        .max_by(|(_, a), (_, b)| far(a).total_cmp(&far(b)))
        .map(|(at, _)| at);
    let least = loops
        .iter()
        .enumerate()
        .filter(|&(at, sides)| Some(at) != outline && goes_round(centre, normal, sides))
        .map(|(_, sides)| far(sides))
        .fold(PLANE_LEAST * reach, f64::max);
    radius_off(&rounds(centre, reach, loops), least, reach)
}

/// **What of a face runs round its middle**, as the nearest and the
/// furthest each run is from it, nearest first and none over another: an
/// arc about the middle, and a side where it passes square to the middle
/// ([`along_circles`]). A side that crosses such circles is no run.
fn rounds(centre: Point3<f64>, reach: f64, loops: &[Vec<[Point3<f64>; 2]>]) -> Vec<[f64; 2]> {
    let mut runs: Vec<[f64; 2]> = loops
        .iter()
        .flatten()
        .filter_map(|&side| along_circles(centre, side))
        .collect();
    runs.sort_by(|a, b| a[0].total_cmp(&b[0]));
    let mut rounds: Vec<[f64; 2]> = Vec::new();
    for [low, high] in runs {
        match rounds.last_mut() {
            Some(last) if low <= last[1] + ONE_ROUND * reach => last[1] = last[1].max(high),
            _ => rounds.push([low, high]),
        }
    }
    rounds
}

/// **The radius from `least` to `reach` that stands clear of `rounds`**:
/// the one nearest [`PLANE_INSET`] of the reach that stands [`PLANE_CLEAR`]
/// of it off them all, or, where none does, the one that stands furthest
/// off.
fn radius_off(rounds: &[[f64; 2]], least: f64, reach: f64) -> f64 {
    let clear = PLANE_CLEAR * reach;
    let wanted = PLANE_INSET * reach;
    // How far off them all a radius stands, no more than is asked.
    let off = |radius: f64| {
        let off = rounds
            .iter()
            .map(|&[low, high]| (low - radius).max(radius - high).max(0.0));
        off.fold(clear, f64::min)
    };
    let beside = rounds
        .iter()
        .flat_map(|&[low, high]| [low - clear, high + clear]);
    let between = rounds
        .windows(2)
        .map(|pair| 0.5 * (pair[0][1] + pair[1][0]));
    let middle = 0.5 * (least + reach);
    let radii: Vec<(f64, f64)> = [wanted, middle]
        .into_iter()
        .chain(beside)
        .chain(between)
        .filter(|radius| (least..=reach).contains(radius))
        .map(|radius| (radius, off(radius)))
        .collect();
    let furthest = radii.iter().map(|&(_, off)| off).fold(0.0, f64::max);
    radii
        .into_iter()
        .filter(|&(_, off)| off >= furthest - AS_FAR * reach)
        .map(|(radius, _)| radius)
        .min_by(|a, b| (a - wanted).abs().total_cmp(&(b - wanted).abs()))
        .unwrap_or(middle)
}

/// **Where `side` runs along circles about `centre`**: the nearest and the
/// furthest it is from it over the stretch that turns no more than
/// [`ALONG`] off one, or `None` where no stretch of it does. The side of a
/// drawn arc about `centre` does so whole.
fn along_circles(centre: Point3<f64>, side: [Point3<f64>; 2]) -> Option<[f64; 2]> {
    let [from, to] = side;
    let (dir, length) = (to - from).direction_and_length();
    if length <= 0.0 {
        return None;
    }
    // Along the side from its point nearest the centre, `near` off it.
    let start = (from - centre).dot(dir);
    let near = ((from - centre) - dir * start).norm();
    let low = start.max(-ALONG * near);
    let high = (start + length).min(ALONG * near);
    if low > high {
        return None;
    }
    let least = if low <= 0.0 && high >= 0.0 {
        0.0
    } else {
        low.abs().min(high.abs())
    };
    let most = low.abs().max(high.abs());
    let out = |along: f64| Vec3::new(near, along, 0.0).norm();
    Some([out(least), out(most)])
}

/// Whether the loop `sides`, square to `normal`, goes round `centre`: a
/// line out of it crosses an odd number of them.
fn goes_round(centre: Point3<f64>, normal: Vec3<f64>, sides: &[[Point3<f64>; 2]]) -> bool {
    let [u, v] = across(normal.direction_and_length().0);
    let crossed = sides.iter().filter(|&&[from, to]| {
        let (from, to) = (from - centre, to - centre);
        let (low, high) = (from.dot(v), to.dot(v));
        let at = || from.dot(u) + (to - from).dot(u) * low / (low - high);
        (low > 0.0) != (high > 0.0) && at() > 0.0
    });
    crossed.count() % 2 == 1
}

/// **A plane as legs**: where `round`, a circle of that radius square to
/// `normal` about `centre`, a side at a time; then an arrowhead at the tip
/// of `normal`, since the two sides of a plane are told apart by which way
/// it points, in the measure of `reach`; and `normal` last, standing off
/// `centre`.
fn plane_legs(
    centre: Point3<f64>,
    normal: Vec3<f64>,
    reach: f64,
    round: Option<f64>,
) -> Vec<[f32; 3]> {
    let mut lane = LegLane::default();
    if let Some(radius) = round {
        let [u, v] = across(normal.direction_and_length().0 * radius);
        let round: Vec<Point3<f64>> = (0..=CIRCLE_SIDES)
            .map(|i| {
                // period: angle — an angle by construction at f64, where Period::angle() would
                // read the same τ
                let turn = core::f64::consts::TAU * i as f64 / CIRCLE_SIDES as f64;
                centre + u * Real::cos(turn) + v * Real::sin(turn)
            })
            .collect();
        lane.polyline(&round);
    }
    let tip = centre + normal;
    let back = normal.direction_and_length().0 * -(NORMAL_HEAD * reach);
    arrowhead(&mut lane, tip, back);
    lane.leg(centre, tip);
    lane.into_segments()
}

/// The line through `foot` along `dir`, past both ends of `body` by
/// [`AXIS_OVERSHOOT`] of its reach, as an [`arrow`] along `dir`.
fn axis_legs(foot: Point3<f64>, dir: Vec3<f64>, body: &[Point3<f64>]) -> Vec<[f32; 3]> {
    let (mut low, mut high, mut across) = (f64::INFINITY, f64::NEG_INFINITY, 0.0_f64);
    for &at in body {
        let along = (at - foot).dot(dir);
        low = low.min(along);
        high = high.max(along);
        across = across.max(((at - foot) - dir * along).norm());
    }
    if low > high {
        return Vec::new();
    }
    let past = (high - low).max(across) * AXIS_OVERSHOOT;
    arrow(
        foot + dir * (low - past),
        foot + dir * (high + past),
        past * ARROWHEAD,
    )
}

/// **A line from `tail` to `tip`, which it points to**: the line first,
/// then an arrowhead `head` long in two planes, so it reads as one from
/// any side, and a dot at each end, so that a line seen end-on is still a
/// mark.
fn arrow(tail: Point3<f64>, tip: Point3<f64>, head: f64) -> Vec<[f32; 3]> {
    let mut lane = LegLane::default();
    lane.leg(tail, tip);
    arrowhead(&mut lane, tip, (tail - tip).direction_and_length().0 * head);
    lane.leg(tail, tail);
    lane.leg(tip, tip);
    lane.into_segments()
}

/// An arrowhead at `tip`, `back` long and half as wide, in two planes.
fn arrowhead(lane: &mut LegLane, tip: Point3<f64>, back: Vec3<f64>) {
    for side in across(back * 0.5) {
        lane.leg(tip, tip + back + side);
        lane.leg(tip, tip + back - side);
    }
}

/// **Whether the picture shows a [`Referent`]**, and why not.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shown {
    /// It is drawn, so a mark on it is seen.
    Drawn,
    /// It is, or its body is, out of the picture: hidden, or not drawn.
    Hidden,
    /// Its body is drawn and has no such entity any more.
    Gone,
}

/// **Whether the picture `index` draws shows `what`**: what [`compose`]
/// lights is what this answers [`Shown::Drawn`] for.
#[must_use]
pub fn shown(index: Option<&PickIndex>, display: &DisplayView, what: &Referent) -> Shown {
    let Some(index) = index else {
        return Shown::Hidden;
    };
    let drawn = lit(index, display, what);
    match what {
        _ if drawn.patch.is_some() || !drawn.legs.is_empty() => Shown::Drawn,
        Referent::Entity(_, on)
            if !display.hides(on.node(), on.body())
                && index
                    .parts()
                    .iter()
                    .any(|part| (part.node(), part.body()) == (on.node(), on.body())) =>
        {
            Shown::Gone
        }
        Referent::Entity(..) | Referent::Datum(_) => Shown::Hidden,
    }
}

/// What a [`Referent`] lights: a patch, or legs.
#[derive(Default)]
struct Lit {
    patch: Option<u32>,
    legs: Vec<[f32; 3]>,
}

/// **What the picture draws of `what`**: a face's patch, an edge's
/// polyline, a vertex's cross, a datum's square; nothing where the
/// picture draws none of it.
fn lit(index: &PickIndex, display: &DisplayView, what: &Referent) -> Lit {
    use pncad::prelude::EntityKind;
    let (name, node, body) = match what {
        Referent::Datum(node) => {
            return Lit {
                legs: outline_segments(index, display, *node),
                patch: None,
            };
        }
        Referent::Entity(name, on) => (name.clone(), on.node(), on.body()),
    };
    match name.kind {
        EntityKind::Face => Lit {
            patch: drawn_patch(index, display, &FaceSelection { name, node, body }),
            legs: Vec::new(),
        },
        EntityKind::Edge => Lit {
            legs: edge_segments(index, display, &EdgeSelection { name, node, body }),
            patch: None,
        },
        EntityKind::Vertex => Lit {
            legs: vertex_segments(index, display, &VertexSelection { name, node, body }),
            patch: None,
        },
        EntityKind::Body => Lit::default(),
    }
}

/// **Which mark a clearance row's witness wears**: the row is
/// selected, or the pointer is over it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WitnessLit {
    /// The row is the selection: the selection's mark.
    Selected,
    /// The pointer is over the row: the hover's mark.
    Hovered,
}

/// **A clearance row's witness pair, marked** over what a frame already
/// marks: its two faces lit in the selection's lanes or the hover's
/// ([`Highlight::selected`] and [`Highlight::selected_second`], or the
/// hovered pair), and the leg between its two points drawn in the
/// matching edge lane, where the picture draws each end
/// ([`crate::pickindex::witness_leg`]).
///
/// A face the picture does not draw lights nothing, by [`drawn_patch`]'s
/// rule; the leg is drawn either way, since its ends are points of the
/// faces wherever those are. A leg the display seam cannot hold is
/// not drawn ([`LegLane`]).
pub fn witness(
    index: &PickIndex,
    display: &DisplayView,
    witnessed: &crate::session::Witnessed<'_>,
    lit: WitnessLit,
    (highlight, edges): (&mut Highlight, &mut EdgeOverlay),
) {
    let [a, b] = witnessed
        .faces
        .each_ref()
        .map(|face| drawn_patch(index, display, face).unwrap_or(IdMap::NOTHING));
    let [face_a, face_b] = &witnessed.faces;
    let [from, to] = crate::pickindex::witness_leg(
        display,
        witnessed.computing,
        [
            (face_a.node, witnessed.points[0]),
            (face_b.node, witnessed.points[1]),
        ],
    );
    let mut leg = LegLane::default();
    leg.leg(from, to);
    let (first, second, lane, probed) = lit.lanes(highlight, edges);
    *first = a;
    *second = b;
    lane.extend(leg.into_segments());
    *probed |= moved(display, face_a.node) || moved(display, face_b.node);
}

/// **What a claim about a mould fails on, marked** over what a frame already
/// marks, as a clearance row's witness is ([`witness`]): its faces lit, and
/// the undercut's line drawn from the point where it leaves the body to the
/// one where it enters again, or a cross at the point where the short face
/// leans the least.
///
/// It is drawn where the picture draws the body, by [`plane_across`]'s
/// rule: on the body itself or on each drawn copy of it, and for a body
/// drawn as neither, over what is drawn of its space.
///
/// `landed` is the pair `index` was built from.
pub fn undercut(
    index: &PickIndex,
    display: &DisplayView,
    landed: (&Doc<ProfileProgram>, &Evaluation<f64>),
    failure: &crate::nodes::MouldFailure,
    lit: WitnessLit,
    (highlight, edges): (&mut Highlight, &mut EdgeOverlay),
) {
    let (doc, eval) = landed;
    let output = Some(failure.output);
    let shown = |of: &dyn Fn(RecipeNodeId, u32) -> bool| {
        drawings(index, display, landed, failure.space, of)
    };
    let mut on = shown(&|node, body| output_of(eval, node, body) == output);
    if on.is_empty() {
        on = shown(&|node, _| doc.node_space(node) == failure.space);
    }
    let mut lane = LegLane::default();
    for Drawing { map, points } in on {
        let ends: Vec<Point3<f64>> = (failure.points.iter())
            .map(|&at| map.map_or(at, |map| map.transform_point(at)))
            .collect();
        match ends[..] {
            [from, to] => lane.leg(from, to),
            [at] => {
                let far = (points.iter()).fold(0.0_f64, |far, &p| far.max((p - at).norm()));
                let arm = far * SHORT_ARM;
                lane.leg(at, at);
                for leg in [
                    Vec3::new(arm, 0.0, 0.0),
                    Vec3::new(0.0, arm, 0.0),
                    Vec3::new(0.0, 0.0, arm),
                ] {
                    lane.leg(at - leg, at + leg);
                }
            }
            _ => {}
        }
    }
    let mut parts = carrying(index, eval, output);
    parts.extend(copying(index, doc, output));
    let patch = |name: &StableName| {
        parts.iter().find_map(|&(node, body)| {
            let face = FaceSelection {
                name: name.clone(),
                node,
                body,
            };
            drawn_patch(index, display, &face)
        })
    };
    let face = |at: usize| {
        (failure.faces.get(at))
            .and_then(patch)
            .unwrap_or(IdMap::NOTHING)
    };
    let (first, second, drawn, probed) = lit.lanes(highlight, edges);
    *first = face(0);
    *second = face(1);
    drawn.extend(lane.into_segments());
    *probed |= parts.iter().any(|&(node, _)| moved(display, node));
}

impl WitnessLit {
    /// The two faces' lanes, the legs' lane and its probe flag.
    fn lanes<'a>(
        self,
        highlight: &'a mut Highlight,
        edges: &'a mut EdgeOverlay,
    ) -> (
        &'a mut u32,
        &'a mut u32,
        &'a mut Vec<[f32; 3]>,
        &'a mut bool,
    ) {
        match self {
            Self::Selected => (
                &mut highlight.selected,
                &mut highlight.selected_second,
                &mut edges.selected,
                &mut edges.selected_probed,
            ),
            Self::Hovered => (
                &mut highlight.hovered,
                &mut highlight.hovered_second,
                &mut edges.hovered,
                &mut edges.hovered_probed,
            ),
        }
    }
}

/// Whether `node` is drawn in a space under a display frame
/// ([`DisplayView::space_frame`]) — the one read behind every probe
/// flag on an [`EdgeOverlay`], as the scene's probe flag.
fn moved(display: &DisplayView, node: RecipeNodeId) -> bool {
    display.space_frame(node).is_some()
}

/// The edge marks a frame draws: the drawn polylines of the marked
/// edges, and the other world-space lanes drawn over the solid, as
/// line-list segment pairs in world space.
///
/// **A value, so the marking is checkable without pixels.** A test
/// asserts which segments a selection lights and where they are; what
/// colour they come out is the theme's answer and the shader's, and
/// neither is asserted here.
///
/// The buffers are `f32` because that is what a GPU consumes and this
/// is the display seam. **The narrowing itself is not spelled here**
/// — [`crate::narrowing::Narrow`] is the one door every lane crosses,
/// so this doc no longer holds sites in correspondence by naming
/// them, which is a job a sentence cannot keep: the one it replaced
/// said *the same cast that `SceneMesh` makes* and there were three
/// such casts, not two.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct EdgeOverlay {
    /// The selected edge's segments, two positions per segment.
    pub selected: Vec<[f32; 3]>,
    /// The hovered edge's segments, two positions per segment —
    /// **empty when the hovered edge is the selected one**, which is
    /// the opposite of [`Highlight`]'s convention. [`edge_overlay`]
    /// states why it is decided at this end.
    pub hovered: Vec<[f32; 3]>,
    /// The selected profile's or datum's outline, or the line a selected
    /// extrude leans along ([`slant_line`]), two positions per segment.
    pub selected_outline: Vec<[f32; 3]>,
    /// The hovered profile's or datum's outline, empty where it is the
    /// selected one.
    pub hovered_outline: Vec<[f32; 3]>,
    /// Whether the selected edge belongs to a free-moved instance.
    ///
    /// **The base a mark composites over is the same base the shaded
    /// pass uses**, and on a probed part that base already carries the
    /// probe tint — G3's honesty requirement, which a mark drawn over
    /// the un-probed body colour would quietly undo on exactly the
    /// geometry it is about.
    ///
    /// One flag per lane rather than per segment, which is enough
    /// while every lane's edges are on one body: the selection and the
    /// hover are one edge each, and a held set is on one body
    /// ([`EdgeOverlay::held_probed`]). A lane spanning several
    /// instances would want a flag per member.
    pub selected_probed: bool,
    /// Whether the hovered edge belongs to a free-moved instance. See
    /// [`EdgeOverlay::selected_probed`].
    pub hovered_probed: bool,
    /// **A failure's site's edges and vertices** ([`site`]), and the
    /// failing place on each failed profile's loops
    /// (`crate::sketch::StandIn::lit`), two positions per segment: the
    /// site's own lane, a band wider than the marks of a pick, under
    /// them ([`EdgeLane`]).
    pub site: Vec<[f32; 3]>,
    /// **The edges a tool HOLDS** ([`Held::edges`]), two positions per
    /// segment: the held mark. Not narrowed against the selected or
    /// hovered edge — [`Held`] states which wins.
    pub held: Vec<[f32; 3]>,
    /// **What the index could not name on the held body**
    /// ([`HeldEdges::mark`]): [`EdgeOverlay::held`] may be short by
    /// those edges. `None` when every drawn edge there is named, and
    /// when nothing is held.
    pub held_refused: Option<EdgeNamesRefused>,
    /// Whether the held edges belong to a free-moved instance — one
    /// flag, because a held set is on one body
    /// ([`crate::nodes::DrawnBody`]). See
    /// [`EdgeOverlay::selected_probed`].
    pub held_probed: bool,
    /// **The edges, vertices and datum squares a pair's roles light**
    /// ([`Held::pairs`]), a lane per role in [`PairRole::ALL`]'s order.
    pub pairs: [Vec<[f32; 3]>; PairRole::ALL.len()],
    /// **The vertices the next pick may name** ([`Held::candidates`]),
    /// each a leg of no length: a dot (`crate::gpu`).
    pub candidates: Vec<[f32; 3]>,
    /// **What each role takes of the entities lit in it** ([`given`]), a
    /// lane per role in [`PairRole::ALL`]'s order.
    /// A split's, a mirror's or a draft's plane ([`plane_across`]) is in the
    /// first's.
    pub given: [Vec<[f32; 3]>; PairRole::ALL.len()],
    /// **What a click where the pointer is would give each role**
    /// (`crate::placement::PlacementEditor::offered`,
    /// `crate::combine::PlaneSeats::clicked`), as
    /// [`EdgeOverlay::given`] is laid out.
    pub offered: [Vec<[f32; 3]>; PairRole::ALL.len()],
    /// **Segments that are not in the document at all**: the
    /// wireframe of something a form is composing, in the same
    /// line-list shape as the marks above.
    ///
    /// It rides here rather than in a pass of its own because it is
    /// the same drawing — world-space segments over the solid, depth
    /// tested, writing no depth — and a second pass would be a second
    /// place for that to be got right. What separates it is the MARK:
    /// a preview is drawn in the theme's probe tint, the mark that
    /// means "this placement is not committed" (G3's honesty
    /// requirement), so a wireframe can never be mistaken for a
    /// selection of something that exists.
    pub preview: Vec<[f32; 3]>,
    /// **What a preview's fillet steps construct**: each step's
    /// whole carriers and its fillet circle, in the theme's
    /// construction colour, under the preview's kept pieces.
    ///
    /// A lane of its own because it is not the profile: most of it is
    /// what the step trims away, and a step whose fit refuses draws
    /// this and no piece at all.
    pub construction: Vec<[f32; 3]>,
    /// **Profiles the document holds**: the loops of every profile
    /// node the landed evaluation validated, drawn where they lie.
    ///
    /// A lane of its own rather than the preview's, because the two
    /// say different things — this one is in the document and the
    /// preview is not. **No loop is meant to be in both**: the profile
    /// editor's preview is of an edit of a COMMITTED profile, and names
    /// that node to `crate::sketch::committed`'s `except`, which leaves
    /// it out of this lane; nothing checks that it does. (The
    /// profile-on-a-face form's preview is a trace, never a profile's
    /// loops.)
    pub profiles: Vec<[f32; 3]>,
    /// **Profiles with no value, drawn as the loops they wrote**
    /// (`crate::sketch::StandIn`), in the stand-in mark: in the
    /// document, and standing in for what it failed to make.
    pub stand_ins: Vec<[f32; 3]>,
}

vocabulary! {
    /// **One lane of an [`EdgeOverlay`]**, named so that where it is
    /// drawn relative to the others is a property of the lane and not of
    /// the order some caller happened to fill the fields in.
    ///
    /// The edge pass writes no depth, so where two lanes cover one pixel
    /// the one drawn LATER is what the pixel shows. The variants are
    /// therefore declared in draw order, lowest priority first, and
    /// [`EdgeLane::DRAW_ORDER`] — projected from this declaration — is
    /// the list the renderer walks and nothing else:
    ///
    /// - A committed profile is first: it is the backdrop the rest is
    ///   placed against.
    /// - A failed profile's loops are with the committed profiles,
    ///   under all the rest: they are the document's, in the stand-in
    ///   mark.
    /// - A construction is over the committed profiles and under the
    ///   preview: it is what the preview's kept pieces were cut from.
    /// - A preview is over the committed profiles: it is what the person
    ///   is composing now, possibly on top of one.
    /// - A failure's site, on a body or on a failed profile's loops, is
    ///   over the preview and under the marks of a pick, and drawn as a
    ///   band WIDER than they are (`gpu::lane_style`): a picked or
    ///   hovered site edge reads as picked down its middle, and the
    ///   site still shows either side of it — so a site stays seen
    ///   while its failed node is selected to fix it, its whole outline
    ///   marked, and a pick on a site edge still reads as picked.
    /// - A selected or hovered outline is over the site and under every
    ///   mark of an edge: the edges it runs along are entities of their
    ///   own, and one that is held or picked says so.
    /// - The vertices the next pick may name are over all of that and
    ///   under the marks: they are choices, and a mark is a choice made.
    /// - A pair's roles are over a held set, the point over the axis it
    ///   may lie on, so both seats of a frame mate show where they meet.
    /// - What a role takes is under the entity it is taken of, whose
    ///   mark is the wider; what a click would give is over what is
    ///   given.
    /// - The marks of a pick are last, in [`Held`]'s precedence: a mark
    ///   is the answer to "which one is that", and it is worthless where
    ///   something else covers it.
    #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
    pub enum EdgeLane {
        /// [`EdgeOverlay::profiles`].
        Profile,
        /// [`EdgeOverlay::stand_ins`].
        StandIn,
        /// [`EdgeOverlay::construction`].
        Construction,
        /// [`EdgeOverlay::preview`].
        Preview,
        /// [`EdgeOverlay::site`].
        Site,
        /// [`EdgeOverlay::hovered_outline`].
        HoveredOutline,
        /// [`EdgeOverlay::selected_outline`].
        SelectedOutline,
        /// [`EdgeOverlay::held`].
        Held,
        /// [`EdgeOverlay::given`] of [`PairRole::First`].
        GivenFirst,
        /// [`EdgeOverlay::given`] of [`PairRole::Second`].
        GivenSecond,
        /// [`EdgeOverlay::offered`] of [`PairRole::First`].
        OfferedFirst,
        /// [`EdgeOverlay::offered`] of [`PairRole::Second`].
        OfferedSecond,
        /// [`EdgeOverlay::candidates`].
        Candidate,
        /// [`EdgeOverlay::pairs`] of [`PairRole::First`].
        PairFirst,
        /// [`EdgeOverlay::pairs`] of [`PairRole::Second`].
        PairSecond,
        /// [`EdgeOverlay::hovered`].
        Hovered,
        /// [`EdgeOverlay::selected`].
        Selected,
    }

    /// **Every lane, lowest priority first** — the order the edge pass
    /// draws them in, so each is drawn over every lane before it.
    pub const DRAW_ORDER;
}

impl EdgeOverlay {
    /// Whether there is nothing to draw.
    pub fn is_empty(&self) -> bool {
        EdgeLane::DRAW_ORDER
            .iter()
            .all(|lane| self.lane(*lane).is_empty())
    }

    /// How many line segments this overlay draws.
    pub fn segments(&self) -> usize {
        EdgeLane::DRAW_ORDER
            .iter()
            .map(|lane| self.lane(*lane).len() / 2)
            .sum()
    }

    /// One lane's segments, two positions per segment.
    pub fn lane(&self, lane: EdgeLane) -> &[[f32; 3]] {
        match lane {
            EdgeLane::Profile => &self.profiles,
            EdgeLane::StandIn => &self.stand_ins,
            EdgeLane::Construction => &self.construction,
            EdgeLane::Preview => &self.preview,
            EdgeLane::Site => &self.site,
            EdgeLane::HoveredOutline => &self.hovered_outline,
            EdgeLane::SelectedOutline => &self.selected_outline,
            EdgeLane::Held => &self.held,
            EdgeLane::GivenFirst => &self.given[PairRole::First as usize],
            EdgeLane::GivenSecond => &self.given[PairRole::Second as usize],
            EdgeLane::OfferedFirst => &self.offered[PairRole::First as usize],
            EdgeLane::OfferedSecond => &self.offered[PairRole::Second as usize],
            EdgeLane::Candidate => &self.candidates,
            EdgeLane::PairFirst => &self.pairs[PairRole::First as usize],
            EdgeLane::PairSecond => &self.pairs[PairRole::Second as usize],
            EdgeLane::Hovered => &self.hovered,
            EdgeLane::Selected => &self.selected,
        }
    }

    /// Whether `lane`'s edges belong to a free-moved instance — the
    /// three marks carry the flag, and nothing else in the overlay
    /// belongs to an instance at all.
    pub fn probed(&self, lane: EdgeLane) -> bool {
        match lane {
            EdgeLane::Held => self.held_probed,
            EdgeLane::Hovered => self.hovered_probed,
            EdgeLane::Selected => self.selected_probed,
            // A site's legs span every stand-in a failure is lit on, and
            // a pair's and the candidates' both sides of a relation, of
            // no one instance, so they composite over the unprobed body
            // base; the probe tint is the face's to carry.
            EdgeLane::Profile
            | EdgeLane::StandIn
            | EdgeLane::Construction
            | EdgeLane::Preview
            | EdgeLane::Site
            | EdgeLane::HoveredOutline
            | EdgeLane::SelectedOutline
            | EdgeLane::GivenFirst
            | EdgeLane::GivenSecond
            | EdgeLane::OfferedFirst
            | EdgeLane::OfferedSecond
            | EdgeLane::Candidate
            | EdgeLane::PairFirst
            | EdgeLane::PairSecond => false,
        }
    }
}

/// **The edge half of the highlight**, as a pure function of (index,
/// display view, selection, hover) — the twin of [`highlight`], which
/// answers the face half by patch id.
///
/// Edges are drawn rather than tinted, so they cannot ride the id
/// comparison the face marks use: a face mark is a patch the shader
/// recognises, and an edge mark is geometry that has to be handed to
/// the renderer. What the two share is the RULE — the mark is scoped
/// to the selection's own (node, body), so an edge whose name is drawn
/// twice lights the copy it was picked from and not the other one, and
/// a selection whose name is not drawn at all lights nothing. That is
/// the resolution-failure semantics falling out of the same narrowing
/// rather than being implemented a second time.
///
/// A hover on the edge that is already selected draws only the
/// selected mark: selection is the state the user committed to. The
/// OUTCOME is the one the shader's face path states, and the value
/// states it too: the edge pass draws its lanes in
/// [`EdgeLane::DRAW_ORDER`], selected last, so a hovered lane holding
/// the selected edge's own geometry would lose to the selected mark on
/// screen anyway — but it would still be a value naming one edge in two
/// lanes, and what a test reads of this overlay is the value. So the
/// selection is settled here, and the draw order is what keeps it
/// settled for a producer that did not narrow (a held edge is drawn in
/// its own lane, [`EdgeOverlay::held`], without asking either mark).
/// [`Highlight`] can leave its pair to the shader because a fragment
/// sees both of its lanes.
///
/// A committed profile, and a datum, is marked by its whole drawn
/// outline ([`PickIndex::drawn_outline`]), a profile's edit preview's
/// while one draws it in place: hovered where the cursor
/// is over it, selected where its node is the selection, from the graph
/// or the viewport alike. The two are lanes of their own, under the
/// marks of the edges an outline runs along ([`EdgeLane`]). Its marks are
/// never probed: the probe flag says the mark composites over a
/// probe-tinted body base, and an outline has no body base — the
/// outline lane draws a moved outline untinted too (filed as
/// `a-free-moved-outline-is-drawn-untinted-and-marked-at-its-first-drawing`).
pub fn edge_overlay(
    index: &PickIndex,
    display: &DisplayView,
    selection: &Selection,
    hover: Option<&Hovered>,
) -> EdgeOverlay {
    let mark = |edge: &EdgeSelection| edge_segments(index, display, edge);
    let selected_edge = selection.edge();
    let hovered_edge = hover.and_then(Hovered::edge).filter(|edge| {
        // The one already marked as selected is not marked twice.
        selected_edge != Some(*edge)
    });
    // A vertex is drawn in the edge lanes, by the same rule: it is a
    // mark of geometry, not of a patch.
    let selected_vertex = selection.vertex();
    let hovered_vertex = hover
        .and_then(Hovered::vertex)
        .filter(|vertex| selected_vertex != Some(*vertex));
    let selected_node = match selection {
        Selection::Node(node) => Some(*node),
        _ => None,
    };
    let hovered_node = hover
        .and_then(|hover| hover.profile().or(hover.datum()))
        .filter(|node| selected_node != Some(*node));
    let probed = |node: RecipeNodeId| moved(display, node);
    let lane = |edge: Option<&EdgeSelection>, vertex: Option<&VertexSelection>| {
        let mut legs = edge.map(mark).unwrap_or_default();
        legs.extend(
            vertex
                .map(|vertex| vertex_segments(index, display, vertex))
                .unwrap_or_default(),
        );
        legs
    };
    let outline = |node: Option<RecipeNodeId>| {
        node.map(|node| outline_segments(index, display, node))
            .unwrap_or_default()
    };
    EdgeOverlay {
        selected: lane(selected_edge, selected_vertex),
        hovered: lane(hovered_edge, hovered_vertex),
        selected_outline: outline(selected_node),
        hovered_outline: outline(hovered_node),
        selected_probed: selected_edge
            .map(|edge| edge.node)
            .or(selected_vertex.map(|v| v.node))
            .is_some_and(probed),
        hovered_probed: hovered_edge
            .map(|edge| edge.node)
            .or(hovered_vertex.map(|v| v.node))
            .is_some_and(probed),
        // Nothing a SELECTION implies: a held pick is added by
        // [`compose`], from whoever holds it; a preview is about
        // something that is not in the document, so it is added by
        // whoever is composing it. Committed profiles are not derived
        // from a pick either — they are simply what the document holds
        // — so the same line covers them.
        site: Vec::new(),
        held: Vec::new(),
        held_refused: None,
        held_probed: false,
        pairs: Default::default(),
        candidates: Vec::new(),
        given: Default::default(),
        offered: Default::default(),
        preview: Vec::new(),
        construction: Vec::new(),
        profiles: Vec::new(),
        stand_ins: Vec::new(),
    }
}

/// **A profile's or a datum's drawn outline**, as line-list pairs: empty
/// for a node the picture draws no outline of.
///
/// The legs the display seam cannot hold are dropped uncounted, as an
/// edge mark's are ([`edge_segments`]): the profile lane carries the same
/// legs, and its count is that lane's to say.
fn outline_segments(index: &PickIndex, display: &DisplayView, node: RecipeNodeId) -> Vec<[f32; 3]> {
    index
        .drawn_outline(node, display)
        .iter()
        .flat_map(|polyline| LegLane::of_polyline(polyline).into_segments())
        .collect()
}

/// **One edge selection's drawn segments**, as the line-list pairs a
/// renderer consumes — the conversion [`edge_overlay`] is built from.
///
/// Scoped to the selection's own (node, body), empty for a name this
/// index does not draw there. It SEARCHES the target's edge window
/// for the name's ids, so a SET is marked through
/// [`HeldEdges::mark`], which walks the run once.
pub fn edge_segments(
    index: &PickIndex,
    display: &DisplayView,
    edge: &EdgeSelection,
) -> Vec<[f32; 3]> {
    index
        .edges_of_target(edge)
        .first()
        .map(|id| edge_id_segments(index, display, *id))
        .unwrap_or_default()
}

/// **One vertex selection's drawn mark**, as line-list pairs: its
/// cross ([`PickIndex::vertex_legs_for`]) through the display seam's
/// rule ([`LegLane`]), empty for a vertex this index does not draw
/// there.
pub fn vertex_segments(
    index: &PickIndex,
    display: &DisplayView,
    vertex: &VertexSelection,
) -> Vec<[f32; 3]> {
    let mut lane = LegLane::default();
    for [from, to] in index.vertex_legs_for(vertex, display) {
        lane.leg(from, to);
    }
    lane.into_segments()
}

/// **One DRAWN edge's segments**, addressed by the id this index
/// assigned it — [`edge_segments`] without the name search, for a
/// caller already walking the index's own edge run.
///
/// Empty for an id this index did not assign and for an edge whose
/// part is hidden: [`PickIndex::edge_polyline_for`]'s rule unaltered,
/// so the two doors cannot disagree about what is in the picture.
pub fn edge_id_segments(index: &PickIndex, display: &DisplayView, id: EdgeId) -> Vec<[f32; 3]> {
    edge_id_lane(index, display, id).into_segments()
}

/// [`edge_id_segments`] with the display seam's own answer kept: the
/// same legs, and how many this edge lost to the narrowing.
///
/// The door [`edge_id_segments`] is written in terms of, public
/// because the drop is otherwise unobservable — an edge every leg of
/// which is past `f32::MAX` and an edge this index never drew both
/// answer the empty `Vec`.
#[must_use]
pub fn edge_id_lane(index: &PickIndex, display: &DisplayView, id: EdgeId) -> LegLane {
    LegLane::of_polyline(&index.edge_polyline_for(id, display))
}

/// **An overlay lane at the display seam**: the legs a GPU can hold,
/// as the line-list pairs it draws, and a COUNT of the legs it cannot.
///
/// # The rule, in one place
///
/// **A leg with an end the display seam refuses is not drawn, it is
/// not half drawn, and the rest of the lane is.** An overlay lane is
/// a list of independent pairs, so a leg the GPU cannot hold is the
/// one thing at this seam with an answer short of refusing the whole
/// mark: what [`crate::narrowing::Narrow`] declines is a coordinate
/// past `f32::MAX`, where the leg's two ends are not places on the
/// screen in the first place, and the alternative is a pair of
/// infinities the rasterizer smears across the pane.
///
/// Both of the crate's leg producers reach the rule here — the drawn
/// edges of an indexed body ([`edge_id_segments`]) and the
/// sketch-plane lanes the viewport composes — because a rule spelled
/// at two sites is two rules that agree today.
///
/// # Why the count is part of the value
///
/// A lane that dropped a leg and a lane that had none to draw are the
/// same `Vec`, and they are not the same picture: a leg refused
/// between two legs that were drawn leaves an outline with a gap in
/// it, and a gap in an outline reads to a person as an authoring
/// mistake rather than as a number too large to show. [`undrawn`] is
/// the only thing that can tell them apart, so it is held beside the
/// segments rather than recomputed by whoever wants to say so.
///
/// [`undrawn`]: LegLane::undrawn
///
/// # Why the extent is too
///
/// A fit frames what is drawn, and a lane is the one place that knows
/// which of its positions crossed the seam. [`extent`] is the box
/// around exactly those, so a leg the seam refused frames nothing.
///
/// [`extent`]: LegLane::extent
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LegLane {
    segments: Vec<[f32; 3]>,
    undrawn: usize,
    points: Vec<[f32; 3]>,
}

impl LegLane {
    /// The lane a polyline draws as: one leg per adjacent pair.
    #[must_use]
    pub fn of_polyline(polyline: &[Point3<f64>]) -> Self {
        let mut lane = Self::default();
        lane.polyline(polyline);
        lane
    }

    /// Append one leg, or refuse it and count it.
    ///
    /// Generic over the shape an end is written in, because the
    /// crate's producers hold their positions differently — an
    /// indexed edge's polyline is [`Point3<f64>`] and a profile's
    /// drawn point is `[f64; 3]` — and which of those a lane was fed
    /// is not a difference the seam's rule has ever had.
    pub fn leg<T>(&mut self, from: T, to: T)
    where
        T: Narrow<Narrowed = [f32; 3]> + Copy,
    {
        match [from, to].narrow() {
            Some(pair) => self.segments.extend(pair),
            None => self.undrawn += 1,
        }
    }

    /// A position the lane holds as no leg — a loop of one vertex —
    /// joined to [`LegLane::extent`] if the seam takes it.
    pub fn point<T>(&mut self, at: T)
    where
        T: Narrow<Narrowed = [f32; 3]>,
    {
        if let Some(end) = at.narrow() {
            self.points.push(end);
        }
    }

    /// The box around every position this lane drew or holds, `None`
    /// for a lane with none.
    #[must_use]
    pub fn extent(&self) -> Option<bvh::Aabb> {
        crate::narrowing::drawn_box(self.corners())
    }

    /// Every position this lane drew or holds: its legs' ends, then its
    /// lone points.
    pub fn corners(&self) -> impl Iterator<Item = &[f32; 3]> {
        self.segments.iter().chain(&self.points)
    }

    /// Append every leg of a polyline, in order.
    pub fn polyline(&mut self, polyline: &[Point3<f64>]) {
        for pair in polyline.windows(2) {
            self.leg(pair[0], pair[1]);
        }
    }

    /// The drawn legs, two positions per leg.
    #[must_use]
    pub fn segments(&self) -> &[[f32; 3]] {
        &self.segments
    }

    /// The drawn legs, taken.
    #[must_use]
    pub fn into_segments(self) -> Vec<[f32; 3]> {
        self.segments
    }

    /// **How many legs the display seam refused** — the state a
    /// reader would need to be told that an outline is missing a leg
    /// rather than ending where it looks like it ends.
    #[must_use]
    pub fn undrawn(&self) -> usize {
        self.undrawn
    }
}

/// **What the picture marks because it is what the side panel is
/// showing.** The ids of every drawn patch the selection MADE.
///
/// Distinct from [`highlight`], and the distinction is the point.
/// `highlight` marks the ONE patch a pick landed on — an answer about
/// the cursor. This marks the whole extent of the thing being EDITED,
/// which for a feature is every face it made, and for a document
/// variable is every face of every feature that variable drives.
/// Selecting an extrude in the recipe graph lights its walls; clicking
/// one of those walls lights the same set, with the picked patch
/// additionally tinted by `highlight` — and that holds however many
/// features later carried the wall, because a click resolves to the
/// feature that MADE the face (`FaceSelection::feature`) rather than
/// to whichever placement drew it.
///
/// **Made, not merely drawn under.** A patch belongs to the node that
/// MINTED the entity its name denotes, which
/// [`crate::nodes::feature_of`] reads off the name's own
/// carry-through segments: a fillet's `From { of: f }` face is still
/// the target's face `f`, so a fillet's extent is the blends and
/// corners it created and nothing else. Which node DRAWS a patch is a
/// different question with a different answer — on a body whose whole
/// history ends in one outer feature, that feature draws every face
/// and made almost none of them.
///
/// **A node that made nothing drawn still focuses something**, in two
/// steps. A tool body a boolean consumed mints no drawn entity but
/// drawn entities pass THROUGH it, and those are its extent — the
/// geometry built on top of it. Passing through is read off the name
/// where the op re-named what it carried, and off the recipe where it
/// did not: what an op that contributes no role segment carries is
/// what was minted below it ([`crate::display::derives_from`]).
/// Failing that, a node no drawn name mentions at all — a profile —
/// marks the drawn bodies deriving from it
/// ([`crate::display::drawn_deriving_from`]): a profile's line and the wall it
/// swept are one thing seen twice. Which node minted a patch is the one
/// feature rule ([`crate::nodes::feature_of`]), so the focus of a face pick
/// is the feature the graph and the property header name, a name the
/// attribution walk cannot classify included.
///
/// The marking is per NODE. While the panel edits one step of a
/// profile, [`panel_focus`] answers [`step_focus`] in its place.
///
/// A selection whose referent is not drawn — vanished, unevaluated,
/// hidden, or a feature that produces no body at all — answers the
/// empty set, which is how "nothing lights up" falls out of the same
/// rule rather than being a case.
pub fn focus(index: &PickIndex, doc: &Doc<ProfileProgram>, selection: &Selection) -> BTreeSet<u32> {
    let nodes: Vec<RecipeNodeId> = match selection {
        Selection::None => Vec::new(),
        Selection::Node(node) => vec![*node],
        // One body of several is marked alone, whichever node made its
        // faces: the others are the same feature's.
        Selection::Body(body) => {
            let faces = index.ids_in(body.node(), body.body());
            return faces.iter().copied().collect();
        }
        // The feature the face IS, not the placement that drew it — the
        // same inversion the graph and the panel read
        // (`FaceSelection::feature`), so a click and a graph selection
        // of one feature mark one set.
        Selection::Face(face) => face.feature(doc).into_iter().collect(),
        // The feature the EDGE is, by the same inversion: an edge is
        // the same kind of picked entity a face is, and selecting one
        // shows the same feature's rows.
        Selection::Edge(edge) => edge.feature(doc).into_iter().collect(),
        Selection::Vertex(vertex) => vertex.feature(doc).into_iter().collect(),
        // Every node the variable drives. A variable is the one
        // selection with no geometry of its own, and the useful
        // question about it is exactly "what does this number move".
        Selection::Variable(var) => doc
            .ids()
            .iter()
            .copied()
            .filter(|&id| drives(doc, id, *var))
            .collect(),
    };
    if nodes.is_empty() {
        return BTreeSet::new();
    }
    // One walk of the names per call, not one per selected node: a
    // variable selection asks the same question of every node it
    // drives. What a drawn node passes on is asked once for the node, and
    // every name an instance's copy holds is then the instance's.
    let mut passed: BTreeMap<RecipeNodeId, PassedOn> = BTreeMap::new();
    let made: Vec<Made> = index
        .ids()
        .ids()
        .filter_map(|id| {
            let name = index.name_of(id).ok()?;
            let on = index.ids().key_of(id)?.node;
            let passed = passed.entry(on).or_insert_with(|| doc.passed_on(on));
            if let Some(instance) = passed.entered(name.node) {
                return Some(Made {
                    id,
                    spelled: BTreeSet::new(),
                    feature: Some(instance),
                });
            }
            Some(Made {
                id,
                spelled: spelled_here(doc, on, name),
                feature: crate::nodes::feature_of(name, on, doc),
            })
        })
        .collect();
    let mut out = BTreeSet::new();
    for node in nodes {
        out.extend(marked_for(index, doc, &made, node));
    }
    out
}

/// A drawn patch, read where it is drawn.
struct Made {
    id: u32,
    /// The nodes of this document its name passes through
    /// ([`spelled_here`]).
    spelled: BTreeSet<RecipeNodeId>,
    /// The feature it is ([`crate::nodes::feature_of`]).
    feature: Option<RecipeNodeId>,
}

/// **The nodes of `doc` the name `level`, read at the node `site`,
/// passes through**: the node each of its carried levels is spelled at,
/// down to the first that is not `doc`'s own.
fn spelled_here(
    doc: &Doc<ProfileProgram>,
    mut site: RecipeNodeId,
    mut level: &StableName,
) -> BTreeSet<RecipeNodeId> {
    let mut nodes = BTreeSet::new();
    while doc.read_at(site).whose(level) == Whose::Here {
        nodes.insert(level.node);
        let Some((Some(next), inner)) = carried_level(doc, level) else {
            break;
        };
        site = next;
        level = inner;
    }
    nodes
}

/// The level `level` carries, and the node it is read at (see
/// [`swept_by`]): `None` within where `doc` holds no such read, and
/// `None` where it carries none. The carry classification is
/// `names::origin`'s, the one the attribution walk reads.
fn carried_level<'n>(
    doc: &Doc<ProfileProgram>,
    level: &'n StableName,
) -> Option<(Option<RecipeNodeId>, &'n StableName)> {
    match level.path.first().map(origin)? {
        SegOrigin::Carried(inner, CarriedAs::From(read)) => Some((doc.read_operation(read), inner)),
        SegOrigin::Carried(inner, _) => Some((Some(level.node), inner)),
        SegOrigin::Minted | SegOrigin::Unclassified => None,
    }
}

/// The patches ONE node is responsible for: what it minted, else what
/// passes through it, else the copies built from it (see [`focus`]).
fn marked_for(
    index: &PickIndex,
    doc: &Doc<ProfileProgram>,
    made: &[Made],
    node: RecipeNodeId,
) -> BTreeSet<u32> {
    let pick = |keep: &dyn Fn(&Made) -> bool| -> BTreeSet<u32> {
        made.iter()
            .filter(|made| keep(made))
            .map(|m| m.id)
            .collect()
    };
    let minted = pick(&|made| made.feature == Some(node));
    if !minted.is_empty() {
        return minted;
    }
    // Passing through, by the name and by the recipe. A name records
    // the ops that RE-NAMED the entity, so an op that contributes no
    // role segment is invisible to the walk; the
    // entities it carries are the ones minted anywhere below it.
    let below: BTreeSet<RecipeNodeId> = made
        .iter()
        .filter_map(|made| made.feature)
        .collect::<BTreeSet<_>>()
        .into_iter()
        .filter(|&minter| crate::display::derives_from(doc, node, minter))
        .collect();
    let through = pick(&|made| {
        made.spelled.contains(&node) || made.feature.is_some_and(|of| below.contains(&of))
    });
    if !through.is_empty() {
        return through;
    }
    crate::display::drawn_deriving_from(doc, index.run_standing(), node)
        .into_iter()
        .flat_map(|drawn| index.ids_of_node(drawn))
        .collect()
}

/// **The profile step the side panel is editing**: the profile node,
/// and the minted id of the step whose field holds the keyboard or the
/// drag.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EditedStep {
    /// The profile node.
    pub profile: RecipeNodeId,
    /// The step's minted id.
    pub step: StepId,
}

/// **The walls [`step_focus`] lights**, and how many of them are merged
/// faces: a face a boolean fused from this step's wall and coplanar
/// faces beside it, drawn whole, so it is wider than the wall.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StepWalls {
    /// The lit patches.
    pub lit: BTreeSet<u32>,
    /// How many of them are merged faces.
    pub merged: usize,
}

/// **Why [`step_focus`] lights nothing**: drawn faces built from the
/// profile carry names the walk cannot read — the naming layer named
/// no entity there, the role path is one the attribution walk cannot
/// classify, or a carried level's site does not reach the node that
/// spelled it — so whether any of them is the step's wall is not known.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StepFocusUnread {
    /// How many faces built from the profile have such a name.
    pub unread: usize,
    /// How many faces built from the profile are drawn.
    pub drawn: usize,
}

impl core::fmt::Display for StepFocusUnread {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let Self { unread, drawn } = *self;
        let has = if unread == 1 {
            "has a name"
        } else {
            "have names"
        };
        write!(
            f,
            "{unread} of the {drawn} faces built from this profile {has} the viewer \
             cannot read, so the walls this step swept are not lit"
        )
    }
}

impl core::error::Error for StepFocusUnread {}

/// **The walls one profile step swept**: the drawn faces built from
/// `edited.profile` whose name, read down its carried levels to the
/// level that made the face, is a wall over a piece of `edited.step` —
/// an extrude's side wall, a revolve's band, a loft's wall — or a
/// merged face one of whose retired faces is.
///
/// A name spells a profile piece by the minted id of the step that drew
/// it, so the step's pieces are read off the names themselves and no
/// step-to-segment correspondence is consulted. What a step lights is
/// the walls over the pieces the profile attributes to it, which is not
/// every wall its numbers move: a fillet's arc is its own, and of the
/// runs either side of it only those no earlier step's piece already
/// draws (`profile::Piece`), so a fillet lights one of the two tangent
/// walls it trims where the other is an earlier fillet's run. A wall
/// built over a run of several steps' pieces is lit for each of them.
/// Only faces are drawn, so a step's rim edges are shown by the walls
/// beside them.
///
/// A step that draws no wall — an entry verb, a direction-binding verb,
/// or a step a pending edit re-verbed or added, which the picture does
/// not draw — lights nothing. So does a step whose walls a later
/// feature consumed or hid: what is lit is what is drawn. A blend or a
/// corner face cut against the wall is not the wall, and is not lit;
/// nor is a wall of a part an instance carries in, whatever its ids
/// ([`swept_by`]).
///
/// # Errors
///
/// [`StepFocusUnread`] when any face built from the profile has a name
/// the walk cannot read: whether it is this step's wall is unknown, so
/// lighting the readable walls alone would present a partial set as the
/// whole one.
pub fn step_focus(
    index: &PickIndex,
    doc: &Doc<ProfileProgram>,
    edited: EditedStep,
) -> Result<StepWalls, StepFocusUnread> {
    let built: BTreeSet<u32> =
        crate::display::drawn_deriving_from(doc, index.run_standing(), edited.profile)
            .into_iter()
            .flat_map(|drawn| index.ids_of_node(drawn))
            .collect();
    let mut walls = StepWalls::default();
    let mut unread = 0;
    for &id in &built {
        let read = index.name_of(id).ok().zip(index.ids().key_of(id));
        match read.and_then(|(name, patch)| {
            attribute(name).minted_by()?;
            swept_by(doc, patch.node, name, edited.step)
        }) {
            Some(Swept::Wall) => {
                walls.lit.insert(id);
            }
            Some(Swept::Merged) => {
                walls.lit.insert(id);
                walls.merged += 1;
            }
            Some(Swept::No) => {}
            None => unread += 1,
        }
    }
    if unread == 0 {
        Ok(walls)
    } else {
        Err(StepFocusUnread {
            unread,
            drawn: built.len(),
        })
    }
}

/// **What a drawn face is to one step** ([`swept_by`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Swept {
    /// No wall of the step's.
    No,
    /// A wall over a piece of the step.
    Wall,
    /// A merged face that retired such a wall.
    Merged,
}

/// **What the face `name`, read at the node `site`, is to `step`** (see
/// [`step_focus`]), or `None` where that cannot be read: a carried
/// level whose site does not reach the node that spelled it, or a
/// merged face retiring such a face.
///
/// The name is walked down its carried levels, each read at its own
/// site: a `From`'s at the operation its read depends on
/// (`Doc::read_operation`, which takes a selection to its body's), any other carry's at
/// the node that spelled the level carrying it. A level whose site
/// reaches an instance before the node that spelled it is the part's,
/// spelled in the part's ids (`ReadIn::whose`), and is no wall of this
/// document's step whatever its ids say: a mint chain starts empty in
/// every document, so a part and a host whose first edits are alike
/// mint the same ids, and the ids alone cannot tell a part's wall from
/// the host's.
fn swept_by(
    doc: &Doc<ProfileProgram>,
    mut site: RecipeNodeId,
    mut level: &StableName,
    step: StepId,
) -> Option<Swept> {
    loop {
        match doc.read_at(site).whose(level) {
            Whose::Here => {}
            Whose::Part(_) => return Some(Swept::No),
            Whose::Unknown => return None,
        }
        let Some((next, inner)) = carried_level(doc, level) else {
            break;
        };
        site = next?;
        level = inner;
    }
    match level.path.first()? {
        RoleSeg::Merged(retired) => {
            let mut any = false;
            for face in retired {
                any |= swept_by(doc, level.node, face, step)? != Swept::No;
            }
            Some(if any { Swept::Merged } else { Swept::No })
        }
        own => {
            let wall = own.pieces().iter().any(
                |piece| matches!(piece, ProfileEdgeRef::Piece { step: of, .. } if *of == step),
            );
            Some(if wall { Swept::Wall } else { Swept::No })
        }
    }
}

/// **What the picture marks for the side panel**: [`focus`], narrowed
/// to [`step_focus`] while the panel edits a step of the selected
/// profile, with what the editor owes the person about that step.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PanelFocus {
    /// The lit patches.
    pub lit: BTreeSet<u32>,
    /// What the profile editor says under the step it holds, if
    /// anything, with the step it was found for.
    pub note: Option<HeldNote>,
}

/// **A [`StepNote`] and the step it was found for**: said only while
/// that step is still the one held.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HeldNote {
    /// The step the note is about.
    pub step: EditedStep,
    /// The note.
    pub note: StepNote,
}

impl HeldNote {
    /// The note, where `held` is the step it was found for; nothing for
    /// any other step, or none.
    #[must_use]
    pub fn for_held(self, held: Option<EditedStep>) -> Option<StepNote> {
        (held == Some(self.step)).then_some(self.note)
    }
}

/// **What the profile editor says about the walls a held step lights.**
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StepNote {
    /// They are not lit ([`StepFocusUnread`]).
    Unread(StepFocusUnread),
    /// This many of the lit faces are merged, wider than the step's
    /// walls ([`StepWalls::merged`]).
    Merged(usize),
}

impl core::fmt::Display for StepNote {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match *self {
            Self::Unread(unread) => unread.fmt(f),
            Self::Merged(1) => f.write_str(
                "a lit face is merged with faces beside this step's wall, so it is drawn \
                 wider than the wall",
            ),
            Self::Merged(n) => write!(
                f,
                "{n} lit faces are merged with faces beside this step's walls, so they are \
                 drawn wider than the walls"
            ),
        }
    }
}

/// [`PanelFocus`] for `selection`, with `edited` the step the panel
/// held on the last frame. A step whose walls cannot be read lights
/// nothing, never the whole profile's body, and the note says why.
pub fn panel_focus(
    index: &PickIndex,
    doc: &Doc<ProfileProgram>,
    selection: &Selection,
    edited: Option<EditedStep>,
) -> PanelFocus {
    match edited.filter(|edited| selection.node(doc) == Some(edited.profile)) {
        Some(edited) => match step_focus(index, doc, edited) {
            Ok(StepWalls { lit, merged }) => PanelFocus {
                lit,
                note: (merged > 0).then_some(HeldNote {
                    step: edited,
                    note: StepNote::Merged(merged),
                }),
            },
            Err(unread) => PanelFocus {
                lit: BTreeSet::new(),
                note: Some(HeldNote {
                    step: edited,
                    note: StepNote::Unread(unread),
                }),
            },
        },
        None => PanelFocus {
            lit: focus(index, doc, selection),
            note: None,
        },
    }
}

/// Whether any of `node`'s slot expressions reads the variable `var`
/// — through `Expr::reads`, the public read side, so a reader nested
/// inside arithmetic counts exactly as a bare one does. An assertion
/// is not driven, its bound slots included: it moves no geometry, and
/// neither does a payload expression (a measured value).
fn drives(doc: &Doc<ProfileProgram>, node: RecipeNodeId, var: VarId) -> bool {
    if matches!(doc.node(node), Some(Node::Assertion(_))) {
        return false;
    }
    doc.slots(node).into_iter().any(|slot| {
        doc.slot_expansion(node, slot)
            .is_some_and(|expr| expr.reads(var))
    })
}

/// **What the display seam does to a drawn mark**, through the doors a
/// frame actually calls.
///
/// The rule under test is [`LegLane`]'s: a leg with an end the seam
/// refuses is dropped, the rest of the lane is drawn, and the drop is
/// counted. It is asserted here rather than at the arithmetic because
/// the question is REACHABILITY — whether the legs a frame asks for
/// come back short — and a row against a private helper answers a
/// different question. The held mark's other way of coming back short,
/// a drawn edge the index cannot name, is asked the same way.
#[cfg(test)]
mod tests {
    // Panicking is a test's failure mechanism (workspace lint note).
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    use std::collections::{BTreeMap, BTreeSet};

    use pncad::document::{Frame, RecipeNodeId};
    use pncad::geom_core::{Point3, Tol, Vec3};
    use pncad::prelude::StableName;

    use super::{
        HELD_FACES, Held, HeldEdges, LegLane, clear_radius, compose, edge_id_lane, edge_id_segments,
    };
    use crate::display::DisplayView;
    use crate::pickindex::{EdgeId, EdgeNamesRefused, PickIndex};
    use crate::session::Selection;
    use crate::test_support::plate_indexed;

    /// `sides` points about `(x, 0)`, the `i`th standing `out(i)` from it.
    fn ring(x: f64, sides: u32, out: impl Fn(u32) -> f64) -> Vec<Point3<f64>> {
        (0..sides)
            .map(|i| {
                let turn = core::f64::consts::TAU * f64::from(i) / f64::from(sides);
                Point3::new(x + out(i) * turn.cos(), out(i) * turn.sin(), 0.0)
            })
            .collect()
    }

    /// A `2x` by `2y` rectangle whose corners are rounded at `r`.
    fn rounded(x: f64, y: f64, r: f64) -> Vec<Point3<f64>> {
        let corners = [
            (x - r, y - r),
            (r - x, y - r),
            (r - x, r - y),
            (x - r, r - y),
        ];
        (0..4)
            .zip(corners)
            .flat_map(|(quarter, (x, y))| {
                (0..=8).map(move |i| {
                    let turn =
                        core::f64::consts::FRAC_PI_2 * (f64::from(quarter) + f64::from(i) / 8.0);
                    Point3::new(x + r * turn.cos(), y + r * turn.sin(), 0.0)
                })
            })
            .collect()
    }

    /// A face's name, its loops, and the radii its circle keeps off.
    type Face = (&'static str, Vec<Vec<Point3<f64>>>, &'static [f64]);

    /// **A face's circle stands off everything that runs along it**,
    /// whatever arcs the face has about its middle, and stays inside the
    /// outline and outside a hole the middle is in.
    ///
    /// *Red if* the radius is a fixed share of the reach: 0.8 of it is the
    /// gear's root and the washer's bore.
    #[test]
    fn a_faces_circle_stands_off_its_edges() {
        let gear = |root: f64| {
            ring(0.0, 144, move |i| {
                if (3..9).contains(&(i % 12)) {
                    1.0
                } else {
                    root
                }
            })
        };
        let circle = |x: f64, r: f64| ring(x, 96, move |_| r);
        // Each with the arcs about its middle that a circle could lie on.
        let faces: [Face; 9] = [
            ("gear", vec![gear(0.8)], &[0.8, 1.0]),
            ("deep gear", vec![gear(0.6)], &[0.6, 1.0]),
            (
                "gear on a bore",
                vec![gear(0.8), circle(0.0, 0.3)],
                &[0.3, 0.8, 1.0],
            ),
            ("rounded plate", vec![rounded(0.8, 0.6, 0.12)], &[0.6, 0.8]),
            (
                "rounded square",
                vec![rounded(0.75, 0.75, 0.5)],
                &[0.75, 0.854],
            ),
            ("disc", vec![circle(0.0, 1.0)], &[1.0]),
            (
                "washer",
                vec![circle(0.0, 1.0), circle(0.0, 0.8)],
                &[0.8, 1.0],
            ),
            (
                "thin ring",
                vec![circle(0.0, 1.0), circle(0.0, 0.92)],
                &[0.92, 1.0],
            ),
            (
                "bore to a side",
                vec![circle(0.0, 1.0), circle(0.3, 0.3)],
                &[1.0],
            ),
        ];
        for (what, loops, arcs) in faces {
            let sides: Vec<Vec<[Point3<f64>; 2]>> = loops
                .iter()
                .map(|at| {
                    (0..at.len())
                        .map(|i| [at[i], at[(i + 1) % at.len()]])
                        .collect()
                })
                .collect();
            let reach = loops[0]
                .iter()
                .map(|at| at.x.hypot(at.y))
                .fold(0.0, f64::max);
            let middle = Point3::new(0.0, 0.0, 0.0);
            let radius = clear_radius(middle, Vec3::new(0.0, 0.0, 1.0), reach, &sides);
            for arc in arcs {
                assert!((radius - arc).abs() > 0.03, "{what}: {radius} beside {arc}");
            }
            assert!(radius < reach && radius > 0.3, "{what}: {radius}");
            if what.ends_with("ring") || what == "washer" {
                assert!(radius > arcs[0], "{what}: {radius} is over the hole");
            }
        }
    }

    /// The view that puts `node`'s drawn geometry `shift` metres out.
    fn moved(node: RecipeNodeId, shift: f64) -> DisplayView {
        DisplayView {
            moved_nodes: BTreeMap::from([(node, Frame::translation([shift, 0.0, 0.0]))]),
            ..DisplayView::none()
        }
    }

    fn some_edge(index: &PickIndex, node: RecipeNodeId) -> EdgeId {
        *index
            .edges_in(node, 0)
            .first()
            .expect("the plate draws edges")
    }

    /// **The public door comes back short, and only the seam can have
    /// shortened it.**
    ///
    /// The same index and the same edge id, asked twice: once where
    /// the body is drawn and once where a probe frame has put it past
    /// `f32::MAX`. The first answer is the edge's legs; the second is
    /// no legs at all, with every one of them counted as refused. A
    /// caller that kept a leg whose end does not narrow would answer
    /// the same list both times.
    #[test]
    fn an_edge_placed_past_the_display_seam_is_not_drawn_at_all() {
        let (_, index, copy) = plate_indexed(Tol::witness());
        let id = some_edge(&index, copy);
        let here = edge_id_lane(&index, &DisplayView::none(), id);
        assert!(
            !here.segments().is_empty(),
            "the plate's first drawn edge has legs to lose"
        );
        assert_eq!(here.undrawn(), 0, "nothing about the plate is past 3.4e38");
        assert!(
            here.segments().iter().flatten().all(|c| c.is_finite()),
            "a drawn leg is made of numbers"
        );

        let far = moved(copy, 1.0e300);
        let out_there = edge_id_lane(&index, &far, id);
        assert!(
            out_there.segments().is_empty(),
            "every leg of this edge has both ends past f32::MAX"
        );
        assert_eq!(
            out_there.undrawn(),
            here.segments().len() / 2,
            "the legs that were dropped are the legs that were drawn"
        );
        assert!(
            edge_id_segments(&index, &far, id).is_empty(),
            "the door the frame calls answers the same"
        );
    }

    /// **The case a person can author and can see**: an outline most
    /// of which is ordinary and one corner of which is past the seam.
    ///
    /// `7e307` is a number the profile editor takes, because it is a
    /// number. The lane draws the legs between the ordinary corners
    /// and drops the two that reach the far one, so what is on screen
    /// is a chain with a gap in it at a camera framed on the ordinary
    /// corners — which is why the count is part of the value rather
    /// than the emptiness of the `Vec` being the whole answer.
    #[test]
    fn a_lane_draws_the_legs_it_can_and_counts_the_ones_it_cannot() {
        let corner = |x: f64, y: f64| Point3::new(x, y, 0.0);
        let authored = [
            corner(0.0, 0.0),
            corner(1.0, 0.0),
            corner(7.0e307, 0.0),
            corner(0.0, 1.0),
            corner(0.0, 0.0),
        ];
        let lane = LegLane::of_polyline(&authored);
        assert_eq!(
            lane.segments(),
            &[
                [0.0_f32, 0.0, 0.0],
                [1.0, 0.0, 0.0],
                [0.0, 1.0, 0.0],
                [0.0, 0.0, 0.0]
            ],
            "the two legs clear of the seam are drawn, in order, and nothing else is"
        );
        assert_eq!(lane.undrawn(), 2, "the two legs reaching the far corner");
        assert!(
            lane.segments().iter().flatten().all(|c| c.is_finite()),
            "no infinity reaches the vertex buffer"
        );
    }

    /// **A lane that lost every leg is not a lane that had none**, and
    /// the segments alone cannot tell them apart.
    #[test]
    fn an_empty_lane_and_a_refused_one_differ_only_in_the_count() {
        let far = Point3::new(7.0e307, 0.0, 0.0);
        let refused = LegLane::of_polyline(&[far, far]);
        let nothing = LegLane::of_polyline(&[Point3::new(0.0, 0.0, 0.0)]);
        assert_eq!(refused.segments(), nothing.segments());
        assert_eq!(nothing.undrawn(), 0);
        assert_eq!(refused.undrawn(), 1);
        assert_ne!(refused, nothing);
    }

    /// A single leg is offered and refused one at a time, which is the
    /// door the viewport's sketch lanes use.
    #[test]
    fn a_single_leg_is_refused_on_its_own() {
        let mut lane = LegLane::default();
        lane.leg(Point3::new(0.0, 0.0, 0.0), Point3::new(1.0, 2.0, 3.0));
        lane.leg(Point3::new(0.0, 0.0, 0.0), Point3::new(0.0, 0.0, 7.0e307));
        assert_eq!(
            lane.clone().into_segments(),
            vec![[0.0_f32, 0.0, 0.0], [1.0, 2.0, 3.0]]
        );
        assert_eq!(lane.undrawn(), 1);
    }

    /// **A held mark on a body the index cannot wholly name carries the
    /// index's refusal** to the composed value, and draws the held edges
    /// it can name. The naming layer's refusal is planted on a held
    /// edge (`PickIndex::unname_edge`). A held set on a body the index
    /// does not draw — the ordinary arm's case — marks nothing and
    /// refuses nothing.
    #[test]
    fn a_held_mark_the_index_cannot_wholly_name_carries_its_refusal() {
        let (_, mut index, copy) = plate_indexed(Tol::witness());
        let drawn = index.edges_in(copy, 0).to_vec();
        let names: BTreeSet<StableName> = drawn[..2]
            .iter()
            .map(|id| index.edge_name_of(*id).expect("named").clone())
            .collect();
        let held = |body| Held {
            faces: [None; HELD_FACES],
            pairs: &[],
            candidates: &[],
            edges: Some(HeldEdges {
                node: copy,
                body,
                names: &names,
            }),
        };
        let display = DisplayView::none();
        let first = index.unname_edge(drawn[1]);

        let (_, marked) = compose(&index, &display, &Selection::None, None, &held(0));
        assert_eq!(
            marked.held,
            edge_id_segments(&index, &display, drawn[0]),
            "the held edge the index names is drawn, and only it"
        );
        assert_eq!(
            marked.held_refused,
            Some(EdgeNamesRefused {
                node: copy,
                body: 0,
                first,
                named: drawn.len() - 1,
                refused: 1,
            }),
            "the held edge it cannot name is not dropped silently"
        );

        let (_, elsewhere) = compose(&index, &display, &Selection::None, None, &held(7));
        assert!(elsewhere.held.is_empty());
        assert_eq!(elsewhere.held_refused, None, "the ordinary arm stays quiet");
    }

    /// **A profile the edit door previews in place is marked by the
    /// preview's outline.** The plate's profile is selected, once under
    /// the view that previews nothing and once under one whose
    /// [`DisplayView::previewed_profile`] draws it 0.1 m along x. Red if
    /// the selected mark stays on the committed outline the profile lane
    /// leaves out.
    #[test]
    fn a_profile_previewed_in_place_is_marked_by_its_preview() {
        use crate::display::PreviewedProfile;

        let (_, index, _) = plate_indexed(Tol::witness());
        let (doc, _) = crate::scene::plate_with_hole(Tol::witness()).expect("the plate authors");
        let profile = *doc
            .ids()
            .iter()
            .find(|node| !index.drawn_outline(**node, &DisplayView::none()).is_empty())
            .expect("the plate draws a profile");
        let selected = Selection::Node(profile);
        let committed =
            super::edge_overlay(&index, &DisplayView::none(), &selected, None).selected_outline;
        let outline: Vec<Vec<Point3<f64>>> = index
            .drawn_outline(profile, &DisplayView::none())
            .iter()
            .map(|lp| {
                lp.iter()
                    .map(|p| Point3::new(p.x + 0.1, p.y, p.z))
                    .collect()
            })
            .collect();
        let want: Vec<[f32; 3]> = outline
            .iter()
            .flat_map(|lp| LegLane::of_polyline(lp).into_segments())
            .collect();
        let previewing = DisplayView::none().previewing(Some(PreviewedProfile {
            node: profile,
            outline,
        }));
        let marked = super::edge_overlay(&index, &previewing, &selected, None).selected_outline;
        assert!(
            !committed.is_empty(),
            "the control: the committed outline is marked"
        );
        assert_ne!(
            marked, committed,
            "the committed outline is not marked while previewed"
        );
        assert_eq!(
            marked, want,
            "the preview's outline is marked as the selection"
        );
    }

    /// **A face whose name cannot be read refuses the step's walls**
    /// rather than lighting the readable ones as if they were all of
    /// them, and the panel's focus is then nothing, never the whole
    /// body the profile built.
    #[test]
    fn an_unread_face_refuses_the_step_and_lights_nothing() {
        let tol = Tol::witness();
        let (_, mut index, _) = plate_indexed(tol);
        let (doc, _) = crate::scene::plate_with_hole(tol).expect("the plate authors");
        let Some((profile, program)) = doc.ids().iter().find_map(|&id| match doc.node(id) {
            Some(pncad::document::Node::Profile(program)) => Some((id, program.clone())),
            _ => None,
        }) else {
            panic!("the plate has a profile")
        };
        // The outline's first leg, past its entry.
        let edited = super::EditedStep {
            profile,
            step: program.ids[0][1],
        };
        let walls = super::step_focus(&index, &doc, edited)
            .expect("every plate face is named")
            .lit;
        assert_eq!(walls.len(), 1, "the leg sweeps one wall: {walls:?}");
        let body = super::focus(&index, &doc, &Selection::Node(profile));
        let other = *body
            .iter()
            .find(|id| !walls.contains(id))
            .expect("the plate draws more than one face");
        index.unname_patch(other);
        assert!(
            index.name_of(other).is_err(),
            "the planted refusal reads back"
        );
        assert_eq!(
            super::step_focus(&index, &doc, edited),
            Err(super::StepFocusUnread {
                unread: 1,
                drawn: body.len(),
            }),
        );
        assert_eq!(
            super::panel_focus(&index, &doc, &Selection::Node(profile), Some(edited)),
            super::PanelFocus {
                lit: BTreeSet::new(),
                note: Some(super::HeldNote {
                    step: edited,
                    note: super::StepNote::Unread(super::StepFocusUnread {
                        unread: 1,
                        drawn: body.len(),
                    }),
                }),
            },
            "a refused step lights nothing, and the editor is told why"
        );
    }

    /// **A note is said only under the step it was found for**: a note
    /// found for one step and read while another is held, or none,
    /// says nothing.
    #[test]
    fn a_note_is_said_only_under_its_own_step() {
        let profile = RecipeNodeId(pncad::document::MintId::new(1, 1));
        let at = |ordinal| super::EditedStep {
            profile,
            step: pncad::document::StepId(pncad::document::MintId::new(ordinal, 1)),
        };
        let note = super::HeldNote {
            step: at(2),
            note: super::StepNote::Merged(1),
        };
        assert_eq!(note.for_held(Some(at(2))), Some(super::StepNote::Merged(1)));
        assert_eq!(note.for_held(Some(at(3))), None, "another step held");
        assert_eq!(note.for_held(None), None, "no step held");
    }
}
