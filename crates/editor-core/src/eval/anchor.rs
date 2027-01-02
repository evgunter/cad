//! **The profile naming anchor (PROFILES-V2 §V3).**
//!
//! Every verb that consumes a profile iterates its CANONICAL positions
//! — canonical loop order (region by region, each outer loop and then its
//! holes) and
//! canonical traversal from each loop's AUTHORED start — and none of
//! them is a name. A published name spells the PIECE a canonical
//! segment is (`names/README.md`, "N1, the profile pieces"): the step
//! that drew it, by the id the step was minted with, and its role in
//! that step's fixed list. This module pairs the two when a profile's
//! value is built: [`ProfilePieces`], one locator per canonical
//! segment and per canonical vertex, which the sweep emitters read in
//! place of the position they iterate.
//!
//! So a value edit moves no PIECE's locator. Which loop is outer,
//! which way a loop runs and how many segments a step draws are
//! decisions about geometry, and each can move a canonical position;
//! none of them moves a step's id or a piece's role. A piece the
//! current values do not draw has no canonical segment and its name
//! resolves `Vanished` until they draw it again. What a value edit CAN
//! change is which pieces one swept wall holds: runs are decided on the
//! values (N1, "Swept walls over a run"), so an edit that makes two
//! pieces collinear joins their walls into one run wall, and one that
//! bends them apart splits it — the old wall's name vanishes and N3
//! offers the wall that covers it, or the walls that cover its pieces.
//!
//! # Mechanism
//!
//! The profile value carries a per-loop [`LoopAnchor`] — which kernel
//! loop a canonical loop came from and whether canonicalization
//! reversed it, read off the f64 validation's own record
//! (`profile::CanonicalStructure`, `derive_naming`). A canonical
//! segment is read back to the kernel segment it is (`s ↦ n − 1 − s`
//! on a reversed loop), the replay record names that segment's piece
//! (`profile::ReplayStructure::pieces`), and the written address map
//! ([`crate::WrittenAt`]) names the written step that drew it.

use crate::mate::reach::Reached;
use profile::ValidatedProfile;

use crate::names::{
    PieceRole, PieceRun, ProfileEdgeRef, ProfileVertexRef, RegionRef, SectionCircle, to_u32,
};
use crate::node::StepId;

/// One canonical loop's anchor: how canonical indices map back to the
/// kernel loop's drawing order. Canonical vertex 0 is always kernel
/// vertex 0 (the authored start), so the map is the identity or the
/// reflection that keeps vertex 0.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LoopAnchor {
    /// The KERNEL loop this canonical loop came from: its index in the
    /// loops the replay and the validation record (drawing order;
    /// canonical order is region by region). Where it was written
    /// is [`crate::WrittenAt`]'s to say.
    pub kernel_loop: u32,
    /// Whether canonical traversal runs OPPOSITE to authored order
    /// (validate orients outer CCW / holes CW; the author may have
    /// written either).
    pub reversed: bool,
    /// The loop's vertex count.
    pub len: u32,
}

impl LoopAnchor {
    /// Canonical vertex `k` → kernel vertex index: `k`, or its
    /// reflection on a reversed loop — the profile's one spelling of it,
    /// [`profile::structure::reversed_joint`], which
    /// [`profile::CanonicalStructure::canonical_vertex`] reads too.
    pub fn vertex(&self, k: u32) -> u32 {
        let (n, k) = (self.len as usize, (k % self.len) as usize);
        let p = if self.reversed {
            profile::structure::reversed_joint(k, n)
        } else {
            k
        };
        crate::program::program_index(p)
    }

    /// Canonical segment `k` (canonical vertex k → k+1) → kernel
    /// segment index (the segment leaving its drawing-order start
    /// vertex): `k`, or `n − 1 − k` on a reversed loop, whose canonical
    /// segment `k` runs kernel vertex `n − k` back to `n − k − 1`.
    pub fn segment(&self, k: u32) -> u32 {
        let n = self.len;
        if self.reversed {
            n - 1 - (k % n)
        } else {
            k % n
        }
    }

    /// Kernel vertex `p` → canonical vertex: the inverse of
    /// [`LoopAnchor::vertex`], which is an involution.
    pub fn canonical_vertex(&self, p: u32) -> u32 {
        self.vertex(p)
    }

    /// Kernel segment `s` → canonical segment: the inverse of
    /// [`LoopAnchor::segment`], which is an involution.
    pub fn canonical_segment(&self, s: u32) -> u32 {
        self.segment(s)
    }
}

