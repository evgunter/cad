//! **The n-ary union, intersect and subtract** (DM4,
//! `[operations.operators]`): one operation over a list of members in
//! the author's order. A subtract's first member is the body kept and
//! every other a tool, `((m0 − m1) − m2) − …`, no tool fused with
//! another.
//!
//! It judges every member pair whose boxes meet once, as a pair
//! boolean — a subtract's body kept against each tool as a subtract,
//! and two tools as a union — then folds the members in list order,
//! `((m0 ∘ m1) ∘ m2) ∘ …`.
//! Each fold step is given the judgements' verdicts on the member it
//! joins, read through the face lineage the door advances from its own
//! steps' naming ([`MemberLineage`]), and decides no carrier pair of its
//! own; it carries the accumulation's records and the joining member's.
//! Two members are one pair: their one step is the judgement.
//!
//! Each step publishes its [`Holdings`] in member faces: exactly the
//! member faces whose area each face of the accumulation holds, and each
//! discarded face lost (`lift`). The lineage only routes the verdicts,
//! where a superset is harmless; what a face holds is read from the
//! records and, where a piece's source face holds several member faces,
//! from the piece's own region ([`super::region_meeting`]).
//!
//! **What depends on member order** (`[operations.operators]`): the
//! holdings do not, since each reading is the geometric truth of a
//! piece lying inside its source face. Which pieces a fold makes does,
//! and so where an in-band reading of a piece refuses: one member order
//! can refuse a face's holdings where another reads them. So does which
//! member's carrier description a glued face keeps.
//!
//! Where the operation stops, at a refusal or an empty result (an
//! intersect's, or a subtract whose tools take the whole kept body), the door returns what it built up to there
//! ([`NaryRun::end`]), so a caller that reads each judgement and step in
//! turn meets the operation's events in the order they happened.
//!
//! A verdict is handed to a step only here, over member bodies the door
//! holds, so no caller states a glue no record over those bodies states.

use std::cell::OnceCell;
use std::collections::btree_map::Entry;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use geom_core::k_stats::{CandidateRead, SearchSite, mark_search, try_candidate};
use geom_core::{Band, Bounds, Decide, Real, Tol};

use super::descent::FaceDescent;
use super::discard::lost_parts;
use super::holdings::{Held, HeldRefusal, Holdings};
use super::ops::boolean_op_given;
use super::overlap::{CarrierRegion, RegionCell, RegionMeets};
use super::solid_pairs::{PairStands, SolidPairs};
use super::{
    BooleanBody, BooleanError, BooleanInputs, BooleanNaming, BooleanOp, BooleanResult,
    GivenDecision, GlueVerdict, GluedPair, Operand, OperandRecords, SweepStrategy,
};
use crate::body::Body;
use crate::entity::FaceKey;
use crate::merge_faces::WallCuts;
use crate::props::AtRestPolicy;

/// The operators that take a list of members.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NaryOp {
    /// The material in any member.
    Union,
    /// The material in every member.
    Intersect,
    /// The material in the first member and in no other: the first cut
    /// by each of the rest, which are not fused with one another.
    Subtract,
}

impl NaryOp {
    /// The pair boolean each judgement and each step runs.
    pub fn op(self) -> BooleanOp {
        match self {
            Self::Union => BooleanOp::Union,
            Self::Intersect => BooleanOp::Intersect,
            Self::Subtract => BooleanOp::Subtract,
        }
    }

    /// **Whether the fold's result holds member `member`'s faces
    /// turned**: the pair rule ([`BooleanOp::holds_turned`]) with member
    /// 0 in operand A's place and every other member in B's, as each
    /// step folds a member into the accumulation of member 0's.
    fn holds_turned(self, member: usize) -> bool {
        let operand = if member == 0 { Operand::A } else { Operand::B };
        self.op().holds_turned(operand)
    }
}

/// **One member of an n-ary operation**: its finished body, whose own
/// contact records ([`crate::FinishedBody::records`]) the step that
/// joins it carries, and its rank, which orders a pairwise judgement's
/// two operands: the member of the lesser rank is operand A, the
/// earlier listed on a tie. With two members no rank is read: their one
/// step is `m0 ∘ m1`, in list order.
///
/// A member has no records beside its body:
///
/// ```compile_fail,E0560
/// fn member<'a>(
///     body: &'a topo::AtRestBody<f64>,
///     records: topo::OperandRecords,
/// ) -> topo::NaryMember<'a, f64> {
///     topo::NaryMember { body, rank: 0, records }
/// }
/// ```
///
/// ```
/// fn member(body: &topo::AtRestBody<f64>) -> topo::NaryMember<'_, f64> {
///     topo::NaryMember { body, rank: 0 }
/// }
/// ```
#[derive(Clone, Copy, Debug)]
pub struct NaryMember<'m, T: crate::props::AtRestPolicy> {
    /// The member's finished body.
    pub body: &'m T::Finished,
    /// Its rank.
    pub rank: u32,
}

/// **A member of an n-ary Boolean where it stands** ([`nary_placed`]):
/// its finished body placed in the run's computing frame
/// ([`super::Placed`]), and its rank ([`NaryMember::rank`]).
pub struct NaryPlaced<'m, T: crate::props::AtRestPolicy> {
    /// The member, placed.
    pub placed: super::Placed<'m, T::Finished>,
    /// Its rank.
    pub rank: u32,
}

/// **The member pairs certified apart** before any judgement runs:
/// each `(a, b)`, `a < b`, a pair whose two bodies are rigid images of
/// one body that its separation certificate separates
/// ([`crate::Separation::apart`]). A pair certified apart cannot meet,
/// so its judgement would glue nothing and is not run, nor is any pair of
/// faces it would show apart on one carrier ([`super::PartedPair`]) handed to
/// the fold: a step that asks after one is refused as an undecided pair is.
/// Every other pair whose hulls meet is judged.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Apart(BTreeSet<(usize, usize)>);

impl Apart {
    /// The pairs `pairs`, each read in ascending order.
    #[must_use]
    pub fn of(pairs: impl IntoIterator<Item = (usize, usize)>) -> Self {
        Self(
            pairs
                .into_iter()
                .map(|(a, b)| (a.min(b), a.max(b)))
                .collect(),
        )
    }

    /// Whether members `a` and `b` are certified apart.
    #[must_use]
    pub fn holds(&self, a: usize, b: usize) -> bool {
        self.0.contains(&(a.min(b), a.max(b)))
    }

    /// How many pairs are certified apart.
    #[must_use]
    pub fn len(&self) -> usize {
        self.0.len()
    }

    /// Whether no pair is.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

/// **A member face**: the member's place in the list and the face in
/// that member's keys.
pub type MemberFace = (usize, FaceKey);

/// **Which member faces each face of an accumulation descends from**,
/// read off each step's naming, never off a name: a piece of a face
/// descends from what the face does, a merged face from what each face
/// it absorbed does, and a face of the joining member from that face.
///
/// It routes the judgements' verdicts to the steps
/// ([`given_pairs`]), where a superset is harmless:
/// a verdict decides a carrier pair, so handing it to a face that wears
/// the carrier of a member face it lists but holds no area of decides
/// the same pair. It grows along the fold. What a face holds
/// is its [`Holdings`]. A piece of a merged face that was parted lists the
/// whole group, held or not: a list that missed one that it holds would
/// keep that member's verdict from the step.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(in crate::boolean) struct MemberLineage {
    faces: BTreeMap<FaceKey, BTreeSet<MemberFace>>,
}

impl MemberLineage {
    /// The lineage of member `member`'s own body: each face its own.
    pub(in crate::boolean) fn of_member<T: Real>(member: usize, body: &Body<T>) -> Self {
        Self {
            faces: body
                .faces()
                .map(|(f, _)| (f, BTreeSet::from([(member, f)])))
                .collect(),
        }
    }

    /// The member faces `f` descends from.
    ///
    /// # Panics
    ///
    /// Where `f` has no lineage: every face of every accumulation the
    /// door builds has one.
    #[track_caller]
    fn of(&self, f: FaceKey) -> &BTreeSet<MemberFace> {
        self.faces.get(&f).unwrap_or_else(|| {
            unreachable!(
                "accumulation face {f:?} has no member-face lineage, though the n-ary door \
                 records one for every face of every accumulation it builds"
            )
        })
    }

    /// **The member faces an input face of the step joining `member` to
    /// this accumulation descends from**: an accumulation face's lineage
    /// for operand A, the member's own face for operand B. `f` is a face
    /// of that operand as the step was given it
    /// ([`super::FaceSource::root`]).
    ///
    /// # Panics
    ///
    /// Where an operand-A face has no lineage here.
    #[track_caller]
    fn operand_faces(&self, member: usize, operand: Operand, f: FaceKey) -> BTreeSet<MemberFace> {
        match operand {
            Operand::A => self.of(f).clone(),
            Operand::B => BTreeSet::from([(member, f)]),
        }
    }

    /// The lineage of `result`, the step that joined member `member` to
    /// this accumulation with the naming `naming`.
    fn step<T: Real>(&self, member: usize, naming: &BooleanNaming, result: &Body<T>) -> Self {
        let descent = FaceDescent::of(naming);
        let faces = result
            .faces()
            .map(|(f, _)| {
                let set = descent
                    .among(f)
                    .into_iter()
                    .flat_map(|s| self.operand_faces(member, s.operand, s.root))
                    .collect();
                (f, set)
            })
            .collect();
        Self { faces }
    }
}

/// **One pairwise judgement**: members `a` (operand A) and `b`
/// (operand B), run as their own pair boolean.
#[derive(Debug)]
pub struct NaryJudgement<T: crate::props::AtRestPolicy> {
    /// Operand A's member.
    pub a: usize,
    /// Operand B's member.
    pub b: usize,
    /// The pair boolean's result. It carries each member's own records
    /// in (`BooleanInputs::of`), as any pair verb over finished bodies
    /// does (DM5: a meeting one operand already decided is that
    /// operand's record, carried); its coincidence rows are the touches
    /// it decided between the two members, which are the union's
    /// judged rows. It is read for its verdicts and records alone, so it
    /// keeps no region it lost ([`BooleanBody::lost`]).
    pub body: BooleanBody<T>,
}

/// **A judged row**: a row of one judgement's coincidences, by the
/// judgement's place in [`NaryRun::judgements`] and the row's in its
/// [`BooleanBody::coincidences`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct JudgedRow {
    /// The judgement's place.
    pub judgement: usize,
    /// The row's place.
    pub row: usize,
}

/// **The accumulation after a fold step**, a body to read and no
/// finished one: until the fold's last step the cuts that authors wrote
/// on its curved walls wait ([`WallCuts::Wait`]), so it can hold two
/// faces that the finished body holds as one. Only the last step's is
/// finished ([`Self::finished`]).
///
/// ```compile_fail,E0308
/// fn operand(step: &topo::NaryStep<f64>) -> &topo::AtRestBody<f64> {
///     &step.body.body
/// }
/// ```
#[derive(Clone, Debug)]
pub struct Accumulated<T: AtRestPolicy>(T::Finished);

