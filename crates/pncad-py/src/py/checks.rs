//! **The advisory-check registry** (DISCIPLINES-DESIGN DS6).
//!
//! `run_checks` REPORTS. Nothing in this module gates: no door here is
//! called from `apply`, from `load`, or from `evaluate`, and running
//! the registry changes nothing about a document or an evaluation. A
//! finding is a VALUE the caller reads.
//!
//! `enforce_checks` is the ONE refusing path, and it refuses only on
//! what the CALLER configured at `Severity.Error`. It consumes a
//! finished report — it evaluates nothing, checks nothing further, and
//! can change nothing — so "where does this program gate" stays a
//! question about the caller's code and never about the kernel's.
//! That is the same split the Rust façade curates, kept whole across
//! the language boundary: the report door answers a value, the gate
//! door raises a typed refusal, and no door does both.
//!
//! # Not in the prelude, and the Python analogue of that
//!
//! The façade curates these names into `pncad::document` and
//! deliberately NOT into the prelude, because prelude membership there
//! is corpus-measured: a `use pncad::prelude::*` consumer does not
//! silently acquire the checks vocabulary. Python has one flat module
//! and no second, narrower door, so the argument crosses as
//! DISCOVERABILITY rather than as a second namespace — nothing in the
//! authoring path mentions the registry, `evaluate` does not run it,
//! and a caller reaches these names by asking for them. A program that
//! never says `run_checks` is a program the registry never touches.
//!
//! # The knobs are two types, and that is DS6's waiver rule
//!
//! `at_rest` takes a `Severity` (`Off`/`Warn`/`Error`);
//! `connectedness`, `unproven_coincidence` and `unused` take
//! an `Advisory` (`Off`/`Warn`). DS6 lets
//! a check offer `error` only if it ships a per-finding acknowledgment
//! record with a staleness direction. The at-rest
//! check has one, the assertion that quiets an
//! interference, which stops holding when it goes stale. The
//! connectedness count reports and never refuses by design, and the
//! other two cannot quiet every finding, so their refusing position is UNREPRESENTABLE
//! rather than merely undocumented, in Python exactly as in Rust.

use std::borrow::Cow;
use std::sync::Arc;

use pyo3::prelude::*;
use pyo3::types::PyString;

use crate::errors::ErrorClass;
use crate::py::typed_err;
use crate::tags::{check_evidence_tag, checks_error_tag};
use pncad::document as d;
use pncad::tolerance::Tol;

use super::assembly::{AtRestEvidence, CarriedInterference, InterferenceFinding};
use super::doc::{Doc, NodeId, Var};
use super::value::{Body, Evaluation};

/// Which check a finding came from — the registry's closed set.
// EVERY fieldless mirror in this crate carries these four options,
// and this is the one place the reason is written down. A mirror is a
// TAG: `eq`/`eq_int` make it comparable, and a comparable value that
// does not hash is unusable as a set element or a dict key, because
// Python leaves `__hash__` unset on any type that defines `__eq__`.
// PyO3 spells `hash` as requiring `frozen` alongside `eq`, which a
// fieldless mirror satisfies for nothing: it has no fields to mutate.
// The hash is over the variant, so it agrees with the comparison by
// construction — both read the same discriminant.
#[pyclass(eq, eq_int, frozen, hash, module = "pncad", from_py_object)]
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
#[allow(
    missing_docs,
    reason = "each variant mirrors the documented `editor_core::CheckId` variant of the same name"
)]
pub(crate) enum CheckId {
    Connectedness,
    UnprovenCoincidence,
    AtRest,
    Unused,
}

/// The certified/heuristic label (DS6): honesty of language and a
/// default level, never a force cap.
#[pyclass(eq, eq_int, frozen, hash, module = "pncad", from_py_object)]
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
#[allow(
    missing_docs,
    reason = "each variant mirrors the documented `editor_core::CheckKind` variant of the same name"
)]
pub(crate) enum CheckKind {
    Certified,
    Heuristic,
}

/// A check's severity knob: off, warn, or refuse at the gate.
#[pyclass(eq, eq_int, frozen, hash, module = "pncad", from_py_object)]
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
#[allow(
    missing_docs,
    reason = "each variant mirrors the documented `editor_core::Severity` variant of the same name"
)]
pub(crate) enum Severity {
    Off,
    Warn,
    Error,
}

/// The knob of a resident that may not refuse — `Severity` minus
/// `Error`.
#[pyclass(eq, eq_int, frozen, hash, module = "pncad", from_py_object)]
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
#[allow(
    missing_docs,
    reason = "each variant mirrors the documented `editor_core::Advisory` variant of the same name"
)]
pub(crate) enum Advisory {
    Off,
    Warn,
}

/// Crossing helper: the kernel check id as the Python mirror.
/// Exhaustive over the KERNEL enum with no wildcard arm, so a resident
/// this binding does not mirror stops the build.
fn check_id(check: d::CheckId) -> CheckId {
    match check {
        d::CheckId::Connectedness => CheckId::Connectedness,
        d::CheckId::UnprovenCoincidence => CheckId::UnprovenCoincidence,
        d::CheckId::AtRest => CheckId::AtRest,
        d::CheckId::Unused => CheckId::Unused,
    }
}

/// Crossing helper: the kernel label as the Python mirror.
fn check_kind(kind: d::CheckKind) -> CheckKind {
    match kind {
        d::CheckKind::Certified => CheckKind::Certified,
        d::CheckKind::Heuristic => CheckKind::Heuristic,
    }
}

#[pymethods]
impl CheckId {
    /// This check's honesty label — whether its finding is a theorem
    /// or a judgment.
    ///
    /// Read from the kernel's own table, never restated here, so the
    /// label a Python caller sees cannot disagree with the one the
    /// check ships under.
    #[getter]
    fn kind(&self) -> CheckKind {
        check_kind(self.to_kernel().kind())
    }

    fn __str__(&self) -> String {
        self.to_kernel().to_string()
    }
}

impl CheckId {
    /// The kernel id this mirror names. Total over the MIRROR, the
    /// safe direction: every variant Python can spell has a kernel
    /// counterpart.
    fn to_kernel(self) -> d::CheckId {
        match self {
            Self::Connectedness => d::CheckId::Connectedness,
            Self::UnprovenCoincidence => d::CheckId::UnprovenCoincidence,
            Self::AtRest => d::CheckId::AtRest,
            Self::Unused => d::CheckId::Unused,
        }
    }
}

