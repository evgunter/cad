//! STEP (ISO 10303-21 / AP214) import of the analytic subset the
//! kernel exports — D7's "import is adoption, not admission" made
//! executable for the first slice: the corpus `step-export` writes
//! (M7-1).
//!
//! # What this is
//!
//! A reader for exactly the exchange structure the in-house writer
//! emits: HEADER + DATA Part 21 sections, simple and complex entity
//! instances, the AP214 advanced-B-rep product structure
//! (`ADVANCED_BREP_SHAPE_REPRESENTATION` over `MANIFOLD_SOLID_BREP`s,
//! and `BREP_WITH_VOIDS` for a solid with cavities)
//! and the curve-set wireframe form
//! (`GEOMETRICALLY_BOUNDED_WIREFRAME_SHAPE_REPRESENTATION`). The
//! result of a solid import is a first-class [`topo::Body`]: topology
//! rebuilt through the public Euler-operator vocabulary, geometry
//! adopted per D7: the file's statements are interpreted at its declared
//! coincidence distance, and every edge's intensional description is
//! certified by the kernel's own gates at the run's ε. Edges still carry
//! the file's parsed carrier as their cache into that certification (the
//! build that re-makes every cache by the kernel's own constructions is
//! the next stage of D7's pipeline).
//!
//! # Adoption, not admission (D7, the shape of the pipeline)
//!
//! 1. **Substrate** ([`parse`]): Part 21 tokenization and entity
//!    resolution. Reals parse with `str::parse::<f64>` — the writer's
//!    printer round-trips every value but `-0.0` to identical bits, and
//!    that one to `0.0`, so downstream exact `==` comparisons are
//!    legitimate on own-corpus files.
//! 2. **Interpretation** ([`entities`], [`interpret`], [`geometry`]):
//!    each AP214 record is read as the kernel description it is evidence
//!    of, at the file's band ([`interpret::file_band`]). A placement is
//!    built from its ratio vectors by `build_axes`, which keeps a frame
//!    that it brings no nearer square as the file states it; a
//!    cone placed at its base circle is moved to its apex; a NURBS
//!    surface or carrier whose residual reads Zero is promoted; two
//!    surface records of one locus become one
//!    ([`NormalizationKind::OneRecord`]); a relation between two
//!    surfaces the file's band reads `Zero` is made exact by the snap
//!    catalogue ([`SnapRelation`], which states it), each move reported
//!    ([`NormalizationKind::Snapped`]); a value no
//!    construction takes refuses ([`InterpretationRefusal`]).
//! 3. **Topology assembly** ([`assemble`]): the shell's half-edge
//!    structure is realized through `topo`'s public Euler operators
//!    (`mvfs`/`mev`/`mef`, the ring vocabulary, scaffold struts killed
//!    by their inverse ops) — the sanctioned construction path, D1.
//! 4. **The build and adoption** ([`build`], [`adopt`]): every edge's
//!    description is chosen off its faces' surfaces at the file band,
//!    and every cache is built from it by the kernel's own
//!    constructions — the carrier (section, tangent locus, a wall's iso
//!    or a cap's rational rim row, a surface's own generator through the
//!    edge's built ends, the segment between them), each vertex where
//!    the description fixes it (built carriers crossing a surface, a
//!    pole or an apex), else, where the description leaves it free along
//!    one built carrier, at the foot of its printed point on that
//!    carrier, each interval by the carrier's own inverse; each printed
//!    carrier is certified on its built one over its whole trim, for every
//!    pair of kinds ([`on_built`]), and a built spline on the printed trim
//!    it stands for. No curve or point the file printed is a cache.
//!    Surfaces attach (one kernel surface key per surface record: the faces citing one entity
//!    share it), `same_sense` lands as [`topo::Face::sense`] honored, not
//!    healed, and the one built description is **certified** by the
//!    kernel's own gates at ε; a smooth join the must-carry rule answers
//!    with the pair alone refuses not-yet-supported. Pcurve
//!    caches re-mint through [`topo::mint_pcurves`] (every curved
//!    chart that mints natively mints here — cylinder, cone, sphere,
//!    torus, described non-rational NURBS; plane faces stay
//!    derive-on-demand, exactly what a natively built body carries).
//!
//!    **A vertex the description fixes, and one it leaves free.** Where
//!    the description fixes a vertex — an end of a wall's whole iso, a
//!    built carrier crossing a surface around it, a sphere's pole, a
//!    cone's apex — the build constructs it; an escalation there refuses,
//!    and so does a vertex whose every fixing root the kernel does not
//!    solve (not-yet-supported, never the foot). Where it
//!    leaves the vertex free along one locus (a seam's end on a rim, an
//!    edge split along one carrier, a whole torus's one vertex), every
//!    point of that locus is an equally valid model of the file's
//!    statements; the foot of the printed point on the kernel-built
//!    carrier (or the one surface) is the printed value choosing among
//!    them, read within the file's band, not a cache, and certification
//!    reads it at ε on every incident carrier. Both are reported on the
//!    ledger where they move ([`NormalizationKind::VertexBuilt`]), and a
//!    carrier the kernel built that is not the printed one likewise
//!    ([`NormalizationKind::CarrierBuilt`]).
//! 5. **The shared at-rest gate** (M7-7, #260 ruling (a);
//!    [`import_step`]): the body is handed to
//!    the kernel's own at-rest gate — the scalar's finish
//!    ([`topo::finish`]), tiers 1–3, the same function on the same body
//!    every native door's result goes through — and only a body it passes ships as
//!    [`StepImport::Solid`]. Steps 1–4 certify each edge's
//!    description; this certifies the BODY, which is what "import is
//!    adoption" has to mean if it means anything.
//!
//!    The finish (`gate`) is asked once on the assembled body, and,
//!    where [`topo::per_part_gate_owed`] says the file owes it — more
//!    than one instance — once per placed instance **on that solid's
//!    own body**, so the refusal names the `MANIFOLD_SOLID_BREP` it is
//!    about. Why each solid is asked is `docs/DESIGN.md` import step 4.
//!    The assembled body, finished, then meets the census against its
//!    records (`gate3`, the rest of tier 3′). The finish and that census
//!    are the only places this crate calls the validator. No body kind is
//!    exempt and no verdict is dropped: the finish refuses on any, an
//!    escalated one like any other (escalate-never-guess), and the census's
//!    refuse or are reported by which solids each is about, whatever it says.
//!
//!    This is D9 engineering convention 2 applied to the door #260
//!    found open: import cannot hold an idea of validity that differs
//!    from the kernel's, because it has no validation code of its own
//!    to drift. Files that describe bodies the kernel refuses at rest
//!    refuse at import, typed, naming the failing check and its
//!    entities ([`StepImportError::TierInvalid`]) — a statement about
//!    the FILE's geometry, never the kernel-bug voice.
//!
//!    **The aggregate gate is a `⊔`'s** (D7 step 4): the tier 3′ coincidence
//!    census over the assembled body, each solid its own group, records
//!    every touch between two solids as a row of its own Zero and a
//!    record citing it (`topo::record_at_rest`), which ship on
//!    [`StepImport::Solid`]. What the census finds between two solids and
//!    does not record (an overlap, a pair it cannot read) ships beside
//!    them and refuses nothing, as at a native `⊔`, the body then at tier 3
//!    ([`topo::Bar::Tier3`]); a finding inside one solid, or that names no
//!    two, refuses.
//!
//! # Two tolerances (D7)
//!
//! ε_in — the *input* tolerance — defaults, part by part, from the
//! `UNCERTAINTY_MEASURE_WITH_UNIT` of the part's own representation
//! context, and is overridable per call for every part
//! ([`ImportOptions::eps_in`]); it is carried on the result
//! ([`PlacedInstance::eps_in`], and the coarsest at
//! [`StepImport::eps_in`]). No reading compares two parts at ε_in: the
//! assembled body's contacts are decided at the run's ε. It governs interpretation: a question
//! asked of the file's statements is a distance in metres read through
//! the kernel's one classification funnel at the file's band, `(e, K·e)`
//! for `e` the larger of ε_in and the run's ε ([`interpret::file_band`]),
//! with `[verdicts]`' three arms. A lane choice (which kind a carrier
//! is) takes its closed form at Zero; a structural act (one record, a
//! vertex at the seam) acts at Zero, keeps apart past the band, and in it
//! refuses where something is built on the answer, naming what would
//! decide it: two records undecided as one stay two where their faces
//! share no edge. One pass still reads ε_in as a raw distance, the C⁰-knot
//! split
//! (`work/importgate/the-c0-knot-split-reads-eps-in-raw-not-at-the-file-band.md`).
//! What interpretation moves is on the result's move ledger
//! ([`StepImport::normalizations`]), never in the body. Certification
//! of everything built runs at the run's ε like native geometry.
//!
//! # Fail loud (D4 ¶5)
//!
//! Every refusal is a typed [`StepImportError`] naming the offending
//! entity id / line: malformed syntax, dangling references,
//! unsupported entity types, units outside the subset, and geometry
//! the build cannot interpret at the file band or that does not certify. No panics; no silent guesses;
//! no lenient re-interpretation.
//!
//! # NURBS faces (M7-3)
//!
//! Both `B_SPLINE_SURFACE_WITH_KNOTS` arms import — the non-rational
//! simple record and the `RATIONAL_B_SPLINE_SURFACE` complex
//! instance. Wall–wall seams adopt through the
//! **IsoCurve rung** (the carrier bitwise-matched against the
//! adjacent walls' `boundary_iso_u` columns, certified through the
//! iso residual lane). A cap rim adopts at the `Intersection` rung
//! where the plane × NURBS certificate takes its carrier — a straight
//! rim, whose chart image on the wall is straight — and otherwise
//! through the conventional rung's Nurbs-adjacency exemption
//! (`PlacedSegment` for a line rim the certificate refuses — the
//! native loft's own description class, which is what the NURBS
//! chart's pcurve mint accepts; `RevolvedPoint` for arc rims, whose
//! degree-1 chart image the certificate's hull refuses, on rational
//! walls minting nothing — the native rational body's own state).
//! Spline sub-types the writer never emits (knots-implied
//! `QUASI_UNIFORM_CURVE` and kin) refuse typed.
//!
//! **Coverage is bounded by what the writer can emit** (#207): the
//! loft/sweep skin's chord-length fit drifts unit weights on any
//! curved-path sweep or non-uniformly spaced loft, so those bodies
//! refuse at BUILD time and no file of them exists to import. The
//! round-trippable class today is uniformly-spaced lofts with polyline
//! profiles (non-rational, full tier 3). Arc-bearing profiles export
//! and read, and their rational walls now have a volume quadrature
//! that converges through interior knots — but it is a composite under
//! a budget its caller states, so a large or strongly curved rational
//! wall can still stop short of a fine resolution. The at-rest gate below
//! decides each solid's volume SIGN and admits such a body, and the
//! import hands back the certificate the gate decided on: a caller
//! measures through it under its own predicate, and an unmet resolution
//! is a bracket, not a refusal of the file.
//!
//! # The wild (M7-4)
//!
//! The subset above is what the writer emits. What translators emit
//! is a *dialect* of it, and reading files nobody here authored is
//! the only way to learn which differences are real. `tests/wild/`
//! holds twenty-six license-verified foreign files (see the crate's
//! `NOTICE`); six widenings came out of them, none of which relaxes
//! what the reader is willing to BELIEVE:
//!
//! - **Lexical** ([`parse`]): a string literal folded across a raw
//!   newline at column 72; CRLF; comments inside entity records. A
//!   string is kept undecoded (`parse::UndecodedString`).
//! - **Units** ([`units`], [`entities`]): `CONVERSION_BASED_UNIT`
//!   resolves through the conversion expression THE FILE states —
//!   inch and degree both, never a table of what an inch is. A length or
//!   an angle is read in the units that the context of its own
//!   representation states, so the parts and the levels of an assembly
//!   may each state their own, and a mass-property unit cluster or Open
//!   CASCADE's dimensionless per-pcurve
//!   `GEOMETRIC_REPRESENTATION_CONTEXT(2)` is not consulted. A context
//!   that states no unit for what is read in it, or two, refuses. The one
//!   angle in the subset is a cone's `semi_angle`. An uncertainty is read
//!   in the unit its own record names.
//! - **Directions and vectors**: a `VECTOR` may have any positive
//!   magnitude and a `DIRECTION` need not be normalized (both are
//!   ratios per ISO 10303-42); an `AXIS2_PLACEMENT_3D` may leave its
//!   axis or reference direction unset, and the schema's own
//!   `build_axes` defaults are read rather than guessed. A frame whose
//!   stated fields are rigid within their rounding is adopted bit for
//!   bit; any other is built by `build_axes`.
//! - **Surface curves**: an edge's `SURFACE_CURVE` (or `SEAM_CURVE`, or
//!   `INTERSECTION_CURVE`) is read as the 3-D curve it states. Its
//!   pcurves are not read: the importer mints its own and certifies the
//!   3-D curve on both faces.
//! - **Assemblies**: each path of `ITEM_DEFINED_TRANSFORMATION`s from a
//!   part up to the root places one copy of the part, its solids or
//!   its wireframe's curves, by the motions
//!   composed along it. The first placement of a pair is read in the
//!   placed representation's unit and the second in its holder's. A
//!   transformation stated as an operator (which can mirror or scale) and
//!   a `MAPPED_ITEM` refuse typed, and so do a pair whose placements the
//!   two representations list the other way round and that places a part
//!   apart when it is read so ([`StepImportError::PlacementsCrossed`]) and a file whose placements ask
//!   for more copies than one import makes
//!   ([`StepImportError::AssemblySpent`]), and one that uses a part more
//!   often than it places it ([`StepImportError::UsesUnplaced`]).
//! - **What is not read is said**: a surface, a tessellated body or one more
//!   copy of a part, stated beside the shapes that are read, refuses. What
//!   is not known to make the shape returned wrong is reported ([`PassedOver`]).
//! - **Edge sense**: `EDGE_CURVE` `same_sense` `.F.` composes into the
//!   half-edge direction; no carrier is ever reversed.
//!
//! What the wild states that this reader still refuses is named at
//! the point of refusal, among them edges whose built description does
//! not certify.
//!
//! **A curved face with several bounds** is read off how each bound winds
//! its surface's axis: bounds that wind nothing nest, one outer and the
//! rest its interior rings; two that wind oppositely are the rims of a
//! seamless band, re-minted with a seam
//! ([`NormalizationKind::SeamlessPeriodicBand`]); one that winds a cone or
//! a sphere alone is the rim of a cap. Any of the three may hold interior
//! rings. On a sphere no bound is outer by the geometry, so a file may state
//! any of them outer, or none. On a spline wall the bounds are read by their
//! feet on it, and nest as any do. Bounds that name no one region refuse
//! typed, and so does one that goes all the way round a spline wall closed
//! on itself.