impl<T: AtRestPolicy> Accumulated<T> {
    /// The finished body, where every cut is settled: `None` for a step
    /// that another follows.
    #[must_use]
    pub fn finished(&self) -> Option<&T::Finished> {
        match self.0.wall_cuts {
            WallCuts::Settled => Some(&self.0),
            WallCuts::Wait => None,
        }
    }

    /// The body alone, to read.
    pub(super) fn into_body(self) -> Body<T> {
        crate::FinishedBody::into_body(self.0)
    }
}

impl<T: AtRestPolicy> core::ops::Deref for Accumulated<T> {
    type Target = Body<T>;

    fn deref(&self) -> &Body<T> {
        &self.0
    }
}

impl<T: AtRestPolicy> super::HoldsContacts for Accumulated<T> {
    fn contacts(&self) -> &crate::ContactRecords {
        crate::FinishedBody::records(&self.0)
    }
}

impl<T: AtRestPolicy, B> BooleanBody<T, B> {
    /// This result with its body as `body` makes it.
    fn with_body<C>(self, body: impl FnOnce(B) -> C) -> BooleanBody<T, C> {
        BooleanBody {
            body: body(self.body),
            kind: self.kind,
            naming: self.naming,
            coincidences: self.coincidences,
            verdicts: self.verdicts,
            parted: self.parted,
            holdings: self.holdings,
            lost: self.lost,
            dissolved: self.dissolved,
            joined: self.joined,
        }
    }
}

impl<T: AtRestPolicy> BooleanBody<T, Accumulated<T>> {
    /// This step's result over its finished body, as a pair boolean hands
    /// one back: `None` for a step that another follows
    /// ([`Accumulated::finished`]).
    #[must_use]
    pub fn into_finished(self) -> Option<BooleanBody<T>> {
        self.body.finished()?;
        Some(self.with_body(|body| body.0))
    }
}

/// **One fold step**: member `member` joined to the accumulation of
/// every member before it (operand A) as operand B.
#[derive(Debug)]
pub struct NaryStep<T: crate::props::AtRestPolicy> {
    /// The member the step joins.
    pub member: usize,
    /// The pair boolean's result: the accumulation after the step.
    pub body: BooleanBody<T, Accumulated<T>>,
    /// Each row of the step's coincidences that restates a given pair's
    /// decision, with the rows of the judgements whose verdicts it
    /// stands for, in judgement order: by the row's place, ascending.
    pub restated: Vec<(usize, Vec<JudgedRow>)>,
    /// Per face of [`Self::body`], and per discard row of its naming,
    /// exactly the member faces whose area it holds, or why that could
    /// not be read (module docs).
    pub holdings: Holdings,
    /// Per discard row of [`Self::body`]'s naming whose region several member
    /// faces hold between them, the part that each holds, in its pieces
    /// ([`super::HeldPart`]), or why it could not be read; empty for a region
    /// that one member face holds whole.
    pub parts: Vec<LostParts<T>>,
}

/// The parts of one lost region, by the member face that holds each
/// ([`NaryStep::parts`]).
pub type LostParts<T> =
    BTreeMap<MemberFace, Result<Vec<super::HeldPart<T>>, super::overlap::OverlapRefusal>>;

impl<T: crate::props::AtRestPolicy> NaryStep<T> {
    /// The judged rows the step's row `row` restates; `None` for a row
    /// the step decided.
    pub fn restates(&self, row: usize) -> Option<&[JudgedRow]> {
        self.restated
            .binary_search_by_key(&row, |(k, _)| *k)
            .ok()
            .map(|i| self.restated[i].1.as_slice())
    }
}

/// **What an n-ary operation ran**: its judgements, then its fold
/// steps, each in the order run, and how it ended. Where it built, the
/// last step's body is the result; where it stopped, these are what it
/// ran before the stop. With two members there is no judgement apart
/// from the one step, which is the pair's.
#[derive(Debug)]
pub struct NaryRun<T: crate::props::AtRestPolicy> {
    /// Each judgement, in the order judged: every member pair whose
    /// boxes meet, in list order.
    pub judgements: Vec<NaryJudgement<T>>,
    /// Each fold step, in fold order: step `k` joins member `k + 1`.
    pub steps: Vec<NaryStep<T>>,
    /// Whether the members were judged pairwise before the fold: three
    /// or more were; two are one pair, judged by their one step.
    pub pairwise: bool,
    /// How the operation ended.
    pub end: NaryEnd,
}

/// **How an n-ary operation ended**, after the judgements and steps its
/// [`NaryRun`] holds.
#[derive(Debug)]
pub enum NaryEnd {
    /// The last step's body is the result.
    Built,
    /// An intersect whose next judgement or step is empty: the typed
    /// empty result.
    Empty,
    /// The next judgement or step refused.
    Refused(NaryRefusal),
}

impl<T: crate::props::AtRestPolicy> NaryRun<T> {
    /// The result, where the operation built: the last step's body, which
    /// [`Accumulated::finished`] gives as finished.
    pub fn result(&self) -> Option<&BooleanBody<T, Accumulated<T>>> {
        match self.end {
            NaryEnd::Built => self.steps.last().map(|s| &s.body),
            NaryEnd::Empty | NaryEnd::Refused(_) => None,
        }
    }
}

/// **Why an n-ary operation refused**, and where.
#[derive(Debug)]
pub enum NaryRefusal {
    /// Fewer than two members: one member's union is that body, and
    /// none's is not an operation's.
    Arity {
        /// How many were given.
        members: usize,
    },
    /// A member's box could not be read.
    Hull {
        /// The member.
        member: usize,
        /// The box door's refusal.
        error: Box<BooleanError>,
    },
    /// A pair's judgement refused: with three or more members, a pairwise
    /// judgement, operand A the lesser rank, so the same pair refuses
    /// alike in every member order; with two members, their one step,
    /// `a` 0 and `b` 1 in list order, no rank read.
    Judgement {
        /// Operand A's member.
        a: usize,
        /// Operand B's member.
        b: usize,
        /// The pair boolean's refusal.
        error: Box<BooleanError>,
    },
    /// The fold step joining `member` refused.
    Step {
        /// The member the step joins.
        member: usize,
        /// The pair boolean's refusal.
        error: Box<BooleanError>,
    },
    /// A class of member faces the judgements' verdicts glue, read
    /// whole across the members before any fold step, refused
    /// ([`one_description_per_class`]): no member's description holds it
    /// ([`BooleanError::ClassUnheld`], naming a face of member `kept` and
    /// a cell of member `member`), or moving `member`'s faces onto the
    /// kept description refused.
    Class {
        /// The member whose face wears the description read against, or
        /// whose description is kept.
        kept: usize,
        /// The member whose cell is the worst, or whose faces moved.
        member: usize,
        /// The refusal, in those members' keys.
        error: Box<BooleanError>,
    },
    /// Two judgements' verdicts glue one accumulation face to one face
    /// of the member a step joins under two relations: two decisions
    /// from values, of two member pairs, that a merge across their
    /// faces brought onto one pair. Or one verdict shows apart a pair of
    /// member faces that another glues, which no judgement states.
    VerdictsDisagree {
        /// The member the step joins.
        member: usize,
        /// The accumulation face.
        face: FaceKey,
        /// The member's face.
        joining: FaceKey,
    },
    /// The judgements' verdicts state two chart relations between the
    /// records of one class across the members, read before any fold
    /// step ([`one_description_per_class`]): the verdict pairing face
    /// `face_a` of member `a` with face `face_b` of member `b` contradicts
    /// the relation the class's other verdicts already gave them.
    ClassRelationsDisagree {
        /// One member of the contradicting verdict.
        a: usize,
        /// Its face, in member `a`'s keys.
        face_a: FaceKey,
        /// The other member.
        b: usize,
        /// Its face, in member `b`'s keys.
        face_b: FaceKey,
    },
}

impl NaryRefusal {
    /// The pair boolean's or the box door's refusal, wherever it was
    /// raised; `None` for an arity refusal and for verdicts that
    /// disagree, which no boolean raised.
    pub fn error(&self) -> Option<&BooleanError> {
        match self {
            Self::Arity { .. }
            | Self::VerdictsDisagree { .. }
            | Self::ClassRelationsDisagree { .. } => None,
            Self::Hull { error, .. }
            | Self::Judgement { error, .. }
            | Self::Step { error, .. }
            | Self::Class { error, .. } => Some(error),
        }
    }
}

impl NaryRefusal {
    fn write(
        &self,
        f: &mut core::fmt::Formatter<'_>,
        at: Option<geom_brep::recourse::ReadAt>,
    ) -> core::fmt::Result {
        use geom_brep::recourse::read_at;
        match self {
            Self::Arity { members } => write!(
                f,
                "an n-ary boolean takes two or more members, and was given {members}"
            ),
            Self::Hull { member, error } => {
                write!(f, "member {member}'s box: {}", read_at(error.as_ref(), at))
            }
            Self::Judgement { a, b, error } => write!(
                f,
                "the judgement of members {a} and {b}: {}",
                read_at(error.as_ref(), at)
            ),
            Self::Step { member, error } => write!(
                f,
                "the fold step joining member {member}: {}",
                read_at(error.as_ref(), at)
            ),
            Self::Class {
                kept,
                member,
                error,
            } => write!(
                f,
                "the class the judgements glue across members {kept} and {member}, read before \
                 the fold: {}",
                read_at(error.as_ref(), at)
            ),
            Self::VerdictsDisagree {
                member,
                face,
                joining,
            } => write!(
                f,
                "two judgements glue accumulation face {face} to member {member}'s face \
                 {joining} under two relations"
            ),
            Self::ClassRelationsDisagree {
                a,
                face_a,
                b,
                face_b,
            } => write!(
                f,
                "the judgements glue member {a}'s face {face_a} and member {b}'s face \
                 {face_b} into one class under two relations"
            ),
        }
    }
}

geom_brep::ended_by_write!(NaryRefusal);

impl core::error::Error for NaryRefusal {}

/// **One carrier pair a step is given**: the two members and a face of
/// each, `a`'s then `b`'s, the decision, and the judgement row that
/// recorded it, none for a face–face record's meaning
/// ([`tool_parts`]) and for a pair shown apart ([`super::PartedPair`]).
struct GivenPair<T: Real> {
    a: usize,
    b: usize,
    faces: (FaceKey, FaceKey),
    decision: GivenDecision<T>,
    row: Option<JudgedRow>,
}