impl Severity {
    /// The kernel knob this mirror names.
    fn to_kernel(self) -> d::Severity {
        match self {
            Self::Off => d::Severity::Off,
            Self::Warn => d::Severity::Warn,
            Self::Error => d::Severity::Error,
        }
    }

    /// The Python mirror of a kernel knob.
    fn from_kernel(sev: d::Severity) -> Self {
        match sev {
            d::Severity::Off => Self::Off,
            d::Severity::Warn => Self::Warn,
            d::Severity::Error => Self::Error,
        }
    }
}

impl Advisory {
    /// The kernel knob this mirror names.
    fn to_kernel(self) -> d::Advisory {
        match self {
            Self::Off => d::Advisory::Off,
            Self::Warn => d::Advisory::Warn,
        }
    }

    /// The Python mirror of a kernel knob.
    fn from_kernel(adv: d::Advisory) -> Self {
        match adv {
            d::Advisory::Off => Self::Off,
            d::Advisory::Warn => Self::Warn,
        }
    }
}

/// Per-run check configuration: a plain argument to the door, with no
/// ambient state and nothing persisted.
#[pyclass(frozen, module = "pncad", from_py_object)]
#[derive(Clone)]
pub(crate) struct ChecksConfig(pub(crate) d::ChecksConfig);

#[pymethods]
impl ChecksConfig {
    /// A knob not given is the kernel's `ChecksConfig::default()`'s.
    #[new]
    #[pyo3(signature = (connectedness = None, unproven_coincidence = None, at_rest = None, unused = None))]
    fn new(
        connectedness: Option<Advisory>,
        unproven_coincidence: Option<Advisory>,
        at_rest: Option<Severity>,
        unused: Option<Advisory>,
    ) -> Self {
        let defaults = d::ChecksConfig::default();
        Self(d::ChecksConfig {
            connectedness: connectedness.map_or(defaults.connectedness, Advisory::to_kernel),
            unproven_coincidence: unproven_coincidence
                .map_or(defaults.unproven_coincidence, Advisory::to_kernel),
            at_rest: at_rest.map_or(defaults.at_rest, Severity::to_kernel),
            unused: unused.map_or(defaults.unused, Advisory::to_kernel),
        })
    }

    /// The connectedness check's knob — an `Advisory`: the check
    /// reports and never refuses. A count that must hold is said in the
    /// document, `solids(x) = n`.
    #[getter]
    fn connectedness(&self) -> Advisory {
        Advisory::from_kernel(self.0.connectedness)
    }

    /// The `unproven-coincidence` lint's knob — an `Advisory`: an
    /// unproven coincidence is quieted by an assertion at its site,
    /// not by this report, so `Error` is not spellable here.
    #[getter]
    fn unproven_coincidence(&self) -> Advisory {
        Advisory::from_kernel(self.0.unproven_coincidence)
    }

    /// The at-rest check's knob — a full `Severity`: an assertion
    /// quiets every interference it can bound. At `Error`,
    /// `enforce_checks` refuses a loud interference and nothing else
    /// the check reports.
    #[getter]
    fn at_rest(&self) -> Severity {
        Severity::from_kernel(self.0.at_rest)
    }

    /// The `unused` check's knob — an `Advisory`: an unused thing is
    /// answered by using it or deleting it, so `Error` is not spellable.
    #[getter]
    fn unused(&self) -> Advisory {
        Advisory::from_kernel(self.0.unused)
    }

    /// The severity this configuration gives `check` — the widening
    /// `Advisory` goes through, so a caller reads one vocabulary.
    fn severity(&self, check: CheckId) -> Severity {
        Severity::from_kernel(self.0.severity(check.to_kernel()))
    }

    fn __eq__(&self, other: &Self) -> bool {
        self.0 == other.0
    }

    fn __repr__(&self) -> String {
        format!(
            "ChecksConfig(connectedness={:?}, unproven_coincidence={:?}, at_rest={:?}, unused={:?})",
            self.0.connectedness, self.0.unproven_coincidence, self.0.at_rest, self.0.unused
        )
    }
}

/// What one finding found, as a value with a stable `variant` tag and
/// the arm's payload as attributes.
///
/// Every payload attribute is present on every arm, `None` where the
/// arm does not carry it: `actual`, `expected`, `reason`,
/// `inner_variant`, `at_rest_variant`, `chart_variant`, `metres`,
/// `gap`, `lever`, `eps`, `relation`, `site`; and the values an arm
/// carries whole, `coincidence`, `restated`, `interference`,
/// `carried_interference` and `at_rest`.
///
/// They read off ONE record, [`crate::check_payload`], whose
/// match over the kernel enum is exhaustive with no wildcard: an
/// evidence arm added there is a compile error rather than a finding
/// every accessor here silently answers `None` about.
#[pyclass(frozen, module = "pncad", from_py_object)]
#[derive(Clone)]
pub(crate) struct CheckEvidence(
    pub(crate) d::CheckEvidence,
    /// The document the checks ran over, which names a coincidence's
    /// cells.
    Checked,
);