/// The per-profile naming anchor: one [`LoopAnchor`] per CANONICAL
/// loop, in canonical loop order.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ProfileNaming {
    /// Anchors, indexed by canonical loop index.
    pub loops: Vec<LoopAnchor>,
}

/// **A canonical position** — canonical loop `loop_index` (region by
/// region, each outer loop and then its holes) and segment `segment`
/// counted along its canonical traversal from the loop's authored
/// start. The order the emitters, the loft's correspondence and the
/// viewer's per-segment marks iterate (V3, DM8); a position, never a
/// name ([`ProfilePieces`] pairs the two).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct CanonicalSegment {
    /// The canonical loop.
    pub loop_index: u32,
    /// The segment along it.
    pub segment: u32,
}

/// **The piece every canonical position is** — what a sweep emitter
/// names each wall, rim and vertex it iterates by (`names/README.md`,
/// "N1, the profile pieces"): per CANONICAL loop, the locator of each
/// canonical segment and of each canonical vertex (the start of the
/// piece of the same spelling).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ProfilePieces {
    /// Per canonical loop, per canonical segment.
    pub edges: Vec<Vec<ProfileEdgeRef>>,
    /// Per canonical loop, per canonical vertex.
    pub vertices: Vec<Vec<ProfileVertexRef>>,
    /// Per canonical loop: whether its canonical traversal runs
    /// opposite to authored order ([`LoopAnchor::reversed`]).
    pub reversed: Vec<bool>,
    /// Per side of a loop of a face, the sides that a wall over it is
    /// named by: itself, or each of those that an operation joined into it
    /// (`names/README.md`, N1 "a face's own loop"). No other side is here.
    pub joined: std::collections::BTreeMap<ProfileEdgeRef, Vec<ProfileEdgeRef>>,
    /// Per canonical loop, the region it bounds where it bounds one from
    /// outside: what that region's caps are named by.
    pub regions: Vec<RegionRef>,
    /// Per canonical loop, the written loop that draws it: the number
    /// the document calls it by. A block's copies are one written loop.
    pub written: Vec<usize>,
}

/// Where `of` is in `loops`, by loop and place along it.
fn place_of<R: PartialEq>(loops: &[Vec<R>], of: &R) -> Option<(usize, usize)> {
    loops
        .iter()
        .enumerate()
        .find_map(|(l, lp)| Some((l, lp.iter().position(|r| r == of)?)))
}

impl ProfilePieces {
    /// **An authored profile's pieces**: each canonical segment read
    /// back through its loop's anchor to the kernel segment it is,
    /// whose piece the replay filled off the walk's schedule, spelled
    /// with the minted id of the written step `written` says owns it and
    /// the member that kernel step is drawn at.
    ///
    /// # Panics
    ///
    /// Where the four records do not describe one program, which only
    /// a kernel bug reaches: the anchor is the validation's reindexing
    /// of the loops the replay recorded ([`derive_naming`]), the replay
    /// records one piece per segment of each loop, drawn by one of its
    /// steps, the map is made beside those steps with one entry per
    /// loop and per step, and a document's profile carries one id list
    /// per written loop and one id per written step
    /// (`ProfileProgram::check_id_shape`, held at every door that
    /// writes ids).
    #[track_caller]
    pub(crate) fn publish(
        naming: &ProfileNaming,
        replay: &[profile::ReplayStructure],
        written: &crate::WrittenAt,
        ids: &[Vec<StepId>],
    ) -> Self {
        let mut edges = Vec::with_capacity(naming.loops.len());
        let mut vertices = Vec::with_capacity(naming.loops.len());
        let mut regions = Vec::with_capacity(naming.loops.len());
        let mut drawn_by = Vec::with_capacity(naming.loops.len());
        let reversed = naming.loops.iter().map(|a| a.reversed).collect();
        let mut joined = std::collections::BTreeMap::new();
        for anchor in &naming.loops {
            let kernel = anchor.kernel_loop;
            let kl = kernel as usize;
            let (Some(record), Some(at)) = (replay.get(kl), written.loop_(kl)) else {
                unreachable!(
                    "kernel loop {kernel} has no replay record or no written address ({} \
                     records, {} addresses): the anchor names a loop the replay drew",
                    replay.len(),
                    written.loops().len()
                )
            };
            let Some(steps) = ids.get(at.loop_() as usize) else {
                unreachable!(
                    "kernel loop {kernel} draws written loop {}, which has no id list ({} \
                     lists): the map names a loop of the program the ids were minted for",
                    at.loop_(),
                    ids.len()
                )
            };
            let pieces = &record.pieces;
            if pieces.len() != anchor.len as usize {
                unreachable!(
                    "kernel loop {kernel} replayed {} segments but its canonical loop has {}: \
                     the canonical loop is that loop reindexed",
                    pieces.len(),
                    anchor.len
                )
            }
            drawn_by.push(at.loop_() as usize);
            // The loop's first step opens it, whatever piece it draws.
            regions.push(RegionRef::Drawn {
                step: at.minted_step(steps, 0),
                member: at.member_of_step(0).clone(),
            });
            // A piece of a loop of a face is the side its step draws, and
            // any other its step's, starting at a corner of its own.
            let refs: Vec<(ProfileEdgeRef, ProfileVertexRef)> = pieces
                .iter()
                .map(|p| match at.side(p.step) {
                    Some(side) => {
                        joined.insert(side.edge.clone(), side.of.clone());
                        (side.edge.clone(), side.corner.clone())
                    }
                    None => {
                        let piece = at.piece(steps, p);
                        (piece.clone().into(), piece.start())
                    }
                })
                .collect();
            // `segment` and `vertex` answer below `anchor.len`, which is
            // `refs.len()`.
            let piece = |kernel_segment: u32| &refs[kernel_segment as usize];
            let segments = (0..anchor.len).map(|k| piece(anchor.segment(k)).0.clone());
            edges.push(segments.collect());
            // Canonical vertex `v` is kernel vertex `anchor.vertex(v)`,
            // where the kernel segment of the same index starts.
            vertices.push(
                (0..anchor.len)
                    .map(|v| piece(anchor.vertex(v)).1.clone())
                    .collect(),
            );
        }
        Self {
            edges,
            vertices,
            reversed,
            joined,
            regions,
            written: drawn_by,
        }
    }

