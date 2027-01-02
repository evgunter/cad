//! **Edge-blend birth records** (M6-5): what the composition surgery
//! MINTED, and from which entity of the source body — recorded by the
//! construction itself, as it constructs. Both verbs write these rows
//! through the one shared surgery: a fillet's row carries a curved
//! mint (a torus arc, a sphere octant) where a chamfer's carries its
//! flat twin (a straight chord, a plane patch), and the ROWS are the
//! same because the carve is.
//!
//! The kernel never sees a stable name (D1/G1): this module carries
//! arena keys and nothing else. `editor-core`'s emitter turns these
//! rows into names. What matters is that every row is written at the
//! moment the entity is born, from the plan that decided to mint it —
//! never recovered afterwards by matching geometry, which is exactly
//! what N4 forbids (the `BooleanNaming` / `SplitNaming` discipline).
//!
//! # The two provenance channels
//!
//! The surgery mutates a CLONE of the source body in place, so an
//! output entity's provenance is one of exactly two things:
//!
//! - it was **minted** by the surgery — one of the rows below names
//!   the source entity it was minted FOR; or
//! - it is a **survivor**, keeping the arena key it had in the source
//!   (a shrunk support face, an untouched edge, a far vertex).
//!
//! A shrunk support is therefore a survivor and needs no row of its
//! own: the fact that it is the same face is carried by key identity.
//!
//! The surgery ends with the join (`Body::join_edges_within`, recorded
//! in [`BlendNaming::edge_joins`]), which kills cells of either kind: a
//! join's `vertex` and `gone` edge may be survivors or mints, and leave
//! the output. Its `kept` edge keeps its key and its channel — a
//! survivor or a mint as before — and now also covers the edges it
//! took (`topo::join_covers`).
//!
//! [`BlendNaming::dead`] closes the loop: it lists the source keys
//! the blend RETIRED, so a consumer can check
//! `output = (source − dead − joined) ⊎ (minted − joined)`, where
//! `joined` is the cells the joins killed, rather than assume it — in
//! BOTH directions, executed by
//! `m6_5_fillet_naming::every_output_entity_is_a_recorded_mint_or_a_survivor`
//! and
//! `verbs_arms1_annulus::every_annulus_output_entity_is_a_recorded_mint_or_a_survivor`.
//! A survivor is thus a birth fact too — "this key was not minted and
//! not retired" — not an inference from geometry.
//!
//! # What consumes these rows
//!
//! `editor-core`'s `names::emit_blend` is the one production
//! consumer (one IMPLEMENTATION, reached through both verbs' thin
//! emitter doors). It reads every field, [`Retired`] included, but
//! not all for one job: the mint rows are what it names FROM, while
//! [`Retired`] is a GUARD, panicking on an output key the records say
//! was retired rather than naming it a survivor. That guard cannot
//! fire while the arenas reissue no retired key; it holds the
//! invariant against that changing.
//!
//! **What [`Retired`] is load-bearing for is the second direction
//! above**, which the emitter cannot check at all: an entity
//! destroyed WITHOUT a record leaves no output key to ask about.

use geom_brep::Convexity;
use topo::{EdgeKey, FaceKey, VertexKey};