#![cfg_attr(not(test), deny(clippy::disallowed_methods))]
mod adopt;
mod assemble;
mod build;
mod chart;
mod classes;
// `chart`'s randomized sweep, in a module of its own so the per-file test
// gate can skip it without skipping `chart`'s deterministic rows.
#[cfg(test)]
mod chart_review_fuzz;
#[cfg(test)]
mod cr_r1_probes;
mod entities;
mod error;
mod geometry;
mod interpret;
mod knot_split;
mod normalize;
mod on_built;
mod one_record;
mod origin;
mod parse;
mod reach;
mod recognize;
mod recognize_curve;
mod signed_zero;
mod snap;
mod stand_off;
mod units;

pub use error::{
    AdoptionAttempt, AdoptionCandidate, BuildQuestion, BuiltEntity, SingularityBand,
    StepImportError,
};
pub use interpret::Reading as InterpretationReading;
pub use interpret::Refusal as InterpretationRefusal;
pub use interpret::{AgreesAt, Rest};

pub use origin::{
    CellOrigin, CellOrigins, Division, EdgeOrigin, EdgeSource, FaceOrigin, FaceSource,
    KnotDirection, KnotLine, KnotSide, SingularPoint, VertexOrigin, WholeEdge,
};

use geom_core::Tol;

/// A boundary-graph census: what a region contributes to the body.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FaceCensus {
    /// Faces.
    pub faces: usize,
    /// Edges.
    pub edges: usize,
    /// Vertices.
    pub vertices: usize,
}

impl FaceCensus {
    /// The census of no region: a ledger entry that re-mints no face,
    /// edge or vertex.
    pub const EMPTY: Self = Self {
        faces: 0,
        edges: 0,
        vertices: 0,
    };
}

/// **One materialized assembly instance** — the A7 record shape
/// (`crates/editor-core/ASSEMBLY.md`), kept so a flattened import can later
/// be re-adopted as an assembly document **without re-parsing the
/// STEP file**.
///
/// An AP214 assembly states N occurrences of M component
/// representations; import materializes each occurrence as its own
/// solid (A2 — the multi-solid body IS the evaluation product), and
/// one of these records travels with each. The association the record
/// carries is the one a body graph would rebuild:
/// `component → instances → solid indices`.
///
/// Every field names a real record in the file, or is `None` because
/// the file states no assembly. A file with no assembly vocabulary
/// still gets one record per solid — `component` is the
/// representation the solid resolved under, the placement is the
/// identity, and there is no occurrence to name — so a consumer never
/// has to ask whether the record exists.
#[derive(Clone, Debug)]
pub struct PlacedInstance {
    /// Index of this instance's solid in the shipped body, in
    /// [`topo::Body::solids`] order — the bridge from this record back
    /// to the geometry it describes.
    pub index: usize,
    /// The `MANIFOLD_SOLID_BREP` this instance is a copy of. Repeats
    /// across the records of one component's several occurrences: that
    /// repetition IS the instancing.
    pub solid: u64,
    /// The shape representation that names `solid` — the component
    /// representation of the assembly, or the representation the solid
    /// resolved under in a file that places nothing.
    pub component: u64,
    /// The `NEXT_ASSEMBLY_USAGE_OCCURRENCE` this instance is, where
    /// the file links one (through
    /// `CONTEXT_DEPENDENT_SHAPE_REPRESENTATION` and
    /// `PRODUCT_DEFINITION_SHAPE`). This is the occurrence identity a
    /// re-adoption would hang an instance node on.
    pub occurrence: Option<u64>,
    /// The `REPRESENTATION_RELATIONSHIP` complex that states this
    /// occurrence's placement.
    pub relationship: Option<u64>,
    /// The `ITEM_DEFINED_TRANSFORMATION` the placement was read from.
    pub transform: Option<u64>,
    /// **The placements of the assemblies that hold this occurrence**, the
    /// nearest first, up to the file's root: empty where nothing holds it.
    /// `occurrence` alone does not tell two instances apart where a
    /// sub-assembly occurs twice, since each copy of the sub-assembly holds
    /// the one occurrence. [`Self::copy`] is one instance's alone.
    pub within: Vec<HeldBy>,
    /// The rigid map actually applied to this copy, through
    /// [`topo::transform_rigid`]. `None` is the identity: the file
    /// stated none, or one that is the identity at ε_in, whose distance
    /// from it the ledger holds
    /// ([`NormalizationKind::PlacementSnappedToIdentity`]). The copy
    /// itself was not moved, and recording the map as applied (rather than
    /// as stated) is what makes the record re-adoptable without
    /// re-deciding anything.
    pub placement: Option<geom_core::RigidMotion<f64>>,
    /// The ε_in this copy's solid was read at, in metres: the caller's
    /// override if given, else the uncertainty the solid's own
    /// representation context declares. An assembly's parts may each
    /// declare their own.
    pub eps_in: f64,
}

impl PlacedInstance {
    /// Which copy of its solid this is.
    #[must_use]
    pub fn copy(&self) -> SolidCopy {
        SolidCopy {
            solid: self.solid,
            relationship: self.relationship,
            within: self.within.iter().map(|held| held.relationship).collect(),
        }
    }
}

