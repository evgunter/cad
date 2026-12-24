//! **The whole-document product** (ASSEMBLY-DESIGN A10, D10
//! `[operations]`): the body the document's product slot reads
//! ([`crate::Doc::product`], set by [`crate::DocEdit::SetProduct`]),
//! gathered into ONE aggregate [`Body`]. Where the slot reads a `⊔`
//! ([`crate::Node::Assemble`]), each of its members is one source, in
//! member order; any other read is one source.
//!
//! This is what A2's "an assembly's evaluation is a body" means for a
//! part document. Nothing joins the product by being placed: the slot
//! says what it is, and a measure, an assertion or a mate reads no
//! product, so none of them gates the gather. A slot that reads
//! nothing is a valid document with no product, and a door needing a
//! product refuses [`ProductError::EmptyProduct`]. A slot whose body
//! is gone is a stranded reader, refused
//! [`ProductError::StrandedProduct`].
//!
//! Each copy is its own output and carries its source's names
//! verbatim; a `⊔` keys each member's names by the member's read
//! ([`crate::names::RoleSeg::From`]), so two placements of one body
//! carry two sets of names in the product and none collide.
//!
//! # The posture the gather copies
//!
//! Bodies arrive through [`topo::graft_disjoint_all_keyed`] — the
//! disjoint half of the boolean pipeline's combine door — one call per
//! source BODY, exactly as `step-import` materializes a STEP
//! assembly's instances. A source body carrying several solids (an
//! instantiated sub-assembly) arrives as several solids of the product
//! in its own solid order: that door is the N-solid one. Nothing is
//! fused and no seam is implied; provenance rides through
//! verbatim, and the `Instance(i)` names a pattern minted keep
//! addressing its instances through the evaluation's own name tables
//! (the gather writes no table of the evaluation's — it builds one
//! aggregate table of its own, and the per-node tables it reads are
//! untouched).
//!
//! Validation is the kernel's F8/D7 shape, gated once: the graft is a
//! door that returns a body, so the aggregate is finished at its end
//! ([`topo::AtRestPolicy::finish`]). Every source is an evaluation's
//! value, finished in its own frame; one in another frame is grafted as
//! its image, its data moved into the computing frame and the session
//! box asked of it ([`crate::eval::Framed::graft_into`]), every other fact
//! of it left to the aggregate's finish. So an aggregate the finish
//! refuses ([`ProductError::ProductInvalid`]) is a graft defect, or an
//! image whose rounding under its motion tips a fact its source held
//! within the band: a defect of the model's placement, said by its
//! findings, not of the kernel's. At a dual the
//! finish is the base scalar's, over the aggregate copied out
//! (`topo::OverBase`, `docs/DUAL-DESIGN.md` DL3). Disjoint
//! multi-solid bodies are tier-3 legal.
//! Know what the aggregate gate proves: tier 3 is a LOCAL battery in
//! what it CHECKS (per-face, per-edge, per-edge–face-pair, plus each
//! solid's signed volume, read on that solid's own faces), so no check
//! compares one solid against another and solids that OVERLAP pass THIS
//! call undetected — inter-solid interference is not among its checks.
//! Contact
//! and overlap between copies are decided by the tier-3′ census
//! ([`topo::validate_pseudomanifold`]), and the gather runs it too,
//! through the census's recording door ([`topo::record_at_rest`], each
//! copy its own group): a touch between two copies no record backs is
//! a `CensusAtRest` row of the product and a record citing it (D1 (iii),
//! D10), and every other finding is kept on the product
//! ([`Product::census`]) for the at-rest check ([`crate::checks::at_rest`]),
//! which reads it and runs no census again.
//!
//! **The gather does not refuse on the census**: what the census finds
//! is kept, not raised, because a caller gathering on every edit must
//! still be handed the product — the corpus heat sink at 160 fins (161
//! solids / 991 faces), whose fins overlap the base, is handed over
//! with its census's findings, which the at-rest check turns into
//! interference findings. The census costs the same order as the gather itself, and
//! more than once where a touch between copies is unmated (the door
//! reruns to confirm what it recorded, at most four passes), so every
//! gather door pays it, and the
//! gather, not the registry above it, is what a landing pays for, which
//! is why a caller gathers ONCE, and why the value keeps the gather for
//! the run that serves it again ([`KeptGather`]). The terms are measured over that heat
//! sink, not stated here: the `registry split` row of
//! `crates/editor-core/tests/m4_pr8_latency.rs` appends
//! `registry_split.gather_ms` (the census included), `checks_ms` (the
//! registry over a subject already gathered) and `census_ms` (one census
//! pass over the gathered product and its records) to
//! `docs/perf-data/rebuild-latency/`, on a nightly cron gated on `main`
//! having moved. What the gather
//! DOES owe — [`topo::graft_disjoint_all_keyed`] asserts nothing about
//! its operands, so every caller of it must establish disjointness —
//! is discharged by the census it runs, whose overlaps between copies
//! the at-rest check reports. It reports rather than refuses, because a
//! viewer must keep drawing a document it can diagnose.

use crate::say;
use crate::sentence;
use std::sync::Arc;

use geom_core::Decide;
use topo::{AtRestPolicy, Body, ContactRecords, ValidationError};

use crate::doc::Doc;
use crate::eval::{Evaluation, NodeStanding, NodeValue, SplitSide, ValuePayload};
use crate::names::{CarriedRows, EntityKey, NameTable, SplitHalf};
use crate::node::RecipeNodeId;
use crate::sentence::{Labelled, Labels, Staged};
use crate::spoken::{Said, Say, Speaker};
use geom_core::Tol;
use geom_core::k_stats::Got;

/// Why [`product`] refused. Fail-loud and typed: a product is all of
/// its pieces or none of them — there are no partial products.
#[derive(Debug)]
pub enum ProductError {
    /// The evaluation is an evaluation of ANOTHER document (DI3).
    /// Raised before the first piece is read: node ids are minted per
    /// document, so a foreign evaluation can carry entries for these
    /// very ids and gather a product out of another document's
    /// geometry without a single lookup missing.
    EvaluationOfAnotherDocument {
        /// The document whose product was asked for.
        expected: crate::ident::DocumentId,
        /// The document the handed evaluation is of.
        found: crate::ident::DocumentId,
    },
    /// The body the product slot reads has no value in this evaluation
    /// (its node, a `⊔` itself rather than one of its pieces), and its
    /// standing says why and where the repair is: no entry (the run stopped
    /// before it, or the id is not the document's), failed, or poisoned
    /// through its nearest failed ancestor.
    Read(NodeStanding),
    /// **The read the product slot makes refused** (D10 `[repetition]`):
    /// a yielded half of a split inside a binder is the half of each
    /// member, and a member whose half is empty, or whose half's names
    /// cannot be gathered, refuses it as it refuses every reader; and a
    /// node whose value is no body refuses it as it refuses an operation
    /// that reads a body.
    ReadRefused {
        /// The node the slot reads.
        node: RecipeNodeId,
        /// The refusal, as an operation reading the same half raises it.
        kind: Box<crate::eval::NodeErrorKind>,
    },
    /// **The product slot reads nothing** (D10 `[operations]`): there
    /// is no product for a door that needs one, and nothing has gone
    /// wrong. The reading is [`ProductErrorKind::means_no_body`]'s.
    EmptyProduct,
    /// **A product read whose body is gone** (D10): the slot reads what
    /// no live operation defines, or a pick whose path reaches no piece
    /// of its copy, which the gather refuses rather than skip.
    StrandedProduct {
        /// The read.
        read: crate::VarId,
    },
    /// **A product read of a body outside the world** (D10
    /// `[operations]`): an edit moved the body the slot reads into
    /// another space ([`crate::Maintenance::ProductOutsideWorld`]).
    ProductOutsideWorld {
        /// The read.
        read: crate::VarId,
    },
    /// **A source could not be read into the frame the gather computes
    /// in** (D10 `[placement.frame]`): its relative map overflowed. An
    /// image that reaches past the session box there is the aggregate's
    /// ([`Self::ProductInvalid`]).
    Frame {
        /// The piece whose body was being read.
        node: RecipeNodeId,
        /// The refusal, as an operation reading the same operand would
        /// raise it.
        kind: Box<crate::eval::NodeErrorKind>,
    },
    /// The kernel's disjoint-graft door refused a source body.
    Graft {
        /// The piece whose body was being grafted.
        node: RecipeNodeId,
        /// The kernel's own refusal.
        source: Box<topo::BooleanError>,
    },
    /// The gathered product is not a finished body, though every
    /// source is one in its own frame: a graft defect (the graft
    /// transplants each source verbatim), an image moved into the
    /// product's frame whose rounding tips a fact its source held within
    /// the band, or an image that stands past the session box in the
    /// product's frame (sources each inside the box but more than it
    /// apart:
    /// `work/onehome/an-operation-over-far-apart-copies-has-no-conditioned-computing-frame.md`).
    /// The findings are the aggregate's, in the aggregate's keys.
    ProductInvalid {
        /// The finish's findings.
        findings: topo::NotFinished,
    },
    /// A source's declared contact record names an entity the graft's
    /// descendant map has no image for (ASM-R2b D-1). The bridge is
    /// total over what it grafted, so this is a bridge bug surfaced —
    /// never a quietly dropped declaration.
    ContactLineage {
        /// The piece whose records were being carried.
        node: RecipeNodeId,
        /// Which entity kind had no descendant.
        what: &'static str,
    },
}

/// **The pairing predicate's finding, in this door's vocabulary.**
///
/// A2a's rule is one predicate (`ident::mispaired`) and one arm per
/// error type over it. The projection lives HERE, at the type that
/// owns the arm, so a door that runs the predicate writes `?` or
/// `m.into()` and no site re-spells which field goes where.
impl From<crate::ident::Mispaired> for ProductError {
    fn from(m: crate::ident::Mispaired) -> Self {
        Self::EvaluationOfAnotherDocument {
            expected: m.expected,
            found: m.found,
        }
    }
}

// The human-readable rendering (LIB-DOORS F6 shape): each arm states
// the PROBLEM and FORWARDS its payload's own `Display` — the kernel's
// refusals and validity findings both carry one, so no arm re-states
// them (and none Debug-dumps them). A validity-finding list renders
// one kernel finding per indented line through the finding sink
// ([`crate::finding`]): the aggregate's findings through
// `render_lines`. Every node the
// sentence names is in the gathered document's ids, said by the
// speaker; a name is said as its kind and minting node.
impl core::fmt::Display for ProductError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{}", Labelled(self, Labels::Kept))
    }
}

/// The refusal under its stage word, each node said by `by`.
impl Say for ProductError {
    fn say(&self, f: &mut crate::Sentence, by: Speaker<'_>) -> core::fmt::Result {
        Labelled::<Self>::open(f, Labels::Kept)?;
        self.fmt_said(f, Labels::Kept, by, Ending::OwnRecourse)
    }
}

// The gather's label is its stage word, legitimate where the gather's
// refusal is drawn under its own name. The sentence a carrier that names
// the stage renders ([`crate::PartFault::PartProduct`]'s) carries none;
// the sentence itself is the same under either.
impl Staged for ProductError {
    const STAGE: &'static str = "product";

    fn say_labelled(
        &self,
        f: &mut crate::Sentence,
        labels: Labels,
        by: Speaker<'_>,
    ) -> core::fmt::Result {
        self.fmt_said(f, labels, by, Ending::OwnRecourse)
    }
}

/// [`ProductError`]'s sentence without its labels, each node said by a
/// speaker: what a carrier that names the stage draws, with the
/// document's own recourse or without it.
pub(crate) struct BareSentence<'a>(&'a ProductError, Speaker<'a>, Ending);

/// Whether a sentence ends with the recourse its own document acts on.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Ending {
    /// The recourse, as the document that holds the product says it.
    OwnRecourse,
    /// The problem alone, for a carrier that says its own recourse.
    Problem,
}

/// Said by its own speaker: the one it was made with.
impl Say for BareSentence<'_> {
    fn say(&self, f: &mut crate::Sentence, _: Speaker<'_>) -> core::fmt::Result {
        self.0.fmt_said(f, Labels::Stripped, self.1, self.2)
    }
}

impl ProductError {
    /// The sentence without its labels, each node said by `by`.
    pub(crate) fn bare_said<'a>(&'a self, by: Speaker<'a>) -> BareSentence<'a> {
        BareSentence(self, by, Ending::OwnRecourse)
    }

    /// The sentence without its labels and without the recourse the
    /// product's own document acts on: what a document that holds the
    /// product only as a copy says before a recourse of its own.
    pub(crate) fn problem_said<'a>(&'a self, by: Speaker<'a>) -> BareSentence<'a> {
        BareSentence(self, by, Ending::Problem)
    }