#[pymethods]
impl CheckEvidence {
    /// The stable tag of the arm that fired.
    #[getter]
    fn variant(&self) -> &'static str {
        check_evidence_tag(&self.0)
    }

    /// The separate pieces the operation built, on `connectedness`
    /// alone.
    #[getter]
    fn actual(&self) -> Option<u32> {
        self.payload().actual
    }

    /// The pieces the operation's inputs state, always fewer than
    /// `actual`, on `connectedness` alone.
    #[getter]
    fn expected(&self) -> Option<u32> {
        self.payload().expected
    }

    /// The underlying refusal's own prose, where the arm carries one:
    /// the shell door's on `escalated` and `unsupported`, the
    /// validator's on `not_at_rest`, the residual's on
    /// `unproven_coincidence`, and on `at_rest` why the check could not
    /// look. Prose because it is the kernel's own story, and `variant`
    /// is the branchable part.
    #[getter]
    fn reason(&self) -> Option<String> {
        self.payload().reason.map(Cow::into_owned)
    }

    /// The inner refusal's own word, where the arm carries one: the
    /// shell door's on `escalated` and `unsupported` (`band`, `props`,
    /// `escalated`, `zero_volume`, `straddles`, `ray_in_band`,
    /// `corner`, `ray` or `sign_unresolved`), the validator's first
    /// finding's on `not_at_rest`, and on `at_rest` the validator's or
    /// the gather's (`AtRestEvidence.inner_variant`). `reason` is the
    /// same refusal's sentence; this is the part a caller matches on.
    #[getter]
    fn inner_variant(&self) -> Option<&'static str> {
        self.payload().inner_variant
    }

    /// Why the at-rest check could not look, on `at_rest` alone:
    /// `AtRestEvidence.variant`.
    #[getter]
    fn at_rest_variant(&self) -> Option<&'static str> {
        self.payload().at_rest_variant
    }

    /// The overlap, on `interference` alone: two arrivals of one `⊔`
    /// whose material overlaps at rest, quiet or loud.
    #[getter]
    fn interference(&self, py: Python<'_>) -> PyResult<Option<InterferenceFinding>> {
        match &self.0 {
            d::CheckEvidence::Interference { finding } => {
                InterferenceFinding::of(py, &self.1, finding).map(Some)
            }
            _ => Ok(None),
        }
    }

    /// A part's overlap carried up, on `carried_interference` alone:
    /// the part's own finding, quiet or loud as the part judged it.
    #[getter]
    fn carried_interference(&self, py: Python<'_>) -> PyResult<Option<CarriedInterference>> {
        match &self.0 {
            d::CheckEvidence::CarriedInterference { finding } => {
                CarriedInterference::read(py, finding).map(Some)
            }
            _ => Ok(None),
        }
    }

    /// A part's unproven coincidence carried up, on
    /// `carried_coincidence` alone: the part's own finding, as its own
    /// door judged it.
    #[getter]
    fn carried_coincidence(&self) -> Option<CarriedCoincidence> {
        match &self.0 {
            d::CheckEvidence::CarriedCoincidence { finding } => {
                Some(CarriedCoincidence((**finding).clone(), self.1.clone()))
            }
            _ => None,
        }
    }

    /// Why the at-rest check could not look, whole, on `at_rest` alone.
    #[getter]
    fn at_rest(&self) -> Option<AtRestEvidence> {
        match &self.0 {
            d::CheckEvidence::AtRest { evidence } => {
                Some(AtRestEvidence::of(evidence.clone(), &self.1))
            }
            _ => None,
        }
    }

    /// The assertion that would quiet the finding, on
    /// `unproven_coincidence` and `connectedness`, for
    /// `Doc.assert_quieting` to author. `None` on a `connectedness` whose
    /// body a failing assertion counts already (`recount`,
    /// `failing_count`), and where no assertion could say it: then the
    /// finding names the edit alone and `enforce_checks` refuses it at no
    /// severity.
    #[getter]
    fn quieting(&self) -> Option<Quieting> {
        match &self.0 {
            d::CheckEvidence::UnprovenCoincidence { quieting, .. } => quieting.as_ref(),
            d::CheckEvidence::Connectedness {
                answer: d::PiecesAnswer::Assert(claim),
                ..
            } => Some(claim),
            _ => None,
        }
        .map(|claim| Quieting(claim.clone(), self.1.clone()))
    }

    /// The new number of the assertion that counts this body and fails,
    /// on `connectedness` alone, for `Doc.recount` to write: one body has
    /// one count. `None` where no assertion of it fails, or where no one
    /// number rights the one that does (`failing_count`).
    #[getter]
    fn recount(&self) -> Option<Recount> {
        match &self.0 {
            d::CheckEvidence::Connectedness {
                answer: d::PiecesAnswer::Change(recount),
                ..
            } => Some(Recount(recount.clone(), self.1.clone())),
            _ => None,
        }
    }

    /// The assertion that counts this body and fails, on `connectedness`
    /// alone: the one `recount` changes, or the one to change by hand
    /// where its number is computed or named, it is no equality, another
    /// fails beside it, or it counts members that come out in different
    /// numbers and need a count each. `None` where none fails.
    #[getter]
    fn failing_count(&self) -> Option<NodeId> {
        match &self.0 {
            d::CheckEvidence::Connectedness { answer, .. } => match answer {
                d::PiecesAnswer::Change(recount) => Some(recount.assertion()),
                d::PiecesAnswer::Failing(assertion) | d::PiecesAnswer::Each(assertion) => {
                    Some(*assertion)
                }
                d::PiecesAnswer::Assert(_) | d::PiecesAnswer::None => None,
            },
            _ => None,
        }
        .map(NodeId)
    }

    /// What an unproven coincidence decided between its cells, on
    /// `unproven_coincidence` alone: `same_oriented`, `same_opposite`,
    /// `on_carrier`, `common_foot`, `tangent`, `cusp`,
    /// `surface_tangent`, `coaxial`, `same_radius`, `axes_meet`,
    /// `co_ruled`, or `meet`, two cells or more sharing one point. A
    /// `profile_junction` row is `tangent` or `cusp` between two carriers
    /// and `same_oriented` where its pieces continue one; a
    /// `tangent_witness` row is `surface_tangent`, claiming nothing of
    /// the materials.
    #[getter]
    fn relation(&self) -> Option<&'static str> {
        self.payload().relation
    }

    /// Where that coincidence was decided, on `unproven_coincidence`
    /// alone: `plane_ladder`, `carrier_ladder`, `tangent_witness`,
    /// `coaxial_sphere`, `sphere_on_torus_axis`, `coaxial_cylinder_torus`,
    /// `coaxial_tori`, `crossing_cylinders`, `split_on`, `battery_turn`,
    /// `battery_joint`, `battery_support_axis`, `profile_junction`,
    /// `vertex_fusion`, `minted_edges_meet`, `carrier_join`, `census_at_rest`,
    /// `smooth_join`, `arc_on_face` or `line_on_curved_face`.
    #[getter]
    fn site(&self) -> Option<&'static str> {
        self.payload().site
    }

    /// The row itself, its cells named, on `unproven_coincidence`
    /// alone.
    #[getter]
    fn coincidence(&self, py: Python<'_>) -> PyResult<Option<super::value::Coincidence>> {
        match &self.0 {
            d::CheckEvidence::UnprovenCoincidence {
                row,
                residual,
                recourse,
                ..
            } => super::value::Coincidence::new(
                py,
                row,
                &d::Proof::Unproven {
                    residual: (**residual).clone(),
                    recourse: recourse.clone(),
                },
                &self.1,
            )
            .map(Some),
            _ => Ok(None),
        }
    }

    /// The fold steps' rows reported with that coincidence, on
    /// `unproven_coincidence` alone: each a union's fold-step row
    /// decided at a member vertex the coincidence names, its cells named
    /// and its residual said; empty where it reports none.
    #[getter]
    fn restated(&self, py: Python<'_>) -> PyResult<Option<Vec<super::value::Coincidence>>> {
        match &self.0 {
            d::CheckEvidence::UnprovenCoincidence { restated, .. } => restated
                .iter()
                .map(|(row, residual, recourse)| {
                    super::value::Coincidence::new(
                        py,
                        row,
                        &d::Proof::Unproven {
                            residual: residual.clone(),
                            recourse: recourse.clone(),
                        },
                        &self.1,
                    )
                })
                .collect::<PyResult<Vec<_>>>()
                .map(Some),
            _ => Ok(None),
        }
    }

    fn __eq__(&self, other: &Self) -> bool {
        self.0 == other.0
    }

    fn __repr__(&self) -> String {
        format!("CheckEvidence({:?})", check_evidence_tag(&self.0))
    }
}