/// Which of a rim band's two supports a trim arc lies on.
///
/// The two variants are the carve's two ROLES, which is what the
/// surgery decides and therefore all it can record: the supports of a
/// rim are told apart by the link that resolved them, never by their
/// surface kinds — a rim between two cones has two supports of the
/// same kind, and a kind would not tell them apart at all.
///
/// [`RimSide::Host`] is the PLANAR support wherever the rim has one
/// (see [`second_support_is_host`], the one place that rule lives), so a
/// ladder rim's two arcs keep the sides a caller means by "the flat
/// one" and "the cap"; a curved-on-curved rim takes the link's own
/// `face_a` as host.
///
/// **The roles are fixed under every edit that does not cross the
/// PLANARITY boundary, and re-decide across it** — the host is defined
/// by planarity, so carrying a support from curved to flat swaps which
/// arc each role addresses while the rim's own name does not change.
/// Stated because a consumer stores these: the boundary is where a
/// stored reference silently retargets rather than failing.
///
/// # Why this exists beside `editor_core::names::RimSupport`
///
/// The two are deliberate twins, and the emitter's identity match
/// between them is the SEAM, not redundancy. This one is a kernel
/// birth record: arena keys, no serde, free to change with the
/// surgery. Its twin is a persisted, VERSIONED name alphabet whose
/// spelling is file data and cannot move without a schema break. G1
/// layering forbids the kernel depending on editor-core, and merging
/// them would either drag serde and a schema version into the kernel
/// or let a surgery refactor silently re-spell every saved document.
/// The seam is where a break is absorbed: a rename on this side that
/// the emitter still maps needs no version bump.
///
/// **If the twin ever collapses, `verbs::Blend` is the canonical owner
/// it collapses onto** — the persisted spelling becoming a stable-tag
/// match over the verb vocabulary, the way every other per-verb commitment is
/// held. That is recorded here, where the twin lives, and not taken:
/// the indirection is not load-bearing for two variants, and this type
/// belongs to the BIRTH RECORD rather than to a verb's payload, so a
/// collapse is a change to the naming seam and not to the verb
/// vocabulary.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum RimSide {
    /// The HOST support: the planar one wherever the rim has one, and
    /// otherwise the link's own `face_a` side.
    Host,
    /// The MATE support: the other side of the same rim.
    Mate,
}

/// **The host rule, in the one place it lives**: of a rim's two
/// supports the host is the PLANAR one when exactly one of them is
/// planar, and otherwise the link's own FIRST slot. Answers `true`
/// when the second support is the host.
///
/// It takes the two planarity verdicts rather than the supports
/// themselves, because the surgery asks this question holding
/// different things at each site — the one-link arm holds `FaceKey`s
/// and the seam-split arm holds `SurfaceKey`s — and the rule is about
/// neither. Both call here, so the rule has one reading.
///
/// This decides a PERSISTED name ([`RimSide`] is what the emitter
/// turns into `editor_core::names::RimSupport`), which is why it is
/// worth a home: changing it re-points every stored reference to a
/// band trimline, silently, at the planarity boundary.
pub fn second_support_is_host(first_planar: bool, second_planar: bool) -> bool {
    second_planar && !first_planar
}

/// **Which way a source edge runs where a band's trimline cuts it**, as
/// the source body stores the edge. One band can cut one source edge at
/// both ends of the stretch it takes, so the band alone does not tell the
/// two cuts apart.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum BandSense {
    /// Into the band's stretch: the piece that ends at the cut survives.
    Enters,
    /// Out of the band's stretch: the piece that starts at the cut
    /// survives.
    Leaves,
}

/// The source keys the blend retired: faces, edges and vertices — the
/// NAMED arenas.
///
/// A face dies only with a feature wholly inside a band's material,
/// which goes with that material (`super::consume`): every other face
/// the surgery kills is one it minted, enforced at `surgery`'s one
/// face-destroying door, `SourceFaces::kef_minted`. A support shrinks;
/// it does not die.
#[derive(Clone, Debug, Default)]
pub struct Retired {
    /// Source faces that no longer exist: the faces of a feature wholly
    /// inside a band's material, consumed with it.
    pub faces: Vec<FaceKey>,
    /// Source edges that no longer exist: the requested chain edges
    /// (excised across their strips), a consumed feature's and, on the
    /// rim path, the meridian remnants killed with their rim vertex that
    /// are the SOURCE key. A remnant the carve itself minted dies unrecorded,
    /// and owes no row: it reaches neither this set — which names what
    /// the blend took from the body the caller handed in — nor the
    /// output. `surgery::retire_fragment` is that rule's one home.
    pub edges: Vec<EdgeKey>,
    /// Source vertices that no longer exist: the sharp corners fused
    /// under their octants, the rim
    /// vertices, and those of a consumed feature.
    pub vertices: Vec<VertexKey>,
}

