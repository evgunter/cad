//! **The at-rest check** (D10, Assertions; ASSEMBLY A5): what the
//! census at each `⊔` found between its arrivals, and what each operation
//! that reads the cells it made found against the other pieces, as the registry's
//! `AtRest` resident reports it, and the quieting rule's one home: the
//! rule that matches a holding assertion, and the mint of the assertion
//! a loud finding carries, which keeps only what that rule takes
//! ([`quieting`], `could_quiet`).
//!
//! The census decides each pair of arrivals apart, in contact,
//! overlapping or undecided, and nothing it finds refuses. A contact is
//! a row the `unproven-coincidence` lint reads ([`AtRestRow`]), quiet
//! under [`quiet_row`]. An overlap of two arrivals' material is an
//! [`InterferenceFinding`]: the census decides that two copies interfere
//! (a vertex of one strictly inside the other's material, an edge
//! piercing a face, or an in-plane crossing whose side test reads
//! `SameSide`), the check intersects the two copies, and each connected
//! solid of the result is one finding, named by the faces of the two
//! copies that bound it. An overlap the kernel cannot bound is one
//! [`Overlap::Unlocalized`] finding for the pair, loud, which nothing
//! quiets. An operation that adds material to one piece of its operand says
//! of its own output what that material overlaps ([`Overlap::Added`]), loud
//! and quieted by nothing too. Every other verdict is a pair the census could not look at
//! ([`AtRestEvidence`]): loud, unquietable, and never refusing (CHECKS
//! DS6).
//!
//! **What quiets an interference** (`quiet_verdicts`): a holding
//! assertion that reads a `Gap`'s output directly, over an opposed pair
//! of faces of the two copies, admitting only negative values (`≤ b` or
//! `= b`, `b` decided negative), whose two faces both bound the overlap,
//! and between whose carriers the overlap lies, which the kernel's
//! boolean decides (`beyond`). **What quiets an unproven row**
//! ([`quiet_row`]): a holding `= 0` over the measure that says what it
//! decided, an at-rest row's or an operation's alike: a `Gap` between
//! its two cells for a contact, a flush pair or a tangency, read on
//! their sides at whatever dimension they are, and a `Distance` between
//! the poses read off them, or the split's tool, for a coincidence of
//! poses. Both read the assertion's verdict,
//! never its measure's value, and an assertion speaks for nothing but
//! its own site: every other finding is loud.
//!
//! A part is one copy of the document instantiating it, and its own
//! census decided the meetings inside that copy: those findings are the
//! part's, carried up and reported as the part's ([`CarriedInterference`],
//! [`CarriedAtRestFinding`]). A census reading as one arrival a body whose
//! doors decided meetings inside it (every one, for a `⊔`'s or an
//! instance's copy; those between two pieces, for a split's side or a
//! shell's) discards what it finds of those
//! ([`crate::eval::DecidedPairs`]).

use crate::say;
use crate::sentence;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use geom_core::k_stats::decide;
use geom_core::{Band, Decide, Margin, Sign, Tol};
use topo::{AtRestPolicy, Body, FaceKey, SolidKey, ValidationError};

use crate::VarId;
use crate::doc::Doc;
use crate::eval::{Evaluation, ValuePayload};
use crate::measure::{AssertionRelation, AssertionVerdict, MeasurePrimitive};
use crate::names::{EntityKey, EntityRef, Entry, NameTable, StableName};
use crate::node::{Node, RecipeNodeId};
use crate::product::{GatheredCopy, Product};

use super::quieting::{CountedBody, OpposedPair, Quieting, QuietingRef, Reference};

mod carried;

pub use carried::{
    AtRestRow, CarriedAtRestFinding, CarriedCoincidence, CarriedCoincidenceRows, CarriedFindings,
    CarriedInterference, PinnedDoc, Route, RouteHop,
};
pub(crate) use carried::{DocInterference, DocRows, PartRow, Pinned, carried_findings};

/// What to do about material an operation adds to one piece that reaches
/// another, or may.
pub(super) const ADDED_RECOURSE: &str = "Recourse: move one piece clear of the other, or make what \
     the operation adds smaller: a fillet's radius, a chamfer's distance, a draft's angle";

/// **Why the at-rest check could not look** (CHECKS DS6): one finding,
/// loud, unquietable, and refusing at no severity, since what the check
/// could not judge is not something the document said.
#[derive(Debug, Clone, PartialEq)]
pub enum AtRestEvidence {
    /// A pair between two arrivals the census had no lane for or left
    /// undecided, or a touch between them it could not clear (kept as a
    /// finding, not a row: [`topo::record_at_rest`]); or such a pair of a
    /// cell a split or a shell made and another solid of its result
    /// ([`topo::MadeRead::unread`]). The census's own verdict.
    NoLane(ValidationError),
    /// Whether material that an operation added to one piece of its operand
    /// reaches another piece was not decided ([`topo::MadeRead::undecided`]).
    /// Both faces are named in the operation's output.
    AddedUndecided {
        /// A face the operation made that bounds the material it added.
        added: FaceSite,
        /// A face of the other piece.
        reached: FaceSite,
    },
    /// The gathered body fails a check of its own structure or geometry.
    Malformed(ValidationError),
    /// A touch or an overlap inside one arrival that no carried record
    /// backs and no carried finding matches, or a stale record: the
    /// arrival's door's defect, found again by the census here.
    InsideArrival(ValidationError),
    /// A `⊔` the product does not read whose operands did not gather.
    NotGathered(crate::product::ProductRefusal),
    /// A node of a part refused at a cap, so what the part would report
    /// off it, or off what reads it, is not known. Only an instance holds
    /// it, as [`Self::Carried`]: in the part itself the refusal stands on
    /// the node.
    CapReached {
        /// The refused node.
        node: RecipeNodeId,
        /// Its refusal. Where the node is an instance, the work that ran
        /// out is a node's further down, the last that this carries
        /// ([`crate::NodeErrorKind::carried_chain`]).
        refusal: crate::NodeRefusal,
        /// The cap that it reached ([`crate::NodeErrorKind::capped`]).
        capped: geom_core::descent::Capped,
    },
    /// A part's could-not-look finding, crossed with its route.
    Carried(Box<CarriedAtRestFinding>),
}

// The kernel's own verdict, forwarded verbatim and ended at rest, the
// door the check reads it at: its tier-3′ messages end in their own
// recourse.
impl crate::spoken::Say for AtRestEvidence {
    fn say(&self, f: &mut crate::Sentence, by: crate::spoken::Speaker<'_>) -> core::fmt::Result {
        match self {
            Self::NoLane(error) | Self::Malformed(error) | Self::InsideArrival(error) => {
                // reads-at: at_rest — the at-rest check's evidence, read at its door
                write!(f, "{}", error.render(geom_brep::recourse::Reading::AtRest))
            }
            Self::AddedUndecided { added, reached } => {
                let name = |s: &FaceSite| sentence!(s.copy.said_by(by).name(&s.face));
                say!(
                    f,
                    "whether the material that ",
                    super::copy_said(added.copy, by),
                    " adds at ",
                    name(added),
                    " reaches another piece, at ",
                    name(reached),
                    ", was not decided. ",
                    ADDED_RECOURSE
                )
            }
            Self::NotGathered(refusal) => say!(
                f,
                "its operands do not gather: ",
                crate::spoken::Said(refusal, by)
            ),
            Self::CapReached {
                node,
                refusal,
                capped,
            } => {
                f.node(by.node(*node))?;
                f.write_str(" is refused")?;
                if let Some(level) = refusal.kind().carried_chain().last() {
                    f.write_str(", because ")?;
                    f.node(level.speaker(by).node(level.node))?;
                    if let Some(part) = level.document.doc_ref() {
                        write!(f, " of document {}", part.id)?;
                    }
                    f.write_str(" is")?;
                }
                write!(
                    f,
                    ": {}. {}",
                    capped.ran_out(),
                    crate::sentence::Recourse(capped.lever())
                )
            }
            Self::Carried(row) => say!(f, crate::spoken::Said(&**row, by)),
        }
    }
}

impl AtRestEvidence {
    /// **What could not be checked**, in the words a headline opens a
    /// finding with: the evidence's own sentence is why.
    pub(crate) fn unread(&self) -> &'static str {
        match self {
            Self::NoLane(_) => "whether two of its bodies overlap is undecided",
            Self::AddedUndecided { .. } => {
                "whether material it adds to one piece overlaps another is undecided"
            }
            Self::Malformed(_) => "the body it puts together does not pass validation",
            Self::InsideArrival(_) => "whether one of its bodies overlaps itself is undecided",
            Self::NotGathered(_) => "its operands do not gather",
            Self::CapReached { .. } => "a node ran out of its allowed work",
            Self::Carried(row) => row.finding.unread(),
        }
    }
}

/// The evidence where no document is at hand.
impl core::fmt::Display for AtRestEvidence {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        crate::spoken::display_said(self, crate::spoken::Speaker::TAG, f)
    }
}

/// **One census's verdicts, read** ([`reading`]): the interference
/// findings between its arrivals, and what it could not look at.
pub(crate) struct Reading {
    pub(crate) interference: Vec<InterferenceFinding>,
    pub(crate) could_not_look: Vec<AtRestEvidence>,
}

/// **One could-not-look finding, and what it is of**: the read of the
/// body the census was taken over, as the check reports it
/// ([`super::FindingSubject::Census`]), or the refused node's output, for
/// [`AtRestEvidence::CapReached`]. What a part's could-not-look finding
/// crosses its instance's seam as, where the evidence alone names no `⊔`.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct CouldNotLook {
    pub(crate) read: VarId,
    pub(crate) evidence: AtRestEvidence,
}

impl crate::spoken::Say for CouldNotLook {
    fn say(&self, f: &mut crate::Sentence, by: crate::spoken::Speaker<'_>) -> core::fmt::Result {
        say!(
            f,
            by.read(self.read),
            ": ",
            crate::spoken::Said(&self.evidence, by)
        )
    }
}

/// **What the at-rest check reads of `doc`'s own censuses**, one entry
/// each: the product's, where the document has one, then each door's the
/// product does not read ([`Product::assembles`]), in whatever space it
/// is, by the read each is over. A door whose operands did not gather is
/// one could-not-look finding, and one that holds no body is no entry.
///
/// The check reports these, and a part's instance carries them across
/// the seam as the part's own report. What a document's parts carried
/// up is no census of its own ([`carried_findings`]).
///
/// Then what each door that reads the cells it made could not read, and
/// what the material it added does to another piece
/// ([`crate::eval::NodeValue`]'s `unread` and `added`), against that door's output, whoever reads it.
pub(crate) fn own_readings<'p, P: crate::program::ProfilePayload, T: LocalizeLane>(
    doc: &'p Doc<P>,
    evaluation: &'p Evaluation<T>,
    product: Option<&'p Product<T>>,
    assembles: &'p [crate::product::AssembleGather<T>],
    tol: Tol,
) -> impl Iterator<Item = (VarId, Reading)> + 'p {
    doc.product()
        .zip(product)
        .map(|(read, product)| (read, Ok(product)))
        .into_iter()
        .chain(
            assembles
                .iter()
                .map(|door| (door.var, door.gather.as_deref())),
        )
        .filter_map(move |(read, gather)| {
            let reading = match gather {
                Ok(product) => reading(doc, product, tol),
                Err(refusal) if refusal.kind().means_no_body() => return None,
                Err(refusal) => Reading {
                    interference: Vec::new(),
                    could_not_look: vec![AtRestEvidence::NotGathered(refusal.clone())],
                },
            };
            Some((read, reading))
        })
        .chain(doc.ids().into_iter().flat_map(move |id| {
            let (unread, added) = evaluation.stand(id).map_or_else(
                |_| (Vec::new(), Vec::new()),
                |stand| (stand.unread(), stand.added()),
            );
            let unread = unread.into_iter().filter_map(move |(port, error)| {
                let reading = Reading {
                    interference: Vec::new(),
                    could_not_look: vec![AtRestEvidence::NoLane(error)],
                };
                Some((doc.output(id, port)?, reading))
            });
            unread.chain(added.into_iter().map(AddedReading::reading))
        }))
}

/// **The nodes of `evaluation` that a cap refused**: one finding for each
/// node whose refusal is a reached cap ([`crate::NodeErrorKind::capped`]),
/// as [`AtRestEvidence::CapReached`], in evaluation order. Every report
/// that a part makes is read off the nodes that have a value, so without it
/// a cap would turn a finding into silence.
///
/// *Not yet:* a refusal that names no cap is not said, and a larger factor
/// can answer one of those (`geom_brep::OffsetFitError::IdleAtWall`):
/// `work/atrest/a-host-says-nothing-of-what-a-part-refuses-outside-its-product.md`.
///
/// A node that a refused one poisoned adds nothing, as the refusal is the
/// one to answer.
pub(crate) fn cap_readings<P: crate::program::ProfilePayload, T: Decide + topo::AtRestPolicy>(
    doc: &Doc<P>,
    evaluation: &Evaluation<T>,
) -> Vec<CouldNotLook> {
    let refused = evaluation.order.iter().filter_map(|&node| {
        // A poisoned node answers with the error of the one that failed.
        let error = evaluation.node_error(node).filter(|e| e.node == node)?;
        let capped = error.kind.capped()?;
        let read = doc.first_output(node).unwrap_or_else(|| {
            // A host is told nothing of an assertion that a part refuses,
            // so passing this one over would lose it.
            unreachable!(
                "{node:?} reached a cap and defines no output: an assertion alone defines \
                 none, and it asks nothing that is allowed work"
            )
        });
        Some(CouldNotLook {
            read,
            evidence: AtRestEvidence::CapReached {
                node,
                refusal: error.kind.clone().into(),
                capped,
            },
        })
    });
    refused.collect()
}