impl CheckEvidence {
    /// This evidence's payload, read once per attribute.
    ///
    /// Every accessor above reads a field off THIS record rather than
    /// matching the enum itself, so the arm table is written once —
    /// exhaustively, with no wildcard, in `crate::check_payload` — and
    /// an arm added kernel-side is a compile error there instead of
    /// every attribute silently answering `None`.
    fn payload(&self) -> crate::check_payload::CheckEvidencePayload<'_> {
        crate::check_payload::check_payload(&self.0)
    }
}

/// **What a checks report's values are spoken from**: the document the
/// checks ran over, and the documents of the parts whose entities they
/// name, which the evaluation read and the document does not hold.
#[derive(Clone)]
pub(crate) struct Checked {
    doc: Arc<d::ProfileDoc>,
    said: Arc<d::HeldNodes>,
}

impl Checked {
    fn of(report: &d::ChecksReport, evaluation: &Evaluation, ev: &d::Evaluation<f64>) -> Self {
        let said = d::held_within(report, evaluation.doc(), ev);
        Self {
            doc: evaluation.doc_shared(),
            said: Arc::new(said),
        }
    }

    /// The part `carried` is of, for the part's own finding.
    fn part(&self, carried: &d::CarriedCoincidence) -> Self {
        let doc = carried.doc.get();
        let said = d::held_within(&carried.finding, doc, &*self.said);
        Self {
            doc: Arc::clone(doc),
            said: Arc::new(said),
        }
    }

    pub(crate) fn speaker(&self) -> d::Speaker<'_> {
        d::Speaker::of(self.document()).or_held(&self.said)
    }

    fn document(&self) -> &d::ProfileDoc {
        &self.doc
    }

    fn said(&self) -> &d::HeldNodes {
        &self.said
    }
}

impl core::ops::Deref for Checked {
    type Target = d::ProfileDoc;

    fn deref(&self) -> &d::ProfileDoc {
        &self.doc
    }
}

/// One finding of one check on one subject: a body an operation builds,
/// attributed as `(body, member)`; a node
/// of the document (`node` alone) — the node that decided an unproven
/// coincidence, or an operation nothing uses; two copies (`copies`); the
/// body a census at rest was taken over (`census`); or a named variable
/// nothing uses (`var`). Whichever it is not answers `None`.
///
/// A finding is a REPORT about geometry, not a verdict on the program:
/// reaching one changes nothing, and whether it stops anything is the
/// caller's `Severity` and the caller's `enforce_checks` call.
///
/// `str()` renders it the way the library renders a finding, recourse
/// included, each placement spoken (its label and tag, or its kind and tag with no label) from the document
/// the checks ran over, the one the evaluation is of; `repr()` keeps
/// the full id. Two findings are equal when they are the same finding
/// over the same document; labels are not compared.
#[pyclass(frozen, module = "pncad", from_py_object)]
#[derive(Clone)]
pub(crate) struct CheckFinding {
    finding: d::CheckFinding,
    /// The document the checks ran over, the one its placements are
    /// spoken from.
    doc: Checked,
}

#[pymethods]
impl CheckFinding {
    /// The check that fired.
    #[getter]
    fn check(&self) -> CheckId {
        check_id(self.finding.check)
    }

    /// The variable that holds the body a `Connectedness` finding is
    /// about: `node`'s output, one of a split's two. `None` for any other
    /// subject.
    #[getter]
    fn body(&self) -> Option<Var> {
        match self.finding.subject {
            d::FindingSubject::Output { read, .. } => Some(Var::of(&self.doc, read)),
            d::FindingSubject::Node(_)
            | d::FindingSubject::Copies { .. }
            | d::FindingSubject::Census { .. }
            | d::FindingSubject::Var(_) => None,
        }
    }