    /// **A path's pieces**, as [`Self::publish`] pairs a profile's: its
    /// one chain, each leg by the piece the replay recorded for it,
    /// each corner by the leg that starts there, and the one region it
    /// bounds by the step that opens it.
    ///
    /// # Panics
    ///
    /// As [`Self::publish`].
    #[track_caller]
    pub(crate) fn of_path(
        record: &profile::ReplayStructure,
        written: &crate::LoopWrittenAt,
        ids: &[Vec<StepId>],
    ) -> Self {
        let [steps] = ids else {
            unreachable!("a path has {} id lists, one for its one chain", ids.len())
        };
        let (legs, corners) = (record.pieces.iter())
            .map(|piece| written.piece(steps, piece))
            .map(|leg| (leg.clone().into(), leg.start()))
            .unzip();
        Self {
            vertices: vec![corners],
            edges: vec![legs],
            reversed: vec![false],
            joined: std::collections::BTreeMap::new(),
            regions: vec![RegionRef::Drawn {
                step: written.minted_step(steps, 0),
                member: written.member_of_step(0).clone(),
            }],
            written: vec![written.loop_() as usize],
        }
    }

    /// **A kernel-built section's pieces** — a tube's: loop 0 the outer
    /// circle and loop 1 a hollow tube's bore, each of `counts[l]`
    /// pieces, named structurally under the node that builds them.
    ///
    /// # Panics
    ///
    /// For more than two loops, a shape no tube door builds.
    #[track_caller]
    pub(crate) fn section(counts: &[usize]) -> Self {
        let mut edges = Vec::with_capacity(counts.len());
        let mut vertices = Vec::with_capacity(counts.len());
        for (l, &n) in counts.iter().enumerate() {
            let circle = match l {
                0 => SectionCircle::Outer,
                1 => SectionCircle::Bore,
                _ => unreachable!(
                    "a tube's section has {} loops, though the tube doors build an outer circle \
                     and at most one bore",
                    counts.len()
                ),
            };
            let mut roles: Vec<PieceRole> = Vec::with_capacity(n);
            for k in 0..n {
                roles.push(PieceRole::Piece(to_u32(
                    k,
                    "a tube section's piece index, on a circle a tube door builds as two arcs",
                )));
            }
            edges.push(
                roles
                    .iter()
                    .map(|&role| ProfileEdgeRef::Section { circle, role })
                    .collect(),
            );
            vertices.push(
                roles
                    .iter()
                    .map(|&role| ProfileVertexRef::Section { circle, role })
                    .collect(),
            );
        }
        Self {
            reversed: vec![false; edges.len()],
            regions: vec![RegionRef::Section; edges.len()],
            written: (0..edges.len()).collect(),
            edges,
            vertices,
            joined: std::collections::BTreeMap::new(),
        }
    }