/// **The at-rest check's reading of one gather**: the census's verdicts
/// as the gather kept them ([`Product::census`]), partitioned into the
/// interference between arrivals ([`partition`]) and the rest, each of
/// which is a could-not-look finding. A contact between arrivals
/// is not among the verdicts: the gather recorded it as a row.
///
/// An interference finding carries the pair an author writes a quieting
/// `Gap` over ([`OpposedPair`]) where the rule takes what they write
/// ([`written_pair`]), a family's copy by the name its member wraps.
pub(crate) fn reading<P: crate::program::ProfilePayload, T: LocalizeLane>(
    doc: &Doc<P>,
    product: &Product<T>,
    tol: Tol,
) -> Reading {
    let errors = product.census.clone();
    if errors.is_empty() {
        return Reading {
            interference: Vec::new(),
            could_not_look: Vec::new(),
        };
    }
    let band = Band::linear(tol).ok();
    let write = |outer, inner| written_pair(doc, product, outer, inner, band?);
    let (interference, rest) = partition(product, errors, tol, &write);
    let groups = copy_groups(&product.copies);
    let could_not_look = rest
        .into_iter()
        .map(|error| could_not_look(&product.body, &groups, error))
        .collect();
    Reading {
        interference,
        could_not_look,
    }
}

/// **Which could-not-look finding a census verdict is**: inside one
/// arrival, or a stale record of one ([`AtRestEvidence::InsideArrival`]);
/// a census verdict between arrivals, or placed in none
/// ([`AtRestEvidence::NoLane`]); or a finding about the gathered body's
/// own structure ([`AtRestEvidence::Malformed`]), an arc end off its
/// corner among them (two of the kernel's readings of one body
/// disagree).
///
/// A contradicted contact declaration between two arrivals is
/// `NoLane`: inside one arrival it is that arrival's door's record,
/// contradicted, but between two no door at rest declares a contact
/// (mates declare none), so it is a record the census could not square
/// with what it read, which nothing the document says can answer. A face
/// the census could not bound was examined against no other arrival, so
/// it is `NoLane` wherever the face is.
fn could_not_look<T: Decide>(
    body: &Body<T>,
    groups: &BTreeMap<SolidKey, u32>,
    error: ValidationError,
) -> AtRestEvidence {
    if matches!(error, ValidationError::StaleContactDeclaration { .. })
        || finding_group(body, groups, &error).is_some()
    {
        return AtRestEvidence::InsideArrival(error);
    }
    if topo::census_finding_solids(body, &error).is_some()
        || matches!(
            error,
            ValidationError::CensusEscalated { .. }
                | ValidationError::CensusUnsupported { .. }
                | ValidationError::CensusLaneUnsupported { .. }
                | ValidationError::CensusUndecidable { .. }
                | ValidationError::UnrecordedContact { .. }
        )
    {
        return AtRestEvidence::NoLane(error);
    }
    AtRestEvidence::Malformed(error)
}

geom_core::decisions! {
    /// **What the at-rest check decides of its own.**
    pub enum AtRestRead {
        /// The quieting rule's decision that a bound is negative.
        QuietBound,
        /// The contact quieting rule's decision that an assertion's
        /// bound is zero.
        QuietContactBound,
        /// The frame the beyond region is built on.
        BeyondFrame,
    }
}

/// **The row half of the quieting rule** (D10 `[assertions.quiet]`):
/// the first assertion, in document order, that quiets `row`, or `None`
/// when the row stays loud.
///
/// One rule for every row the lint reads, an at-rest row's or an
/// operation's: an at-rest row's cells are its arrivals', an
/// operation's row's the deciding node's input reads' (`[operations]`,
/// *Selections*), so a cell the result merged away is still selected
/// on its operand.
///
/// An assertion quiets a row when it relates a measure that says what
/// the row decided ([`saying`]) by `=` to a bound decided zero, read
/// directly, its verdict in `evaluation` is `Holds`, and its two
/// references are the row's two cells, each paired with the cell it
/// reads, in either order. A reference reads a cell where it is the
/// cell's read (or a pick of that read's piece) and the cell's name
/// there, or a pose read directly off such a cell of the kind the cell's
/// carrier has ([`pose_kind`]: an axis off a cylinder, a cone or a
/// torus, a centre off a sphere); it reads a split's tool where it is
/// the tool's read, whatever pose that is.
///
/// **Two axes one.** A coaxial row is said by the offset of one cell,
/// projected onto its own axis, from the other's axis, which two axes that
/// only meet do not have, so their `min distance = 0` quiets no coaxial row.
/// Either cell may be the one projected. The kernel decides the axes one
/// over the operation's parts, and a lean it reads as none there can be one
/// over a longer cell: then the other cell's offset reads, and says the row.
/// After an edit that tilts the axes until they only meet, the kernel
/// records the meeting instead, which their `min distance` says.
///
/// **Families.** An assertion whose reads reach an index is one
/// assertion per member (D10 `[assertions]`, "Families"), each by its
/// own verdict, and each member's reference names its cell as that
/// member reads it ([`member_name`]): the member at `k` quiets the row
/// over member `k`'s cell, and no other member's.
///
/// The rule matches cells, so another contact between the same two
/// reads stays loud, and it reads verdicts only, so an assertion that
/// failed or did not evaluate quiets nothing.
pub(crate) fn quiet_row<P, T>(
    doc: &Doc<P>,
    evaluation: &Evaluation<T>,
    row: &crate::coincide::NamedCoincidence,
    tol: Tol,
) -> Option<RecipeNodeId>
where
    P: crate::program::ProfilePayload,
    T: crate::mate::SolveScalar + topo::AtRestPolicy,
{
    let said = saying(row)?;
    let band = Band::linear(tol).ok()?;
    let kinds = match said.by {
        SaidBy::Gap | SaidBy::OnTool => None,
        SaidBy::PosesOne | SaidBy::AxesMeet => {
            let whole = crate::eval::View::of_evaluation(evaluation);
            Saying::pose_kinds(&said.read(doc, evaluation, &whole)?)
        }
    };
    let forms = said.forms(kinds)?;
    holding_measures(doc, evaluation).find_map(|held| {
        if held.relation != Quieting::RELATION
            || decide(AtRestRead::QuietContactBound, Margin::of(*held.bound), band)
                != Ok(Sign::Zero)
        {
            return None;
        }
        let reads = |(&var, &read): (&VarId, &CellRead)| {
            reference(doc, var)
                .iter()
                .any(|r| said.reads_cell(doc, r, &held.at, read))
        };
        (forms.iter())
            .any(|form| {
                form.kind() == held.primitive.kind()
                    && held
                        .primitive
                        .refs()
                        .into_iter()
                        .zip(form.refs())
                        .all(reads)
            })
            .then_some(held.id)
    })
}

/// **The assertion that would quiet `row`** (D10 `[assertions.quiet]`),
/// in `evaluation`, minted so that [`quiet_row`] takes it: of the
/// measures that say what the row decided ([`saying`]), over the row's
/// two cells in each order ([`Saying::forms`]), the first decided zero
/// at the site the rule decides a bound at ([`Saying::zeros`]), written
/// as an author writes it ([`Saying::minted`]): each cell a selection of
/// its name in its read, a family member's by the name its member wraps.
/// The mint keeps a writing only where the rule's own test
/// ([`Saying::reads_cell`]) reads it as the row's two cells, and, for a
/// writing whose reads reach an index, only where every member of the
/// family it is reads zero: an assertion one of whose members is
/// violated is no recourse.
///
/// `None` where no such assertion exists: a cell the measure has no form
/// for, a name that does not resolve, a measure read non-zero, two
/// members of one family (an assertion reading both reads them by
/// indexed reads, which the rule matches no cell by), a family some
/// member of which does not read zero. Such a row's finding never
/// refuses (CHECKS DS6), and its recourse offers no assertion.
pub(crate) fn quieting<P, T>(
    doc: &Doc<P>,
    evaluation: &Evaluation<T>,
    row: &crate::coincide::NamedCoincidence,
    tol: Tol,
) -> Option<Quieting>
where
    P: crate::program::ProfilePayload,
    T: crate::mate::SolveScalar + topo::AtRestPolicy,
{
    let band = Band::linear(tol).ok()?;
    let said = saying(row)?;
    // A tool that repeats has no plane at the document's own values:
    // each order that says the row is put to every member instead.
    let tool = said.cells.iter().any(|c| matches!(c, RowCell::Tool(_)));
    let forms = match said.zeros(doc, evaluation, &evaluation.env, band, tol) {
        Some(read) => read,
        None if tool => said.forms(None)?,
        None => return None,
    };
    forms
        .iter()
        .find_map(|form| said.minted(doc, evaluation, form, band, tol))
}

/// **An assertion's reference, as the rule can read it**: the variable
/// itself, which reads a split's tool where it is the tool's read,
/// whatever pose that is; and, where it is a selection of one name in a
/// body read plainly or a pose read directly off one
/// (`eval::read_directly_off`), that selection and pose. An indexed read
/// is no selection the rule reads, but for a member read at its binder's
/// own key (`xs[k]` inside `{k in xs: …}`, [`Doc::reads_own_member`]),
/// which is the member the assertion stands at, as a plain read is.
fn reference<P: crate::program::ProfilePayload>(doc: &Doc<P>, var: VarId) -> Vec<QuietingRef> {
    let selected = |var: VarId| {
        let select = doc
            .selection(var)
            .filter(|select| !select.body.is_indexed() || doc.reads_own_member(&select.body))?;
        let [name] = select.names.as_slice() else {
            return None;
        };
        Some((select.body.read, name.clone()))
    };
    let entity = match selected(var) {
        Some((read, name)) => Some(QuietingRef::entity(read, name, None)),
        None => crate::eval::read_directly_off(doc, var).and_then(|(cell, kind)| {
            let (read, name) = selected(cell)?;
            Some(QuietingRef::entity(read, name, Some(kind)))
        }),
    };
    std::iter::once(QuietingRef::variable(var))
        .chain(entity)
        .collect()
}

/// **What says a row** ([`saying`]), its two cells, and the role a split's
/// tool is read through.
struct Saying {
    by: SaidBy,
    cells: [RowCell; 2],
    tool_role: Option<crate::pose::PoseRole>,
}

/// **The language a row is said in** ([`saying`]): which measures over its
/// two cells, held to zero, say what it decided ([`Saying::forms`]).
#[derive(Clone, Copy, Debug, PartialEq)]
enum SaidBy {
    /// The cells meet: their `gap`.
    Gap,
    /// The cell lies on the split's tool: their `gap` or their `distance`.
    OnTool,
    /// The cells' poses are one: a centre on an axis, or two axes one line.
    PosesOne,
    /// The cells' axes meet, each the endless line.
    AxesMeet,
}

/// **One reference of a measure that says a row**: which of the row's two
/// cells it reads, and the pose it reads off it, `None` for the cell itself.
#[derive(Clone, Copy, Debug, PartialEq)]
struct CellRead {
    cell: usize,
    pose: Option<crate::VarKind>,
}

/// A measure over the row's cells.
type Form = MeasurePrimitive<CellRead>;

/// **A cell of a row, or a reference of an assertion**: an entity's
/// read and its name there, or the read of the tool a split cuts with.
#[derive(Clone, Debug, PartialEq)]
enum RowCell {
    Entity(VarId, StableName),
    Tool(VarId),
}

impl RowCell {
    /// Whether this reference reads the row's `cell`: a tool by its read,
    /// an entity by its read, or by a pick of that read's piece, whose
    /// name for the cell is keyed by each `⊔` the pick's path walks
    /// through, by the read that piece entered it by.
    fn reads<P>(&self, doc: &Doc<P>, cell: &Self) -> bool {
        match (self, cell) {
            (Self::Tool(a), Self::Tool(b)) => a == b,
            (Self::Entity(body, name), Self::Entity(read, own)) => {
                if body == read {
                    return name == own;
                }
                doc.pick(*body).is_some_and(|pick| {
                    pick.placement == *read
                        && pick
                            .of
                            .iter()
                            .try_fold(own, |held, &step| keyed_by(held, step))
                            == Some(name)
                })
            }
            _ => false,
        }
    }
}

/// **A row's entity cells, read as a measure reads its references**: in
/// one computing frame (`Framed::computing_among`), each off its own
/// body, the other's data taken through their relative motion
/// (`crate::eval::Seat`).
struct ReadCells<'e, T: topo::AtRestPolicy + Decide> {
    cells: Vec<(crate::eval::Seat<'e, T>, EntityRef)>,
    computing: &'e crate::eval::Framed<T>,
}

