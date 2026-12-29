//! Eager per-op name-table emission (N4; spec D4): mechanical, linear
//! passes over each op's output, driven ONLY by kernel birth data and
//! mint-time wiring facts (`Extruded`/`Revolved` maps, `SplitNaming`,
//! `BooleanNaming`, D5 provenance) plus combinatorial adjacency
//! between EMITTED anchors — never geometric matching. Where geometry
//! must discriminate (N2 fragment qualifiers), it enters as margined
//! predicate VERDICTS through `k_stats` ([`super::discriminate`]).
//!
//! Every emitter finishes with the TOTALITY check: every live
//! boundary entity of every output body must be named (a gap is a
//! typed [`NamingError`], surfacing kernel-emission holes loudly),
//! and injectivity is enforced by [`NameTable`] at insertion.

use crate::say;
use crate::sentence;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use geom_core::{BandError, Indeterminate};
use topo::{
    Body, EdgeKey, FaceKey, HalfEdgeKey, LoopKey, SettleError, SplitLineageCycle, VertexKey,
};

use super::role::{EntityKind, StableName};
use super::table::{EntityKey, EntityRef, Fate, NameTable, SeatingRefusal};
use crate::node::RecipeNodeId;

/// Typed failure of name emission (spec D4's loud assertions, as
/// in-band errors — this crate has no panic paths).
///
/// **Six kinds of thing live here, and the reader is told which.**
///
/// 1. An emission BUG — a mint-time fact inconsistent with the result
///    body. [`Self::Duplicate`], [`Self::EntityNamed`],
///    [`Self::KindMismatch`], [`Self::ShortTie`], [`Self::Unnamed`],
///    [`Self::MissingUpstream`], [`Self::Emission`],
///    [`Self::SplitLineage`], [`Self::Settle`].
/// 2. An honest in-band escalation: [`Self::Escalated`], and
///    [`Self::HoldingsUnread`] and [`Self::LostRegionsUnread`] where a
///    reading in band is what left them unread.
/// 3. An ambient tolerance no discriminator can be built from:
///    [`Self::Band`], whose own doc draws the line the category below
///    stands on — *nothing about the result body is wrong here*.
/// 4. A MISSING RULE: [`Self::UnsupportedSeamVertex`],
///    [`Self::UnsupportedCrossingSenses`], [`Self::UnsupportedSeamSides`],
///    [`Self::UnsupportedJoin`], [`Self::UnsupportedUnionName`],
///    [`Self::HoldingsUnread`] and [`Self::LostRegionsUnread`] for any
///    other reason,
///    [`Self::SeamVertexPartners`], [`Self::SharedRim`],
///    [`Self::ChordOffRim`], [`Self::MemberEdgeTied`] and
///    [`Self::CarrierUnplaced`], reached from recipes nothing is wrong
///    with,
///    where the emitter has no rule for a construction the recipe
///    produced. They read as a missing rule and not as a bug report,
///    because telling an author to file a kernel bug over their own
///    legal document fails in the expensive direction. A variant that
///    several constructions reach carries a shape naming which.
/// 5. A PRECISION LIMIT the model controls: [`Self::WayInZeroBand`],
///    [`Self::BandVerdictsDisagree`] and
///    [`Self::PartnerUnread`], a verdict the tolerance band cannot give
///    on a sound result. Each ends in the model's lever alone.
/// 6. An INPUT past the width a name or a record numbers it within:
///    [`Self::PastWidth`], a count the document sets ([`narrow`]).
///
/// **Three of the six categories are readable off the opening
/// words.** Three framings are written once each —
/// [`EMISSION_FRAMING`], [`UNRULED_FRAMING`] and [`LIMIT_FRAMING`] —
/// and each opens every refusal of its category. Categories 2, 3 and 6
/// speak a sentence of their own for each variant, and borrow no
/// framing. So a reader tells a kernel bug from a MISSING RULE from a
/// precision limit from everything else by the clause a refusal opens
/// with: the first clause of this type's `Display`, which the
/// node-level refusal (`NodeErrorKind::Naming`) renders after its own
/// `name emission failed: `.
///
/// What is machine-checked, measured rather than asserted — by adding
/// a probe variant and watching what each guard did.
/// `display_tests`' `every_variant_names_its_subject` maps every
/// variant to its framing through an exhaustive match, so a new variant
/// must CHOOSE a category to compile, and asserts each sample OPENS
/// with that framing and does not speak the other's. Its coverage
/// check compares sampled indices against `0..rows.len()`, which
/// catches a row deleted from the middle and **stays green for a
/// variant appended past the end** — measured. `crates/editor-core/tests/display_contract.rs`'s
/// `NAMING_ERROR` census closes exactly that: the `f6_variants!` ident
/// list writes the wildcard-free `match` AND the roster, so the probe
/// stops that file compiling, the only fix is to add the ident, adding
/// the ident adds it to the roster, and the set difference then reds
/// until it has a rendered case. No step of that chain is green —
/// measured too.
#[derive(Debug, Clone)]
pub enum NamingError {
    /// A would-be duplicate name outside the tie path (the
    /// no-silent-aliasing guarantee N1 rests on).
    Duplicate {
        /// The colliding name.
        name: Box<StableName>,
    },
    /// A row seated on an entity that already holds a name
    /// ([`super::table::EntityNamed`]).
    EntityNamed {
        /// The name the row was to be seated under.
        name: Box<StableName>,
        /// The name the entity already holds.
        held: Box<StableName>,
    },
    /// A row seated on an entity of another kind than its name's
    /// ([`super::table::KindMismatch`]).
    KindMismatch {
        /// The name the row was to be seated under.
        name: Box<StableName>,
        /// The offered entity's kind.
        found: EntityKind,
    },
    /// A tie seated with fewer than two distinct candidates
    /// ([`super::table::ShortTie`]).
    ShortTie {
        /// The name the tie was to be seated under.
        name: Box<StableName>,
        /// How many distinct entities it was offered: 0 or 1.
        candidates: usize,
    },
    /// A live boundary entity the emission failed to cover — a
    /// kernel-emission gap surfaced (spec D4: never guessed around).
    Unnamed {
        /// The uncovered entity's kind.
        kind: EntityKind,
        /// The output-body index it lives in.
        body: u32,
    },
    /// An upstream input's name table lacks an entity the emission
    /// needed (wiring bug: upstream tables are total by this same
    /// machinery).
    MissingUpstream {
        /// The upstream node whose table missed.
        node: RecipeNodeId,
    },
    /// A count or position the document sets that does not fit the
    /// `u32` a name or a record numbers it by ([`narrow`]): an input
    /// past `u32::MAX`, not a kernel bug.
    PastWidth {
        /// What it numbers.
        what: Numbered,
        /// The count or position.
        index: usize,
    },
    /// A mint-time emission fact was inconsistent with the result
    /// body (kernel bug, loudly).
    Emission {
        /// What was inconsistent.
        what: &'static str,
    },
    /// An edge's split lineage cycles, as `topo::Body::split_root`
    /// refuses it where an emitter chases through it — the same category of kernel bug as
    /// [`Self::Emission`], carrying the one thing the repair needs
    /// that a sentence cannot supply: WHICH edge.
    ///
    /// **Unguardable from this crate, and the reason is WRITER
    /// ACCESS.** A lineage chase advances only on
    /// `Body::edge_provenance`, which is `pub(crate)` to `topo`: `Body::split_edge` records the parent on
    /// a child it has just minted, so a chain is strictly decreasing in
    /// age in the arena that wrote it; a graft forwards it injectively
    /// (each source key to its own result key, live or dead on
    /// arrival), which maps an acyclic chain to an acyclic one. No
    /// caller can close it.
    SplitLineage(SplitLineageCycle),
    /// A Boolean's naming rows settle a result vertex on no live cell
    /// (`topo::BooleanNaming::settler`) — the same category of kernel
    /// bug as [`Self::Emission`], carrying the vertex the chase was asked
    /// about and how it failed.
    Settle(SettleError),
    /// A boolean's or union's seam VERTEX left half-decided by the
    /// edges around it: the incident edges' parents fit none of the
    /// shapes the vertex pass names, and nothing else (an operand
    /// vertex, a contact row) names it. Which shape it met is
    /// [`SeamVertexShape`].
    ///
    /// **Not an emission inconsistency**, and the test is the same one
    /// [`Self::Band`] applies: nothing about the result body is wrong
    /// here. A declared union reached it — a member stacked on a face
    /// that a second declared contact had merged put such a vertex on
    /// the merged wall — and what such an author needs is that the
    /// emitter has no rule for this shape, not an instruction to file a
    /// kernel bug. Maximal edges join that witness's vertex away, and no
    /// document reaches it now; nothing proves the other shapes
    /// unreachable, so they take the same ending.
    ///
    /// Carries the vertex — a key in the RESULT body — which is the one
    /// thing a sentence cannot supply and where a rule would apply.
    UnsupportedSeamVertex {
        /// The result-body vertex whose parentage is not determined.
        vertex: VertexKey,
        /// The shape its edges met.
        shape: SeamVertexShape,
    },
    /// A seam vertex whose boolean contact records pair it with SEVERAL
    /// differently named vertices of the other operand.
    ///
    /// The seam-vertex pass names a vertex with no seam structure of its
    /// own by its contact-record partner. One partner — or several rows
    /// naming the same one — decides it. Several distinct partners do
    /// not, and no rule chooses among them, so the pass refuses rather
    /// than take whichever row the reduction happened to write first.
    /// A sibling word of [`Self::UnsupportedSeamVertex`]: the same vertex
    /// pass, a different structure to read (the contact rows, not the
    /// incident edge roles).
    SeamVertexPartners {
        /// The result-body vertex.
        vertex: VertexKey,
        /// The distinct upstream names the contact rows pair it with,
        /// in name order.
        candidates: Vec<StableName>,
    },
    /// Two faces a boolean's seam-chord derivation believes meet along
    /// ONE edge of an operand body do not.
    ///
    /// **Not an emission inconsistency, and the premise is what makes
    /// that true.** This caller did not build the body it is asking
    /// about: it descends two result faces to operand faces and GUESSES
    /// that the pair carries the chord's rim. Zero shared edges is an
    /// ordinary property of a sound body (most face pairs of any body
    /// share none) and two is an ordinary property of a fragmented one,
    /// so neither answer says the body is corrupt — what they refute is
    /// the guess, which a declared union invalidates the moment a later
    /// member splits a merged face.
    ///
    /// **The walk does not classify**, because it cannot see the
    /// premise: a caller whose body was minted alongside the bundle it
    /// names from (`emit_sweep`'s cap rims) draws the opposite
    /// conclusion from the same answer. The walk (`rim_between`, in this
    /// module) therefore returns a `Rim` and each caller says what it
    /// means. That does not make a wrong classification impossible —
    /// `Emission` takes a `&'static str` and anyone may write one; what
    /// it removes is inheriting one by saying nothing.
    ///
    /// A sibling word of [`Self::UnsupportedSeamVertex`] rather than one
    /// generalised over [`super::table::EntityKey`]: the two name DIFFERENT
    /// structures to go and read — face adjacency in an operand body
    /// here, a vertex's incident edge ROLES there — and their subjects
    /// differ in arity as well as kind, so one word for the class would
    /// hide which structure the missing rule is about.
    ///
    /// The two ways the rim fails to be unique are ONE fact with a
    /// typed discriminant ([`RimShare`]) rather than two words. What
    /// makes that hold is that the classification lives at the CALLER:
    /// this variant is constructed at two sites, both of them arms of
    /// `emit_topo`'s one chord derivation and so both under ONE premise,
    /// and under one premise the question asked ("is the rim unique"),
    /// the subject (this face pair of this operand) and the author's
    /// move are the same whichever way the answer went. A `&'static str` here would be [`Self::Emission`]
    /// one level down.
    SharedRim {
        /// The node whose body was walked — an OPERAND of the boolean,
        /// not its result, so two bare face keys would name nothing a
        /// caller could resolve. [`Self::MissingUpstream`] carries the
        /// same locator for the same reason.
        node: RecipeNodeId,
        /// One face of the pair whose rim was asked for.
        face: FaceKey,
        /// The other — `ShellError::WallClearance`'s spelling for the
        /// same shape, a refusal about a PAIR of faces of one body.
        other: FaceKey,
        /// What the walk found instead of one edge.
        found: RimShare,
    },
    /// A boolean's chord between two faces of one operand, merged or not,
    /// that lies off the one rim each pair of them shares, where one face
    /// of that operand is on both sides: two pieces of it meet along the
    /// chord. Pieces of one face the output stage's merge left apart (a
    /// group it skipped, `topo`'s `finish_output`) meet so in a correct
    /// result, and no rule names a chord within one operand face.
    ChordOffRim {
        /// The result-body edge.
        edge: EdgeKey,
        /// The operand node whose face the chord lies within.
        node: RecipeNodeId,
        /// That face, in the operand's body.
        face: FaceKey,
    },
    /// A **point the flush reading cannot place along a curved edge**:
    /// whether edge `edge` holds a point is read at the point's
    /// parameter on the edge's certified carrier (`names/README.md`,
    /// "Flush edges"), and a carrier of this kind (a spline) gives no
    /// parameter for a point. Answering "not on it" would drop the edge
    /// from the reading, so it refuses.
    CarrierUnplaced {
        /// The edge, in the body the reading placed the point against.
        edge: EdgeKey,
        /// Its carrier's kind.
        carrier: geom::CurveKind,
    },
    /// A **crossing at a vertex whose partner the boolean read nothing
    /// of** ([`topo::UnreadPartner`]): the vertex sits in one pair with
    /// a vertex of the other operand, and some edge of it reads within
    /// the band of the partner's faces at the point, so the cone the
    /// boolean reads the edges through classes none of them, and the
    /// crossing's senses cannot be read. The boolean builds such a result
    /// soundly; the band gives no verdict there, so it is a precision
    /// limit, whose lever is moving the edge clear of the faces.
    PartnerUnread {
        /// The result-body vertex.
        vertex: VertexKey,
        /// The partner, `unread.partner`: the other operand's vertex, in
        /// that operand's clone keys. A field of its own so the sentence
        /// renders it as one.
        partner: VertexKey,
        /// The boolean's record: the operand vertex whose edges went
        /// unclassed, the partner it met and why that read nothing.
        unread: topo::UnreadPartner,
    },
    /// A union's member edge read where ONE edge is needed, where a tie
    /// stands: the member's own table ties the edge's name (or the
    /// least row on its line) to several edges.
    ///
    /// The union needs one edge to place a finished vertex or edge on
    /// it and to read its two faces (`Flush`); a tie offers several
    /// edges and no rule picks one. Nothing about the result body is wrong, so this
    /// is a missing rule and not an [`Self::Emission`].
    MemberEdgeTied {
        /// The member whose edge it is.
        member: crate::VarId,
        /// The edge, as the member's own table names it.
        edge: Box<StableName>,
    },
    /// A boolean's face, or a region one of its steps discarded, whose
    /// member faces the kernel could not read (`topo::Held::Refused`):
    /// a face is named for exactly the member faces whose area it holds
    /// (`names/README.md`, N2), so with that unread no name is minted.
    HoldingsUnread {
        /// The finished face, a key of the boolean's body; `None` for a
        /// discarded region, which a `Borders` qualifier reads.
        face: Option<FaceKey>,
        /// The kernel's reason.
        refusal: topo::HeldRefusal,
    },
    /// Whether two regions a boolean lost from one face touch, which the
    /// kernel could not read (`topo::region_meeting`) and which decides the walls
    /// a piece of the face borders (`names/README.md`, N2: `Borders`). An
    /// unread touch that decides no wall refuses nothing.
    LostRegionsUnread(topo::OverlapRefusal),
    /// A boolean crossing whose senses no rule reads: the edge piece
    /// classes at the vertex fit no one sense per edge name
    /// ([`CrossingSensesShape`]). The boolean's classes are its own
    /// record and a sound result can hold them; what is missing is a rule
    /// reading a vertex that holds several keys, or two tied edges, at
    /// once.
    UnsupportedCrossingSenses {
        /// The result-body vertex.
        vertex: VertexKey,
        /// What the classes there read.
        shape: CrossingSensesShape,
    },
    /// An edge named from the faces beside it, whose faces fit no shape
    /// a seam rule reads ([`SeamSidesShape`]): a wrap edge `Incidence`
    /// reads beside one face, a name that spells two seams, a zipped
    /// seam within one operand, a union seam inside one parent.
    UnsupportedSeamSides {
        /// The result-body edge.
        edge: EdgeKey,
        /// What its faces are.
        shape: SeamSidesShape,
    },
    /// An edge a closing join made whose cover no rule reads
    /// ([`JoinShape`]): a join over pieces that are not all images of
    /// input cells, or a seam beside a merged face the split has no
    /// rule for.
    UnsupportedJoin {
        /// The joined edge, in the door's result body.
        edge: EdgeKey,
        /// What the cover holds.
        shape: JoinShape,
    },
    /// A name a union publishes that its member-keying cannot spell
    /// ([`UnionNameShape`]): the collapse from fold space to member
    /// space does not keep name order or lines apart, and a citation
    /// can reach several parents. The members and the fold are sound.
    UnsupportedUnionName {
        /// The name as the union held it where the shape was met: the
        /// fold row the collapse was rewriting for
        /// [`UnionNameShape::JunctionLinesCollide`], the member-keyed
        /// name being published for the other.
        name: Box<StableName>,
        /// What the name met.
        shape: UnionNameShape,
    },
    /// Which way edge `edge` runs along another's carrier decided ZERO:
    /// the two readings compared lie within a zero band of each other. A
    /// certified edge spans at least the escalate band, K zero bands, so
    /// at a small ambiguity factor K the comparison can fall in the zero
    /// band ([`WayShape`] says which comparison). The lever is K.
    WayInZeroBand {
        /// The edge read along the other's carrier, in the body it was
        /// read from.
        edge: EdgeKey,
        /// Which comparison decided zero.
        shape: WayShape,
    },
    /// Two band verdicts about one vertex, made over different lengths,
    /// disagree ([`DisagreeShape`]): edges flush only within the band
    /// read as on one another by one decision and off by the other. The
    /// lever is the geometry.
    BandVerdictsDisagree {
        /// The result-body vertex where they disagree.
        vertex: VertexKey,
        /// Which two verdicts.
        shape: DisagreeShape,
    },
    /// The N2 classification band could not be built from the ambient
    /// tolerance, so no discriminator below it can be decided.
    ///
    /// The condition is [`Band::linear`](geom_core::Band::linear)'s
    /// `# Errors`, and the constructor's own diagnostic rides along: it
    /// is no emission inconsistency, and nothing about the result body
    /// is wrong here.
    Band(BandError),
    /// An N2 discriminator margin escalated in-band (typed, never a
    /// silent pick — spec D3).
    Escalated {
        /// The escalation, unaltered: the discriminator's name is the
        /// one its funnel recorded ([`Indeterminate::predicate`]).
        source: Indeterminate,
    },
}