    /// **The refusal as the frame holding the gathered document says
    /// it**: each node as `doc` holds it now ([`crate::Doc::spoken`]).
    #[must_use]
    pub fn spoken<P: crate::program::ProfilePayload>(&self, doc: &Doc<P>) -> crate::Sentence {
        crate::spoken::spoken_by(self, doc)
    }

    /// The sentence after the stage word when the labels are kept, each
    /// node said by `by`; the sentence is the same at either `Labels`.
    fn fmt_said(
        &self,
        f: &mut crate::Sentence,
        _labels: Labels,
        by: Speaker<'_>,
        ending: Ending,
    ) -> core::fmt::Result {
        let recourse = |f: &mut crate::Sentence, act: &str| match ending {
            Ending::OwnRecourse => write!(f, ". {}", crate::sentence::Recourse(act)),
            Ending::Problem => Ok(()),
        };
        let list = |f: &mut crate::Sentence, errors: &[ValidationError]| {
            crate::finding::render_lines(
                f,
                errors
                    .iter()
                    // reads-at: at_rest — the findings are the at-rest gate's
                    .map(|e| e.render(geom_brep::recourse::Reading::AtRest).to_string()),
            )
        };
        let piece = |id: RecipeNodeId| by.node_as(id, "piece");
        match self {
            Self::EvaluationOfAnotherDocument { expected, found } => write!(
                f,
                "the evaluation is of document {found}, not of \
                 document {expected}",
            ),
            Self::Read(standing) => say!(f, Said(&standing.of_read(), by)),
            Self::ReadRefused { kind, .. } => {
                say!(f, sentence!("the body the slot reads: ", Said(&kind, by)))
            }
            Self::EmptyProduct => {
                f.write_str("the product slot reads nothing, so the document has no product")?;
                recourse(f, "set the product to a body in the world")
            }
            // The read is of an output whose operation is gone, so it
            // has nothing to be spoken by.
            Self::StrandedProduct { .. } => {
                f.write_str("the product reads a body that is gone")?;
                recourse(f, "set the product to a live body")
            }
            Self::ProductOutsideWorld { .. } => {
                f.write_str("the product reads a body outside the world")?;
                recourse(f, "set the product to a body in the world")
            }
            Self::Frame { node, kind } => say!(
                f,
                piece(*node),
                sentence!(
                    "'s body could not be read into the frame the product computes in: ",
                    Said(&kind, by)
                )
            ),
            Self::Graft { node, source } => say!(
                f,
                "the kernel could not graft ",
                piece(*node),
                format_args!(
                    "'s body: {}",
                    // reads-at: build — the graft is a build
                    source.render(geom_brep::recourse::Reading::Build)
                )
            ),
            Self::ProductInvalid { findings } => {
                // Every copy is finished in its own frame, so a refusal
                // here is a graft defect, an image's rounding, or the
                // aggregate past the box in its frame; the findings say
                // which.
                f.write_str("the product does not finish:")?;
                list(f, findings.as_slice())
            }
            Self::ContactLineage { node, what } => say!(
                f,
                piece(*node),
                format_args!(
                    "'s declared contact names {} {what} the \
                 graft's descendant map has no image for — the key bridge is \
                 incomplete; declarations are never dropped to make a gather \
                 succeed",
                    crate::sentence::article(what)
                )
            ),
        }
    }
}

impl core::error::Error for ProductError {}

/// **A gather refusal, shared** ([`crate::Refusal`]): what
/// [`crate::PartFault::PartProduct`] and [`crate::ChecksError::Product`]
/// hold, its ids bare for the frame that hands it out to say.
pub type ProductRefusal = crate::refusal::Refusal<ProductError>;

impl ProductRefusal {
    /// The refusal, as the gather typed it.
    #[must_use]
    pub fn error(&self) -> &ProductError {
        self.get()
    }

    /// Which arm refused ([`ProductError::kind`]).
    #[must_use]
    pub fn kind(&self) -> ProductErrorKind {
        self.get().kind()
    }
}

/// Which arm of [`ProductError`] refused, without the payload.
///
/// A consumer that records or compares the refusal holds it whole, as
/// a [`ProductRefusal`]; this projection is the class alone, for one
/// that branches on it, hashes it or asserts it.
///
/// One variant per [`ProductError`] arm, except [`ProductError::Read`],
/// whose standing decides which refusal it is to a caller: one variant
/// per state the feature tree draws that node in — no entry, failed,
/// poisoned — and a family that is no one value, which is the read
/// refusing ([`ProductErrorKind::ReadRefused`], beside
/// [`ProductError::ReadRefused`]'s own). [`ProductError::kind`] matches exhaustively, the standing
/// included, so an arm added to the error or a state added to
/// [`NodeStanding`] reds `kind` itself, here in this crate.
///
/// A variant HERE with no arm behind it is a phantom: nothing
/// constructs it, so no test can reach it. This module's tests
/// therefore carry the visit that reds one — an exhaustive match over
/// this enum, which names the phantom at compile time. The fix at that
/// red is to delete the phantom, never to give it a label: a name
/// minted for a phantom publishes a class no refusal can ever carry.
///
/// Deliberately NOT `Ord`. The declaration order mirrors
/// [`ProductError`]'s for reading, and nothing depends on it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ProductErrorKind {
    /// [`ProductError::EvaluationOfAnotherDocument`].
    EvaluationOfAnotherDocument,
    /// [`ProductError::Read`] with no entry for the read node:
    /// [`NodeStanding::NotInDocument`].
    UnknownNode,
    /// [`ProductError::Read`] carrying [`NodeStanding::Failed`].
    ReadFailed,
    /// [`ProductError::Read`] carrying [`NodeStanding::Poisoned`].
    ReadPoisoned,
    /// [`ProductError::ReadRefused`], and [`ProductError::Read`] carrying
    /// [`NodeStanding::Members`]: the read the slot makes refused.
    ReadRefused,
    /// [`ProductError::EmptyProduct`].
    EmptyProduct,
    /// [`ProductError::StrandedProduct`].
    StrandedProduct,
    /// [`ProductError::ProductOutsideWorld`].
    ProductOutsideWorld,
    /// [`ProductError::Frame`].
    Frame,
    /// [`ProductError::Graft`].
    Graft,
    /// [`ProductError::ProductInvalid`].
    ProductInvalid,
    /// [`ProductError::ContactLineage`].
    ContactLineage,
}

impl ProductErrorKind {
    /// Whether this class means the DOCUMENT denotes no body at all —
    /// nothing to gather, rather than something gone wrong.
    ///
    /// **The one home of that reading.** Every consumer of a gather
    /// refusal draws this line before it can act on one, and it is the
    /// one line all of them draw the same way, so it is drawn here and
    /// cited rather than re-argued at each site. Consumers that badge
    /// or report call it the empty-document reading; the class itself
    /// is about the world, which is why this is not named for it.
    ///
    /// [`ProductErrorKind::EmptyProduct`] is the only class where there
    /// is nothing to gather rather than something wrong: a document
    /// whose world holds no placement — a fresh one, one holding only
    /// sketches, poses and unplaced bodies.
    /// Every other class is a refusal, with a cause the error carries.
    ///
    /// **What a consumer does with either answer stays the consumer's,
    /// in both directions.** `true` says there is nothing to gather; it
    /// does not say nothing is wrong where the CALLER stands, and a
    /// caller that needed a body may be entitled to fail over its
    /// absence. `eval::parts`'s `product_fault` is the live case:
    /// instantiating a body-less part document is a fault of the
    /// instantiate node, so it renders this class as a part fault like
    /// any other. `false` says the class IS a refusal, not that this
    /// consumer is the one to report it — a consumer whose other
    /// channels already carry some of those classes still decides that
    /// for itself.
    ///
    /// Exhaustive over [`ProductErrorKind`], so a class cannot be added
    /// without being classified here. **That is the whole of what the
    /// compiler buys**: a [`ProductError`] arm added under an EXISTING
    /// class inherits that class's answer silently, and nothing reds.
    #[must_use]
    pub fn means_no_body(self) -> bool {
        match self {
            Self::EmptyProduct => true,
            Self::StrandedProduct
            | Self::ProductOutsideWorld
            | Self::EvaluationOfAnotherDocument
            | Self::UnknownNode
            | Self::ReadFailed
            | Self::ReadPoisoned
            | Self::ReadRefused
            | Self::Frame
            | Self::Graft
            | Self::ProductInvalid
            | Self::ContactLineage => false,
        }
    }
}

impl ProductError {
    /// Which arm refused, without the payload.
    ///
    /// Exhaustive over [`ProductError`]: adding an arm there is a
    /// compile error here and in every consumer that maps this enum.
    #[must_use]
    pub fn kind(&self) -> ProductErrorKind {
        match self {
            Self::EvaluationOfAnotherDocument { .. } => {
                ProductErrorKind::EvaluationOfAnotherDocument
            }
            Self::Read(standing) => match standing {
                NodeStanding::NotInDocument { .. } => ProductErrorKind::UnknownNode,
                NodeStanding::Failed { .. } => ProductErrorKind::ReadFailed,
                NodeStanding::Poisoned { .. } => ProductErrorKind::ReadPoisoned,
                // A family that is no one value, and no split whose
                // yielded half the gather reads (a family of measures,
                // say): the read refuses.
                NodeStanding::Members { .. } | NodeStanding::NotAsked { .. } => {
                    ProductErrorKind::ReadRefused
                }
            },
            Self::ReadRefused { .. } => ProductErrorKind::ReadRefused,
            Self::EmptyProduct => ProductErrorKind::EmptyProduct,
            Self::StrandedProduct { .. } => ProductErrorKind::StrandedProduct,
            Self::ProductOutsideWorld { .. } => ProductErrorKind::ProductOutsideWorld,
            Self::Frame { .. } => ProductErrorKind::Frame,
            Self::Graft { .. } => ProductErrorKind::Graft,
            Self::ProductInvalid { .. } => ProductErrorKind::ProductInvalid,
            Self::ContactLineage { .. } => ProductErrorKind::ContactLineage,
        }
    }
}

/// **The body-denoting sources of `node`**, as [`sources_of`] reads a
/// value's: a value's own, or a family of bodies' — the bodies its read
/// gathers at port 0 through the one door
/// ([`crate::eval::FamilyResult::bodies`]), member `i` at output body
/// `i` with its own carry, an empty member contributing nothing and
/// shifting no other's index. `Ok(None)` for a value that denotes no
/// body.
///
/// # Errors
///
/// The node's standing where it has no value and is no family of
/// bodies (a family of splits, whose halves are two ports, or of
/// measures, is no one value).
pub(crate) fn node_sources<T: topo::AtRestPolicy + Decide>(
    ev: &crate::Evaluation<T>,
    node: RecipeNodeId,
) -> Result<Option<Vec<Source0<T>>>, NodeStanding> {
    let standing = match ev.usable(node) {
        Ok(value) => return Ok(sources_of(value)),
        Err(standing) => standing,
    };
    let Some(Ok(bodies)) = ev
        .stand(node)
        .ok()
        .and_then(crate::eval::Stand::family)
        .map(|family| family.bodies_of_family())
    else {
        return Err(standing);
    };
    // The bodies a family holds, each at its place: an empty place holds
    // none and shifts no later one, as [`sources_of`] lists an empty
    // boolean or an empty half, and as the product gathers a family
    // (`gather_family`).
    Ok(Some(
        bodies
            .places
            .iter()
            .enumerate()
            .filter_map(|(i, place)| {
                let body = place.body.as_ref()?;
                let ix = crate::names::narrow(i, crate::names::Numbered::OutputBody)
                    .unwrap_or_else(|e| {
                        unreachable!("member {i} outlived its family's place refusal: {e}")
                    });
                Some((
                    ix,
                    body.clone(),
                    Arc::new(place.carry.contacts(body.holding().records()).into_owned()),
                    Arc::clone(&place.carry.findings),
                ))
            })
            .collect(),
    ))
}