impl Saying {
    /// The row's entity cells read ([`ReadCells`]), each name resolved
    /// in `whole`, `evaluation`'s view; `None` where a name does not
    /// resolve or a frame refuses to read, which is no assertion either.
    fn read<'e, P: crate::program::ProfilePayload, T: Decide + topo::AtRestPolicy>(
        &self,
        doc: &Doc<P>,
        evaluation: &'e Evaluation<T>,
        whole: &crate::eval::View<'_, T>,
    ) -> Option<ReadCells<'e, T>> {
        let mut framed = Vec::with_capacity(2);
        for (i, cell) in self.cells.iter().enumerate() {
            let RowCell::Entity(read, name) = cell else {
                continue;
            };
            let slot = crate::OperandSlot::Measured(crate::MeasureVerb::Gap, u8::try_from(i).ok()?);
            let at = crate::eval::resolve_name(doc, whole, slot, *read, name, |error| {
                crate::eval::NodeErrorKind::SelectResolve {
                    slot,
                    var: *read,
                    reference: 0,
                    error,
                }
            })
            .ok()?;
            let body = crate::eval::reference_body_in(doc, evaluation, slot, *read, at).ok()?;
            framed.push((body, at.1));
        }
        let computing = crate::eval::Framed::computing_among(framed.iter().map(|(f, _)| *f))?;
        let cells = framed
            .iter()
            .map(|(f, ent)| Some((computing.seat(f).ok()?, *ent)))
            .collect::<Option<Vec<_>>>()?;
        Some(ReadCells { cells, computing })
    }

    /// **The measures that say the row, each over the row's two cells in
    /// each order.** What [`quiet_row`] matches a holding assertion against
    /// and [`quieting`] mints the first of that reads zero.
    ///
    /// Two axes that are one line are said by the offset of the stretch of
    /// one beside its own cell from the other, so a pair that only meet, or
    /// lean apart along the cell, do not say it. A centre on an axis is said
    /// by its offset, which is also the two's `min distance`. `kinds` are the
    /// poses the two cells' carriers have ([`Self::pose_kinds`]); `None` for
    /// a row said of poses without them.
    fn forms(&self, kinds: Option<[crate::VarKind; 2]>) -> Option<Vec<Form>> {
        use crate::VarKind as K;
        use crate::measure::{OffsetOf, PairMeasure as M};
        let whole = |cell| CellRead { cell, pose: None };
        let orders = [[0, 1], [1, 0]];
        let over = |verbs: &[M]| {
            (verbs.iter())
                .flat_map(|&verb| orders.map(|[i, j]| verb.over(whole(i), whole(j))))
                .collect()
        };
        let posed = || {
            let kinds = kinds?;
            Some([0, 1].map(|cell| CellRead {
                cell,
                pose: Some(kinds[cell]),
            }))
        };
        Some(match self.by {
            SaidBy::Gap => over(&[M::Gap]),
            SaidBy::OnTool => over(&[M::Gap, M::Distance]),
            SaidBy::AxesMeet => {
                let poses = posed()?;
                if poses.iter().any(|p| p.pose != Some(K::Axis)) {
                    return None;
                }
                orders
                    .map(|[i, j]| M::MinDistance.over(poses[i], poses[j]))
                    .to_vec()
            }
            SaidBy::PosesOne => {
                let poses = posed()?;
                let mut forms = Vec::new();
                for [i, j] in orders {
                    let (a, b) = (poses[i], poses[j]);
                    match (a.pose, b.pose) {
                        (Some(K::Axis), Some(K::Axis)) => forms.push(MeasurePrimitive::Offset {
                            of: OffsetOf::Project {
                                of: whole(i),
                                onto: a,
                            },
                            from: b,
                        }),
                        (Some(K::Point), Some(K::Axis)) => {
                            forms.insert(0, M::Offset.over(a, b));
                            forms.push(M::MinDistance.over(a, b));
                        }
                        (Some(K::Axis), Some(K::Point)) => forms.push(M::MinDistance.over(a, b)),
                        _ => forms.push(M::Distance.over(a, b)),
                    }
                }
                forms
            }
        })
    }

    /// **The pose each of the row's two cells has** ([`pose_kind`]); `None`
    /// where one has none, as a split's tool.
    fn pose_kinds<T: Decide + topo::AtRestPolicy>(
        read: &ReadCells<'_, T>,
    ) -> Option<[crate::VarKind; 2]> {
        let [a, b] = read.cells.as_slice() else {
            return None;
        };
        Some([pose_kind::<T>(a)?, pose_kind::<T>(b)?])
    }

    /// **The one test both halves of the rule read**: whether the
    /// reference `r`, as the member at `at` of its assertion's family
    /// reads it, reads the row's cell as `form` does: the cell, or the pose
    /// of it that the form reads. A variable reads the row's tool
    /// where it is the tool's read, whatever pose that is; an entity
    /// reads a cell where its pose is the form's and the selection, named as
    /// that member names it ([`member_name`]), reads the cell
    /// ([`RowCell::reads`]). [`quiet_row`] asks it of a holding
    /// assertion's references, [`Self::minted`] of the references it
    /// writes.
    fn reads_cell<P: crate::program::ProfilePayload>(
        &self,
        doc: &Doc<P>,
        r: &QuietingRef,
        at: &crate::names::MemberAt,
        form: CellRead,
    ) -> bool {
        let posed = match &r.0 {
            Reference::Read(_) | Reference::Body(_) => true,
            Reference::Entity { pose, .. } => *pose == form.pose,
        };
        posed && cell_of(doc, r, at).reads(doc, &self.cells[form.cell])
    }

    /// **The measures that say the row ([`Self::forms`]) and read zero** at
    /// the site the rule decides a bound at, the cells resolved and read as
    /// the measure resolves and reads them ([`crate::eval::resolve_name`]):
    /// each as the form reads it, a split's tool as its plane against the row's other cell (a vertex as its
    /// point, a line edge by its two ends, each carried into the space
    /// the plane is read in), read in `env` (the member's, for a tool
    /// that repeats). `None` where a cell does not read.
    fn zeros<P, T>(
        &self,
        doc: &Doc<P>,
        evaluation: &Evaluation<T>,
        env: &crate::expr::VarEnv<T>,
        band: Band,
        tol: Tol,
    ) -> Option<Vec<Form>>
    where
        P: crate::program::ProfilePayload,
        T: crate::mate::SolveScalar + topo::AtRestPolicy,
    {
        use crate::eval::measure::{Carrier, Pose};
        let whole = crate::eval::View::of_evaluation(evaluation);
        let read = self.read(doc, evaluation, &whole)?;
        let tool = self.cells.iter().enumerate().find_map(|(i, c)| match c {
            RowCell::Tool(tool) => Some((i, *tool)),
            RowCell::Entity(..) => None,
        });
        let forms = self.forms(Self::pose_kinds(&read))?;
        // A split's row: its cell, and its tool's plane.
        let on_tool: Option<[Carrier<'_, T>; 2]> = if let Some((t, tool)) = tool {
            let [(seat, ent)] = read.cells.as_slice() else {
                return None;
            };
            // The row's cell in the space the tool's plane is read in: a
            // vertex as a point, a line edge lying on the plane by its
            // two ends.
            let cell = match crate::eval::measure::carrier_of(*seat, *ent, band) {
                Carrier::Point { at, .. } => Carrier::Pose {
                    pose: Pose::Point(read.computing.point_in_space(at)),
                    beside: None,
                },
                Carrier::Line {
                    dir,
                    ends: Some([start, end]),
                    cell,
                } => Carrier::Line {
                    dir: read.computing.dir_in_space(dir),
                    ends: Some([start, end].map(|p| read.computing.point_in_space(p))),
                    cell,
                },
                _ => return None,
            };
            let roled = crate::pose::RoleRead {
                read: tool,
                role: self.tool_role,
            };
            let plane = crate::eval::read_pose(P::evaluable(doc)?, &whole, roled, env, tol).ok()?;
            let plane = Carrier::Pose {
                pose: Pose::of(&plane)?,
                beside: None,
            };
            Some(if t == 0 { [plane, cell] } else { [cell, plane] })
        } else {
            None
        };
        let carrier = |form: &CellRead| {
            if let Some(carriers) = &on_tool {
                return Some(carriers[form.cell].clone());
            }
            let (seat, ent) = read.cells.get(form.cell)?;
            match form.pose {
                Some(pose) => crate::eval::read_off_cell(*seat, *ent, pose, band).ok(),
                None => Some(crate::eval::measure::carrier_of(*seat, *ent, band)),
            }
        };
        let value = |form: &Form| match form.reads() {
            crate::measure::MeasureReads::Pair {
                measure,
                refs: [a, b],
            } => crate::eval::measure::value_of(measure, &carrier(a)?, &carrier(b)?, band).ok(),
            crate::measure::MeasureReads::Stretch { of, onto, from } => {
                let (seat, ent) = read.cells.get(of.cell)?;
                let part = [(*seat, vec![EntityKey::face(ent.key)?])];
                let (onto, from) = (carrier(onto)?, carrier(from)?);
                crate::eval::measure::offset_of_projection(&part, &onto, &from, band).ok()
            }
            crate::measure::MeasureReads::Solids { .. }
            | crate::measure::MeasureReads::Diameter { .. } => None,
        };
        let zero = |form: &Form| {
            value(form).and_then(|value| sign_as(value, AtRestRead::QuietContactBound, band))
                == Some(Sign::Zero)
        };
        Some(forms.into_iter().filter(zero).collect())
    }

    /// **The assertion that holds `form` to zero, as an author writes
    /// it**, where the rule takes it ([`quieting`]): each cell a
    /// selection of its name in its read, or the tool's read; a cell
    /// whose name is a member's of its read's family, by the name the
    /// member wraps, which a selection of the family read plainly holds
    /// and each member of the assertion reads as its own (D10
    /// `[assertions]`, "Families"). Kept only where some member of the
    /// assertion reads the row's two cells by [`Self::reads_cell`], and
    /// every other member's two cells read zero by the same measure, as
    /// the same poses.
    fn minted<P, T>(
        &self,
        doc: &Doc<P>,
        evaluation: &Evaluation<T>,
        form: &Form,
        band: Band,
        tol: Tol,
    ) -> Option<Quieting>
    where
        P: crate::program::ProfilePayload,
        T: crate::mate::SolveScalar + topo::AtRestPolicy,
    {
        let written = |read: &CellRead| match &self.cells[read.cell] {
            RowCell::Tool(var) => QuietingRef::variable(*var),
            RowCell::Entity(body, name) => {
                QuietingRef::entity(*body, written_name(doc, *body, name), read.pose)
            }
        };
        let claimed = form.map(written);
        let members = members_of::<P, T>(doc, &claimed.refs())?;
        let reads = || claimed.refs().into_iter().zip(form.refs());
        let reads_row = |at: &crate::names::MemberAt| {
            reads().all(|(reference, &read)| self.reads_cell(doc, reference, at, read))
        };
        if !members.iter().any(|(at, _)| reads_row(at)) {
            return None;
        }
        // Each member reads its own cells, and a repeated tool its own
        // plane: the row's reading stands for none of them.
        for (at, env) in members.iter().filter(|(_, env)| env.is_some()) {
            let mut cells = self.cells.clone();
            for (reference, read) in reads() {
                cells[read.cell] = cell_of(doc, reference, at);
            }
            let member = Saying { cells, ..*self };
            let env = env.as_ref().unwrap_or(&evaluation.env);
            if !member
                .zeros(doc, evaluation, env, band, tol)?
                .contains(form)
            {
                return None;
            }
        }
        Some(Quieting::minted(claimed))
    }
}

/// **The name an author selects a cell named `name` in `read` by**: the
/// name a family member's `Member` segment wraps, where `name` is one of
/// `read`'s family's members, which a selection of the family read
/// plainly holds and each member reads as its own; else `name`. A guess
/// each mint keeps only where the rule reads it back.
fn written_name<P: crate::program::ProfilePayload>(
    doc: &Doc<P>,
    read: VarId,
    name: &StableName,
) -> StableName {
    match name.path.as_slice() {
        [crate::names::RoleSeg::Member { of, .. }] if doc.operation_of(read) == Some(name.node) => {
            let plain: &StableName = of;
            plain.clone()
        }
        _ => name.clone(),
    }
}

/// **The cell a reference reads, as the member at `at` of its
/// assertion's family reads it**: a variable as the tool it would be, an
/// entity as its read's cell named as that member names it
/// ([`member_name`]).
fn cell_of<P: crate::program::ProfilePayload>(
    doc: &Doc<P>,
    r: &QuietingRef,
    at: &crate::names::MemberAt,
) -> RowCell {
    match &r.0 {
        // A body is no cell of a row: it is read as a tool, which a row's
        // cell is never one of by a body's variable.
        Reference::Read(_) | Reference::Body(_) => RowCell::Tool(r.read()),
        Reference::Entity { read, name, .. } => {
            RowCell::Entity(*read, member_name(doc, *read, name, at))
        }
    }
}

/// **The members of the assertion these references make**: one per
/// member of the indices their reads reach together (D10
/// `[repetition]`, a selection by its body read, a variable read as it
/// is by itself), each as its values for those indices and the
/// environment it evaluates in; one, empty and with no environment of
/// its own, where they reach none. `None` where two of the indices are
/// unrelated, which no assertion reads, or a count does not evaluate.
#[allow(clippy::type_complexity)] // a member and its environment
fn members_of<P: crate::program::ProfilePayload, T: Decide>(
    doc: &Doc<P>,
    references: &[&QuietingRef],
) -> Option<Vec<(crate::names::MemberAt, Option<crate::expr::VarEnv<T>>)>> {
    let mut reached = BTreeSet::new();
    for r in references {
        let read = r.read();
        reached.extend(doc.var_reach(read).chain()?.iter().copied());
    }
    let chain = crate::repetition::Reach::new(doc)
        .order(&reached)
        .chain()?
        .to_vec();
    if chain.is_empty() {
        return Some(vec![(Vec::new(), None)]);
    }
    doc.member_envs::<T>(&chain)
        .map(|member| {
            let member = member.ok()?;
            let at = chain
                .iter()
                .zip(&member.at)
                .map(|(&index, &value)| Some((index, u32::try_from(value).ok()?)))
                .collect::<Option<_>>()?;
            Some((at, Some(member.env)))
        })
        .collect()
}