/// **The one sentence every emission-bug refusal opens with**, written
/// once, and true of each of them: every category-1 variant of
/// [`NamingError`] reports an invariant the emitter relies on — its own
/// injectivity and totality, an upstream table's totality, a mint-time
/// fact's consistency with the body, an acyclic lineage — found broken.
/// Each speaks it followed by what it caught —
/// [`NamingError::Duplicate`] the name minted twice,
/// [`NamingError::EntityNamed`] the entity offered a second name, or
/// offered twice,
/// [`NamingError::KindMismatch`] the name seated on another kind,
/// [`NamingError::ShortTie`] the tie offered short,
/// [`NamingError::Unnamed`] the entity left uncovered,
/// [`NamingError::MissingUpstream`] the upstream table that missed,
/// [`NamingError::Emission`] a fact, [`NamingError::SplitLineage`] the
/// record it caught, [`NamingError::Settle`] the vertex — and a
/// reworded copy would let refusals of one category read as several.
const EMISSION_FRAMING: &str =
    "name emission found a kernel bug — an invariant it relies on does not hold";

/// **The one sentence every missing-rule refusal opens with**, written
/// once, and deliberately NOT a reworded copy of [`EMISSION_FRAMING`]:
/// the two say opposite things about whose fault the failure is, and an
/// author who reads the wrong one goes and files a kernel bug against a
/// recipe that is fine.
const UNRULED_FRAMING: &str =
    "no naming rule covers this construction; the recipe and its result are sound";

/// The way round a cut that keeps a point or an edge where its tool's own
/// parts meet ([`SeamVertexShape::FusedToolPoint`],
/// [`SeamSidesShape::FusedToolEdge`]): a union names it.
const FUSED_TOOL_LEVER: &str = "unite the tool's parts first, and cut with the union";

/// **The one sentence every precision-limit refusal opens with**: the
/// result may be sound, and the band the tolerance gives could not
/// decide what its name rests on. Neither a bug report nor a missing
/// rule, so a reworded copy of either would send the reader the wrong
/// way. Each such refusal ends in its own lever alone
/// ([`geom_core::lever_recourse`]).
const LIMIT_FRAMING: &str = "naming reached a precision limit of the tolerance band";

/// Declares a refusal's shape enum from one table: each shape, its doc
/// and the clause its refusal renders, so the enum's `ALL` holds every
/// shape by construction and no shape is added without its sentence.
macro_rules! shapes {
    (
        $(#[$doc:meta])*
        $name:ident {
            $($(#[$vdoc:meta])* $variant:ident => $text:expr,)*
        }
    ) => {
        $(#[$doc])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        pub enum $name {
            $($(#[$vdoc])* $variant,)*
        }

        impl $name {
            /// Every shape, once.
            pub const ALL: &[Self] = &[$(Self::$variant),*];
        }

        impl core::fmt::Display for $name {
            fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
                f.write_str(match self {
                    $(Self::$variant => $text,)*
                })
            }
        }
    };
}

shapes! {
    /// Which shape a seam vertex's incident edges met
    /// ([`NamingError::UnsupportedSeamVertex`]).
    SeamVertexShape {
        /// A seam between two faces of one operand along none of its edges
        /// that the boolean classified there: it lies along the other
        /// operand's edge that filled the gap, and has no A and B side to
        /// cross.
        OneOperandSeam => "lies on a seam between two faces of one operand, which has no side of \
                           each operand to cross",
        /// A point where parts of a cut's tool meet: the cut fused them,
        /// and nothing says how a line of the point runs there. The fusing
        /// made the point, or an edge through it that is neither the
        /// tool's nor a seam between two of the parts.
        FusedToolPoint => "stands where parts of the cutting tool meet",
        /// One edge line meeting several faces across it and no seam.
        /// With planar faces a result reaches this only where parts of an
        /// operand touch along the line; curved faces are outside that
        /// argument.
        LineAcrossSeveralFaces => "lies on one edge line meeting several faces across it and no \
                                   seam",
        /// Any other parentage: one operand's edge with no single face
        /// of the other across it, its mirror, or several edges of each.
        NoEdgePair => "meets edges whose parents fit no shape a naming rule reads, so its \
                       parentage is half-decided",
    }
}

shapes! {
    /// What a crossing's piece classes read
    /// ([`NamingError::UnsupportedCrossingSenses`]).
    CrossingSensesShape {
        /// One side of a crossed edge holds pieces on both sides of the
        /// other operand: a vertex holding several keys classes one
        /// edge's pieces against two wedges.
        PiecesBothSides => "holds, on one side of a crossed edge, pieces on both sides of the \
                            other operand",
        /// Edges sharing one name read different senses: two tied edges
        /// at one vertex.
        NameReadsTwoSenses => "holds edges of one name that read different senses",
    }
}

shapes! {
    /// What the faces beside an edge named from them are
    /// ([`NamingError::UnsupportedSeamSides`]).
    SeamSidesShape {
        /// Not two faces: `Incidence` holds a wrap edge's one face once,
        /// and a wrap edge pierced at a point and joined back after the
        /// boolean is one way in.
        NotTwoFaces => "does not lie between two faces as the result's incidence reads it, and a \
                        seam is named from two",
        /// Its seam name is spelled alike by a seam between faces of one
        /// operand and one between faces of both: tied names can do that.
        NameSpellsTwoSeams => "takes a seam name that also spells a seam between faces of a \
                               different number of operands",
        /// A seam the join zipped between faces of one operand, not both
        /// merged: along an operand rim beside one merged face.
        WithinOneOperand => "is a zipped seam between faces of one operand that are not both \
                             merged",
        /// An edge that a cut made as it fused its tool: a join ran an
        /// edge of one part and a seam between two parts together, and it
        /// is told as neither.
        FusedToolEdge => "runs where parts of the cutting tool meet",
        /// A union seam whose two faces hold exactly the same member
        /// faces (N2): one parent the fold holds as two faces meeting
        /// along an edge off every member edge, which no rule names.
        InsideOneParent => "is a union seam whose two faces hold the same member faces",
    }
}

shapes! {
    /// What a joined edge's cover holds ([`NamingError::UnsupportedJoin`]).
    JoinShape {
        /// A door joined an edge it minted outright (an end arc, a mitre,
        /// a slit, a remnant), which is the image of no input edge.
        Outright => "takes an edge its door minted outright, which no input cell reads",
    }
}

shapes! {
    /// What a name a union publishes met
    /// ([`NamingError::UnsupportedUnionName`]).
    UnionNameShape {
        /// It cites member faces several parents hold (a tied member
        /// face is keyed to each candidate's parent too).
        SeveralParents => "cites faces of several parents, so it names no one face",
        /// Two lines of a seam junction, met at different steps, collapse
        /// to one member-space line.
        JunctionLinesCollide => "is a seam junction two of whose lines collapse to one \
                                 member-space line",
    }
}

shapes! {
    /// Which way-along comparison decided zero
    /// ([`NamingError::WayInZeroBand`]).
    WayShape {
        /// On another edge's carrier, read at three stations: the two
        /// stretches compared, a quarter of the edge's length apart, span
        /// at least K/4 zero bands, so at K ≤ 4 they can decide zero.
        Carrier => "lies on another edge's carrier and runs neither way along it, the stretches \
                    compared a quarter of its length apart falling in the zero band",
        /// On another segment's line: each end may lie up to a zero band
        /// off the line, so a certified segment's projection can.
        Line => "lies on another segment's line and runs neither way along it, its projection on \
                 the line falling in the zero band",
    }
}

shapes! {
    /// Which two band verdicts disagree at a vertex
    /// ([`NamingError::BandVerdictsDisagree`]).
    DisagreeShape {
        /// The cover read the members over the joined edge's length; the
        /// vertex is placed over each member's.
        VertexOffJoinedSet => "is a vertex of a joined edge and lies on none of the operand \
                               edges its set holds",
        /// Two independent pairwise judgements of edges flush only within
        /// the band.
        FlushSensesDisagree => "is where two edges flush on one line, of union members or of \
                                a boolean's operands, disagree on its sense",
        /// A piece shorter than the band puts both its neighbours'
        /// classes at one point.
        PiecesAtOneVertex => "holds two pieces of one member line, each classified there",
        /// The cover's verdict and an end point's are two band decisions.
        JoinedEdgeOffMembers => "is on a union's joined edge that lies on none of the member \
                                 edges it is named for",
    }
}

impl DisagreeShape {
    /// The geometry move that takes this shape's two verdicts out of the
    /// band, about the entities its sentence names.
    const fn lever(self) -> &'static str {
        match self {
            Self::VertexOffJoinedSet => concat!(
                geom_core::coincidence_move_arm!(),
                " so the vertex lies clearly on or clearly off each edge of the set"
            ),
            Self::FlushSensesDisagree => concat!(
                geom_core::coincidence_move_arm!(),
                " so the edges on one line at the vertex are clearly flush or clearly apart"
            ),
            Self::PiecesAtOneVertex => concat!(
                geom_core::coincidence_move_arm!(),
                " so each piece of the member line at the vertex is longer than the band"
            ),
            Self::JoinedEdgeOffMembers => concat!(
                geom_core::coincidence_move_arm!(),
                " so the joined edge at the vertex lies clearly on or clearly off each member \
                 edge it is named for"
            ),
        }
    }
}

/// The lever of [`NamingError::WayInZeroBand`]: a larger ambiguity
/// factor K widens the escalate band against the zero band, so a
/// certified edge spans more zero bands.
const AMBIGUITY_FACTOR_LEVER: &str = "raise the tolerance's ambiguity factor K";

/// The lever of [`NamingError::PartnerUnread`].
const PARTNER_UNREAD_LEVER: &str = concat!(
    geom_core::coincidence_move_arm!(),
    " so each edge at the vertex lies clearly on or off the other operand's faces"
);

/// What a shared-rim derivation found instead of the one edge it asked
/// for — the fact a free-text sentence would have hidden.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RimShare {
    /// The two faces are not adjacent at all.
    NotAdjacent,
    /// They meet along more than one edge, so no single edge is the rim.
    Several,
}

impl core::fmt::Display for RimShare {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::NotAdjacent => write!(f, "no edge"),
            Self::Several => write!(f, "more than one edge"),
        }
    }
}