/// The body-denoting sources one piece contributes, in gather order,
/// each tagged with the OUTPUT-BODY INDEX it occupies in the piece's own
/// value (module docs). That index is what a piece's name table keys its
/// rows by, so carrying it here is what lets [`product_named`] find the
/// rows belonging to each grafted body. `None` for a piece that denotes
/// no body at all.
///
/// Each source also carries the DECLARED CONTACT RECORDS keyed in that
/// body's arena (ASM-R2b D-1), as its value's carry holds them
/// ([`crate::Carry::contacts`]).
///
/// A placement reads one `Body`, so the product of a document whose one
/// placement reads a split's `above` port is that one half, and one
/// reading a `Part` of a pattern is that one copy.
pub(crate) fn sources_of<T: topo::AtRestPolicy + Decide>(
    value: &NodeValue<T>,
) -> Option<Vec<Source0<T>>> {
    // The records and findings a body carries are keyed in its arena:
    // each member of a family, and each half of a split, brings its own
    // ([`crate::Carry::member`]).
    // Each body's records, as its carry cites them.
    let of = |carry: &crate::Carry<T>, body: &crate::eval::Framed<T>| {
        Arc::new(carry.contacts(body.holding().records()).into_owned())
    };
    let rows = || Arc::clone(&value.carry.findings);
    let norows = || Arc::new(crate::checks::at_rest::CarriedFindings::default());
    if let Some(body) = value.payload.one_body() {
        return Some(
            body.map(|body| (0, body.clone(), of(&value.carry, body), rows()))
                .into_iter()
                .collect(),
        );
    }
    match &value.payload {
        // Split's halves are output bodies by `SplitHalf::output_body`
        // (the one definition of that mapping); an EMPTY half
        // contributes nothing but does not shift the other half's
        // index — the index is the value's layout, not a position in
        // this list.
        ValuePayload::Split { above, below } => Some(
            [(SplitHalf::Above, above), (SplitHalf::Below, below)]
                .into_iter()
                .filter_map(|(half, side)| match side {
                    SplitSide::Body(body) => {
                        let at = half.output_body() as usize;
                        let records = of(value.carry.member(at), body);
                        Some((half.output_body(), body.clone(), records, norows()))
                    }
                    SplitSide::Empty => None,
                })
                .collect(),
        ),
        // The gather IGNORES a mate — it denotes no body, and "ignored
        // by the gather" is exactly this arm. E3/E10's two
        // sinks join it for the same reason: a measured quantity and an
        // an assertion's verdict denote no material, so a document
        // whose only addition is an assertion has the same product it
        // had without one.
        ValuePayload::Body(_) | ValuePayload::Boolean(_) => {
            unreachable!("`one_body` answers every one-body value")
        }
        ValuePayload::Profile(_)
        | ValuePayload::Path(_)
        | ValuePayload::Measure { .. }
        | ValuePayload::Assertion(_)
        | ValuePayload::Datum(_) => None,
    }
}

// Gathers this thread has performed, the debug-only witness of the
// one-gather-per-landing invariant. Thread-local rather than global: a
// witness two tests running in one process can both read is a witness
// neither can trust.
#[cfg(debug_assertions)]
thread_local! {
    static GATHERS: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
}

/// How many times [`product_recorded`] has run on THIS thread — every
/// call, refusals included, since a refused gather is still a gather
/// paid for.
///
/// `cfg(debug_assertions)`-gated. **That is not the same as "absent
/// from a release build" here**: this workspace's `[profile.release]` sets
/// `debug-assertions = true` deliberately (and says so, and says it
/// comes out before publish), so every build this repo produces today
/// carries the counter and the increment. What the gate buys is that
/// cargo's OWN release defaults strip both, which is what a consumer
/// building this crate normally gets — and that the day the stanza
/// comes out, nothing here has to change.
///
/// It counts, and a caller reads a DIFFERENCE across the operation it
/// is asking about; the absolute value means nothing.
#[cfg(debug_assertions)]
#[must_use]
pub fn gathers_on_this_thread() -> u64 {
    GATHERS.with(std::cell::Cell::get)
}

/// The document's product: the body its product slot reads, gathered
/// into one [`Body`] (module docs).
///
/// The result is a pure function of (`doc.product()`, `evaluation`)
/// — no ambient state, so two evaluations of an edit that moves no
/// member yield the same solid order (D9).
///
/// # Errors
///
/// Every arm of [`ProductError`]: an evaluation of another document
/// ([`ProductError::EvaluationOfAnotherDocument`]); a piece that
/// failed, was poisoned, or is absent from this evaluation; a slot
/// that reads nothing ([`ProductError::EmptyProduct`]) or a body that
/// is gone ([`ProductError::StrandedProduct`]); the kernel's graft and at-rest validity refusals.
pub fn product<P: crate::program::ProfilePayload, T: Decide + AtRestPolicy>(
    doc: &Doc<P>,
    evaluation: &Evaluation<T>,
    tol: Tol,
) -> Result<T::Finished, ProductError> {
    product_recorded(doc, evaluation, tol).map(|p| p.body)
}

/// The whole-document product, with everything the gather knows about
/// it: the aggregate body, its name table, and its DECLARED CONTACT
/// RECORDS (ASM-R2b D-1).
///
/// Three doors, one implementation — [`product`] and [`product_named`]
/// are this function with fields dropped — because a gather that named
/// or recorded its entities differently from the gather that shipped
/// them would be a second truth about what a document's product is.
#[derive(Debug)]
pub struct Product<T: topo::AtRestPolicy + Decide> {
    /// What the gather left in the symbolic session
    /// ([`geom_core::sym::NodeRecord`]): the decisions it took after
    /// the nodes, in a scope of its own, and the records it read, those
    /// of the values it gathered (its `over`). Empty at every scalar but
    /// a symbolic one.
    pub sym: Arc<geom_core::sym::NodeRecord>,
    /// The document this product is OF (DI3).
    ///
    /// A gather is a statement about one document, and the doors that
    /// take a gathered product rather than gathering for themselves
    /// have no other way to check that it is the one they were asked
    /// about — `crate::run_checks_on` refuses a product from another
    /// document exactly as this gather refuses a foreign evaluation.
    /// Written from `doc.id()` after the pairing door below, so it is
    /// the identity BOTH arguments agreed on.
    pub document: crate::ident::DocumentId,
    /// The gathered aggregate, finished at the graft's end
    /// ([`topo::AtRestPolicy::Finished`]). The gather runs tier 3′'s
    /// census over it once ([`Self::census`]); the at-rest check reads
    /// it and runs no census again.
    pub body: T::Finished,
    /// **The frame [`Self::body`] is in** (D10 `[placement.frame]`): the
    /// frame the gather computed in, its first source's
    /// ([`crate::eval::Framed::computing_among`]). Export, the façade's
    /// read-outs and the viewer compose it into the world through
    /// [`crate::mate::in_space`] alone.
    pub(crate) frame: crate::eval::Frame<T>,
    /// Its stable names, re-keyed onto the aggregate ([`product_named`]).
    pub names: NameTable,
    /// **The at-rest census's decisions** ([`topo::DecisionSite::CensusAtRest`]):
    /// the contacts between copies no carried record backs, then the
    /// flush pairs between copies, each in the census's order, each cell
    /// named as its copy's placement reads it. The `unproven-coincidence`
    /// check reads them ([`crate::checks`]).
    pub coincidences: Vec<crate::checks::at_rest::AtRestRow>,
    /// The product's inputs a carried record cites, by position: the
    /// gathered sources, in gather order.
    pub cited_inputs: Vec<crate::coincide::CitedInput>,
    /// **The tier-3′ census's findings over the product and its
    /// records**, run once, by the gather, in the census's order: every
    /// finding but the contacts between copies it recorded as rows
    /// ([`Self::coincidences`]). The at-rest check reads them and runs
    /// no census of its own ([`crate::checks::at_rest`]).
    pub census: Vec<ValidationError>,
    /// Which piece contributed each of the aggregate's solids, in
    /// gather order.
    ///
    /// Read off the GRAFT's own minted-key list, exactly as the name
    /// and contact carries are — never re-derived by looking at the
    /// gathered geometry.
    pub solid_copies: Vec<SolidOrigin>,
    /// Every copy the gather grafted, in gather order: its placed body
    /// and the bridge from that body's arena to the aggregate's. The
    /// at-rest check intersects two of them to localize an interference
    /// between them ([`crate::checks::at_rest`]).
    pub copies: Vec<GatheredCopy<T>>,
    /// The holding assertions over a `Gap` between faces of two of
    /// `copies`, whose admitted values are all negative: the only
    /// assertions that can quiet an interference
    /// ([`crate::checks::at_rest::GapAssertion`]).
    pub gap_assertions: Vec<crate::checks::at_rest::GapAssertion>,
    /// The overlaps documents below this one reported between their own
    /// copies ([`crate::CarriedInterference`]), carried verbatim, in
    /// gather order: reported by the at-rest check, never refused.
    pub carried_interference: Vec<crate::checks::at_rest::CarriedInterference>,
    /// What documents below this one could not look at
    /// ([`crate::CarriedAtRestFinding`]), carried verbatim, in gather
    /// order: reported by the at-rest check, never refused.
    pub carried_at_rest: Vec<crate::checks::at_rest::CarriedAtRestFinding>,
    /// **Each `⊔` the product does not read, gathered by itself**
    /// ([`assemble_gathers`]), in document order, kept beside the
    /// product so the at-rest check reads every `⊔` from the one product
    /// it is handed ([`crate::checks::at_rest`]). Empty on a `⊔`'s own
    /// gather.
    pub assembles: Vec<AssembleGather<T>>,
    /// The pieces the product body holds ([`crate::eval::Pieces`]): what
    /// an instance of this document carries, so a pick reads one piece
    /// of it.
    pub pieces: Option<Arc<crate::eval::Pieces<T>>>,
    /// How many parts the product is ([`crate::Carry::parts`]).
    pub parts: usize,
}

impl<T: topo::AtRestPolicy + Decide> Product<T> {
    /// **Its contact records**, as its finished body holds them
    /// ([`topo::FinishedBody::records`]): each source's, re-keyed onto
    /// the aggregate through the graft's own descendant map, citing
    /// that source's record ([`Self::cited_inputs`]); and each the
    /// census recorded for a touch between copies, mated or not, citing
    /// its own row of [`Self::coincidences`].
    #[must_use]
    pub fn contacts(&self) -> &ContactRecords {
        topo::FinishedBody::records(&self.body)
    }

    /// A copy of this verdict a reader owns: every field but
    /// [`Self::assembles`], which only the product slot's gather fills.
    #[must_use]
    pub fn fresh(&self) -> Self {
        // Destructured, so a field added to `Product` fails to compile
        // here until this copy says what it does with it.
        let Self {
            document,
            body,
            frame,
            names,
            coincidences,
            cited_inputs,
            census,
            solid_copies,
            copies,
            gap_assertions,
            carried_interference,
            carried_at_rest,
            assembles: _,
            pieces,
            parts,
            sym,
        } = self;
        Self {
            sym: Arc::clone(sym),
            document: *document,
            body: body.clone(),
            frame: frame.clone(),
            names: names.clone(),
            coincidences: coincidences.clone(),
            cited_inputs: cited_inputs.clone(),
            census: census.clone(),
            solid_copies: solid_copies.clone(),
            copies: copies.clone(),
            gap_assertions: gap_assertions.clone(),
            carried_interference: carried_interference.clone(),
            carried_at_rest: carried_at_rest.clone(),
            assembles: Vec::new(),
            pieces: pieces.clone(),
            parts: *parts,
        }
    }
}

/// **One copy as the gather grafted it** ([`Product::copies`]).
#[derive(Debug, Clone)]
pub struct GatheredCopy<T: Decide + topo::AtRestPolicy> {
    /// The piece that defines it.
    pub node: RecipeNodeId,
    /// The piece's output variable: the copy as a selection reads
    /// it.
    pub var: crate::VarId,
    /// The instance it entered through, where it is a part's piece
    /// ([`crate::eval::Piece::through`]): `var` is then the part's
    /// read, spelled in the part's document, and `node` the door that
    /// censused it here.
    pub through: Option<RecipeNodeId>,
    /// The output-body index within the piece's value, which is
    /// also its name rows' index.
    pub output: u32,
    /// The copy where it stands in its space: its source's body and the
    /// frame it is placed in. A reader that takes it in the product's
    /// frame reads it into [`Product::body`]'s frame.
    pub body: crate::eval::Framed<T>,
    /// The bridge from `body`'s arena to the aggregate's.
    pub keys: Arc<topo::GraftKeys>,
}

/// One gathered solid's origin: the piece that contributed it, that
/// piece's output-body index, and the solid's key in the aggregate.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SolidOrigin {
    /// The product piece the solid came from.
    pub node: RecipeNodeId,
    /// The output-body index within that piece's value.
    pub output: u32,
    /// The solid's key in the gathered aggregate.
    pub solid: topo::SolidKey,
}