/// **The pose a cell's carrier has**, as a coincidence of poses reads
/// it: an axis off a cylinder, a cone or a torus, a centre off a sphere;
/// `None` for any other cell. A spheroid, a spindle and an elliptic cylinder, which have
/// an axis, are left out: no pair of faces is decided on one's axis or
/// centre, so no row names it.
fn pose_kind<T: Decide + topo::AtRestPolicy>(
    (seat, ent): &(crate::eval::Seat<'_, T>, EntityRef),
) -> Option<crate::VarKind> {
    let body = seat.body();
    use geom::SurfaceKind as S;
    let EntityKey::Face(face) = ent.key else {
        return None;
    };
    match topo::readback::face_carrier_kind(body, face).ok()? {
        S::Cylinder | S::Cone | S::Torus => Some(crate::VarKind::Axis),
        S::Sphere => Some(crate::VarKind::Point),
        _ => None,
    }
}

/// **The sign a `Gap` assertion's measure reads over two carriers**,
/// decided as `read`: the value the measure reports
/// ([`crate::eval::measure::gap_value`]), `None` where it refuses or
/// the decision does. Both halves of the quieting rule ask it of a pair
/// an assertion could be written over.
fn gap_sign_as<T: geom_brep::ScalarLanes>(
    outer: &crate::eval::measure::Carrier<'_, T>,
    inner: &crate::eval::measure::Carrier<'_, T>,
    read: AtRestRead,
    band: Band,
) -> Option<Sign> {
    sign_as(
        crate::eval::measure::gap_value(outer, inner, band).ok()?,
        read,
        band,
    )
}

/// The sign of a measure's `value`, decided as `read`; `None` where it is
/// undecided, and then no assertion over it is known to hold.
fn sign_as<T: Decide>(value: T, read: AtRestRead, band: Band) -> Option<Sign> {
    decide(read, Margin::of(value), band).ok()
}

/// **What says what a row decided** (D10 `[assertions.quiet]`): the
/// measures an assertion relates to zero, over the row's two cells; `None` for a row no assertion says.
///
/// A `Gap = 0` over two faces read on their sides says they touch,
/// opposed, or lie one on the other, aligned, so it says what a row
/// decided where that is that its two cells meet, rest flush or touch
/// tangent. A coincidence of the poses read off the two cells (an axis off
/// a cylinder, a cone or a torus, a centre off a sphere) is said by how far
/// one stands from the other: a centre's `offset` from the axis, or the
/// `offset` from one axis of the other projected onto beside its own cell.
/// That two axes meet is said by their `min distance`. A `Gap = 0` or a `Distance = 0`
/// between a split's tool and a vertex or a line edge says the cell
/// lies on it. By
/// the kinds of row the kernel decides:
///
/// | site | relation | what says it |
/// |---|---|---|
/// | `PlaneLadder`, `CarrierLadder` | `SameOpposite` (glue), `SameOriented` (flush) | `Gap` over the two faces |
/// | `CensusAtRest` | `SameOpposite`, `SameOriented`, `OnCarrier` | `Gap` over the two cells |
/// | `VertexFusion` | `OnCarrier`, `Meet` of two cells | `Gap` over the two cells |
/// | `MintedEdgesMeet` | `Meet` of two cells | `Gap` over the two cells: the record's two faces, which meet where the edges minted on them meet |
/// | `TangentWitness` | `SurfaceTangent` | `Gap` over the two faces: an opposed tangency is a contact, an aligned one a continuation |
/// | `RimJunction` | `RimJunction` | `Gap` over the two faces: they meet on the rim both end on, and nowhere near it |
/// | `CoaxialSphere`, `SphereOnTorusAxis` | `OnCarrier` | the centre's `offset` from the axis, or the two's `min distance` |
/// | `CoaxialCylinderTorus`, `CoaxialTori`, `BatterySupportAxis` | `Coaxial` | the `offset` of either cell projected onto its own axis, from the other's (a sphere's support its centre) |
/// | `CrossingCylinders` | `AxesMeet` | the `min distance` of the two axes |
/// | `CrossingCylinders` | `SameRadius` | nothing: two radii written apart |
/// | `SplitOn` | `OnCarrier`, over the tool | `Gap` or `Distance` between the tool and the vertex, or the line edge lying on it |
/// | `BatteryTurn` | `CommonFoot` | nothing: two feet only the blend computes |
/// | `BatteryJoint` | `Tangent` | nothing |
/// | `ProfileJunction` | `SameOriented`, `Tangent`, over pieces | nothing |
///
/// A `Meet` of more than two cells, a profile piece, and a tool read
/// through a role other than a frame's xy plane are no pair an
/// assertion is written over.
fn saying(row: &crate::coincide::NamedCoincidence) -> Option<Saying> {
    use topo::{DecisionSite as Site, Relation as R};
    let by = match (row.site, row.relation) {
        (Site::PlaneLadder | Site::CarrierLadder, R::SameOpposite | R::SameOriented)
        | (Site::CensusAtRest, R::SameOpposite | R::SameOriented | R::OnCarrier)
        | (Site::VertexFusion, R::OnCarrier | R::Meet)
        | (Site::MintedEdgesMeet, R::Meet)
        | (Site::TangentWitness, _)
        | (Site::RimJunction, R::RimJunction) => SaidBy::Gap,
        (Site::SplitOn, _) => SaidBy::OnTool,
        (Site::CrossingCylinders, R::AxesMeet) => SaidBy::AxesMeet,
        (
            Site::CoaxialSphere
            | Site::SphereOnTorusAxis
            | Site::CoaxialCylinderTorus
            | Site::CoaxialTori
            | Site::BatterySupportAxis,
            _,
        ) => SaidBy::PosesOne,
        _ => return None,
    };
    let mut tool_role = None;
    let mut cell = |c: &crate::coincide::NamedCell| match c {
        crate::coincide::NamedCell::Entity { input, name } => {
            Some(RowCell::Entity(*input, name.clone()))
        }
        // A tool read plainly, or a frame read as its xy plane, which a
        // measure reads a frame as.
        crate::coincide::NamedCell::Tool {
            input,
            role: role @ (None | Some(crate::pose::PoseRole::Xy)),
        } => {
            tool_role = *role;
            Some(RowCell::Tool(*input))
        }
        crate::coincide::NamedCell::Tool { role: Some(_), .. }
        | crate::coincide::NamedCell::Piece { .. } => None,
    };
    let [a, b] = row.cells.as_slice() else {
        return None;
    };
    let cells = [cell(a)?, cell(b)?];
    // A tool is a split's alone, and a split's row has one.
    let tools = cells
        .iter()
        .filter(|c| matches!(c, RowCell::Tool(_)))
        .count();
    (tools == usize::from(row.site == Site::SplitOn)).then_some(Saying {
        by,
        cells,
        tool_role,
    })
}

/// [`Saying::forms`] of `row`, its cells' poses being `kinds`: each
/// reference as the cell and the pose it reads, for a test that writes
/// assertions in the rule's language.
#[cfg(any(test, feature = "test-support"))]
pub(crate) fn forms_of(
    row: &crate::coincide::NamedCoincidence,
    kinds: [crate::VarKind; 2],
) -> Vec<MeasurePrimitive<(usize, Option<crate::VarKind>)>> {
    let forms = saying(row).and_then(|said| said.forms(Some(kinds)));
    (forms.into_iter().flatten())
        .map(|form| form.map(|read| (read.cell, read.pose)))
        .collect()
}

/// **An assertion that relates one measure's output to a bound**, read as
/// written: which assertions speak for a measure is decided here alone,
/// whatever the measure and whatever their verdict. Written with the
/// measure on the right, `2 = solids(x)`, it is the same claim turned
/// round: the relation and the bound are the measure's either way.
pub(super) struct Related<'a> {
    pub(super) id: RecipeNodeId,
    pub(super) relation: AssertionRelation,
    pub(super) bound: VarId,
    pub(super) primitive: &'a MeasurePrimitive<VarId>,
    /// Whether the measure is written on the right, where a verdict's
    /// `measured` is the bound.
    turned: bool,
}

/// Every [`Related`] of `doc`, in document order: a `Claim::Value` one
/// side of which is a measure's output itself, the left where both are.
pub(super) fn related<P>(doc: &Doc<P>) -> impl Iterator<Item = Related<'_>> {
    doc.ids().into_iter().filter_map(move |id| {
        let Some(Node::Assertion(crate::measure::Claim::Value {
            value,
            relation,
            bound,
        })) = doc.node(id)
        else {
            return None;
        };
        let measure = |side: VarId| match doc.defined_by(side)? {
            (measure, 0) => match doc.node(measure)? {
                Node::Measure { primitive } => Some(primitive),
                _ => None,
            },
            _ => None,
        };
        if let Some(primitive) = measure(*value) {
            return Some(Related {
                id,
                relation: *relation,
                bound: *bound,
                primitive,
                turned: false,
            });
        }
        Some(Related {
            id,
            relation: match relation {
                AssertionRelation::AtLeast => AssertionRelation::AtMost,
                AssertionRelation::AtMost => AssertionRelation::AtLeast,
                AssertionRelation::Equal => AssertionRelation::Equal,
            },
            bound: *value,
            primitive: measure(*bound)?,
            turned: true,
        })
    })
}

/// **A holding assertion that reads a length's output directly** (a gap,
/// a distance, an offset or a least distance), the preamble both halves of
/// the quieting rule share: the assertion, its relation, the measure, and
/// the bound it holds at.
struct HoldingMeasure<'a, T> {
    id: RecipeNodeId,
    /// The member of the assertion's family it is, for an assertion
    /// whose reads reach an index (D10 `[assertions]`, "Families");
    /// empty for any other.
    at: crate::names::MemberAt,
    relation: AssertionRelation,
    primitive: &'a MeasurePrimitive<VarId>,
    bound: &'a T,
}

/// Every [`HoldingMeasure`] of `doc` in `evaluation`, in document
/// order, an assertion whose reads reach an index once per member, each
/// member by its own verdict. It reads verdicts only: an assertion that
/// did not evaluate, or does not hold, is none of them.
fn holding_measures<'a, P, T: Decide + topo::AtRestPolicy>(
    doc: &'a Doc<P>,
    evaluation: &'a Evaluation<T>,
) -> impl Iterator<Item = HoldingMeasure<'a, T>> + 'a {
    related(doc)
        .flat_map(move |related| {
            let Related {
                id,
                relation,
                primitive,
                turned,
                ..
            } = related;
            match primitive {
                MeasurePrimitive::Gap { .. }
                | MeasurePrimitive::Distance { .. }
                | MeasurePrimitive::Offset { .. }
                | MeasurePrimitive::MinDistance { .. } => {}
                MeasurePrimitive::Angle { .. }
                | MeasurePrimitive::Solids { .. }
                | MeasurePrimitive::Diameter { .. } => return None,
            }
            // A per-member assertion holds at each member, its family no
            // one value (D10 `[repetition]`).
            let members = super::pieces::members(evaluation.stand(id).ok()?);
            Some(members.into_iter().filter_map(move |(at, value)| {
                let ValuePayload::Assertion(AssertionVerdict::Holds { measured, bound }) =
                    &value.payload
                else {
                    return None;
                };
                let bound = if turned { measured } else { bound };
                Some(HoldingMeasure {
                    id,
                    at,
                    relation,
                    primitive,
                    bound,
                })
            }))
        })
        .flatten()
}

/// **The assertion in `doc` that already says `claim`**, verdict
/// aside: a `Claim::Value` relating a measure of `claim`'s verb to its
/// bound by its relation, whose references read, in order, as `claim`'s
/// ([`reference()`]; a counted body as [`counted()`] reads it, or a copy
/// of it, or its whole family). `None` where none does.
pub(crate) fn asserted<P: crate::program::ProfilePayload>(
    doc: &Doc<P>,
    claim: &Quieting,
) -> Option<RecipeNodeId> {
    use crate::measure::MeasureReads;
    let says = |held: &Related<'_>| {
        let primitive = held.primitive;
        let bounded = match primitive.reads() {
            MeasureReads::Pair { .. } | MeasureReads::Stretch { .. } => {
                doc.var(held.bound).is_some_and(
                    |var| matches!(var.def(), crate::var::VarDef::Defined(zero) if zero.is_zero()),
                )
            }
            // A claim is over a pair or a count, and never a diameter.
            MeasureReads::Diameter { .. } => false,
            MeasureReads::Solids { .. } => {
                crate::expr::eval_var_count(held.bound, doc.nominal_env())
                    == Ok(i64::from(claim.bound()))
            }
        };
        let reads = |(&var, r): (&VarId, &QuietingRef)| match primitive.reads() {
            MeasureReads::Pair { .. } | MeasureReads::Stretch { .. } => {
                reference(doc, var).contains(r)
            }
            MeasureReads::Diameter { .. } => false,
            MeasureReads::Solids { .. } => (bodies(doc, var).zip(r.counted()))
                .is_some_and(|(held, of)| held.covers(&copied(doc, of.clone()))),
        };
        primitive.kind() == claim.measure()
            && held.relation == Quieting::RELATION
            && bounded
            && primitive
                .refs()
                .into_iter()
                .zip(claim.references())
                .all(reads)
    };
    related(doc).find(says).map(|held| held.id)
}

/// **An assertion in `doc` that counts the body `claim` does and does not
/// say it** ([`asserted`] answers one that does), read off the document
/// alone: an equality over that body, a copy of it or a member of its
/// family, or an inequality the count `claim` found fails. A claim is
/// minted only where there is none, so one was written since. `None` for
/// a claim that counts nothing.
pub(crate) fn counted_since<P: crate::program::ProfilePayload>(
    doc: &Doc<P>,
    claim: &Quieting,
) -> Option<RecipeNodeId> {
    let references = claim.references();
    let [of] = references.as_slice() else {
        return None;
    };
    let of = copied(doc, of.counted()?.clone());
    let found = i64::from(claim.bound());
    let env = doc.nominal_env();
    related(doc)
        .find(|held| {
            let MeasurePrimitive::Solids { of: var } = held.primitive else {
                return false;
            };
            let fails = |fails: fn(i64, i64) -> bool| {
                crate::expr::eval_var_count(held.bound, env).is_ok_and(|bound| fails(found, bound))
            };
            bodies(doc, *var).is_some_and(|held| held.covers(&of) || of.covers(&held))
                && match held.relation {
                    AssertionRelation::Equal => true,
                    AssertionRelation::AtLeast => fails(|found, bound| found < bound),
                    AssertionRelation::AtMost => fails(|found, bound| found > bound),
                }
        })
        .map(|held| held.id)
}

/// [`counted()`], of the body itself where the one read is a copy.
fn bodies<P: crate::program::ProfilePayload>(doc: &Doc<P>, var: VarId) -> Option<CountedBody> {
    counted(doc, var).map(|body| copied(doc, body))
}

/// **The body `body` copies**, itself where it copies none, read off the
/// recipe: through every placement and mirror image, each member of a
/// family the member it is made from. The checks' walk reads the same of
/// an evaluation (`Walk::copied`); where the recipe alone does not say
/// which member a copy is of, the copy stands for itself.
fn copied<P: crate::program::ProfilePayload>(doc: &Doc<P>, mut body: CountedBody) -> CountedBody {
    while let Some(source) = copied_from(doc, &body) {
        body = source;
    }
    body
}

/// One step of [`copied`].
fn copied_from<P: crate::program::ProfilePayload>(
    doc: &Doc<P>,
    body: &CountedBody,
) -> Option<CountedBody> {
    let source = match doc.node(doc.operation_of(body.read)?)? {
        Node::Place { source, .. } => source,
        Node::Mirror { body, .. } => body,
        _ => return None,
    };
    let through = doc.through_sources(source.read);
    let (read, at) = if through.is_indexed() {
        (doc.source_root(through.read)?, through.at.clone())
    } else {
        (through.read, source.at.clone())
    };
    if doc.pick_path(read).is_some() {
        return None;
    }
    let own = doc.var_reach(body.read).chain()?.to_vec();
    let at = if at.is_empty() {
        doc.var_reach(read).chain()?.to_vec()
    } else {
        at
    };
    // Every member of the copy, of every member of what it copies.
    let member = if body.member.is_empty() && !at.is_empty() && at.iter().all(|i| own.contains(i)) {
        Vec::new()
    } else {
        at.iter()
            .map(|&index| match own.iter().position(|&held| held == index) {
                Some(place) => body.member.get(place).copied(),
                None => u32::try_from(crate::edit::written_count(doc, index)?).ok(),
            })
            .collect::<Option<_>>()?
    };
    Some(CountedBody { read, member })
}