// #380: the refusal must NAME its subject. Every variant above is
// diagnosed precisely at the emitter — which name collided, which
// entity went uncovered, which upstream table missed, which
// consistency fact broke — and until this impl existed all of that
// died at the `EvalError::Naming` boundary, whose `Display` said only
// "name emission failed". Callers (Python's typed exception text
// included) had to BISECT scenes to relocate a wall the emitter had
// already located. Unlike the kernel-refusal payloads that ride the
// op variants unaltered (`NodeErrorKind`'s Display note, D2), this is
// editor-core's OWN error: rendering it IS the op's vocabulary, and
// there is no other path by which it reaches a human.
//
// It is raised only inside evaluation and memoized with the node's
// refusal, so it holds ids: each node and each name's minting node is
// said by the speaker of the frame that hands the refusal out.
impl crate::spoken::Say for NamingError {
    #[allow(clippy::too_many_lines)] // one arm per variant, each short
    fn say(&self, f: &mut crate::Sentence, by: crate::spoken::Speaker<'_>) -> core::fmt::Result {
        match self {
            // The role path rides along here, alone among the crate's
            // name renderings: a duplicate mint is a kernel bug report,
            // and its reader replays the mint from the path's structure,
            // spelled as the document file spells it.
            Self::Duplicate { name } => say!(
                f,
                format_args!("{EMISSION_FRAMING}: "),
                by.here().name(name),
                format_args!(
                    " (role path {}) was minted twice — names alias silently only over the \
                     kernel's dead body",
                    spelled_path(&name.path)
                )
            ),
            // A held name that IS the offered one is a list that
            // offered one entity twice, and says so.
            Self::EntityNamed { name, held } if name == held => say!(
                f,
                format_args!("{EMISSION_FRAMING}: "),
                by.here().name(name),
                format_args!(
                    " was offered the same {} twice — a name's \
                 candidates are distinct entities",
                    name.kind.noun()
                )
            ),
            Self::EntityNamed { name, held } => say!(
                f,
                format_args!("{EMISSION_FRAMING}: "),
                by.here().name(name),
                sentence!(
                    format_args!(
                        " was seated on {} {} that ",
                        name.kind.article(),
                        name.kind.noun()
                    ),
                    by.here().name(held),
                    " already names — an \
                 entity holds one name"
                )
            ),
            Self::KindMismatch { name, found } => say!(
                f,
                format_args!("{EMISSION_FRAMING}: "),
                by.here().name(name),
                format_args!(
                    " names {} {} and was seated on {} {} — a \
                 name denotes only entities of its own kind",
                    name.kind.article(),
                    name.kind.noun(),
                    found.article(),
                    found.noun()
                )
            ),
            Self::ShortTie { name, candidates } => say!(
                f,
                format_args!("{EMISSION_FRAMING}: "),
                by.here().name(name),
                format_args!(
                    " was offered as a tie of {} and refused — a tie names \
                 two or more entities",
                    match candidates {
                        0 => "no candidates",
                        1 => "one candidate",
                        _ => "too few candidates",
                    }
                )
            ),
            Self::Unnamed { kind, body } => write!(
                f,
                "{EMISSION_FRAMING}: a live {} of output body {body} was left unnamed",
                kind.noun()
            ),
            Self::MissingUpstream { node } => say!(
                f,
                format_args!("{EMISSION_FRAMING}: the name table of upstream "),
                by.node(*node),
                " lacks an entity the \
                 emission needed"
            ),
            Self::PastWidth { what, index } => write!(
                f,
                "{} {index} does not fit the u32 a name or record numbers it by. {}",
                what.noun(),
                crate::sentence::Recourse(what.recourse())
            ),
            Self::Emission { what } => write!(f, "{EMISSION_FRAMING}: {what}"),
            // The category IS an emission inconsistency, so the framing
            // is the same one; what the caught record adds is the locator.
            Self::SplitLineage(cycle) => write!(f, "{EMISSION_FRAMING}: {cycle}"),
            Self::Settle(e) => write!(f, "{EMISSION_FRAMING}: {e}"),
            // The framing is the missing-rule one, not the emission
            // one: what this refusal reports is the absence of a rule,
            // and the vertex is where a rule would be applied.
            Self::UnsupportedSeamVertex { vertex, shape } => {
                write!(f, "{UNRULED_FRAMING}: seam vertex {vertex} {shape}")
            }
            Self::UnsupportedCrossingSenses { vertex, shape } => write!(
                f,
                "{UNRULED_FRAMING}: crossing vertex {vertex} {shape}, so no rule reads its \
                 sense"
            ),
            Self::UnsupportedSeamSides { edge, shape } => {
                write!(f, "{UNRULED_FRAMING}: edge {edge} {shape}")
            }
            Self::UnsupportedJoin { edge, shape } => {
                write!(f, "{UNRULED_FRAMING}: joined edge {edge} {shape}")
            }
            Self::UnsupportedUnionName { name, shape } => {
                say!(
                    f,
                    format_args!("{UNRULED_FRAMING}: union name "),
                    by.here().name(name),
                    format_args!(" {shape}")
                )
            }
            Self::WayInZeroBand { edge, shape } => {
                write!(f, "{LIMIT_FRAMING}: edge {edge} {shape}")
            }
            Self::BandVerdictsDisagree { vertex, shape } => {
                write!(f, "{LIMIT_FRAMING}: vertex {vertex} {shape}")
            }
            // The node rides in the sentence, not only in the payload:
            // the two keys are an OPERAND body's, so a reader handed
            // them without it has nothing to resolve them against.
            Self::SharedRim {
                node,
                face,
                other,
                found,
            } => say!(
                f,
                format_args!("{UNRULED_FRAMING}: faces {face} and {other} of operand "),
                by.node(*node),
                format_args!(
                    "'s body \
                 share {found} where a seam chord's rim, derived from adjacency alone, needs \
                 exactly one"
                )
            ),
            Self::ChordOffRim { edge, node, face } => say!(
                f,
                format_args!(
                    "{UNRULED_FRAMING}: seam chord {edge} lies between two pieces of face {face} \
                 of operand "
                ),
                by.node(*node),
                "'s body, off every rim the faces beside it share, and no rule \
                 names a chord within one operand face"
            ),
            Self::SeamVertexPartners { vertex, candidates } => say!(
                f,
                format_args!(
                    "{UNRULED_FRAMING}: seam vertex {vertex} coincides, in the boolean's \
                     contact records, with {} differently named vertices of the other operand (",
                    candidates.len()
                ),
                crate::Sentence::joined(
                    candidates
                        .iter()
                        .map(|name| crate::sentence!(by.here().name(name))),
                    "; "
                ),
                "), and no rule chooses which one names it"
            ),
            Self::CarrierUnplaced { edge, carrier } => write!(
                f,
                "{UNRULED_FRAMING}: edge {edge} runs on a {} carrier, which gives no \
                 parameter for a point, so whether the edge holds a point it is read against \
                 cannot be said",
                carrier.name()
            ),
            Self::PartnerUnread {
                vertex,
                partner,
                unread,
            } => write!(
                f,
                "{LIMIT_FRAMING}: operand {}'s vertex {vertex} meets the other operand's \
                 vertex {partner}, and some edge of it reads within the tolerance of the \
                 partner's faces, so no edge there is classed and the crossing has no senses to \
                 name it by",
                match unread.operand {
                    topo::Operand::A => "A",
                    topo::Operand::B => "B",
                },
            ),
            Self::MemberEdgeTied { member, edge } => say!(
                f,
                format_args!("{UNRULED_FRAMING}: member "),
                by.read(*member),
                "'s edge (",
                by.here().name(edge),
                ") is read where one edge is needed, \
                 to place a vertex on it or read its faces, but the member ties that name to \
                 several edges"
            ),
            Self::HoldingsUnread { face, refusal } => {
                let held = match face {
                    Some(_) => "a face of the boolean",
                    None => "a region the boolean discarded",
                };
                // reads-at: build — the reading is the Boolean's, at the build that names it
                let build = geom_brep::recourse::Reading::Build;
                match refusal.in_band().and_then(|read| read.undecided(build)) {
                    Some(undecided) => write!(
                        f,
                        "{held} is named for the member faces that it meets in area, and \
                         {undecided}"
                    ),
                    None => write!(
                        f,
                        "{UNRULED_FRAMING}: which member faces {held} holds area of could not be \
                         read ({})",
                        held_refusal_text(refusal)
                    ),
                }
            }
            Self::LostRegionsUnread(refusal) => {
                // reads-at: build — the regions are the Boolean's, read at the build that names it
                let build = geom_brep::recourse::Reading::Build;
                match refusal.undecided(build) {
                    Some(undecided) => write!(
                        f,
                        "a piece of a face is named by whether two discarded regions beside it \
                         touch, and {undecided}"
                    ),
                    None => write!(
                        f,
                        "{UNRULED_FRAMING}: whether two regions the boolean discarded from one face \
                         touch could not be read, and it decides which walls a piece of the face is \
                         named by ({})",
                        // reads-at: build — the regions are the Boolean's, read at the build that names it
                        refusal.render(geom_brep::recourse::Reading::Build)
                    ),
                }
            }
            Self::Band(error) => write!(
                f,
                "the naming band could not be built from the ambient tolerance, so no \
                 name can be decided: {error}"
            ),
            Self::Escalated { source } => {
                let what = crate::decision::subject(source);
                write!(
                    f,
                    "{}",
                    source.undecided(
                        format_args!("{what}, which a name rests on,"),
                        crate::decision::ending(source.predicate, source)
                    )
                )
            }
        }?;
        match self.ending() {
            Some(ending) => write!(f, ". {ending}"),
            None => Ok(()),
        }
    }
}

/// **Whose a naming refusal's failure is**: the kernel's, or a missing
/// rule's. Each category opens with its own framing and ends with its
/// own ending.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Category {
    /// An invariant the emitter relies on was found broken.
    Emission,
    /// A well-formed recipe reached a construction no rule names.
    Unruled,
    /// A verdict the band cannot give on a result that may be sound;
    /// each variant names its own lever ([`NamingError::lever`]).
    Limit,
}

/// A role path as a bug report reads it: its serialized spelling with
/// each object's braces written as parentheses and its quotes dropped,
/// `[(Cap: End)]` (the binding refuses a brace).
fn spelled_path(path: &super::role::RolePath) -> String {
    serde_json::to_string(path).map_or_else(
        |_| "that does not serialize".to_owned(),
        |json| {
            json.chars()
                .filter(|c| *c != '"')
                .map(|c| match c {
                    '{' => "(".to_owned(),
                    '}' => ")".to_owned(),
                    ':' => ": ".to_owned(),
                    ',' => ", ".to_owned(),
                    c => c.to_string(),
                })
                .collect()
        },
    )
}

impl Category {
    /// The sentence a refusal of this category opens with: each arm's
    /// `Display` writes it by hand, and the framing test holds the two
    /// equal.
    #[cfg(test)]
    pub(crate) fn framing(self) -> &'static str {
        match self {
            Self::Emission => EMISSION_FRAMING,
            Self::Unruled => UNRULED_FRAMING,
            Self::Limit => LIMIT_FRAMING,
        }
    }
}

impl NamingError {
    /// An undecided read of the naming layer's, as its refusal.
    pub(crate) fn escalated(e: geom_core::decision::Escalation<crate::names::NameRead>) -> Self {
        Self::Escalated { source: e.erased() }
    }

    /// **The one place a variant's category is written down**, and it is
    /// a match, so a variant added without choosing one does not
    /// compile. `None` is a variant that speaks its own sentence and
    /// states its own recourse (the band, an escalation).
    pub(crate) fn category(&self) -> Option<Category> {
        match self {
            Self::Duplicate { .. }
            | Self::EntityNamed { .. }
            | Self::KindMismatch { .. }
            | Self::ShortTie { .. }
            | Self::Unnamed { .. }
            | Self::MissingUpstream { .. }
            | Self::Emission { .. }
            | Self::SplitLineage(_)
            | Self::Settle(_) => Some(Category::Emission),
            Self::UnsupportedSeamVertex { .. }
            | Self::SeamVertexPartners { .. }
            | Self::SharedRim { .. }
            | Self::ChordOffRim { .. }
            | Self::CarrierUnplaced { .. }
            | Self::MemberEdgeTied { .. }
            | Self::UnsupportedCrossingSenses { .. }
            | Self::UnsupportedSeamSides { .. }
            | Self::UnsupportedJoin { .. }
            | Self::UnsupportedUnionName { .. } => Some(Category::Unruled),
            Self::LostRegionsUnread(refusal) => (!refusal.in_band()).then_some(Category::Unruled),
            Self::HoldingsUnread { refusal, .. } => {
                refusal.in_band().is_none().then_some(Category::Unruled)
            }
            Self::WayInZeroBand { .. }
            | Self::BandVerdictsDisagree { .. }
            | Self::PartnerUnread { .. } => Some(Category::Limit),
            Self::Band(_) | Self::Escalated { .. } | Self::PastWidth { .. } => None,
        }
    }

    /// The sentence a refusal ends with, by its category: the defect
    /// report, the not-yet ending, or a precision limit's own lever
    /// alone ([`geom_core::lever_recourse`]). `None` where the variant
    /// states its own.
    pub(crate) fn ending(&self) -> Option<String> {
        Some(match self.category()? {
            Category::Emission => geom_core::KERNEL_DEFECT_ENDING.to_owned(),
            Category::Unruled => match self {
                Self::UnsupportedSeamVertex {
                    shape: SeamVertexShape::FusedToolPoint,
                    ..
                }
                | Self::UnsupportedSeamSides {
                    shape: SeamSidesShape::FusedToolEdge,
                    ..
                } => geom_core::lever_recourse(FUSED_TOOL_LEVER, None),
                _ => geom_core::NOT_YET_ENDING.to_owned(),
            },
            Category::Limit => geom_core::lever_recourse(self.lever(), None),
        })
    }

    /// The model's lever for a precision-limit variant.
    fn lever(&self) -> &'static str {
        match self {
            Self::WayInZeroBand { .. } => AMBIGUITY_FACTOR_LEVER,
            Self::BandVerdictsDisagree { shape, .. } => shape.lever(),
            Self::PartnerUnread { .. } => PARTNER_UNREAD_LEVER,
            other => unreachable!(
                "{other:?} has no lever: `NamingError::category` puts exactly the three \
                 precision-limit variants in `Category::Limit`, and only those ask for one"
            ),
        }
    }
}

/// **What a boolean's face, or a region a step discarded, holds**, as
/// the naming reads it: the member faces, or the kernel's refusal as
/// [`NamingError::HoldingsUnread`] (`face` the finished face, `None` for
/// a discarded region). `None` where the kernel published no holdings
/// for it, which each caller rules out by its door's own guarantee.
pub(crate) fn read_held(
    held: Option<&topo::Held>,
    face: Option<FaceKey>,
) -> Result<Option<&BTreeSet<topo::MemberFace>>, NamingError> {
    match held {
        Some(topo::Held::Faces(fs)) => Ok(Some(fs)),
        Some(topo::Held::Refused(refusal)) => Err(NamingError::HoldingsUnread {
            face,
            refusal: refusal.clone(),
        }),
        None => Ok(None),
    }
}

/// The member faces that the region discard row `row` lost held.
///
/// # Errors
///
/// As [`read_held`].
pub(crate) fn lost_held(
    holdings: &topo::Holdings,
    row: usize,
) -> Result<&BTreeSet<topo::MemberFace>, NamingError> {
    Ok(read_held(holdings.lost(row), None)?.unwrap_or_else(|| {
        unreachable!(
            "discard row {row} has no holdings: a boolean's door reads one for every row of its \
             naming's discards (`topo::BooleanBody::holdings`, `topo::NaryStep::holdings`)"
        )
    }))
}

/// The kernel's reason a face's holdings went unread, in words.
pub(crate) fn held_refusal_text(refusal: &topo::HeldRefusal) -> String {
    match refusal {
        topo::HeldRefusal::Overlap { refusal, .. }
        | topo::HeldRefusal::Accumulation { refusal, .. } => {
            format!(
                "whether it meets a face it may hold in area: {}",
                // reads-at: build — a held refusal is the Boolean's, read at the build that held it
                refusal.render(geom_brep::recourse::Reading::Build)
            )
        }
        topo::HeldRefusal::UncutRemainder { .. } => {
            "a face the boolean kept only in part lost outside its kept faces a region no step \
             cut, so which of its member faces that region held is not read"
                .to_owned()
        }
        topo::HeldRefusal::NotUnder { .. } => {
            "the boolean's records say it holds a face lying on another surface, or apart from \
             it, which is a kernel defect"
                .to_owned()
        }
        topo::HeldRefusal::CarrierUnread { .. } => {
            "whether a face the boolean's records say it holds lies on its surface could not \
             be decided"
                .to_owned()
        }
    }
}

/// The refusal where no document is at hand: each node by its tag.
impl core::fmt::Display for NamingError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        crate::spoken::display_said(self, crate::spoken::Speaker::TAG, f)
    }
}

// `Band::linear(tol)?` rather than a closure at the band door: one
// total conversion, so there is no site at which the caught
// `BandError` could be dropped again.
impl From<BandError> for NamingError {
    fn from(e: BandError) -> Self {
        Self::Band(e)
    }
}

// `body.split_root(..)?` rather than a closure at the chase site: a
// `map_err` closure is one keystroke from `map_err(|_| ..)`, and the
// `EdgeKey` this carries is the only locator a cycling lineage has.
impl From<SplitLineageCycle> for NamingError {
    fn from(e: SplitLineageCycle) -> Self {
        Self::SplitLineage(e)
    }
}

impl From<SettleError> for NamingError {
    fn from(e: SettleError) -> Self {
        Self::Settle(e)
    }
}

impl From<SeatingRefusal> for NamingError {
    fn from(e: SeatingRefusal) -> Self {
        match e {
            SeatingRefusal::Duplicate(d) => Self::Duplicate { name: d.name },
            SeatingRefusal::EntityNamed(n) => Self::EntityNamed {
                name: n.name,
                held: n.held,
            },
            SeatingRefusal::KindMismatch(k) => Self::KindMismatch {
                name: k.name,
                found: k.found,
            },
            SeatingRefusal::ShortTie(t) => Self::ShortTie {
                name: t.name,
                candidates: t.candidates,
            },
        }
    }
}

/// A name at `node` with a single role segment.
pub(crate) fn name1(kind: EntityKind, node: RecipeNodeId, seg: super::role::RoleSeg) -> StableName {
    StableName {
        kind,
        node,
        path: vec![seg],
    }
}

/// An entity in output body `body`.
pub(crate) fn ent(body: u32, key: EntityKey) -> EntityRef {
    EntityRef { body, key }
}

/// The empty table (nodes with no output bodies: profile, measure,
/// assertion, empty boolean).
pub(crate) fn empty() -> Arc<NameTable> {
    Arc::new(NameTable::new())
}

/// **What a `u32` the document's own counts set numbers** — a
/// [`NamingError::PastWidth`]'s subject, with the noun it is said by and
/// the edit that brings it back within the width.
///
/// **Not carried to the façade's curated list, by decision**
/// (`scripts/payload-rung-sweep.py` names this rung, and its disposition
/// table cites this paragraph). A Rust caller matches it through
/// `editor_core::names`; a Python caller reads `past_width` and the
/// sentence, which says what the count numbers and its recourse. The
/// falsifier is a Python caller that must branch on which count ran past
/// the width rather than read it off the sentence; when the façade
/// carries it, delete this paragraph and the disposition row.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Numbered {
    /// An output-body index of a multi-body value, as an
    /// [`EntityRef::body`] holds it; a pattern's count sets it.
    OutputBody,
    /// A position among an n-ary operation's inputs, as a record
    /// ([`topo::Backing::Carried`]), a judged pair or a fold step cites
    /// it; a spelled list or a family sets it.
    InputPosition,
    /// A coincidence row of an operation's table, as a
    /// [`topo::Backing::Decided`] cites it; the members a fold runs over
    /// set it.
    Row,
    /// A program loop's coordinate; the loops a profile draws set it.
    Loop,
}

impl Numbered {
    fn noun(self) -> &'static str {
        match self {
            Self::OutputBody => "output body",
            Self::InputPosition => "input",
            Self::Row => "coincidence row",
            Self::Loop => "loop",
        }
    }

    fn recourse(self) -> &'static str {
        match self {
            Self::OutputBody => "make the value in parts of fewer bodies each",
            Self::InputPosition | Self::Row => {
                "join the inputs in nested operations of fewer inputs each"
            }
            Self::Loop => "draw the loops in several profiles of fewer loops each",
        }
    }
}

/// **A count or position the document sets, as the `u32` a name or a
/// record numbers it by** ([`Numbered`] says which). Nothing bounds what
/// a document writes, so past the width is the input's refusal
/// ([`NamingError::PastWidth`]), never a number narrowed onto another's.
pub(crate) fn narrow(index: usize, what: Numbered) -> Result<u32, NamingError> {
    u32::try_from(index).map_err(|_| NamingError::PastWidth { what, index })
}