/// **Which copy of a solid the file places**, in the file's own entity ids:
/// no two instances of one import have the same. It is the scope of an answer
/// of [`CellOrigins`], whose ids are of one solid's record.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SolidCopy {
    /// The `MANIFOLD_SOLID_BREP` ([`PlacedInstance::solid`]).
    pub solid: u64,
    /// The placement of the part itself ([`PlacedInstance::relationship`]).
    pub relationship: Option<u64>,
    /// The placements of the assemblies that hold it, the nearest first
    /// ([`PlacedInstance::within`]).
    pub within: Vec<u64>,
}

/// One placement of an assembly that holds an instance
/// ([`PlacedInstance::within`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct HeldBy {
    /// The `REPRESENTATION_RELATIONSHIP` complex that places the assembly
    /// in the one that holds it.
    pub relationship: u64,
    /// The `ITEM_DEFINED_TRANSFORMATION` the placement was read from.
    pub transform: u64,
    /// The `NEXT_ASSEMBLY_USAGE_OCCURRENCE` it is, where the file links
    /// one.
    pub occurrence: Option<u64>,
}

/// The analytic kinds D7 stage-1 surface recognition can promote a
/// NURBS patch to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PromotedKind {
    /// A plane.
    Plane,
    /// A cylinder.
    Cylinder,
    /// A cone.
    Cone,
    /// A sphere.
    Sphere,
    /// A ring torus.
    Torus,
}

impl core::fmt::Display for PromotedKind {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(
            match self {
                Self::Plane => geom::SurfaceKind::Plane,
                Self::Cylinder => geom::SurfaceKind::Cylinder,
                Self::Cone => geom::SurfaceKind::Cone,
                Self::Sphere => geom::SurfaceKind::Sphere,
                Self::Torus => geom::SurfaceKind::Torus,
            }
            .name(),
        )
    }
}

/// Which normalization was applied (each one a named, bounded case —
/// never an open licence to re-mint).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum NormalizationKind {
    /// A **closed face with no edges**: a whole sphere arrives as one
    /// `ADVANCED_FACE` bounded by a `VERTEX_LOOP` (Open CASCADE drops
    /// the seam and both degenerate pole edges on export). The kernel's
    /// half-edge structure cannot represent an edge-free closed face,
    /// so the locus is adopted whole and the kernel mints the boundary
    /// graph a natively revolved ball carries, 1 face / 1 edge / 2
    /// vertices: a vertex at each pole and one wrap edge between them,
    /// the surface's `u_ref` meridian, walked down and back up.
    EdgeFreeSphere,
    /// **A chart singularity in a face is a vertex of it.** A sphere's
    /// pole or a cone's apex that lies in a face's closure is a vertex
    /// of the face (DESIGN `[topology]`'s seam clause). Where no edge the
    /// file states reaches it, it is the tip of one wrap edge, which the
    /// face's loop walks out and back. A file that states the point some
    /// other way is re-minted into that form, by where the point lies
    /// ([`SingularityFound`]), read by the kernel's one reading of it
    /// (`geom_brep::chart_singularity::locate`, whose boundary placement,
    /// `place_on_boundary`, tier 3 shares; tier 3 reads the side through
    /// the face's point-in-face door, and the import's own side reading
    /// is filed to follow it,
    /// `work/importgate/import-reads-a-chart-singularitys-side-by-the-chart-walk-tier-3-is-to-leave.md`):
    /// the face's boundary and the region its sense bit names say which.
    /// The minted wrap edge is the surface's own meridian
    /// (`geom::pole_form`) at the azimuth of the face's boundary point
    /// nearest the singular point (ties going to the least turn from the
    /// surface's `u_ref`), so it meets the boundary there first, or at an
    /// azimuth clear of the face's interior rings where one of them
    /// spans that one; that
    /// edge is split there for every face sharing it. A wrap tip the
    /// file states (Open CASCADE's full cone and sphere cap) is adopted
    /// as stated, with no record. What the file leaves undecidable, or
    /// states in a way no wrap tip can be minted from, refuses typed
    /// rather than guessing: a point within the band of the boundary but
    /// neither on nor off it, a boundary carrier the crossing reads
    /// nothing of (not a line or a circle), a winding the chart inverse
    /// cannot read, a seam ending at the point on an
    /// orientation-inverted face, and a nearest boundary point that is a
    /// vertex the face's loop passes more than once, where the wrap edge
    /// would be walked out and back has no one reading.
    ChartSingularityVertex {
        /// Where the file put the point.
        found: SingularityFound,
    },
    /// A **seamless periodic band**: a cylinder, cone, sphere or torus
    /// face stated as its two full-period rim bounds with NO
    /// seam generator between them (Open CASCADE never splits a
    /// periodic face on export). The kernel's face model has one outer
    /// loop plus rings, and a ring that winds the chart's period is a
    /// loop whose chart walk does not close on its start
    /// (`topo::loop_windings`), so the band cannot adopt as stated. Re-minted as the kernel's
    /// own shape for the same locus:
    /// ONE face whose outer loop walks one rim, the minted seam
    /// generator (the surface's ruling or its meridian arc), the other
    /// rim, and the generator again reversed — the seam edge used
    /// twice, exactly what a natively revolved wall carries. Interior
    /// rings the file states stay rings of that face. The generator
    /// stands at the surface's u_ref azimuth, or, where that does not
    /// read clear of every ring, at the clearest middle of the gaps
    /// between them; rings that leave none refuse typed. Where a
    /// rim has no vertex there it is split first, and the split
    /// propagates to every face sharing that rim. The face's winding
    /// is DERIVED (each rim's chart-u direction against `same_sense`);
    /// an orientation-inverted cylinder, cone or sphere band refuses
    /// typed pre-body, and a torus band's winding × sense pair selects
    /// which of the two v-intervals between its rims the face covers.
    SeamlessPeriodicBand,
    /// **A net side the file states one point, made exactly that
    /// point** (`[import]` healing, `[extensibility]`): every control
    /// point of a side of a NURBS face's knot rectangle reads as one at
    /// the file's band, so the side is made its first control point in
    /// file order, and the kernel reads it as the chart singularity it
    /// is. One record per side; its census pair is the face's, unchanged.
    CollapsedSideMadeOne {
        /// The farthest a control point of the side moved (metres).
        moved_by: f64,
    },
    /// A **NURBS surface promoted to an analytic kind** (D7 stage 1,
    /// ruling #256): the patch's residual against the fitted analytic
    /// surface CERTIFIED at ε_in, so the face is adopted on the
    /// analytic chart — D3's exactness benefits restored to the
    /// imported body (analytic pcurve lanes, exact tier-3 volume,
    /// curved sense arms). The boundary graph is untouched: the
    /// census pair on the record is the identity map, and the
    /// geometric motion is bounded by the recorded residual (~0 for
    /// an exact emission). Reported, never silent — this is the one
    /// normalization that changes a surface's DESCRIPTION rather than
    /// its tessellation.
    SurfacePromotion {
        /// The kind that certified.
        to: PromotedKind,
        /// The certified residual sup (meters): an upper bound on the
        /// patch's worst deviation from the promoted surface over its whole
        /// domain (`geom_brep::patch_distance_sup`, every kind's one
        /// certificate).
        residual: f64,
    },
    /// **Two edges the file states on one carrier, joined** (Ev's PR
    /// 4251 ruling; `docs/DESIGN.md`, maximal edges): the file stops an
    /// edge at a vertex where nothing else meets it and the next edge
    /// runs on along the same curve, so the vertex is no cell of the
    /// solid, and the import ends with the join every finisher ends
    /// with. One record per join, keyed by the least `ADVANCED_FACE`
    /// the joined edge bounds; its census pair is the join's own
    /// region — two edges and the vertex between them, become one edge
    /// — so the records' deltas still sum to the body's totals.
    JoinedEdges,
    /// **Faces the file states on one surface, merged** (Ev's PR 7891
    /// ruling; `docs/DESIGN.md`, maximal faces): neighbouring faces the
    /// file states on one record facing one way, or on two records its
    /// band reads one plane, are one face of the solid, and the import
    /// ends with the merge, before its join. One record per merged run,
    /// keyed by the least `ADVANCED_FACE` in it; its census pair is the
    /// run's own region — its faces with the edges and vertices between
    /// them, become one face — so the records' deltas still sum to the
    /// body's totals.
    MergedFaces,
    /// **An edge carrier split at its interior C⁰ knots** (Ev's PR 5913
    /// ruling; `docs/DESIGN.md` `[topology]`): a B-spline carrier with an
    /// interior knot run of multiplicity at least its degree has no
    /// derivative there by its structure, so an edge beside a face whose own
    /// chart has such a knot is cut into its sub-arcs, a vertex at each
    /// knot. Between other faces the edge is carried on a curve built of
    /// them, which has no such knot, and is not cut. Exact: each sub-arc is a
    /// partition of the carrier's own net. One record per split edge,
    /// keyed by the least `ADVANCED_FACE` it bounds; its census pair is
    /// the edge, become `n` edges and the `n − 1` vertices between them.
    EdgeSplitAtC0Knot,
    /// **A face chart split along its interior C⁰ knots' iso lines**
    /// (the same ruling): each sub-patch is a partition of the file's
    /// net, and the iso curve between two of them is minted as the
    /// edge they share. One record per file face; its census pair is
    /// the face's boundary as the file states it (after its edges'
    /// own splits) and the faces it became with every edge and vertex
    /// they use.
    FaceSplitAtC0Knot,
    /// **An assembly's placement read as the identity** (`[import]`,
    /// `[tolerance.boundary]`): the pair of frames an
    /// `ITEM_DEFINED_TRANSFORMATION` states moves no point of the session
    /// box by a distance the file's band reads off zero, so the component
    /// takes no motion, and some point moves for it. Keyed by that
    /// record's instance id, not a face; its census pair is empty, since
    /// no face, edge or vertex changes.
    PlacementSnappedToIdentity {
        /// The `ITEM_DEFINED_TRANSFORMATION` read as the identity.
        transform: u64,
        /// The move (metres): the farthest a point of the session box
        /// stands from where the stated pair would put it, by the farther
        /// reading where two units read the pair.
        moved_by: f64,
    },
    /// **An assembly's pair of placements listed crosswise, read as its
    /// record states it** (`[import]`, `[tolerance.boundary]`): each of the
    /// two representations lists the other's placement, so the lists state
    /// the inverse motion. The file's band does not tell the two motions
    /// apart, so the import took the record's, and some point of the
    /// session box still moves by the choice. Two that the band tells apart refuse
    /// ([`StepImportError::PlacementsCrossed`]). Keyed as
    /// [`Self::PlacementSnappedToIdentity`] is, with an empty census pair;
    /// a pair may have both rows.
    PlacementReadAsStated {
        /// The `ITEM_DEFINED_TRANSFORMATION` whose pair it is.
        transform: u64,
        /// The move (metres): the farthest a point of the session box
        /// stands from where the lists' reading would put it, by the
        /// farther reading where two units read the pair.
        moved_by: f64,
    },
    /// **Two surface records of one locus, made one** (`[import]`,
    /// `crates/topo/README.md` `[topo.one-record]`): on one solid, the
    /// two are of one set, records whose faces facing one way read as one
    /// locus at the file's band, and `kept` is the earliest in the file
    /// that every face of the set's other records reads on, so `joined`'s
    /// faces take it. Keyed by the first face on `joined`; its
    /// census pair is empty, since no face, edge or vertex changes.
    OneRecord {
        /// The surface record kept (the earliest in the file that holds the
        /// set).
        kept: u64,
        /// The surface record its faces left.
        joined: u64,
        /// The move (metres): a bound on the farthest a face on `joined`
        /// lies from `kept`'s surface.
        moved_by: f64,
    },
    /// **A surface the snap catalogue moved** (`[import]`, D7 step 3): a
    /// relation the file's band reads `Zero` between it and another
    /// surface, made exact by the catalogue's construction for
    /// `relation`, its class solved jointly (`step_import`'s `snap`).
    /// Keyed by the surface record; its census pair is empty, since no
    /// face, edge or vertex changes.
    Snapped {
        /// The surface record moved (the earliest of its faces' records).
        surface: u64,
        /// The relation whose construction moved it.
        relation: SnapRelation,
        /// The move (metres): the farthest a point of its faces moves,
        /// read `Zero` at the file's band.
        moved_by: f64,
    },
    /// **A vertex the build put off its printed point** (`[import]`, D7
    /// step 2): where its description fixes it (a root of a surface around
    /// it along a carrier through it, a pole, an apex), or, where the
    /// description leaves it free along one built carrier, the foot of its
    /// printed point there; any move, read within the file's band. Keyed by
    /// the `VERTEX_POINT`; its census pair is empty, since no face, edge or
    /// vertex is added or lost.
    VertexBuilt {
        /// The move (metres): the built point's distance from the printed
        /// one.
        moved_by: f64,
    },
    /// **An edge whose built carrier is not the printed one** (`[import]`,
    /// D7 step 2): the carrier the kernel constructed from the edge's
    /// description differs from the printed carrier as a value (a datum's
    /// bits, a re-anchored line among them); a built carrier equal to the
    /// printed one is not reported. Keyed by the `EDGE_CURVE`; its census
    /// pair is empty.
    CarrierBuilt {
        /// The move (metres): a certified bound on how far any point of
        /// the printed carrier over the edge stands off the built
        /// carrier's locus, or, where that is more, a distance that a point
        /// of the built edge is proved to stand off the printed one (a bulb
        /// of the wall whose neck the printed edge cuts across). **It may be
        /// many times ε_in**: an edge's printed curve is asked to lie
        /// within ε_in of its two surfaces, and where they cross at a small
        /// angle such a curve may stand off the built one by ε_in over the
        /// angle's sine. There it bounds the distance of every point of each
        /// from the other. **It is a
        /// bound, and may be loose**: never by more than the file band's
        /// zero, or, at such an angle, than to ten times the distance it
        /// bounds. Two splines on one basis
        /// are read by their farthest pair of controls, which can stand
        /// farther apart than the curves do; a pair with another closed form
        /// at rounding; any other within an eighth of the zero of the
        /// distance it bounds, so the same locus may read as that and not as
        /// zero, and within the zero itself where an eighth would take too
        /// long.
        moved_by: f64,
    },
    /// **A NURBS carrier promoted to an analytic kind** (D7 stage 1,
    /// #327): the carrier's locus residual against the analytic curve
    /// read Zero at the file's band, and it covers that curve's arc,
    /// segment or full turn between its ends in the curve's sense
    /// ([`CurvePromotion`] is this record read off the ledger). On a
    /// solid it is evidence: each edge on it is built from its own
    /// description and the promoted curve certified on that carrier, as
    /// any printed carrier is. The promotion is the CURVE's:
    /// it is recorded unless every edge that reads the curve is carried on
    /// a spline the body holds instead (a wall's own column), each such
    /// edge reporting that through its own `CarrierBuilt`. An edge built
    /// with any analytic carrier keeps the record, and so does a curve no
    /// edge reads (a wireframe's, which hands back the promoted curve).
    /// Keyed by the curve entity, not a face; its census pair is empty,
    /// since nothing is re-tessellated.
    CurvePromoted {
        /// The kind that certified.
        kind: PromotedCurveKind,
        /// The certified residual sup (metres): the carrier's worst
        /// deviation from the promoted curve over its whole domain.
        residual: f64,
    },
}