/// **The body a measure's read `var` counts**: the body read plainly, a
/// family member for member where it is read at its binder's own key
/// ([`Doc::reads_own_member`]), or the one member written index values
/// name. `None` for a member an expression picks.
pub(super) fn counted<P: crate::program::ProfilePayload>(
    doc: &Doc<P>,
    var: VarId,
) -> Option<CountedBody> {
    let body = doc.through_sources(var);
    let member = if !body.is_indexed() || doc.reads_own_member(&body) {
        Vec::new()
    } else {
        crate::edit::written_member(doc, &body)?
    };
    Some(CountedBody {
        read: body.read,
        member,
    })
}

/// **The name a selection holds, as the member at `at` reads it**: the
/// selection's own name where its body reaches no index of `at`, else
/// that name wrapped in the `Member` segment its family's table puts
/// round it, at the values of `at` for the indices the body reaches.
fn member_name<P: crate::program::ProfilePayload>(
    doc: &Doc<P>,
    body: VarId,
    name: &StableName,
    at: &crate::names::MemberAt,
) -> StableName {
    let Some(chain) = doc.var_reach(body).chain().map(<[VarId]>::to_vec) else {
        return name.clone();
    };
    let values: Option<crate::names::MemberAt> = chain
        .iter()
        .map(|index| at.iter().find(|(held, _)| held == index).copied())
        .collect();
    match (values, doc.operation_of(body)) {
        (Some(values), Some(family)) if !values.is_empty() => StableName {
            kind: name.kind,
            node: family,
            path: vec![crate::names::RoleSeg::Member {
                at: values,
                of: crate::names::NameRef::new(name.clone()),
            }],
        },
        _ => name.clone(),
    }
}

/// **The name a read holds, of a name a `⊔` keyed by that read**: a
/// `⊔` keys each name it takes from one of its reads by the read
/// ([`crate::names::RoleSeg::From`]), so a selection reading the arrival
/// itself names it by `of`. A `⊔` of `⊔`s keys it once at each, and a cut
/// passes the name on whole and assembles the innermost pieces, so the key
/// is looked for below the outer ones. `None` for a name `read` did not
/// key.
pub(crate) fn keyed_by(name: &StableName, read: VarId) -> Option<&StableName> {
    let mut name = name;
    while let [crate::names::RoleSeg::From { read: by, of }] = name.path.as_slice() {
        if *by == read {
            return Some(of);
        }
        name = of;
    }
    None
}

/// **One copy, as a finding names it**: the placement's output
/// variable, which member of that placement's value it is (0 for a
/// placement of one body), and the operation of this document it is
/// found at.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CopyRef {
    /// The placement's output variable: for a part's piece, the part's
    /// read, spelled in the part's document.
    pub var: VarId,
    /// The output-body index within the placement's value.
    pub member: u32,
    /// The operation the copy is found at, as its gather records it
    /// ([`crate::product::GatheredCopy::node`]): the piece's own
    /// operation, or for a part's piece the door that censused it.
    pub node: crate::RecipeNodeId,
    /// The instance a part's piece entered this document through;
    /// `None` for a copy of this document
    /// ([`crate::product::GatheredCopy::through`]).
    pub through: Option<crate::RecipeNodeId>,
}

impl CopyRef {
    /// **The instance a row or an overlap between `a` and `b` entered
    /// through**, where it is between a part's pieces: either copy's
    /// [`Self::through`]. Such a pair is spelled in the part's document,
    /// so no assertion of this one is offered for it or matched to it.
    /// The one test every reader of a part's pair asks.
    #[must_use]
    pub fn pair_through(a: Self, b: Self) -> Option<crate::RecipeNodeId> {
        a.through.or(b.through)
    }

    /// `by`, saying a name of this copy's as it is read: through its
    /// variable, or, for a part's piece, at the instance it entered
    /// through.
    pub(crate) fn said_by(self, by: crate::spoken::Speaker<'_>) -> crate::spoken::SiteSpeaker<'_> {
        match self.through {
            Some(instance) => by.at(instance),
            None => by.through(self.var),
        }
    }
}

/// **A face of a copy**, as the copy's own name table spells it, which
/// is the name a selection of the copy reads.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct FaceSite {
    /// The copy.
    pub copy: CopyRef,
    /// The face's name.
    pub face: StableName,
}

/// **Each of `faces` as a button says it**, in order: by its own words,
/// two that would read alike said as two (`names::words::beside`). `part` is the
/// instance their copies entered through ([`CopyRef::pair_through`]).
#[must_use]
pub fn faces_apart(
    faces: &[FaceSite],
    part: Option<crate::RecipeNodeId>,
    by: crate::spoken::Speaker<'_>,
) -> Vec<crate::Sentence> {
    let faces: Vec<crate::names::words::beside::Entity<'_>> = faces
        .iter()
        .map(|site| crate::names::words::beside::Entity {
            read: site.copy.var,
            member: site.copy.member,
            name: &site.face,
        })
        .collect();
    crate::names::words::beside::told_apart(&faces, part, by)
}

/// **Where two copies overlap.**
#[derive(Debug, Clone, PartialEq)]
pub enum Overlap {
    /// One connected overlap of the two copies' material, named by the
    /// faces that bound it, sorted and deduplicated: each on the copy
    /// whose face the intersection keeps, which for a face of one copy
    /// lying on a face of the other is the first copy's (Eq. 15.3).
    Bounded {
        /// The bounding faces.
        faces: Vec<FaceSite>,
    },
    /// Material that an operation added to one piece of its operand overlaps
    /// another piece (DESIGN `[topology.tiers]`): both copies are the
    /// operation's own output, and the faces are named in it. Loud, and
    /// nothing quiets it.
    Added {
        /// A face the operation made that bounds the material it added.
        added: FaceSite,
        /// A face of the other piece that reaches into that material, or of
        /// a piece that holds it whole.
        reached: FaceSite,
    },
    /// The census decided that the copies overlap and the kernel could
    /// not bound the overlap. Loud, and nothing quiets it.
    Unlocalized(Unlocalized),
}

/// **Why an overlap has no site.**
#[derive(Debug, Clone, PartialEq)]
pub enum Unlocalized {
    /// The intersection of the two copies refused, or which of their faces
    /// bound it could not be read.
    Refused {
        /// Why, in the refusing door's words.
        refusal: String,
    },
    /// The intersection is empty although the census decided an
    /// overlap: the overlap is thinner than the boolean's tolerance.
    Empty,
    /// A face of the intersection descends from no named face of
    /// either copy.
    Unnamed,
    /// The check ran at a scalar with no localizing lane
    /// ([`LocalizeLane`]): the overlap is decided and not bounded.
    Lane,
    /// An assertion's faces bound the overlap, and the kernel could not
    /// say whether the overlap lies between their carriers.
    Containment {
        /// Why, in the refusing door's words.
        refusal: String,
    },
}

/// **An overlap of two copies' material at rest** (D10): reported,
/// never refused, and quiet only under the assertion `quiet_verdicts`
/// finds.
#[derive(Debug, Clone, PartialEq)]
pub struct InterferenceFinding {
    /// The copy earlier in gather order.
    pub a: CopyRef,
    /// The other copy.
    pub b: CopyRef,
    /// The census's verdicts on the pair, in its own order: every
    /// finding of one pair carries the same list.
    pub evidence: Vec<ValidationError>,
    /// The overlap.
    pub overlap: Overlap,
    /// The assertion that quiets it, or `None` when it is loud.
    pub quiet: Option<RecipeNodeId>,
    /// The member of `quiet`'s family that quiets it, for an assertion
    /// whose reads reach an index (D10 `[assertions]`, "Families"):
    /// each member quiets its own finding. Empty for any other.
    pub quiet_at: crate::names::MemberAt,
    /// The two faces a `Gap` that would quiet it is written over
    /// ([`OpposedPair`]), asked of the rule itself ([`localize`]): the
    /// overlap is bounded; every verdict it carries lies on it, a touch
    /// on it or on another overlap of the two copies
    /// (`covered`, which no assertion changes); and the pair is the
    /// quieting assertion's own, or the first two of its bounding
    /// faces, one of each copy, in some role order, that are faces a
    /// holding `Gap ≤ −δ` over which the rule would take (the faces
    /// opposed, their gap decided negative) and between whose carriers
    /// the overlap lies (neither face's crossing keeps any of it).
    /// `None` for an unlocalized overlap and for one with no such pair:
    /// a finding no assertion could quiet is outside what the document
    /// can yet say (CHECKS DS6), loud, and refused at no severity.
    pub quieting: Option<OpposedPair>,
}

impl InterferenceFinding {
    /// Whether no assertion quiets it.
    #[must_use]
    pub fn is_loud(&self) -> bool {
        self.quiet.is_none()
    }

    /// Whether [`crate::enforce_checks`] may refuse it: it is loud and
    /// an assertion could have quieted it ([`Self::quieting`]).
    #[must_use]
    pub fn refusable(&self) -> bool {
        self.is_loud() && self.quieting.is_some()
    }
}

/// **What material that an operation added does to another piece of its
/// output**: the two faces, and whether the two overlap or that was not
/// decided.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct AddedReading {
    added: FaceSite,
    reached: FaceSite,
    overlaps: bool,
}

impl AddedReading {
    /// `pair`, of material that the operation `node` added, its two faces
    /// named in the operation's output `output`, whose names are `table`.
    ///
    /// # Errors
    ///
    /// [`crate::names::NamingError::Emission`] for a face `table` does not
    /// name.
    pub(crate) fn of(
        (node, output): (RecipeNodeId, VarId),
        table: &NameTable,
        (pair, overlaps): (topo::AddedPair, bool),
    ) -> Result<Self, crate::names::NamingError> {
        let copy = CopyRef {
            var: output,
            member: 0,
            node,
            through: None,
        };
        let site = |face| {
            let name = crate::coincide::cell_name(table, topo::Cell::Face(face));
            let face = name.cloned().ok_or(crate::names::NamingError::Emission {
                what: "added material and another piece are at a face the operation's table does \
                       not name",
            })?;
            Ok::<_, crate::names::NamingError>(FaceSite { copy, face })
        };
        Ok(Self {
            added: site(pair.added)?,
            reached: site(pair.reached)?,
            overlaps,
        })
    }

    /// This one, for the member `member` of a family of the output.
    pub(crate) fn of_member(mut self, member: u32) -> Self {
        self.added.copy.member = member;
        self.reached.copy.member = member;
        self
    }

    /// What the check reports of it, over the operation's output.
    fn reading(self) -> (VarId, Reading) {
        let Self {
            added,
            reached,
            overlaps,
        } = self;
        let copy = added.copy;
        let mut reading = Reading {
            interference: Vec::new(),
            could_not_look: Vec::new(),
        };
        if overlaps {
            reading.interference.push(InterferenceFinding {
                a: copy,
                b: copy,
                evidence: Vec::new(),
                overlap: Overlap::Added { added, reached },
                quiet: None,
                quiet_at: Vec::new(),
                quieting: None,
            });
        } else {
            let evidence = AtRestEvidence::AddedUndecided { added, reached };
            reading.could_not_look.push(evidence);
        }
        (copy.var, reading)
    }
}

/// **An assertion that can quiet an interference**: it holds, it reads
/// a `Gap`'s output directly over faces of two different copies, those
/// faces are opposed, and it admits only negative values. Whether it
/// quiets a given overlap is `quiet_verdicts`'s.
#[derive(Debug, Clone)]
pub struct GapAssertion {
    /// The assertion.
    pub assertion: RecipeNodeId,
    /// The member of its family it is, empty for an assertion reaching
    /// no index.
    pub at: crate::names::MemberAt,
    /// The `Gap`'s outer face: its copy's index in
    /// [`Product::copies`], and the face in the aggregate.
    outer: (usize, FaceKey),
    /// The `Gap`'s inner face, likewise.
    inner: (usize, FaceKey),
}

/// **Every assertion in `doc` that can quiet an interference between
/// two of `copies`** ([`GapAssertion`]), in document order.
///
/// It reads the assertion's verdict in `evaluation` and never its
/// measure's value, and evaluates nothing: an assertion that did not
/// evaluate, or does not hold, is simply not a candidate.
pub(crate) fn gap_assertions<P: crate::program::ProfilePayload, T: Decide + topo::AtRestPolicy>(
    doc: &Doc<P>,
    evaluation: &Evaluation<T>,
    aggregate: &Body<T>,
    names: &NameTable,
    copies: &[GatheredCopy<T>],
    tol: Tol,
) -> Vec<GapAssertion> {
    let Ok(band) = Band::linear(tol) else {
        return Vec::new();
    };
    let face_of = |var: VarId, at: &crate::names::MemberAt| {
        reference(doc, var)
            .iter()
            .find_map(|r| face_read(doc, aggregate, names, copies, r, at))
    };
    let mut out = Vec::new();
    for gap in holding_measures(doc, evaluation) {
        let MeasurePrimitive::Gap { outer, inner } = gap.primitive else {
            continue;
        };
        if !matches!(
            gap.relation,
            AssertionRelation::AtMost | AssertionRelation::Equal
        ) || decide(AtRestRead::QuietBound, Margin::of(*gap.bound), band) != Ok(Sign::Negative)
        {
            continue;
        }
        let (Some(outer), Some(inner)) = (face_of(*outer, &gap.at), face_of(*inner, &gap.at))
        else {
            continue;
        };
        if !pair_takes(aggregate, outer, inner, band) {
            continue;
        }
        out.push(GapAssertion {
            assertion: gap.id,
            at: gap.at,
            outer,
            inner,
        });
    }
    out
}