/// **A count or index of what one body holds, narrowed to the `u32`
/// the name vocabulary and the table store.** A saturating or
/// truncating cast would hand two different values one stored number,
/// so a name or row would silently alias another. Every caller's `n`
/// is bounded below `u32::MAX` by what it counts — distinct entities of
/// one kind in one body, which a `topo` arena (a `SlotMap`, refusing
/// its `u32::MAX`-th slot) caps, or the few pieces a door builds — and
/// `what` names that subject and its bound, so past it is a kernel bug
/// and panics with both.
#[track_caller]
pub(crate) fn to_u32(n: usize, what: &'static str) -> u32 {
    let Ok(narrow) = u32::try_from(n) else {
        unreachable!("{what}: {n} does not fit the u32 a name stores")
    };
    narrow
}

/// **A family, named** (D10 `[repetition]`): every name of each
/// member's table wrapped `Member { at, of }`, its rows at the member's
/// own output body, the members in index order. The wrapping is
/// uniform: it wraps every name of a member, body rows included, so a
/// name of one member is the same selector on every member but its
/// `at`. A member with no body (`None` in `bodies`, a boolean's empty
/// result) names nothing and keeps its place.
pub(crate) fn name_family<T: geom_core::Real>(
    node: RecipeNodeId,
    members: &[(super::role::MemberAt, &NameTable)],
    bodies: &[Option<&Body<T>>],
) -> Result<Arc<NameTable>, NamingError> {
    let mut t = NameTable::new();
    for (at_body, (at, member)) in members.iter().enumerate() {
        member_rows(
            &mut t,
            node,
            at,
            member,
            narrow(at_body, Numbered::OutputBody)?,
        )?;
    }
    let mut finishing = Vec::with_capacity(bodies.len());
    for (i, body) in bodies.iter().enumerate() {
        if let Some(body) = body {
            finishing.push((*body, narrow(i, Numbered::OutputBody)?));
        }
    }
    finish_each(t, &finishing).map(Arc::new)
}

/// **One member of a family, named alone** (D10 `[repetition]`): its
/// rows exactly as [`name_family`] writes them, `Member { at, of }`
/// over the member's own names, its body at output 0 — what a read of
/// that one member holds (`xs[i]`, a selection of it), without naming
/// every other member.
///
/// # Errors
///
/// As [`name_family`].
pub(crate) fn name_member<T: geom_core::Real>(
    node: RecipeNodeId,
    at: &super::role::MemberAt,
    own: &NameTable,
    body: Option<&Body<T>>,
) -> Result<Arc<NameTable>, NamingError> {
    let mut t = NameTable::new();
    member_rows(&mut t, node, at, own, 0)?;
    if let Some(body) = body {
        t = finish(t, body, 0)?;
    }
    Ok(Arc::new(t))
}

/// The rows of one member `at` of the family `node`: each name of its
/// own table `member` wrapped `Member { at, of }`, its body at `body`.
fn member_rows(
    t: &mut NameTable,
    node: RecipeNodeId,
    at: &super::role::MemberAt,
    member: &NameTable,
    body: u32,
) -> Result<(), NamingError> {
    // A member's table read WHOLE seals here, as one read an entity
    // at a time seals in `upstream_name`.
    member.seal_order();
    let place = |e: &EntityRef| -> EntityRef {
        if e.body != 0 {
            unreachable!(
                "family {node:?}: the member at body {body} names its body {}; {OWN_BODIES}, and \
                 a member is one body",
                e.body
            )
        }
        ent(body, e.key)
    };
    let wrap = |name: &super::role::NameRef| StableName {
        kind: name.kind,
        node,
        path: vec![super::role::RoleSeg::Member {
            at: at.clone(),
            of: name.clone(),
        }],
    };
    t.carry_left(
        member,
        |n| super::role::NameRef::new(wrap(n)),
        |e| Fate::Here(place(e)),
    );
    for (name, entry) in member.iter_refs() {
        let wrapped = wrap(name);
        match entry {
            super::table::Entry::Unique(e) => t.insert(wrapped, place(e))?,
            super::table::Entry::Tied(es) => {
                t.insert_tied(wrapped, es.iter().map(place).collect())?;
            }
        }
    }
    Ok(())
}

/// **A copy, named** (D10 `[placement.placement]`): a placement's or
/// an instance's copy keeps every name of its source, so a placement
/// adds no name segment. The copy's own body row is minted here, at the
/// copying node, since the copy is that node's output; a family's rows,
/// body rows included, pass through whole.
///
/// Keys hold verbatim, because a copy is its source's body under its
/// frame. `bare` is whose names they are, where they are a placed part's.
pub(crate) fn name_copy<T: geom_core::Real>(
    node: RecipeNodeId,
    source: &NameTable,
    bare: Option<super::Bare>,
    placed: &[&Body<T>],
) -> Result<Arc<NameTable>, NamingError> {
    source.seal_order();
    let one = placed.len() == 1;
    let mut t = NameTable::made_from(source, bare, super::role::NameRef::clone, |e| {
        Fate::Here(*e)
    });
    if one {
        t.insert(
            name1(EntityKind::Body, node, super::role::RoleSeg::OutputBody),
            ent(0, EntityKey::Body),
        )?;
    }
    for (name, entry) in source.iter_refs() {
        if one && name.kind == EntityKind::Body {
            continue;
        }
        match entry {
            super::table::Entry::Unique(e) => t.insert((**name).clone(), *e)?,
            super::table::Entry::Tied(es) => t.insert_tied((**name).clone(), es.clone())?,
        }
    }
    for (ix, body) in placed.iter().enumerate() {
        let ix = narrow(ix, Numbered::OutputBody)?;
        t = finish(t, body, ix)?;
    }
    Ok(Arc::new(t))
}

/// **One member of a `⊔`, as [`name_assemble`] names it**: its read,
/// its table, and the graft bridge of each of its bodies, `None` at a
/// place that is ∅.
pub(crate) type AssembledMember = (crate::VarId, Arc<NameTable>, Vec<Option<topo::GraftKeys>>);

/// **A `⊔`'s one body, named** (D10 `[operations.operators]`): every
/// name of each member, keyed by the member's read where `keyed`
/// ([`super::role::RoleSeg::From`], as a union keys its members), and
/// for a cut `⊔`'s pieces as their tables spell it
/// ([`super::cut_piece_view`]),
/// re-keyed onto the grafted body through that member's graft bridges
/// (`members[m].2[i]` is the bridge of the member's body `i`, `None`
/// where that place is ∅ and its table names nothing). The body row is
/// the node's own; a member's body rows have nothing left to point at.
pub(crate) fn name_assemble<T: geom_core::Real>(
    node: RecipeNodeId,
    keyed: bool,
    members: &[AssembledMember],
    fused: &Body<T>,
) -> Result<Arc<NameTable>, NamingError> {
    let mut t = NameTable::new();
    t.insert(
        name1(EntityKind::Body, node, super::role::RoleSeg::OutputBody),
        ent(0, EntityKey::Body),
    )?;
    let mut by_name: BTreeMap<super::role::NameRef, Vec<EntityRef>> = BTreeMap::new();
    for (read, table, bridges) in members {
        table.seal_order();
        let spelled = |name: &super::role::NameRef| {
            if !keyed {
                return name.clone();
            }
            super::role::NameRef::new(StableName {
                kind: name.kind,
                node,
                path: vec![super::role::RoleSeg::From {
                    read: *read,
                    of: name.clone(),
                }],
            })
        };
        t.carry_left(table, spelled, |e| {
            usize::try_from(e.body)
                .ok()
                .and_then(|body| bridges.get(body)?.as_ref()?.edge(e.key.edge()?))
                .map_or(Fate::Unfollowed, |k| Fate::Here(ent(0, EntityKey::Edge(k))))
        });
        for (name, entry) in table.iter_refs() {
            if name.kind == EntityKind::Body {
                continue;
            }
            let rows: &[EntityRef] = match entry {
                super::table::Entry::Unique(e) => core::slice::from_ref(e),
                super::table::Entry::Tied(es) => es,
            };
            let moved = rows.iter().map(|e| {
                let Some(keys) = usize::try_from(e.body)
                    .ok()
                    .and_then(|b| bridges.get(b))
                    .and_then(Option::as_ref)
                else {
                    unreachable!(
                        "assemble {node:?}: read {read:?} names body {}, past its {} or at an \
                         empty place (or past a usize); {OWN_BODIES}",
                        e.body,
                        bridges.len()
                    )
                };
                let key = match e.key {
                    EntityKey::Body => unreachable!(
                        "assemble {node:?}: read {read:?} seats a body row under a {:?} name; \
                         a table seats each row at its name's kind",
                        name.kind
                    ),
                    EntityKey::Face(f) => keys.face(f).map(EntityKey::Face),
                    EntityKey::Edge(e) => keys.edge(e).map(EntityKey::Edge),
                    EntityKey::Vertex(v) => keys.vertex(v).map(EntityKey::Vertex),
                };
                let Some(key) = key else {
                    unreachable!(
                        "assemble {node:?}: read {read:?}'s graft bridge has no image for {:?}; \
                         {GRAFT_TOTAL}",
                        e.key
                    )
                };
                ent(0, key)
            });
            by_name.entry(spelled(name)).or_default().extend(moved);
        }
    }
    // A read assembled twice keys its two pieces' entities alike: each
    // such name is a tie of both, whose candidates keep their identity.
    for (name, moved) in by_name {
        match moved.as_slice() {
            [one] => t.insert_ref(name, *one)?,
            _ => t.insert_tied_ref(name, moved)?,
        }
    }
    let t = finish(t, fused, 0)?;
    Ok(Arc::new(t))
}

/// Why a value's table names only the output bodies the value holds:
/// a one-body output's rows sit at 0 and a family's at each member's
/// index. Debug builds check it on every node result the evaluator
/// writes ([`assert_own_bodies`]).
const OWN_BODIES: &str = "a value's table names only the output bodies the value holds";

/// Why an assembled or gathered row has an image in the grafted body: a
/// graft's bridge is total over its source's live entities, a rigid
/// read keeps the source's keys, and the source's rows name its live
/// entities ([`LIVE_ARGUMENT`]'s table leg, which [`check_total`]
/// checks in debug builds).
pub(crate) const GRAFT_TOTAL: &str =
    "a graft's bridge is total over its source's live entities, which its rows name";

/// [`OWN_BODIES`], checked: every row of `table` sits at an output body
/// below `count`.
#[cfg(debug_assertions)]
#[track_caller]
pub(crate) fn assert_own_bodies(table: &NameTable, count: usize, node: RecipeNodeId) {
    for (name, row) in table.rows() {
        for (_, e) in row.pairs() {
            assert!(
                usize::try_from(e.body).is_ok_and(|b| b < count),
                "{node:?}'s value holds {count} bodies, though its table seats {:?} at body {}; \
                 {OWN_BODIES}",
                name.kind,
                e.body
            );
        }
    }
}

/// Per-body topology walk products the emitters share: half-edge
/// incidence (vertex → edges, edge → faces) built in ONE deterministic
/// arena-order pass — combinatorial wiring facts, not inspection.
pub(crate) struct Incidence {
    /// Vertex → incident edges (sorted, deduplicated).
    pub vertex_edges: BTreeMap<VertexKey, Vec<EdgeKey>>,
    /// Edge → the (≤ 2) faces of its halves' loops.
    pub edge_faces: BTreeMap<EdgeKey, Vec<FaceKey>>,
}

impl Incidence {
    /// Builds the incidence maps for one body.
    ///
    /// # Panics
    ///
    /// For a half-edge whose loop is dead, which a tier-1-valid body
    /// never holds.
    #[track_caller]
    pub(crate) fn of<T: geom_core::Real>(body: &Body<T>) -> Self {
        let mut vertex_edges: BTreeMap<VertexKey, Vec<EdgeKey>> = BTreeMap::new();
        let mut edge_faces: BTreeMap<EdgeKey, Vec<FaceKey>> = BTreeMap::new();
        for (k, he) in body.half_edges() {
            vertex_edges.entry(he.start).or_default().push(he.edge);
            let Some(l) = body.get_loop(he.parent_loop) else {
                unreachable!(
                    "incidence walk: dangling loop {:?} of half-edge {k:?}; {TIER1}",
                    he.parent_loop
                )
            };
            edge_faces.entry(he.edge).or_default().push(l.face);
        }
        for v in vertex_edges.values_mut() {
            v.sort_unstable();
            v.dedup();
        }
        for f in edge_faces.values_mut() {
            f.sort_unstable();
            f.dedup();
        }
        Self {
            vertex_edges,
            edge_faces,
        }
    }

    /// The surfaces of `body`, which this was read off, that the faces about
    /// vertex `v` lie on, told by their keys.
    ///
    /// Seams between three surfaces or more meet at one point of theirs.
    /// Those between two cross only where the two touch, which they may do at
    /// several points, with the same seams through each.
    pub(crate) fn surfaces_at<T: geom_core::Real>(
        &self,
        body: &Body<T>,
        v: VertexKey,
    ) -> BTreeSet<topo::SurfaceKey> {
        self.vertex_edges
            .get(&v)
            .into_iter()
            .flatten()
            .filter_map(|e| self.edge_faces.get(e))
            .flatten()
            .filter_map(|&f| body.get_face(f).map(|f| f.surface))
            .collect()
    }
}

/// Why a link a record of the body holds resolves: the doors hand the
/// emitters tier-1-valid bodies.
const TIER1: &str = "a tier-1-valid body keeps every key it links live and every half-edge mated";

/// Why a key a caller passes resolves: every caller reads it, in the
/// same call, off a live record of the same body — its arena
/// iteration, a link of a live entity, or a row of the table emitted
/// for it, which names only that body's live entities. A live-key
/// brand would carry this as a type (`topo`'s `Live`), but it would
/// spread into every emitter signature naming a key, which do not
/// otherwise care, so row 0 is "no" here.
const LIVE_ARGUMENT: &str = "every caller reads the key off a live record of this body in the \
                             same call";

/// What the rim walk found. A caller MUST write down which of the two
/// it means, because the two mean different things to different callers.
pub(crate) enum Rim {
    /// The one edge the pair shares.
    One(EdgeKey),
    /// They do not share exactly one, and which way.
    NotOne(RimShare),
}

/// The one edge face `f` and face `g` share, or which way they do not
/// have one.
///
/// **This walk reports; it does not classify.** Whether "not exactly
/// one" is a kernel bug depends entirely on the CALLER's premise, and
/// the walk cannot see it: `emit_sweep` asks about a body minted
/// alongside the key bundle it is naming from, where a wall meets each
/// cap along one rim by construction and any other answer is a
/// contradicted bundle; `emit_topo` asks an OPERAND body whether two
/// descended faces carry a seam chord's rim, which is a guess a later
/// split can legitimately refute.
///
/// The return is a [`Rim`], so a caller must **write** its
/// classification: the cardinality arrives as a value to be matched,
/// and no caller inherits a verdict by saying nothing.
///
/// What the walk does NOT report is structural corruption of `body`
/// (a dead key, an unmated half-edge): that is about the body rather
/// than anybody's premise, and the doors keep every body an emitter
/// reads tier-1-valid, so it panics as a kernel bug under every caller.
///
/// Named `rim_between` rather than `shared_rim`: `topo`'s
/// `rim_wedge::shared_rim` answers the same question one layer
/// down, and one name for two functions in two crates costs every
/// future reader a `grep` they cannot disambiguate.
#[track_caller]
pub(crate) fn rim_between<T: geom_core::Real>(body: &Body<T>, f: FaceKey, g: FaceKey) -> Rim {
    match rims_between(body, f, g).as_slice() {
        [] => Rim::NotOne(RimShare::NotAdjacent),
        [e] => Rim::One(*e),
        _ => Rim::NotOne(RimShare::Several),
    }
}

/// EVERY edge face `f` and face `g` share, each once, in `f`'s
/// boundary order — [`topo::query::edges_between`], the walk
/// [`rim_between`] classifies, for a caller whose premise lets it
/// choose among several by something else (the boolean pass's chord,
/// [`crate::names::emit_topo`]). Structural corruption panics there.
///
/// # Panics
///
/// For a dead `f` ([`LIVE_ARGUMENT`]: `f` is the caller's key).
#[track_caller]
pub(crate) fn rims_between<T: geom_core::Real>(
    body: &Body<T>,
    f: FaceKey,
    g: FaceKey,
) -> Vec<EdgeKey> {
    let Some(found) = topo::query::edges_between(body, f, g) else {
        unreachable!("rim walk: dangling face {f:?}; {LIVE_ARGUMENT}")
    };
    found
}