    /// Which member of the family `body` holds, by its index values;
    /// empty where it holds one body. `None` for any other subject.
    #[getter]
    fn member<'py>(&self, py: Python<'py>) -> PyResult<Option<Bound<'py, pyo3::types::PyTuple>>> {
        match &self.finding.subject {
            d::FindingSubject::Output { member, .. } => {
                pyo3::types::PyTuple::new(py, member).map(Some)
            }
            d::FindingSubject::Node(_)
            | d::FindingSubject::Copies { .. }
            | d::FindingSubject::Census { .. }
            | d::FindingSubject::Var(_) => Ok(None),
        }
    }

    /// The node the finding is about: the operation whose body is in
    /// pieces, or the one that decided a coincidence. `None` for any other
    /// subject.
    #[getter]
    fn node(&self) -> Option<NodeId> {
        match self.finding.subject {
            d::FindingSubject::Node(node) => Some(NodeId(node)),
            d::FindingSubject::Output { read, .. } => self.doc.operation_of(read).map(NodeId),
            d::FindingSubject::Copies { .. }
            | d::FindingSubject::Census { .. }
            | d::FindingSubject::Var(_) => None,
        }
    }

    /// The body a census at rest was taken over, by the read it is: a
    /// `⊔`'s output, or the body the product slot reads. An at-rest
    /// finding belongs to the census that decided it. `None` for any
    /// other subject.
    #[getter]
    fn census(&self) -> Option<Var> {
        match self.finding.subject {
            d::FindingSubject::Census { read } => Some(Var::of(&self.doc, read)),
            d::FindingSubject::Output { .. }
            | d::FindingSubject::Node(_)
            | d::FindingSubject::Copies { .. }
            | d::FindingSubject::Var(_) => None,
        }
    }

    /// The two copies the finding is about, earlier in gather order
    /// first, each as its placement's output and its member there, as
    /// `InterferenceFinding.a` spells one; `None` for any other subject.
    #[getter]
    fn copies(&self) -> Option<((Var, u32), (Var, u32))> {
        match self.finding.subject {
            d::FindingSubject::Copies { a, b } => {
                let copy = |c: d::CopyRef| (Var::of(&self.doc, c.var), c.member);
                Some((copy(a), copy(b)))
            }
            d::FindingSubject::Output { .. }
            | d::FindingSubject::Node(_)
            | d::FindingSubject::Census { .. }
            | d::FindingSubject::Var(_) => None,
        }
    }

    /// The variable an `unused` finding is about, spoken by its name;
    /// `None` for any other subject.
    #[getter]
    fn var(&self) -> Option<Var> {
        match self.finding.subject {
            d::FindingSubject::Var(var) => Some(Var::of(&self.doc, var)),
            d::FindingSubject::Output { .. }
            | d::FindingSubject::Node(_)
            | d::FindingSubject::Census { .. }
            | d::FindingSubject::Copies { .. } => None,
        }
    }

    /// What was found.
    #[getter]
    fn evidence(&self) -> CheckEvidence {
        CheckEvidence(self.finding.evidence.clone(), self.doc.clone())
    }

    /// The assertion that quiets it, or `None` when it is loud. A quiet
    /// finding is listed, naming its assertion, so "checked and
    /// intended" stays distinct from "not checked"; `enforce_checks`
    /// never refuses it. A part's carried finding names the part's own
    /// assertion, an id in the part's document
    /// (`CarriedInterference.of`, `CarriedCoincidence.of`).
    #[getter]
    fn quiet(&self) -> Option<NodeId> {
        self.finding.quiet.map(NodeId)
    }

    /// What a person acts on, in one line: what was found, of which cells
    /// or bodies, and what to do. `str()` is the whole, with what it
    /// stands on.
    #[getter]
    fn headline(&self) -> String {
        self.finding.headline(self.doc.speaker()).to_string()
    }

    /// The finding as the library renders one: its subject, then the
    /// kernel's own story, each placement spoken from the document the
    /// checks ran over. The recourse is in that story; nothing is
    /// appended here.
    fn __str__(&self) -> String {
        d::Said(&self.finding, self.doc.speaker())
            .sentence()
            .to_string()
    }

    /// The same finding over the same document; labels are not
    /// compared.
    fn __eq__(&self, other: &Self) -> bool {
        self.finding == other.finding && self.doc.id() == other.doc.id()
    }

    fn __repr__(&self) -> String {
        let subject = match self.finding.subject {
            d::FindingSubject::Output { read, ref member } => match member.as_slice() {
                [] => format!("body {}", read.full()),
                member => format!("body {} member {member:?}", read.full()),
            },
            d::FindingSubject::Node(node) => format!("node {}", node.full()),
            d::FindingSubject::Census { read } => format!("census {read}"),
            d::FindingSubject::Var(var) => format!("var {var}"),
            d::FindingSubject::Copies { a, b } => {
                let copy = |c: d::CopyRef| match c.member {
                    0 => format!("{}", c.var),
                    member => format!("{} member {member}", c.var),
                };
                format!("copies {} and {}", copy(a), copy(b))
            }
        };
        format!(
            "CheckFinding({}, {subject}, {:?})",
            self.finding.check,
            check_evidence_tag(&self.finding.evidence)
        )
    }
}

/// One reference of a `Quieting`'s measure, as the measure reads it:
/// the entity `name` names in the body `read` reads, read as that cell
/// or as the pose `pose` read off it; or, with no `name`, the variable
/// `read` itself (the plane a split cuts with, or a body counted).
#[pyclass(frozen, module = "pncad", skip_from_py_object)]
#[derive(Clone)]
pub(crate) struct QuietingRef {
    read: Var,
    member: Vec<u32>,
    name: Option<String>,
    pose: Option<&'static str>,
}

impl QuietingRef {
    /// The reference, each variable as `var` hands it out.
    pub(crate) fn of(
        py: Python<'_>,
        var: &dyn Fn(d::VarId) -> Var,
        r: &d::QuietingRef,
    ) -> PyResult<Self> {
        Ok(Self {
            read: var(r.read()),
            member: r.member().to_vec(),
            name: r
                .name()
                .map(|name| super::doc::name_text(py, name))
                .transpose()?,
            pose: r.pose().map(crate::errors::var_kind_tag),
        })
    }
}

#[pymethods]
impl QuietingRef {
    /// The variable read: the body the entity is selected in, or the
    /// variable the measure reads as it is.
    #[getter]
    fn read(&self) -> Var {
        self.read
    }

    /// Which one member of the family `read` holds a `solids` counts, by
    /// its index values; empty for the body `read` holds whole, and for
    /// any other reference.
    #[getter]
    fn member<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, pyo3::types::PyTuple>> {
        pyo3::types::PyTuple::new(py, &self.member)
    }

    /// The entity's name in that body's table, as opaque text; `None`
    /// for a variable read as it is.
    #[getter]
    fn name(&self) -> Option<String> {
        self.name.clone()
    }