    /// **Distinct stand-in pieces for a profile no document holds** —
    /// a kernel profile a unit test sweeps directly: loop `l`'s segment
    /// `k` is the leg of step `1000·l + k`. Only the distinctness of the
    /// names is what such a test reads.
    #[cfg(test)]
    pub(crate) fn numbered(counts: &[usize]) -> Self {
        let step = |l: usize, k: usize| StepId::new(0, (1000 * l + k) as u64);
        Self {
            edges: counts
                .iter()
                .enumerate()
                .map(|(l, &n)| {
                    (0..n)
                        .map(|k| ProfileEdgeRef::Piece {
                            step: step(l, k),
                            role: PieceRole::Leg,
                            member: Vec::new(),
                        })
                        .collect()
                })
                .collect(),
            vertices: counts
                .iter()
                .enumerate()
                .map(|(l, &n)| {
                    (0..n)
                        .map(|k| ProfileVertexRef::Piece {
                            step: step(l, k),
                            role: PieceRole::Leg,
                            member: Vec::new(),
                        })
                        .collect()
                })
                .collect(),
            reversed: vec![false; counts.len()],
            joined: std::collections::BTreeMap::new(),
            regions: (0..counts.len())
                .map(|l| RegionRef::Drawn {
                    step: step(l, 0),
                    member: Vec::new(),
                })
                .collect(),
            written: (0..counts.len()).collect(),
        }
    }

    /// The locator of canonical segment `k` of canonical loop `l`.
    #[must_use]
    pub fn edge(&self, l: usize, k: usize) -> Option<ProfileEdgeRef> {
        self.edges.get(l)?.get(k).cloned()
    }

    /// **The run of canonical segments `run` of loop `l` as a wall's
    /// pieces**, in authored order (`names/README.md`, N1 "Swept walls
    /// over a run"): by program segment, so a run wrapping through the
    /// loop's start begins at its first piece after the start vertex. The
    /// sides of a loop of a face are a set, in name order, one that was
    /// joined said by those it was joined from. `None` when a segment has
    /// no piece or the run is empty.
    #[must_use]
    pub fn run(&self, l: usize, run: &[usize]) -> Option<PieceRun> {
        let n = self.edges.get(l)?.len();
        let reversed = *self.reversed.get(l)?;
        let mut order: Vec<usize> = run.to_vec();
        order.sort_by_key(|&k| if reversed { n - 1 - k } else { k });
        let pieces = (order.iter())
            .map(|&k| Some(self.said_by(self.edges.get(l)?.get(k)?)))
            .collect::<Option<Vec<_>>>()?;
        PieceRun::new(pieces.concat()).map(PieceRun::ordered)
    }

    /// What a wall over `edge` alone is named by.
    fn said_by<'a>(&'a self, edge: &'a ProfileEdgeRef) -> &'a [ProfileEdgeRef] {
        self.joined
            .get(edge)
            .map_or(core::slice::from_ref(edge), Vec::as_slice)
    }

    /// **Whether canonical loop `l` is one side in two halves**: a closed
    /// side of a face, which the kernel draws as two segments and nothing
    /// tells one from the other (`names/README.md`, N1 "a face's own
    /// loop"), so that both are the one piece.
    #[must_use]
    pub(crate) fn is_halved(&self, l: usize) -> bool {
        matches!(self.edges.get(l).map(Vec::as_slice), Some([a, b]) if a == b)
    }

    /// **The number the document calls canonical loop `l` by**: the
    /// written loop that draws it. A sweep counts the loops of its
    /// validated profile, region by region, and every refusal of one is
    /// told by this number, at the place it becomes the node's
    /// ([`crate::NodeErrorKind::Extrude`] and its kin).
    ///
    /// # Panics
    ///
    /// Where the profile has no canonical loop `l`, which a refusal of
    /// its own sweep never names.
    #[must_use]
    #[track_caller]
    pub fn written_loop(&self, l: usize) -> usize {
        *self.written.get(l).unwrap_or_else(|| {
            unreachable!(
                "a sweep named loop {l} of a profile of {}",
                self.written.len()
            )
        })
    }

    /// The region canonical loop `l` bounds from outside.
    #[must_use]
    pub fn region(&self, l: usize) -> Option<RegionRef> {
        self.regions.get(l).cloned()
    }

    /// The canonical loop and vertex where `piece` starts; `None` where
    /// the profile draws no such piece.
    #[must_use]
    pub fn vertex_at(&self, piece: &crate::DrawnPiece) -> Option<(usize, usize)> {
        let at = piece.start();
        place_of(&self.vertices, &at)
    }

    /// The canonical loop and segment `piece` is; `None` where the
    /// profile draws no such piece.
    #[must_use]
    pub fn edge_at(&self, piece: &crate::DrawnPiece) -> Option<(usize, usize)> {
        place_of(&self.edges, &piece.clone().into())
    }