/// **The snap catalogue's relations** (`[import]`, D7 step 3), each one
/// construction that makes a relation the file's band reads `Zero` exact:
/// with the `snap` module's docs, the one statement of the catalogue,
/// what each construction moves and what it refuses. Two records of one
/// surface, the catalogue's fourth relation, are
/// [`NormalizationKind::OneRecord`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SnapRelation {
    /// Two round surfaces on one axis: the later record moved onto the
    /// earlier one's axis.
    Coaxial,
    /// A plane and a cylinder tangent along their edge: the planes kept,
    /// the cylinder's axis translated square to itself to stand its
    /// radius from each (one plane, or two crossing); between two parallel
    /// planes, its axis between them, its radius half their spacing and
    /// its axis on the mid-plane; two planes whose parallelism the file's
    /// band does not read, the file's ambiguity.
    Tangent,
    /// A plane and a round surface whose axis runs along its normal: the
    /// later record turned about where the axis meets the plane.
    AxisNormal,
}

impl SnapRelation {
    /// The relation's name, as a refusal states it and as the Python
    /// binding's `relation` word spells it.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Coaxial => "coaxial",
            Self::Tangent => "tangent",
            Self::AxisNormal => "axis_normal",
        }
    }
}

/// Where a file put a chart singularity that is not a vertex of the
/// face holding it ([`NormalizationKind::ChartSingularityVertex`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SingularityFound {
    /// Inside the face, off its boundary: the point is minted as a
    /// vertex with one wrap edge to it, which the face's loop walks out
    /// and back (the rim-only sphere cap, a tilted cap, a cone cap
    /// bounded by its rim alone).
    Interior,
    /// Inside a boundary edge: the edge is split at the point, for
    /// every face sharing it (a meridian arc stated across the pole).
    InsideEdge,
}

/// A **reported normalization**, one row of the move ledger
/// ([`StepImport::normalizations`]): something interpretation re-minted
/// or moved beyond rounding, said as data, never silently.
///
/// **A placement read as its two directions state it is no move**, and has
/// no row: a reference that leans off square to its axis is ISO 10303-42's
/// way to state the direction square to it.
///
/// Two families share the row. A **structure normalization** (D7
/// stage-3 repair, in its letter: the face kinds) re-mints a
/// tessellation the file's locus fully explains but whose boundary
/// graph is not representable; volume and validity are exact, and what
/// changes is only how the same surface is cut into faces, edges and
/// vertices, the census pair being the mapping a reader needs to
/// reconcile the file's counts with the body's. An **interpretation
/// move** ([`NormalizationKind::OneRecord`],
/// [`NormalizationKind::PlacementSnappedToIdentity`],
/// [`NormalizationKind::PlacementReadAsStated`],
/// [`NormalizationKind::CurvePromoted`]) changes what the file's
/// statements are read as, by at most the distance it reports (a face
/// carried onto another record, a placement read as the identity, a
/// carrier promoted within its certified residual), so the body differs from the stated
/// geometry by that bound; its census pair is [`FaceCensus::EMPTY`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StructureNormalization {
    /// The `ADVANCED_FACE` entity instance the file states; where the
    /// kind names no face, the entity it does: an
    /// `ITEM_DEFINED_TRANSFORMATION`
    /// ([`NormalizationKind::PlacementSnappedToIdentity`],
    /// [`NormalizationKind::PlacementReadAsStated`]),
    /// a curve ([`NormalizationKind::CurvePromoted`]). The ledger's own row
    /// type is filed
    /// (`work/importgate/the-move-ledger-wants-its-own-row-type.md`).
    pub face: u64,
    /// What was re-minted.
    pub kind: NormalizationKind,
    /// The census the file states for that region.
    pub file_census: FaceCensus,
    /// The census as THIS mint left the region — a mint-event value,
    /// not an at-rest one: a later normalization may split an edge the
    /// region shares (a band's rim shared with a neighbouring band)
    /// and the earlier record is not revised. The records' deltas sum
    /// to the body's totals exactly; per-face at-rest counts are the
    /// body's to answer.
    pub kernel_census: FaceCensus,
}

/// The analytic kinds D7 CURVE recognition can promote a NURBS
/// carrier to (#327 stage 1; the line #388). Ellipse and helix are
/// named exclusions with a filed follow-up; such carriers stay NURBS.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum PromotedCurveKind {
    /// A circle: a closed carrier's full period, or an open carrier's
    /// arc, which its edge trims at its vertices.
    Circle,
    /// A chord segment (a certified degree-agnostic polyline leg —
    /// the carrier lies on the chord between its end control points
    /// and covers exactly that segment).
    Line,
}

impl PromotedCurveKind {
    /// The kind of the promoted carrier.
    fn carrier(self) -> geom::CurveKind {
        match self {
            Self::Circle => geom::CurveKind::Circle,
            Self::Line => geom::CurveKind::Line,
        }
    }
}

impl core::fmt::Display for PromotedCurveKind {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(self.carrier().name())
    }
}