/// The document's product, with the product's own NAME TABLE: every
/// gathered piece's stable names, re-keyed onto the aggregate's entities
/// (ASM-2A D-4).
///
/// One implementation serves all three doors — this is
/// [`product_recorded`] with the contacts dropped.
///
/// The table carries FACE, EDGE and VERTEX rows. Body-kind rows are
/// deliberately absent: a piece's body name denotes THAT PIECE's body,
/// and the product is not any piece's body — it is the document's, a
/// distinct entity whose naming belongs to whoever mints it (an
/// instantiate node names its own placed body at itself).
///
/// # Errors
///
/// Every arm of [`ProductError`], including
/// [`ProductError::EvaluationOfAnotherDocument`] when `evaluation` is
/// not an evaluation of `doc`.
pub fn product_named<P: crate::program::ProfilePayload, T: Decide + AtRestPolicy>(
    doc: &Doc<P>,
    evaluation: &Evaluation<T>,
    tol: Tol,
) -> Result<(T::Finished, NameTable), ProductError> {
    product_recorded(doc, evaluation, tol).map(|p| (p.body, p.names))
}

/// The document's product with its name table AND its contact
/// records — the widest of the three doors, and the one the other two
/// are defined by ([`Product`]).
///
/// # The contacts carry (ASM-R2b D-1)
///
/// A source body's records move onto the aggregate through the GRAFT's
/// own descendant map, exactly as its name rows do — the lineage rule
/// the boolean pipeline's substitution door (`carry`) states: a record's new key
/// is the key the graft says its old entity BECAME, never a key
/// re-derived by looking at the gathered geometry. Re-derivation is
/// the scan-to-bless move F1 bans. The touches the census finds between
/// copies are recorded beside the carried records, never in place of
/// them: each is a row of its own decision ([`topo::record_at_rest`]),
/// and a carried record is never re-derived from one.
///
/// # Errors
///
/// Every arm of [`ProductError`], including
/// [`ProductError::EvaluationOfAnotherDocument`] — `evaluation` must
/// be an evaluation OF `doc`, and this is the door all three read it
/// through — and [`ProductError::ContactLineage`] when the graft's
/// bridge has no image for a record's entity.
pub fn product_recorded<P: crate::program::ProfilePayload, T: Decide + AtRestPolicy>(
    doc: &Doc<P>,
    evaluation: &Evaluation<T>,
    tol: Tol,
) -> Result<Product<T>, ProductError> {
    let (var, mut product) = gather_slot(doc, evaluation, tol)?;
    product.gap_assertions = crate::checks::at_rest::gap_assertions(
        doc,
        evaluation,
        &product.body,
        &product.names,
        &product.copies,
        tol,
    );
    product.assembles = assemble_gathers(doc, evaluation, tol, Some(var));
    Ok(product)
}

/// **The product of a run that has not finished**: the same body, names
/// and records, wherever the operation the slot reads has settled.
///
/// [`Product::gap_assertions`] and [`Product::assembles`] are empty: they
/// are what the at-rest check reads of the rest of the document, and it
/// takes a whole run. A document whose slot reads no operation answers
/// whatever the run reached.
///
/// # Errors
///
/// The operation the slot reads, where the run owes it, and why; within,
/// [`product_recorded`]'s.
pub fn product_underway<P: crate::program::ProfilePayload, T: Decide + AtRestPolicy>(
    doc: &Doc<P>,
    run: &crate::eval::Underway<T>,
    tol: Tol,
) -> Result<Result<Product<T>, ProductError>, (RecipeNodeId, crate::eval::Owed)> {
    let read = doc.product().and_then(|var| doc.operation_of(var));
    let evaluation = run.reads(read.as_slice())?.into_evaluation();
    Ok(gather_slot(doc, &evaluation, tol).map(|(_, product)| product))
}

/// **What the product slot reads, gathered**, and the variable it reads
/// that at: every part of a [`Product`] that is read off that one
/// operation.
fn gather_slot<P: crate::program::ProfilePayload, T: Decide + AtRestPolicy>(
    doc: &Doc<P>,
    evaluation: &Evaluation<T>,
    tol: Tol,
) -> Result<(crate::VarId, Product<T>), ProductError> {
    // The pairing door (DI3), before the slot is read: this gather is a
    // statement about `doc`, and an evaluation of another document
    // answers about other geometry — silently, whenever the two
    // documents' node ids overlap, which two documents built from one
    // recipe always do.
    if let Some(m) = crate::ident::mispaired(doc.id(), evaluation.document) {
        return Err(m.into());
    }
    let Some(var) = doc.product() else {
        // The product door asked, and nothing was there to gather: a
        // gather all the same, for the counters that read one.
        #[cfg(debug_assertions)]
        GATHERS.with(|gathers| gathers.set(gathers.get().saturating_add(1)));
        return Err(ProductError::EmptyProduct);
    };
    if doc.operation_of(var).is_some() && doc.space_of(var) != Some(crate::VarId::WORLD) {
        return Err(ProductError::ProductOutsideWorld { read: var });
    }
    // A source is read as the body it reads (VR4). One member of a family
    // this gather does not read, and the edit and load doors refuse the
    // slot that reads one ([`crate::edit::ProductReadFault::Member`]), so
    // no door leaves a slot this arm answers.
    let var = match doc.through_sources(var) {
        read if read.is_indexed() => return Err(ProductError::StrandedProduct { read: var }),
        read => read.read,
    };
    Ok((var, gather(doc, evaluation, tol, var)?))
}

/// **Every census the product slot does not read, each as its door
/// kept it** ([`AssembleGather`]), in document order: each `⊔`'s, and
/// each cut's or meet's that kept a `⊔`'s pieces, read off its own
/// value ([`Census`]), which keeps it for every reader. What
/// [`product_recorded`] carries beside the product
/// ([`Product::assembles`]), so every door's census is checked whether
/// or not the product reads it.
pub fn assemble_gathers<P: crate::program::ProfilePayload, T: Decide + AtRestPolicy>(
    doc: &Doc<P>,
    evaluation: &Evaluation<T>,
    tol: Tol,
    product: Option<crate::VarId>,
) -> Vec<AssembleGather<T>> {
    doc.ids()
        .into_iter()
        .filter_map(|id| {
            let carry = evaluation.stand(id).ok()?.carry();
            Some((id, doc.output(id, 0)?, carry))
        })
        .flat_map(|(id, var, carry)| {
            // A door's own census, not one a copy carries from its
            // source's. A family of doors is a door per member, each
            // censused at its own; the product's gather reads each
            // member as one arrival, so it reads none of theirs.
            let own = |carry: &'_ crate::Carry<T>| carry.census_at(id).cloned();
            // A census a door ran over a piece's pieces is the door's
            // too, which neither the product nor the door's own reads.
            let censuses: Vec<Arc<Census<T>>> = match &carry.members {
                Some(members) => members
                    .iter()
                    .filter_map(own)
                    .flat_map(|census| {
                        let nested = census.nested();
                        core::iter::once(census).chain(nested)
                    })
                    .collect(),
                None => own(carry)
                    .into_iter()
                    .flat_map(|census| {
                        let nested = census.nested();
                        (Some(var) != product)
                            .then_some(census)
                            .into_iter()
                            .chain(nested)
                    })
                    .collect(),
            };
            censuses.into_iter().map(move |census| (var, census))
        })
        .map(|(var, census)| AssembleGather {
            var,
            gather: census.verdict(doc, tol).map_err(Into::into).map(|verdict| {
                let mut verdict = verdict.fresh();
                verdict.document = doc.id();
                verdict.gap_assertions = crate::checks::at_rest::gap_assertions(
                    doc,
                    evaluation,
                    &verdict.body,
                    &verdict.names,
                    &verdict.copies,
                    tol,
                );
                Box::new(verdict)
            }),
        })
        .collect()
}

/// **One census the product does not read, as its door kept it** (D10
/// `[operations.operators]`): a `⊔`'s operands, grafted and censused
/// with nothing outside them.
#[derive(Debug)]
pub struct AssembleGather<T: topo::AtRestPolicy + Decide> {
    /// The door's output.
    pub var: crate::VarId,
    /// Its verdict, kept rather than raised: a refusal is the at-rest
    /// check's could-not-look finding against this `⊔`
    /// ([`crate::AtRestEvidence::NotGathered`]).
    pub gather: Result<Box<Product<T>>, ProductRefusal>,
}

/// **The census at a door that assembled pieces**, kept on its value
/// ([`crate::Carry::census`]; D10 `[assertions]`, "The census is
/// each `⊔`'s door"): its pieces grafted side by side, gated, and
/// censused one group per arrival ([`topo::record_at_rest`],
/// `flush_at_rest`), each piece's records carried and each touch
/// between two arrivals recorded. A copy or a pick of the door's body
/// carries the same census, so every reader of one census reads one
/// verdict ([`Self::verdict`]): the product's gather, the at-rest
/// check, a boolean reading the body, an outer `⊔`.
///
/// One door can hold several. A cut or a meet over a piece that holds
/// pieces assembles what it made of that piece's pieces and censuses
/// it at the same door, so the door's own census reads that piece as
/// one arrival and the census over its pieces rides in the piece
/// ([`Self::nested`]). The at-rest check reads every one of them
/// ([`assemble_gathers`]); the product's gather, a boolean and an
/// outer `⊔` read the door's own.
///
/// The census is the door's, but it does not run at the door: the
/// wire only sets it on the value, and it runs lazily, the first time a
/// reader asks, so an evaluation that no reader asks pays nothing for
/// it.
///
/// **Every reader that asks holds what it decided, as if it had run it,
/// and no other node does**: on its log, and in the symbolic record it
/// leaves. So what a reader leaves does not say who read first. A later
/// reader is handed the kept verdict with its decisions; it runs the
/// census again only where the kept log is not what running it there
/// would leave ([`geom_core::k_stats::serve_or_derive`]: at the `Probe`
/// scalar, whose samples no record holds, every reader runs it).
///
/// The verdict reads the document only inside the `⊔`'s cone: what
/// each member read resolves to, an instance's reference through it,
/// and the records its pieces' own censuses keep. The gather reads the
/// document's id and its assertions afresh. So an evaluation that
/// reuses the `⊔`'s value after an edit outside its cone reuses a
/// verdict still true of it (`intent_dprime3_assemble_product_slot`'s
/// `a_kept_verdict_is_reused_only_with_its_cone`).
pub struct Census<T: topo::AtRestPolicy + Decide> {
    /// The node whose door it is.
    pub node: RecipeNodeId,
    pieces: Arc<crate::eval::Pieces<T>>,
    /// What the door's finish decided, where it finished its graft: the
    /// verdict reads it, and runs no census of its own.
    decided: Option<Decided<T>>,
    /// **The door's record** ([`crate::eval::NodeValue::sym`]), the one
    /// record its gather reads, whoever asks for its verdict: its askers
    /// hold different values (the door's, or a copy's through
    /// [`crate::eval::Carry::kept`]). Written once when the door's scope
    /// closes ([`Self::door_closed`]); a draft census of another type
    /// would need a second carry type for a value inside its op.
    record: std::sync::OnceLock<Arc<geom_core::sym::NodeRecord>>,
    /// The scope its gather mints in: the door's own, whoever asks.
    mints: geom_core::sym::MintScope,
    /// The scope its door's gate mints in, where a box scalar's leaf runs
    /// it at its first reader ([`Decided::AtItsGate`]).
    gates: geom_core::sym::MintScope,
    verdict: std::sync::OnceLock<Counted<T>>,
}

/// **A census's verdict, with what deciding it left**, which its readers
/// hold ([`Census`]).
///
/// The replay is not checked against a derivation at each read
/// ([`geom_core::k_stats::replay_or_derive`]'s check): that is a whole
/// gather, and a test build could then not show that a product is
/// gathered once. `a_readers_log_follows_from_what_it_reads` holds the
/// one to the other, for this and for [`KeptGather`].
struct Counted<T: topo::AtRestPolicy + Decide> {
    product: Product<T>,
    /// What the gather decided, for the reader's log.
    decided: geom_core::k_stats::Replayable,
    /// What it left in the symbolic session, for the reader's record.
    left: Arc<geom_core::sym::NodeRecord>,
}

