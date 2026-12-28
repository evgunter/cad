//! **The analysis lane** (ERROR-DESIGN E1): the one door that reads a
//! parameter's [`Distribution`](crate::document::Distribution) back.
//!
//! Kept separate from [`crate::document`] because the split is the
//! design's, not the façade's: a distribution is document state that
//! `document`'s doors author and persist, while everything here is
//! DERIVED — an analyzed box and mass columns computed on request from
//! a document plus a policy, never stored, and never seen by
//! evaluation.
//!
//! The three doors: [`analyzed_box`] projects the document to the box
//! the interval and driver lanes work over, [`tail_mass`] reports the
//! mass that box leaves out, and [`box_mass`] prices a sub-interval.
//! The last two refuse typed on a
//! [`Band`](crate::document::Distribution::Band) — limits without a
//! shape price nothing, and no report may quietly promote them to
//! uniform.
//!
//! [`AnalysisPolicy`] is request configuration: the analyzed box is
//! the analysis's knob, not a property of the distribution, and
//! [`DEFAULT_QUANTILE_MASS`] is the ±3σ convention it defaults to.

//! # The certified half
//!
//! Everything above is scalar-free: a box and its masses are `f64`
//! arithmetic over a document. The CERTIFIED half below — the E6
//! driver, the E5 stackup and E10's reports — answers at the certified
//! scalar, and a door that answered `f64` in its place would be a
//! sampler. E11.1's advisory estimator is carried beside it and is not
//! part of it: it is pure `f64` replay, as its entry says. What the
//! façade's own census said while these doors were interior is that
//! the curated face of the analysis lane "is the REPORTING surface — persisted, goldened
//! stackups — which is where the façade row lands"; M10-6 builds that
//! surface, so this is that landing. The alternative was to leave a
//! consumer — the tour's tolerance cell is the first — reaching past
//! the façade into `editor_core`, which is the invariant the whole
//! crate exists to keep.
//!
//! What is NOT carried: the leaf-level clearance engine
//! (`editor_core::clearance`)'s doors. A document-layer consumer asks a
//! clearance as a requirement — a clearance assertion, which
//! [`crate::document`] carries as document state — and reads its
//! verdict here: per certified leaf through [`assertion_at`], or at
//! nominal through [`clearances_at_nominal`].

// `ParamBoxError` and `SeedError` are what `document::NodeErrorKind`'s
// `ParamBox` and `Seed` arms hold (and `SpanRefusal` what
// `ParamBoxError::AxisUnbound` holds): a payload type a consumer can match
// and cannot name is the refusal `crate::document` rules out for
// `NodeRefusal`.
use editor_core::Speaker;
pub use editor_core::{
    AnalysisPolicy, AnalysisPolicyError, AnalyzedBox, AnalyzedParam, DEFAULT_QUANTILE_MASS,
    MeasureUnavailable, OffsetInterval, ParamBoxError, SeedError, SpanRefusal, analyzed_box,
    box_mass, sample_offset, tail_mass,
};

/// The E6 driver and the box it drives over.
pub use editor_core::{
    BoxAxis, BudgetKind, CertifiedLeaf, DEFAULT_MAX_DEPTH, DEFAULT_MAX_LEAVES, Deciding,
    DriveConfig, DriveRefusal, LeafResults, MeasureAccounting, MemoDial, NodeStoreSize, ParamBox,
    ParamBoxVerdict, ReasonClass, Receipt, RefusalReason, RefusedLeaf, Unsettled, drive,
};

/// Where a [`RefusalReason::Parted`] leaf's records part: the walk, the
/// choices or the checks, and how along it.
pub use editor_core::resolve::{PartedAt, Parting};

/// The driver's symbolic tier ([`DriveConfig::symbolic`]) and its
/// shipped dials: a cell that replays one leaf at `Sym<Interval>` hands
/// the session these, or it measures a tier the driver does not run.
pub use editor_core::drive::{
    DEFAULT_SYM_MAX_DEGREE, DEFAULT_SYM_MAX_TERMS, DEFAULT_SYM_RETRY, SymbolicDials,
};

/// A drive's witness as each lane records it at the nominal: the test
/// door E6's lane-parity rule is held by.
#[cfg(feature = "test-support")]
#[doc(hidden)]
pub use editor_core::test_support::lanes_at_the_nominal;

