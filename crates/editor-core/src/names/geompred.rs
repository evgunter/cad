//! **Geometric selector predicates** (LIB-SEL1; `docs/SELECT-DESIGN.md`
//! §1, ratified #286) — the vocabulary [`select_where`](super::select_where) filters a
//! structural selection with.
//!
//! # One implementation, two doors
//!
//! The geometric tests themselves are the KERNEL's ([`topo::query`],
//! the kernel query seat): kind mirrors, kind-set comparands, the
//! per-key predicates and the decided distance funnel are defined
//! there, beside `Body`, and re-exported here — the contact
//! vocabulary's layering shape (defined lowest, re-exported upward), so the
//! document door and a kernel-direct caller run the same one
//! implementation. What this module OWNS is everything name-flavored:
//! the [`GeomPred`] atom vocabulary (whose reference face is a recipe
//! read), its resolution against an evaluation ([`prepare`]),
//! and the [`SelectRefusal`]s that name the candidate a refusal is
//! about.
//!
//! # The load-bearing split: EXACT vs DECIDED
//!
//! The design's central observation is that the predicate alphabet
//! splits in two, and only one half is a margins-discipline site.
//!
//! - **EXACT** — [`GeomPred::CurveKind`], [`GeomPred::SurfaceKind`],
//!   [`GeomPred::AdjacentKinds`] read the carrier's enum TAG. Post-#256
//!   (always-promote; "exact analytic geometry has exactly one native
//!   representation") the tag IS the semantic kind: no plane-shaped
//!   NURBS hides from a tag match on the main path. These atoms are
//!   total, deterministic, trivially equivariant (kinds are
//!   motion-invariant) and scalar-independent. They go through NO
//!   funnel and carry NO margin, deliberately: minting a fake margin
//!   for a tag match would be dimension-laundering in the other
//!   direction. Documented residual — geometry that is value-analytic
//!   but declared/structured as a spline does not tag-match; that is
//!   #256's intended semantics, not a defect (the recipe said spline,
//!   the selector believes the recipe).
//! - **DECIDED** — [`GeomPred::Offset`] is a real numeric
//!   comparison and therefore a `k_stats::decide` site with a named
//!   `sel_*` predicate, an honest [`geom_core::Margin`] door,
//!   and a typed refusal on an in-band candidate. It participates in
//!   the K census exactly like a kernel site (GS-Q1 ruled (a): the
//!   naming convention does the separating, not a second funnel).
//!   [`GeomPred::FaceLean`] is the other. Each decides a length that the
//!   kernel measures over the whole entity and bounds from both sides
//!   ([`topo::query::offsets`], [`topo::query::face_lean`]).
//!
//! # Position is relative to the body's own geometry, never world-frame (GS-Q6)
//!
//! A raw "z ≈ 1" filter bakes an absolute frame into a selection rule,
//! which the margins discipline's intrinsic-quantities preference
//! forbids. [`GeomPred::Offset`] instead measures from a planar
//! face of the body selected from (D10: a pose is read off geometry),
//! so the rule commutes with rigid motions: the body and its face move
//! together and the selection is unchanged. A pull direction is read the
//! same way ([`GeomPred::FaceLean`]): the way a planar face of the body
//! faces, never a vector stated in the world.
//!
//! # Reserved, unbuilt: convexity (GS-Q2)
//!
//! No 3D edge-convexity predicate exists in the kernel (the only
//! shipped convex/reflex classification is the 2D vertex-sector one in
//! `topo::boolean::sectors`), its honest comparand is not obviously a
//! length (likely a flagged-lane ledger conversation), and the demand
//! evidence is a COMMENT, not a call site — P10 got "concave rim" via
//! an adjacent-kind pair, which this module ships. The names
//! `GeomPred::Convex` / `GeomPred::Reflex` are reserved by this note
//! and deliberately NOT built: a wrong margin design shipped into a
//! public API is far more expensive than a follow-up unit.

use crate::say;
use geom_core::{Band, BandError, Decide, Sign};
use topo::query;

use crate::eval::Evaluation;
use crate::expr::{Dimension, VarEnv};
use crate::names::InterrogateError;
use crate::names::role::StableName;
use crate::names::table::EntityKey;

// The kernel query seat's vocabulary, re-exported at its historical
// home so this crate's public surface is unchanged (see the module
// docs' layering note).
pub use crate::pose::SelectionRead;
pub use topo::query::{CurveKind, CurveKindSet, LeanUnread, OffsetUnread, SurfaceKindSet};

/// The comparison that [`OffsetIs`] makes of one end of an entity's
/// offsets against its stated value: the SIGN trilean, never a bare float
/// equality.
///
/// `Approx` is the funnel's `Zero` arm — "within the document's
/// ε-band of the stated value" — which is the only honest reading of
/// "equals" for a measured length. `Greater`/`Less` are the strict
/// arms; a candidate whose margin lands INSIDE the band answers
/// neither and refuses (see [`SelectRefusal::InBand`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Cmp {
    /// Within the ε-band of the value.
    Approx,
    /// Definitely greater than the value.
    Greater,
    /// Definitely less than the value.
    Less,
}

impl Cmp {
    /// The lowercase symbol, for refusal rendering.
    #[must_use]
    pub fn symbol(self) -> &'static str {
        match self {
            Self::Approx => "~=",
            Self::Greater => ">",
            Self::Less => "<",
        }
    }

    /// The sign of what is compared less the value, where this holds.
    fn sign(self) -> Sign {
        match self {
            Self::Approx => Sign::Zero,
            Self::Greater => Sign::Positive,
            Self::Less => Sign::Negative,
        }
    }
}