    /// The locator of canonical vertex `v` of canonical loop `l`.
    #[must_use]
    pub fn vertex(&self, l: usize, v: usize) -> Option<ProfileVertexRef> {
        self.vertices.get(l)?.get(v).cloned()
    }

    /// **Whether the vertex `v` bounds a piece of `run`**: the start or
    /// the end of one of its canonical segments, so the wall swept over
    /// `run` holds the strut and the cap vertices over `v`.
    #[must_use]
    pub fn bounds(&self, run: &PieceRun, v: &ProfileVertexRef) -> bool {
        self.edges
            .iter()
            .zip(&self.vertices)
            .any(|(edges, vertices)| {
                let n = vertices.len();
                edges.iter().enumerate().any(|(k, e)| {
                    self.said_by(e).iter().all(|of| run.holds(of))
                        && (vertices.get(k) == Some(v) || vertices.get((k + 1) % n) == Some(v))
                })
            })
    }
}

/// **The path node's evaluated value**: the chain its program draws, and
/// the piece every leg and corner of it is, which a sweep that reads the
/// path as its section names its walls by.
#[derive(Debug, Clone)]
pub struct PathValue<T: geom_core::Real> {
    /// The chain.
    pub chain: profile::PlanarChain<T>,
    /// Its legs' pieces, as loop 0.
    pub pieces: ProfilePieces,
}

/// The profile node's evaluated value: the validated (canonical)
/// profile, the naming anchor that maps its kernel's segments onto the
/// canonical ones, the map from those to its written steps, the piece
/// every canonical position is, and the per-edge radius the program
/// draws each of its segments at.
#[derive(Debug, Clone)]
pub struct ProfileValue<T: geom_core::Real> {
    /// The validated profile downstream ops consume.
    pub validated: ValidatedProfile<T>,
    /// The canonical ↔ kernel naming anchor.
    pub naming: ProfileNaming,
    /// Where each kernel loop and step the anchor names was written.
    pub written: crate::WrittenAt,
    /// The piece every canonical segment and vertex is — what the
    /// sweeps over this profile name their entities by.
    pub pieces: ProfilePieces,
    /// The line along each straight piece: what a revolve about one
    /// turns about.
    pub(crate) lines: PieceLines<T>,
    /// **Which radius expression each profile edge is drawn at**, per
    /// CANONICAL loop and then per CANONICAL segment — the indexing a
    /// sweep's own wall record uses, so a consumer pairs the two by
    /// position and derives nothing.
    ///
    /// `None` at a position is an answer: the segment is a straight
    /// one, or an arc whose radius the program does not author as a
    /// scalar at all — a `bulge`, a `via`, a `center`. A radius can
    /// also reach no wall: an `arc_fillet`'s incoming carrier whose run
    /// the fillet trims to no length is authored and enters the content
    /// key, and draws no segment — the shape
    /// `edit_step_segments::every_attached_radius_was_keyed_first`
    /// authors as `keyed_but_never_attached()`.
    /// (`ProfileProgram::segment_radii` says why each answers
    /// nothing.)
    ///
    /// **Why it rides the VALUE.** It is the expression side of the
    /// per-edge flow source, and the node that HOLDS those expressions
    /// is this one — a sweep downstream attaches them to the walls it
    /// mints and has no other way to ask. Answering it needs the
    /// replay's records — the per-step spans and the per-radius
    /// emissions — which live on `ProfilePre` and are dropped with it,
    /// so the ANSWER is carried and the record is
    /// not: whether the record itself belongs on the value is PP1/PP2's
    /// open question
    /// (`work/doctail/section-of-re-derives-the-whole-f64-precompute-the-profile-node-already-made.md`),
    /// and nothing here decides it.
    ///
    /// Variables rather than lowered tokens, because lowering is
    /// scope-relative and the scope that matters is the ATTACHING
    /// evaluation's descent chain, read where the attach happens.
    pub edge_radii: Vec<Vec<Option<crate::var::VarId>>>,
    /// **The frame the profile is drawn on**, where it is drawn on one
    /// ([`crate::DrawnOn`]): a sweep of it is built in the profile's own
    /// coordinates and stands in that frame of its space.
    pub(crate) frame: Option<DrawnFrame<T>>,
    /// The datum that frame is, where it reads one plainly
    /// (`wire::pose::frame_datum`): what a box refusal of a sweep standing
    /// in it names.
    pub(crate) frame_datum: Option<crate::RecipeNodeId>,
}

/// The frame a profile is drawn on ([`super::wire::trace::DrawnFrame`]).
pub(crate) use super::wire::trace::DrawnFrame;