    /// The kind of the pose read off the cell, `axis` or `point`; `None`
    /// for the cell itself.
    #[getter]
    fn pose(&self) -> Option<&'static str> {
        self.pose
    }

    fn __eq__(&self, other: &Self) -> bool {
        (self.read.0, &self.member, &self.name, self.pose)
            == (other.read.0, &other.member, &other.name, other.pose)
    }

    fn __hash__(&self) -> u64 {
        use std::hash::{Hash, Hasher};
        let mut h = std::hash::DefaultHasher::new();
        (self.read.0, &self.member, &self.name, self.pose).hash(&mut h);
        h.finish()
    }

    fn __repr__(&self) -> String {
        format!(
            "QuietingRef(read=Var({}), member={:?}, name={:?}, pose={:?})",
            self.read.0.full(),
            self.member,
            self.name,
            self.pose
        )
    }
}

/// The assertion that would quiet a finding, in the document the checks
/// ran over: `measure(references) = 0`, a `gap` or a `distance` over an
/// unproven coincidence's two cells as that measure reads them, or
/// `solids(body) = bound` over a body in more pieces than the document
/// states. The kernel mints it only where the rule that decides which
/// holding assertion quiets the finding takes it, so the finding is quiet
/// once `Doc.assert_quieting` has authored it.
#[pyclass(frozen, module = "pncad", skip_from_py_object)]
#[derive(Clone)]
pub(crate) struct Quieting(d::Quieting, Checked);

impl Quieting {
    /// The claim, and the document the checks that minted it ran over.
    pub(crate) fn minted(&self) -> (&d::Quieting, &d::ProfileDoc) {
        (&self.0, &self.1)
    }
}

#[pymethods]
impl Quieting {
    /// The measure related to `bound`: `gap`, `distance` or `solids`.
    #[getter]
    fn measure(&self) -> &'static str {
        self.0.measure().verb()
    }

    /// What the measure equals: a `solids`' count, and 0 for a `gap` or a
    /// `distance`.
    #[getter]
    fn bound(&self) -> u32 {
        self.0.bound()
    }

    /// The measure's references, in its order: a `gap`'s outer then
    /// inner, a `distance`'s two, or a `solids`' one body.
    #[getter]
    fn references<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, pyo3::types::PyTuple>> {
        let var = |id| Var::of(&self.1, id);
        let references = (self.0.references().into_iter())
            .map(|r| QuietingRef::of(py, &var, r))
            .collect::<PyResult<Vec<_>>>()?;
        pyo3::types::PyTuple::new(py, references)
    }

    /// The claim in words, each cell by its name as the document the
    /// checks ran over speaks it, a split's unnamed tool by the name
    /// `Doc.assert_quieting` gives it.
    fn __str__(&self) -> String {
        self.0.said(self.1.speaker()).to_string()
    }

    fn __eq__(&self, other: &Self) -> bool {
        self.0 == other.0 && self.1.id() == other.1.id()
    }

    fn __hash__(&self) -> u64 {
        use std::hash::{Hash, Hasher};
        let mut h = std::hash::DefaultHasher::new();
        (&self.0, self.1.id()).hash(&mut h);
        h.finish()
    }

    fn __repr__(&self) -> String {
        format!("Quieting({})", self.0.said(d::Speaker::TAG))
    }
}

/// The new number of an assertion that counts a body and fails:
/// `solids(body) = was`, to say `now`. `Doc.recount` writes it, and the
/// assertion holds and quiets the finding.
#[pyclass(frozen, module = "pncad", skip_from_py_object)]
#[derive(Clone)]
pub(crate) struct Recount(d::Recount, Checked);

impl Recount {
    /// The change, and the document the checks that minted it ran over.
    pub(crate) fn minted(&self) -> (&d::Recount, &d::ProfileDoc) {
        (&self.0, &self.1)
    }
}

#[pymethods]
impl Recount {
    /// The assertion whose number it changes.
    #[getter]
    fn assertion(&self) -> NodeId {
        NodeId(self.0.assertion())
    }

    /// The number the assertion says, which fails.
    #[getter]
    fn was(&self) -> i64 {
        self.0.was()
    }

    /// The number of pieces found, which it is to say.
    #[getter]
    fn now(&self) -> u32 {
        self.0.now()
    }

    /// The change in words: `solids(Subtract 1) = 2 to 3`.
    fn __str__(&self) -> String {
        self.0.said(self.1.speaker()).to_string()
    }

    fn __eq__(&self, other: &Self) -> bool {
        self.0 == other.0 && self.1.id() == other.1.id()
    }

    fn __hash__(&self) -> u64 {
        use std::hash::{Hash, Hasher};
        let mut h = std::hash::DefaultHasher::new();
        (&self.0, self.1.id()).hash(&mut h);
        h.finish()
    }

    fn __repr__(&self) -> String {
        format!("Recount({})", self.0.said(d::Speaker::TAG))
    }
}

/// A coincidence a document BELOW this one leaves unproven, with the
/// route this document reached it by: an `unproven_coincidence`
/// finding's `CheckEvidence.carried_coincidence`, as the part's own door
/// judged it and quiet only by the part's own assertions.
///
/// The finding is the part's: its ids are `of`'s, and it is spoken from
/// the version of `of` that `pin` fixes.
#[pyclass(frozen, module = "pncad", skip_from_py_object)]
#[derive(Clone)]
pub(crate) struct CarriedCoincidence(
    d::CarriedCoincidence,
    /// What this document's checks were taken of.
    Checked,
);

#[pymethods]
impl CarriedCoincidence {
    /// The part's own finding, over the part's document.
    #[getter]
    fn finding(&self) -> CheckFinding {
        CheckFinding {
            finding: self.0.finding.clone(),
            doc: self.1.part(&self.0),
        }
    }

    /// The instantiating node OF THIS DOCUMENT the finding came through.
    #[getter]
    fn through(&self) -> NodeId {
        NodeId(self.0.route.through)
    }

    /// Which version of `of` found it.
    #[getter]
    fn pin(&self) -> super::store::ContentPin {
        super::store::ContentPin(self.0.pin)
    }

    /// The document whose coincidence it is, as opaque id text.
    #[getter]
    fn of(&self, py: Python<'_>) -> Py<PyAny> {
        super::assembly::route_fields(py, &self.0.route).0
    }

    /// The instances this document reached it through, nearest first.
    #[getter]
    fn via(&self, py: Python<'_>) -> Py<PyAny> {
        super::assembly::route_fields(py, &self.0.route).1
    }