/// **What a [`GeomPred::Offset`] asks of an entity's offsets**: of the one
/// that every point has, or of the least or the greatest of them, against a
/// stated `V`.
///
/// "Offset above 5" has no spelling, since it does not say whether all of
/// the entity is meant or some of it: all of it above is the least above,
/// and "it reaches past" is the greatest above.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum OffsetIs<V = crate::Formula> {
    /// `offset = v`: every point is offset by the value.
    At(V),
    /// `min offset`: the least compares so against the value.
    Min(Cmp, V),
    /// `max offset`: the greatest compares so against the value.
    Max(Cmp, V),
}

impl<V> OffsetIs<V> {
    /// The value stated.
    fn value(&self) -> &V {
        match self {
            Self::At(v) | Self::Min(_, v) | Self::Max(_, v) => v,
        }
    }

    /// The same question of `value`.
    fn of<U>(&self, value: U) -> OffsetIs<U> {
        match self {
            Self::At(_) => OffsetIs::At(value),
            Self::Min(cmp, _) => OffsetIs::Min(*cmp, value),
            Self::Max(cmp, _) => OffsetIs::Max(*cmp, value),
        }
    }
}

/// **Which way a face leans against a pull direction**, by its outward
/// normal, the one pointing out of the material: every face a
/// [`GeomPred::FaceLean`] reads is exactly one of these.
///
/// A mould's half drawn off along the pull releases a face that leans
/// [`With`](Self::With) it. A wall leans with the pull where it narrows
/// the part that way, a cap where it faces that way, and a pocket's wall
/// where it widens the pocket that way.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Lean {
    /// It leans with the pull, and nowhere against it.
    With,
    /// It leans against the pull, and nowhere with it: an undercut wall,
    /// and the cap at the end away from the pull.
    Against,
    /// It leans neither way: every line of it up the pull is parallel to
    /// the pull, as an undrafted wall is.
    Parallel,
    /// It leans with the pull in one part and against it in another, as
    /// a rod lying across the pull does.
    Both,
}

impl Lean {
    /// Every one of them, in declaration order.
    pub const ALL: [Self; 4] = [Self::With, Self::Against, Self::Parallel, Self::Both];

    /// Whether a face so leaning leans `[with, against]` the pull
    /// anywhere.
    fn ways(self) -> [bool; 2] {
        match self {
            Self::With => [true, false],
            Self::Against => [false, true],
            Self::Parallel => [false, false],
            Self::Both => [true, true],
        }
    }
}

/// **A set of [`Lean`]s**, [`GeomPred::FaceLean`]'s comparand, so one
/// atom asks which faces lean against the pull anywhere, which is
/// `Against` or `Both`.
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct LeanSet(u8);

impl core::fmt::Debug for LeanSet {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_set().entries(self.iter()).finish()
    }
}

impl LeanSet {
    /// The set of exactly these leans. An empty set matches nothing.
    #[must_use]
    pub fn of(leans: impl IntoIterator<Item = Lean>) -> Self {
        Self(leans.into_iter().fold(0, |set, lean| set | lean_bit(lean)))
    }

    /// The set of one lean.
    #[must_use]
    pub fn just(lean: Lean) -> Self {
        Self::of([lean])
    }

    /// Whether `lean` is a member.
    #[must_use]
    pub fn contains(self, lean: Lean) -> bool {
        self.0 & lean_bit(lean) != 0
    }

    /// Whether the set is empty (matches nothing).
    #[must_use]
    pub fn is_empty(self) -> bool {
        self.0 == 0
    }

    /// The members, in [`Lean::ALL`] order.
    pub fn iter(self) -> impl Iterator<Item = Lean> {
        Lean::ALL.into_iter().filter(move |k| self.contains(*k))
    }

    /// **Whether the set holds the lean of a face that is known to lean
    /// `[with, against]` the pull**, or not to, or neither (`None`):
    /// `None` where that leaves leans both in the set and out of it.
    fn holds(self, known: [Option<bool>; 2]) -> Option<bool> {
        let mut possible = Lean::ALL.into_iter().filter(|lean| {
            let ways = lean.ways();
            (0..2).all(|way| known[way].is_none_or(|leans| leans == ways[way]))
        });
        let first = self.contains(possible.next()?);
        possible
            .all(|lean| self.contains(lean) == first)
            .then_some(first)
    }

    /// **The way that leaves [`Self::holds`] without an answer**: the
    /// first that is not known, and on which the answer turns for some
    /// lean that is still possible. `None` where there is an answer.
    fn turns_on(self, known: [Option<bool>; 2]) -> Option<usize> {
        (0..2).find(|&way| {
            let other = known[1 - way].map_or(vec![false, true], |leans| vec![leans]);
            known[way].is_none()
                && other.into_iter().any(|other| {
                    let [out, within] = [false, true].map(|leans| {
                        let mut known = [Some(other); 2];
                        known[way] = Some(leans);
                        self.holds(known)
                    });
                    out != within
                })
        })
    }
}

/// A lean's bit in a [`LeanSet`]: its place in [`Lean::ALL`], which is
/// declaration order.
const fn lean_bit(lean: Lean) -> u8 {
    1 << lean as u8
}