/// A **reported curve promotion** (D7 stage 1, #327): the file stated a
/// NURBS carrier whose residual against an analytic curve CERTIFIED at
/// ε_in, so the edge adopted on the analytic carrier — D3's exactness
/// benefits restored (analytic pcurve lanes, the `MappedCurve` rungs of
/// the adoption ladder, exact re-export).
///
/// **Why this is not a [`StructureNormalization`]** (the small design
/// elaboration #327 asked for, argued): that record is FACE-keyed and
/// carries a census pair, because a structure normalization's whole
/// subject is a re-minted boundary graph — how many faces, edges and
/// vertices a region became. A curve promotion re-mints NOTHING: the
/// boundary graph is untouched, so a census pair would be the identity
/// map twice over on a quantity the record does not even name (a curve
/// has no face census), and the key is a CURVE entity, not a face. The
/// honest parallel is a separate, smaller record: entity id, kind,
/// residual. It carries no census by design, and its absence is the
/// statement that nothing was re-tessellated.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CurvePromotion {
    /// The curve entity instance the file states (the `EDGE_CURVE`'s
    /// carrier — e.g. dm1's `#684`, not the `#685` edge that uses it:
    /// one carrier may serve several edges, and the promotion is a
    /// property of the carrier). Two parts that read one curve as two
    /// kinds, each at its own ε_in, make a promotion for each kind.
    pub curve: u64,
    /// The kind that certified.
    pub kind: PromotedCurveKind,
    /// The certified residual sup (METERS): a LOCUS distance — the
    /// farthest any point of the carrier lies from the piece of the
    /// promoted curve it covers (the whole circle, an arc, a segment).
    /// Read off coefficient hulls and the controls — whole-domain, no
    /// sampling (`recognize_curve`'s module docs carry the derivation).
    pub residual: f64,
}

/// **One curve of a wireframe** ([`StepImport::Wireframe`]): a carrier
/// and the piece of it the file states.
#[derive(Clone, Debug)]
pub struct WireframeCurve {
    /// The carrier: as stated, or the analytic curve a stated spline
    /// promoted to.
    pub carrier: geom::Curve3<f64>,
    /// The parameter range of `carrier` the file's curve covers, where
    /// it is not the whole carrier: a spline promoted to a circle it
    /// covers part of (an open arc, from its seam), or to the line its
    /// chord lies on. `None` is the whole carrier — a spline's own
    /// domain, a closed circle's period, a stated `LINE` or `CIRCLE` as
    /// the file states it.
    pub span: Option<(f64, f64)>,
}

impl WireframeCurve {
    /// How many points the carrier stores, each with a weight or a knot: a
    /// spline's, and none for any other.
    pub(crate) fn stored_points(&self) -> usize {
        match &self.carrier {
            geom::Curve3::Nurbs(n) => n.weights().len(),
            geom::Curve3::Periodic(n) => n.knot_count(),
            geom::Curve3::Line(_)
            | geom::Curve3::Circle(_)
            | geom::Curve3::Ellipse(_)
            | geom::Curve3::Spiric { .. } => 0,
        }
    }

    /// Whether the curve stands at finite numbers: its cover over its span
    /// is bounded, and a whole line's is over its first unit.
    fn is_finite(&self) -> bool {
        use geom::cover::{CoverSpan, ParamWindow};
        let over = |(from, to)| {
            let window = ParamWindow::new(from, to);
            self.carrier.cover_over(window).is_ok()
        };
        match self.span {
            Some(span) => over(span),
            None => match self.carrier.cover_over(CoverSpan::Whole) {
                Ok(_) => true,
                Err(refused) => refused.unbounded_only() && over((0.0, 1.0)),
            },
        }
    }

    /// The copy of this curve that `instance` places.
    fn placed(&self, instance: &entities::Instanced) -> Result<Self, StepImportError> {
        let Some(entities::Placed {
            map: Some(motion),
            transform,
            ..
        }) = instance.placed
        else {
            return Ok(self.clone());
        };
        let moved = Self {
            carrier: topo::transform::carrier_at(&motion, &self.carrier),
            span: self.span,
        };
        if !moved.is_finite() {
            return Err(StepImportError::Structure {
                id: transform,
                what: "an assembly placement that takes a curve of the wireframe to a point \
                       that is not a finite number",
            });
        }
        Ok(moved)
    }
}

/// **One thing that a file states and the import did not read**, and why the
/// shape was returned without it. What is known to make that shape wrong
/// refuses instead.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PassedOver {
    /// The record passed over.
    pub id: u64,
    /// Its type, as the file spells it.
    pub keyword: String,
    /// The representation that holds it, for an item of one.
    pub representation: Option<u64>,
    /// Why the shape was returned without it.
    pub why: PassedOverWhy,
}

/// Why the shape was returned without a [`PassedOver`] record.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PassedOverWhy {
    /// It states over again a shape that was read, where that stands: it is
    /// made of the same records, or maps the part onto itself.
    Restated,
    /// It is a tessellation that the file links to a shape that was read.
    /// The link was read, and the triangles were not compared with it.
    Linked,
    /// It bounds no material: a curve, a point or an annotation.
    NoMaterial,
    /// The representation that holds it is of something other than the
    /// part's shape: construction geometry, a drawing, a mechanism.
    NotThePartsShape,
    /// A surface or a single face, which encloses nothing, that no
    /// representation holds.
    Unheld,
    /// The one use that an assembly makes of a part, with no placement
    /// stated: the part is returned where its own representation has it.
    StatesNoPlace,
    /// A use of a part that no shape read is known to be of, as of one whose
    /// shape is in a file of its own: the shape returned is then without
    /// that part. Where the file has the shape and says whose it is in a way
    /// that this importer does not follow, the shape returned may have fewer
    /// copies of it than the file uses.
    NoShapeRead,
    /// A use that more placements are linked to than it is uses. Each
    /// placement came back as a copy, so the shape returned has more copies
    /// of the part than the file's uses say.
    PlacedMoreOften,
    /// It is of a kind that this importer does not know, so whether the
    /// shape returned is right without it is not known either.
    Unknown,
}

/// Per-call import options (D7's ε_in override door).
#[derive(Clone, Debug, Default)]
pub struct ImportOptions {
    /// Overrides the file's declared `UNCERTAINTY_MEASURE_WITH_UNIT`
    /// as the import's input tolerance ε_in, for every part. `None`
    /// (default) reads each part at its own declaration. Must be finite and strictly positive
    /// when given ([`StepImportError::InvalidEpsOverride`]).
    pub eps_in: Option<f64>,
}

/// A successful import: what the file's shape representation supports.
///
/// The variant sizes differ by design (a whole body vs a curve list);
/// boxing the body would put an indirection in every consumer of the
/// common case for no benefit at an import-sized allocation rate.
#[allow(clippy::large_enum_variant)]
#[derive(Debug)]
pub enum StepImport {
    /// The file carried solid records: a first-class kernel body, one
    /// kernel solid per record — a `MANIFOLD_SOLID_BREP` adopts as a
    /// solid of its one shell, and a `BREP_WITH_VOIDS` as one solid of
    /// its outer shell and a shell per void. A solid is one piece of
    /// material, which is the grouping the writer states, so pieces
    /// that only touch (the kiss assembly) arrive as the separate solids
    /// they were and independent readers report.
    Solid {
        /// The adopted body — first-class: Euler-built, certified, and
        /// **tier-valid at rest, checked** (M7-7, #260 ruling (a)):
        /// `topo::validate_geometric` passed on THIS body, and on each
        /// of its solids taken alone, before it was handed out — so
        /// the promise is a measurement rather than a claim, and it is
        /// the promise a native body's caller makes with the same
        /// call. (Per solid as well as whole, because the gate's +V
        /// invariant is a flux SUM: on a multi-solid body an
        /// inside-out solid can hide behind a right-side-out one.)
        ///
        /// A body whose native twin refuses tier 3 does not arrive here
        /// at all; the gate hands back its verdicts as
        /// [`StepImportError::TierInvalid`]. Nothing imports into a
        /// state its native twin does not occupy — and nothing imports
        /// into a state the kernel will not certify.
        ///
        /// **It arrives finished** ([`topo::AtRestBody`], the scalar's
        /// one finished type): the certificate the aggregate gate's
        /// check 7 decided the +V invariant on is kept on it rather
        /// than dropped, and is of this body by construction. The
        /// import has no purpose to state, so it measures nothing: a
        /// reader that wants the imported body's volume measures through
        /// it ([`topo::AtRestBody::measure`]) under its own predicate,
        /// which reuses every round the gate ran and pays only the rest,
        /// instead of calling [`topo::mass_properties`] again.
        ///
        /// The certificate's band is `Band::linear` of the import's
        /// `tol`, and its lane the `f64` certified quadrature.
        body: topo::AtRestBody<f64>,
        /// The import's input tolerance ε_in (meters): the override if
        /// given, else the file's declared uncertainty. Each part is read
        /// at its own ([`PlacedInstance::eps_in`]); where they differ this
        /// is the coarsest.
        eps_in: f64,
        /// The structure normalizations the adoption applied, in
        /// resolution order — empty for a file whose boundary graph the
        /// kernel represents as stated (every own-corpus file).
        normalizations: Vec<StructureNormalization>,
        /// **The assembly record** ([`PlacedInstance`], A7): one entry
        /// per solid of `body`, in `body.solids()` order, saying what
        /// the file said about it — which component representation it
        /// came from, which `MANIFOLD_SOLID_BREP`, which occurrence
        /// and transform stated it, and the rigid map applied.
        ///
        /// Flattening is the correct evaluation product (A2: N placed
        /// instances ARE one non-connected body), but flattening is
        /// not forgetting: this is the structure a later
        /// import-as-assembly-document door needs, and it is cheap
        /// here and expensive to retrofit, so it is kept whether or
        /// not the file states an assembly at all.
        instances: Vec<PlacedInstance>,
        /// **What each cell of `body` is, said of the file**
        /// ([`CellOrigins`]): the entity that states it, the entities it
        /// merges or joins, the piece it is of one, or what the import made
        /// it for, under the instance of `instances` it belongs to.
        origins: CellOrigins,
        /// **The census's decisions `body`'s contact records cite**
        /// ([`topo::AtRestBody::records`]: one record per touch the at-rest
        /// census found between two of `body`'s solids, minted inside
        /// its finish and confirmed there like any other), in the order
        /// it made them ([`topo::DecisionSite::CensusAtRest`]), each a Zero
        /// of the file's values: no imported cell is a construction of a
        /// document's variables, so each is an `unproven-coincidence`
        /// finding where a document reads it (D7, D10).
        coincidences: Vec<topo::OwnRow>,
        /// What the file states beside its shape that this import did not
        /// read ([`PassedOver`]), each with why, and that is not known to make what
        /// is returned wrong; empty where it was all read. The reasons
        /// [`PassedOverWhy::NoShapeRead`], [`PassedOverWhy::PlacedMoreOften`] and
        /// [`PassedOverWhy::Unknown`] leave open whether it is right.
        passed_over: Vec<PassedOver>,
        /// **What the census found between two of `body`'s solids and did
        /// not record**, as a native `⊔` hands it back
        /// ([`topo::Censused::findings`]): two solids that overlap, or a
        /// pair it could not read, with every touch between those two.
        /// [`topo::census_finding_solids`] says which two, always two
        /// different ones here.
        /// `body` is then at [`topo::Bar::Tier3`]. Empty where every
        /// meeting of two solids is recorded.
        findings: Vec<topo::ValidationError>,
    },
    /// The file carried a `GEOMETRIC_CURVE_SET` wireframe and no
    /// solid: the reconstructed carriers, exact. **No body is
    /// claimed** — a wireframe has no faces, shells, or solids to
    /// adopt, so there is nothing a `Body` could honestly represent; a
    /// disposition, not a skip.
    Wireframe {
        /// The curve-set's curves in file order: the set once where the
        /// file's assembly places nothing, and otherwise once for each
        /// path that places it, in the paths' order, moved by the motion
        /// composed along the path. A carrier that stays as stated is
        /// exact (control points / knots / weights bitwise).
        /// D7 stage-1 CURVE recognition runs on this lane too, so a
        /// carrier that CERTIFIES is handed back as its analytic kind,
        /// with the parameter range of it the file's carrier covers
        /// ([`WireframeCurve::span`]: an open arc, a chord) and the
        /// promotion recorded in `normalizations` below
        /// ([`NormalizationKind::CurvePromoted`]). Recognition is a
        /// property of the carrier, not of what a body later does with
        /// it; a wireframe whose promotions were silent would be the one
        /// place in this crate where a description changed without being
        /// reported.
        curves: Vec<WireframeCurve>,
        /// As [`StepImport::Solid::eps_in`].
        eps_in: f64,
        /// The move ledger: the curve promotions applied to `curves`
        /// (#327), by ascending curve entity id, and the placements
        /// their frames were built from where the build moved them.
        normalizations: Vec<StructureNormalization>,
        /// As [`StepImport::Solid::passed_over`].
        passed_over: Vec<PassedOver>,
    },
}