/// **What decides a `⊔` door's census**: the door's own finish, or,
/// where the door's body is a box scalar's leaf, that leaf's gate.
pub(crate) enum Decided<T: topo::AtRestPolicy + Decide> {
    /// What the door's finish decided over its graft
    /// (`topo::AtRestPolicy::finish_assembled`): the body it finished,
    /// which holds the records, the census's rows as the door's value
    /// lists them, each with the two arrivals it is between, the read
    /// each arrival entered through, and the census's findings.
    Finished {
        /// The door's body, finished.
        body: Arc<T::Finished>,
        rows: Vec<crate::checks::at_rest::ArrivalRow>,
        reads: Vec<crate::VarId>,
        /// What the census reports and does not record.
        findings: Vec<ValidationError>,
    },
    /// A box scalar's `⊔` leaf, whose gate decides its census once for
    /// every reader of the value ([`topo::AtRestPolicy::leaf_census`]):
    /// the leaf, and what the door names that run's rows by, each row
    /// between its two arrivals, each arrival the read it entered through.
    AtItsGate {
        leaf: Arc<T::Leaf>,
        arrivals: crate::eval::Arrivals,
        table: Arc<crate::names::NameTable>,
    },
}

impl<T: topo::AtRestPolicy + Decide> std::fmt::Debug for Decided<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Finished {
                body,
                rows,
                reads: _,
                findings,
            } => f
                .debug_struct("Decided::Finished")
                .field("body", body)
                .field("rows", &rows.len())
                .field("findings", findings)
                .finish_non_exhaustive(),
            Self::AtItsGate { .. } => f.debug_struct("Decided::AtItsGate").finish_non_exhaustive(),
        }
    }
}

/// **A door's census as its gather reads it** ([`Decided`]), over the
/// body its gate finished.
pub(crate) struct DoorCensus<T: topo::AtRestPolicy + Decide> {
    body: T::Finished,
    rows: Vec<crate::checks::at_rest::ArrivalRow>,
    reads: Vec<crate::VarId>,
    findings: Vec<ValidationError>,
}

impl<T: topo::AtRestPolicy + Decide> Decided<T> {
    /// What the door's finish decided over `body`: the census's `rows`,
    /// named as the value lists them, between arrivals each of which
    /// entered through its read in `reads`; and `findings`.
    pub(crate) fn new(
        body: Arc<T::Finished>,
        (rows, reads): (Vec<crate::checks::at_rest::ArrivalRow>, Vec<crate::VarId>),
        findings: Vec<ValidationError>,
    ) -> Self {
        Self::Finished {
            body,
            rows,
            reads,
            findings,
        }
    }

    /// **This as its gather reads it**: what the door's finish decided,
    /// or what the box scalar's `⊔` leaf's one gate run decided, read and
    /// not logged ([`topo::AtRestPolicy::leaf_census`]): a census verdict
    /// asks the door's gate nothing of its own, and each taker logs the
    /// gate's record ([`topo::take`]).
    ///
    /// # Errors
    ///
    /// [`ProductError::ProductInvalid`]: the gate's findings, where the
    /// `⊔`'s gate refused.
    fn censused(&self, tol: Tol) -> Result<DoorCensus<T>, ProductError> {
        match self {
            Self::Finished {
                body,
                rows,
                reads,
                findings,
            } => Ok(DoorCensus {
                body: T::Finished::clone(body),
                rows: rows.clone(),
                reads: reads.clone(),
                findings: findings.clone(),
            }),
            Self::AtItsGate {
                leaf,
                arrivals,
                table,
            } => {
                let run = T::leaf_census(leaf, tol).unwrap_or_else(|| {
                    unreachable!(
                        "a box scalar's `⊔` door holds its graft's replay, which its gate decides"
                    )
                });
                let topo::LeafCensus {
                    body,
                    rows,
                    findings,
                } = run.map_err(|findings| ProductError::ProductInvalid { findings })?;
                let (rows, reads) = arrivals.named(&body, table, rows);
                Ok(DoorCensus {
                    body: T::Finished::clone(&body),
                    rows,
                    reads,
                    findings,
                })
            }
        }
    }
}

impl<T: topo::AtRestPolicy + Decide> std::fmt::Debug for Census<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let Self {
            node,
            pieces: _,
            decided: _,
            record: _,
            mints: _,
            gates: _,
            verdict,
        } = self;
        f.debug_struct("Census")
            .field("node", node)
            .field("run", &verdict.get().is_some())
            .finish_non_exhaustive()
    }
}

impl<T: Decide + AtRestPolicy> Census<T> {
    /// The census of `node`'s door over `pieces`, holding what the
    /// door's finish decided where it finished its graft; its report is
    /// not yet read. Its gather reads its door's record, which the
    /// evaluator hands it when the door's scope closes
    /// ([`Self::door_closed`]).
    #[must_use]
    pub(crate) fn new(
        node: RecipeNodeId,
        pieces: Arc<crate::eval::Pieces<T>>,
        decided: Option<Decided<T>>,
    ) -> Self {
        Self {
            node,
            pieces,
            decided,
            record: std::sync::OnceLock::new(),
            mints: geom_core::sym::MintScope::owed(),
            gates: geom_core::sym::MintScope::owed(),
            verdict: std::sync::OnceLock::new(),
        }
    }

    /// **Test support: this census, its last piece carried past the
    /// session box**, so that its gather refuses: a door asks the box of
    /// what it assembles, and no document is known whose door stands and
    /// whose census refuses.
    #[cfg(any(test, feature = "test-support"))]
    #[must_use]
    pub fn with_a_piece_past_the_box(&self) -> Self {
        let past = T::from_f64(4.0 * geom_core::tolerance::SESSION_BOX_EXTENT);
        let motion =
            geom_core::RigidMotion::translation(geom_core::Vec3::new(past, T::zero(), T::zero()))
                .unwrap_or_else(|e| unreachable!("a finite translation is a motion: {e:?}"));
        let mut pieces = crate::eval::Pieces::clone(&self.pieces);
        for body in pieces
            .pieces
            .iter_mut()
            .rev()
            .take(1)
            .flat_map(|p| &mut p.bodies)
        {
            *body = body.as_ref().map(|body| {
                body.moved(&motion)
                    .unwrap_or_else(|e| unreachable!("two finite motions compose: {e:?}"))
            });
        }
        let census = Self::new(self.node, Arc::new(pieces), None);
        if let Some(record) = self.record.get() {
            census.door_closed(record);
        }
        census
    }

    /// **The door has closed with `record`**: its node's record, which
    /// the census's gather reads as the record of the value its pieces
    /// are pieces of. Written once, by the evaluator, on every census
    /// at the door ([`crate::eval::Carry::door_closed`]), when the node
    /// is evaluated; a node served from a store or a prior is not
    /// written again, and its census holds the record of the run that
    /// made it, which is the record its serving scope closes with
    /// (`geom_core::sym::serve`).
    ///
    /// # Panics
    ///
    /// Where the census already holds another record: one census
    /// shared by two values of one node that closed with different
    /// records (two members of a family, which share a node), which no
    /// op builds: each member's door builds its own census, and a node
    /// reads no member of its own family.
    pub(crate) fn door_closed(&self, record: &Arc<geom_core::sym::NodeRecord>) {
        // The `⊔`'s own gate, where a box scalar's leaf runs it later, runs
        // in the door's scope as this census does.
        if let Some(Decided::AtItsGate { leaf, .. }) = &self.decided {
            T::leaf_door_closed(leaf, record, self.gates);
        }
        let held = self.record.get_or_init(|| Arc::clone(record));
        if **held != **record {
            unreachable!(
                "{:?}'s census was handed two records of its door",
                self.node
            )
        }
    }

    /// **Every census at this door held inside its pieces**, at any
    /// depth, depth first in piece order: each is reported where this
    /// one is ([`assemble_gathers`]).
    #[must_use]
    pub fn nested(&self) -> Vec<Arc<Self>> {
        self.pieces
            .pieces
            .iter()
            .filter_map(|piece| piece.carry.census_at(self.node))
            .flat_map(|census| core::iter::once(Arc::clone(census)).chain(census.nested()))
            .collect()
    }

    /// **The door's verdict**: run the first time it is asked for and
    /// kept, with what running it decided, which this reader holds as
    /// every other does ([`Census`]).
    ///
    /// A refusal is not kept: where it is asked for again it is read
    /// again, and refuses and logs again (a `⊔` leaf's gate refusal is
    /// kept by its replay, [`topo::AtRestPolicy::leaf_census`], and read
    /// again unlogged).
    /// `tol` is the run's one committed tolerance, the one the door's
    /// finish ran at ([`Tol`] is a witness of it), so the verdict kept is
    /// the one every reader in the run asks for.
    ///
    /// # Errors
    ///
    /// [`ProductError`]'s graft, at-rest and lineage refusals over the
    /// door's pieces.
    pub fn verdict<P: crate::program::ProfilePayload>(
        &self,
        doc: &Doc<P>,
        tol: Tol,
    ) -> Result<&Product<T>, ProductError> {
        let kept = self.verdict.get().map(|kept| (kept, &kept.decided));
        let derived = geom_core::k_stats::serve_or_derive(kept, || {
            let Some(record) = self.record.get() else {
                unreachable!(
                    "{:?}'s census was asked for its verdict before its door closed",
                    self.node
                )
            };
            // The gate is asked inside the census's own scope: its record
            // is then part of the one every reader rests on, and not of
            // the reader's that happened to ask first. It logs nothing here
            // at any scalar: each taker logs the gate.
            self.mints.node([], || {
                let decided = self
                    .decided
                    .as_ref()
                    .map(|decided| decided.censused(tol))
                    .transpose()?;
                census_of(doc, (self.node, record), &self.pieces, decided, tol)
            })
        });
        match derived {
            Got::Held(kept) => {
                geom_core::sym::rest_on(&kept.left);
                Ok(&kept.product)
            }
            Got::Derived((product, left), decided) => {
                let counted = Counted {
                    product: product?,
                    decided,
                    left: Arc::new(left),
                };
                // Two first readers at once each run it, to one answer and
                // one log, so whichever is kept is the other's.
                Ok(&self.verdict.get_or_init(|| counted).product)
            }
        }
    }
}

/// **A door's census over its pieces** ([`Census`]): each piece one
/// arrival (each member of a family piece its own), named as the door
/// keys it by the piece's read, carrying the records its own door kept
/// where one did.
fn census_of<P: crate::program::ProfilePayload, T: Decide + AtRestPolicy>(
    doc: &Doc<P>,
    (node, record): (RecipeNodeId, &Arc<geom_core::sym::NodeRecord>),
    pieces: &Arc<crate::eval::Pieces<T>>,
    decided: Option<DoorCensus<T>>,
    tol: Tol,
) -> Result<Product<T>, ProductError> {
    #[cfg(debug_assertions)]
    GATHERS.with(|gathers| gathers.set(gathers.get().saturating_add(1)));
    // A read assembled twice keys its pieces' names alike, so each such
    // name is a tie over those pieces, as the door's own table names it.
    let repeated = |read: crate::VarId| pieces.pieces.iter().filter(|p| p.read == read).count() > 1;
    let mut next = std::collections::BTreeMap::new();
    let mut sources: Vec<Source<T>> = Vec::new();
    for piece in &pieces.pieces {
        // A part's piece is read in the part's document, so it is the
        // door's, which censused it here. A piece of this document is
        // read through one of the door's operands, which resolves while
        // the door's value is this document's; a read that does not (a
        // kept census asked of a document edited inside its cone) is
        // the door's too.
        let at = match piece.through {
            Some(_) => node,
            None => doc.read_operation(piece.read).unwrap_or(node),
        };
        // Each piece's names as the door keys them, by its read.
        let keyed = if repeated(piece.read) {
            crate::names::repeated_member_view(pieces.by, piece.read, &piece.table, &mut next)
        } else {
            crate::names::member_view(pieces.by, piece.read, &piece.table)
        };
        let keyed = Arc::new(keyed.unwrap_or_else(|e| {
            unreachable!("a member's table keyed by its read stays a table: {e:?}")
        }));
        for (i, body) in piece.bodies.iter().enumerate() {
            // A place that is ∅ brings no body.
            let Some(body) = body else { continue };
            // Each member of a family brings its own carry; its records
            // are its body's.
            let carry = piece.carry.member(i);
            let ix = if piece.family {
                crate::names::narrow(i, crate::names::Numbered::OutputBody).unwrap_or_else(|e| {
                    unreachable!("piece {i} outlived its minting op's index refusal: {e}")
                })
            } else {
                0
            };
            sources.push(Source {
                node: at,
                var: piece.read,
                cited: cited(doc, at, piece.read),
                through: piece.through,
                ix,
                body: body.clone(),
                table: Arc::clone(&keyed),
                rows: Arc::clone(&carry.findings),
                censused: carry.censused,
            });
        }
    }
    let mut product = gather_sources(doc.id(), tol, (sources, record), decided)?;
    product.pieces = Some(Arc::clone(pieces));
    product.parts = pieces.pieces.iter().map(|piece| piece.carry.parts).sum();
    Ok(product)
}