/// One geometric atom. A `&[GeomPred]` is their CONJUNCTION — the
/// algebra stays union-of-conjunctions end to end (run
/// [`select_where`](super::select_where) twice and concatenate for a
/// geometric union, exactly as the structural selector's union works).
///
/// Every atom is POINTWISE: there is no ordering, no "nearest", no
/// "first". That is deliberate — the S8 selection-ladder problem
/// (choosing ONE of several) never arises, so v1 needs no tie-break
/// design; a future "nearest entity to X" door is where that
/// precedent would bind.
#[derive(Debug, Clone, PartialEq)]
pub enum GeomPred {
    /// EXACT: the edge's certified carrier is one of these kinds.
    /// Non-edge names never match; an edge whose carrier is not
    /// certified (a null scaffold) never matches — exact atoms are
    /// TOTAL, so "no carrier" is an honest no, not a refusal.
    CurveKind(CurveKindSet),
    /// EXACT: the face's surface is one of these kinds. Non-face names
    /// never match.
    SurfaceKind(SurfaceKindSet),
    /// EXACT: the two faces across an EDGE have kinds drawn one from
    /// each set — UNORDERED, so `(Plane, Sphere)` matches a rim
    /// whichever half-edge carries which. The unordered reading is
    /// what makes the atom equivariant under a reflection that swaps
    /// the sides. Non-edge names never match.
    AdjacentKinds(SurfaceKindSet, SurfaceKindSet),
    /// DECIDED: how far the entity's points are offset from the plane of
    /// one of the body's own planar faces, along its outward normal,
    /// compared against a stated length.
    ///
    /// `from` names a face of the body selected from, read as a plane
    /// (D10: a face reads as a plane), which is what keeps the rule
    /// equivariant: the face moves with the body and the selection
    /// commutes. It is the whole plane, past the face's edges.
    ///
    /// **An entity is where all its points are**: a face as its edges end
    /// it, an edge between its vertices, a vertex, a whole body
    /// ([`topo::query::offsets`]). A wall that runs from the floor to the
    /// top does not lie half way between them: a bare offset
    /// ([`OffsetIs::At`]) that the points do not share is a no and never a
    /// refusal. The atom refuses only where an end that decides the answer
    /// is in the band, or is bounded too loosely to tell
    /// ([`SelectRefusal::InBand`]), or is not bounded at all
    /// ([`SelectRefusal::OffsetUnread`]).
    Offset {
        /// The planar face measured from, as the selected body names it.
        from: StableName,
        /// What is asked, and of which length: a quantity, or a formula
        /// over the document's variables by id. `Dimension::Length` —
        /// any other dimension refuses, and so does a name, which only
        /// a document's edit door resolves.
        is: OffsetIs,
    },
    /// DECIDED: how the face leans against a pull direction is one of
    /// these leans.
    ///
    /// The pull is the way one of the body's own planar faces faces, its
    /// outward normal, so the rule moves with the body as
    /// [`Self::Offset`]'s does. The pull opposite to it is asked
    /// for by the opposite [`Lean`]s.
    ///
    /// A face leans one way where one of its steepest lines moves more than
    /// ε sideways as it leans that way ([`topo::query::face_lean`]): on a
    /// planar wall, the sine of its lean times its longest such line. The
    /// whole face answers, and never its surface past its edges. What is
    /// left undecided refuses only where it could change whether the face
    /// is in the set, so "leans back anywhere", `Against` or `Both`, is
    /// answered once the face is known to lean against the pull. A spline
    /// or a spindle face refuses ([`SelectRefusal::LeanUnread`]). Non-face
    /// names never match.
    FaceLean {
        /// The planar face whose outward normal is the pull, as the
        /// selected body names it.
        pull: StableName,
        /// The leans a candidate may have.
        leans: LeanSet,
    },
    // RESERVED, unbuilt (GS-Q2): `Convex` / `Reflex`. See the module
    // docs — the slot is named there so the door is visibly open.
}