impl StepImport {
    /// The import's input tolerance ε_in (meters) — D7's separate
    /// interpretation tolerance, carried on every result.
    pub fn eps_in(&self) -> f64 {
        match self {
            Self::Solid { eps_in, .. } | Self::Wireframe { eps_in, .. } => *eps_in,
        }
    }

    /// **The move ledger**: one record per file entity interpretation
    /// moved beyond rounding or re-minted, naming the entity, what moved
    /// and a bound in metres: every curve promotion first, by ascending
    /// curve entity id, then the rest in the order the import made them.
    /// What it leaves out is on [`StructureNormalization`].
    pub fn normalizations(&self) -> &[StructureNormalization] {
        match self {
            Self::Solid { normalizations, .. } | Self::Wireframe { normalizations, .. } => {
                normalizations
            }
        }
    }

    /// The curve promotions this import applied (#327), read off the
    /// ledger ([`NormalizationKind::CurvePromoted`]). Both lanes report:
    /// recognition fires at the sole `NurbsCurve3` construction site,
    /// which the `GEOMETRIC_CURVE_SET` lane reaches as well as the solid
    /// lane.
    pub fn curve_promotions(&self) -> Vec<CurvePromotion> {
        self.normalizations()
            .iter()
            .filter_map(|n| match n.kind {
                NormalizationKind::CurvePromoted { kind, residual } => Some(CurvePromotion {
                    curve: n.face,
                    kind,
                    residual,
                }),
                _ => None,
            })
            .collect()
    }

    /// The assembly record ([`PlacedInstance`], A7) — empty for a
    /// wireframe, which has no solid to instance.
    pub fn instances(&self) -> &[PlacedInstance] {
        match self {
            Self::Solid { instances, .. } => instances,
            Self::Wireframe { .. } => &[],
        }
    }
}

/// Imports a Part 21 exchange file (crate docs for subset and
/// pipeline).
///
/// `file` is the file's bytes, as [`std::fs::read`] gives them. They need
/// not be UTF-8.
///
/// # Errors
///
/// [`StepImportError`] — malformed syntax, dangling references,
/// entities outside the exported subset, units the subset does not
/// cover, topology that does not assemble, geometry the D7 adoption
/// ladder cannot certify, or a body the kernel's shared at-rest gate
/// refuses ([`StepImportError::TierInvalid`]). A body the gate admits
/// whose volume is wide at this ε is NOT an error: it imports, and its
/// caller measures it through `StepImport::Solid`'s `certificate`.
///
/// A file `step_export::step_string` writes from a finished body, imported
/// at the tolerance the body was built at, comes back within ε of it and
/// not record for record: two records that read one locus come back as one
/// ([`NormalizationKind::OneRecord`]), and two left undecided come back as
/// two where their faces share no edge. Three shapes of finished body are
/// known to refuse instead: faces stepped by less than ε over a rise of
/// more, where no record holds them all
/// (`work/importgate/a-kernel-built-staircase-of-sub-eps-steps-does-not-re-import.md`),
/// two faces folded a few ε past the band along a shared edge
/// (`work/importgate/an-extruded-prism-folded-just-past-the-band-does-not-re-import.md`),
/// and a ridge filleted on a nearly flat roof and ended by a plane nearly
/// along it
/// (`work/importgate/a-ridge-filleted-on-a-nearly-flat-roof-and-cut-nearly-along-itself-does-not-re-import.md`).
pub fn import_step(
    file: impl AsRef<[u8]>,
    options: &ImportOptions,
    tol: Tol,
) -> Result<StepImport, StepImportError> {
    import_bytes(file.as_ref(), options, tol)
}