/// The E4/E5 sensitivity and stackup report — the answer to "does this
/// measurement hold over its tolerances", with its field types, because
/// a report whose fields cannot be named is a report a consumer can
/// print and not read.
pub use editor_core::{
    Chamber, ChamberSpan, DivergedAt, LiftRefusal, PerParam, RecordReading, Rss, Sensitivity,
    SensitivityOutcome, SensitivityRefusal, Stackup, StackupRefusal, Unavailable, WorstCase,
    render_sensitivity, stackup,
};

/// **The recorded requirement, read back over one certified leaf.**
///
/// E10 says an assertion's verdict per certified leaf is what a CI row
/// gates on, and this is the door that answers it. Carried onto the
/// façade because the alternative a consumer reaches for — comparing
/// `Stackup::worst_case.lo` against the bound with `<` — is an `f64`
/// comparison over quantities that can differ by less than the run's
/// coincidence threshold, and it manufactures a certainty the kernel
/// refuses one line away. The tour's tolerance cell made exactly that
/// mistake before M10-6's review.
pub use editor_core::drive::assertion_at;

/// The three-state verdict [`assertion_at`] answers with, and the
/// reasons its third state carries — a consumer that cannot NAME the
/// states cannot keep them three.
pub use editor_core::{AssertionVerdict, UnevaluatedReason};

/// **The certified range of one field**: over which interval around a
/// parameter's or a slot's current value the document is PROVABLY the
/// same build. [`RangeSearch`] is the stepped search — one replay per
/// step, an answer readable after any of them — and [`certified_range`]
/// runs it until it finishes, under the search's own [`RangeBudget`].
///
/// The replays run at the certified scalar inside the search and the
/// answer is plain numbers — offsets from the field's nominal, a point
/// proven different, the reason ground is undecided — so a consumer
/// that never evaluates at the certified scalar itself still holds the
/// whole of it. [`CertifiedRange::pinned`] is the condition the answer
/// holds under and is part of the answer.
pub use editor_core::{
    Admission, CertifiedRange, DerivedRange, DifferenceKind, NotDecided, ProvenDifferent,
    RangeBudget, RangeField, RangeRefusal, RangeSearch, RangeSeed, RangeSide, SideEnd, Unproven,
    certified_range,
};

/// The range query's doors whose names only read beside it:
/// [`admit`](range::admit) says whether a request can be searched at
/// all with no geometry run, [`derive`](range::derive) is the document
/// the search replays, and [`Step`](range::Step) is what one
/// [`RangeSearch::step`] did, and [`STALL_LEVELS`](range::STALL_LEVELS)
/// is the schedule's one constant.
pub mod range {
    pub use editor_core::range::{STALL_LEVELS, Step, admit, derive};
}

/// **The E11.1 advisory estimator**: pure `f64` replay, as E11.1 says.
/// [`summarize`] rides here for the reason it is public at all: a
/// consumer that holds its own replay beside a [`McReport`] and
/// requires the two to agree BIT FOR BIT must reduce with the same
/// function the report was reduced with. A transcription of it is a
/// second spelling, and a bitwise comparison of two spellings tests
/// the spellings.
pub use editor_core::mc::{
    DEFAULT_SAMPLES, DEFAULT_SEED, McAssertion, McConfig, McMeasure, McRefusal, McReport, McValue,
    monte_carlo, sample_offsets, summarize,
};

/// The E10/E11.6 reporting layer.
pub use editor_core::report::{
    HistogramRow, LeafHistogram, MassBasis, MassBudget, ReportCache, leaf_histogram, report_key,
};

/// The report a clearance assertion's verdict carries
/// ([`AssertionVerdict::Clearance`]); the claim a document writes is
/// [`crate::document::Claim`] and its bounds
/// [`crate::document::ClearanceBounds`].
pub use editor_core::clearance::{
    BuriedWitness, ClearanceRefusal, ClearanceReport, ClearanceVerdict, Evidence, GeometryWitness,
    ParamWitness, SideChangeWitness, Witness,
};

/// **What the report's payloads carry**, so a consumer can match each
/// refusal and name what it caught (the closure property): the
/// engine's refusals and the payloads they hold, the selection's, and
/// the receipt and widths a report reads out. A selection refusal's
/// candidate list holds the document layer's sealed `EntityRef`s;
/// what this list owes is its discriminant, as it is for every other
/// carrier of a sealed key.
pub use editor_core::clearance::{
    BracketBudget, CellBudget, CellFloor, CellReceipt, CertificateArm, DischargeWidths,
    EngineRefusal, NearPart, SelectionRefusal, SharedCell, StrangerPart, TangentReading, Which,
};