/// Why [`select_where`](super::select_where) could not answer.
///
/// The structural [`select`](fn@super::select) is infallible; adding
/// DECIDED predicates adds two honesty obligations it never had —
/// an indeterminate margin must not silently include OR exclude a
/// candidate, and a tied name whose candidates DISAGREE cannot be
/// half-selected. Both are refusals here rather than filter outcomes,
/// because silence in either direction lies about the result set.
///
/// A purely-EXACT filter produces neither margin refusal on a
/// well-formed name table: the exact atoms are total, so
/// [`InBand`](Self::InBand) and [`TiedDisagrees`](Self::TiedDisagrees)
/// are unreachable without a decided atom. The rest of the enum is not
/// gated on a decided atom at all. [`Unreadable`](Self::Unreadable)
/// answers a table entry pointing at a body index its node's payload
/// does not have — an emitter invariant violation rather than a query
/// outcome, and reported rather than swallowed. [`Band`](Self::Band)
/// answers the ambient tolerance, which `select_where` asks about
/// unconditionally before it reads a single candidate. The static
/// faults of a malformed query — [`NotAPlane`](Self::NotAPlane),
/// [`FaceUnresolved`](Self::FaceUnresolved),
/// [`NotALength`](Self::NotALength), [`BadValue`](Self::BadValue) —
/// are about the query, not about the filter's exactness.
/// One door with one contract was preferred over splitting into an
/// infallible and a fallible materializer.
#[derive(Debug)]
#[non_exhaustive]
pub enum SelectRefusal {
    /// A candidate's decided margin landed strictly inside the
    /// ambiguity band: neither side of the comparison is certified.
    /// Including it would be a razor-thin selection cliff, excluding
    /// it would be a silent drop — so the query refuses and NAMES the
    /// candidate.
    InBand {
        /// The candidate whose margin was indeterminate.
        name: Box<StableName>,
        /// What was decided of it.
        read: SelectionRead,
        /// The funnel's own diagnostic (margin, band, recourse).
        source: geom_core::Indeterminate,
    },
    /// A TIED name's candidates disagreed: some matched the
    /// conjunction and some did not. All-match includes the name
    /// (still tied — downstream still owns the ambiguity refusal),
    /// none-match excludes it; MIXED cannot be half-selected (GS-Q4).
    TiedDisagrees {
        /// The tied name.
        name: Box<StableName>,
        /// How many of its candidates matched.
        matched: usize,
        /// How many candidates the tie has.
        candidates: usize,
    },
    /// The candidate's body could not be read: its table entry points past
    /// its node's payload.
    Unreadable {
        /// The candidate that could not be read.
        name: Box<StableName>,
        /// Why.
        error: InterrogateError,
    },
    /// How far a candidate's points are offset could not be bounded: a
    /// face whose region nothing bounds, or an edge with no certified
    /// curve.
    OffsetUnread {
        /// The candidate that could not be read.
        name: Box<StableName>,
        /// Why.
        error: OffsetUnread,
    },
    /// Which way a candidate face leans could not be bounded: a kind of
    /// surface whose normal nothing bounds, or a face whose region
    /// nothing does.
    LeanUnread {
        /// The candidate that could not be read.
        name: Box<StableName>,
        /// Why.
        error: LeanUnread,
    },
    /// A candidate's body and the face the query reads could not be put
    /// in one frame: the relative map between the two bodies' frames
    /// overflowed.
    Frame {
        /// The candidate that could not be read.
        name: Box<StableName>,
        /// The map's own refusal.
        error: geom_core::RigidMotionError,
    },
    /// The face a query measures from is not planar.
    NotAPlane {
        /// The face, as the query named it.
        face: Box<StableName>,
    },
    /// The face a query measures from names no face of the body
    /// selected from, or its plane could not be read back.
    FaceUnresolved {
        /// The face, as the query named it.
        face: Box<StableName>,
    },
    /// The stated value is not a length (`Dimension::Length`) — the
    /// comparand of a distance must be a distance.
    NotALength {
        /// What dimension the expression actually has.
        dim: crate::expr::Dimension,
    },
    /// The stated value expression did not evaluate.
    BadValue(crate::expr::EvalError),
    /// The ambiguity band itself could not be built from the ambient
    /// tolerance, so nothing below it can be classified — carrying the
    /// constructor's own diagnostic, because the cause is NOT unique.
    ///
    /// A [`Tolerance`](geom_core::tolerance::Tolerance) that passed its
    /// own validation still reaches **both** arms of
    /// [`Band::linear`]'s `# Errors` — K·ε overflowing to infinity at
    /// an ε near `f64::MAX`, and K·ε rounding back down onto ε at a
    /// subnormal one. They sit at opposite ends of one axis and want
    /// opposite repairs, so the query reports which one it hit rather
    /// than the fact that it hit one.
    ///
    /// The conditions are stated once, at
    /// [`Band::linear`](geom_core::Band::linear), and deliberately not
    /// restated here: two copies of one derivation are two things to
    /// keep true, and this one has already drifted apart from that one.
    Band(BandError),
    /// The read is a family read whole: a selection reads one body, so
    /// it is asked of one member, `xs[i]` (REFERENCES DM3).
    Family {
        /// The family's operation.
        node: crate::RecipeNodeId,
    },
    /// The read holds no member at the index values asked: no family,
    /// or values past its members.
    NoMember {
        /// The read's operation.
        node: crate::RecipeNodeId,
        /// The index values asked, outermost first.
        member: Vec<u32>,
    },
}

// The human-readable rendering (LIB-DOORS F6 shape): each arm states
// the PROBLEM in the query's own vocabulary — candidate, tie, band,
// reference, comparand — and NAMES the candidate the refusal is about, in
// its words.
//
// The in-band arms say the band once, through the funnel's own payload
// and ending, under the levers a query has: the geometry, and the
// tolerance where one decides. A query takes no declaration. The arms
// that wrap another layer's refusal forward that layer's words.
impl crate::spoken::Say for SelectRefusal {
    fn say(&self, f: &mut crate::Sentence, by: crate::spoken::Speaker<'_>) -> core::fmt::Result {
        let named = |f: &mut crate::Sentence, name: &StableName| say!(f, by.here().name(name));
        match self {
            // The name rides in its bracket, so a name whose words run on
            // (a join, a qualifier's list) never reads as more of the
            // question.
            Self::InBand { name, read, source } => say!(
                f,
                // The subject is written ahead of the refusal's own
                // words, which an empty subject leaves whole.
                format_args!("whether the {} (", name.kind.noun()),
                by.here().name(name),
                ") is in or out of the selection",
                format_args!(
                    "{}",
                    source.undecided("", crate::decision::ending(Some(read.erased()), source))
                )
            ),
            Self::TiedDisagrees {
                name,
                matched,
                candidates,
            } => {
                f.write_str("select: ")?;
                named(f, name)?;
                write!(
                    f,
                    " is a tied name whose {candidates} candidates disagree — {matched} match \
                     the query and the rest do not, and a tie cannot be half-selected. {}",
                    crate::sentence::Recourse(
                        "disambiguate the name, or ask something all its candidates answer alike"
                    )
                )
            }
            Self::Unreadable { name, error } => {
                f.write_str("select: ")?;
                named(f, name)?;
                say!(
                    f,
                    " could not be read to decide the query: ",
                    crate::spoken::Said(error, by)
                )
            }
            Self::OffsetUnread { name, error } => {
                f.write_str("select: ")?;
                named(f, name)?;
                write!(
                    f,
                    " could not be measured to decide the query: {error}. {}",
                    crate::sentence::Recourse(
                        "narrow the selection by kind ahead of the offset, which leaves this out \
                         of the answer, so look at it by itself"
                    )
                )
            }
            Self::LeanUnread { name, error } => {
                f.write_str("select: ")?;
                named(f, name)?;
                write!(
                    f,
                    " could not be read to decide the query: {error}. {}",
                    crate::sentence::Recourse(
                        "narrow the selection by surface kind ahead of the lean, which leaves \
                         this face out of the answer, so look at it by itself"
                    )
                )
            }
            Self::Frame { name, error } => {
                f.write_str("select: ")?;
                named(f, name)?;
                write!(
                    f,
                    " could not be read into the frame of the plane it is measured from: {error}"
                )
            }
            Self::NotAPlane { face } => {
                f.write_str("select: the query measures from ")?;
                named(f, face)?;
                write!(
                    f,
                    ", which is not planar. {}",
                    crate::sentence::Recourse("point the query at a planar face")
                )
            }
            Self::FaceUnresolved { face } => {
                f.write_str("select: the query measures from ")?;
                named(f, face)?;
                f.write_str(", which names no readable face of the body selected from")
            }
            Self::NotALength { dim } => write!(
                f,
                "select: the comparand of a distance is a distance, and this expression has \
                 dimension {dim}"
            ),
            Self::BadValue(error) => crate::say!(
                f,
                "select: the stated value did not evaluate: ",
                crate::spoken::Said(error, by)
            ),
            Self::Band(error) => write!(
                f,
                "select: the ambiguity band itself could not be built from the ambient \
                 tolerance, so no comparison below it can be trusted: {error}"
            ),
            Self::NoMember { node, member } => say!(
                f,
                "select: ",
                by.node(*node),
                format_args!(
                    " holds no member at {member}. {}",
                    crate::sentence::Recourse("read a member the family has, one value per index"),
                    member = geom_core::prose::List(member)
                )
            ),
            Self::Family { node } => say!(
                f,
                "select: ",
                by.node(*node),
                format_args!(
                    " is a family, and a selection reads one body. {}",
                    crate::sentence::Recourse("select from one member of it, `xs[i]`")
                )
            ),
        }
    }
}