/// **The n-ary union, intersect or subtract of `members`, in their
/// order** (module docs).
///
/// Each member pair whose boxes meet ([`crate::Separation::hull`]) is
/// judged as its own pair boolean, operand A the member of the lesser
/// rank ([`NaryMember::rank`]), in list order; a pair whose boxes do
/// not meet is not run. Whether one refuses depends on the members,
/// never on their order. Then the fold: step `k` joins member `k + 1`
/// to the accumulation, given each verdict on that member between its
/// face and every accumulation face whose lineage holds the verdict's
/// other face, carrying the accumulation's records and the member's.
/// Two members are one step, `m0 ∘ m1`, and no rank is read.
///
/// The operation stops at the first refusal, and an intersect or a
/// subtract at the first empty judgement or step (the typed empty
/// result); the run
/// holds what came before ([`NaryRun::end`]).
///
/// # The given channel is this door's own
///
/// A step's glue is handed to it only here, over the members the door
/// holds. Outside the crate no route states one. There is no public
/// given pair, and that privacy is the fence on both crate-private
/// routes that would state one: making one from a verdict
/// (`GluedPair::given_as` returns one) and the pair boolean that takes
/// them (`boolean_op_given`'s signature names them), so neither could be
/// named outside the crate were it public.
///
/// ```compile_fail,E0603
/// let _: Option<topo::boolean::GluedPair> = None;
/// ```
///
/// # Panics
///
/// On a kernel bug: a union judgement or step that is empty, two
/// members being finished non-empty bodies; a step's face-pair row that
/// restates none of its given pairs (debug builds); the pair boolean's
/// own.
// bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: the n-ary fold through the boolean
// door (boolean_op_given); reads no bracket of its own
pub fn nary_boolean<T: Decide + Bounds + AtRestPolicy>(
    op: NaryOp,
    members: &[NaryMember<'_, T>],
    sweep: SweepStrategy,
    tol: Tol,
) -> NaryRun<T> {
    nary_boolean_apart(op, members, &Apart::default(), sweep, tol)
}

/// [`nary_boolean`] over members some pairs of which are certified
/// apart ([`Apart`]): those pairs are not judged, and the run is the
/// one a judgement of each, gluing nothing, would make, except where a step
/// asks after two faces of such a pair on one carrier ([`Apart`]).
///
/// # Panics
///
/// As [`nary_boolean`].
// bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: the n-ary fold through the boolean
// door (boolean_op_given); reads no bracket of its own
pub fn nary_boolean_apart<T: Decide + Bounds + AtRestPolicy>(
    op: NaryOp,
    members: &[NaryMember<'_, T>],
    apart: &Apart,
    sweep: SweepStrategy,
    tol: Tol,
) -> NaryRun<T> {
    let placed: Vec<NaryPlaced<'_, T>> = members
        .iter()
        .map(|m| NaryPlaced {
            placed: super::Placed::own(m.body),
            rank: m.rank,
        })
        .collect();
    nary_placed(op, &placed, apart, sweep, tol)
        .map(|(run, _)| run)
        .unwrap_or_else(|_| unreachable!("a member in the computing frame is taken unmoved"))
}

/// **The members an n-ary run read**, each in the run's computing frame
/// ([`nary_placed`]): a member in that frame as it is held, else its
/// image there. A namer that compares the result's points with a
/// member's reads them here, where the run read them.
pub type NaryTaken<'m, T> = Vec<std::borrow::Cow<'m, <T as AtRestPolicy>::Finished>>;

/// **What [`nary_placed`] returns**: the run and the members it read, or
/// the first member, by its place, whose image past the session box
/// refused its move.
pub type NaryPlacedRun<'m, T> = Result<(NaryRun<T>, NaryTaken<'m, T>), (usize, crate::NotFinished)>;

/// **[`nary_boolean_apart`] over placed members**: each taken into the
/// run's computing frame by its placement ([`super::Placed::taken`], in
/// member order), then the run over them, returned with the members it
/// read ([`NaryTaken`]). The moves are the door's, so a member's data is
/// read into another's frame here and nowhere in its caller;
/// [`nary_boolean_apart`] is this door over members already in the
/// computing frame.
///
/// # Panics
///
/// As [`nary_boolean`].
///
/// # Errors
///
/// The first member whose image past the session box refuses its move,
/// by its place in `members`, with the box's finding.
// bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: the n-ary fold through the boolean
// door (boolean_op_given); reads no bracket of its own
pub fn nary_placed<'m, T: Decide + Bounds + AtRestPolicy>(
    op: NaryOp,
    members: &[NaryPlaced<'m, T>],
    apart: &Apart,
    sweep: SweepStrategy,
    tol: Tol,
) -> NaryPlacedRun<'m, T> {
    let taken = members
        .iter()
        .enumerate()
        .map(|(i, m)| m.placed.taken(tol).map_err(|refusal| (i, refusal)))
        .collect::<Result<Vec<_>, _>>()?;
    let read: Vec<NaryMember<'_, T>> = taken
        .iter()
        .zip(members)
        .map(|(body, m)| NaryMember {
            body: &**body,
            rank: m.rank,
        })
        .collect();
    // Two members are one pair: its one step is its judgement.
    let pairwise = read.len() > 2;
    let mut run = NaryRun {
        judgements: Vec::new(),
        steps: Vec::new(),
        pairwise,
        end: NaryEnd::Built,
    };
    let ended = steps_read(op, &read, sweep, tol)
        .and_then(|()| run_members(op, &read, apart, None, sweep, tol, &mut run));
    run.end = match ended {
        Ok(()) => NaryEnd::Built,
        Err(end) => end,
    };
    drop(read);
    Ok((run, taken))
}