/// **The face of the product a `Gap`'s reference reads, as the member
/// at `at` of its assertion reads it** (D10 `[assertions]`,
/// "Families"): a selection of one name in a copy's read, named as that
/// member names it ([`member_name`]), looked up in the product's table
/// by its own name or by the name its `⊔` keyed it by, a unique face of
/// a copy of that read. The one reading [`gap_assertions`] matches a
/// holding assertion by and [`written_pair`] mints a pair by. `None` for
/// a pose, a variable read as it is, or a name the table does not hold
/// so.
fn face_read<P: crate::program::ProfilePayload, T: Decide + topo::AtRestPolicy>(
    doc: &Doc<P>,
    aggregate: &Body<T>,
    names: &NameTable,
    copies: &[GatheredCopy<T>],
    r: &QuietingRef,
    at: &crate::names::MemberAt,
) -> Option<CopyFace> {
    let Reference::Entity {
        read,
        name,
        pose: None,
    } = &r.0
    else {
        return None;
    };
    let name = &member_name(doc, *read, name, at);
    let entry = names.lookup(name).or_else(|| {
        names
            .iter()
            .find_map(|(held, entry)| (keyed_by(held, *read) == Some(name)).then_some(entry))
    });
    let Some(Entry::Unique(EntityRef {
        key: EntityKey::Face(face),
        ..
    })) = entry
    else {
        return None;
    };
    let solid = aggregate.solid_of_face(*face)?;
    let copy = copies
        .iter()
        .position(|c| c.var == *read && c.keys.solids().contains(&solid))?;
    Some((copy, *face))
}

/// **Whether the rule takes a `Gap` over two faces of the product**:
/// faces of two different copies, [`opposed`].
fn pair_takes<T: geom_brep::ScalarLanes>(
    aggregate: &Body<T>,
    outer: CopyFace,
    inner: CopyFace,
    band: Band,
) -> bool {
    outer.0 != inner.0 && opposed(aggregate, outer.1, inner.1, band)
}

/// **Whether a `Gap ≤ −δ` over two faces could hold**: the rule takes
/// the pair ([`pair_takes`]) and the gap between them reads negative.
fn pair_holds<T: geom_brep::ScalarLanes>(
    aggregate: &Body<T>,
    outer: CopyFace,
    inner: CopyFace,
    band: Band,
) -> bool {
    use crate::eval::measure::carrier_of;
    let carrier = |key| {
        carrier_of(
            crate::eval::Seat::own(aggregate),
            EntityRef {
                body: 0,
                key: EntityKey::Face(key),
            },
            band,
        )
    };
    pair_takes(aggregate, outer, inner, band)
        && gap_sign_as(
            &carrier(outer.1),
            &carrier(inner.1),
            AtRestRead::QuietBound,
            band,
        ) == Some(Sign::Negative)
}

/// **How an author writes a `Gap` over two faces of a product**, where
/// the rule takes what they write: the two references (each face a
/// selection of its name in its copy's read, a family member's by the
/// name its member wraps, [`written_name`]), kept only where some member
/// of the assertion they make reads them back as those two faces
/// ([`face_read`]) and at every member the two faces it reads could hold
/// a negative gap ([`pair_holds`]). What a pair minted for an
/// interference ([`could_quiet`]) is written as.
pub type WritePair<'a> = dyn Fn(CopyFace, CopyFace) -> Option<[QuietingRef; 2]> + 'a;

/// [`WritePair`] over `product`, a gather of `doc`.
fn written_pair<P: crate::program::ProfilePayload, T: Decide + topo::AtRestPolicy>(
    doc: &Doc<P>,
    product: &Product<T>,
    outer: CopyFace,
    inner: CopyFace,
    band: Band,
) -> Option<[QuietingRef; 2]> {
    let (aggregate, names, copies) = (&*product.body, &product.names, &product.copies[..]);
    let written = |(copy, face): CopyFace| {
        let read = copies.get(copy)?.var;
        let name = names.name_of(&EntityRef {
            body: 0,
            key: EntityKey::Face(face),
        })?;
        let name = keyed_by(name, read).unwrap_or(name);
        Some(QuietingRef::entity(
            read,
            written_name(doc, read, name),
            None,
        ))
    };
    let references = [written(outer)?, written(inner)?];
    let members: Vec<_> = members_of::<P, f64>(doc, &references.each_ref())?
        .into_iter()
        .map(|(at, _)| at)
        .collect();
    let read = |at| {
        Some((
            face_read(doc, aggregate, names, copies, &references[0], at)?,
            face_read(doc, aggregate, names, copies, &references[1], at)?,
        ))
    };
    let holds = members
        .iter()
        .all(|at| read(at).is_some_and(|(outer, inner)| pair_holds(aggregate, outer, inner, band)));
    (holds && members.iter().any(|at| read(at) == Some((outer, inner)))).then_some(references)
}

/// **Whether a `Gap`'s two faces are opposed**: each faces the other's
/// material, which is the mating configuration C5's gap is written for
/// (two plates face to face, a bore about a pin, a socket about a ball,
/// a ball or a pin pressed into a plate, two shafts side by side:
/// CONTACT-DESIGN C5's opposed pair, whose `g < 0` is the clash depth).
/// It is the facing of the pose the `Gap` over the two faces is read in
/// ([`crate::eval::measure::pose`]),
/// so the quieting rule and the measure decide the pair once, alike. A
/// pair the measure reads in no pose (two planes not parallel, a cone)
/// or whose facing does not decide is not opposed, and its finding stays
/// loud.
fn opposed<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    outer: FaceKey,
    inner: FaceKey,
    band: Band,
) -> bool {
    let carrier = |key| {
        crate::eval::measure::carrier_of(
            crate::eval::Seat::own(body),
            EntityRef {
                body: 0,
                key: EntityKey::Face(key),
            },
            band,
        )
    };
    use geom_brep::{CarrierPose, MaterialPairing};
    let facing = match crate::eval::measure::pose(&carrier(outer), &carrier(inner), band) {
        Some(CarrierPose::Planes(planes)) => planes.facing(band).ok(),
        Some(CarrierPose::Rounds(rounds)) => Some(rounds.facing()),
        Some(CarrierPose::PlaneRound(plane_round)) => Some(plane_round.facing()),
        None => None,
    };
    facing == Some(MaterialPairing::Opposed)
}

/// **The scalars the at-rest check localizes an overlap at**: one seam per
/// scalar, because localizing builds bodies (the copies' intersection
/// and the region past each asserted carrier), which reads the
/// bracket a scalar carries, and the check reads no bracket anywhere
/// else. `f64` is the one lane; the analysis scalars the check is also
/// run at report a decided overlap as [`Unlocalized::Lane`], loud.
pub trait LocalizeLane: Decide + AtRestPolicy + crate::mate::SolveScalar {
    /// The findings of each pair of copies of `product` the census
    /// decided interfere ([`partition`]), in `pairs`' order: by default
    /// one [`Unlocalized::Lane`] finding a pair, the scalar having no
    /// lane.
    /// `write` is how an author writes a quieting `Gap` over two faces
    /// of the product, where the rule takes it ([`WritePair`]).
    fn localize(
        product: &Product<Self>,
        pairs: Vec<(Pair, Vec<ValidationError>)>,
        _: Tol,
        _write: &WritePair<'_>,
    ) -> Vec<InterferenceFinding> {
        pairs
            .into_iter()
            .flat_map(|((a, b), evidence)| unlocalized_at_lane(product, a, b, evidence))
            .collect()
    }
}

/// Two copies of a product, by index, the smaller first.
pub type Pair = (usize, usize);

/// A gathered copy, as a finding names it.
fn copy_ref<T: Decide + topo::AtRestPolicy>(copy: &GatheredCopy<T>) -> CopyRef {
    CopyRef {
        var: copy.var,
        member: copy.output,
        node: copy.node,
        through: copy.through,
    }
}

/// The finding a scalar with no localizing lane reports for a pair:
/// the overlap is decided, and its site is not bounded.
fn unlocalized_at_lane<T: topo::AtRestPolicy + Decide>(
    product: &Product<T>,
    a: usize,
    b: usize,
    evidence: Vec<ValidationError>,
) -> Vec<InterferenceFinding> {
    vec![InterferenceFinding {
        a: copy_ref(&product.copies[a]),
        b: copy_ref(&product.copies[b]),
        evidence,
        overlap: Overlap::Unlocalized(Unlocalized::Lane),
        quiet: None,
        quiet_at: Vec::new(),
        quieting: None,
    }]
}

#[cfg(feature = "probe")]
impl LocalizeLane for geom_core::Probe {}

impl LocalizeLane for geom_core::Interval {}

impl<T, D> LocalizeLane for geom_core::Dual<T, D> where
    geom_core::Dual<T, D>: Decide + AtRestPolicy + crate::mate::SolveScalar
{
}

impl<T> LocalizeLane for geom_core::Sym<T> where
    geom_core::Sym<T>: Decide + AtRestPolicy + crate::mate::SolveScalar
{
}

impl LocalizeLane for f64 {
    fn localize(
        product: &Product<f64>,
        pairs: Vec<(Pair, Vec<ValidationError>)>,
        tol: Tol,
        write: &WritePair<'_>,
    ) -> Vec<InterferenceFinding> {
        let operands = Operands::of(product);
        pairs
            .into_iter()
            .flat_map(|((a, b), evidence)| localize(product, &operands, a, b, evidence, tol, write))
            .collect()
    }
}

/// **The at-rest census's verdicts, partitioned**: the interference
/// findings between copies, in the census's order of first mention of
/// each pair, and every other verdict, each a could-not-look finding
/// ([`AtRestEvidence`]).
pub(crate) fn partition<T: LocalizeLane>(
    product: &Product<T>,
    errors: Vec<ValidationError>,
    tol: Tol,
    write: &WritePair<'_>,
) -> (Vec<InterferenceFinding>, Vec<ValidationError>) {
    let copy_of: BTreeMap<SolidKey, usize> = product
        .copies
        .iter()
        .enumerate()
        .flat_map(|(i, c)| c.keys.solids().iter().map(move |&s| (s, i)))
        .collect();
    // The two copies a pair of solids belongs to, smaller first; `None`
    // for one copy, or a solid of no copy.
    let pair_of = |x: SolidKey, y: SolidKey| {
        let (x, y) = (*copy_of.get(&x)?, *copy_of.get(&y)?);
        (x != y).then_some((x.min(y), x.max(y)))
    };
    let mut pairs: Vec<(Pair, Vec<ValidationError>)> = Vec::new();
    let mut rest = Vec::new();
    for error in errors {
        let pair = topo::census_interference_solids(&product.body, &error)
            .and_then(|(x, y)| pair_of(x, y));
        match pair {
            Some(pair) => match pairs.iter_mut().find(|(p, _)| *p == pair) {
                Some((_, evidence)) => evidence.push(error),
                None => pairs.push((pair, vec![error])),
            },
            None => rest.push(error),
        }
    }
    // What the census left undecided between two copies it decided
    // interfere — curved faces within reach of each other, a face pair
    // read in band; never the containment arm's own refusal, which a
    // decided pair does not get — rides the pair's findings as evidence: often
    // the same overlap, but not always (a pin pressed into one bore and
    // slipped into another), so a quiet finding requires each such
    // verdict to lie on its own overlap (`covered`). So does a touch
    // between them that is no rest: the census records the rests of an
    // interfering pair (`topo::record_at_rest`) and leaves its other
    // touches findings, and one that lies on none of the pair's overlaps
    // keeps the finding loud. A pair the census decided nothing about is a
    // could-not-look finding.
    // A pair read in band hides no overlap thicker than the band
    // (`topo::Undecidable::ThinInBand`): it is no evidence of one, and
    // stands as its own could-not-look finding.
    let undecided_pair = |error: &ValidationError| match error {
        ValidationError::CensusUndecidable {
            reason: topo::Undecidable::ThinInBand,
            ..
        } => None,
        ValidationError::CensusUndecidable { .. } | ValidationError::UnrecordedContact { .. } => {
            topo::census_finding_solids(&product.body, error).and_then(|(x, y)| pair_of(x, y))
        }
        _ => None,
    };
    let mut kept = Vec::new();
    for error in rest {
        match undecided_pair(&error).and_then(|pair| pairs.iter_mut().find(|(p, _)| *p == pair)) {
            Some((_, evidence)) => evidence.push(error),
            None => kept.push(error),
        }
    }
    (T::localize(product, pairs, tol, write), kept)
}

/// **The one arrival a census finding is inside**: the group (in
/// [`copy_groups`]'s numbering) holding both solids it is about, `None`
/// for a finding between two arrivals or about no pair of solids.
pub(crate) fn finding_group<T: Decide>(
    body: &Body<T>,
    groups: &BTreeMap<SolidKey, u32>,
    error: &ValidationError,
) -> Option<u32> {
    let (a, b) = topo::census_finding_solids(body, error)?;
    let group = *groups.get(&a)?;
    (groups.get(&b) == Some(&group)).then_some(group)
}

/// **Which copy each of the product's solids is**: the census's groups
/// at rest ([`topo::record_at_rest`]), each copy its own.
pub(crate) fn copy_groups<T: Decide + topo::AtRestPolicy>(
    copies: &[GatheredCopy<T>],
) -> BTreeMap<SolidKey, u32> {
    copies
        .iter()
        .enumerate()
        .flat_map(|(i, c)| {
            let group = crate::names::to_u32(i, crate::product::GRAFTED_WITHIN_U32);
            c.keys.solids().iter().map(move |&s| (s, group))
        })
        .collect()
}

/// **A cell of an assembled body, named as the read its arrival
/// entered through names it**: the body's name for it (`names`, keyed
/// by that read) with the read's key taken off.
fn arrival_cell(
    names: &NameTable,
    read: VarId,
    cell: topo::Cell,
) -> Option<crate::coincide::NamedCell> {
    let name = crate::coincide::cell_name(names, cell)?;
    let name = keyed_by(name, read).unwrap_or(name).clone();
    Some(crate::coincide::NamedCell::Entity { input: read, name })
}

/// **One row a door's census decided between two of its arrivals**
/// ([`arrival_rows`]).
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct ArrivalRow {
    /// The two arrivals, the lesser first.
    pub arrivals: (u32, u32),
    /// The decision, each cell named as its arrival's read names it.
    pub row: crate::coincide::NamedCoincidence,
}