/// The sentence where no document is at hand: each node by its tag.
impl core::fmt::Display for SelectRefusal {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        crate::spoken::display_said(self, crate::spoken::Speaker::TAG, f)
    }
}

impl SelectRefusal {
    /// **The refusal as the frame holding the evaluated document says it**:
    /// each node as `doc` holds it now ([`crate::Doc::spoken`]), each
    /// name within the table `evaluation` holds it in
    /// ([`crate::Speaker::within`]). The door reads an evaluation alone,
    /// so the refusal holds ids, never a label.
    #[must_use]
    pub fn spoken<P: crate::program::ProfilePayload>(
        &self,
        doc: &crate::doc::Doc<P>,
        evaluation: &dyn crate::NameTables,
    ) -> crate::Sentence {
        crate::spoken::spoken_within(self, doc, evaluation)
    }
}

impl core::error::Error for SelectRefusal {}

// `Band::linear(tol)?` rather than a closure at every band door: the
// conversion is total and has one spelling, so there is no site at
// which the caught `BandError` could be dropped again.
impl From<BandError> for SelectRefusal {
    fn from(e: BandError) -> Self {
        Self::Band(e)
    }
}

// ---------------------------------------------------------------
// Evaluating the atoms against one resolved candidate.
//
// Split out from `select_where` so the materializer reads as the
// doctrine it implements (evaluate → resolve → store) and the
// EXACT/DECIDED asymmetry lives in one place: every arm below except
// `Offset` and `Lean` is a total tag read that cannot fail. Those two
// are the only ones that touch the funnel.
// ---------------------------------------------------------------

/// An atom with its recipe references already resolved against the
/// evaluation: the reference read once and the value expression evaluated
/// once, rather than per candidate.
pub(crate) enum Prepared<T: topo::AtRestPolicy + Decide> {
    /// [`GeomPred::CurveKind`].
    Curve(CurveKindSet),
    /// [`GeomPred::SurfaceKind`].
    Surface(SurfaceKindSet),
    /// [`GeomPred::AdjacentKinds`].
    Adjacent(SurfaceKindSet, SurfaceKindSet),
    /// [`GeomPred::Offset`], resolved.
    Offset {
        /// The plane measured from, in its body's own coordinates: a
        /// selection is a model reader, so it is decided in the frame of
        /// what it reads and composes nothing into a space.
        from: (geom_core::Point3<T>, geom_core::UnitVec3<T>),
        /// The body the plane is read off.
        on: crate::eval::Framed<T>,
        /// What is asked, its length evaluated.
        is: OffsetIs<T>,
    },
    /// [`GeomPred::FaceLean`], resolved.
    Lean {
        /// The pull, in its body's own coordinates.
        pull: geom_core::UnitVec3<T>,
        /// The body the pull is read off.
        on: crate::eval::Framed<T>,
        /// The leans a candidate may have.
        leans: LeanSet,
    },
}

/// A planar face of the body selected from, in that body's own
/// coordinates.
struct PlanarFace<T: topo::AtRestPolicy + Decide> {
    /// The body it is a face of.
    on: crate::eval::Framed<T>,
    /// A point of its plane.
    point: geom_core::Point3<T>,
    /// Its outward normal.
    normal: geom_core::UnitVec3<T>,
}