    fn __repr__(&self) -> String {
        format!(
            "CarriedCoincidence(of={}, loud={})",
            self.0.route.of,
            self.0.finding.is_loud()
        )
    }
}

/// One run's report: the findings, and the checks that did not run.
///
/// `skipped` is why this is a report and not a list: "checked and
/// fine" and "not checked" are different answers, and a caller reading
/// an empty `findings` without reading `skipped` has confused them.
///
/// `str()` speaks each placement from the document the checks ran over, the
/// one the evaluation is of, so a label set after `evaluate` shows on
/// the next evaluation's report. Two reports are equal when they hold
/// the same findings and skips over the same document; labels are not
/// compared.
#[pyclass(frozen, module = "pncad", from_py_object)]
#[derive(Clone)]
pub(crate) struct ChecksReport {
    report: d::ChecksReport,
    /// The document the checks ran over, the evaluation's own: the
    /// report's placement ids are spelled in it, so its human form speaks
    /// from it and from no other.
    doc: Checked,
}

impl ChecksReport {
    /// `findings`, each carrying the document they are spoken from.
    fn wrap(&self, findings: &[d::CheckFinding]) -> Vec<CheckFinding> {
        findings
            .iter()
            .map(|finding| CheckFinding {
                finding: finding.clone(),
                doc: self.doc.clone(),
            })
            .collect()
    }
}

#[pymethods]
impl ChecksReport {
    /// The findings, in the registry's deterministic order: each
    /// resident's own pass in the order it reads its subjects,
    /// residents in registry order. NOT one global sort.
    #[getter]
    fn findings(&self) -> Vec<CheckFinding> {
        self.wrap(&self.report.findings)
    }

    /// The checks that did not run because the caller set them `Off`.
    #[getter]
    fn skipped(&self) -> Vec<CheckId> {
        self.report.skipped.iter().copied().map(check_id).collect()
    }

    /// How many findings — `len(report)`.
    fn __len__(&self) -> usize {
        self.report.findings.len()
    }

    /// The report, each placement spoken from the document the checks ran
    /// over.
    fn __str__(&self) -> String {
        let by = self.report.speaker(self.doc.document());
        d::Said(&self.report, by.or_held(self.doc.said()))
            .sentence()
            .to_string()
    }

    /// The same findings and skips over the same document (the
    /// report's own `document`); labels are not compared.
    fn __eq__(&self, other: &Self) -> bool {
        self.report == other.report
    }

    fn __repr__(&self) -> String {
        format!(
            "ChecksReport({} finding(s), {} skipped)",
            self.report.findings.len(),
            self.report.skipped.len()
        )
    }
}

/// Raise `ChecksError` carrying the refusal's stable tag and the arm's
/// own payload.
///
/// Every attribute is set on every arm, `None` where the arm does not
/// carry it — the `WorkspaceError` posture: handling reads `err.node`
/// without first branching on `err.variant`.
pub(crate) fn checks_err(py: Python<'_>, err: &d::ChecksError) -> PyErr {
    checks_err_saying(py, err, err.to_string())
}

/// [`checks_err`] under `message`: the refusal as a frame holding the
/// checked document speaks it.
fn checks_err_saying(py: Python<'_>, err: &d::ChecksError, message: String) -> PyErr {
    let none = || py.None();
    // Exhaustive on purpose, no wildcard: an arm added kernel-side
    // arrives here as a compile error rather than as a silently
    // unprojected payload.
    let node = match err {
        d::ChecksError::Placement(standing) => Py::new(py, NodeId(standing.node()))
            .map(|v| v.into_any())
            .unwrap_or_else(|_| py.None()),
        // A tolerance that forms no band, a gather that yields no
        // product and a pair that is not a pair are all refusals about
        // the WHOLE document; none has a node to name.
        d::ChecksError::Band { .. }
        | d::ChecksError::EvaluationOfAnotherDocument { .. }
        | d::ChecksError::Product { .. }
        | d::ChecksError::Canceled(_) => none(),
    };
    typed_err(
        py,
        ErrorClass::Checks,
        message,
        &[
            (
                "variant",
                PyString::new(py, checks_error_tag(err)).unbind().into_any(),
            ),
            ("node", node),
        ],
    )
}

/// **Run every configured check over an evaluated document and report.**
///
/// REPORTS, NEVER GATES. Nothing here refuses on a finding, nothing
/// re-evaluates, and nothing about `doc` or `evaluation` changes: the
/// evaluation is read. A document with findings is a document that
/// still draws, still measures and still exports — the finding is the
/// only thing that says the almost-right picture is wrong, and taking
/// action on it is the caller's move (`enforce_checks`).
///
/// `evaluation` must be an evaluation OF `doc`, and one that ran to
/// completion: subjects are the copies the document's placements
/// define, so a placement that failed, was poisoned, or was cut short
/// refuses `placement_without_value` rather than reporting over a partial
/// evaluation.
///
/// The residents:
///
/// * `Connectedness` — the separate pieces of each `⊔`'s arrivals and
///   of the product, counted EXACTLY (an internal void is boundary, not
///   a piece, at every tolerance) against what the document states; the
///   finding sits at the earliest operation that builds more, quiet
///   under a holding `solids = n` over the body. A shell the
///   orientation read cannot decide surfaces as its own `escalated` /
///   `unsupported` finding, never as a silent skip.
/// * `UnprovenCoincidence` — each coincidence a node decided from
///   values that the coincidence door does not prove structural, an
///   at-rest contact between two operands of a `⊔` included; quiet
///   under a holding `gap = 0` between its two cells.
/// * `AtRest` — at each `⊔`, the product's first and then every other
///   in document order, each overlap of two arrivals' material
///   (`interference`, quiet under a holding one-sided `gap`
///   assertion), each overlap a part carried up
///   (`carried_interference`), and each pair the census could not
///   look at (`at_rest`, loud and refusing at no severity).
///
/// **One gather per evaluation.** The document's product is a pure
/// function of the (document, evaluation) pair `evaluation` captured
/// at `evaluate` and the run's tolerance, so it is gathered on the
/// first ask and shared with every other door that wants one
/// ([`crate::product_memo`]). Reusing an `Evaluation` is therefore
/// how a caller asks several questions for the price of one gather.
///
/// Raises `ChecksError`, typed, when the checks could not RUN at all.
/// A check that ran and disagreed is a finding in the report and never
/// an exception.
#[pyfunction]
#[pyo3(signature = (doc, evaluation, config = None))]
pub(crate) fn run_checks(
    py: Python<'_>,
    doc: &Doc,
    evaluation: &Evaluation,
    config: Option<&ChecksConfig>,
) -> PyResult<ChecksReport> {
    let tol = Tol::witness();
    let default = d::ChecksConfig::default();
    let cfg = config.map_or(&default, |c| &c.0);
    // The pairing FIRST, because the answer may come from the memo and
    // a memo reaches no gather to be refused by. Same refusal, same
    // tag, one line earlier.
    evaluation
        .paired_with(doc)
        .map_err(|m| mispaired_checks(py, m))?;
    // The registry's own word for a canceled run; one that ran out of
    // its budget is refused as every whole-document door refuses it.
    if evaluation.canceled() {
        return Err(checks_err(
            py,
            &d::ChecksError::Canceled(d::coincide::Canceled),
        ));
    }
    let ev = evaluation.whole(py)?;
    evaluation
        .gathered(py, |memo, doc, ev| {
            crate::product_memo::checks_report(memo, doc, ev, cfg, evaluation.stop(), tol)
        })?
        .map(|report| ChecksReport {
            doc: Checked::of(&report, evaluation, ev),
            report,
        })
        .map_err(|err| checks_err_saying(py, &err, err.spoken(evaluation.doc()).to_string()))
}