/// **The gather of the body `var` reads** (D10 `[operations]`): for a
/// door that assembled pieces, its census, as the door kept it
/// ([`Census`]); for any other body, that body as the one source,
/// censused alone.
fn gather<P: crate::program::ProfilePayload, T: Decide + AtRestPolicy>(
    doc: &Doc<P>,
    evaluation: &Evaluation<T>,
    tol: Tol,
    var: crate::VarId,
) -> Result<Product<T>, ProductError> {
    #[cfg(debug_assertions)]
    GATHERS.with(|gathers| gathers.set(gathers.get().saturating_add(1)));
    if let Some(m) = crate::ident::mispaired(doc.id(), evaluation.document) {
        return Err(m.into());
    }
    if doc.pick(var).is_some() {
        return gather_pick(doc, evaluation, tol, var);
    }
    // The recipe's own refusal, before any value is read: a read whose
    // body is gone is absent, which is never skipped.
    let Some((node, port)) = doc
        .defined_by(var)
        .filter(|&(node, _)| doc.node(node).is_some())
    else {
        return Err(ProductError::StrandedProduct { read: var });
    };
    // A read in no space reads a body whose space is gone.
    if doc.space_of(var).is_none() {
        return Err(ProductError::StrandedProduct { read: var });
    }
    // A family evaluated once per member is read as the family of bodies
    // its port yields, through the one door (D10 `[repetition]`).
    let mut product = match evaluation
        .stand(node)
        .ok()
        .and_then(crate::eval::Stand::family)
    {
        Some(family) => gather_family(doc, tol, (node, var, port), family)?,
        None => gather_value(doc, evaluation, tol, (node, var, port))?,
    };
    product.document = doc.id();
    Ok(product)
}

/// **The product of one value's variable**: a door's own census where it
/// assembled pieces, else its bodies at the read's port — a split's port
/// its own half — each with what its carry holds.
fn gather_value<P: crate::program::ProfilePayload, T: Decide + AtRestPolicy>(
    doc: &Doc<P>,
    evaluation: &Evaluation<T>,
    tol: Tol,
    (node, var, port): (RecipeNodeId, crate::VarId, u8),
) -> Result<Product<T>, ProductError> {
    let value = evaluation.usable(node).map_err(ProductError::Read)?;
    let carry = &value.carry;
    Ok(match carry.census_at(node) {
        // A door that assembled pieces: its own census, as it kept it.
        Some(census) => census.verdict(doc, tol)?.fresh(),
        None => {
            let Some(bodies) = sources_of(value) else {
                return Err(ProductError::ReadRefused {
                    node,
                    kind: Box::new(crate::eval::no_body(value, node)),
                });
            };
            // A split's port is its own half.
            let half = matches!(doc.node(node), Some(crate::node::Node::Split { .. }))
                .then(|| SplitHalf::of_output_body(u32::from(port)))
                .flatten()
                .map(SplitHalf::output_body);
            let table = evaluation
                .shared_table_at(var)
                .unwrap_or_else(crate::names::empty);
            // A split's half brings its own carry, at its port: an empty
            // half holds none and shifts no other body onto it.
            let sources = bodies
                .into_iter()
                .filter(|(ix, ..)| half.is_none_or(|h| h == *ix))
                .map(|(ix, body, _, rows)| {
                    let member = carry.member(ix as usize);
                    Source {
                        node,
                        var,
                        cited: cited(doc, node, var),
                        through: None,
                        ix,
                        body,
                        table: Arc::clone(&table),
                        rows,
                        censused: member.censused,
                    }
                })
                .collect();
            sourced(doc.id(), tol, (sources, &value.sym), carry, &value.whole)?
        }
    })
}

/// **A product gathered from its sources**, all of one value whose
/// record is `read`, carrying the pieces and the part count of what it
/// was read from. The value keeps the gather in `whole`
/// ([`KeptGather`]).
fn sourced<T: Decide + AtRestPolicy>(
    document: crate::DocumentId,
    tol: Tol,
    (sources, read): (Vec<Source<T>>, &Arc<geom_core::sym::NodeRecord>),
    carry: &crate::Carry<T>,
    whole: &KeptGather<T>,
) -> Result<Product<T>, ProductError> {
    let mut product = whole.gathered(document, tol, (sources, read))?;
    product.pieces = carry.pieces.clone();
    product.parts = carry.parts;
    Ok(product)
}

/// **The product of a family's variable** (D10 `[repetition]`): the
/// family of bodies its port yields ([`crate::eval::FamilyResult::bodies`],
/// the one door), each body at its place, named in the family's one
/// table, each bringing the records its own member kept. An empty place
/// (a boolean member's empty result, a split member's empty half)
/// contributes no body and shifts no later place: a family is many
/// copies, and one empty copy is not an empty product (Ev, PR 7938,
/// 2026-12-02).
fn gather_family<P: crate::program::ProfilePayload, T: Decide + AtRestPolicy>(
    doc: &Doc<P>,
    tol: Tol,
    (node, var, port): (RecipeNodeId, crate::VarId, u8),
    family: &crate::eval::FamilyResult<T>,
) -> Result<Product<T>, ProductError> {
    let bodies = family
        .bodies(port)
        .map_err(|kind| ProductError::ReadRefused {
            node,
            kind: Box::new(kind),
        })?;
    let table = bodies.names.shared_table();
    let sources = bodies
        .places
        .iter()
        .enumerate()
        .filter_map(|(i, place)| Some((i, place, place.body.as_ref()?)))
        .map(|(i, place, body)| {
            let ix = crate::names::narrow(i, crate::names::Numbered::OutputBody)
                .unwrap_or_else(|e| unreachable!("place {i} outlived its family's naming: {e}"));
            Source {
                node,
                var,
                cited: cited(doc, node, var),
                through: None,
                ix,
                body: body.clone(),
                table: Arc::clone(&table),
                rows: Arc::clone(&place.carry.findings),
                censused: place.carry.censused,
            }
        })
        .collect();
    sourced(
        doc.id(),
        tol,
        (sources, &family.sym),
        &bodies.carry,
        &family.whole,
    )
}

/// **The product a pick reads** ([`crate::VarDef::Pick`]): the piece its
/// path reaches in its copy's value, standing where its holder stands,
/// gathered as a body read whole is — its bodies (a family's each at its
/// place), its names, and what it carries. A pick whose copy is gone, or
/// whose path reaches no piece (a path into an instance's part, which the
/// edit door does not walk), reads no body.
fn gather_pick<P: crate::program::ProfilePayload, T: Decide + AtRestPolicy>(
    doc: &Doc<P>,
    evaluation: &Evaluation<T>,
    tol: Tol,
    var: crate::VarId,
) -> Result<Product<T>, ProductError> {
    if doc.space_of(var).is_none() {
        return Err(ProductError::StrandedProduct { read: var });
    }
    let (piece, holder) = picked(doc, evaluation, var)?;
    let whole = match holder {
        crate::eval::Stand::Value(value) => &value.whole,
        crate::eval::Stand::Family(family) => &family.whole,
    };
    let carry = &piece.carry;
    let node = doc
        .operation_of(var)
        .unwrap_or_else(|| unreachable!("a pick that reached a piece reads a live copy"));
    let sources = piece
        .bodies
        .iter()
        .enumerate()
        .filter_map(|(i, body)| Some((i, body.as_ref()?)))
        .map(|(i, body)| {
            let ix = crate::names::narrow(i, crate::names::Numbered::OutputBody)
                .unwrap_or_else(|e| unreachable!("piece body {i} outlived its place refusal: {e}"));
            let member = carry.member(i);
            Source {
                node,
                var,
                cited: cited(doc, node, var),
                through: None,
                ix,
                body: body.clone(),
                table: Arc::clone(&piece.table),
                rows: Arc::clone(&member.findings),
                censused: member.censused,
            }
        })
        .collect();
    let mut product = sourced(doc.id(), tol, (sources, holder.sym()), carry, whole)?;
    product.document = doc.id();
    Ok(product)
}

/// **The piece the pick `var` reads**, walked from its copy's value by
/// the path it reaches ([`Doc::pick_path`], a pick of a pick's composed)
/// ([`crate::eval::Pieces::piece`]), and that copy's value, whose
/// record the pick's gather reads and which keeps the gather.
fn picked<'e, P, T: Decide + AtRestPolicy>(
    doc: &Doc<P>,
    evaluation: &'e Evaluation<T>,
    var: crate::VarId,
) -> Result<(&'e crate::eval::Piece<T>, crate::eval::Stand<'e, T>), ProductError> {
    let stranded = || ProductError::StrandedProduct { read: var };
    let Some((copy, path)) = doc.pick_path(var) else {
        unreachable!("asked of a pick")
    };
    let node = doc
        .defined_by(copy)
        .map(|(node, _)| node)
        .filter(|&node| doc.node(node).is_some())
        .ok_or_else(stranded)?;
    // A value's pieces, or a family's (its members' together).
    let holder = evaluation.stand(node).map_err(ProductError::Read)?;
    let mut pieces = holder.carry().pieces.as_deref();
    let mut reached = None;
    for &step in &path {
        let piece = pieces
            .and_then(|held| held.piece(step))
            .ok_or_else(stranded)?;
        pieces = piece.carry.pieces.as_deref();
        reached = Some(piece);
    }
    Ok((reached.ok_or_else(stranded)?, holder))
}

/// One grafted source: the source, and its graft's key bridge.
type Grafted<'s, T> = (&'s Source<T>, Arc<topo::GraftKeys>);

/// Why a grafted source's position among a product's inputs fits a `u32`
/// ([`crate::names::to_u32`]): each grafts at least one solid into the
/// product's body, whose arena numbers its solids within `u32`.
pub(crate) const GRAFTED_WITHIN_U32: &str = "a product's grafted source: each grafts at least \
                                             one solid into the product's body, whose arena \
                                             numbers its solids within u32";

/// [`gather_into`] as a scope of its own in the symbolic session: the
/// gather runs after the nodes, in no node's scope, and what it
/// decides is the product's, on the product ([`Product::sym`]).
///
/// Every door hands it the sources of ONE value (the read value, a
/// family read whole, the copy a pick walks, a door's pieces), so the
/// scope reads that value's record, `read`, and nothing else
/// (ERROR-DESIGN E12: the value it gathers feeds it). With one record
/// there is no order to keep.
fn gather_sources<T: Decide + AtRestPolicy>(
    document: crate::DocumentId,
    tol: Tol,
    (sources, read): (Vec<Source<T>>, &Arc<geom_core::sym::NodeRecord>),
    decided: Option<DoorCensus<T>>,
) -> Result<Product<T>, ProductError> {
    let (product, record) = geom_core::sym::apart(|| {
        geom_core::sym::reads([read]);
        gather_into(document, tol, sources, decided)
    });
    product.map(|mut product| {
        product.sym = Arc::new(record);
        product
    })
}

/// **What a gathered source is cited as**: the part, where `node`
/// places one, and otherwise its read.
fn cited<P: crate::program::ProfilePayload>(
    doc: &Doc<P>,
    node: RecipeNodeId,
    var: crate::VarId,
) -> crate::coincide::CitedInput {
    match doc.node(node) {
        Some(crate::node::Node::InstantiatePart { doc_ref, .. }) => {
            crate::coincide::CitedInput::Part(*doc_ref)
        }
        _ => crate::coincide::CitedInput::Read(var),
    }
}

/// **The last gather of a value read whole, and what it was made from**
/// ([`crate::eval::NodeValue`]'s and [`crate::eval::FamilyResult`]'s
/// `whole`): a body no door assembled is grafted and censused where it is
/// read, and the census is over the whole of it, so the value keeps the
/// result for the next evaluation that reuses the value. A door's own
/// census is kept by [`Census`].
///
/// **It is compared, and no key of the value**: half of what a gather
/// reads is the asker's (which variable reads the value, and at which of
/// a split's halves or a copy's pieces), so it answers only for the
/// sources it was made from ([`GatheredFrom::is_from`]). A refusal is
/// not kept: it is read again.
///
/// It keeps one, the last asked. A landing gathers what the product slot
/// reads and nothing else through here (an assembly's pieces are its
/// door's [`Census`]), so two reads of one value replace each other when
/// the slot moves from one to the other, and not at each landing.
pub(crate) struct KeptGather<T: topo::AtRestPolicy + Decide>(
    std::sync::Mutex<Option<GatheredFrom<T>>>,
);

/// A gather, with everything [`gather_sources`] read to make it.
struct GatheredFrom<T: topo::AtRestPolicy + Decide> {
    document: crate::DocumentId,
    sources: Vec<Source<T>>,
    read: Arc<geom_core::sym::NodeRecord>,
    product: Product<T>,
    /// What gathering it decided, for each later reader's log.
    decided: geom_core::k_stats::Replayable,
}