/// **The last certified run**, which [`clearances_at_nominal`] keeps
/// for the next: only what an edit touched, of what the clearance
/// assertions read, is evaluated again.
///
/// What makes a kept node this run's is the evaluation memo's own rule
/// ([`crate::document::evaluate`]): the same document, options and
/// expression table, and then the node's keys, which hash its evaluated
/// inputs, everything it reads and the tolerance. A part is kept under
/// the version its pin names, whatever the resolver now finds in its
/// file, as an ordinary run keeps it. So once a part's file has moved, a
/// kept part answers where a resolver of the files refuses: a caller
/// whose answer stands beside a run hands that run's parts
/// ([`crate::document::Evaluation::parts_as_read`]), and then what the
/// memo holds changes only the cost. A clearance's verdict is kept only
/// where the `f64` rebuild it was verified on reads the same.
///
/// **Only a run that finished is kept.** One that was stopped answered
/// nothing and leaves the run before it in place.
#[derive(Debug, Default)]
pub struct ClearanceMemo {
    run: Option<editor_core::eval::ReadEvaluation<geom_core::Interval>>,
}

impl ClearanceMemo {
    /// A memo of no run.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }
}

/// **Every clearance requirement of `doc`, answered at nominal**: the
/// clearance assertions and what they read evaluated at the certifying
/// scalar over no parameter box, their parts resolved through
/// `resolver`, and each assertion's verdict read back in plain numbers,
/// in document order, a refusal said in `doc`'s own words. The door an
/// at-rest certify seam submits: it is stopped by `stop` like any
/// evaluation, and says so. `memo` is the run before this one, and holds
/// this one after ([`ClearanceMemo`]).
///
/// A blend that the run refused as too big is said without a size that builds
/// in its place ([`crate::document::Stop::options`]).
///
/// # Errors
///
/// [`crate::document::Stopped`] when `stop` stopped the evaluation: its token
/// was canceled, or the run ran out of its member budget.
pub fn clearances_at_nominal(
    doc: &crate::document::ProfileDoc,
    memo: &mut ClearanceMemo,
    resolver: Option<std::sync::Arc<dyn crate::document::PartResolver>>,
    stop: &crate::document::Stop,
    tol: geom_core::Tol,
) -> Result<Vec<ClearanceAnswer>, crate::document::Stopped> {
    use editor_core::{AssertionVerdict, Claim, Node, Stand, ValuePayload};
    let opts = stop.options(editor_core::EvalOptions {
        resolver,
        ..editor_core::EvalOptions::default()
    });
    let assertions: Vec<crate::document::RecipeNodeId> = doc
        .ids()
        .iter()
        .copied()
        .filter(|&id| matches!(doc.node(id), Some(Node::Assertion(Claim::Clearance { .. }))))
        .collect();
    let run = editor_core::eval::evaluate_reads(
        doc,
        &assertions,
        memo.run.as_ref().map(|run| run as _),
        &stop.cancel,
        &opts,
        tol,
    );
    let refused = match &run {
        Ok(run) => run.prior_refused(),
        Err(run) => run.prior_refused(),
    };
    // A run of another document is no memo for this one, finished or not.
    if refused.is_some() {
        memo.run = None;
    }
    let ev = memo.run.insert(run?);
    Ok(assertions
        .into_iter()
        .map(|assertion| {
            let answer = match ev.stand(assertion) {
                Ok(Stand::Value(value)) => match &value.payload {
                    ValuePayload::Assertion(AssertionVerdict::Clearance(report)) => {
                        ClearanceOutcome::of(
                            report.verdict(),
                            crate::document::Speaker::of(doc).within(&*ev),
                        )
                    }
                    other => ClearanceOutcome::Unanswered {
                        sentence: editor_core::sentence!(
                            Speaker::of(doc).node(assertion),
                            format_args!(
                                " evaluated to {}, not to a clearance verdict",
                                other.kind_name()
                            )
                        ),
                    },
                },
                // A seat over a pattern's members lifts the requirement
                // over the family: one per member.
                Ok(Stand::Family(_)) => ClearanceOutcome::over_members(doc, assertion),
                Err(_) => ClearanceOutcome::Unanswered {
                    sentence: ev.node_error(assertion).map_or_else(
                        || {
                            editor_core::sentence!(
                                Speaker::of(doc).node(assertion),
                                " did not evaluate"
                            )
                        },
                        |e| e.kind_spoken(doc, &*ev),
                    ),
                },
            };
            ClearanceAnswer { assertion, answer }
        })
        .collect())
}