/// A mispaired `(doc, evaluation)` as this door's own refusal.
fn mispaired_checks(py: Python<'_>, m: d::Mispaired) -> PyErr {
    checks_err(py, &m.into())
}

/// **The registry's one refusing path.** Refuses iff `report` carries a
/// finding whose check `config` sets to `Severity.Error`.
///
/// The CALLER chooses where to gate — this is the door that lets them,
/// and it is the only one. It consumes a FINISHED report: it evaluates
/// nothing, checks nothing further, and can change nothing. `Warn`
/// findings pass and stay in the report for the caller to render.
///
/// Under the default configuration this can never refuse: no resident
/// defaults to `Error`, and the advisory residents cannot be set to it
/// at all (their knob is `Advisory`, DS6's waiver rule as a type). A
/// finding an assertion quiets never refuses, nor does one the
/// at-rest check could not look at. A program that gates does so
/// because it SAID `Severity.Error`.
///
/// Raises `CheckRefusal`, carrying `findings` — every refusing
/// finding, in report order.
#[pyfunction]
#[pyo3(signature = (report, config = None))]
pub(crate) fn enforce_checks(
    py: Python<'_>,
    report: &ChecksReport,
    config: Option<&ChecksConfig>,
) -> PyResult<()> {
    let default = d::ChecksConfig::default();
    let cfg = config.map_or(&default, |c| &c.0);
    d::enforce_checks(&report.report, cfg).map_err(|refusal| {
        let findings = report
            .wrap(&refusal.findings)
            .into_pyobject(py)
            .map(|v| v.unbind().into_any())
            .unwrap_or_else(|_| py.None());
        typed_err(
            py,
            ErrorClass::Enforce,
            d::Said(
                &refusal,
                refusal
                    .speaker(report.doc.document())
                    .or_held(report.doc.said()),
            )
            .sentence(),
            &[("findings", findings)],
        )
    })
}

/// The door from a finding's attribution back to its subject: the body
/// `body` holds in this evaluation, or the member `member` of the family
/// it holds, by its index values.
///
/// `None` where `body` is no operation's output, its operation has no
/// value, or it holds no body there: `member` is empty or absent for one
/// body, and names one member of a family. Raises `EvaluationError`
/// `node_not_evaluated` where a run that stopped had not settled the
/// operation.
///
/// The body arrives WITH the declarations its producer minted for it —
/// `editor_core::checks::subject_body` hands back the pair
/// `product::sources_of` builds, and this door captures the records
/// onto the `Body` exactly as `Value.body` does. So one subject has
/// one tier-3′ verdict however it is reached: a subject that IS a
/// declared boolean result, or an instance carrying a referenced
/// document's D-1 declarations, certifies its own seam under
/// `Body.validate_pseudomanifold` here and through `Value.body`
/// alike, and neither door can bless a coincidence no record backs.
///
/// The Python signature is unchanged by that — still `Optional[Body]`,
/// because the records are CAPTURED on the body rather than returned
/// beside it (`Body`'s own docs give the reason: `ContactRecords` has
/// no Python spelling, and a door that took one could hand a body
/// another body's declarations).
#[pyfunction]
#[pyo3(signature = (evaluation, body, member=None))]
pub(crate) fn subject_body(
    py: Python<'_>,
    evaluation: &Evaluation,
    body: &Var,
    member: Option<Vec<u32>>,
) -> PyResult<Option<Body>> {
    let doc = evaluation.doc();
    let Some(node) = doc.operation_of(body.0) else {
        return Ok(None);
    };
    d::subject_body(
        doc,
        &*evaluation.reads(py, &[node])?,
        body.0,
        &member.unwrap_or_default(),
    )
    .map(|(body, _)| {
        pncad::export::body_in_space(&body, Tol::witness())
            .map(|body| Body::plain(Body::host(body)))
            .map_err(|err| crate::py::value::compose_err(py, NodeId(node), &err))
    })
    .transpose()
}

/// Register the advisory-check registry on the module.
pub(crate) fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<CheckId>()?;
    m.add_class::<CheckKind>()?;
    m.add_class::<Severity>()?;
    m.add_class::<Advisory>()?;
    m.add_class::<ChecksConfig>()?;
    m.add_class::<CheckEvidence>()?;
    m.add_class::<CheckFinding>()?;
    m.add_class::<Quieting>()?;
    m.add_class::<QuietingRef>()?;
    m.add_class::<Recount>()?;
    m.add_class::<CarriedCoincidence>()?;
    m.add_class::<ChecksReport>()?;
    m.add_function(wrap_pyfunction!(run_checks, m)?)?;
    m.add_function(wrap_pyfunction!(enforce_checks, m)?)?;
    m.add_function(wrap_pyfunction!(subject_body, m)?)?;
    Ok(())
}