impl<T: topo::AtRestPolicy + Decide> GatheredFrom<T> {
    /// Whether these are the sources it was made from.
    fn is_from(
        &self,
        document: crate::DocumentId,
        sources: &[Source<T>],
        read: &geom_core::sym::NodeRecord,
    ) -> bool {
        self.document == document
            && *self.read == *read
            && self.sources.len() == sources.len()
            && self.sources.iter().zip(sources).all(|(a, b)| a.same(b))
    }
}

impl<T: topo::AtRestPolicy + Decide> Default for KeptGather<T> {
    fn default() -> Self {
        Self(std::sync::Mutex::new(None))
    }
}

/// A cache, no part of the value: it says nothing of what it holds.
impl<T: topo::AtRestPolicy + Decide> std::fmt::Debug for KeptGather<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("KeptGather")
    }
}

impl<T: Decide + AtRestPolicy> KeptGather<T> {
    /// **[`gather_sources`] of `sources`**, the one kept where it was
    /// made from the same and its decisions, relogged, are what making it
    /// here would log ([`geom_core::k_stats::serve_or_derive`]).
    fn gathered(
        &self,
        document: crate::DocumentId,
        tol: Tol,
        (sources, read): (Vec<Source<T>>, &Arc<geom_core::sym::NodeRecord>),
    ) -> Result<Product<T>, ProductError> {
        // A symbolic session and a shape report are written as a decision
        // is taken, so a gather handed over writes them nothing: under
        // either it is made where it is read.
        if !geom_core::sym::decisions_are_thread_portable() {
            return gather_sources(document, tol, (sources, read), None);
        }
        // Every write is one whole gather, so a lock a panic poisoned
        // holds a gather or none.
        let kept = || {
            self.0
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
        };
        let held = kept()
            .as_ref()
            .filter(|held| held.is_from(document, &sources, read))
            .map(|held| (held.product.fresh(), held.decided.clone()));
        let (product, decided) = held.unzip();
        let held = product.zip(decided.as_ref());
        // Gathered outside the lock, as [`Census::verdict`] is decided:
        // two readers at once may both gather, to one answer.
        let (product, decided) = match geom_core::k_stats::serve_or_derive(held, || {
            gather_sources(document, tol, (sources.clone(), read), None)
        }) {
            Got::Held(product) => return Ok(product),
            Got::Derived(product, decided) => (product?, decided),
        };
        *kept() = Some(GatheredFrom {
            document,
            sources,
            read: Arc::clone(read),
            product: product.fresh(),
            decided,
        });
        Ok(product)
    }
}

/// [`gather`] over its sources: grafted, gated, carried and
/// censused, each source its own group.
///
/// It is handed no document, only the id it stamps: what it reads is in
/// its sources, which [`GatheredFrom::is_from`] compares.
fn gather_into<T: Decide + AtRestPolicy>(
    document: crate::DocumentId,
    tol: Tol,
    sources: Vec<Source<T>>,
    decided: Option<DoorCensus<T>>,
) -> Result<Product<T>, ProductError> {
    // Pass 2: the graft, one call per SOURCE BODY, in list order. A
    // source holding N solids goes through as one call: the keyed graft
    // is the N-solid door (#381), and its per-entity bridge is total
    // over the source however many solids it spans, so the carries
    // below are the same code for N as for 1.
    let mut aggregate = topo::Assembled::new();
    // The gather computes in its first non-empty source's frame
    // ([`crate::eval::Framed::computing_among`]), and grafts each into it
    // through its own placement ([`crate::eval::Framed::graft_into`]).
    let frame = crate::eval::Framed::computing_among(
        sources
            .iter()
            .map(|source| &source.body)
            .filter(|body| body.body().solids().next().is_some()),
    )
    .map_or(crate::eval::Frame::Own, |first| first.frame().clone());
    let mut grafted: Vec<Grafted<'_, T>> = Vec::with_capacity(sources.len());
    for source in &sources {
        let Source { node, body, .. } = source;
        // An empty source contributes nothing; the graft door refuses a
        // solidless body, so the skip is here rather than there.
        if body.body().solids().next().is_none() {
            continue;
        }
        // A source is read, not taken: its body as it stands, or mapped
        // into the product's frame as construction state. The aggregate
        // is what finishes, once, below.
        let keys = crate::eval::Framed::graft_into(&frame, &mut aggregate, body, tol).map_err(
            |e| match e {
                crate::eval::GraftIn::Graft(source) => ProductError::Graft {
                    node: *node,
                    source,
                },
                // The image is the aggregate's data: past the box, it is
                // the aggregate that stands there.
                crate::eval::GraftIn::Moved(findings) => ProductError::ProductInvalid { findings },
                crate::eval::GraftIn::Motion(e) => ProductError::Frame {
                    node: *node,
                    kind: Box::new(crate::eval::NodeErrorKind::Motion(e)),
                },
                crate::eval::GraftIn::Carry(refusal) => ProductError::ContactLineage {
                    node: *node,
                    what: crate::eval::GraftIn::lost(&refusal),
                },
            },
        )?;
        grafted.push((source, Arc::new(keys)));
    }

    // The graft's finish, ONCE, on the aggregate — before any name is
    // carried, so a product that is not a finished body refuses as that
    // before any naming collision is read. The census over this product
    // reads the finished body and pays the census alone.
    let (aggregate, recorded_rows, recorded_findings) = match decided {
        // A door that finished this graft decided it: its body is these
        // bits under these keys (a graft is a function of its sources in
        // their order), and the gather reads what its gate decided, the
        // rows as the door's value lists them, each arrival the copy at
        // its place. The gather's own graft is what the keys below are
        // read off, so the two are held to one arena here.
        Some(DoorCensus {
            body,
            rows,
            reads,
            findings,
        }) => {
            if !same_keys(aggregate.body(), &body) {
                unreachable!(
                    "a product's graft and the graft its `⊔` door finished mint the same keys: \
                     every name, record and census row below is keyed through the first \
                     onto the second"
                )
            }
            (body, Recorded::Named(rows, reads), findings)
        }
        // Each source's records rode the aggregate across the key bridge
        // its graft minted, each citing the source by its position among
        // the product's inputs ([`topo::Assembled::graft_finished`]); the
        // census runs inside the finish and records each touch between
        // two arrivals (`topo::AtRestPolicy::finish_assembled`, D1
        // (iii)), mated or not, which the `unproven-coincidence` check
        // reads and the door proves by its mate where one rests the
        // pair; the rest is what the at-rest check reports
        // ([`Product::census`]).
        None => {
            let topo::Censused {
                body,
                rows,
                findings,
            } = T::finish_assembled(aggregate, tol)
                .map_err(|findings| ProductError::ProductInvalid { findings })?;
            (body, Recorded::Kernel(rows), findings)
        }
    };
    // Each graft is one arrival of the product's census.
    let groups: std::collections::BTreeMap<topo::SolidKey, u32> = grafted
        .iter()
        .enumerate()
        .flat_map(|(input, (_, keys))| {
            let input = crate::names::to_u32(input, GRAFTED_WITHIN_U32);
            keys.solids().iter().map(move |&solid| (solid, input))
        })
        .collect();
    let groups = Arc::new(groups);

    // Pass 3: the carries, per grafted source, each across the key
    // bridge its graft minted: the source's name rows, its contact
    // records, and the findings below it.
    let mut names = NameTable::new();
    let mut cited_inputs: Vec<crate::coincide::CitedInput> = Vec::new();
    let mut solid_copies: Vec<SolidOrigin> = Vec::new();
    let mut carried_interference: Vec<crate::checks::at_rest::CarriedInterference> = Vec::new();
    let mut carried_at_rest: Vec<crate::checks::at_rest::CarriedAtRestFinding> = Vec::new();
    let mut tie_rows = CarriedRows::default();
    let mut copies: Vec<GatheredCopy<T>> = Vec::with_capacity(grafted.len());
    for (
        Source {
            node,
            var,
            cited,
            through,
            ix,
            body,
            table,
            rows,
            censused: _,
        },
        keys,
    ) in &grafted
    {
        solid_copies.extend(keys.solids().iter().map(|&solid| SolidOrigin {
            node: *node,
            output: *ix,
            solid,
        }));
        copies.push(GatheredCopy {
            node: *node,
            var: *var,
            through: *through,
            output: *ix,
            body: body.clone(),
            keys: Arc::clone(keys),
        });
        carry_names(&mut tie_rows, table, *node, *ix, keys);
        // Each source's records cite the source by its position among
        // the product's inputs, which names the read it entered through:
        // the copy's records are its body's, in their order.
        cited_inputs.push(cited.clone());
        // A part's census findings carry verbatim too, spelled in its
        // own document, each reported once per part row, by the first
        // route in gather order (`once_per_part_row`).
        crate::checks::at_rest::once_per_part_row(
            &mut carried_interference,
            rows.interference.iter().cloned(),
        );
        crate::checks::at_rest::once_per_part_row(
            &mut carried_at_rest,
            rows.at_rest.iter().cloned(),
        );
    }
    // The name carry's second half, after the last source: every
    // carried row, narrowed ONCE over all of them (`carry_names`). A tie
    // whose candidates the document separated into different SOURCES is
    // one tie of the product — the product holds both faces — and this
    // is where that is written, because no single source can see it.
    //
    // A refusal here names the node that MINTED the colliding name
    // rather than a piece: every repeated pair refused in the carry
    // above, so what is left belongs to no one piece.
    if let Err(e) = tie_rows.finish(&mut names) {
        unreachable!(
            "two copies carried one name, {e:?}: a copy's names are qualified by its placement"
        )
    }
    // Each touch between copies names its cells as the census reads
    // them: in its copy, as that copy's placement output names it.
    // The flush pairs between copies are rows of their own, which no
    // record cites (`topo::AtRestPolicy::flush_at_rest`).
    let flush = match geom_core::Band::linear(tol) {
        Ok(band) => T::flush_at_rest(&aggregate, &|solid| groups.get(&solid).copied(), band, tol),
        Err(error) => topo::FlushAtRest {
            findings: vec![ValidationError::Band { error }],
            ..topo::FlushAtRest::default()
        },
    };
    // The census's rows number from 0, so a record it minted cites its
    // row of `coincidences`; the flush rows follow, which no record
    // cites.
    let mut coincidences = match recorded_rows {
        Recorded::Named(rows, reads) => {
            // The door's arrival `k` is the gather's copy `k`: one graft
            // of one source list, in its order.
            if copies.len() != reads.len()
                || copies
                    .iter()
                    .zip(&reads)
                    .any(|(copy, &read)| copy.var != read)
            {
                unreachable!(
                    "a door's census names {} arrivals, entered through {reads:?}, and its \
                     gather grafts {} copies",
                    reads.len(),
                    copies.len()
                )
            }
            crate::checks::at_rest::of_copies(&copies, rows)
        }
        Recorded::Kernel(rows) => {
            crate::checks::at_rest::copy_rows(&aggregate, &names, &copies, rows)
        }
    };
    coincidences.extend(crate::checks::at_rest::copy_rows(
        &aggregate, &names, &copies, flush.rows,
    ));
    let mut census = recorded_findings;
    topo::with_flush_findings(&mut census, flush.findings);
    // A meeting inside one arrival a door already decided is that
    // door's (D10 `[assertions]`): a `⊔`'s pieces were censused at its
    // own door, and an instance's copy at its part's. The kernel's
    // census has no group scope, so it still computes such a meeting;
    // this door discards what it found there.
    let decided: std::collections::BTreeSet<u32> = grafted
        .iter()
        .enumerate()
        .filter(|(_, (source, ..))| source.censused)
        .map(|(group, _)| crate::names::to_u32(group, GRAFTED_WITHIN_U32))
        .collect();
    if !decided.is_empty() {
        census.retain(|finding| {
            crate::checks::at_rest::finding_group(&*aggregate, &groups, finding)
                .is_none_or(|group| !decided.contains(&group))
        });
    }
    Ok(Product {
        sym: Arc::default(),
        document,
        body: aggregate,
        frame,
        names,
        coincidences,
        cited_inputs,
        census,
        solid_copies,
        copies,
        gap_assertions: Vec::new(),
        carried_interference,
        carried_at_rest,
        assembles: Vec::new(),
        pieces: None,
        parts: 0,
    })
}