/// **How far a profile's loops reach from its origin**, as a lever reads
/// it ([`crate::mate::reach::loops_reach_from`]). A profile with no loop
/// yet reaches nowhere, a reach of zero: what its frame then levers is
/// the frame's own offset alone, and where that decides nothing the frame
/// takes its turn as it would before any loop exists (a face's chart its
/// selection, a datum's chart no verdict), so the empty profile stands on
/// a frame as it does on its own `xy`.
pub(crate) fn loops_reach<T: crate::mate::SolveScalar>(
    validated: &profile::ValidatedProfile<T>,
    profile: crate::RecipeNodeId,
) -> Result<Reached, crate::mate::LeverRefusal> {
    crate::mate::reach::lever_reach(
        crate::mate::reach::loops_reach_from(validated, geom_core::Point3::origin())
            .map(|r| r.unwrap_or_else(T::zero)),
    )
    .map_err(|refusal| crate::mate::LeverRefusal::Carried {
        shape: profile,
        refusal,
    })
}

impl<T: geom_core::Real> ProfileValue<T> {
    /// **The frame the profile is drawn on**, in its space's coordinates,
    /// as the profile's own carriage decided it; `None` for a profile
    /// drawn on no frame.
    #[must_use]
    pub fn drawn_frame(&self) -> Option<&geom_core::RigidMotion<T>> {
        self.frame.as_ref().map(|d| &**d.map())
    }

    /// **The line along `piece`**: where it starts and its ray, in the
    /// profile's own coordinates, as a revolve about it reads them.
    /// `None` for an arc, and for a piece the profile does not draw.
    #[must_use]
    pub fn line_along(
        &self,
        piece: &crate::DrawnPiece,
    ) -> Option<(geom_core::Point2<T>, geom_core::UnitVec2<T>)> {
        self.lines.along(piece)
    }
}

impl<T: topo::AtRestPolicy + crate::mate::SolveScalar> ProfileValue<T> {
    /// **A body swept from this profile**, built in the profile's own
    /// coordinates: in the frame the profile is drawn on, carrying the
    /// body over its reach, or its own. `sweep` is the sweep's node.
    ///
    /// # Errors
    ///
    /// The frame's refusal to carry the body; where it stands in its
    /// space past the session box ([`super::Framed::asked_where_it_stands`]).
    pub(crate) fn framed(
        &self,
        body: std::sync::Arc<T::Leaf>,
        sweep: crate::RecipeNodeId,
        tol: geom_core::Tol,
    ) -> Result<super::Framed<T>, super::NodeErrorKind> {
        match &self.frame {
            Some(drawn) => {
                let reach = swept_reach(&body, geom_core::Point3::<T>::origin(), sweep, tol)?;
                let stood = super::StoodBy::ProfileFrame {
                    datum: self.frame_datum,
                };
                super::Framed::in_frame_leaf(body, drawn.carry(reach, tol)?)
                    .asked_where_it_stands(stood, tol)
            }
            None => Ok(super::Framed::own_leaf(body)),
        }
    }

    /// **A body swept from this profile, lifted by `by`**: built in the
    /// profile's own coordinates, and standing `by` from there, in the
    /// profile's axes, in the frame it is drawn on, carrying the lifted
    /// body over its reach, or its own. `sweep` is the sweep's node.
    ///
    /// # Errors
    ///
    /// The frame's refusal to carry the body; the lift's or the
    /// composition's overflow.
    pub(crate) fn lifted(
        &self,
        body: std::sync::Arc<T::Leaf>,
        by: geom_core::Vec3<T>,
        sweep: crate::RecipeNodeId,
        tol: geom_core::Tol,
    ) -> Result<super::Framed<T>, super::NodeErrorKind> {
        let motion = super::NodeErrorKind::Motion;
        let lift = geom_core::RigidMotion::translation(by).map_err(motion)?;
        let map = match &self.frame {
            Some(drawn) => {
                // The lifted body's reach from the frame's origin: the
                // body's from the point the lift carries there.
                let about = geom_core::Point3::origin() - by;
                let reach = swept_reach(&body, about, sweep, tol)?;
                match drawn.carry(reach, tol)?.map() {
                    Some(on) => on.compose(lift).map_err(motion)?,
                    None => lift,
                }
            }
            None => lift,
        };
        Ok(super::Framed::in_frame_leaf(
            body,
            super::Frame::Map(std::sync::Arc::new(map)),
        ))
    }
}