/// **Whether each step of the fold may read its members whole**: no two
/// solids of one member of an intersect or a subtract overlap where another
/// member reaches them ([`super::solid_pairs::refuse_overlaps`]). A step of
/// a subtract cuts its tool out as it stands, and unites no solids of it, so a
/// tool is read as the kept body is. A union's step asks once it has run
/// (`ops::fuses_no_overlap`).
///
/// # Errors
///
/// [`NaryRefusal::Judgement`] of the member that holds the two and one that
/// reaches them ([`BooleanError::SolidsOverlap`]); [`NaryRefusal::Hull`] where
/// a member's solids could not be boxed.
// bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: reads solid pairs through SolidPairs,
// no bracket of its own
fn steps_read<T: Decide + Bounds + AtRestPolicy>(
    op: NaryOp,
    members: &[NaryMember<'_, T>],
    sweep: SweepStrategy,
    tol: Tol,
) -> Result<(), NaryEnd> {
    use super::solid_pairs::{refuse_overlaps, solid_boxes};
    if op == NaryOp::Union {
        return Ok(());
    }
    for (x, m) in members.iter().enumerate() {
        if m.body.solids().nth(1).is_none() {
            continue;
        }
        let records = crate::FinishedBody::records(m.body).carried();
        for (y, other) in members.iter().enumerate().filter(|&(y, _)| y != x) {
            let boxes = solid_boxes::<T>(other.body, tol).map_err(|error| {
                NaryEnd::Refused(NaryRefusal::Hull {
                    member: y,
                    error: Box::new(error),
                })
            })?;
            // A subtract's kept body is operand A of every pair it is in.
            let (operand, a, b) = if op == NaryOp::Subtract && y == 0 {
                (Operand::B, y, x)
            } else {
                (Operand::A, x, y)
            };
            refuse_overlaps::<T>((operand, m.body, &records), &boxes, sweep, tol).map_err(
                |error| {
                    NaryEnd::Refused(NaryRefusal::Judgement {
                        a,
                        b,
                        error: Box::new(error),
                    })
                },
            )?;
        }
    }
    Ok(())
}

/// [`nary_boolean`]'s body, filling `run`'s judgements and steps as it
/// runs, pairwise as `run` says, and ending early with how it stopped;
/// or, where `given` holds the verdicts (a cut's tool read as its
/// material, [`cut_by_material`]), the fold alone, every step given them.
// bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: the n-ary fold through the boolean
// door (boolean_op_given); reads no bracket of its own
fn run_members<T: Decide + Bounds + AtRestPolicy>(
    op: NaryOp,
    members: &[NaryMember<'_, T>],
    apart: &Apart,
    given: Option<&[GivenPair<T>]>,
    sweep: SweepStrategy,
    tol: Tol,
    run: &mut NaryRun<T>,
) -> Result<(), NaryEnd> {
    let NaryRun {
        judgements,
        steps,
        pairwise,
        ..
    } = run;
    let pairwise = *pairwise && given.is_none();
    if members.len() < 2 {
        return Err(NaryEnd::Refused(NaryRefusal::Arity {
            members: members.len(),
        }));
    }
    let refused = NaryEnd::Refused;
    let empty = |what: &str| match op {
        NaryOp::Intersect | NaryOp::Subtract => Err(NaryEnd::Empty),
        NaryOp::Union => unreachable!(
            "a union's {what} returned empty, though both operands are finished non-empty \
             bodies and their union holds each"
        ),
    };
    // Each member's box, read wherever the run judges its own pairs, its
    // two members' one step included: given verdicts judge none.
    let hulls = match (given, pairwise) {
        (Some(_), false) => Vec::new(),
        _ => members
            .iter()
            .enumerate()
            .map(|(member, m)| {
                crate::Separation::of(m.body, tol)
                    .map(|s| s.hull())
                    .map_err(|error| {
                        refused(NaryRefusal::Hull {
                            member,
                            error: Box::new(error),
                        })
                    })
            })
            .collect::<Result<Vec<_>, _>>()?,
    };
    let mut judged = Vec::new();
    if pairwise {
        let ranks: Vec<u32> = members.iter().map(|m| m.rank).collect();
        mark_search(JUDGED_PAIRS);
        for (place, (a, b)) in
            judged_pairs(&hulls, &ranks).filter(|&(_, (a, b))| !apart.holds(a, b))
        {
            // A subtract judges its kept body against a tool as that cut,
            // the kept body its operand A, and two tools as their union:
            // the verdicts are the carriers' own, and the tools are fused
            // nowhere, since a judgement's body is read for its verdicts
            // and rows alone.
            let (a, b, pair_op) = match op {
                NaryOp::Subtract if a == 0 || b == 0 => (0, a.max(b), BooleanOp::Subtract),
                NaryOp::Subtract => (a, b, BooleanOp::Union),
                NaryOp::Union | NaryOp::Intersect => (a, b, op.op()),
            };
            let judgement = try_candidate(JUDGED_PAIRS, place, || {
                let judgement = boolean_op_given(
                    pair_op,
                    members[a].body,
                    members[b].body,
                    &BooleanInputs::of(members[a].body, members[b].body),
                    None,
                    WallCuts::Settled,
                    sweep,
                    tol,
                )?;
                let read = match &judgement {
                    BooleanResult::Body(body) => judged_read(pair_op, body),
                    BooleanResult::Empty => CandidateRead::Stands,
                };
                Ok((read, judgement))
            })
            .map_err(|error| {
                refused(NaryRefusal::Judgement {
                    a,
                    b,
                    error: Box::new(error),
                })
            })?;
            let BooleanResult::Body(mut body) = judgement else {
                return empty("pairwise judgement");
            };
            body.lost = super::LostRegions::none();
            let place = judgements.len();
            judged.extend(body.verdicts.iter().map(|verdict| GivenPair {
                a,
                b,
                faces: (verdict.a(), verdict.b()),
                decision: verdict.decision(),
                row: Some(JudgedRow {
                    judgement: place,
                    row: verdict_row(&body.coincidences, verdict, (a, b)),
                }),
            }));
            judged.extend(parted_verdicts(&body, (a, b)));
            judgements.push(NaryJudgement { a, b, body });
        }
    }
    // Each step is given the verdicts on the member it joins, read
    // through the lineage the fold advances; two members judged by their
    // one step decide its own.
    let verdicts: Option<&[GivenPair<T>]> = given.or(pairwise.then_some(judged.as_slice()));
    // Each glued class across the members is decided once, before any
    // step, and its faces wear the kept description for every reading
    // the fold makes.
    let worn = match verdicts {
        Some(verdicts) => one_description_per_class(members, verdicts, tol).map_err(refused)?,
        None => Vec::new(),
    };
    let members: Vec<NaryMember<'_, T>> = members
        .iter()
        .enumerate()
        .map(|(m, member)| NaryMember {
            body: worn.get(m).and_then(Option::as_ref).unwrap_or(member.body),
            rank: member.rank,
        })
        .collect();
    let members = members.as_slice();
    let mut lineage = MemberLineage::of_member(0, members[0].body);
    let mut holdings = Holdings::of_member(0, members[0].body);
    // The members, by place, that some region's part stands in, for each step
    // to share.
    let mut held_in: BTreeMap<usize, Arc<Body<T>>> = BTreeMap::new();
    for member in 1..members.len() {
        let acc = steps.last().map_or(members[0].body, |s| &s.body.body.0);
        let handed = match verdicts {
            Some(verdicts) => {
                Some(given_pairs(op, verdicts, member, &lineage, acc).map_err(refused)?)
            }
            None => None,
        };
        let given: Option<Vec<GluedPair<T>>> = handed
            .as_ref()
            .map(|handed| handed.iter().map(|(pair, _)| pair.clone()).collect());
        let inputs = BooleanInputs::of(acc, members[member].body);
        let stepped = boolean_op_given(
            op.op(),
            acc,
            members[member].body,
            &inputs,
            given.as_deref(),
            if member + 1 < members.len() {
                WallCuts::Wait
            } else {
                WallCuts::Settled
            },
            sweep,
            tol,
        )
        .map_err(|error| {
            let error = Box::new(error);
            refused(if verdicts.is_some() {
                NaryRefusal::Step { member, error }
            } else {
                NaryRefusal::Judgement { a: 0, b: 1, error }
            })
        })?;
        let BooleanResult::Body(body) = stepped else {
            return empty("fold step");
        };
        let restated = match &handed {
            Some(handed) => restated_rows(&body.coincidences, handed, member),
            None => Vec::new(),
        };
        lineage = lineage.step(member, &body.naming, &body.body);
        let band = Band::linear(tol).unwrap_or_else(|e| {
            unreachable!(
                "the fold step joining member {member} built at a band it cannot read: {e}"
            )
        });
        holdings = lift(op, &holdings, member, &body, members, band);
        let as_held = |(m, f): MemberFace| {
            let body = held_in
                .entry(m)
                .or_insert_with(|| Arc::new(Body::clone(members[m].body)));
            super::LostRegion::standing(Arc::clone(body), RegionCell::Face(f), op.holds_turned(m))
        };
        let rows = &body.naming.discards;
        let parts = lost_parts(&body.lost, rows, &holdings, as_held, band);
        steps.push(NaryStep {
            member,
            body: body.with_body(Accumulated),
            restated,
            holdings: holdings.clone(),
            parts,
        });
    }
    Ok(())
}

/// **Each glued class across the members, decided once before any fold
/// step** (DESIGN `[operations.operators]`, `[verdicts.closeness]`): the
/// member faces the one-carrier `verdicts` pair, with each face's closure
/// under same-record adjacency in its member, are classes, one per set of
/// member records the verdicts link. Each class is read whole across the
/// members ([`crate::one_record::mint_across`]): its records listed in
/// member order, each member's in its face order, every cell of every
/// member's faces read in that member, as the members handed them. It
/// glues where some member's description holds every cell of it within
/// ε, keeping the first listed such description; each member whose
/// faces it moves is handed to the fold with them on that description
/// ([`crate::one_record::Across::act_on`]), finished again. A member no
/// class moves is none: the fold reads it as given.
///
/// # Errors
///
/// [`NaryRefusal::Class`]: a class no member's description holds
/// ([`BooleanError::ClassUnheld`]), a moved boundary that does not
/// certify on the kept description ([`BooleanError::OneRecordUncertified`]),
/// or a moved member that does not finish ([`BooleanError::ResultInvalid`]).
/// [`NaryRefusal::ClassRelationsDisagree`] where two verdicts state two
/// chart relations between the records of one class.
fn one_description_per_class<T: Decide + AtRestPolicy>(
    members: &[NaryMember<'_, T>],
    verdicts: &[GivenPair<T>],
    tol: Tol,
) -> Result<Vec<Option<T::Finished>>, NaryRefusal> {
    type Node = (usize, crate::SurfaceKey);
    let bodies: Vec<&Body<T>> = members.iter().map(|m| &**m.body).collect();
    let mut moves: BTreeMap<Node, BTreeSet<FaceKey>> = BTreeMap::new();
    let mut links: Vec<(Node, Node, bool, MemberFace, MemberFace)> = Vec::new();
    for v in verdicts {
        // Two faces shown apart move no record, so they link no class.
        let Some(aligned) = v.decision.class().and_then(|class| class.aligned()) else {
            continue;
        };
        let (fa, fb) = v.faces;
        let (Some(a), Some(b)) = (bodies[v.a].get_face(fa), bodies[v.b].get_face(fb)) else {
            continue;
        };
        let (na, nb) = ((v.a, a.surface), (v.b, b.surface));
        moves
            .entry(na)
            .or_default()
            .extend(crate::one_record::moved_closure(bodies[v.a], &[fa]));
        moves
            .entry(nb)
            .or_default()
            .extend(crate::one_record::moved_closure(bodies[v.b], &[fb]));
        let agree = crate::one_record::charts_agree(aligned, [a.sense, b.sense]);
        links.push((na, nb, agree, (v.a, fa), (v.b, fb)));
    }
    // Each member's records in its face order.
    let place = |(m, record): Node| {
        bodies[m]
            .faces()
            .position(|(f, g)| g.surface == record && moves[&(m, record)].contains(&f))
    };
    let mut listed: Vec<Node> = moves.keys().copied().collect();
    listed.sort_by_key(|&n| (n.0, place(n)));
    let band = Band::linear(tol).unwrap_or_else(|e| {
        unreachable!("the n-ary fold reads its members' classes at a band it cannot read: {e}")
    });
    let mut facing: BTreeMap<Node, bool> = BTreeMap::new();
    let mut classes = Vec::new();
    for &first in &listed {
        if facing.contains_key(&first) {
            continue;
        }
        facing.insert(first, true);
        let mut pending = vec![first];
        while let Some(n) = pending.pop() {
            for &(x, y, agree, fx, fy) in links.iter().filter(|l| l.0 == n || l.1 == n) {
                let other = if x == n { y } else { x };
                let stated = facing[&n] == agree;
                match facing.get(&other) {
                    Some(&had) if had != stated => {
                        return Err(NaryRefusal::ClassRelationsDisagree {
                            a: fx.0,
                            face_a: fx.1,
                            b: fy.0,
                            face_b: fy.1,
                        });
                    }
                    Some(_) => {}
                    None => {
                        facing.insert(other, stated);
                        pending.push(other);
                    }
                }
            }
        }
        let class: Vec<crate::one_record::Seated> = listed
            .iter()
            .filter(|n| facing.contains_key(n) && !classes.iter().any(|c: &Vec<crate::one_record::Seated>| c.iter().any(|(m, w)| (*m, w.record) == **n)))
            .map(|&(m, record)| {
                let moved = &moves[&(m, record)];
                let face = bodies[m]
                    .faces()
                    .map(|(f, _)| f)
                    .find(|f| moved.contains(f))
                    .unwrap_or_else(|| {
                        unreachable!("member {m}'s record {record:?} moves no face, though a verdict's face wears it")
                    });
                (
                    m,
                    crate::one_record::Wearer {
                        record,
                        face,
                        facing: facing[&(m, record)],
                        moves: moved.clone(),
                    },
                )
            })
            .collect();
        classes.push(class);
    }
    let mut across = Vec::new();
    for class in &classes {
        match crate::one_record::mint_across(&bodies, class, band) {
            Ok(Some(a)) => across.push(a),
            Ok(None) => {}
            Err(unheld) => {
                return Err(NaryRefusal::Class {
                    kept: unheld.kept,
                    member: unheld.member,
                    error: Box::new(BooleanError::ClassUnheld {
                        refusal: unheld.refusal,
                    }),
                });
            }
        }
    }
    (0..members.len())
        .map(|m| {
            let moving: Vec<&crate::one_record::Across<T>> =
                across.iter().filter(|a| a.moves_in(m)).collect();
            if moving.is_empty() {
                return Ok(None);
            }
            let mut body: Body<T> = (**members[m].body).clone();
            for a in &moving {
                a.act_on(m, &mut body, tol)
                    .map_err(|source| NaryRefusal::Class {
                        kept: a.kept_member(),
                        member: m,
                        error: Box::new(BooleanError::OneRecordUncertified { source }),
                    })?;
            }
            let records = crate::FinishedBody::records(members[m].body).clone();
            // The verdicts and the fold's lineage name the member's faces
            // by key: the re-chart and the finish keep every one.
            let faces: Vec<FaceKey> = body.faces().map(|(f, _)| f).collect();
            let finished =
                T::finish(crate::Built::of(body).recording(records), tol).map_err(|findings| {
                    NaryRefusal::Class {
                        kept: moving[0].kept_member(),
                        member: m,
                        error: Box::new(BooleanError::result_refused(findings)),
                    }
                })?;
            debug_assert!(
                faces.iter().all(|&f| finished.get_face(f).is_some())
                    && finished.faces().count() == faces.len(),
                "member {m}'s faces keep their keys through the re-chart and the finish"
            );
            Ok(Some(finished))
        })
        .collect()
}

/// **The holdings of the step joining member `member`**, in member faces:
/// `step`'s own, in its operand faces ([`BooleanBody::holdings`]), read
/// through `prev`, the accumulation's. A face of the joining member holds
/// that face; an accumulation face holds what `prev` says it does where
/// that is one member face, and otherwise those of them the region in
/// question meets in area ([`super::descent::met_by`]): the finished face's own, or a
/// discarded face's ([`super::LostRegion`]). A line a face was parted
/// along holds no area, and is held by every one of them it runs in or along.
/// A refusal in `prev`, or in the step's own holdings, carries to every
/// face read through it.
///
/// # Panics
///
/// Where an accumulation face the step's holdings name has no holdings
/// (the pair door checks each is a face of the accumulation where its
/// result leaves the door), or a finished face holds no member face: the
/// step's holdings are read from its final records, and every finished
/// face is a piece of a member's.
fn lift<T: Decide + crate::AtRestPolicy>(
    op: NaryOp,
    prev: &Holdings,
    member: usize,
    step: &BooleanBody<T>,
    members: &[NaryMember<'_, T>],
    band: Band,
) -> Holdings {
    // The step's operand faces, as member faces: each exact, or a
    // candidate the region must be read against; or why not.
    let candidates = |operand_faces: &BTreeSet<MemberFace>| {
        let mut exact = BTreeSet::new();
        let mut maybe = BTreeSet::new();
        for &(place, f) in operand_faces {
            if place == Operand::B.index() {
                exact.insert((member, f));
                continue;
            }
            match prev.of(f) {
                Some(Held::Faces(h)) if h.len() == 1 => exact.extend(h.iter().copied()),
                Some(Held::Faces(h)) => maybe.extend(h.iter().copied()),
                Some(refused @ Held::Refused(_)) => return Err(refused.clone()),
                None => unreachable!(
                    "the fold step joining member {member} names accumulation face {f:?}, which \
                     has no holdings, though its holdings are read from its final rows and the \
                     door reads them for every face of every accumulation it builds"
                ),
            }
        }
        Ok((exact, maybe))
    };
    // What `region` holds of `maybe`, besides `exact`.
    let read = |(mut exact, maybe): (BTreeSet<MemberFace>, BTreeSet<MemberFace>),
                (region, how): (CarrierRegion<'_, T>, RegionMeets)| {
        let member = |m: MemberFace| {
            let turned = op.holds_turned(m.0);
            CarrierRegion::new(members[m.0].body, RegionCell::Face(m.1), turned)
        };
        // On the members as given: a fold step's pair boolean moves no face.
        let open: Vec<MemberFace> = maybe.difference(&exact).copied().collect();
        match super::descent::met_by(region, how, open, member, band) {
            Ok(met) => {
                exact.extend(met);
                Held::Faces(exact)
            }
            Err((member_face, refusal)) => Held::Refused(HeldRefusal::Overlap {
                member_face,
                refusal,
            }),
        }
    };
    // A refusal of the step's own, against operand face `(place, f)`.
    let restate = |r: &HeldRefusal| match r {
        HeldRefusal::Overlap {
            member_face: (1, f),
            refusal,
        } => HeldRefusal::Overlap {
            member_face: (member, *f),
            refusal: refusal.clone(),
        },
        HeldRefusal::Overlap {
            member_face: (_, f),
            refusal,
        } => HeldRefusal::Accumulation {
            face: *f,
            refusal: refusal.clone(),
        },
        HeldRefusal::NotUnder {
            member_face: (1, f),
        } => HeldRefusal::NotUnder {
            member_face: (member, *f),
        },
        HeldRefusal::CarrierUnread {
            member_face: (1, f),
        } => HeldRefusal::CarrierUnread {
            member_face: (member, *f),
        },
        HeldRefusal::NotUnder {
            member_face: (_, f),
        } => HeldRefusal::Accumulation {
            face: *f,
            refusal: super::overlap::OverlapRefusal::Unread(
                super::overlap::OverlapUnread::HeldElsewhere,
            ),
        },
        HeldRefusal::CarrierUnread {
            member_face: (_, f),
        } => HeldRefusal::Accumulation {
            face: *f,
            refusal: super::overlap::OverlapRefusal::Unread(
                super::overlap::OverlapUnread::HeldCarrierUnread,
            ),
        },
        HeldRefusal::Accumulation { .. } | HeldRefusal::UncutRemainder { .. } => r.clone(),
    };
    let result: &Body<T> = &step.body;
    let faces = step
        .holdings
        .faces()
        .map(|(f, held)| {
            let held = match held {
                Held::Refused(r) => Held::Refused(restate(r)),
                Held::Faces(s) => match candidates(s) {
                    Ok(c) => read(c, (CarrierRegion::face(result, f), RegionMeets::Area)),
                    Err(refused) => refused,
                },
            };
            if held.faces().is_some_and(BTreeSet::is_empty) {
                unreachable!(
                    "finished face {f:?} of the fold step joining member {member} holds no \
                     member face, though every finished face is a piece of a member's"
                );
            }
            (f, held)
        })
        .collect();
    let lost = step
        .naming
        .discards
        .iter()
        .zip(step.holdings.lost_rows())
        .map(|(row, held)| {
            let Held::Faces(s) = held else {
                return held.clone();
            };
            match candidates(s) {
                Err(refused) => refused,
                Ok((exact, maybe)) if maybe.is_empty() => Held::Faces(exact),
                Ok(c) => {
                    let how = match row.region {
                        RegionCell::Face(_) => RegionMeets::Area,
                        RegionCell::Line(_) => RegionMeets::Edges,
                    };
                    read(c, (step.lost.of(row).region(), how))
                }
            }
        })
        .collect();
    let uncut = step
        .naming
        .uncut
        .iter()
        .zip(step.holdings.uncut_rows())
        .map(|(row, held)| {
            let Held::Faces(s) = held else {
                return held.clone();
            };
            match candidates(s) {
                Err(refused) => refused,
                Ok((exact, maybe)) if maybe.is_empty() => Held::Faces(exact),
                Ok(_) => Held::Refused(HeldRefusal::UncutRemainder { face: row.face }),
            }
        })
        .collect();
    Holdings::from_parts(faces, lost, uncut)
}

/// [`judged_pairs`]' search.
const JUDGED_PAIRS: SearchSite = SearchSite::new(
    "nary_judged_pairs",
    "the members whose hulls meet, judged against each other",
);

/// **What the fold is handed of a judgement**: it is clear where the two
/// members stand apart and the run holds nothing for a step to read, no pair
/// that it showed apart on one carrier among them ([`super::PartedPair`]). It
/// is the judgement that [`nary_boolean_apart`] leaves out for a pair
/// certified apart, whose run is the same without it.
///
/// Whether the two meet is another question ([`meet_nowhere`]): two solids
/// shown apart by such a pair meet nowhere, and their judgement stands.
fn judged_read<T: AtRestPolicy>(op: BooleanOp, body: &super::BooleanBody<T>) -> CandidateRead {
    CandidateRead::of(!(meet_nowhere(op, body) && body.parted.is_empty()))
}

/// **Whether `body`, `op`'s own of two operands, says that the two meet
/// nowhere.** The run glued no pair, recorded no coincidence, classified no
/// edge of either and lists no vertex whose partner it could not read, and
/// what it built is the two side by side, or the kept body whole. An operand
/// inside the other is no such pair.
///
/// It rests on two things: that the run ended without a refusal, which is
/// the caller's to see, and that it recorded no meeting, which is read here. A
/// Boolean answers for every meeting of its operands by one or the other.
pub(super) fn meet_nowhere<T: AtRestPolicy>(op: BooleanOp, body: &super::BooleanBody<T>) -> bool {
    use super::BooleanResultKind as Kind;
    // Whole, so that a field to come is weighed here. The body and its
    // holdings say where the two lie, which is what `kind` sums up.
    // The fold drops a judgement's lost regions.
    let super::BooleanBody {
        body: _,
        kind,
        naming,
        coincidences,
        verdicts,
        // Two faces shown apart are no meeting.
        parted: _,
        holdings: _,
        lost: _,
        // Asked for only at the vertex of an edge class or of an unread
        // partner, and a pair apart has neither.
        dissolved: _,
        joined: _,
    } = body;
    let side_by_side = match op {
        BooleanOp::Union => *kind == Kind::Assembly,
        BooleanOp::Subtract => *kind == Kind::OperandA,
        BooleanOp::Intersect => false,
    };
    side_by_side
        && verdicts.is_empty()
        && coincidences.is_empty()
        && naming.edge_classes.is_empty()
        && naming.unread_partners.is_empty()
}

/// **The member pairs judged, as (operand A, operand B), in the order
/// judged**: each pair whose boxes `hulls` meet, in list order, its
/// operand A the member of the lesser rank, the earlier listed on a
/// tie. So one pair is one run of the pair boolean in every member
/// order. Beside it, the pair's place in the list.
fn judged_pairs<'h>(
    hulls: &'h [bvh::Aabb],
    ranks: &'h [u32],
) -> impl Iterator<Item = ([usize; 2], (usize, usize))> + 'h {
    (0..hulls.len()).flat_map(move |p| {
        (p + 1..hulls.len())
            .filter(move |&q| hulls[p].overlaps(&hulls[q]))
            .map(move |q| {
                let pair = if ranks[q] < ranks[p] { (q, p) } else { (p, q) };
                ([p, q], pair)
            })
    })
}

/// The row of `rows`, a judgement's of members `a` and `b`, recording
/// `verdict`.
///
/// # Panics
///
/// Where no row does: the boolean records the row of every verdict it
/// glues by.
fn verdict_row<T: Real>(
    rows: &[crate::Coincidence],
    verdict: &GlueVerdict<T>,
    (a, b): (usize, usize),
) -> usize {
    rows.iter()
        .position(|row| {
            row.face_pair() == Some((verdict.a(), verdict.b()))
                && row.relation == verdict.relation()
        })
        .unwrap_or_else(|| {
            unreachable!(
                "the judgement of members {a} and {b} glued {:?}/{:?} under {:?} with no row \
                 recording it, though the boolean records the row of every verdict it glues by",
                verdict.a(),
                verdict.b(),
                verdict.relation()
            )
        })
}

/// The pairs `body`, the judgement of members `a` and `b`, holds on one
/// carrier and shown apart ([`super::PartedPair`]): a fact with no row.
fn parted_verdicts<T: AtRestPolicy, B>(
    body: &BooleanBody<T, B>,
    (a, b): (usize, usize),
) -> impl Iterator<Item = GivenPair<T>> + '_ {
    body.parted.iter().map(move |pair| GivenPair {
        a,
        b,
        faces: (pair.a(), pair.b()),
        decision: pair.decision(),
        row: None,
    })
}

/// The face of `v` on `member`'s side and the other member's face, or
/// `None` where `v` is not on `member`: which side of the verdict the
/// accumulation holds, the other member's face, and `member`'s face.
fn sides<T: Real>(v: &GivenPair<T>, member: usize) -> Option<(MemberFace, FaceKey)> {
    if v.b == member {
        Some(((v.a, v.faces.0), v.faces.1))
    } else if v.a == member {
        Some(((v.b, v.faces.1), v.faces.0))
    } else {
        None
    }
}

/// A pair a fold step is given, with the judged rows of the verdicts
/// it stands for ([`given_pairs`]).
type Handed<T> = (GluedPair<T>, Vec<JudgedRow>);

/// **The verdicts given to the step joining `member`**: each verdict
/// one of whose faces is `member`'s, between that face and every
/// accumulation face whose lineage holds the verdict's other face.
/// The judgement's operand A may be either member, so either face may be
/// `member`'s. One accumulation face and one member face are one pair,
/// under the first verdict's decision, with the judged rows of every
/// verdict on it, in judgement order. A pair that a judgement showed apart
/// is given as that alone where no verdict on it is a meeting: a face's
/// lineage holds every member face whose area it has, so where none of them
/// meets the joining face, it does not.
///
/// # Errors
///
/// [`NaryRefusal::VerdictsDisagree`] where two verdicts glue one pair
/// under two relations, or one shows a pair of member faces apart that
/// another glues; [`NaryRefusal::Step`] with
/// [`BooleanError::TangencyUnsupported`] where a rim junction would be
/// given through a face the accumulation holds turned.
fn given_pairs<T: geom_brep::ScalarLanes>(
    op: NaryOp,
    verdicts: &[GivenPair<T>],
    member: usize,
    lineage: &MemberLineage,
    acc: &Body<T>,
) -> Result<Vec<Handed<T>>, NaryRefusal> {
    let mut given: BTreeMap<(FaceKey, FaceKey), (GivenDecision<T>, Vec<JudgedRow>)> =
        BTreeMap::new();
    let mut parted: BTreeMap<(MemberFace, FaceKey), bool> = BTreeMap::new();
    for (f, _) in acc.faces() {
        let parents = lineage.of(f);
        for v in verdicts {
            let Some((at, joining)) = sides(v, member) else {
                continue;
            };
            if !parents.contains(&at) {
                continue;
            }
            // A verdict read through a face the accumulation holds turned
            // has its senses reversed ([`NaryOp::holds_turned`]). A rim
            // junction has no reversed reading, so the step that would be
            // given one through a turned face refuses it, typed, rather
            // than glue a junction its own door would not.
            let decision = if op.holds_turned(at.0) {
                v.decision.reversed().ok_or_else(|| NaryRefusal::Step {
                    member,
                    error: Box::new(BooleanError::TangencyUnsupported),
                })?
            } else {
                v.decision
            };
            let (prior, rows) = given
                .entry((f, joining))
                .or_insert_with(|| (decision, Vec::new()));
            // One pair of member faces is apart or it meets.
            let apart = decision.is_parted();
            let contradicted = *parted.entry((at, joining)).or_insert(apart) != apart;
            if contradicted || prior.read_as() != decision.read_as() {
                return Err(NaryRefusal::VerdictsDisagree {
                    member,
                    face: f,
                    joining,
                });
            }
            // The accumulation's face may hold several members' faces: one
            // that stands apart from the joining face and another that meets
            // it are two pairs, and the whole face meets it.
            if prior.is_parted() {
                *prior = decision;
            }
            if let Some(row) = v.row
                && !rows.contains(&row)
            {
                rows.push(row);
            }
        }
    }
    Ok(given
        .into_iter()
        .map(|((f, joining), (decision, rows))| (GluedPair::given_as(f, joining, decision), rows))
        .collect())
}

/// **The judged rows each of a step's rows restates**, where it
/// restates a given pair's decision ([`GluedPair::restated_by`]): the
/// rows of every verdict on the pair ([`given_pairs`]). A judged row is
/// about the members' faces as they stand; a step reads a face its
/// accumulation holds turned ([`NaryOp::holds_turned`]) with the
/// verdict's senses reversed, so its one-carrier row's relation is the
/// judged row's turned, and the rows it restates keep their own.
///
/// # Panics
///
/// Where a restated row's pair holds no judged row: a record's meaning
/// records no row. In debug builds, where a face-pair row restates no
/// given pair: a step decides no carrier pair of its own.
fn restated_rows<T: geom_brep::ScalarLanes>(
    rows: &[crate::Coincidence],
    given: &[Handed<T>],
    member: usize,
) -> Vec<(usize, Vec<JudgedRow>)> {
    let mut restated = Vec::new();
    for (k, row) in rows.iter().enumerate() {
        let Some((f, joining)) = row.face_pair() else {
            continue;
        };
        let Some((_, judged)) = given.iter().find(|(g, _)| g.restated_by(row)) else {
            debug_assert!(
                false,
                "the fold step joining member {member} judged the carrier pair {f:?}/{joining:?} \
                 itself: its verdict is the pairwise judgement's, read through lineage"
            );
            continue;
        };
        if judged.is_empty() {
            unreachable!(
                "the fold step joining member {member} restates a given pair on \
                 {f:?}/{joining:?} that no verdict it was handed holds"
            );
        }
        restated.push((k, judged.clone()));
    }
    restated
}

/// **A cut's tool read as its material** (`crates/topo/README.md`,
/// `[topo.cut-material]`): the tool's solids, each carved out of it
/// with its keys, so a member face is the tool's face, and the fold that
/// united them, each step given the meaning of the face–face records
/// between the solids it joins. The last step's body is the material.
pub(super) struct ToolMaterial<T: AtRestPolicy> {
    /// The members, the tool's solids in its solid order, each in the
    /// tool's keys.
    pub(super) members: Vec<T::Finished>,
    /// The fold's steps, in order: step `k` joins member `k + 1`.
    pub(super) steps: Vec<NaryStep<T>>,
}

impl<T: AtRestPolicy> ToolMaterial<T> {
    /// The material: the last step's body.
    pub(super) fn body(&self) -> &BooleanBody<T, Accumulated<T>> {
        &self
            .steps
            .last()
            .unwrap_or_else(|| unreachable!("a tool of two or more solids folds at least once"))
            .body
    }
}

/// **The parts of the tool `tool` of a cut, read as its material**:
/// `None` where no two of its solids rest on each other or overlap, so
/// the cut reads it as it stands.
///
/// Two solids are joined where they share a seat or material:
///
/// - **a face–face record between them** is a seat, taken at its word: two
///   planar faces a record holds apart lie on one plane with the materials
///   on its two sides ([`crate::contact::area_record`]), one carrier with
///   opposed senses, a [`GivenDecision::Rest`];
/// - **an overlap** is on no record of a finished body (`docs/DESIGN.md`,
///   `[topology.tiers]`), so it is read here ([`SolidPairs::read`]), and only
///   where it can reach the cut: a pair that cannot meet in `target` overlaps
///   nowhere in it, which each of the two then cuts by itself.
///
/// Solids that touch and no more stand as they are: a touch is the tool's own
/// decision, and rides on the material.
///
/// Every solid of the tool is a member, in the tool's solid order, and
/// the fold ([`cut_by_material`]) unites each joined group. Each step is
/// given a verdict on every carrier pair of the group, so it decides none of
/// its own: a seat's from its record, and any other pair's from the union of
/// the two, one that overlaps outside `target` alone or only touches among
/// them, and the walls beside a seat. A record within one solid rides with its
/// member.
///
/// # Errors
///
/// [`BooleanError::ToolSeatUnread`] for a record between two solids that do
/// not overlap which is not one of two planar faces: of curved faces, which
/// may be an area or a line tangency, or of lower cells of two solids that a
/// seat joins.
/// [`BooleanError::ToolFuseRefused`] where how a pair stands is not decided,
/// or its union refuses and no seat is on record of the two: the tool's
/// material is unread there.
/// [`BooleanError::ResultInvalid`] where a solid carved out of the
/// finished tool does not finish, a kernel defect.
// bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: the pair judgements through the
// boolean door (boolean_op_given); reads no bracket of its own
fn tool_parts<T: Decide + Bounds + AtRestPolicy>(
    target: &Body<T>,
    tool: &T::Finished,
    records: &OperandRecords,
    sweep: SweepStrategy,
    tol: Tol,
) -> Result<Option<ToolParts<T>>, BooleanError> {
    use super::Cell::Face;
    if tool.solids().nth(1).is_none() {
        return Ok(None);
    }
    let pairs = SolidPairs::<T>::of(tool, records, sweep, tol)?;
    let solids = &pairs.solids;
    let n = solids.len();
    let place = |cell: super::Cell| {
        crate::census_cell_solid(tool, cell).and_then(|s| solids.iter().position(|&k| k == s))
    };
    let of_pair = |i: usize, j: usize| [i.min(j), i.max(j)];
    // Each record between two solids. One of two planar faces is a seat; one
    // of two planar faces of one solid is a solid touching itself over an
    // area, which no finished body is.
    let mut between: BTreeMap<[usize; 2], Vec<super::CarriedRecord>> = BTreeMap::new();
    let mut seats: BTreeMap<[usize; 2], Vec<GivenPair<T>>> = BTreeMap::new();
    for carried in records.rows() {
        let cells = carried.contact.cells();
        let (Some(i), Some(j)) = (place(cells[0]), place(cells[1])) else {
            continue;
        };
        let area = match cells {
            [Face(x), Face(y)] if crate::contact::area_record(tool, x, y) => Some((x, y)),
            _ => None,
        };
        match area {
            Some((x, y)) if i == j => {
                return Err(BooleanError::TouchesItself {
                    operand: Operand::B,
                    record: Some(carried.record),
                    faces: [x, y],
                });
            }
            Some(faces) => seats.entry(of_pair(i, j)).or_default().push(GivenPair {
                a: i,
                b: j,
                faces,
                decision: GivenDecision::Rest { margin: None },
                row: None,
            }),
            None if i == j => {}
            None => between.entry(of_pair(i, j)).or_default().push(*carried),
        }
    }
    // A member is its solid carved out of the tool with its keys, holding
    // the tool's records within it.
    let members: Vec<OnceCell<T::Finished>> = (0..n).map(|_| OnceCell::new()).collect();
    let member = |k: usize| -> Result<&T::Finished, BooleanError> {
        if let Some(held) = members[k].get() {
            return Ok(held);
        }
        let (body, _) = pairs.part(&[k])?;
        Ok(members[k].get_or_init(|| body))
    };
    let undecided = |pair: [usize; 2], why: &BooleanError| BooleanError::ToolFuseRefused {
        why: Box::new(super::ToolFuseRefusal::Unread {
            solids: pair.map(|k| solids[k]),
            error: why.clone(),
        }),
    };
    // Each pair that was read, with how the two stand.
    let mut stands: BTreeMap<[usize; 2], PairStands> = BTreeMap::new();
    let reach = [crate::Separation::of(target, tol)?.hull()];
    let every = |at: &[usize]| -> Vec<[usize; 2]> {
        let at = at.to_vec();
        (0..at.len())
            .flat_map(|j| (0..j).map(move |i| [i, j]))
            .map(|[i, j]| of_pair(at[i], at[j]))
            .collect()
    };
    let mut joined: Vec<[usize; 2]> = seats.keys().copied().collect();
    let all: Vec<usize> = (0..n).collect();
    for pair in every(&all) {
        if !pairs.meet_at(pair, &reach) {
            continue;
        }
        let read = pairs.read(pair)?;
        match &read {
            PairStands::Overlapping => joined.push(pair),
            // Where the two share no more than a sheet of the target, what
            // they are to each other is nothing to the cut.
            PairStands::Undecided(why) if pairs.within(pair, &reach) => {
                return Err(undecided(pair, why));
            }
            PairStands::Apart | PairStands::Touching | PairStands::Undecided(_) => {}
        }
        stands.insert(pair, read);
    }
    // A record of two curved faces may be an area or a line, and does not say
    // which, so nothing says that the two walls it names leave no crack between
    // them. Where the two overlap their union says it.
    let spent = |pair: &[usize; 2]| matches!(stands.get(pair), Some(PairStands::Overlapping));
    for row in between
        .iter()
        .filter(|(pair, _)| !spent(pair))
        .flat_map(|(_, rows)| rows)
    {
        if let cells @ [Face(_), Face(_)] = row.contact.cells() {
            return Err(BooleanError::ToolSeatUnread {
                record: row.record,
                cells,
            });
        }
    }
    if joined.is_empty() {
        return Ok(None);
    }
    // Whether a pair of one group overlaps, read where it was not.
    let mut overlaps = |pair: [usize; 2]| -> Result<bool, BooleanError> {
        let read = match stands.entry(pair) {
            Entry::Occupied(read) => read.into_mut(),
            Entry::Vacant(unread) => unread.insert(pairs.read(pair)?),
        };
        match read {
            PairStands::Apart | PairStands::Touching => Ok(false),
            PairStands::Overlapping => Ok(true),
            PairStands::Undecided(why) => Err(undecided(pair, why)),
        }
    };
    // The solids the fold fuses into one: those a seat or an overlap
    // joins, each group folded on its own. Any other stands as it is.
    let mut group = super::solid_pairs::Links::new(n);
    for &[i, j] in &joined {
        group.join(i, j);
    }
    let mut riding = OperandRecords::default();
    for (&[i, j], rows) in &between {
        if group.root(i) != group.root(j) {
            for &row in rows {
                riding.push(row);
            }
        }
    }
    let mut groups = Vec::new();
    let mut standing = Vec::new();
    for places in group.groups() {
        if let [alone] = places[..] {
            standing.push(alone);
            continue;
        }
        let local = |m: usize| {
            places
                .iter()
                .position(|&p| p == m)
                .unwrap_or_else(|| unreachable!("a pair of one group is of its places"))
        };
        let mut verdicts = Vec::new();
        let mut folded = None;
        let mut fuses = Vec::new();
        for pair in every(&places) {
            fuses.push((pair, overlaps(pair)?));
        }
        let by_seats_alone = !fuses.iter().any(|&(_, overlaps)| overlaps);
        for (pair, overlaps) in fuses {
            let [i, j] = pair;
            let seat = seats.get(&pair).filter(|_| !overlaps);
            // A recorded touch is not decided again, so it refuses where no
            // record of an area states it: where the two have a seat, and in a
            // group that seats alone join. Where an overlap joins the group its
            // unions decide how their solids meet, and a pair without a seat is
            // judged by its own.
            if !overlaps
                && (seat.is_some() || by_seats_alone)
                && let Some(row) = between.get(&pair).and_then(|rows| rows.first())
            {
                return Err(BooleanError::ToolSeatUnread {
                    record: row.record,
                    cells: row.contact.cells(),
                });
            }
            if !overlaps && seat.is_none() && pairs.apart_by_boxes(pair) {
                continue;
            }
            let recorded = seat.map_or(&[][..], Vec::as_slice);
            verdicts.extend(recorded.iter().map(|v| GivenPair {
                a: local(v.a),
                b: local(v.b),
                ..*v
            }));
            let united = pair_union::<T>(&[member(i)?.clone(), member(j)?.clone()], sweep, tol);
            let step = match united {
                Ok(step) => step,
                // The seat is on record whether or not their union is read. The
                // fold is given it alone, and refuses a meeting of the walls
                // beside it that it needs a verdict on.
                Err(BooleanError::ToolFuseRefused { .. }) if seat.is_some() => continue,
                Err(refused) => return Err(refused),
            };
            let united = &step.body;
            // The seat's two faces are taken at the record's word, and every
            // other two that lie on one carrier or touch, as two walls flush
            // across the seat do, by the union's.
            let taken = |(x, y): (FaceKey, FaceKey)| {
                (recorded.iter()).any(|v| v.faces == (x, y) || v.faces == (y, x))
            };
            let judged = united.verdicts.iter().filter(|v| !taken((v.a(), v.b())));
            verdicts.extend(judged.map(|verdict| GivenPair {
                a: local(i),
                b: local(j),
                faces: (verdict.a(), verdict.b()),
                decision: verdict.decision(),
                row: Some(JudgedRow {
                    judgement: 0,
                    row: verdict_row(&united.coincidences, verdict, (i, j)),
                }),
            }));
            let parted = parted_verdicts(united, (local(i), local(j)));
            verdicts.extend(parted.filter(|v| !taken(v.faces)));
            if seat.is_some() {
                continue;
            }
            // The union that judged a group's one pair is its fold.
            folded = (places.len() == 2).then_some(step);
        }
        groups.push(GroupParts {
            members: places
                .iter()
                .map(|&m| member(m).cloned())
                .collect::<Result<_, _>>()?,
            verdicts,
            folded,
        });
    }
    let mut standing_records = OperandRecords::default();
    for &k in &standing {
        for row in pairs.records_of(&[k]).rows() {
            standing_records.push(*row);
        }
    }
    Ok(Some(ToolParts {
        groups,
        standing: standing.iter().map(|&k| solids[k]).collect(),
        standing_records,
        riding,
    }))
}

/// **What a cut's tool is united from** ([`tool_parts`]): each group of
/// its solids that rest on each other or overlap, the solids that stand as they are, and
/// the records between solids that stay apart.
struct ToolParts<T: AtRestPolicy> {
    groups: Vec<GroupParts<T>>,
    /// The solids nothing joins, in the tool's solid order.
    standing: Vec<crate::SolidKey>,
    /// The records within those solids, in the tool's keys.
    standing_records: OperandRecords,
    /// The records between two solids that stay apart, in the tool's
    /// keys: records of the material, which the cut carries.
    riding: OperandRecords,
}

/// **One group of a cut's tool's solids, joined**: its solids,
/// each in the tool's keys, their own records, the verdicts between them,
/// by the members' places in the group, and the fold's one step where the
/// group is a pair its judgement has united.
struct GroupParts<T: AtRestPolicy> {
    members: Vec<T::Finished>,
    verdicts: Vec<GivenPair<T>>,
    folded: Option<NaryStep<T>>,
}

impl<T: AtRestPolicy> GroupParts<T> {
    /// The members as the fold reads them.
    fn views(&self) -> Vec<NaryMember<'_, T>> {
        self.members
            .iter()
            .map(|body| NaryMember { body, rank: 0 })
            .collect()
    }
}