/// **A door's census rows between its arrivals, named** (D1 (iii),
/// D10): each row [`topo::record_at_rest`] or `flush_at_rest` decided
/// over an assembled `body`, the two arrivals it is between
/// (`arrival_of`), and its cells as each arrival's read (`read_of`)
/// names them through `names`, the body's table.
pub(crate) fn arrival_rows<T: geom_core::Real>(
    body: &Body<T>,
    names: &NameTable,
    arrival_of: &dyn Fn(SolidKey) -> Option<u32>,
    read_of: &dyn Fn(u32) -> VarId,
    rows: Vec<topo::OwnRow>,
) -> Vec<ArrivalRow> {
    let named = |cell: topo::Cell| {
        let arrival = arrival_of(topo::census_cell_solid(body, cell)?)?;
        Some((arrival, arrival_cell(names, read_of(arrival), cell)?))
    };
    rows.into_iter()
        .map(|row| {
            let [Some((a, na)), Some((b, nb))] = row.cells.map(named) else {
                unreachable!("a row the census recorded between arrivals names a cell of each")
            };
            ArrivalRow {
                arrivals: (a.min(b), a.max(b)),
                row: crate::coincide::NamedCoincidence {
                    cells: vec![na, nb],
                    relation: row.relation,
                    site: row.site,
                    margin: row.margin,
                    discharge: row.discharge,
                    origin: crate::coincide::RowOrigin::Node,
                },
            }
        })
        .collect()
}

/// **The census's rows between two copies, named** (D1 (iii), D10):
/// each row [`topo::record_at_rest`] recorded between two copies, its
/// cells named as each copy's placement reads them, and the two copies
/// it is about ([`arrival_rows`], each copy one arrival). The
/// `unproven-coincidence` check reports each the door does not prove.
pub(crate) fn copy_rows<T: Decide + topo::AtRestPolicy>(
    body: &Body<T>,
    names: &NameTable,
    copies: &[GatheredCopy<T>],
    rows: Vec<topo::OwnRow>,
) -> Vec<AtRestRow> {
    let groups = copy_groups(copies);
    let rows = arrival_rows(
        body,
        names,
        &|solid| groups.get(&solid).copied(),
        &|copy| copies[copy as usize].var,
        rows,
    );
    of_copies(copies, rows)
}

/// `rows` between arrivals, each arrival the copy at its place in
/// `copies` ([`AtRestRow`]).
pub(crate) fn of_copies<T: Decide + topo::AtRestPolicy>(
    copies: &[GatheredCopy<T>],
    rows: impl IntoIterator<Item = ArrivalRow>,
) -> Vec<AtRestRow> {
    let by = |x: u32| copy_ref(&copies[x as usize]);
    rows.into_iter()
        .map(
            |ArrivalRow {
                 arrivals: (a, b),
                 row,
             }| AtRestRow {
                copies: (by(a), by(b)),
                row,
            },
        )
        .collect()
}

/// A copy as the intersection takes it: finished in its own frame, and
/// the motion into the product's frame, `None` where it is in it.
type Taken = (
    Arc<topo::AtRestBody<f64>>,
    Option<geom_core::RigidMotion<f64>>,
);

/// **Each copy of a product as the intersection takes it**, taken once
/// per localization however many interfering pairs it is in: its body
/// finished in its own frame (a finished copy as it is, a leaf finished
/// here, once), and its motion into the product's frame. Each pair hands
/// the two to the placed door, which moves them
/// ([`topo::boolean_placed`]).
struct Operands<'p> {
    product: &'p Product<f64>,
    read: Vec<std::cell::OnceCell<Result<Taken, String>>>,
}

impl<'p> Operands<'p> {
    fn of(product: &'p Product<f64>) -> Self {
        Self {
            product,
            read: product
                .copies
                .iter()
                .map(|_| std::cell::OnceCell::new())
                .collect(),
        }
    }

    /// Copy `i` finished in its own frame with its motion into the
    /// product's, or why it is not.
    fn get(&self, i: usize, tol: Tol) -> &Result<Taken, String> {
        self.read[i].get_or_init(|| {
            let copy = &self.product.copies[i].body;
            let motion = copy
                .moving_into(&self.product.frame)
                .map_err(|motion| crate::eval::NodeErrorKind::Motion(motion).to_string())?;
            let body = copy
                .holding()
                .finished(tol)
                .map_err(|refused| refused.to_string())?;
            Ok((body, motion))
        })
    }
}

/// `taken` placed in the product's frame.
fn placed((body, motion): &Taken) -> topo::Placed<'_, topo::AtRestBody<f64>> {
    topo::Placed::new(&**body, *motion)
}

/// **Two copies intersected**: the overlap of their material, `None`
/// when it is empty.
///
/// # Errors
///
/// Why it could not be formed.
fn intersection(
    operands: &Operands<'_>,
    a: usize,
    b: usize,
    tol: Tol,
) -> Result<Option<topo::BooleanBody<f64>>, Unlocalized> {
    let (body_a, body_b) = match (operands.get(a, tol), operands.get(b, tol)) {
        (Ok(x), Ok(y)) => (x, y),
        (Err(refusal), _) | (_, Err(refusal)) => {
            return Err(Unlocalized::Refused {
                refusal: refusal.clone(),
            });
        }
    };
    match topo::boolean_placed(
        topo::BooleanOp::Intersect,
        (placed(body_a), placed(body_b)),
        topo::SweepStrategy::Realized,
        tol,
    ) {
        Ok((topo::BooleanResult::Body(result), _)) => Ok(Some(result)),
        Ok((topo::BooleanResult::Empty, _)) => Ok(None),
        // A copy is placed in the product's frame, where the gather
        // already grafted it and asked the box of its image
        // (`product::gather_sources`), so its move here asks the box of the
        // same placement: a product that built holds no copy this refuses.
        Err(topo::PlacedBooleanError::Placed { operand, findings }) => {
            let copy = match operand {
                topo::Operand::A => a,
                topo::Operand::B => b,
            };
            Err(Unlocalized::Refused {
                refusal: format!(
                    "copy {copy}'s image in the product's frame: {}",
                    crate::eval::NodeErrorKind::NotFinished { findings }
                ),
            })
        }
        Err(topo::PlacedBooleanError::Boolean(refusal)) => Err(Unlocalized::Refused {
            // reads-at: build — the Boolean the check runs to place the copy is a build
            refusal: refusal.render(geom_brep::recourse::Reading::Build),
        }),
    }
}

/// One connected overlap: the faces bounding it, as aggregate faces of
/// the two copies and in the intersection's own arena.
struct Component {
    /// Its solid in the intersection's arena.
    solid: SolidKey,
    /// The aggregate faces it descends from, each with its copy's index.
    sources: BTreeSet<(usize, FaceKey)>,
    /// The aggregate faces each of its own faces descends from.
    descent: BTreeMap<FaceKey, Vec<FaceKey>>,
}

/// **What an assertion over an overlap says of one verdict the pair's
/// findings carry** ([`localize`]).
enum SpokenFor {
    /// The verdict is the overlap decided, or a touch that is part of it.
    Always,
    /// Two faces the census left undecided: spoken for where both bound
    /// the overlap, whose containment check covered them.
    Over([FaceKey; 2]),
    /// Anything else.
    Never,
}

/// **The findings of one interfering pair**: one per connected solid of
/// the two copies' intersection, each quieted by [`quiet_verdicts`].
fn localize(
    product: &Product<f64>,
    operands: &Operands<'_>,
    a: usize,
    b: usize,
    evidence: Vec<ValidationError>,
    tol: Tol,
    write: &WritePair<'_>,
) -> Vec<InterferenceFinding> {
    let copy_ref = |i: usize| copy_ref(&product.copies[i]);
    let finding = |overlap, quiet: Option<(RecipeNodeId, crate::names::MemberAt)>, quieting| {
        let (quiet, quiet_at) = quiet.map_or((None, Vec::new()), |(id, at)| (Some(id), at));
        InterferenceFinding {
            a: copy_ref(a),
            b: copy_ref(b),
            evidence: evidence.clone(),
            overlap,
            quiet,
            quiet_at,
            quieting,
        }
    };
    let unlocalized = |why| vec![finding(Overlap::Unlocalized(why), None, None)];
    let result = match intersection(operands, a, b, tol) {
        Ok(Some(result)) => result,
        Ok(None) => return unlocalized(Unlocalized::Empty),
        Err(why) => return unlocalized(why),
    };
    let components = match components(product, a, b, &result) {
        Ok(components) => components,
        Err(why) => return unlocalized(why),
    };
    // **A touch between the two copies is part of their overlap where its
    // cells bound the overlap and it lies in the overlap's closure** (D10
    // `[assertions]`): at each of its places, a face of each cell bounds
    // one component there. Which cells meet at a point turns on where a
    // chart is cut, and whether the fit can be quieted does not. The touch
    // is then part of the component it lies on, whose own finding is quiet
    // or loud for it. Any other touch, and one the kernel cannot place, no
    // assertion over an overlap speaks for.
    let band = Band::linear(tol).ok();
    let places = band.map(|band| topo::ContactPlaces::new(&product.body, band));
    let on_overlap = |touch: &ValidationError| {
        let (Some(band), Some(places)) = (band, &places) else {
            return false;
        };
        places.of(touch).is_some_and(|places| {
            places.iter().all(|place| {
                components.iter().any(|c| {
                    topo::faces_bounded_at(&result.body, c.solid, place.point, band).is_some_and(
                        |bounding| {
                            let bounds = |face: &FaceKey| {
                                bounding.iter().any(|f| c.descent[f].contains(face))
                            };
                            place.faces.iter().all(|cell| cell.iter().any(bounds))
                        },
                    )
                })
            })
        })
    };
    let spoken: Vec<SpokenFor> = evidence
        .iter()
        .map(|error| match error {
            decided if topo::census_interference_solids(&product.body, decided).is_some() => {
                SpokenFor::Always
            }
            ValidationError::CensusUndecidable {
                a: topo::EntityId::Face(x),
                b: topo::EntityId::Face(y),
                ..
            } => SpokenFor::Over([*x, *y]),
            ValidationError::UnrecordedContact { .. } if on_overlap(error) => SpokenFor::Always,
            _ => SpokenFor::Never,
        })
        .collect();
    // A quiet finding must not carry a verdict nothing checked.
    let covered = |component: &Component| {
        spoken.iter().all(|verdict| match verdict {
            SpokenFor::Always => true,
            SpokenFor::Over(faces) => faces
                .iter()
                .all(|f| component.sources.iter().any(|(_, s)| s == f)),
            SpokenFor::Never => false,
        })
    };
    // The faces' crossings, each built once however many candidate pairs
    // a face is in (`could_quiet`).
    let mut crossings = BTreeMap::new();
    let mut out = Vec::with_capacity(components.len());
    // A face of a component, as its copy's own table names it.
    let site = |(copy, face): (usize, FaceKey)| {
        let name = product.names.name_of(&EntityRef {
            body: 0,
            key: EntityKey::Face(face),
        })?;
        let copy = copy_ref(copy);
        let face = keyed_by(name, copy.var).unwrap_or(name).clone();
        Some(FaceSite { copy, face })
    };
    // A pair of a part's pieces is spelled in the part's document: no
    // assertion of this one quiets it, or is offered for it.
    if CopyRef::pair_through(copy_ref(a), copy_ref(b)).is_some() {
        return components
            .iter()
            .map(|component| {
                let mut faces = component
                    .sources
                    .iter()
                    .map(|&source| site(source))
                    .collect::<Option<Vec<_>>>()?;
                faces.sort();
                faces.dedup();
                Some(finding(Overlap::Bounded { faces }, None, None))
            })
            .collect::<Option<Vec<_>>>()
            .unwrap_or_else(|| unlocalized(Unlocalized::Unnamed));
    }
    let verdicts = quiet_verdicts(product, a, b, &components, &result, tol);
    for (i, (component, verdict)) in components.iter().zip(verdicts).enumerate() {
        let Some(mut faces) = component
            .sources
            .iter()
            .map(|&source| site(source))
            .collect::<Option<Vec<_>>>()
        else {
            return unlocalized(Unlocalized::Unnamed);
        };
        faces.sort();
        faces.dedup();
        let pair = match &verdict {
            Quiet::By(_, _, (outer, inner)) => {
                write(*outer, *inner).map(|written| (*outer, *inner, written))
            }
            Quiet::Loud => could_quiet(
                product,
                (a, b),
                &components,
                i,
                &result,
                tol,
                &mut crossings,
                write,
            ),
            Quiet::Refused(_) => None,
        };
        // Each face of the pair bounds the component, which names it.
        let quieting =
            pair.filter(|_| covered(component))
                .and_then(|(outer, inner, references)| {
                    Some(OpposedPair {
                        outer: site(outer)?,
                        inner: site(inner)?,
                        references,
                    })
                });
        out.push(match verdict {
            Quiet::Loud => finding(Overlap::Bounded { faces }, None, quieting),
            Quiet::By(assertion, at, _) if covered(component) => {
                finding(Overlap::Bounded { faces }, Some((assertion, at)), quieting)
            }
            Quiet::By(..) => finding(Overlap::Bounded { faces }, None, quieting),
            Quiet::Refused(refusal) => finding(
                Overlap::Unlocalized(Unlocalized::Containment { refusal }),
                None,
                None,
            ),
        });
    }
    out
}

/// A face of the product's aggregate, with its copy's index in
/// [`Product::copies`].
type CopyFace = (usize, FaceKey);

/// **The faces an assertion the quieting rule accepts could quiet the
/// component `i` over**, outer then inner, asked of the rule itself: the
/// first pair of the faces bounding it, one of copy `a` and one of copy
/// `b`, in either role order, that a holding `Gap ≤ −δ` over would be
/// one the rule takes ([`gap_assertions`]: the faces [`opposed`], the
/// gap they measure decided negative) and between whose carriers the
/// component lies as [`quiet_verdicts`] decides it ([`crossing`]). The
/// caller asks [`localize`]'s `covered` too, which no assertion changes.
/// Of those, the first an author can write so that the rule takes it
/// at every member of the assertion it makes (`write`, [`WritePair`]),
/// with what they write. `crossings` keeps each face's crossing, built
/// once.
#[allow(clippy::too_many_arguments)] // one component's reading, carried through
fn could_quiet(
    product: &Product<f64>,
    (a, b): (usize, usize),
    components: &[Component],
    i: usize,
    result: &topo::BooleanBody<f64>,
    tol: Tol,
    crossings: &mut BTreeMap<FaceKey, Result<BTreeSet<usize>, String>>,
    write: &WritePair<'_>,
) -> Option<(CopyFace, CopyFace, [QuietingRef; 2])> {
    let band = Band::linear(tol).ok()?;
    let body = &product.body;
    let of = |copy| {
        components[i]
            .sources
            .iter()
            .filter(move |(c, _)| *c == copy)
            .copied()
            .collect::<Vec<CopyFace>>()
    };
    let (from_a, from_b) = (of(a), of(b));
    let mut candidates = Vec::new();
    for &x in &from_a {
        for &y in &from_b {
            for (outer, inner) in [(x, y), (y, x)] {
                if pair_holds(body, outer, inner, band) {
                    candidates.push((outer, inner));
                }
            }
        }
    }
    candidates.into_iter().find_map(|(outer, inner)| {
        let between = [outer.1, inner.1].into_iter().all(|face| {
            let crossed = crossings
                .entry(face)
                .or_insert_with(|| crossing(body, face, components, result, tol));
            matches!(crossed, Ok(set) if !set.contains(&i))
        });
        between
            .then(|| write(outer, inner))
            .flatten()
            .map(|written| (outer, inner, written))
    })
}