/// **Per-entity birth records for one edge blend** — a fillet's or a
/// chamfer's, whichever verb ran the surgery. Every field is
/// `(minted key, the source entity it was minted for, …)`, in the
/// deterministic order the constructor visited them (D9).
///
/// A request whose chains are all open fills `blends`, `corners`, `trims`, `feet`, `arcs`, `mitres`,
/// `turn_feet` and `dead`,
/// leaving every rim field empty;
/// a closed (rim) chain fills the rim phase as well.
///
/// The fields are public, so a caller can assemble a record by hand;
/// what a blend run returns is one its surgery wrote. What keeps a
/// hand-built or partial record from naming a document is the reader:
/// the editor's blend naming (`name_blend`) refuses a result the record
/// leaves uncovered (`NamingError::Unnamed`).
#[derive(Clone, Debug)]
pub struct BlendNaming {
    // ---- The open bands: the blank phase (plane–plane chains between
    // corners) and the ruled band (between plane caps). ----
    /// Blend face ← the source edge it replaces (the fillet's rolling
    /// band — about a corner-terminated or a cap-terminated spine — or
    /// the chamfer's ruled strip).
    pub blends: Vec<(FaceKey, EdgeKey)>,
    /// Corner face ← the source (trivalent, sharp) vertex it
    /// replaces: the fillet's sphere octant, or the chamfer's flat
    /// triangular patch.
    pub corners: Vec<(FaceKey, VertexKey)>,
    /// Trimline edge ← (the source edge it parallels, the support
    /// face it lies in).
    pub trims: Vec<(EdgeKey, EdgeKey, FaceKey)>,
    /// Foot vertex ← (the source corner or cap vertex it retracts from,
    /// the support face it lies in). At a cut-off the foot sits
    /// on the cap's rim edge, where the support's trimline meets the
    /// cap plane.
    pub feet: Vec<(VertexKey, VertexKey, FaceKey)>,
    /// Corner boundary edge ← (the source corner vertex, the source
    /// edge whose blend it bounds): the fillet's corner ARC, the
    /// chamfer's straight chord, or a cut-off's end curve in its end
    /// face (a chord, or an arc of a circle or an ellipse) — the row
    /// names the role, not the carrier shape.
    pub arcs: Vec<(EdgeKey, VertexKey, EdgeKey)>,
    /// Mitre edge ← the source vertex two bands turn at: where the two
    /// bands meet, from the trimlines' crossing on the face they share
    /// (a [`BlendNaming::feet`] row on that face) down to the turn foot.
    pub mitres: Vec<(EdgeKey, VertexKey)>,
    /// Turn foot vertex ← the source vertex two bands turn at: where the
    /// vertex's unrequested edge now ends, the mitre's lower end. The
    /// edge's surviving piece is a [`BlendNaming::meridian_remnants`]
    /// row.
    pub turn_feet: Vec<(VertexKey, VertexKey)>,
    /// Host foot vertex ← (the source mixed corner vertex, the pair edge
    /// whose band ends there): at a mixed corner whose three edges are
    /// all requested, where a pair band's trimline on the face the pair
    /// shares meets the arc of the link resting on that face. Two per
    /// corner, one face, so the pair edge tells them apart.
    pub host_feet: Vec<(VertexKey, VertexKey, EdgeKey)>,