/// One clearance assertion's answer.
#[derive(Debug, Clone, PartialEq)]
pub struct ClearanceAnswer {
    /// The assertion node.
    pub assertion: crate::document::RecipeNodeId,
    /// What it answered.
    pub answer: ClearanceOutcome,
}

/// **A clearance verdict in plain numbers.**
#[derive(Debug, Clone, PartialEq)]
pub enum ClearanceOutcome {
    /// Holds; a bound with no upper end.
    Holds,
    /// Holds; this pair lies within the upper bound and proves it, or
    /// the seats share material, at separation 0.
    Within(ClearanceEvidence),
    /// Violated: this pair is closer than the lower bound, or the seats
    /// share material, at separation 0.
    Violated(ClearanceEvidence),
    /// Violated: the body crosses itself, a face passing through another
    /// from one side of it to the other ([`SideChange`]).
    Crosses(Box<SideChange>),
    /// Violated: every pair is certified clear of the upper bound.
    Exceeded,
    /// The third state: the engine's typed refusal, in words with its
    /// recourse, and its stable class name.
    Refused {
        /// The refusal's class ([`ClearanceRefusal::name`]).
        name: &'static str,
        /// The refusal said, with its recourse.
        sentence: crate::document::Sentence,
    },
    /// **A requirement over a pattern's members**: a seat reads a
    /// family, so the assertion is one requirement per member, which the
    /// certifying lane does not decide yet. Said with its recourse.
    OverMembers {
        /// Why, said from the document, with the recourse.
        sentence: crate::document::Sentence,
    },
    /// The assertion did not evaluate: a seat that does not resolve, or
    /// a node under it that failed.
    Unanswered {
        /// Why, said from the document.
        sentence: crate::document::Sentence,
    },
}

impl ClearanceOutcome {
    /// **The answer for `assertion` when a seat reads a pattern's
    /// members** ([`Self::OverMembers`]), said from `doc`.
    pub fn over_members(
        doc: &crate::document::ProfileDoc,
        assertion: crate::document::RecipeNodeId,
    ) -> Self {
        Self::OverMembers {
            sentence: editor_core::sentence!(
                Speaker::of(doc).node(assertion),
                " reads the members of a pattern, so it is one requirement per member, and a \
                 clearance over a pattern's members is not certified yet. Recourse: seat one \
                 member — project it with the projection tool and pick the projection"
            ),
        }
    }

    /// `verdict` in plain numbers, a refusal said by `by` — the
    /// document's speaker, so a seat reads as the document names it.
    pub fn of(verdict: &ClearanceVerdict, by: crate::document::Speaker<'_>) -> Self {
        match verdict {
            ClearanceVerdict::Holds => Self::Holds,
            ClearanceVerdict::Within(w) => Self::Within(ClearanceEvidence::of(w)),
            ClearanceVerdict::Violated(w) => Self::Violated(ClearanceEvidence::of(w)),
            ClearanceVerdict::Crosses(w) => Self::Crosses(Box::new(SideChange::of(w))),
            ClearanceVerdict::Exceeded => Self::Exceeded,
            ClearanceVerdict::Refused(r) => Self::Refused {
                name: r.name(),
                sentence: crate::document::Said(r, by).sentence(),
            },
        }
    }
}

/// **Where a face passes through another, and from which side to
/// which**: a path in the first face from one side of the second's
/// carrier to the other, and the box holding every point where it can
/// meet that carrier, in the frame the pair was decided in, at `f64`
/// ([`SideChangeWitness`]).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SideChange {
    /// The face that passes through, then the face it passes through.
    pub faces: [topo::FaceKey; 2],
    /// The path's two ends, each a `(u, v)` of the first face's chart.
    pub path: [(f64, f64); 2],
    /// The second face's carrier's signed distance at each end, metres:
    /// the first positive, the second negative.
    pub distances: [f64; 2],
    /// Where the path can meet the second face's carrier, a rectangle
    /// of its chart.
    pub at: ((f64, f64), (f64, f64)),
    /// The box in space holding every point where the path can meet the
    /// second face's carrier.
    pub place: [[f64; 3]; 2],
    /// Which body each face is of, as [`PairOfPoints::bodies`].
    pub bodies: [(crate::document::RecipeNodeId, u32); 2],
}