/// A vertex's point in `body` — the one reader of it in this module's
/// emitters.
///
/// # Panics
///
/// For a dead vertex ([`LIVE_ARGUMENT`]: `v` is the caller's key) or a
/// vertex without a point ([`TIER1`]: a link the vertex holds).
#[track_caller]
pub(crate) fn vertex_point<T: geom_core::Real>(
    body: &Body<T>,
    v: VertexKey,
) -> geom_core::Point3<T> {
    let Some(vd) = body.get_vertex(v) else {
        unreachable!("vertex point: dangling vertex {v:?}; {LIVE_ARGUMENT}")
    };
    let Some(p) = body.get_point(vd.point) else {
        unreachable!(
            "vertex point: dead point {:?} of vertex {v:?}; {TIER1}",
            vd.point
        )
    };
    *p
}

/// All half-edges of a face (outer loop + rings), deterministic
/// order.
///
/// # Panics
///
/// For a dead face ([`LIVE_ARGUMENT`]: `f` is the caller's key), or
/// where one of its loops is torn ([`TIER1`], [`topo::FaceView::half_edges`]).
#[track_caller]
pub(crate) fn face_half_edges<T: geom_core::Real>(body: &Body<T>, f: FaceKey) -> Vec<HalfEdgeKey> {
    let Some(face) = body.face(f) else {
        unreachable!("face walk: dangling face {f:?}; {LIVE_ARGUMENT}")
    };
    face.half_edges()
}

/// The half-edges of loop `l`, in cycle order (none for an empty loop).
///
/// # Panics
///
/// For a dead loop, or a cycle that does not close ([`TIER1`]): every
/// caller reads `l` off a live face of `body` ([`face_half_edges`], the
/// plane pieces' outline walk), a link that face holds.
#[track_caller]
pub(crate) fn loop_half_edges<T: geom_core::Real>(body: &Body<T>, l: LoopKey) -> Vec<HalfEdgeKey> {
    let Some(lp) = body.get_loop(l) else {
        unreachable!("face walk: dangling loop {l:?}; {TIER1}")
    };
    // loop-discard: unaudited — no arm that asks the same question of the same pair is named
    let topo::LoopBoundary::Cycle { first } = lp.boundary else {
        return Vec::new();
    };
    let Some(cycle) = body.loop_cycle(first) else {
        unreachable!("face walk: unwalkable loop {l:?} from {first:?}; {TIER1}")
    };
    cycle
}

/// The two endpoint vertices of an edge.
///
/// # Panics
///
/// For a dead edge ([`LIVE_ARGUMENT`]: `e` is the caller's key) or a
/// broken link from its `he_plus` ([`TIER1`]).
#[track_caller]
pub(crate) fn edge_ends<T: geom_core::Real>(body: &Body<T>, e: EdgeKey) -> (VertexKey, VertexKey) {
    body.edge_vertices(e).unwrap_or_else(|| {
        unreachable!("edge ends: edge {e:?}, its he_plus or that half's next dangles; {LIVE_ARGUMENT}, {TIER1}")
    })
}

/// **The closed edge a conventional vertex's name is for**, seen
/// through every carrying segment and fragment qualifier
/// ([`super::words::role_leaf`]): `Some(edge)` for a name whose role is
/// `ConventionalVertex(edge)`, however it is carried. The one reading
/// of "is this a conventional vertex's name" ([`binds`],
/// [`resolves_as`], [`check_total`]).
pub(crate) fn conventional_vertex_edge(name: &StableName) -> Option<&super::role::NameRef> {
    match super::words::role_leaf(name).path.as_slice() {
        [super::role::RoleSeg::ConventionalVertex(edge)] => Some(edge),
        _ => None,
    }
}

/// Whether `name` is a construction's own rim self-loop vertex
/// (`RoleSeg::MeridianVertex` at the seam), however it is carried,
/// which keeps its name.
pub(crate) fn own_rim_vertex(name: &StableName) -> bool {
    matches!(
        super::words::role_leaf(name).path.as_slice(),
        [super::role::RoleSeg::MeridianVertex(
            super::role::MeridianEnd::Seam,
            _
        )]
    )
}

/// **Whether `v` of `body` is a conventional vertex whose name is its
/// edge's**: `topo::is_conventional_vertex`, less a construction's own
/// rim self-loop vertex, read off `name`, the name `v` holds where one
/// is known ([`own_rim_vertex`]). The one structural reading every
/// emitter, the totality check and the union's member-vertex reading
/// take a vertex by.
pub(crate) fn is_named_conventional<T: geom_core::Real>(
    body: &Body<T>,
    v: VertexKey,
    name: Option<&StableName>,
) -> bool {
    topo::is_conventional_vertex(body, v) && !name.is_some_and(own_rim_vertex)
}

/// `v`'s closed edge, where [`is_named_conventional`] holds of it.
pub(crate) fn conventional_edge<T: geom_core::Real>(
    body: &Body<T>,
    v: VertexKey,
    name: Option<&StableName>,
) -> Option<EdgeKey> {
    if !is_named_conventional(body, v, name) {
        return None;
    }
    let first = body.get_vertex(v)?.emanating?;
    Some(body.get_half_edge(first)?.edge)
}

/// **The closed edge an operand's conventional vertex `k` lies on, where
/// an op cut through its point**: `k` is a conventional vertex of
/// `operand` under `name` ([`conventional_edge`]) and the op's result
/// vertex `v` there is no longer one, so `v` is a point of the edge's
/// interior and no copy of `k`. Where `v` is still conventional its
/// edge names it ([`finish`]). The one condition the pair boolean's and
/// the split's vertex carries read.
pub(crate) fn cut_through_conventional<T: geom_core::Real>(
    operand: &Body<T>,
    k: VertexKey,
    name: Option<&StableName>,
    result: &Body<T>,
    v: VertexKey,
) -> Option<EdgeKey> {
    conventional_edge(operand, k, name).filter(|_| !topo::is_conventional_vertex(result, v))
}

/// The name of the conventional vertex of closed edge `edge`: that
/// edge's name, and nothing else (`names/README.md`, "A conventional
/// vertex").
pub(crate) fn conventional_vertex_name(edge: &super::role::NameRef) -> StableName {
    StableName {
        kind: EntityKind::Vertex,
        node: edge.node,
        path: vec![super::role::RoleSeg::ConventionalVertex(edge.clone())],
    }
}

/// **What `name` resolves to**: a conventional vertex's name resolves
/// to its closed edge, every other name to itself. A reference or a
/// pick at the vertex binds to the edge, so no reference holds the
/// vertex (`names/README.md`, "A conventional vertex"). A table holds
/// a conventional vertex's name bare ([`check_total`]).
pub(crate) fn resolves_as(name: &StableName) -> &StableName {
    match name.path.as_slice() {
        [super::role::RoleSeg::ConventionalVertex(edge)] => edge,
        _ => name,
    }
}

/// Whether a reference may hold `name`: every name but a conventional
/// vertex's, however carried ([`conventional_vertex_edge`]), so a
/// listing or a selector hands out the edge's row and never the
/// vertex's.
pub(crate) fn binds(name: &StableName) -> bool {
    conventional_vertex_edge(name).is_none()
}

/// **The one door every emitter and every evaluation door that
/// publishes a table finishes it through**: each conventional vertex
/// of `body` (output body `ix`) named for its closed edge
/// ([`conventional_renames`], [`renamed_table`]), then the totality check
/// ([`check_total`]).
///
/// # Errors
///
/// Either step's.
pub(crate) fn finish<T: geom_core::Real>(
    table: NameTable,
    body: &Body<T>,
    ix: u32,
) -> Result<NameTable, NamingError> {
    finish_each(table, &[(body, ix)])
}

/// [`finish`] over every output body of `bodies`, each with its index:
/// one table renamed once, however many bodies it names. No two bodies
/// share a name (a family's are each wrapped in their member's index), so
/// the renames of one leave the names that another's are read off.
///
/// # Errors
///
/// [`finish`]'s.
fn finish_each<T: geom_core::Real>(
    table: NameTable,
    bodies: &[(&Body<T>, u32)],
) -> Result<NameTable, NamingError> {
    let mut renamed = BTreeMap::new();
    for &(body, ix) in bodies {
        renamed.extend(conventional_renames(&table, body, ix)?);
    }
    let table = if renamed.is_empty() {
        table
    } else {
        renamed_table(&table, &renamed)?
    };
    for &(body, ix) in bodies {
        check_total(&table, body, ix)?;
    }
    Ok(table)
}

/// [`finish`] over a shared table, copied only where a vertex is
/// renamed.
///
/// # Errors
///
/// [`finish`]'s.
pub(crate) fn finish_shared<T: geom_core::Real>(
    table: Arc<NameTable>,
    body: &Body<T>,
    ix: u32,
) -> Result<Arc<NameTable>, NamingError> {
    let renamed = conventional_renames(&table, body, ix)?;
    let table = if renamed.is_empty() {
        table
    } else {
        Arc::new(renamed_table(&table, &renamed)?)
    };
    check_total(&table, body, ix)?;
    Ok(table)
}

/// **Each conventional vertex of `body` (output body `ix`) → its
/// name, for its closed edge** ([`conventional_vertex_name`]), where it
/// holds another: the vertex has no identity of its own, so no member,
/// position or fold step it was met at stands in its name. No edge name
/// read here cites the vertex: a piece's `Ends` skip it
/// (`emit_topo::name_edge_pieces`).
///
/// # Errors
///
/// [`NamingError::Emission`] where a conventional vertex's edge is
/// unnamed.
fn conventional_renames<T: geom_core::Real>(
    table: &NameTable,
    body: &Body<T>,
    ix: u32,
) -> Result<BTreeMap<EntityRef, StableName>, NamingError> {
    let mut renamed = BTreeMap::new();
    for (v, _) in body.vertices() {
        let at = ent(ix, EntityKey::Vertex(v));
        let Some(edge) = conventional_edge(body, v, table.name_of(&at)) else {
            continue;
        };
        let Some(edge) = table.name_ref_of(&ent(ix, EntityKey::Edge(edge))) else {
            return Err(NamingError::Emission {
                what: "a conventional vertex's closed edge is unnamed when its vertex is named",
            });
        };
        let name = conventional_vertex_name(edge);
        if table.name_of(&at) != Some(&name) {
            renamed.insert(at, name);
        }
    }
    Ok(renamed)
}

/// `table` with each of `renamed`'s vertices under its new name: out of
/// any row it held, a tie's other candidates kept, and the renamed
/// vertices that share a name tied.
fn renamed_table(
    table: &NameTable,
    renamed: &BTreeMap<EntityRef, StableName>,
) -> Result<NameTable, NamingError> {
    let mut out = NameTable::made_from(
        table,
        table.bare().cloned(),
        super::role::NameRef::clone,
        |e| Fate::Here(*e),
    );
    let mut by_name: BTreeMap<StableName, Vec<EntityRef>> = BTreeMap::new();
    for (e, name) in renamed {
        by_name.entry(name.clone()).or_default().push(*e);
    }
    for (name, row) in table.rows() {
        let kept: Vec<_> = row
            .pairs()
            .filter(|(_, e)| !renamed.contains_key(e))
            .collect();
        if !kept.is_empty() {
            super::defer::narrow_into(&mut out, name.clone(), kept)?;
        }
    }
    for (name, ents) in by_name {
        super::defer::mint_into(&mut out, super::role::NameRef::new(name), ents)?;
    }
    Ok(out)
}

/// TOTALITY (spec D4): every live face/edge/vertex of `body` (output
/// body index `ix`) is covered by the table, plus the body row
/// itself. Debug builds check the converse too: every row at `ix`
/// names a live entity of `body`, and a body key only under a body
/// name.
fn check_total<T: geom_core::Real>(
    table: &NameTable,
    body: &Body<T>,
    ix: u32,
) -> Result<(), NamingError> {
    let miss = |kind| NamingError::Unnamed { kind, body: ix };
    #[cfg(debug_assertions)]
    for (e, name) in table.of_body(ix) {
        let live = match e.key {
            EntityKey::Body => name.kind == EntityKind::Body,
            EntityKey::Face(f) => body.get_face(f).is_some(),
            EntityKey::Edge(k) => body.get_edge(k).is_some(),
            EntityKey::Vertex(v) => body.get_vertex(v).is_some(),
        };
        assert!(
            live,
            "a {:?} name's row at body {ix} names {:?}, which is not a live entity of it",
            name.kind, e.key
        );
    }
    if table.name_of(&ent(ix, EntityKey::Body)).is_none() {
        return Err(miss(EntityKind::Body));
    }
    for (f, _) in body.faces() {
        if table.name_of(&ent(ix, EntityKey::Face(f))).is_none() {
            return Err(miss(EntityKind::Face));
        }
    }
    for (e, _) in body.edges() {
        if table.name_of(&ent(ix, EntityKey::Edge(e))).is_none() {
            return Err(miss(EntityKind::Edge));
        }
    }
    for (v, _) in body.vertices() {
        let Some(name) = table.name_of(&ent(ix, EntityKey::Vertex(v))) else {
            return Err(miss(EntityKind::Vertex));
        };
        // A conventional vertex has no identity of its own: it is named
        // for its closed edge alone ([`finish`]). A construction's own
        // rim self-loop vertex keeps its name. No other vertex holds a
        // conventional vertex's name, however carried: a cut through
        // its point reads its edge's interior.
        if let Some(edge) = conventional_edge(body, v, Some(name)) {
            let edge = table.name_ref_of(&ent(ix, EntityKey::Edge(edge)));
            if edge.is_none_or(|e| *name != conventional_vertex_name(e)) {
                return Err(NamingError::Emission {
                    what: "a conventional vertex is named other than for its closed edge",
                });
            }
        } else if conventional_vertex_edge(name).is_some() {
            return Err(NamingError::Emission {
                what: "a vertex that is no conventional vertex carries a conventional vertex's \
                       name: a cut through that point reads its edge's interior",
            });
        }
    }
    Ok(())
}