    // ---- The rim phase (closed chains), and runs across a cut. ----
    /// Band face over several source edges ← the source edges it covers,
    /// a SET in chain order:
    ///
    /// - a closed rim on one support pair (a ladder's or an annulus's
    ///   torus or cone band): its whole chain, the band's identity
    ///   (`surgery::band_identity`), which its seam-split and slit rows
    ///   below carry too;
    /// - a mixed chain's (closed or open) run of links carried across a
    ///   cut as one face (`junction::carry_through`): the run's edges
    ///   alone, a lone link's face being a `blends` row
    ///   (`junction::name_run`).
    ///
    /// A mixed chain's split rows (`meridian_splits`, at a section and
    /// at a cut alike) carry the whole chain's edges, not the run's: the
    /// band there only has to tell apart the two rims at the two ends
    /// of one edge running off them (the two rims of an extruded wall),
    /// which the whole chain does at every junction, while a run's face
    /// names what it covers. So on a mixed chain a split's band need
    /// not be any face's set.
    pub bands: Vec<(FaceKey, Vec<EdgeKey>)>,
    /// Rim trim arc ← (the source rim edge it replaces, which support
    /// it lies on).
    pub rim_trims: Vec<(EdgeKey, EdgeKey, RimSide)>,
    /// Rim foot vertex ← the source rim vertex it retracts from: the end
    /// of a strut, on the support that has no edge there to split. That is
    /// the HOST at a rim with an arm and at an open band's junction, and
    /// either support at a crossing of a run with none.
    pub rim_feet: Vec<(VertexKey, VertexKey)>,
    /// Meridian split vertex ← (the source meridian edge it split, the
    /// splitting band's identity, which way the edge runs there): where a
    /// trimline of the band crosses a source edge running off the rim, a
    /// seam meridian of the support whose trim it is, or a junction's edge
    /// between two mates (its mate foot), on a mixed rim or an open band.
    /// Two bands whose rims are the two
    /// ends of one meridian segment each split that segment's seam, so
    /// the band discriminates. One band can also split one edge twice: a
    /// pipe's seam runs into the rim of a hole across the pipe and out of
    /// it again. There the sense discriminates.
    pub meridian_splits: Vec<(VertexKey, EdgeKey, Vec<EdgeKey>, BandSense)>,
    /// The SURVIVING piece of a source edge the band's carve split ←
    /// that source edge: a seam meridian at a ladder rim's or an
    /// annulus rim's crossing, a rim at either open band's cut-off, or
    /// the third edge at a turn. (Present even when the surviving piece kept the source key —
    /// the piece is a fragment, so it is named as one.)
    pub meridian_remnants: Vec<(EdgeKey, EdgeKey)>,
    /// A band's SLIT ← (the source meridian whose upper piece became
    /// it, the slitting band's identity). One per band; the band
    /// discriminates as it does for `meridian_splits`.
    ///
    /// `meridian_remnants` carries no band, and needs none: a band that
    /// splits a piece an earlier band recorded retires that row before
    /// recording its own — `surgery::split_fragment`, the one home of
    /// that split for the ladder, annulus and ruled arms alike — so one
    /// source meridian's surviving pieces are recorded once each, and
    /// their names are unique by that alone.
    pub slits: Vec<(EdgeKey, EdgeKey, Vec<EdgeKey>)>,
    /// A junction's SECTION, on a mixed rim or an open band ← (the source
    /// edge whose chain-side piece
    /// became it, the source junction vertex it replaces): the circle arc
    /// along which the bands of the junction's two links meet, G1, from
    /// the host foot to the mate foot. Like a slit, it is a surviving
    /// piece of the edge the carve split there.
    pub sections: Vec<(EdgeKey, EdgeKey, VertexKey)>,