/// **The union of a cut's tool's two solids `pair`**, as the one step of
/// their fold.
///
/// # Errors
///
/// [`BooleanError::ToolFuseRefused`]: the union refused.
// bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: the n-ary fold through the boolean
// door (boolean_op_given); reads no bracket of its own
fn pair_union<T: Decide + Bounds + AtRestPolicy>(
    pair: &[T::Finished; 2],
    sweep: SweepStrategy,
    tol: Tol,
) -> Result<NaryStep<T>, BooleanError> {
    let views = pair.each_ref().map(|body| NaryMember { body, rank: 0 });
    let mut run = NaryRun {
        judgements: Vec::new(),
        steps: Vec::new(),
        pairwise: false,
        end: NaryEnd::Built,
    };
    let ended = run_members(
        NaryOp::Union,
        &views,
        &Apart::default(),
        None,
        sweep,
        tol,
        &mut run,
    );
    match (ended, run.steps.pop()) {
        (Ok(()), Some(step)) => Ok(step),
        (
            Err(NaryEnd::Refused(
                NaryRefusal::Judgement { error, .. } | NaryRefusal::Hull { error, .. },
            )),
            _,
        ) => Err(BooleanError::ToolFuseRefused {
            why: Box::new(super::ToolFuseRefusal::Step(*error)),
        }),
        _ => Err(BooleanError::ClassificationInvariant {
            what: "the union of two solids of a cut's tool ends other than built or refused \
                   at its one step",
        }),
    }
}