#[cfg(test)]
mod display_tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    use geom_core::{Band, MarginDiag};
    use topo::construction::Construct;

    use super::*;
    use crate::eval::NodeErrorKind;
    use crate::names::role::RoleSeg;

    fn escalation() -> Indeterminate {
        Indeterminate {
            margin: MarginDiag::INVALID,
            band: Band::new(1e-9, 1e-6).unwrap(),
            predicate: geom_core::test_support::StandIn::Reading.erased(),
            terminal_sliver: false,
        }
    }

    /// **Two distinct edge keys, out of a real arena.** `EdgeKey` is a
    /// slotmap key and nothing in this crate mints one by hand, so the
    /// arena is the only source; nothing below depends on their VALUES,
    /// only on their being distinct and rendering distinctly.
    fn two_edges() -> (EdgeKey, EdgeKey) {
        // Two solids in ONE arena: keys are per-body, so two bodies
        // would hand out the same index twice.
        let mut body = topo::Body::<f64>::new();
        let mut mint = |x: f64| {
            let born = body
                .mvfs(
                    geom_core::Point3::new(x, 0.0, 0.0),
                    geom_brep::FaceSense::ALONG,
                )
                .expect("mvfs births a solid, shell, face and lone vertex");
            body.mev_line(
                topo::construction::MevSite::Lone {
                    r#loop: born.r#loop,
                },
                geom_core::Point3::new(x + 1.0, 0.0, 0.0),
                geom_core::Tol::witness(),
            )
            .expect("mev on an empty loop grows it by one edge")
            .edge
        };
        let (a, b) = (mint(0.0), mint(10.0));
        assert_ne!(a, b, "two DISTINCT keys, or the rows below prove nothing");
        (a, b)
    }

    /// **Two distinct face keys, out of a real arena.** `FaceKey` is a
    /// slotmap key and nothing in this crate mints one by hand, so the
    /// arena is the only source; two solids in ONE arena is what makes
    /// the keys different, and nothing below depends on their VALUES.
    fn two_faces() -> (FaceKey, FaceKey) {
        let mut body = topo::Body::<f64>::new();
        let mut mint = |x: f64| {
            body.mvfs(
                geom_core::Point3::new(x, 0.0, 0.0),
                geom_brep::FaceSense::ALONG,
            )
            .expect("mvfs births a solid, shell, face and lone vertex")
            .face
        };
        let (a, b) = (mint(0.0), mint(10.0));
        assert_ne!(a, b, "two DISTINCT keys, or the rows below prove nothing");
        (a, b)
    }

    /// Two DISTINCT vertex keys, minted the same way.
    fn two_vertices() -> (VertexKey, VertexKey) {
        let mut body = topo::Body::<f64>::new();
        let mut mint = |x: f64| {
            body.mvfs(
                geom_core::Point3::new(x, 0.0, 0.0),
                geom_brep::FaceSense::ALONG,
            )
            .expect("mvfs births a solid, shell, face and lone vertex")
            .vertex
        };
        let (a, b) = (mint(0.0), mint(10.0));
        assert_ne!(a, b, "two DISTINCT keys, or the rows below prove nothing");
        (a, b)
    }

    /// **The cycling edge survives the conversion and the node
    /// boundary — and it is THIS edge, not a constant.** The node-level
    /// prose is the only route by which an emitter refusal reaches a
    /// human (Python's typed exception message is exactly this string),
    /// so the locator is pinned there rather than at `NamingError`'s own
    /// `Display`. Two different keys must give two different sentences:
    /// a refusal that reads the same for both has no locator, which is
    /// the defect `map_err(|_| ..)` used to have here.
    #[test]
    fn the_cycling_edge_reaches_the_node_level_prose() {
        let (a, b) = two_edges();
        let carried =
            |edge| NodeErrorKind::Naming(NamingError::from(SplitLineageCycle { edge })).to_string();

        let sa = carried(a);
        assert!(
            sa.contains(&format!("{a}")),
            "the cycling edge is the only locator this failure has: {sa}"
        );
        let sb = carried(b);
        assert!(sb.contains(&format!("{b}")), "{sb}");
        assert_ne!(
            sa, sb,
            "a refusal that reads the same for two edges has no locator"
        );
        assert!(
            !sa.contains(&format!("{b}")),
            "the refusal names the edge it caught, not another: {sa}"
        );

        // The category stays honest: a corrupt birth record IS an
        // emission inconsistency, so the framing sentence is the one
        // `Emission` speaks and the node boundary's own word survives it.
        assert!(sa.contains(EMISSION_FRAMING), "category kept: {sa}");
        assert!(
            sa.contains("name emission failed"),
            "node category kept: {sa}"
        );

        // This sentence spells no braced call, so a brace in it is a
        // payload rendered through a derived `Debug`, and it carries one.
        // A brace with a field after it fails `reads_as_prose`, which
        // `crate::py::typed_err` (pncad-py) asserts on every raise, live
        // under release.
        for s in [&sa, &sb] {
            assert!(
                !s.contains(" { "),
                "a payload rendered through `Debug` panics the Python \
                 binding once a field follows its brace: {s}"
            );
        }
    }

    /// Every variant names WHICH entity/node/fact it refused on.
    ///
    /// **The enumeration is the compiler's claim, not prose**: the
    /// `sampled` match below is exhaustive, so a new variant has no arm
    /// until someone writes one, and the arm names the row that samples
    /// it, so a row that goes missing reds the set comparison.
    #[test]
    fn every_variant_names_its_subject() {
        let name = StableName {
            kind: EntityKind::Face,
            node: RecipeNodeId::new(0, test_utils::refusal::tagged(7)),
            path: vec![RoleSeg::Cap(super::super::role::CapEnd::End)],
        };
        // Locators the rows below sample by value, so a refusal that
        // renders a constant where its subject belongs fails here.
        let vtx = two_vertices().0;
        let vtx_shown = format!("{vtx}");
        // Two DIFFERENTLY named partners, as the refusal's premise has
        // them: the same cap vertex of two different operands' sweeps.
        let partner = |node| StableName {
            kind: EntityKind::Vertex,
            node: RecipeNodeId::new(0, test_utils::refusal::tagged(node)),
            path: vec![RoleSeg::CapVertex(
                super::super::role::CapEnd::End,
                super::super::role::ProfileVertexRef::Piece {
                    step: crate::node::StepId::new(0, test_utils::refusal::tagged(0)),
                    role: crate::names::PieceRole::Leg,
                    member: Vec::new(),
                },
            )],
        };
        let pair = two_faces();
        assert_ne!(
            pair.0, pair.1,
            "the pair row proves nothing on one key twice"
        );
        let (face0, face1) = (pair.0.to_string(), pair.1.to_string());
        let edges = two_edges();
        let (edge0, edge1) = (edges.0.to_string(), edges.1.to_string());
        let rows: Vec<(NamingError, Vec<&str>)> = vec![
            (
                NamingError::Duplicate {
                    name: Box::new(name.clone()),
                },
                vec!["the end cap", "7", "Cap"],
            ),
            (
                NamingError::Unnamed {
                    kind: EntityKind::Edge,
                    body: 3,
                },
                vec!["edge", "3"],
            ),
            (
                NamingError::MissingUpstream {
                    node: RecipeNodeId::new(0, test_utils::refusal::tagged(11)),
                },
                vec!["00000000000b"],
            ),
            (
                // A refusal that still EXISTS (ties propagate, so there
                // is no tied-upstream refusal to sample): a sample
                // payload that greps to nothing would outlive its own
                // subject.
                NamingError::Emission {
                    what: "a carried edge's group names no operand",
                },
                vec!["a carried edge's group names no operand"],
            ),
            (
                NamingError::Escalated {
                    source: Indeterminate {
                        predicate: crate::names::NameRead::OnMemberEdge.erased(),
                        ..escalation()
                    },
                },
                vec!["a point's place along an edge"],
            ),
            (
                NamingError::SplitLineage(SplitLineageCycle {
                    edge: two_edges().0,
                }),
                vec!["split lineage of edge"],
            ),
            (
                NamingError::UnsupportedSeamVertex {
                    vertex: vtx,
                    shape: SeamVertexShape::LineAcrossSeveralFaces,
                },
                vec![vtx_shown.as_str(), "several faces across it"],
            ),
            (
                NamingError::UnsupportedCrossingSenses {
                    vertex: vtx,
                    shape: CrossingSensesShape::NameReadsTwoSenses,
                },
                vec![vtx_shown.as_str(), "read different senses"],
            ),
            (
                NamingError::UnsupportedSeamSides {
                    edge: edges.0,
                    shape: SeamSidesShape::InsideOneParent,
                },
                vec![edge0.as_str(), "hold the same member faces"],
            ),
            (
                NamingError::UnsupportedJoin {
                    edge: edges.1,
                    shape: JoinShape::Outright,
                },
                vec![edge1.as_str(), "minted outright"],
            ),
            (
                NamingError::UnsupportedUnionName {
                    name: Box::new(name.clone()),
                    shape: UnionNameShape::SeveralParents,
                },
                vec!["the end cap", "faces of several parents"],
            ),
            (
                NamingError::WayInZeroBand {
                    edge: edges.0,
                    shape: WayShape::Carrier,
                },
                vec![edge0.as_str(), "runs neither way", "ambiguity factor K"],
            ),
            (
                NamingError::BandVerdictsDisagree {
                    vertex: vtx,
                    shape: DisagreeShape::FlushSensesDisagree,
                },
                vec![
                    vtx_shown.as_str(),
                    "disagree on its sense",
                    "move the geometry",
                ],
            ),
            (
                // ONE arena: two `two_faces()` calls hand out keys from
                // two bodies, which are not guaranteed distinct.
                NamingError::SharedRim {
                    node: RecipeNodeId::new(0, test_utils::refusal::tagged(23)),
                    face: pair.0,
                    other: pair.1,
                    found: RimShare::Several,
                },
                vec![
                    face0.as_str(),
                    face1.as_str(),
                    "000000000017",
                    "more than one edge",
                ],
            ),
            (
                NamingError::SeamVertexPartners {
                    vertex: vtx,
                    candidates: vec![partner(3), partner(4)],
                },
                vec![
                    vtx_shown.as_str(),
                    "2 differently named vertices",
                    "of node 000000000003",
                    "of node 000000000004",
                ],
            ),
            (
                NamingError::CarrierUnplaced {
                    edge: EdgeKey::default(),
                    carrier: geom::CurveKind::Nurbs,
                },
                vec!["gives no parameter for a point", "holds a point"],
            ),
            (
                NamingError::PartnerUnread {
                    vertex: two_vertices().0,
                    partner: two_vertices().1,
                    unread: topo::UnreadPartner {
                        operand: topo::Operand::B,
                        vertex: two_vertices().0,
                        partner: two_vertices().1,
                        in_band: topo::EdgeInBand {
                            edge: topo::HalfEdgeKey::default(),
                            face: None,
                            predicate: None,
                        },
                    },
                },
                vec![
                    "reads within the tolerance of the partner's faces",
                    "no edge there is classed",
                    "clearly on or off the other operand's faces",
                ],
            ),
            (
                NamingError::Settle(topo::SettleError::Dead {
                    vertex: two_vertices().0,
                    reached: topo::Cell::Vertex(two_vertices().1),
                }),
                vec!["a vertex of a Boolean's result settles on a cell"],
            ),
            (
                NamingError::MemberEdgeTied {
                    member: crate::VarId::new(0, test_utils::refusal::tagged(37)),
                    edge: Box::new(StableName {
                        kind: EntityKind::Edge,
                        node: RecipeNodeId::new(0, test_utils::refusal::tagged(37)),
                        path: vec![RoleSeg::LateralEdge(
                            super::super::role::ProfileVertexRef::Piece {
                                step: crate::node::StepId::new(0, test_utils::refusal::tagged(2)),
                                role: crate::names::PieceRole::Leg,
                                member: Vec::new(),
                            },
                        )],
                    }),
                },
                vec![
                    "member read 000000000025",
                    "of node 000000000025)",
                    "ties that name to several edges",
                ],
            ),
            (
                // The band's subject is the pair of thresholds that
                // could not separate: which end of the axis the ambient
                // tolerance landed on is what tells the reader whether
                // to raise eps or lower K.
                NamingError::Band(BandError::Empty {
                    zero: 5e-324,
                    escalate: 5e-324,
                }),
                vec!["5e-324"],
            ),
            (
                NamingError::KindMismatch {
                    name: Box::new(name.clone()),
                    found: EntityKind::Edge,
                },
                vec!["the end cap", "names a face", "seated on an edge"],
            ),
            (
                NamingError::ShortTie {
                    name: Box::new(name.clone()),
                    candidates: 1,
                },
                vec!["the end cap", "a tie of one candidate"],
            ),
            (
                NamingError::EntityNamed {
                    name: Box::new(name.clone()),
                    held: Box::new(StableName {
                        path: vec![RoleSeg::Cap(super::super::role::CapEnd::Start)],
                        ..name.clone()
                    }),
                },
                vec![
                    "the end cap",
                    "seated on a face",
                    "the start cap",
                    "already names",
                ],
            ),
            (
                NamingError::ChordOffRim {
                    edge: two_edges().0,
                    node: RecipeNodeId::new(0, test_utils::refusal::tagged(29)),
                    face: pair.0,
                },
                vec![
                    face0.as_str(),
                    "00000000001d",
                    "two pieces of face",
                    "within one operand face",
                ],
            ),
            (
                NamingError::PastWidth {
                    what: Numbered::Loop,
                    index: 9,
                },
                vec!["loop 9 does not fit", "Recourse: draw the loops"],
            ),
            (
                NamingError::HoldingsUnread {
                    face: Some(pair.0),
                    refusal: topo::HeldRefusal::UncutRemainder { face: pair.0 },
                },
                vec![
                    "which member faces a face of the boolean holds area of",
                    "could not be read",
                    "lost outside its kept faces",
                ],
            ),
            (
                NamingError::LostRegionsUnread(topo::OverlapRefusal::OppositeSenses),
                vec![
                    "whether two regions the boolean discarded from one face touch",
                    "could not be read",
                    "the two faces face opposite ways",
                ],
            ),
        ];
        // The category is `NamingError::category`'s, which also chooses
        // the ending. Which framing each arm's `Display` interpolates is
        // written by hand per arm, so this ties the second to the first;
        // which word `naming_error_tag` returns is across a crate
        // boundary and still hand-held.
        //
        // `None` is a variant that speaks its OWN sentence, and it is
        // not a free pass: the loop below asserts such a variant
        // contains NEITHER framing nor either ending, so a bespoke
        // sentence that drifted into one of them reds.
        let expected_framing = |err: &NamingError| err.category().map(Category::framing);
        let sampled = |err: &NamingError| -> usize {
            match err {
                NamingError::Duplicate { .. } => 0,
                NamingError::Unnamed { .. } => 1,
                NamingError::MissingUpstream { .. } => 2,
                NamingError::Emission { .. } => 3,
                NamingError::Escalated { .. } => 4,
                NamingError::SplitLineage(_) => 5,
                NamingError::UnsupportedSeamVertex { .. } => 6,
                NamingError::SharedRim { .. } => 7,
                NamingError::SeamVertexPartners { .. } => 8,
                NamingError::Band(_) => 9,
                NamingError::MemberEdgeTied { .. } => 10,
                NamingError::Settle(_) => 12,
                NamingError::CarrierUnplaced { .. } => 13,
                NamingError::PartnerUnread { .. } => 14,
                NamingError::KindMismatch { .. } => 15,
                NamingError::ShortTie { .. } => 16,
                NamingError::EntityNamed { .. } => 17,
                NamingError::ChordOffRim { .. } => 18,
                NamingError::UnsupportedCrossingSenses { .. } => 19,
                NamingError::UnsupportedSeamSides { .. } => 20,
                NamingError::UnsupportedJoin { .. } => 21,
                NamingError::UnsupportedUnionName { .. } => 22,
                NamingError::WayInZeroBand { .. } => 23,
                NamingError::BandVerdictsDisagree { .. } => 24,
                NamingError::PastWidth { .. } => 25,
                NamingError::HoldingsUnread { .. } => 11,
                NamingError::LostRegionsUnread(_) => 26,
            }
        };
        let covered: std::collections::BTreeSet<usize> =
            rows.iter().map(|(e, _)| sampled(e)).collect();
        assert_eq!(
            covered,
            (0..rows.len()).collect::<std::collections::BTreeSet<_>>(),
            "a row was deleted from the middle of the table. An appended \
             VARIANT with no row is invisible here — that is welded in \
             tests/display_contract.rs by set difference, not by this \
             contiguity check."
        );
        // Every shape of every variant that carries one, beside the one
        // row per variant above: each shape's sentence, and the lever a
        // precision-limit shape ends in, is its own text, so each is
        // checked on its own.
        let mut every_shape: Vec<(NamingError, String)> = Vec::new();
        for &shape in SeamVertexShape::ALL {
            let err = NamingError::UnsupportedSeamVertex { vertex: vtx, shape };
            every_shape.push((err, shape.to_string()));
        }
        for &shape in CrossingSensesShape::ALL {
            let err = NamingError::UnsupportedCrossingSenses { vertex: vtx, shape };
            every_shape.push((err, shape.to_string()));
        }
        for &shape in SeamSidesShape::ALL {
            let err = NamingError::UnsupportedSeamSides {
                edge: edges.0,
                shape,
            };
            every_shape.push((err, shape.to_string()));
        }
        for &shape in JoinShape::ALL {
            let err = NamingError::UnsupportedJoin {
                edge: edges.0,
                shape,
            };
            every_shape.push((err, shape.to_string()));
        }
        for &shape in UnionNameShape::ALL {
            let err = NamingError::UnsupportedUnionName {
                name: Box::new(name.clone()),
                shape,
            };
            every_shape.push((err, shape.to_string()));
        }
        for &shape in WayShape::ALL {
            let err = NamingError::WayInZeroBand {
                edge: edges.0,
                shape,
            };
            every_shape.push((err, shape.to_string()));
        }
        for &shape in DisagreeShape::ALL {
            let err = NamingError::BandVerdictsDisagree { vertex: vtx, shape };
            every_shape.push((err, format!("{shape}. Recourse: {}", shape.lever())));
        }
        // What the Boolean could not read is a missing rule for most reasons,
        // whose rows are above, and an undecided pose where a margin in band
        // is the reason.
        let in_band = || {
            topo::OverlapRefusal::Meeting(geom_brep::curve_face::BoundaryRefusal::Escalated(
                escalation(),
            ))
        };
        let refusal = topo::HeldRefusal::Overlap {
            member_face: (1, pair.0),
            refusal: in_band(),
        };
        every_shape.extend([
            (
                NamingError::HoldingsUnread {
                    face: Some(pair.0),
                    refusal,
                },
                "a face of the boolean is named for the member faces that it meets in area, and \
                 whether a corner of the one lies on an edge of the other is undecided"
                    .to_owned(),
            ),
            (
                NamingError::LostRegionsUnread(in_band()),
                "two discarded regions beside it touch, and whether a corner".to_owned(),
            ),
        ]);
        for (err, _) in &every_shape {
            let shown = err.to_string();
            assert!(
                shown.split_whitespace().count() <= test_utils::refusal::BUDGET,
                "{err:?} renders over the word budget: {shown}"
            );
            assert_eq!(
                test_utils::refusal::recourse_markers(&shown),
                1,
                "{err:?} states one recourse: {shown}"
            );
        }
        let rows = rows
            .into_iter()
            .map(|(err, wanted)| (err, wanted.into_iter().map(str::to_owned).collect()))
            .chain(every_shape.into_iter().map(|(err, text)| (err, vec![text])));
        for (err, wanted) in rows {
            let shown = err.to_string();
            for w in wanted {
                assert!(
                    shown.contains(w.as_str()),
                    "{err:?} rendered without {w:?}: {shown}"
                );
            }
            // The category the variant is in must be the category its
            // sentence puts it in. A not-a-bug refusal that opens with
            // the emission framing sends its author to file a kernel
            // bug against a recipe that is fine, and nothing else in
            // this file would notice.
            let mine = expected_framing(&err);
            if let Some(f) = mine {
                assert!(
                    shown.starts_with(&format!("{f}: ")),
                    "{err:?} does not open with its framing: {shown}"
                );
            }
            for f in [EMISSION_FRAMING, UNRULED_FRAMING, LIMIT_FRAMING] {
                assert!(
                    mine == Some(f) || !shown.contains(f),
                    "{err:?} speaks another category's framing: {shown}"
                );
            }
            // A missing rule is not a kernel bug, so its sentence ends
            // in "not yet" and never in the defect report; an emission
            // bug ends in the report; a precision limit ends in its
            // lever alone, and in neither.
            let ends = err.ending();
            if let Some(ending) = &ends {
                assert!(
                    shown.ends_with(ending.as_str()),
                    "{err:?} does not end in its category's ending: {shown}"
                );
            }
            let others: &[&str] = match ends {
                Some(_) => &[
                    geom_core::KERNEL_DEFECT_ENDING,
                    geom_core::NOT_YET_ENDING,
                    geom_core::KERNEL_LIMIT_LAST_RESORT,
                ],
                None => &[geom_core::KERNEL_DEFECT_ENDING],
            };
            for never in others {
                assert!(
                    ends.as_ref().is_some_and(|e| e.contains(never)) || !shown.contains(never),
                    "{err:?} ends in another category's ending: {shown}"
                );
            }
            // No sentence here spells a braced call, so a brace is a
            // payload rendered through a derived `Debug`, and several of
            // these refusals carry one. A brace with a field after it
            // fails `reads_as_prose`, which `crate::py::typed_err`
            // (pncad-py) asserts on every raise, live under release.
            // Asserted here for EVERY variant rather than hand-spelled
            // per row, which is how the rewrite of one row dropped it.
            assert!(
                !shown.contains(" { "),
                "{err:?} renders a payload through `Debug`, which panics the \
                 Python binding once a field follows the brace: {shown}"
            );
            // The defect a `contains(CONST)` cannot see: a literal that
            // a line continuation padded. Every sentence here is prose
            // a human reads, and prose has no double space in it.
            assert!(
                !shown.contains("  "),
                "{err:?} renders a padded run — a line continuation baked \
                 whitespace into a literal: {shown}"
            );
        }
    }

    /// **The framings, pinned as WORDS.**
    ///
    /// Every other assertion about them is `shown.contains(FRAMING)` —
    /// the constant compared against itself, which passes whatever the
    /// constant holds. `UNRULED_FRAMING` shipped once with two runs of
    /// 32 spaces in it, through three such assertions and a review,
    /// because nothing anywhere said what the sentence is.
    #[test]
    fn the_framings_are_the_sentences_they_are_written_as() {
        assert_eq!(
            EMISSION_FRAMING,
            "name emission found a kernel bug — an invariant it relies on does not hold"
        );
        assert_eq!(
            UNRULED_FRAMING,
            "no naming rule covers this construction; the recipe and its result are sound"
        );
    }

    /// **The walk reports the cardinality; it does not classify it.**
    ///
    /// This is the mechanism [`NamingError::SharedRim`]'s doc argues
    /// for, pinned. A unit cube that `topo::validate_closed` accepts
    /// answers "no shared edge" for its two caps — most face pairs of
    /// most bodies share none — and the walk returns that as a FACT, a
    /// [`Rim`] the caller has to match. A caller
    /// therefore cannot inherit a classification it did not choose:
    /// `emit_sweep` calls the same answer a contradicted key bundle and
    /// `emit_topo` calls it a refuted guess, and both are right because
    /// each is speaking about its own premise.
    ///
    /// The control is the pair that DOES share one rim: without it this
    /// row would pass if the walk had stopped finding rims at all. The
    /// corruption the walk panics on is driven hop by hop in
    /// `walk_tests`.
    #[test]
    fn the_rim_walk_reports_cardinality_as_a_fact() {
        let cube = super::walk_tests::cube();

        let wall = cube.side_faces()[0][0];
        let Rim::One(rim) = rim_between(&cube.body, cube.top, wall) else {
            panic!("a cap and a wall of a box share exactly one rim");
        };
        assert!(
            cube.body.get_edge(rim).is_some(),
            "the control must return a LIVE edge, or the row below passes \
             because the walk finds nothing at all"
        );

        match rim_between(&cube.body, cube.top, cube.bottom) {
            Rim::NotOne(RimShare::NotAdjacent) => {}
            Rim::One(_) => panic!("opposite caps of a box share no rim"),
            Rim::NotOne(other) => panic!("wanted NotAdjacent, got {other:?}"),
        }
    }

    /// The seam-vertex refusal carries THIS vertex, not a constant, and
    /// opens with the missing-rule framing rather than the bug one.
    #[test]
    fn the_underdetermined_seam_vertex_reaches_the_node_level_prose() {
        let (a, b) = two_vertices();
        let carried = |vertex| {
            NodeErrorKind::Naming(NamingError::UnsupportedSeamVertex {
                vertex,
                shape: SeamVertexShape::NoEdgePair,
            })
            .to_string()
        };
        let (sa, sb) = (carried(a), carried(b));
        assert!(sa.contains(&format!("{a}")), "no locator: {sa}");
        assert_ne!(
            sa, sb,
            "a refusal that reads the same for two vertices has no locator"
        );
        assert!(sa.contains(UNRULED_FRAMING), "missing-rule framing: {sa}");
        assert!(
            !sa.contains(EMISSION_FRAMING),
            "a missing rule must not read as a kernel bug: {sa}"
        );
        for s in [&sa, &sb] {
            assert!(
                !s.contains(" { "),
                "a payload rendered through `Debug` panics the Python \
                 binding once a field follows its brace: {s}"
            );
        }
    }

    /// The boundary the issue was actually about: wrapping the refusal
    /// in `NodeErrorKind` must not swallow it.
    #[test]
    fn the_eval_boundary_carries_the_diagnostic_through() {
        let shown = NodeErrorKind::Naming(NamingError::Emission {
            what: "split naming across boolean-minted faces",
        })
        .to_string();
        assert!(
            shown.contains("split naming across boolean-minted faces"),
            "the emitter's diagnostic must reach Display consumers: {shown}"
        );
    }
}