    /// Band face ← the line contact whose void crescent it fills.
    pub contact_bands: Vec<(FaceKey, topo::Contact)>,
    /// Trimline edge ← (the line contact, the support face it lies in).
    pub contact_trims: Vec<(EdgeKey, topo::Contact, FaceKey)>,
    /// End arc edge ← the line contact whose band it ends, in the cap
    /// the contact's two pieces now share; and, where one piece runs on
    /// past an end, the trim across its wall that bounds that cap.
    pub contact_arcs: Vec<(EdgeKey, topo::Contact)>,
    /// Foot vertex ← (the line contact, the support face whose rim it
    /// splits).
    pub contact_feet: Vec<(VertexKey, topo::Contact, FaceKey)>,
    /// What a contact's carve made of each source cell it changed
    /// (`open::contact`): its supports and caps divided, their strips
    /// and slivers removed, its rims divided at their feet. The removed
    /// members are keys of the body before the strips and slivers died
    /// ([`Self::carry_contacts`]'s `removed`).
    pub contact_fates: Vec<(topo::Cell, topo::Fate)>,
    /// Each edge a contact's carve merged two faces across (step 6 of
    /// `open::contact`) that another record holds a touch on, with the
    /// face holding its interior now: the record is carried onto that
    /// face, as the coplanar merge carries one
    /// ([`topo::MergedGroup::substitutions`]).
    pub contact_substitutions: Vec<(topo::Cell, topo::Cell)>,
    /// Each face of the result that a contact's carve gave more to, its fill's
    /// ends or another source face.
    pub contact_grown: Vec<FaceKey>,
    /// What the carves cut off the source's faces for a band to take away or
    /// to cover ([`super::cut_parts`]).
    pub cut_parts: Vec<super::cut_parts::CutPart>,
    /// Where the carves split the source's edges, and the piece that each split
    /// cut off: the other side of it from a [`Self::meridian_remnants`] row.
    pub splits: Vec<super::cut_parts::Split>,
    /// Each face that a band gave more to, whether or not another band took of
    /// it: an end face whose corner points in, as the top that a fill ends in.
    pub grown: Vec<FaceKey>,
    /// What the blend retired from the source.
    pub dead: Retired,

    /// The joins the blend ended with (`Body::join_edges_within`, scoped
    /// to the shells it carved), in the order made. Every row above stays
    /// as the surgery wrote it: a join's `vertex` and `gone` are then
    /// dead, and its `kept` covers what `gone` did besides its own
    /// (`topo::join_covers`).
    pub edge_joins: Vec<topo::EdgeJoin>,

    /// The source's geometry before the blend wrote
    /// ([`topo::SourceGeometry`]): a record lands unread only on images
    /// that hold it, so a cap a band's end carves, or a face whose
    /// boundary the join or a trim redrew, is read. Empty on a naming no
    /// blend made, and every record is then read.
    pub source: topo::SourceGeometry,
}

impl BlendNaming {
    /// The record before the surgery writes its first row.
    pub(crate) fn unwritten() -> Self {
        Self {
            blends: Vec::new(),
            corners: Vec::new(),
            trims: Vec::new(),
            feet: Vec::new(),
            arcs: Vec::new(),
            mitres: Vec::new(),
            turn_feet: Vec::new(),
            host_feet: Vec::new(),
            bands: Vec::new(),
            rim_trims: Vec::new(),
            rim_feet: Vec::new(),
            meridian_splits: Vec::new(),
            meridian_remnants: Vec::new(),
            slits: Vec::new(),
            sections: Vec::new(),
            contact_bands: Vec::new(),
            contact_trims: Vec::new(),
            contact_arcs: Vec::new(),
            contact_feet: Vec::new(),
            contact_fates: Vec::new(),
            contact_substitutions: Vec::new(),
            contact_grown: Vec::new(),
            cut_parts: Vec::new(),
            splits: Vec::new(),
            grown: Vec::new(),
            dead: Retired::default(),
            edge_joins: Vec::new(),
            source: topo::SourceGeometry::default(),
        }
    }

    /// **A carve cut a strip for the band of `crease` off a face of `body`**,
    /// `cut` the cut, which leaves that face its key.
    pub(super) fn cut_part<T: geom_core::Real>(
        &mut self,
        body: &topo::Body<T>,
        cut: &topo::construction::MefCreated,
        (crease, convexity): (EdgeKey, Convexity),
    ) {
        // The cut's two sides were one face, and `he_plus` is in its old loop.
        let of = body.face_of_half_edge(cut.he_plus).unwrap_or(cut.face);
        self.cut_parts.push(super::cut_parts::CutPart {
            face: cut.face,
            of,
            by: cut.edge,
            crease,
            filled: convexity == Convexity::Concave,
        });
    }