/// **`b` as its material**: its parts united by the fold, read back to
/// `b` ([`super::material::assembled`]), for a cut of `a`; `None` where no
/// two of `b`'s solids rest on each other or overlap in it.
///
/// # Errors
///
/// As [`cut_by_material`], before its cut.
// bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: the n-ary fold through the boolean
// door (boolean_op_given); reads no bracket of its own
pub(super) fn tool_material<T: Decide + Bounds + AtRestPolicy>(
    a: &Body<T>,
    b: &T::Finished,
    records: &OperandRecords,
    sweep: SweepStrategy,
    tol: Tol,
) -> Result<Option<super::material::Assembled<T>>, BooleanError> {
    super::validate_carried(b, records, Operand::B)?;
    let Some(parts) = tool_parts::<T>(a, b, records, sweep, tol)? else {
        return Ok(None);
    };
    let ToolParts {
        groups,
        standing,
        standing_records,
        riding,
    } = parts;
    let mut folded = Vec::with_capacity(groups.len());
    for mut group in groups {
        if let Some(step) = group.folded.take() {
            let material = ToolMaterial {
                members: group.members,
                steps: vec![step],
            };
            let through = super::material::Through::of(&material, records)?;
            folded.push((material, through));
            continue;
        }
        let mut run = NaryRun {
            judgements: Vec::new(),
            steps: Vec::new(),
            pairwise: false,
            end: NaryEnd::Built,
        };
        let ended = run_members(
            NaryOp::Union,
            &group.views(),
            &Apart::default(),
            Some(&group.verdicts),
            sweep,
            tol,
            &mut run,
        );
        let material = match ended {
            Ok(()) => ToolMaterial {
                members: group.members,
                steps: run.steps,
            },
            Err(NaryEnd::Refused(NaryRefusal::Step { error, .. })) => {
                return Err(BooleanError::ToolFuseRefused {
                    why: Box::new(super::ToolFuseRefusal::Step(*error)),
                });
            }
            Err(NaryEnd::Refused(NaryRefusal::Class {
                kept,
                member,
                error,
            })) => {
                return Err(BooleanError::ToolFuseRefused {
                    why: Box::new(super::ToolFuseRefusal::Class {
                        kept,
                        member,
                        error: *error,
                    }),
                });
            }
            Err(_) => {
                return Err(BooleanError::ClassificationInvariant {
                    what: "a cut's tool's fold of its solids ends other than built, refused at \
                           a step, or refused on a class read before the steps",
                });
            }
        };
        let through = super::material::Through::of(&material, records)?;
        folded.push((material, through));
    }
    super::material::assembled(b, &standing, &standing_records, folded, &riding, tol).map(Some)
}