/// **How far a swept body reaches from `about`**, in its own
/// coordinates, as a placement reads its copy's ([`crate::mate::part_reach_from`]).
fn swept_reach<T: crate::mate::SolveScalar + geom_brep::ScalarLanes>(
    body: &topo::Body<T>,
    about: geom_core::Point3<T>,
    sweep: crate::RecipeNodeId,
    tol: geom_core::Tol,
) -> Result<Result<Reached, crate::mate::LeverRefusal>, super::NodeErrorKind> {
    let band = super::wire::band(tol)?;
    Ok(
        crate::mate::reach::lever_reach(crate::mate::part_reach_from(body, about, band)).map_err(
            |refusal| crate::mate::LeverRefusal::Carried {
                shape: sweep,
                refusal,
            },
        ),
    )
}

/// **The line along each straight piece of an evaluated profile**: where
/// the piece starts and its ray, as the replay constructed them for the
/// finished outline (`profile::path::program::PrefixEmission`), so a
/// piece the closing fillet trims is read after the trim. In the
/// profile's own coordinates, along the way the piece was drawn. A
/// straight piece the values draw as nothing has its line too; an arc
/// has none.
#[derive(Debug, Clone)]
pub struct PieceLines<T: geom_core::Real>(
    std::collections::BTreeMap<crate::DrawnPiece, (geom_core::Point2<T>, geom_core::UnitVec2<T>)>,
);

impl<T: geom_core::Real> PieceLines<T> {
    /// The lines of the kernel loops `emitted` reports, in program order,
    /// each piece named by the id `ids` holds for its written step.
    pub(crate) fn of(
        emitted: &[profile::path::program::PrefixEmission<T>],
        written: &crate::WrittenAt,
        ids: &[Vec<StepId>],
    ) -> Self {
        use profile::path::program::PieceCarrier;
        // A side of a loop of a face is said by its edge, and no written
        // piece is one.
        let loops = emitted.iter().zip(written.loops());
        let drawn = loops.filter(|(_, at)| !at.is_of_face());
        let lines = drawn.flat_map(|(lp, at)| {
            lp.pieces().iter().filter_map(move |(piece, emission)| {
                let PieceCarrier::Straight { ray } = emission.carrier else {
                    return None;
                };
                let steps = &ids[at.loop_() as usize];
                Some((at.piece(steps, piece), (emission.start, ray)))
            })
        });
        Self(lines.collect())
    }

    /// The line along `piece`, where it is drawn and straight.
    pub(crate) fn along(
        &self,
        piece: &crate::DrawnPiece,
    ) -> Option<(geom_core::Point2<T>, geom_core::UnitVec2<T>)> {
        self.0.get(piece).copied()
    }
}

/// The profile node's f64 PRECOMPUTE (LIB-SWITCH §4b): the replayed
/// loops assembled into a `ConstructedProfile<f64>`, its validated
/// form, and the derived naming anchor. Computed in `eval_node`'s resolution stage,
/// inside the node's verdict frame: replay and the f64 validation are
/// C6 STRUCTURE SELECTION (the v1 substrate's stored bits, one
/// derivation earlier), decided once on the node's behalf and logged
/// as the node's own. At `f64` the op's value is
/// [`ProfilePre::validated_f64`] on the lane's plane, and the op decides
/// nothing ([`super::ProfileLane`]); at every other scalar the op's own
/// guided validation follows in the log.
#[derive(Debug, Clone)]
pub(crate) struct ProfilePre {
    /// The replayed profile's canonical form at f64, minted by the
    /// pre-pass's one validation, on the profile's own `xy` plane.
    pub validated_f64: ValidatedProfile<f64>,
    /// The line along each straight piece, at f64.
    pub lines_f64: PieceLines<f64>,
    /// The canonical ↔ program naming anchor.
    pub naming: ProfileNaming,
    /// The piece every canonical position is ([`ProfilePieces::publish`]).
    pub pieces: ProfilePieces,
    /// The discrete decisions this f64 pass made — the witness the
    /// lift's second pass consumes and re-verifies at its own scalar.
    pub structure: profile::ProfileStructure,
    /// Where each kernel loop and step the records index was written,
    /// made by the resolution the records were replayed from.
    pub written: crate::WrittenAt,
    /// What the second pass logs at `f64` over the nominal, in order:
    /// the replay's and validation's decisions less those guidance pins
    /// ([`profile::validate::PINNED_UNDER_GUIDANCE`]). The `f64` lane that skips
    /// the pass logs this in its place ([`super::ProfileLane`]).
    pub decided: geom_core::k_stats::Recorded,
}