/// [`import_step`], compiled once whatever its caller holds the bytes in.
fn import_bytes(
    bytes: &[u8],
    options: &ImportOptions,
    tol: Tol,
) -> Result<StepImport, StepImportError> {
    if let Some(eps) = options.eps_in
        && !(eps.is_finite() && eps > 0.0)
    {
        return Err(StepImportError::InvalidEpsOverride { value: eps });
    }
    let file = parse::parse_file(bytes)?;
    let mut model = entities::resolve(&file, options.eps_in, tol)?;
    // What the import is reported as read at, and what the assembled body's
    // refusals are worded at: the coarsest of its parts'.
    let eps_in = model.eps_in.iter().copied().fold(0.0, f64::max);
    match model.shape {
        entities::Shape::Solids(ref solids) => {
            // **Materialization** (M8 instancing). The model says what
            // to make: one entry per placed INSTANCE, each naming a
            // solid and the frame that copy sits in. N occurrences of
            // one component representation are N entries over the same
            // solid index, and each is a body of its OWN — fresh
            // topology, fresh arena keys, no structure shared between
            // copies. Nothing is shared between them because nothing is
            // shared between any two shells: each solid and each void is
            // built alone, in a body of its own, and grafted under fresh
            // keys.
            //
            // Each placement is the motion its placement pair minted
            // (`build_axes`, then `B ∘ A⁻¹` composed as motions), so it is
            // rigid by construction, and the per-solid finish below moves a
            // finished copy by it.
            //
            // The copies meet in one arena through
            // `topo::graft_disjoint_all_keyed` — the disjoint half of the
            // boolean pipeline's combine door, which transplants a
            // body's solid under a solid of its own with fresh keys in
            // deterministic slot order. Nothing is fused; the shipped
            // body is entity for entity the union of the bodies gated
            // below, not a re-derivation of them.
            let mut body = topo::Body::new();
            let mut record = Vec::with_capacity(model.instances.len());
            // The joins each solid's build ended with, reported once per
            // solid: each is built once.
            let mut normalizations = ledger(&model);
            // What the edges on each printed curve hold, which decides
            // its promotion record (below).
            let mut holders = build::CurveHolders::default();
            // Each distinct solid is built once. Where the per-solid
            // subject is owed, it is finished once, on its first placed
            // instance (so it is asked in the box where it stands), and
            // that finished copy is moved to every other instance: a
            // finished body moved by an isometry stays finished and asks
            // only the session box again.
            let mut finished: std::collections::BTreeMap<
                usize,
                (topo::AtRestBody<f64>, Option<geom_core::RigidMotion<f64>>),
            > = std::collections::BTreeMap::new();
            // What each distinct solid's cells are, by the keys of its own
            // body, which a finish and a rigid motion both keep.
            let mut cells: std::collections::BTreeMap<usize, origin::SolidOrigins> =
                std::collections::BTreeMap::new();
            let mut placed_cells = Vec::with_capacity(model.instances.len());
            for index in 0..model.instances.len() {
                let instance = &model.instances[index];
                let spec = &solids[instance.item];
                let part_eps_in = model.eps_in[instance.item];
                let file = geom_core::FileCoincidence::new(part_eps_in);
                let motion = match &instance.placed {
                    Some(entities::Placed {
                        map: Some(motion),
                        transform,
                        ..
                    }) => Some((*motion, *transform)),
                    _ => None,
                };
                // The motion from the copy first finished to this one, a
                // product of minted motions: only an overflow refuses.
                let not_finite = |transform: u64| StepImportError::Structure {
                    id: transform,
                    what: "an assembly placement whose motion from the copy first finished is \
                           not a finite number — its placements stand too far from the origin \
                           to compose",
                };
                let one =
                    match finished.get(&instance.item) {
                        Some((source, at)) => {
                            let relative = |m: &geom_core::RigidMotion<f64>| {
                                at.map_or(Ok(*m), |at| at.inverse().and_then(|i| m.compose(i)))
                            };
                            let relative = match (&motion, at) {
                                (None, None) => None,
                                (Some((m, transform)), _) => {
                                    Some(relative(m).map_err(|_| not_finite(*transform))?)
                                }
                                (None, Some(at)) => Some(at.inverse().map_err(|_| {
                                    not_finite(instance.placed.as_ref().map_or(0, |p| p.transform))
                                })?),
                            };
                            match relative {
                                None => source.clone(),
                                Some(r) => topo::FinishedBody::moved(source, &r, tol).map_err(
                                    |findings| StepImportError::TierInvalid {
                                        solid: Some(spec.id),
                                        errors: findings.into_findings(),
                                        file,
                                    },
                                )?,
                            }
                            .into_body()
                        }
                        None => {
                            // What a miss offers is said for the file, so
                            // the solids not built yet are read for theirs.
                            let built_one = assemble::build_one_solid(spec, tol, file);
                            let built_one = built_one.map_err(|refused| {
                                let later: std::collections::BTreeSet<usize> = model.instances
                                    [index + 1..]
                                    .iter()
                                    .map(|later| later.item)
                                    .filter(|s| *s != instance.item && !finished.contains_key(s))
                                    .collect();
                                let (solids, eps_in) = (&solids, &model.eps_in);
                                let shells = later.into_iter().flat_map(|s| {
                                    let shells = solids[s].voids.iter();
                                    std::iter::once(&solids[s].outer)
                                        .chain(shells)
                                        .map(move |shell| (shell, eps_in[s]))
                                });
                                build::widened(refused, shells, tol)
                            })?;
                            let assemble::Built {
                                body: built,
                                origins,
                                moves,
                                holders: held,
                            } = built_one;
                            normalizations.extend(moves);
                            holders.extend(held);
                            cells.insert(instance.item, origins);
                            let one =
                                match &motion {
                                    Some((m, transform)) => topo::transform_rigid(&built, m)
                                        .map_err(|source| StepImportError::Placement {
                                            transform: *transform,
                                            source,
                                            file,
                                        })?,
                                    None => built,
                                };
                            if topo::per_part_gate_owed(model.instances.len()) {
                                let one = gate(one, Some(spec.id), tol, file)?;
                                finished.insert(
                                    instance.item,
                                    (one.clone(), motion.as_ref().map(|(m, _)| *m)),
                                );
                                one.into_body()
                            } else {
                                one
                            }
                        }
                    };
                let keys = topo::graft_disjoint_all_keyed(&mut body, &one).map_err(|source| {
                    StepImportError::Instance {
                        solid: spec.id,
                        source: Box::new(source),
                        file,
                    }
                })?;
                placed_cells.push(cells[&instance.item].grafted(&keys));
                // The A7 record, minted where the instance is: `index`
                // is the graft order, and the graft appends one solid
                // per call, so it IS the shipped body's `solids()`
                // order (pinned by `freecad.rs`'s
                // `the_assembly_record_retains_the_occurrence_structure`
                // and `the_assembly_record_covers_a_file_that_places_nothing`).
                //
                // The holders are moved and not copied: the assembly's bound
                // (`AssemblySpent`) is sized by one copy of them.
                let instance = &mut model.instances[index];
                record.push(PlacedInstance {
                    index,
                    solid: spec.id,
                    component: instance.component,
                    occurrence: instance.placed.as_ref().and_then(|p| p.occurrence),
                    relationship: instance.placed.as_ref().map(|p| p.relationship),
                    transform: instance.placed.as_ref().map(|p| p.transform),
                    within: instance
                        .placed
                        .as_mut()
                        .map_or_else(Vec::new, |p| std::mem::take(&mut p.within)),
                    placement: motion.map(|(m, _)| m),
                    eps_in: part_eps_in,
                });
            }
            // **The shared at-rest validation gate** (M7-7, the #260
            // ruling (a) + D9 engineering convention 2). Every
            // imported solid is held to the kernel's invariants by the
            // SAME function every native door's result goes through —
            // the scalar's finish (`topo::finish`), tiers 1–3 — reached only
            // through `gate` below, which adds no opinion of its own:
            // no kind predicate selects which bodies are asked (the
            // band re-mint's backstop was that opinion, and it
            // dissolved here — bands were only special because
            // ordinary solids skipped the gate), and no verdict filter
            // decides which failures matter (an escalated verdict is a
            // refusal, not a pass: escalate-never-guess). Adoption
            // certifies each EDGE's intensional description; this
            // certifies the BODY, which is what `StepImport::Solid`
            // promises at rest.
            //
            // Asked for two subjects, and when the first is asked at
            // all is `topo::per_part_gate_owed`'s to say, with its
            // reason (one solid is one subject, not two); why it is
            // asked is `docs/DESIGN.md` import step 4. Here the per-solid
            // subject is each INSTANCE's own body, which is exactly the
            // body the materialization loop above already holds, and
            // the refusal names which `MANIFOLD_SOLID_BREP` it came
            // from; the aggregate subject is the shipped body.
            //
            // The per-solid subject is the PLACED copy (M8): the body
            // that ships is the union of exactly these. The first copy
            // of each solid is finished where it stands, and every other
            // is that finished copy moved, which carries its verdict and
            // asks the session box where the copy stands.
            //
            // **The 3′ form, recording what it decides** (D7 step 4,
            // D1 (iii)): the aggregate body is finished, then held to
            // the census against its records — the SAME gate a native
            // product's aggregate runs — through the census's recording
            // door, each solid its own group: the file's instance
            // structure is not recoverable from its solids, so a solid
            // is the unit a touch is between. A touch between two solids
            // is a row and a record citing it, confirmed on the census's
            // next pass, so an imported assembly whose parts touch
            // certifies; what it finds between two solids and does not
            // record is a finding of the result, and one inside a solid
            // is that solid's defect. The per-solid gates above stay
            // tier 3: contact is an aggregate-body fact, and the
            // aggregate census sweeps every entity of every instance.
            let (body, coincidences, findings) =
                gate3(body, tol, geom_core::FileCoincidence::new(eps_in))?;
            normalizations.retain(|n| promotion_carried(n, &holders));
            let origins = CellOrigins::of(&body, placed_cells, solids[0].id)?;
            Ok(StepImport::Solid {
                body,
                eps_in,
                normalizations,
                instances: record,
                origins,
                coincidences,
                passed_over: model.passed_over,
                findings,
            })
        }
        entities::Shape::Wireframe(ref curves) => Ok(StepImport::Wireframe {
            curves: model
                .instances
                .iter()
                .map(|instance| curves[instance.item].placed(instance))
                .collect::<Result<_, _>>()?,
            eps_in,
            normalizations: ledger(&model),
            passed_over: model.passed_over.clone(),
        }),
    }
}

/// **Whether a ledger record stands, given what the edges hold**: every
/// record but a [`NormalizationKind::CurvePromoted`] whose curve, read as
/// the record's kind, some edge holds as a spline and NO edge holds analytic — every edge on it
/// holds a spline the body built instead (a wall's column), the
/// promotion reached nothing, and each of those edges reports what it
/// holds through its own `CarrierBuilt`. "Analytic" counts any analytic
/// carrier an edge on the curve is built with (the promoted one, or one
/// the build constructed in its place, which its own `CarrierBuilt`
/// reports). A curve shared by an edge holding the spline and one
/// holding an analytic carrier keeps its record, and the first edge's
/// `CarrierBuilt` says what it holds instead. A curve no edge reads (a
/// wireframe's) keeps its record: the wireframe hands back the promoted
/// curve. Per edge, the ledger is never silent and never false.
fn promotion_carried(record: &StructureNormalization, holders: &build::CurveHolders) -> bool {
    let NormalizationKind::CurvePromoted { kind, .. } = record.kind else {
        return true;
    };
    let of = (record.face, kind.carrier());
    !holders.spline.contains(&of) || holders.analytic.contains(&of)
}

/// The move ledger as the model's resolution left it: each curve
/// promotion ([`NormalizationKind::CurvePromoted`], keyed by the carrier),
/// then the normalizations in resolution order.
fn ledger(model: &entities::Model) -> Vec<StructureNormalization> {
    model
        .curve_promotions
        .iter()
        .map(|p| StructureNormalization {
            face: p.curve,
            kind: NormalizationKind::CurvePromoted {
                kind: p.kind,
                residual: p.residual,
            },
            file_census: FaceCensus::EMPTY,
            kernel_census: FaceCensus::EMPTY,
        })
        .chain(model.normalizations.iter().copied())
        .collect()
}

/// The reader's per-solid contact with the kernel's at-rest gate: the
/// scalar's one finish ([`topo::finish`]), the same gate every door's
/// result goes through. Pass a body, get it back finished or the
/// finish's findings back whole as a typed refusal naming the subject
/// (`solid` = the file's `MANIFOLD_SOLID_BREP` asked about alone).
/// Nothing is filtered, nothing is reworded, no verdict class is
/// privileged — the whole point is that import has no validation logic
/// that could drift from the kernel's (D9 engineering convention 2). If
/// this function ever grows a condition, the gate has grown an opinion.
fn gate(
    body: topo::Body<f64>,
    solid: Option<u64>,
    tol: Tol,
    file: geom_core::FileCoincidence,
) -> Result<topo::AtRestBody<f64>, StepImportError> {
    topo::finish(topo::Built::of(body), tol).map_err(|findings| StepImportError::TierInvalid {
        solid,
        errors: findings.into_findings(),
        file,
    })
}

/// What [`gate3`] hands back: the finished body, the rows its records
/// cite, and the findings between its solids.
type Gated = (
    topo::AtRestBody<f64>,
    Vec<topo::OwnRow>,
    Vec<topo::ValidationError>,
);