/// **`a − b`, `b` read as its material**, where solids of `b` rest on
/// each other or overlap (`crates/topo/README.md`, `[topo.cut-material]`):
/// the tool's parts ([`tool_parts`]) united by the fold, every step given
/// the verdicts between them, then the ordinary cut by that material,
/// stated in the tool's own cells ([`super::material::Through`]). `None`
/// where no two of `b`'s solids do, and the cut reads `b` as it stands.
///
/// # Errors
///
/// [`tool_parts`]'s; a fold step's refusal, the union's own for a seat
/// it has no glue arm for; the cut's; the read-back's.
// bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: the n-ary fold through the boolean
// door (boolean_op_given); reads no bracket of its own
pub(super) fn cut_by_material<T: Decide + Bounds + AtRestPolicy>(
    a: &T::Finished,
    b: &T::Finished,
    inputs: &BooleanInputs,
    sweep: SweepStrategy,
    tol: Tol,
) -> Result<Option<BooleanResult<T>>, BooleanError> {
    let Some(material) = tool_material::<T>(a, b, &inputs.records_b, sweep, tol)? else {
        return Ok(None);
    };
    let cut = boolean_op_given(
        BooleanOp::Subtract,
        a,
        &material.body,
        &BooleanInputs {
            records_a: inputs.records_a.clone(),
            records_b: material.records.clone(),
        },
        None,
        WallCuts::Settled,
        sweep,
        tol,
    )
    // Every `B` key the cut cites is the material's: a refusal in the
    // tool's own keys (`ToolSeatUnread`) is raised before it, never by it.
    .map_err(|mut refused| {
        refused.read_back_b(&material.through);
        refused
    })?;
    let BooleanResult::Body(mut out) = cut else {
        return Ok(Some(cut));
    };
    material.restate(&mut out, [a, b], Band::linear(tol)?)?;
    Ok(Some(BooleanResult::Body(out)))
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    use std::collections::BTreeMap;

    use geom_core::Tol;

    use super::{
        Apart, NaryEnd, NaryOp, NaryRun, SweepStrategy, judged_pairs, run_members, tool_parts,
    };
    use crate::test_support::meeting::{posed_boxes, poses};
    use crate::{ContactRecords, SolidKey};

    /// **A subtract holds its tools' faces turned, and a rim junction
    /// has no turned reading**: the fold reads a verdict through a tool
    /// face of its accumulation with its senses reversed, and refuses a
    /// junction there rather than glue one its own door would not (the
    /// two outward normals aligned on the rim, which one face turned is
    /// not). Red where a junction is read through a turned face as it
    /// stands, or where a union, an intersect or a subtract's kept body
    /// reads turned.
    #[test]
    fn a_subtract_reads_its_tools_turned_and_a_junction_has_no_turned_reading() {
        use super::super::GivenDecision;
        for op in [NaryOp::Union, NaryOp::Intersect, NaryOp::Subtract] {
            assert!(!op.holds_turned(0), "{op:?}: member 0 stands as it is");
            assert_eq!(
                op.holds_turned(1),
                op == NaryOp::Subtract,
                "{op:?}: only a subtract's tools are held turned"
            );
        }
        assert!(matches!(
            GivenDecision::<f64>::Rest { margin: None }.reversed(),
            Some(GivenDecision::Continuation { margin: None })
        ));
        assert!(matches!(
            GivenDecision::<f64>::Continuation { margin: None }.reversed(),
            Some(GivenDecision::Rest { margin: None })
        ));
        assert!(
            GivenDecision::<f64>::Junction {
                margin: geom_core::MarginDiag::value(0.0),
            }
            .reversed()
            .is_none(),
            "a junction read through a turned face is no junction"
        );
    }

    /// **One accumulation pair answers for every pair of member faces behind
    /// it**: a face merged from faces of members 0 and 1, of which member
    /// 2's face meets the second and stands apart from the first, is given
    /// as meeting it, on the meeting's margin, in either order of the
    /// verdicts; where no verdict is a meeting it is given as apart. One and
    /// the same pair of member faces both apart and meeting is refused, in
    /// either order, and so is one pair apart under two senses. Red where
    /// the first verdict on a pair answers for all, or where a contradiction
    /// picks a side.
    #[test]
    fn a_merged_face_meets_what_any_face_in_it_meets() {
        use super::super::GivenDecision;
        use super::{GivenPair, MemberLineage, NaryRefusal, given_pairs};
        let tol = Tol::witness();
        let pose = poses().into_iter().next().expect("a pose");
        let acc = posed_boxes("a box", &[[(0.0, 1.0); 3]], &pose, tol);
        let keys: Vec<_> = acc.faces().map(|(f, _)| f).collect();
        let (face, low, high, joining) = (keys[0], keys[1], keys[2], keys[3]);
        // Every other face descends from one that no verdict names.
        let mut lineage = MemberLineage {
            faces: keys.iter().map(|&f| (f, [(0, joining)].into())).collect(),
        };
        lineage.faces.insert(face, [(0, low), (1, high)].into());
        let margin = geom_core::MarginDiag::value;
        let apart = |aligned| GivenDecision::<f64>::Parted {
            aligned,
            margin: margin(1.0),
        };
        let meets = GivenDecision::<f64>::Continuation {
            margin: Some(margin(2.0)),
        };
        let from = |member, at, decision| GivenPair {
            a: member,
            b: 2,
            faces: (at, joining),
            decision,
            row: None,
        };
        let given = |verdicts: &[GivenPair<f64>]| {
            given_pairs(NaryOp::Union, verdicts, 2, &lineage, &acc).map(|given| {
                given
                    .iter()
                    .map(|(pair, _)| (pair.a, pair.b, pair.given().expect("a given pair")))
                    .collect::<Vec<_>>()
            })
        };
        for verdicts in [
            [from(0, low, apart(true)), from(1, high, meets)],
            [from(1, high, meets), from(0, low, apart(true))],
        ] {
            let given = given(&verdicts).expect("two pairs of member faces");
            assert!(
                matches!(
                    given[..],
                    [(f, j, GivenDecision::Continuation { margin: Some(m) })]
                        if f == face && j == joining && m == margin(2.0)
                ),
                "the merged face meets the joining one: {given:?}"
            );
        }
        let both = given(&[from(0, low, apart(true)), from(1, high, apart(true))])
            .expect("two pairs apart");
        assert!(
            matches!(both[..], [(f, _, d)] if f == face && d.is_parted()),
            "neither face meets the joining one: {both:?}"
        );
        for verdicts in [
            [from(0, low, apart(true)), from(0, low, meets)],
            [from(0, low, meets), from(0, low, apart(true))],
            [from(0, low, apart(true)), from(0, low, apart(false))],
        ] {
            assert!(
                matches!(
                    given(&verdicts),
                    Err(NaryRefusal::VerdictsDisagree { member: 2, face: f, joining: j })
                        if f == face && j == joining
                ),
                "one pair both ways is refused: {:?}",
                given(&verdicts)
            );
        }
    }

    /// **A cut's tool is fused on its seat's record, decided nowhere**:
    /// the bolt on the plate, one body of two solids, its seat recorded
    /// as the census at a `⊔`'s door records it, read as material is one
    /// solid of 11 faces (the plate's top keeps the foot's outline), no
    /// pair of its solids is judged, and no step of the fold records a
    /// carrier pair's row, at rest and turned: the glue is the record's
    /// meaning. Red where the fold decides its own glue (it records the
    /// plane ladder's row of the foot and the top), where it judges the
    /// pair before the fold, where it is handed no pair for the record (a
    /// foot corner on the top escalates) or the pair aligned (a face of
    /// the result runs the wrong way round).
    #[test]
    fn a_tools_seat_is_taken_and_decided_nowhere() {
        let tol = Tol::witness();
        for pose in poses()
            .into_iter()
            .filter(|p| ["at rest", "turned"].contains(&p.label))
        {
            let body = posed_boxes(
                "a bolt on a plate",
                &[
                    [(-0.2, 0.2), (-0.2, 0.2), (0.2, 1.2)],
                    [(-1.0, 1.0), (-1.0, 1.0), (0.0, 0.2)],
                ],
                &pose,
                tol,
            );
            let groups: BTreeMap<SolidKey, u32> = body.solids().map(|(s, _)| s).zip(0..).collect();
            let recorded = crate::record_at_rest(
                &body,
                &ContactRecords::default(),
                |records| {
                    crate::validate_pseudomanifold(&body, records, tol)
                        .err()
                        .unwrap_or_default()
                },
                &|s| groups.get(&s).copied(),
                geom_core::Band::linear(geom_core::Tol::witness()).expect("the witness band"),
            );
            assert_eq!(
                recorded.records.face_face().count(),
                1,
                "{}: the premise, the seat is one face–face record",
                pose.label
            );
            let parts = tool_parts::<f64>(
                &body,
                &body,
                &recorded.records.carried(),
                SweepStrategy::Realized,
                tol,
            )
            .unwrap_or_else(|e| panic!("{}: the tool's parts: {e:?}", pose.label))
            .unwrap_or_else(|| panic!("{}: its solids rest on each other", pose.label));
            let mut run = NaryRun {
                judgements: Vec::new(),
                steps: Vec::new(),
                pairwise: false,
                end: NaryEnd::Built,
            };
            assert!(
                parts.standing.is_empty() && parts.groups.len() == 1,
                "{}: the bolt and the plate are one group",
                pose.label
            );
            let group = &parts.groups[0];
            let ended = run_members(
                NaryOp::Union,
                &group.views(),
                &Apart::default(),
                Some(&group.verdicts),
                SweepStrategy::Realized,
                tol,
                &mut run,
            );
            assert!(
                ended.is_ok(),
                "{}: the tool fuses: {:?}",
                pose.label,
                run.end
            );
            assert!(
                run.judgements.is_empty() && !run.pairwise,
                "{}: no pair of the tool's solids is judged: {} judgements",
                pose.label,
                run.judgements.len()
            );
            let fused = &run.steps.last().unwrap().body.body;
            assert_eq!(fused.solids().count(), 1, "{}: one solid", pose.label);
            assert_eq!(fused.faces().count(), 11, "{}: its faces", pose.label);
            for step in &run.steps {
                assert!(
                    step.body
                        .coincidences
                        .iter()
                        .all(|row| row.face_pair().is_none()),
                    "{}: the fold decides no carrier pair: {:?}",
                    pose.label,
                    step.body.coincidences
                );
            }
        }
    }

    /// **A judged pair's operand A is its lesser rank**, whatever the
    /// list order, and the listed-first on a tie; the pairs are visited
    /// in list order, and a pair whose boxes are apart is not judged.
    #[test]
    fn a_judged_pairs_operand_a_is_its_lesser_rank() {
        let at = |x: f64| {
            bvh::Aabb::from_points([geom_core::Point3::new(x, 0.0, 0.0)]).expect("a point's box")
        };
        let ranks = [2, 0, 1, 0];
        let met = vec![at(0.0); 4];
        assert_eq!(
            judged_pairs(&met, &ranks)
                .map(|(_, pair)| pair)
                .collect::<Vec<_>>(),
            [(1, 0), (2, 0), (3, 0), (1, 2), (1, 3), (3, 2)],
            "every pair, in list order, its lesser rank as A, the listed-first on a tie"
        );
        let apart: Vec<_> = (0..4).map(|i| at(100.0 * f64::from(i))).collect();
        assert_eq!(
            judged_pairs(&apart, &ranks).count(),
            0,
            "no pair whose boxes are apart"
        );
    }
}