/// **Each hop of the hand-written walks refuses in its own words**,
/// driven through a real body with that hop's entity removed
/// (`Body::with_entity_removed_for_tests`, `topo`'s `sweep-testing`
/// failure-injection door) and asserted by the sentence it refuses with
/// (`chord_faces` panics instead, a torn body being a kernel bug, and is
/// asserted by its panic's words).
///
/// The walks: [`rim_between`] (through `topo::query::edges_between`)
/// and `emit_topo`'s `chord_faces` (half-edge
/// → mate → mate's loop → face), [`face_half_edges`] (face → loop →
/// cycle) and [`edge_ends`] (edge → half-edge → end).
/// `topo::Body::face_of_half_edge` answers the last two hops of the first
/// two walks as one `None`, so a walk folded onto it names one hop where
/// there were two, and the row for the other hop reds.
#[cfg(test)]
mod walk_tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    use std::collections::BTreeSet;

    use topo::EntityId;
    use topo::PlaneSide;

    use super::*;
    use crate::names::emit_topo::chord_faces;

    /// A unit cube that `topo::validate_closed` accepts.
    pub(super) fn cube() -> sweep::Extruded<f64> {
        use geom_core::Point2;
        use profile::RawLoop;
        let plane = profile::SketchPlane::from_frame(geom_core::RigidMotion::axes_xy(
            geom_core::Point3::new(0.0, 0.0, 0.0),
        ));
        let square = profile::ProfileLoop::polygon(
            [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]
                .into_iter()
                .map(|(x, y)| Point2::new(x, y)),
        );
        let prof = profile::Profile::new(plane, vec![square])
            .validate(geom_core::Tol::witness())
            .expect("a unit square validates");
        let cube = sweep::extrude(
            &prof,
            sweep::Extrusion::straight(1.0_f64, sweep::ExtrudeSide::Along),
            geom_core::Tol::witness(),
        )
        .expect("a unit cube extrudes");
        topo::validate_closed(&cube.body).expect("the cube is a sound closed body");
        cube
    }

    /// The cube's top cap, one wall, and the rim between them: the rim
    /// edge and its half in the wall.
    struct Rim1 {
        cube: sweep::Extruded<f64>,
        top: FaceKey,
        wall: FaceKey,
        mate: HalfEdgeKey,
        edge: EdgeKey,
    }

    fn rim1() -> Rim1 {
        let cube = cube();
        let (top, wall) = (cube.top, cube.side_faces()[0][0]);
        let body = &cube.body;
        let (he, mate) = face_half_edges(body, top)
            .into_iter()
            .map(|he| (he, body.mate(he).unwrap()))
            .find(|&(_, m)| body.face_of_half_edge(m) == Some(wall))
            .expect("a cap and a wall of a box share a rim");
        let edge = body.get_half_edge(he).unwrap().edge;
        Rim1 {
            cube,
            top,
            wall,
            mate,
            edge,
        }
    }

    impl Rim1 {
        fn body(&self) -> &Body<f64> {
            &self.cube.body
        }

        /// The body with `entity` removed and every reference to it
        /// dangling.
        fn without(&self, entity: EntityId) -> Body<f64> {
            self.body()
                .with_entity_removed_for_tests(entity)
                .expect("the removed entity is live")
        }

        /// The wall's loop, which the rim's mate half-edge names.
        fn wall_loop(&self) -> EntityId {
            EntityId::Loop(self.body().get_half_edge(self.mate).unwrap().parent_loop)
        }
    }

    #[test]
    fn the_rim_walk_finds_the_rim_of_a_sound_box() {
        let r = rim1();
        match rim_between(r.body(), r.top, r.wall) {
            Rim::One(e) => assert_eq!(e, r.edge, "the control finds the rim"),
            Rim::NotOne(other) => {
                panic!("a cap and a wall of a sound box share one rim: {other:?}")
            }
        }
    }

    /// The half-edge's edge is gone: it has no mate.
    #[test]
    // The face walk reads each member's edge as a link
    // (`topo::FaceView::half_edges`), so the removed edge panics there.
    #[should_panic(expected = "'s edge names edge")]
    fn the_rim_walk_panics_on_an_unmated_half_edge() {
        let r = rim1();
        rim_between(&r.without(EntityId::Edge(r.edge)), r.top, r.wall);
    }

    /// The mate is named but gone: the first hop.
    #[test]
    #[should_panic(expected = "names half-edge")]
    fn the_rim_walk_panics_on_a_dangling_mate() {
        let r = rim1();
        rim_between(&r.without(EntityId::HalfEdge(r.mate)), r.top, r.wall);
    }

    /// The mate is live and its loop is gone: the second hop.
    #[test]
    #[should_panic(expected = "'s parent_loop names loop")]
    fn the_rim_walk_panics_on_a_dangling_loop() {
        let r = rim1();
        rim_between(&r.without(r.wall_loop()), r.top, r.wall);
    }

    /// The chord walk over the cube's top as a section face, through
    /// `body`.
    fn chord_walk(r: &Rim1, body: &Body<f64>) -> BTreeMap<EdgeKey, FaceKey> {
        let sections = [(r.top, PlaneSide::Above)];
        let keys = BTreeSet::from([r.top]);
        chord_faces(body, &sections, &keys)
    }

    #[test]
    fn the_chord_walk_carries_the_rim_to_the_face_across_it() {
        let r = rim1();
        assert_eq!(
            chord_walk(&r, r.body()).get(&r.edge),
            Some(&r.wall),
            "the control carries the rim edge to the wall across it"
        );
    }

    #[test]
    // As the rim walk's row: the face walk reads the removed edge first.
    #[should_panic(expected = "'s edge names edge")]
    fn the_chord_walk_panics_on_an_unmated_half_edge() {
        let r = rim1();
        chord_walk(&r, &r.without(EntityId::Edge(r.edge)));
    }

    #[test]
    #[should_panic(expected = "chord mate dangling")]
    fn the_chord_walk_panics_on_a_dangling_mate() {
        let r = rim1();
        chord_walk(&r, &r.without(EntityId::HalfEdge(r.mate)));
    }

    #[test]
    #[should_panic(expected = "chord loop dangling")]
    fn the_chord_walk_panics_on_a_dangling_loop() {
        let r = rim1();
        chord_walk(&r, &r.without(r.wall_loop()));
    }

    #[test]
    fn the_face_walk_walks_the_square_cap() {
        let r = rim1();
        assert_eq!(
            face_half_edges(r.body(), r.top).len(),
            4,
            "the control walks the square cap"
        );
    }

    #[test]
    #[should_panic(expected = "face walk: dangling face")]
    fn the_face_walk_panics_on_a_dangling_face() {
        let r = rim1();
        face_half_edges(&r.without(EntityId::Face(r.top)), r.top);
    }

    #[test]
    #[should_panic(expected = "'s outer names loop")]
    fn the_face_walk_panics_on_a_dangling_loop() {
        let r = rim1();
        let outer = r.body().get_face(r.top).unwrap().outer;
        face_half_edges(&r.without(EntityId::Loop(outer)), r.top);
    }

    /// A live loop whose cycle runs through a removed half-edge.
    #[test]
    #[should_panic(expected = "breaks at")]
    fn the_face_walk_panics_on_an_unwalkable_loop() {
        let r = rim1();
        let hes = face_half_edges(r.body(), r.top);
        face_half_edges(&r.without(EntityId::HalfEdge(hes[1])), r.top);
    }

    #[test]
    fn edge_ends_reads_two_ends_of_a_sound_edge() {
        let r = rim1();
        let (start, end) = edge_ends(r.body(), r.edge);
        assert_ne!(start, end, "the control reads two ends");
    }

    #[test]
    #[should_panic(expected = "edge ends: edge")]
    fn edge_ends_panics_on_a_dangling_edge() {
        let r = rim1();
        edge_ends(&r.without(EntityId::Edge(r.edge)), r.edge);
    }

    /// `he_plus` dangling panics in the edge-ends voice: the first hop
    /// `Body::edge_vertices` reads.
    #[test]
    #[should_panic(expected = "edge ends: edge")]
    fn edge_ends_panics_on_a_dangling_he_plus() {
        let r = rim1();
        let he_plus = r.body().get_edge(r.edge).unwrap().he_plus;
        edge_ends(&r.without(EntityId::HalfEdge(he_plus)), r.edge);
    }

    /// `he_plus`'s `next` dangling panics in the same voice: the second.
    #[test]
    #[should_panic(expected = "edge ends: edge")]
    fn edge_ends_panics_on_a_dangling_next() {
        let r = rim1();
        let he_plus = r.body().get_edge(r.edge).unwrap().he_plus;
        let next = r.body().get_half_edge(he_plus).unwrap().next;
        edge_ends(&r.without(EntityId::HalfEdge(next)), r.edge);
    }

    #[test]
    #[should_panic(expected = "incidence walk: dangling loop")]
    fn the_incidence_walk_panics_on_a_dangling_loop() {
        let r = rim1();
        Incidence::of(&r.without(r.wall_loop()));
    }

    /// The rim edge's start, read off the sound cube.
    fn rim_start(r: &Rim1) -> VertexKey {
        edge_ends(r.body(), r.edge).0
    }

    #[test]
    fn vertex_point_reads_a_sound_vertex() {
        let r = rim1();
        let v = rim_start(&r);
        let at = *r
            .body()
            .get_point(r.body().get_vertex(v).unwrap().point)
            .unwrap();
        let p = vertex_point(r.body(), v);
        assert_eq!(
            [p.x, p.y, p.z],
            [at.x, at.y, at.z],
            "the control reads the vertex's point"
        );
    }

    #[test]
    #[should_panic(expected = "vertex point: dangling vertex")]
    fn vertex_point_panics_on_a_dangling_vertex() {
        let r = rim1();
        let v = rim_start(&r);
        vertex_point(&r.without(EntityId::Vertex(v)), v);
    }

    #[test]
    #[should_panic(expected = "vertex point: dead point")]
    fn vertex_point_panics_on_a_vertex_without_a_point() {
        let r = rim1();
        let v = rim_start(&r);
        let point = r.body().get_vertex(v).unwrap().point;
        let torn = r
            .body()
            .with_point_removed_for_tests(point)
            .expect("the vertex's point is live");
        vertex_point(&torn, v);
    }
}