impl SideChange {
    fn of(w: &SideChangeWitness) -> Self {
        let c = &w.side_change;
        Self {
            faces: [c.faces.0, c.faces.1],
            path: c.path,
            distances: c.distances,
            at: c.at,
            place: c.place,
            bodies: w.sides,
        }
    }
}

/// **What decided a clearance, in plain numbers**: a pair of face
/// points, or a point of one seat in the other seat's material.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ClearanceEvidence {
    /// Two face points, one of each seat.
    Pair(PairOfPoints),
    /// A point of one seat inside the other's material.
    Buried(BuriedPoint),
}

impl ClearanceEvidence {
    /// The pair of face points, where the evidence is one.
    pub fn pair(&self) -> Option<&PairOfPoints> {
        match self {
            Self::Pair(pair) => Some(pair),
            Self::Buried(_) => None,
        }
    }

    fn of(w: &Witness) -> Self {
        match &w.evidence {
            Evidence::Pair(g) => {
                let p = |q: geom_core::Point3<f64>| [q.x, q.y, q.z];
                Self::Pair(PairOfPoints {
                    a: p(g.a_point),
                    b: p(g.b_point),
                    distance: g.distance,
                    face_a: g.a,
                    face_b: g.b,
                    bodies: w.sides,
                })
            }
            Evidence::Buried(b) => Self::Buried(BuriedPoint {
                at: [b.point.x, b.point.y, b.point.z],
                seat: b.side,
                face: b.face,
                bodies: w.sides,
            }),
        }
    }
}

/// **A point of one seat inside the other seat's material**, in the
/// frame the clearance was decided in, at `f64`: the two seats share
/// it, so they are at separation 0.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BuriedPoint {
    /// The point.
    pub at: [f64; 3],
    /// The seat the point is of; the material is the other seat's.
    pub seat: Which,
    /// The face of that seat the point is a vertex of.
    pub face: topo::FaceKey,
    /// Which body each seat is, as [`PairOfPoints::bodies`].
    pub bodies: [(crate::document::RecipeNodeId, u32); 2],
}

/// Two face points and their distance, in the frame the pair was
/// decided in, at `f64`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PairOfPoints {
    /// The point on the first seat's face.
    pub a: [f64; 3],
    /// The point on the second seat's face.
    pub b: [f64; 3],
    /// Their distance.
    pub distance: f64,
    /// The first seat's face.
    pub face_a: topo::FaceKey,
    /// The second seat's face.
    pub face_b: topo::FaceKey,
    /// **Which body each face is of**, as the kernel resolved each seat:
    /// the node it was read at and which of its output bodies — the
    /// member, for a face seat on a pattern's member. The first seat's,
    /// then the second's.
    pub bodies: [(crate::document::RecipeNodeId, u32); 2],
}

#[cfg(test)]
mod side_change_rows {
    use super::{ClearanceOutcome, ParamWitness, SideChange, SideChangeWitness};

    /// A side change made by hand, as the walk would hand it up.
    pub(crate) fn witness() -> SideChangeWitness {
        SideChangeWitness {
            param: ParamWitness::nominal(),
            side_change: topo::clearance::SideChange {
                faces: (topo::FaceKey::default(), topo::FaceKey::default()),
                path: [(0.25, 0.5), (0.75, 0.5)],
                distances: [0.02, -0.03],
                at: ((1.0, 1.5), (2.0, 2.5)),
                place: [[0.0, 0.1, 0.2], [0.3, 0.4, 0.5]],
            },
            sides: [
                (
                    crate::document::RecipeNodeId(editor_core::MintId::new(1, 7)),
                    0,
                ),
                (
                    crate::document::RecipeNodeId(editor_core::MintId::new(2, 9)),
                    1,
                ),
            ],
        }
    }

    /// **A crossing reads back where it crosses**: the outcome carries
    /// the side change's faces, path, distances, chart rectangle and box
    /// in space, and which body each face is of. Red if `Crosses` drops
    /// any of them.
    #[test]
    fn a_crossing_reads_back_its_faces_path_and_where() {
        let w = witness();
        let got = ClearanceOutcome::Crosses(Box::new(SideChange::of(&w)));
        let ClearanceOutcome::Crosses(c) = got else {
            unreachable!()
        };
        let s = &w.side_change;
        assert_eq!(c.faces, [s.faces.0, s.faces.1]);
        assert_eq!(c.path, s.path);
        assert_eq!(c.distances, s.distances);
        assert_eq!(c.at, s.at);
        assert_eq!(c.place, s.place);
        assert_eq!(c.bodies, w.sides);
    }
}