/// The planar face `face` of the body selected from.
fn planar_face<T: topo::AtRestPolicy + Decide>(
    ev: &Evaluation<T>,
    (var, table): (crate::VarId, &super::NameTable),
    face: &StableName,
    tol: geom_core::Tol,
) -> Result<PlanarFace<T>, SelectRefusal> {
    let unresolved = || SelectRefusal::FaceUnresolved {
        face: Box::new(face.clone()),
    };
    let Some(super::table::Entry::Unique(at)) = table.lookup(face) else {
        return Err(unresolved());
    };
    let EntityKey::Face(f) = at.key else {
        return Err(unresolved());
    };
    let body = match ev.read_body(var, at.body) {
        Ok(Ok(body)) => body,
        _ => return Err(unresolved()),
    };
    let kind = topo::readback::face_carrier_kind(body.body(), f).map_err(|_| unresolved())?;
    if kind != geom::SurfaceKind::Plane {
        return Err(SelectRefusal::NotAPlane {
            face: Box::new(face.clone()),
        });
    }
    // In its body's own coordinates: a candidate and this face are read
    // into one frame, never composed into the space.
    let at = topo::readback::face_pose(body.body(), f).map_err(|_| unresolved())?;
    let normal = geom_brep::OutwardNormal::from_chart(at.axis, at.sense).vec();
    let normal =
        geom_core::UnitVec3::new(normal, query::PoseQueryRead::UnitNorm, Band::linear(tol)?)
            .map_err(|_| unresolved())?;
    Ok(PlanarFace {
        on: body.clone(),
        point: at.origin,
        normal,
    })
}

/// **Whether `face` leans against `pull` as one of `leans`**. Each way it
/// can lean is decided on its own, and the answer refuses only where what
/// is left undecided could change whether the face is in the set, a face
/// whose lean was not read being undecided both ways.
fn leans_as<T: topo::AtRestPolicy + Decide>(
    body: &topo::Body<T>,
    face: topo::FaceKey,
    (pull, leans): (geom_core::UnitVec3<T>, LeanSet),
    band: Band,
    name: &StableName,
) -> Result<bool, SelectRefusal> {
    let read = match query::face_lean(body, face, pull, band) {
        Ok(read) => read,
        Err(error) => {
            return leans
                .holds([None, None])
                .ok_or_else(|| SelectRefusal::LeanUnread {
                    name: Box::new(name.clone()),
                    error,
                });
        }
    };
    let decided = [read.with, read.against].map(|run| {
        geom_brep::extent::decide_between(
            (SelectionRead::FaceLean, SelectionRead::FaceLeanStraddle),
            geom_core::Margin::of(run.below),
            geom_core::Margin::of(run.above),
            band,
        )
    });
    let known = [0, 1].map(|way: usize| {
        decided[way]
            .as_ref()
            .ok()
            .map(|decided| decided.sign == Sign::Positive)
    });
    if let Some(held) = leans.holds(known) {
        return Ok(held);
    }
    let turned_on = leans.turns_on(known);
    let undecided = decided
        .into_iter()
        .enumerate()
        .find_map(|(way, decided)| decided.err().filter(|_| turned_on == Some(way)));
    let Some(undecided) = undecided else {
        unreachable!("a face not known to be in the set or out of it is so by a way undecided")
    };
    Err(SelectRefusal::InBand {
        name: Box::new(name.clone()),
        read: undecided.decision(),
        source: undecided.erased(),
    })
}

/// An end of an entity's offsets as its two bounds read against the value,
/// from below and from above, each a sign or undecided.
type EndRead = [Result<geom_core::Decided, geom_core::decision::Escalation<SelectionRead>>; 2];

/// **Whether an end's sign is `want`**, from the signs its two bounds leave
/// it: `None` where they leave `want` and another. A bound that is undecided
/// takes no sign away.
fn end_is(end: &EndRead, want: Sign) -> Option<bool> {
    let [below, above] = end
        .each_ref()
        .map(|bound| bound.as_ref().ok().map(|d| d.sign));
    let mut left = [Sign::Negative, Sign::Zero, Sign::Positive]
        .into_iter()
        .filter(|sign| below.is_none_or(|b| b <= *sign) && above.is_none_or(|a| *sign <= a))
        .map(|sign| sign == want);
    let first = left.next()?;
    left.all(|same| same == first).then_some(first)
}

/// **Whether the offsets of `name`'s points are as `is` asks**, from the
/// plane `from`, in the body's own coordinates. It is a no as soon as one
/// end that is asked of is not where it should be, and refuses only where
/// neither that nor the yes is decided.
fn offset_is<T: topo::AtRestPolicy + Decide>(
    body: &topo::Body<T>,
    key: EntityKey,
    from: (geom_core::Point3<T>, geom_core::UnitVec3<T>),
    is: &OffsetIs<T>,
    band: Band,
    name: &StableName,
) -> Result<bool, SelectRefusal> {
    let of = match key {
        EntityKey::Body => query::OffsetOf::Body,
        EntityKey::Face(f) => query::OffsetOf::Face(f),
        EntityKey::Edge(e) => query::OffsetOf::Edge(e),
        EntityKey::Vertex(v) => query::OffsetOf::Vertex(v),
    };
    let query::Offsets { min, max } =
        query::offsets(body, of, from, band).map_err(|error| SelectRefusal::OffsetUnread {
            name: Box::new(name.clone()),
            error,
        })?;
    let asked = match is {
        OffsetIs::At(_) => vec![(min, Sign::Zero), (max, Sign::Zero)],
        OffsetIs::Min(cmp, _) => vec![(min, cmp.sign())],
        OffsetIs::Max(cmp, _) => vec![(max, cmp.sign())],
    };
    let mut undecided = None;
    for (end, want) in asked {
        let read: EndRead = [end.below, end.above].map(|bound| {
            geom_core::k_stats::decide_reported(
                SelectionRead::Offset,
                geom_core::Margin::of(bound - *is.value()),
                band,
            )
        });
        match end_is(&read, want) {
            Some(true) => {}
            Some(false) => return Ok(false),
            None => undecided = undecided.or(Some(read)),
        }
    }
    let Some([below, above]) = undecided else {
        return Ok(true);
    };
    let cause = match (below, above) {
        (Err(cause), _) | (_, Err(cause)) => cause,
        (Ok(below), Ok(above)) => {
            geom_core::k_stats::straddle(SelectionRead::OffsetStraddle, below, above, band)
        }
    };
    Err(SelectRefusal::InBand {
        name: Box::new(name.clone()),
        read: cause.decision(),
        source: cause.erased(),
    })
}