/// **The anchor validation applied**, read off its own record: the
/// canonical loop order is region by region, each outer loop and then
/// its holes in program order, each loop reversed exactly where the record says
/// canonicalization reversed it, and its length the canonical chain's
/// segment count (a reversal keeps the count and the authored vertex 0),
/// so the anchor is the reindexing itself rather than a match against
/// its result.
///
/// A record of no loops, the empty region's, anchors no loops.
///
/// # Errors
///
/// The first loop whose recorded containers do not nest: such a record
/// orders no loops, and no validation records one ([`validated_naming`]
/// says why).
pub(crate) fn derive_naming(
    canonical: &profile::CanonicalStructure,
) -> Result<ProfileNaming, usize> {
    Ok(ProfileNaming {
        loops: canonical
            .canonical_order()?
            .into_iter()
            .map(|i| {
                let rec = &canonical.loops[i];
                LoopAnchor {
                    kernel_loop: crate::program::program_index(i),
                    reversed: rec.reversed,
                    len: crate::program::program_index(rec.segments.len()),
                }
            })
            .collect(),
    })
}

/// [`derive_naming`] of a record a validation of this evaluation just
/// made.
///
/// # Panics
///
/// Where [`derive_naming`] refuses, which only a kernel bug reaches:
/// validation refuses containments that nest no profile
/// (`ProfileError::NestingContradicted`) before it records anything.
#[track_caller]
pub(crate) fn validated_naming(canonical: &profile::CanonicalStructure) -> ProfileNaming {
    match derive_naming(canonical) {
        Ok(naming) => naming,
        Err(loop_index) => unreachable!(
            "a validation recorded loop {loop_index} inside loops that do not nest, though it \
             refuses that before recording"
        ),
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::expect_used)]

    use super::{LoopAnchor, ProfileNaming, ProfilePieces};
    use crate::mint::MintId;
    use crate::names::ProfileEdgeRef;
    use crate::node::StepId;
    use profile::{Piece, PieceRole, ReplayStructure};

    /// **A piece is spelled with the id of the written step the map
    /// says drew it.** Kernel loop 0 draws written loop 1's two steps
    /// twice, and kernel loop 1 draws written loop 0's three steps
    /// once, so a kernel loop's index is not its written loop's and a
    /// kernel step's index is not its written step's. Reading the ids
    /// at the kernel loop spells the first loop with written loop 0's
    /// ids; reading them at the kernel step runs off written loop 1's
    /// two.
    #[test]
    fn publish_spells_each_piece_with_its_written_steps_id() {
        let id = |loop_: u64, step: u32| StepId(MintId::new(step, loop_));
        // Kernel loop 0 is one member of a block over written loop 1.
        let member = vec![(crate::VarId::new(1, 9), 2)];
        let ids = vec![vec![id(0, 0), id(0, 1), id(0, 2)], vec![id(1, 0), id(1, 1)]];
        let written = crate::WrittenAt::new(
            vec![3, 2],
            vec![
                (1, member.clone(), vec![0, 1, 0, 1]),
                (0, Vec::new(), vec![0, 1, 2]),
            ],
        )
        .expect("every kernel step names a written step of its loop");
        let record = |n: usize| ReplayStructure {
            step_count: n,
            pieces: (0..n)
                .map(|step| Piece {
                    step,
                    role: PieceRole::Leg,
                })
                .collect(),
            ..ReplayStructure::default()
        };
        let naming = ProfileNaming {
            loops: vec![
                LoopAnchor {
                    kernel_loop: 0,
                    reversed: false,
                    len: 4,
                },
                LoopAnchor {
                    kernel_loop: 1,
                    reversed: false,
                    len: 3,
                },
            ],
        };
        let pieces = ProfilePieces::publish(&naming, &[record(4), record(3)], &written, &ids);
        let leg = |step, member: &crate::names::MemberAt| ProfileEdgeRef::Piece {
            step,
            role: PieceRole::Leg,
            member: member.clone(),
        };
        let (m, none) = (&member, &Vec::new());
        let edges = vec![
            vec![
                leg(id(1, 0), m),
                leg(id(1, 1), m),
                leg(id(1, 0), m),
                leg(id(1, 1), m),
            ],
            vec![
                leg(id(0, 0), none),
                leg(id(0, 1), none),
                leg(id(0, 2), none),
            ],
        ];
        assert_eq!(
            pieces.edges, edges,
            "each canonical segment is named by its written loop's id at its written step, \
             and by the member its kernel loop draws"
        );
        for (l, want) in [(0, m), (1, none)] {
            assert!(
                pieces.vertices[l].iter().all(|v| matches!(
                    v,
                    crate::names::ProfileVertexRef::Piece { member, .. } if member == want
                )),
                "each vertex of loop {l} carries its loop's member: {:?}",
                pieces.vertices[l]
            );
        }
    }
}