    /// **The strips that the request leaves under material whole**: those of an
    /// edge of `source` that a band fills, where no band that takes material off
    /// meets the edge. At a corner that one does, it takes some of what the
    /// first adds, and may leave a part of the strip bare: a mixed corner's cut
    /// goes over the walls beside it. There what is under the fill is read of
    /// the added material itself ([`super::reach`]).
    pub(super) fn covered_parts<T: geom_core::Real>(
        &self,
        source: &topo::Body<T>,
    ) -> impl Iterator<Item = &super::cut_parts::CutPart> {
        let ends = |edge| source.edge_vertices(edge).map(|(a, b)| [a, b]);
        let cut: std::collections::BTreeSet<VertexKey> = (self.cut_parts.iter())
            .filter(|s| !s.filled)
            .filter_map(|s| ends(s.crease))
            .flatten()
            .collect();
        self.cut_parts.iter().filter(move |s| {
            s.filled && ends(s.crease).is_some_and(|of| of.iter().all(|v| !cut.contains(v)))
        })
    }

    /// **What the blend made of each source cell** (`[topology.records]`), read through the
    /// closing join. The blend keeps every key it does not carve away,
    /// in place. It removes each edge it replaces with a band
    /// ([`Self::blends`]), each corner it
    /// rounds, each vertex it retracts to a foot, each rim edge a trim
    /// arc replaces, and whatever else it retired: a blend face holds
    /// none of the points of the cell it replaces, so it takes no record
    /// from it. A source edge the band's carve split is divided into its
    /// surviving pieces ([`Self::meridian_remnants`]) and the vertices that
    /// split it, the piece the carve cut off removed ([`Self::splits`]). Where
    /// that piece's key goes to a band's slit or section, the slit or section
    /// lies on the band and holds nothing of the edge, so it is no piece of it.
    /// A face that a band goes over or ends in is divided into itself and the
    /// edges and feet the blend minted in it, and the strips cut from it are its
    /// removed members ([`Self::cut_parts`]); one that a band gave more to is grown
    /// too ([`Self::grown`]). So a record on any of these lands on
    /// what is left, is consumed where its touch is read on what was cut off,
    /// or refuses stale. Every other cell whose geometry the blend changed under
    /// its key is read, not kept: the lineage carries the source's geometry
    /// ([`topo::Lineage::from_source`]).
    #[must_use]
    pub fn lineage(&self) -> topo::Lineage {
        use topo::{Cell, Division, Fate};
        let mut lineage = topo::Lineage::new().through_joins(&self.edge_joins);
        let removed = self
            .blends
            .iter()
            .map(|&(_, e)| Cell::Edge(e))
            .chain(self.corners.iter().map(|&(_, v)| Cell::Vertex(v)))
            .chain(self.feet.iter().map(|&(_, v, _)| Cell::Vertex(v)))
            .chain(self.turn_feet.iter().map(|&(_, v)| Cell::Vertex(v)))
            .chain(self.rim_trims.iter().map(|&(_, e, _)| Cell::Edge(e)))
            .chain(self.rim_feet.iter().map(|&(_, v)| Cell::Vertex(v)))
            .chain(self.dead.edges.iter().map(|&e| Cell::Edge(e)))
            .chain(self.dead.vertices.iter().map(|&v| Cell::Vertex(v)));
        // Every statement divides or removes, and two of one cell merge:
        // a band edge whose carve also left remnants keeps them.
        let remove = |lineage: topo::Lineage, cell: Cell, fate: Fate| {
            lineage
                .with_division(cell, fate)
                .unwrap_or_else(|e| unreachable!("the blend keeps no cell it states: {e:?}"))
        };
        for cell in removed {
            lineage = remove(lineage, cell, Fate::Removed);
        }
        let mut carved: Vec<(topo::EdgeKey, Division)> = Vec::new();
        let mut piece = |source: topo::EdgeKey, cell: Cell, minted: bool| {
            let at = match carved.iter().position(|(e, _)| *e == source) {
                Some(at) => at,
                None => {
                    carved.push((
                        source,
                        Division {
                            pieces: Vec::new(),
                            minted: Vec::new(),
                            removed: Vec::new(),
                        },
                    ));
                    carved.len() - 1
                }
            };
            let d = &mut carved[at].1;
            let list = if minted { &mut d.minted } else { &mut d.pieces };
            if !list.contains(&cell) {
                list.push(cell);
            }
        };
        for &(remnant, source) in &self.meridian_remnants {
            piece(source, Cell::Edge(remnant), false);
        }
        for &(v, source, _, _) in &self.meridian_splits {
            piece(source, Cell::Vertex(v), true);
        }
        for (source, mut division) in carved {
            for split in self.splits.iter().filter(|split| split.of == source) {
                let at = Cell::Vertex(split.at);
                if !division.minted.contains(&at) {
                    division.minted.push(at);
                }
                division.removed.push(Cell::Edge(split.off));
            }
            lineage = remove(lineage, Cell::Edge(source), Fate::Divided(division));
        }
        let mut faces: std::collections::BTreeMap<FaceKey, Division> = Default::default();
        let mut of = |face: FaceKey, minted: Option<Cell>, removed: Option<Cell>| {
            let division = faces.entry(face).or_insert_with(|| Division {
                pieces: vec![Cell::Face(face)],
                minted: Vec::new(),
                removed: Vec::new(),
            });
            division.minted.extend(minted);
            division.removed.extend(removed);
        };
        for part in &self.cut_parts {
            let cut = (Cell::Edge(part.by), Cell::Face(part.face));
            of(part.of, Some(cut.0), Some(cut.1));
        }
        for &(foot, _, face) in &self.feet {
            of(face, Some(Cell::Vertex(foot)), None);
        }
        for &face in &self.grown {
            of(face, None, None);
        }
        for (face, division) in faces {
            lineage = remove(lineage, Cell::Face(face), Fate::Divided(division));
        }
        for (cell, fate) in &self.contact_fates {
            lineage = remove(lineage, *cell, fate.clone());
        }
        for &(dead, by) in &self.contact_substitutions {
            lineage = lineage
                .with(dead, Fate::Held(topo::Holders::one(by)))
                .unwrap_or_else(|e| {
                    unreachable!(
                        "a merged edge is stated once, into one face (`blend_surgery` checks): {e:?}"
                    )
                });
        }
        let grown = self.grown.iter().chain(&self.contact_grown);
        let grown = grown.map(|&f| Cell::Face(f));
        lineage.with_grown(grown).from_source(self.source.clone())
    }

    /// `records`, the operand's, carried onto `body`, the blended body
    /// these records describe, through [`Self::lineage`], what it names removed
    /// read in `removed`, with each record consumed there
    /// ([`topo::ContactRecords::carried_through_removing`], at `band` through
    /// `region`), and the cells of `body` that were left unread.
    ///
    /// # Errors
    ///
    /// As [`topo::ContactRecords::carried_through_removing`].
    pub(super) fn carry_contacts<T: topo::AtRestPolicy>(
        &self,
        records: &topo::ContactRecords,
        body: &topo::Body<T>,
        removed: &[(&topo::Body<T>, Vec<topo::Cell>)],
        band: geom_core::Band,
        region: Option<T::RegionLane>,
    ) -> Result<(topo::ContactRecords, Vec<topo::Cell>), topo::CarryRefusal> {
        records.carried_through_removing(0, &self.lineage(), body, removed, band, region)
    }
}