/// The aggregate subject's gate: the `⊔`'s finish
/// ([`topo::finish_assembled`], each solid its own arrival), whose
/// census records the contacts it finds between the body's solids on
/// the finished body — the same gate a native `⊔` goes through. Nothing
/// is reworded, and what the census leaves is sorted by the solids it is
/// about alone ([`gate3_findings`]).
///
/// What ships is the finished body, holding its records and the
/// certificate its check 7 decided on: each solid's SIGN, certified per
/// solid and assembled over the whole face arena, one read of each
/// face, for its reader to measure through
/// ([`topo::AtRestBody::measure`]). The verdicts are the gate's,
/// verbatim.
///
/// **What the import as a whole pays is more than this gate.** Where
/// [`topo::per_part_gate_owed`] asks for it, each placed solid is gated
/// on its own first ([`gate`]), so every face of an assembly is
/// read once there and once again here: a two-instance assembly of
/// certifying solids records twice one measurement's quadrature
/// verdicts through `import_step`. Where it does not, the import pays
/// this gate only, once; the census runs twice where its solids touch:
/// the second pass confirms the records the first one's touches minted.
fn gate3(
    body: topo::Body<f64>,
    tol: Tol,
    file: geom_core::FileCoincidence,
) -> Result<Gated, StepImportError> {
    let instance: std::collections::BTreeMap<topo::SolidKey, u32> =
        body.solids().map(|(solid, _)| solid).zip(0..).collect();
    let topo::Censused {
        body: finished,
        rows,
        findings,
    } = topo::finish_assembled(topo::Assembled::of_solids(body), tol).map_err(|findings| {
        StepImportError::TierInvalid {
            solid: None,
            errors: findings.into_findings(),
            file,
        }
    })?;
    let (rows, findings) = gate3_findings(&finished, tol, &instance, rows, findings, file)?;
    Ok((finished, rows, findings))
}

/// The aggregate gate's findings over what its census decided, the
/// flush pairs between instances included: its rows, and its findings
/// where each is between two solids. One inside a solid, or that names
/// no two, is no `⊔`'s to report, and refuses.
fn gate3_findings(
    body: &topo::Body<f64>,
    tol: Tol,
    instance: &std::collections::BTreeMap<topo::SolidKey, u32>,
    mut rows: Vec<topo::OwnRow>,
    mut findings: Vec<topo::ValidationError>,
    file: geom_core::FileCoincidence,
) -> Result<(Vec<topo::OwnRow>, Vec<topo::ValidationError>), StepImportError> {
    // The flush pairs between instances are rows of their own, which no
    // record cites.
    let flush = match geom_core::Band::linear(tol) {
        Ok(band) => <f64 as topo::AtRestPolicy>::flush_at_rest(
            body,
            &|solid| instance.get(&solid).copied(),
            band,
            tol,
        ),
        Err(error) => topo::FlushAtRest {
            findings: vec![topo::ValidationError::Band { error }],
            ..topo::FlushAtRest::default()
        },
    };
    topo::with_flush_findings(&mut findings, flush.findings);
    let between_two = |finding: &topo::ValidationError| {
        topo::census_finding_solids(body, finding).is_some_and(|(x, y)| x != y)
    };
    if findings.iter().all(between_two) {
        rows.extend(flush.rows);
        Ok((rows, findings))
    } else {
        Err(StepImportError::TierInvalid {
            solid: None,
            errors: findings,
            file,
        })
    }
}

/// **The aggregate gate holds each pair's finding once.** A unit cube
/// and one stacked on it a gap inside the band above, two instances: the
/// caps read one carrier in band, and each pair of side walls lies on one
/// plane facing the same way with its boundaries a band apart, so where
/// they meet does not read. The census's aligned face-pair arm and the
/// flush door both read each wall pair, by one reading, and the gate
/// names it once. Red if the gate adds the flush door's finding
/// beside the census's own.
#[cfg(test)]
#[allow(clippy::expect_used, clippy::panic)]
mod gate3_rows {
    use super::*;
    use topo::test_support::prism_z;

    #[test]
    fn a_pair_both_doors_name_is_one_finding_of_the_gate() {
        let tol = Tol::witness();
        let band = geom_core::Band::linear(tol).expect("the witness band");
        let gap = (band.zero() * band.escalate()).sqrt();
        let square = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)];
        let mut body = prism_z::<f64>(&square, 0.0, 1.0, tol).body;
        topo::graft_disjoint(
            &mut body,
            &prism_z::<f64>(&square, 1.0 + gap, 2.0 + gap, tol).body,
        )
        .expect("the cube grafts above the other");
        let file = geom_core::FileCoincidence::new(tol.eps());
        let (_, _, errors) = gate3(body, tol, file).expect("findings between two solids");
        let pairs: Vec<[topo::FaceKey; 2]> = errors
            .iter()
            .filter_map(|e| match *e {
                topo::ValidationError::CensusUndecidable {
                    a: topo::EntityId::Face(a),
                    b: topo::EntityId::Face(b),
                    ..
                } => Some([a.min(b), a.max(b)]),
                _ => None,
            })
            .collect();
        let mut once = pairs.clone();
        once.sort();
        once.dedup();
        assert_eq!(
            once.len(),
            5,
            "the caps' pair and the four walls' are each named: {errors:?}"
        );
        assert_eq!(
            pairs.len(),
            once.len(),
            "each pair is one finding: {errors:?}"
        );
    }

    /// A finding is the result's where it is between two solids, and refuses
    /// where it is inside one or names no two, beside one between two all
    /// the same.
    #[test]
    fn a_finding_inside_one_solid_or_of_no_two_refuses() {
        let tol = Tol::witness();
        let square = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)];
        let mut body = prism_z::<f64>(&square, 0.0, 1.0, tol).body;
        let [a, b, ..] = body.vertices().map(|(v, _)| v).collect::<Vec<_>>()[..] else {
            panic!("a cube's corners")
        };
        topo::graft_disjoint(&mut body, &prism_z::<f64>(&square, 2.0, 3.0, tol).body)
            .expect("the cube grafts above the other");
        let far = body.vertices().last().expect("the other's corners").0;
        let touch = |a, b| topo::ValidationError::UnrecordedContact {
            contact: topo::CensusContact::VertexVertex { a, b },
            witness: String::new(),
            margin: None,
        };
        let instance = body.solids().map(|(solid, _)| solid).zip(0..).collect();
        let gated = |findings| {
            let file = geom_core::FileCoincidence::new(tol.eps());
            gate3_findings(&body, tol, &instance, Vec::new(), findings, file)
        };
        let (_, reported) = gated(vec![touch(a, far)]).expect("a finding between two solids");
        assert_eq!(reported.len(), 1);
        let of_no_two = || topo::ValidationError::CensusLaneUnsupported {
            subject: topo::CensusSubject::Entity(topo::EntityId::Vertex(a)),
        };
        assert_eq!(topo::census_finding_solids(&body, &of_no_two()), None);
        for findings in [
            vec![touch(a, b)],
            vec![touch(a, far), touch(a, b)],
            vec![of_no_two()],
            vec![touch(a, far), of_no_two()],
        ] {
            let refused = gated(findings).expect_err("a finding not between two solids");
            assert!(
                matches!(refused, StepImportError::TierInvalid { solid: None, .. }),
                "{refused}"
            );
        }
    }

    /// The flush door's own rows and findings are the gate's too: two cubes,
    /// one on the other, have four pairs of walls on one plane, each a row,
    /// and a gap in the band between them leaves each pair a finding.
    #[test]
    fn what_the_flush_door_reads_is_the_gates() {
        let tol = Tol::witness();
        let band = geom_core::Band::linear(tol).expect("the witness band");
        let gap = (band.zero() * band.escalate()).sqrt();
        let square = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)];
        for (gap, rows, findings) in [(0.0, 4, 0), (gap, 0, 4)] {
            let mut body = prism_z::<f64>(&square, 0.0, 1.0, tol).body;
            topo::graft_disjoint(
                &mut body,
                &prism_z::<f64>(&square, 1.0 + gap, 2.0, tol).body,
            )
            .expect("the cube grafts above the other");
            let instance = body.solids().map(|(solid, _)| solid).zip(0..).collect();
            let file = geom_core::FileCoincidence::new(tol.eps());
            let read = gate3_findings(&body, tol, &instance, Vec::new(), Vec::new(), file)
                .expect("each is between the two");
            assert_eq!((read.0.len(), read.1.len()), (rows, findings), "{read:?}");
        }
    }
}

#[cfg(test)]
mod promotion_ledger_rows {
    use super::*;

    /// **The promotion record per what each edge holds**: a curve whose
    /// every edge holds a wall's spline loses its `CurvePromoted` record;
    /// one shared by an edge holding the spline and an edge holding the
    /// analytic curve keeps it (the second edge's carrier IS the
    /// promotion, and nothing else would report it); one only analytic
    /// edges hold keeps it; and every other record stands.
    #[test]
    fn a_promotion_stands_where_an_edge_carries_it() {
        let record = |face, kind| StructureNormalization {
            face,
            kind,
            file_census: FaceCensus::EMPTY,
            kernel_census: FaceCensus::EMPTY,
        };
        let read_as = |face, kind| {
            let residual = 0.0;
            record(face, NormalizationKind::CurvePromoted { kind, residual })
        };
        let promoted = |face| read_as(face, PromotedCurveKind::Circle);
        let (circle, line) = (geom::CurveKind::Circle, geom::CurveKind::Line);
        let holders = build::CurveHolders {
            spline: [(1, circle), (2, circle), (5, line)].into(),
            analytic: [(2, circle), (3, circle), (5, circle)].into(),
        };
        assert!(
            !promotion_carried(&promoted(1), &holders),
            "spline only: dropped"
        );
        assert!(promotion_carried(&promoted(2), &holders), "shared: kept");
        assert!(
            promotion_carried(&promoted(3), &holders),
            "analytic only: kept"
        );
        assert!(
            promotion_carried(&promoted(4), &holders),
            "no edge read: kept"
        );
        assert!(
            promotion_carried(&promoted(5), &holders)
                && !promotion_carried(&read_as(5, PromotedCurveKind::Line), &holders),
            "read as two kinds: each by the edges that read it so"
        );
        assert!(
            promotion_carried(
                &record(1, NormalizationKind::CarrierBuilt { moved_by: 0.0 }),
                &holders
            ),
            "an edge's own record stands"
        );
    }
}