/// Resolves every atom's recipe references once, before any candidate
/// is looked at.
///
/// # Errors
///
/// [`SelectRefusal::NotAPlane`], [`SelectRefusal::FaceUnresolved`],
/// [`SelectRefusal::NotALength`], [`SelectRefusal::BadValue`] — faults
/// of the query's own references, so they surface before a single
/// margin is taken.
pub(crate) fn prepare<T: topo::AtRestPolicy + Decide>(
    ev: &Evaluation<T>,
    (var, table): (crate::VarId, &super::NameTable),
    geom: &[GeomPred],
    params: &VarEnv<T>,
    tol: geom_core::Tol,
) -> Result<Vec<Prepared<T>>, SelectRefusal> {
    geom.iter()
        .map(|atom| match atom {
            GeomPred::CurveKind(s) => Ok(Prepared::Curve(*s)),
            GeomPred::SurfaceKind(s) => Ok(Prepared::Surface(*s)),
            GeomPred::AdjacentKinds(a, b) => Ok(Prepared::Adjacent(*a, *b)),
            GeomPred::Offset { from, is } => {
                let value = is.value();
                if value.dim() != Dimension::Length {
                    return Err(SelectRefusal::NotALength { dim: value.dim() });
                }
                let PlanarFace { on, point, normal } = planar_face(ev, (var, table), from, tol)?;
                let value = crate::expr::eval(value, params).map_err(SelectRefusal::BadValue)?;
                Ok(Prepared::Offset {
                    from: (point, normal),
                    on,
                    is: is.of(value),
                })
            }
            GeomPred::FaceLean { pull, leans } => {
                let on_pull = planar_face(ev, (var, table), pull, tol)?;
                Ok(Prepared::Lean {
                    pull: on_pull.normal,
                    on: on_pull.on,
                    leans: *leans,
                })
            }
        })
        .collect()
}

/// Whether ONE resolved candidate satisfies the whole conjunction.
///
/// `name` rides along only so a refusal can name the candidate it is
/// about — nothing here matches on it.
///
/// # Errors
///
/// [`SelectRefusal::InBand`] when a decided margin is indeterminate,
/// [`SelectRefusal::OffsetUnread`] and [`SelectRefusal::LeanUnread`] when a
/// decided atom cannot bound what it measures. The EXACT atoms never error: a missing
/// carrier, a wrong entity kind or an unreadable adjacency is an
/// honest NO, which is what makes a purely-exact filter total.
pub(crate) fn candidate_matches<T: topo::AtRestPolicy + Decide>(
    framed: &crate::eval::Framed<T>,
    key: EntityKey,
    atoms: &[Prepared<T>],
    band: Band,
    name: &StableName,
) -> Result<bool, SelectRefusal> {
    let body = framed.body();
    // What an atom reads off another body is read into the candidate's own
    // frame: `None` where the two are one frame.
    let from = |on: &crate::eval::Framed<T>| {
        framed.relative(on).map_err(|error| SelectRefusal::Frame {
            name: Box::new(name.clone()),
            error,
        })
    };
    for atom in atoms {
        let ok = match atom {
            // The kinds an atom does not apply to answer an honest NO,
            // and they are LISTED rather than swept up: an entity kind
            // added to the model is a decision about which atoms can
            // read it, and it is owed here rather than defaulted to no.
            Prepared::Curve(set) => match key {
                EntityKey::Edge(e) => query::edge_carrier_matches(body, e, *set),
                EntityKey::Body | EntityKey::Face(_) | EntityKey::Vertex(_) => false,
            },
            Prepared::Surface(set) => match key {
                EntityKey::Face(f) => query::face_surface_matches(body, f, *set),
                EntityKey::Body | EntityKey::Edge(_) | EntityKey::Vertex(_) => false,
            },
            Prepared::Adjacent(a, b) => match key {
                EntityKey::Edge(e) => query::edge_adjacent_matches(body, e, *a, *b),
                EntityKey::Body | EntityKey::Face(_) | EntityKey::Vertex(_) => false,
            },
            Prepared::Lean { pull, on, leans } => match key {
                EntityKey::Face(f) => {
                    let pull = from(on)?.map_or(*pull, |map| map.turn(*pull));
                    // question-mark: not-a-search — the atoms are asked in
                    // the order written, and one left undecided is the
                    // candidate's own refusal, as a distance's is.
                    leans_as(body, f, (pull, *leans), band, name)?
                }
                EntityKey::Body | EntityKey::Edge(_) | EntityKey::Vertex(_) => false,
            },
            Prepared::Offset {
                from: plane,
                on,
                is,
            } => {
                let plane = from(on)?.map_or(*plane, |map| {
                    (map.transform_point(plane.0), map.turn(plane.1))
                });
                // question-mark: not-a-search — as a lean's.
                offset_is(body, key, plane, is, band, name)?
            }
        };
        if !ok {
            return Ok(false);
        }
    }
    Ok(true)
}