/// The connected solids of `result`, each with the aggregate faces its
/// faces descend from.
///
/// # Errors
///
/// [`Unlocalized::Refused`] where which faces of the copies a face holds
/// could not be read, and [`Unlocalized::Unnamed`] where one is no face of
/// a copy.
fn components<T: topo::AtRestPolicy + Decide>(
    product: &Product<T>,
    a: usize,
    b: usize,
    result: &topo::BooleanBody<T>,
) -> Result<Vec<Component>, Unlocalized> {
    let descent = topo::FaceDescent::of(&result.naming);
    let mut out = Vec::new();
    for (solid, _) in result.body.solids() {
        let faces = result
            .body
            .faces_of_solid(solid)
            .ok_or(Unlocalized::Unnamed)?;
        let mut sources = BTreeSet::new();
        let mut faces_of = BTreeMap::new();
        for &face in &faces {
            let mut from = Vec::new();
            let held = descent.held(face).map_err(|why| Unlocalized::Refused {
                refusal: held_unread(&why),
            })?;
            for source in held {
                let copy = match source.operand {
                    topo::Operand::A => a,
                    topo::Operand::B => b,
                };
                let root = product.copies[copy]
                    .keys
                    .face(source.root)
                    .ok_or(Unlocalized::Unnamed)?;
                sources.insert((copy, root));
                from.push(root);
            }
            faces_of.insert(face, from);
        }
        out.push(Component {
            solid,
            sources,
            descent: faces_of,
        });
    }
    Ok(out)
}

/// Why which faces of the copies a face of their overlap holds was not read.
fn held_unread(why: &topo::HeldRefusal) -> String {
    format!(
        "which faces a piece of the overlap holds could not be read: {}",
        crate::names::held_refusal_text(why)
    )
}

/// What the quieting rule says of one component.
enum Quiet {
    /// No assertion quiets it.
    Loud,
    /// This assertion, as its member at these values, over these two
    /// faces, outer then inner, quiets it.
    By(RecipeNodeId, crate::names::MemberAt, (CopyFace, CopyFace)),
    /// An assertion whose faces bound it could not be checked against
    /// it, and none quiets it: the kernel could not bound the overlap
    /// against the carriers.
    Refused(String),
}

/// **The quieting rule** (D10), per component of one pair's
/// intersection: the first assertion, in document order, among the
/// product's [`GapAssertion`]s over the pair whose two faces both bound
/// the component and between whose carriers the component lies.
///
/// "Between the carriers" is decided by the kernel's own boolean: for
/// each of the assertion's two faces, the region on the far side of
/// its carrier from its copy's material is built as a solid
/// ([`beyond`]) and intersected with the pair's components, and a
/// component lies between when neither intersection keeps any of it.
/// A component touching a carrier is between it; one that crosses it is
/// not (a sunk flange past the face it is asserted against; a pin
/// bottoming in a blind bore, against the bore, whose slug lies past
/// the bore's carrier, though not against the plate's top and the pin's
/// bottom, between which it all lies).
fn quiet_verdicts(
    product: &Product<f64>,
    a: usize,
    b: usize,
    components: &[Component],
    result: &topo::BooleanBody<f64>,
    tol: Tol,
) -> Vec<Quiet> {
    let mut verdicts: Vec<Quiet> = components.iter().map(|_| Quiet::Loud).collect();
    for g in &product.gap_assertions {
        if (g.outer.0.min(g.inner.0), g.outer.0.max(g.inner.0)) != (a, b) {
            continue;
        }
        let bounded: Vec<usize> = components
            .iter()
            .enumerate()
            .filter(|(_, c)| c.sources.contains(&g.outer) && c.sources.contains(&g.inner))
            .filter(|(i, _)| !matches!(verdicts[*i], Quiet::By(..)))
            .map(|(i, _)| i)
            .collect();
        if bounded.is_empty() {
            continue;
        }
        let outside = [g.outer.1, g.inner.1]
            .into_iter()
            .map(|face| crossing(&product.body, face, components, result, tol))
            .collect::<Result<Vec<_>, String>>()
            .map(|sets| sets.into_iter().flatten().collect::<BTreeSet<usize>>());
        for i in bounded {
            match &outside {
                Ok(crossed) if !crossed.contains(&i) => {
                    verdicts[i] = Quiet::By(g.assertion, g.at.clone(), (g.outer, g.inner));
                }
                Ok(_) => {}
                Err(refusal) => {
                    if matches!(verdicts[i], Quiet::Loud) {
                        verdicts[i] = Quiet::Refused(refusal.clone());
                    }
                }
            }
        }
    }
    verdicts
}

/// The components of `result` that reach past the carrier of the
/// aggregate face `face`, away from its copy's material.
///
/// # Errors
///
/// Why the kernel could not answer: a carrier or a component face with
/// no lane here, or the boolean's own refusal.
fn crossing(
    aggregate: &Body<f64>,
    face: FaceKey,
    components: &[Component],
    result: &topo::BooleanBody<f64>,
    tol: Tol,
) -> Result<BTreeSet<usize>, String> {
    let beyond = beyond(aggregate, face, &result.body, tol)?;
    let kept = match topo::intersect(&result.body, &beyond, tol) {
        Ok(topo::BooleanResult::Empty) => return Ok(BTreeSet::new()),
        Ok(topo::BooleanResult::Body(kept)) => kept,
        // reads-at: build — the intersection the check runs is a build
        Err(refusal) => return Err(refusal.render(geom_brep::recourse::Reading::Build)),
    };
    let descent = topo::FaceDescent::of(&kept.naming);
    let of_solid: BTreeMap<SolidKey, usize> = components
        .iter()
        .enumerate()
        .map(|(i, c)| (c.solid, i))
        .collect();
    let mut out = BTreeSet::new();
    for (solid, _) in kept.body.solids() {
        let mut named = false;
        for f in kept.body.faces_of_solid(solid).unwrap_or_default() {
            let held = descent.held(f).map_err(|why| held_unread(&why))?;
            for source in held.iter().filter(|s| s.operand == topo::Operand::A) {
                if let Some(&i) = result
                    .body
                    .solid_of_face(source.root)
                    .and_then(|s| of_solid.get(&s))
                {
                    out.insert(i);
                    named = true;
                }
            }
        }
        // A kept piece bounded by the beyond solid's faces alone lies
        // inside some component and names none: every one is crossed.
        if !named {
            out.extend(0..components.len());
        }
    }
    Ok(out)
}

/// **The region past the carrier of aggregate face `face`**, away from
/// its copy's material, as a solid that holds every point of `result`
/// in that region: a box on the far side of a plane, the solid
/// cylinder inside a bore, the tube outside a pin, the ball inside a
/// socket, the shell outside a ball. Its sizes come from the reach of
/// `result`'s faces.
///
/// # Errors
///
/// A carrier with no arm here (a cone, a torus), a face of `result`
/// whose reach this cannot bound, or a construction refusal.
fn beyond(
    aggregate: &Body<f64>,
    face: FaceKey,
    result: &Body<f64>,
    tol: Tol,
) -> Result<topo::AtRestBody<f64>, String> {
    use crate::eval::measure::{Carrier, carrier_of, reach_of};
    use geom_core::{Point2, RigidMotion};
    use profile::{ArcData, Step, Target};
    let band = Band::linear(tol).map_err(|e| e.to_string())?;
    let carrier = carrier_of(
        crate::eval::Seat::own(aggregate),
        EntityRef {
            body: 0,
            key: EntityKey::Face(face),
        },
        band,
    );
    let origin = match &carrier {
        Carrier::Plane { origin, .. } => *origin,
        Carrier::Cylinder { axis, .. } => axis.origin,
        Carrier::Sphere { center, .. } => *center,
        _ => return Err("the containment check has no lane for this carrier".to_owned()),
    };
    let surface = aggregate
        .face_surface(face)
        .map_err(|miss| format!("the carrier's surface is unreadable: {miss}"))?;
    // The region is sized to hold every face of the overlap: each face's
    // cover's farthest from the carrier's point.
    let mut reach = 0.0_f64;
    for (f, _) in result.faces() {
        let r = reach_of(result, f, origin, band).ok_or("a face of the overlap with no cover")?;
        reach = reach.max(r);
    }
    let pad = reach.mul_add(0.5, 1e3 * tol.eps());
    let span = reach + pad;
    let rectangle = |h: f64| {
        vec![
            Step::Start(Point2::new(-h, -h)),
            Step::LineTo(Target::Point(Point2::new(h, -h))),
            Step::LineTo(Target::Point(Point2::new(h, h))),
            Step::LineTo(Target::Point(Point2::new(-h, h))),
            Step::LineTo(Target::Start),
        ]
    };
    let circle = |radius: f64| {
        vec![Step::Circle {
            centre: Point2::new(0.0, 0.0),
            radius,
        }]
    };
    // An arc on to `(0, to)` on the sketch's y axis, a half-turn with
    // bulge `b`.
    let meridian = |to: f64, b: f64| {
        Step::ArcTo(ArcData::Bulge {
            target: Target::Point(Point2::new(0.0, to)),
            b,
        })
    };
    // The region is turned with the carrier's own chart, so it moves
    // with the inputs and not with the computing axes. A convex round
    // face (a pin, a ball) has its material inside the carrier, so the
    // region past it is the tube or the shell around it; a concave one
    // (a bore, a socket) the solid inside it.
    let sketch = match (carrier, surface) {
        (
            Carrier::Plane {
                origin, outward, ..
            },
            topo::Surface::Plane { frame },
        ) => Sketch {
            base: origin,
            normal: outward.vec(),
            reference: frame.u_ref(),
            loops: vec![rectangle(span)],
            sweep: Region::Extrude(span),
        },
        (Carrier::Cylinder { axis, round, .. }, topo::Surface::Cylinder { frame, .. }) => {
            let radius = round.radius();
            Sketch {
                base: axis.origin - axis.dir.get() * span,
                normal: axis.dir.get(),
                reference: frame.u_ref(),
                loops: if round.convex() {
                    vec![circle(radius + 2.0 * span), circle(radius)]
                } else {
                    vec![circle(radius)]
                },
                sweep: Region::Extrude(2.0 * span),
            }
        }
        // The sketch plane holds the sphere's axis as its y, so the
        // revolve puts the region's poles on the carrier's own.
        (Carrier::Sphere { center, round, .. }, topo::Surface::Sphere { frame, .. }) => {
            let (radius, pole, along) = (round.radius(), frame.axis_unit().get(), frame.u_ref());
            // Every point of the overlap lies within `reach < span` of
            // the centre, so a ball's shell out to `radius + span` holds
            // every one past its carrier.
            let outer = radius + span;
            Sketch {
                base: center,
                normal: along.cross(pole),
                reference: along,
                loops: vec![if round.convex() {
                    vec![
                        Step::Start(Point2::new(0.0, -outer)),
                        meridian(outer, 1.0),
                        Step::LineTo(Target::Point(Point2::new(0.0, radius))),
                        meridian(-radius, -1.0),
                        Step::LineTo(Target::Start),
                    ]
                } else {
                    vec![
                        Step::Start(Point2::new(0.0, -radius)),
                        meridian(radius, 1.0),
                        Step::LineTo(Target::Start),
                    ]
                }],
                sweep: Region::Revolve,
            }
        }
        _ => unreachable!("the carrier is the face's own surface, matched above"),
    };
    let frame = RigidMotion::from_axis_and_reference(
        sketch.base,
        sketch.normal,
        sketch.reference,
        AtRestRead::BeyondFrame,
        band,
    )
    .map_err(|_| "the carrier's chart spans no frame")?;
    let loops = sketch
        .loops
        .iter()
        .map(|steps| profile::replay(steps, tol).map_err(|e| format!("{e:?}")))
        .collect::<Result<Vec<_>, String>>()?;
    let plane = profile::SketchPlane::from_frame(frame);
    let validated = profile::ConstructedProfile::new(plane, loops)
        .validate(tol)
        .map_err(|e| e.to_string())?;
    match sketch.sweep {
        Region::Extrude(depth) => sweep::extrude(
            &validated,
            sweep::Extrusion::straight(depth, sweep::ExtrudeSide::Along),
            tol,
        )
        .map(|swept| swept.body)
        // reads-at: build — the extrusion the check runs is a build
        .map_err(|e| e.render(geom_brep::recourse::Reading::Build)),
        Region::Revolve => sweep::revolve(
            &validated,
            sweep::RevolveAxis {
                origin: Point2::new(0.0, 0.0),
                dir: geom_core::Vec2::new(0.0, 1.0),
            },
            sweep::Revolution::Full,
            tol,
        )
        .map(|turned| turned.body)
        // reads-at: build — the revolve the check runs is a build
        .map_err(|e| e.render(geom_brep::recourse::Reading::Build)),
    }
}

/// **The sketch [`beyond`] sweeps its region from**: the frame's base
/// point, its normal and its reference, the loops in its plane, and how
/// they are swept.
struct Sketch {
    base: geom_core::Point3<f64>,
    normal: geom_core::Vec3<f64>,
    reference: geom_core::Vec3<f64>,
    loops: Vec<Vec<profile::Step<f64>>>,
    sweep: Region,
}

/// How [`beyond`] sweeps its loops: along the frame's normal this
/// deep, or a full turn about the sketch's y axis.
enum Region {
    Extrude(f64),
    Revolve,
}