/// **The conventional-vertex guard** (`check_total`): a vertex whose
/// only edge is one closed edge, at both ends, has no identity of its
/// own, so a table naming it refuses typed — unless the name is a
/// construction's own rim self-loop vertex. Hand-assembled: no document
/// reaches a closed join yet (`work/orbit/a-conventional-vertex-mints-no-edge-derived-name`).
#[cfg(test)]
mod conventional_vertex_tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    use super::*;
    use crate::names::role::{
        MeridianEnd, ProfileEdgeRef, ProfileVertexRef, RoleSeg, band, meridian_vertex,
    };
    use crate::node::StepId;
    use profile::PieceRole;
    use topo::construction::Construct;

    const NODE: RecipeNodeId = RecipeNodeId::new(0, 7);

    fn at(step: u64) -> ProfileVertexRef {
        ProfileVertexRef::Piece {
            step: StepId::new(0, step),
            role: PieceRole::RunOut,
            member: Vec::new(),
        }
    }

    /// `body` named whole: each face and edge by a distinct role, each
    /// vertex by `vertex`'s name for its index.
    fn named(body: &Body<f64>, vertex: impl Fn(u64) -> StableName) -> NameTable {
        let mut t = NameTable::new();
        t.insert(
            name1(EntityKind::Body, NODE, RoleSeg::OutputBody),
            ent(0, EntityKey::Body),
        )
        .unwrap();
        for (i, (f, _)) in (0u64..).zip(body.faces()) {
            let piece = ProfileEdgeRef::Piece {
                step: StepId::new(0, i),
                role: PieceRole::RunOut,
                member: Vec::new(),
            };
            t.insert(band(NODE, piece), ent(0, EntityKey::Face(f)))
                .unwrap();
        }
        for (i, (e, _)) in (0u64..).zip(body.edges()) {
            t.insert(
                name1(EntityKind::Edge, NODE, RoleSeg::BandRim(at(i))),
                ent(0, EntityKey::Edge(e)),
            )
            .unwrap();
        }
        for (i, (v, _)) in (0u64..).zip(body.vertices()) {
            t.insert(vertex(i), ent(0, EntityKey::Vertex(v))).unwrap();
        }
        t
    }

    /// A lone vertex closed into a self-loop: one face split in two by
    /// one closed edge whose only vertex is conventional.
    fn self_loop() -> (Body<f64>, VertexKey) {
        let mut body = Body::<f64>::new();
        let born = body
            .mvfs(
                geom_core::Point3::new(0.0, 0.0, 0.0),
                geom_brep::FaceSense::ALONG,
            )
            .expect("mvfs births a solid, shell, face and lone vertex");
        body.mef_chord(
            topo::construction::MefSite::Lone {
                r#loop: born.r#loop,
            },
            geom_core::Tol::witness(),
        )
        .expect("mef on an empty loop closes a self-loop");
        assert!(topo::is_conventional_vertex(&body, born.vertex));
        (body, born.vertex)
    }

    #[test]
    fn a_conventional_vertex_named_for_anything_but_its_edge_is_an_emission_bug() {
        let (body, _) = self_loop();
        let start = named(&body, |i| meridian_vertex(MeridianEnd::Start, NODE, at(i)));
        assert!(
            matches!(
                check_total(&start, &body, 0),
                Err(NamingError::Emission { what }) if what.contains("conventional vertex")
            ),
            "a member- or position-citing name for a conventional vertex refuses"
        );
    }

    #[test]
    fn a_conventional_vertex_is_named_for_its_closed_edge_alone() {
        let (body, v) = self_loop();
        let start = named(&body, |i| meridian_vertex(MeridianEnd::Start, NODE, at(i)));
        let t = finish(start, &body, 0).unwrap();
        check_total(&t, &body, 0).unwrap();
        let (edge, _) = body.edges().next().unwrap();
        let edge = t.name_ref_of(&ent(0, EntityKey::Edge(edge))).unwrap();
        assert_eq!(
            t.name_of(&ent(0, EntityKey::Vertex(v))),
            Some(&conventional_vertex_name(edge)),
            "the vertex's name is its edge's, under `ConventionalVertex`"
        );
        assert_eq!(
            t.lookup(&meridian_vertex(MeridianEnd::Start, NODE, at(0))),
            None,
            "the name the emission gave it is gone"
        );
    }

    /// A piece of a parent edge is told by its ends, and a closed piece's
    /// conventional vertex is none of them: the vertex is named for the
    /// edge, so an `Ends` citing it would cite the edge in its own name.
    #[test]
    fn a_closed_pieces_ends_cite_no_conventional_vertex() {
        use crate::names::emit_topo::{EdgePieces, Lone, name_edge_pieces};
        use crate::names::role::Qualifier;
        let (body, _) = self_loop();
        let t = named(&body, |i| meridian_vertex(MeridianEnd::Start, NODE, at(i)));
        let (closed, _) = body.edges().next().unwrap();
        let base = name1(EntityKind::Edge, NODE, RoleSeg::BandRim(at(9)));
        let mut pieces = EdgePieces::default();
        name_edge_pieces(
            &mut pieces,
            &t,
            false,
            &crate::names::NameRef::new(base),
            (&body, 0),
            &[closed],
            Lone::Piece,
        );
        let mut out = NameTable::new();
        let mut tie = crate::names::defer::TieRows::default();
        pieces.mint(&mut out, &mut tie).unwrap();
        let name = out.name_of(&ent(0, EntityKey::Edge(closed))).unwrap();
        assert!(
            matches!(name.path.as_slice(), [.., RoleSeg::Fragment(Qualifier::Ends(ends))] if ends.is_empty()),
            "the closed piece's ends cite nothing: {name:?}"
        );
    }

    /// Two self-loops in one arena, one per solid: two conventional
    /// vertices, alike in every way a name could read.
    fn two_self_loops() -> (Body<f64>, [VertexKey; 2]) {
        let mut body = Body::<f64>::new();
        let mut vertices = [VertexKey::default(); 2];
        for (i, at) in [0.0, 5.0].into_iter().enumerate() {
            let born = body
                .mvfs(
                    geom_core::Point3::new(at, 0.0, 0.0),
                    geom_brep::FaceSense::ALONG,
                )
                .expect("mvfs births a solid, shell, face and lone vertex");
            body.mef_chord(
                topo::construction::MefSite::Lone {
                    r#loop: born.r#loop,
                },
                geom_core::Tol::witness(),
            )
            .expect("mef on an empty loop closes a self-loop");
            vertices[i] = born.vertex;
        }
        (body, vertices)
    }

    /// `body`'s table with its two vertices tied under one name, and its
    /// two edges too where `edges_tied`.
    fn tied(body: &Body<f64>, vertices: [VertexKey; 2], edges_tied: bool) -> NameTable {
        let mut t = NameTable::new();
        t.insert(
            name1(EntityKind::Body, NODE, RoleSeg::OutputBody),
            ent(0, EntityKey::Body),
        )
        .unwrap();
        for (i, (f, _)) in (0u64..).zip(body.faces()) {
            let piece = ProfileEdgeRef::Piece {
                step: StepId::new(0, i),
                role: PieceRole::RunOut,
                member: Vec::new(),
            };
            t.insert(band(NODE, piece), ent(0, EntityKey::Face(f)))
                .unwrap();
        }
        let edges: Vec<_> = body
            .edges()
            .map(|(e, _)| ent(0, EntityKey::Edge(e)))
            .collect();
        if edges_tied {
            t.insert_tied(
                name1(EntityKind::Edge, NODE, RoleSeg::BandRim(at(0))),
                edges,
            )
            .unwrap();
        } else {
            for (i, e) in (0u64..).zip(edges) {
                t.insert(name1(EntityKind::Edge, NODE, RoleSeg::BandRim(at(i))), e)
                    .unwrap();
            }
        }
        t.insert_tied(
            meridian_vertex(MeridianEnd::Start, NODE, at(0)),
            vertices.map(|v| ent(0, EntityKey::Vertex(v))).to_vec(),
        )
        .unwrap();
        t
    }

    /// **A tie the emission left between two conventional vertices
    /// yields to their edges'**: each vertex leaves the tie for its own
    /// edge's name, so vertices on distinct edges are distinct, and
    /// vertices on two tied edges tie under the one name those share.
    #[test]
    fn tied_conventional_vertices_are_named_for_their_edges() {
        let (body, vertices) = two_self_loops();
        let t = finish(tied(&body, vertices, false), &body, 0).unwrap();
        let names: Vec<_> = vertices
            .iter()
            .map(|&v| t.name_of(&ent(0, EntityKey::Vertex(v))).unwrap().clone())
            .collect();
        assert_ne!(
            names[0], names[1],
            "vertices on distinct edges are distinct"
        );
        assert!(names.iter().all(|n| !t.is_tied(n)), "{names:?}");
        let t = finish(tied(&body, vertices, true), &body, 0).unwrap();
        let name = t.name_of(&ent(0, EntityKey::Vertex(vertices[0]))).unwrap();
        assert!(
            t.is_tied(name)
                && t.name_of(&ent(0, EntityKey::Vertex(vertices[1]))) == Some(name)
                && matches!(name.path.as_slice(), [RoleSeg::ConventionalVertex(_)]),
            "vertices on two tied edges tie for the edges' name: {name:?}"
        );
    }

    /// **Only a bare conventional vertex's name resolves to its edge**: a
    /// name that carries one under another segment is no name a table
    /// publishes ([`check_total`]), so it resolves as itself and takes
    /// the resolution ladder, never the inner edge under an upstream
    /// node. Neither is a name a reference may hold.
    #[test]
    fn only_a_bare_conventional_vertex_name_resolves_to_its_edge() {
        use crate::names::role::NameRef;
        let edge = NameRef::new(name1(EntityKind::Edge, NODE, RoleSeg::BandRim(at(0))));
        let bare = conventional_vertex_name(&edge);
        let wrapped = StableName {
            kind: EntityKind::Vertex,
            node: RecipeNodeId::new(0, 8),
            path: vec![RoleSeg::From {
                read: crate::VarId::new(0, 3),
                of: NameRef::new(bare.clone()),
            }],
        };
        assert_eq!(
            resolves_as(&bare),
            &*edge,
            "the bare name resolves to its edge"
        );
        assert_eq!(
            resolves_as(&wrapped),
            &wrapped,
            "a carried one resolves as itself"
        );
        assert!(
            !binds(&bare) && !binds(&wrapped),
            "no reference holds either"
        );
    }

    /// **A tie the emission left between a conventional vertex and an
    /// ordinary one narrows to the ordinary one**: the conventional
    /// vertex leaves for its edge's name, and the one candidate left
    /// keeps the tied name and its candidate number, as a projection
    /// that separates a tie's candidates narrows it (`NameTable::project`).
    #[test]
    fn a_tie_of_a_conventional_and_an_ordinary_vertex_narrows_to_the_ordinary() {
        let (mut body, cv) = self_loop();
        let born = body
            .mvfs(
                geom_core::Point3::new(5.0, 0.0, 0.0),
                geom_brep::FaceSense::ALONG,
            )
            .expect("mvfs births a solid, shell, face and lone vertex");
        body.mev_line(
            topo::construction::MevSite::Lone {
                r#loop: born.r#loop,
            },
            geom_core::Point3::new(6.0, 0.0, 0.0),
            geom_core::Tol::witness(),
        )
        .expect("mev on an empty loop grows it by one edge");
        let w = born.vertex;
        assert!(!topo::is_conventional_vertex(&body, w));
        let tied = meridian_vertex(MeridianEnd::Start, NODE, at(0));
        let mut t = NameTable::new();
        t.insert(
            name1(EntityKind::Body, NODE, RoleSeg::OutputBody),
            ent(0, EntityKey::Body),
        )
        .unwrap();
        for (i, (f, _)) in (0u64..).zip(body.faces()) {
            let piece = ProfileEdgeRef::Piece {
                step: StepId::new(0, i),
                role: PieceRole::RunOut,
                member: Vec::new(),
            };
            t.insert(band(NODE, piece), ent(0, EntityKey::Face(f)))
                .unwrap();
        }
        for (i, (e, _)) in (0u64..).zip(body.edges()) {
            t.insert(
                name1(EntityKind::Edge, NODE, RoleSeg::BandRim(at(i))),
                ent(0, EntityKey::Edge(e)),
            )
            .unwrap();
        }
        t.insert_tied(
            tied.clone(),
            vec![ent(0, EntityKey::Vertex(cv)), ent(0, EntityKey::Vertex(w))],
        )
        .unwrap();
        for (i, (v, _)) in (1u64..).zip(body.vertices().filter(|&(v, _)| v != cv && v != w)) {
            t.insert(
                meridian_vertex(MeridianEnd::End, NODE, at(i)),
                ent(0, EntityKey::Vertex(v)),
            )
            .unwrap();
        }
        let t = finish(t, &body, 0).unwrap();
        assert!(
            matches!(t.lookup(&tied), Some(super::super::table::Entry::Unique(e)) if *e == ent(0, EntityKey::Vertex(w))),
            "the tied name holds the ordinary vertex alone: {:?}",
            t.lookup(&tied)
        );
        assert!(matches!(
            t.name_of(&ent(0, EntityKey::Vertex(cv)))
                .map(|n| n.path.as_slice()),
            Some([RoleSeg::ConventionalVertex(_)])
        ));
    }

    #[test]
    fn a_constructions_own_rim_self_loop_vertex_keeps_its_name() {
        let (body, v) = self_loop();
        let seam = named(&body, |i| meridian_vertex(MeridianEnd::Seam, NODE, at(i)));
        let t = finish(seam, &body, 0).unwrap();
        assert!(check_total(&t, &body, 0).is_ok());
        assert_eq!(
            t.name_of(&ent(0, EntityKey::Vertex(v))),
            Some(&meridian_vertex(MeridianEnd::Seam, NODE, at(0)))
        );
    }

    #[test]
    fn an_open_edges_vertices_are_not_refused() {
        let mut body = Body::<f64>::new();
        let born = body
            .mvfs(
                geom_core::Point3::new(0.0, 0.0, 0.0),
                geom_brep::FaceSense::ALONG,
            )
            .expect("mvfs births a solid, shell, face and lone vertex");
        body.mev_line(
            topo::construction::MevSite::Lone {
                r#loop: born.r#loop,
            },
            geom_core::Point3::new(1.0, 0.0, 0.0),
            geom_core::Tol::witness(),
        )
        .expect("mev on an empty loop grows it by one edge");
        assert!(!topo::is_conventional_vertex(&body, born.vertex));
        let start = named(&body, |i| meridian_vertex(MeridianEnd::Start, NODE, at(i)));
        assert!(check_total(&start, &body, 0).is_ok());
    }
}

#[cfg(test)]
mod to_u32_tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    use super::to_u32;

    /// The last value a `u32` holds narrows exactly.
    #[test]
    fn narrows_to_the_bound() {
        let max = usize::try_from(u32::MAX).expect("a 32-bit or wider usize");
        assert_eq!(to_u32(max, "unused"), u32::MAX);
        assert_eq!(to_u32(0, "unused"), 0);
    }

    /// The first value past the bound panics with the caller's own
    /// sentence and the value, never saturated onto `u32::MAX` where it
    /// would share that value's name.
    #[cfg(target_pointer_width = "64")]
    #[test]
    #[should_panic(expected = "the caller's sentence: 4294967296 does not fit")]
    fn panics_one_past_the_bound() {
        let past = usize::try_from(u64::from(u32::MAX) + 1).expect("a 64-bit usize");
        to_u32(past, "the caller's sentence");
    }

    /// A count or position the document sets narrows exactly up to
    /// the bound and is refused typed one past it, as the input's, never
    /// saturated onto the last position, which another holds.
    #[cfg(target_pointer_width = "64")]
    #[test]
    fn a_position_past_the_bound_is_the_inputs_refusal() {
        use super::{NamingError, Numbered, narrow};
        let max = usize::try_from(u32::MAX).expect("a 32-bit or wider usize");
        assert_eq!(narrow(max, Numbered::InputPosition).ok(), Some(u32::MAX));
        let past = max + 1;
        let refused = narrow(past, Numbered::InputPosition);
        assert!(
            matches!(
                refused,
                Err(NamingError::PastWidth {
                    what: Numbered::InputPosition,
                    index,
                }) if index == past
            ),
            "one past the bound: {refused:?}"
        );
        let said = refused.map_err(|e| e.to_string()).unwrap_err();
        assert!(
            said.starts_with("input 4294967296 does not fit") && said.contains("Recourse: "),
            "{said}"
        );
    }
}