/// **`SelectRefusal`'s variant census**, sited inside the crate
/// because `#[non_exhaustive]` binds only outside it: here the
/// census's `match` is wildcard-free and rustc checks it, so a variant
/// added to the enum stops this crate's test build until it is named
/// in `CENSUS`. That list is the roster too, and the
/// test below holds one sample per entry, so the new name is then
/// declared with no sample and the test reports it.
///
/// `tests/display_contract.rs` cannot hold this guarantee (its `match`
/// must carry a wildcard) and does not need to see this one: its own
/// roster is welded to its rendering cases there.
#[cfg(test)]
#[allow(clippy::expect_used, clippy::panic)]
mod census {
    use std::collections::BTreeSet;

    use super::*;
    use crate::names::{CapEnd, EntityKind, RoleSeg};
    use crate::node::RecipeNodeId;

    test_utils::f6_variants! {
        /// Every `SelectRefusal` variant, as the wildcard-free `match`
        /// and the roster at once.
        pub(super) const CENSUS: SelectRefusal = [
            InBand,
            TiedDisagrees,
            Unreadable,
            OffsetUnread,
            LeanUnread,
            Frame,
            NotAPlane,
            FaceUnresolved,
            NotALength,
            BadValue,
            Band,
            Family,
            NoMember,
        ];
    }

    fn name() -> Box<StableName> {
        Box::new(StableName {
            kind: EntityKind::Face,
            node: RecipeNodeId::new(0, 7),
            path: vec![RoleSeg::Cap(CapEnd::End)],
        })
    }

    fn in_band() -> geom_core::Indeterminate {
        geom_core::Indeterminate {
            margin: geom_core::MarginDiag::value(3e-11),
            band: Band::new(1e-12, 1e-9).expect("zero < escalate"),
            predicate: Some(SelectionRead::Offset.erased()),
            terminal_sliver: false,
        }
    }

    /// **A refusal names a way whose answer the set turns on**: over every
    /// set and all that can be known, there is one just where the set has
    /// no answer, and settling the other way alone never settles the set
    /// for every lean that is left. "Leans back anywhere" turns on
    /// `against` alone.
    #[test]
    fn a_set_turns_on_a_way_that_is_undecided_where_it_has_no_answer() {
        let sides = [None, Some(false), Some(true)];
        for bits in 0..16_u8 {
            let set = LeanSet::of(Lean::ALL.into_iter().filter(|l| bits & lean_bit(*l) != 0));
            for known in sides.into_iter().flat_map(|a| sides.map(|b| [a, b])) {
                let way = set.turns_on(known);
                assert_eq!(
                    way.is_none(),
                    set.holds(known).is_some(),
                    "{set:?} {known:?}"
                );
                let Some(way) = way else { continue };
                assert_eq!(known[way], None, "{set:?} {known:?}");
                let others = [false, true].map(|other| {
                    let mut known = known;
                    known[1 - way] = known[1 - way].or(Some(other));
                    set.holds(known)
                });
                assert!(others.contains(&None), "{set:?} {known:?} turns on {way}");
            }
        }
        let back = LeanSet::of([Lean::Against, Lean::Both]);
        assert_eq!(back.turns_on([None, None]), Some(1));
        assert_eq!(format!("{back:?}"), "{Against, Both}");
    }

    #[test]
    fn one_sample_per_variant_each_under_its_own_identifier() {
        let samples = [
            SelectRefusal::InBand {
                name: name(),
                read: SelectionRead::Offset,
                source: in_band(),
            },
            SelectRefusal::TiedDisagrees {
                name: name(),
                matched: 1,
                candidates: 3,
            },
            SelectRefusal::Unreadable {
                name: name(),
                error: InterrogateError::WholeBody,
            },
            SelectRefusal::OffsetUnread {
                name: name(),
                error: OffsetUnread::Unresolved,
            },
            SelectRefusal::LeanUnread {
                name: name(),
                error: LeanUnread::Kind(geom::SurfaceKind::Nurbs),
            },
            SelectRefusal::Frame {
                name: name(),
                error: geom_core::RigidMotionError::NonFinite(
                    geom_core::linalg::MotionPart::Translation,
                ),
            },
            SelectRefusal::NotAPlane { face: name() },
            SelectRefusal::FaceUnresolved { face: name() },
            SelectRefusal::NotALength {
                dim: Dimension::Angle,
            },
            SelectRefusal::BadValue(crate::expr::EvalError::ContinuousExprInCountEval {
                found: Dimension::Length,
            }),
            SelectRefusal::Band(BandError::Empty {
                zero: 5e-324,
                escalate: 5e-324,
            }),
            SelectRefusal::Family {
                node: RecipeNodeId::new(0, 7),
            },
            SelectRefusal::NoMember {
                node: RecipeNodeId::new(0, 7),
                member: vec![3],
            },
        ];
        let read: Vec<String> = samples
            .iter()
            .map(test_utils::f6::variant_identifier)
            .collect();
        let read: Vec<&str> = read.iter().map(String::as_str).collect();
        let distinct: BTreeSet<&str> = read.iter().copied().collect();
        assert_eq!(
            distinct.len(),
            read.len(),
            "two samples are one variant: {read:?}"
        );
        if let Some(report) = test_utils::census::set_difference(
            CENSUS.identifiers(),
            &read,
            "the `SelectRefusal` census and its samples disagree",
            "sampled here and absent from `CENSUS`",
            "in `CENSUS` with no sample here — add one",
        ) {
            panic!("{report}");
        }
    }
}