/// **The census rows a gather reads**: named off the door's value, or
/// as its own finish decided them.
enum Recorded {
    /// A door's, as its value lists them ([`Decided`]), and the read
    /// each of its arrivals entered through.
    Named(Vec<crate::checks::at_rest::ArrivalRow>, Vec<crate::VarId>),
    /// The gather's own finish's.
    Kernel(Vec<topo::OwnRow>),
}

/// One body the gather will graft: the operation that contributed it,
/// the read it entered through, the output-body index it occupies in
/// that read's value (the index its name rows are keyed by), the body,
/// its name table, its contact records, the at-rest findings it
/// carries from the documents below, and whether its meetings are
/// already decided.
#[derive(Clone)]
struct Source<T: topo::AtRestPolicy + Decide> {
    node: RecipeNodeId,
    var: crate::VarId,
    /// What the gather cites it as ([`cited`]), which reads its node.
    cited: crate::coincide::CitedInput,
    /// The instance a part's piece entered through
    /// ([`crate::eval::Piece::through`]).
    through: Option<RecipeNodeId>,
    ix: u32,
    body: crate::eval::Framed<T>,
    table: Arc<NameTable>,
    rows: Arc<crate::checks::at_rest::CarriedFindings>,
    /// Whether a door already decided the meetings inside it
    /// ([`crate::Carry::censused`]).
    censused: bool,
}

impl<T: topo::AtRestPolicy + Decide> Source<T> {
    /// **Whether two sources read off one value are one**: the same
    /// place read, with the same names and findings, each by its `Arc`.
    ///
    /// Two fields follow from the rest, and are not compared. `body` is
    /// the one the value holds at that place: a value is never written
    /// again, and a variable's output or pick never re-pointed. `cited`
    /// is the read, or the part's pinned reference, which is in the
    /// content key an instance's value is served at.
    fn same(&self, other: &Self) -> bool {
        // Destructured, so a field added to `Source` is compared here or
        // does not compile.
        let Self {
            node,
            var,
            cited: _,
            through,
            ix,
            body: _,
            table,
            rows,
            censused,
        } = self;
        (*node, *var, *through, *ix, *censused)
            == (
                other.node,
                other.var,
                other.through,
                other.ix,
                other.censused,
            )
            && Arc::ptr_eq(table, &other.table)
            && Arc::ptr_eq(rows, &other.rows)
    }
}

/// One body-denoting source as [`sources_of`] hands it back: output
/// index, body, the records keyed in that body's arena, and the
/// declaration rows keyed in the same arena.
pub(crate) type Source0<T> = (
    u32,
    crate::eval::Framed<T>,
    Arc<ContactRecords>,
    Arc<crate::checks::at_rest::CarriedFindings>,
);

/// Re-keys one grafted body's name rows onto the aggregate: the same
/// stable names, pointing at the entities the graft minted. Body index
/// on the product side is 0 — the product is ONE body.
///
/// The KEY MAP is this function's own — it is the graft's descendant
/// map, plus the product's rule that a piece body-row does not carry
/// (see `product_named`: the product's own body is nobody's piece
/// body). What a carried row may collide with is not: that is
/// [`crate::names::CarriedRows`], the accumulate-then-narrow mechanism
/// the emitters share, so the aggregate table narrows a tie by the one
/// rule every other table narrows by.
fn carry_names(
    rows: &mut CarriedRows,
    from: &NameTable,
    node: RecipeNodeId,
    ix: u32,
    keys: &topo::GraftKeys,
) {
    let carried = rows.carry(from, ix, |key| {
        let image = match key {
            EntityKey::Body => return None,
            EntityKey::Face(f) => keys.face(f).map(EntityKey::Face),
            EntityKey::Edge(e) => keys.edge(e).map(EntityKey::Edge),
            EntityKey::Vertex(v) => keys.vertex(v).map(EntityKey::Vertex),
        };
        let Some(image) = image else {
            unreachable!(
                "{node:?}: the gather's graft has no image for {key:?}; {}",
                crate::names::GRAFT_TOTAL
            )
        };
        Some(image)
    });
    if let Err(e) = carried {
        unreachable!(
            "{node:?} carried a name twice, {e:?}: a copy's names are qualified by its placement"
        )
    }
}

/// Whether two bodies hold the same solid, face, edge and vertex keys,
/// in order: what two grafts of the same sources in the same order
/// leave. It compares keys only, not what they name.
fn same_keys<T: geom_core::Real>(a: &Body<T>, b: &Body<T>) -> bool {
    a.solids().map(|(k, _)| k).eq(b.solids().map(|(k, _)| k))
        && a.faces().map(|(k, _)| k).eq(b.faces().map(|(k, _)| k))
        && a.edges().map(|(k, _)| k).eq(b.edges().map(|(k, _)| k))
        && a.vertex_points()
            .map(|(k, _)| k)
            .eq(b.vertex_points().map(|(k, _)| k))
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::{ProductError, ProductErrorKind};
    use crate::eval::NodeStanding;
    use crate::node::RecipeNodeId;
    use crate::sentence::Staged;

    /// One error per [`ProductError`] arm, and one per standing under
    /// [`ProductError::Read`] — a CENSUS, not a sample: every payload
    /// this error carries is constructible from here (keys, ids,
    /// `&'static str`, empty finding lists, and one unit arm of the
    /// kernel's own refusal), so no arm is left unbuilt.
    fn every_arm() -> Vec<ProductError> {
        let node = RecipeNodeId::new(0, test_utils::refusal::tagged(3));
        let through = RecipeNodeId::new(0, test_utils::refusal::tagged(1));
        vec![
            ProductError::EvaluationOfAnotherDocument {
                expected: crate::ident::DocumentId::derive("expected"),
                found: crate::ident::DocumentId::derive("found"),
            },
            ProductError::Read(NodeStanding::NotInDocument { node }),
            ProductError::Read(NodeStanding::Failed { node }),
            ProductError::Read(NodeStanding::Poisoned { node, through }),
            ProductError::Read(NodeStanding::Members { node }),
            ProductError::ReadRefused {
                node,
                kind: Box::new(crate::eval::NodeErrorKind::EmptyOperand { input: node }),
            },
            ProductError::EmptyProduct,
            ProductError::StrandedProduct {
                read: crate::VarId::new(0, test_utils::refusal::tagged(1)),
            },
            ProductError::ProductOutsideWorld {
                read: crate::VarId::new(0, test_utils::refusal::tagged(1)),
            },
            ProductError::Frame {
                node,
                kind: Box::new(crate::eval::NodeErrorKind::Motion(
                    geom_core::RigidMotionError::NonFinite(geom_core::MotionPart::Product),
                )),
            },
            ProductError::Graft {
                node,
                source: Box::new(topo::BooleanError::UnrepresentableResult),
            },
            ProductError::ProductInvalid {
                findings: topo::NotFinished::for_tests(vec![
                    topo::ValidationError::NegativeVolume {
                        solid: topo::SolidKey::default(),
                    },
                ]),
            },
            ProductError::ContactLineage { node, what: "face" },
        ]
    }

    /// **The phantom direction, closed by the compiler; the pairing
    /// direction, closed by construction.**
    ///
    /// [`ProductError::kind`] is exhaustive over the ERROR, so an arm
    /// added there reds this crate. `label` below is exhaustive over
    /// the KIND, so a variant added to [`ProductErrorKind`] alone reds
    /// HERE, by name, in the crate that owns both — rather than in
    /// whatever downstream crate next maps the enum.
    ///
    /// Neither exhaustiveness objects to an arm PROJECTED to the wrong
    /// kind, which type-checks. That is what the errors below are for:
    /// each is built, projected, and its kind's name compared with the
    /// class written beside it in [`every_arm`]'s order. The expected
    /// classes are literals, not a reading of the error: a census that
    /// derived them would restate the projection it checks. Two arms
    /// projected onto one kind fail it too, because the literals differ.
    ///
    /// The census is complete as measured: every arm of
    /// [`ProductError`] and every standing is built here, so no
    /// projection is unchecked today. What no guard closes is an arm
    /// added to the error LATER, projected onto an existing kind and
    /// left out of [`every_arm`] — neither exhaustiveness reds on that,
    /// and this row accuses no author of anything it has not measured.
    #[test]
    fn each_kind_has_an_arm_and_each_built_arm_projects_to_its_own_kind() {
        fn label(kind: ProductErrorKind) -> &'static str {
            match kind {
                ProductErrorKind::EvaluationOfAnotherDocument => "EvaluationOfAnotherDocument",
                ProductErrorKind::UnknownNode => "UnknownNode",
                ProductErrorKind::ReadFailed => "ReadFailed",
                ProductErrorKind::ReadPoisoned => "ReadPoisoned",
                ProductErrorKind::ReadRefused => "ReadRefused",
                ProductErrorKind::EmptyProduct => "EmptyProduct",
                ProductErrorKind::StrandedProduct => "StrandedProduct",
                ProductErrorKind::ProductOutsideWorld => "ProductOutsideWorld",
                ProductErrorKind::Frame => "Frame",
                ProductErrorKind::Graft => "Graft",
                ProductErrorKind::ProductInvalid => "ProductInvalid",
                ProductErrorKind::ContactLineage => "ContactLineage",
            }
        }
        let expected = [
            "EvaluationOfAnotherDocument",
            "UnknownNode",
            "ReadFailed",
            "ReadPoisoned",
            "ReadRefused",
            "ReadRefused",
            "EmptyProduct",
            "StrandedProduct",
            "ProductOutsideWorld",
            "Frame",
            "Graft",
            "ProductInvalid",
            "ContactLineage",
        ];
        let arms = every_arm();
        assert_eq!(
            arms.len(),
            expected.len(),
            "one expected class per built arm"
        );
        for (err, class) in arms.iter().zip(expected) {
            assert_eq!(
                label(err.kind()),
                class,
                "kind() projects each arm to its own kind: {err:?}"
            );
        }
    }

    /// **What this reads is the SET, and the set is what a bug moves.**
    ///
    /// [`ProductErrorKind::means_no_body`] is exhaustive over the KIND,
    /// so its answer for any one class is fixed the moment it compiles
    /// and asserting that answer alone names nothing. What is not fixed
    /// is which of the arms [`every_arm`] builds answer `true`. That
    /// set moves when an existing class is re-classified, and when
    /// [`ProductError::kind`] re-projects a built arm onto a class
    /// carrying the other answer — both red here, naming the arms that
    /// came back.
    ///
    /// **It is a floor, not a bijection, and the gap is the census's
    /// own.** A [`ProductError`] arm added under an EXISTING kind and
    /// left out of [`every_arm`] would read as no-body with nothing
    /// red anywhere: not here, because the roster never sees it; not at
    /// the predicate, which is exhaustive over the kind and not over
    /// the error; and not at [`ProductError::kind`], where projecting a
    /// new arm onto an existing kind compiles. That is exactly the hole
    /// `each_kind_has_an_arm_and_each_built_arm_projects_to_its_own_kind`
    /// states above, and no guard closes it: the roster is hand-written
    /// because stable Rust cannot enumerate an enum's variants, so a
    /// bijection is not available to be asserted. This row states what
    /// it has rather than what would be better.
    #[test]
    fn exactly_one_arm_reads_as_no_body() {
        let reads_no_body: Vec<String> = every_arm()
            .iter()
            .filter(|err| err.kind().means_no_body())
            .map(|err| format!("{err:?}"))
            .collect();
        assert_eq!(
            reads_no_body,
            vec![format!("{:?}", ProductError::EmptyProduct)],
            "an empty slot is the only gather refusal that is an absence \
             rather than a fault"
        );
    }

    /// **The stage word is written once.** Each arm's sentence is the
    /// gather's refusal without it, so a carrier that names the stage
    /// itself draws it bare, and the gather's own rendering opens with
    /// it exactly once.
    #[test]
    fn the_stage_word_opens_the_rendering_and_no_sentence() {
        for err in every_arm() {
            let sentence = err.sentence().to_string();
            assert!(
                !sentence.starts_with("product"),
                "the sentence is the refusal without its stage word: {sentence}"
            );
            assert_eq!(
                err.to_string().matches("product:").count(),
                1,
                "the rendering opens with the stage word once: {err}"
            );
        }
    }

    /// **A read with no value is refused with its standing**, under the
    /// gather's subject: the standing names the node, its state and the
    /// repair, so the gather adds only that the slot reads it.
    #[test]
    fn a_read_without_a_value_renders_its_standing() {
        let standing = NodeStanding::Poisoned {
            node: RecipeNodeId::new(0, test_utils::refusal::tagged(4)),
            through: RecipeNodeId::new(0, test_utils::refusal::tagged(2)),
        };
        assert_eq!(
            ProductError::Read(standing).to_string(),
            format!("product: the body the slot reads: {standing}")
        );
    }
}
