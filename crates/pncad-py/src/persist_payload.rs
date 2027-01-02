//! The `PersistError` payload, flattened once for the exception that
//! carries it.
//!
//! `crate::tags::persist_error_tag` answers WHICH persistence refusal
//! fired. This module answers what the arm CARRIES, as a record whose
//! every field is present on every arm, `None` where the arm does not
//! carry one, so `getattr` never raises on the Python side and a caller
//! reads a payload without first branching on `variant`.
//!
//! # Why it lives outside `py`
//!
//! The match is a DRIFT ALARM: it is exhaustive with no wildcard, so
//! an arm added kernel-side is a compile error here rather than a
//! silently unprojected payload. Sited here it rings on the default
//! build, which has no interpreter, and `src/tests.rs` can construct
//! the arms no Python door reaches — a non-finite the authoring doors
//! refuse first, an ε the snapshot check refuses first — and read
//! every field of each. It is the `crate::edit_payload` shape.
//!
//! # The flattening
//!
//! One attribute per CONCEPT, not per field name, and the mapping is
//! stated at the arm: `detail` is the underlying reporter's own words
//! (the serializer's, the JSON reader's, the deserializer's), and
//! `document` is the document's recorded ε, whichever arm reports it.
//!
//! A NESTED REFUSAL is not flattened: a profile-program fault, a
//! distribution fault, a snapshot refusal and a dimension refusal each
//! cross as their own word on `inner_variant`, and the fields inside
//! them belong to that type's own door (a `DistributionFault` has its
//! own exception class) and stay in the message.

use pncad::document::{DocumentId, PersistError, RecipeNodeId};

use crate::errors::dimension_tag;
use crate::tags::{
    distribution_fault_tag, expr_dimension_error_tag, program_refusal_tag, snapshot_error_tag,
};

/// What one [`PersistError`] arm carries, every field present.
#[derive(Debug, Clone, PartialEq)]
pub struct PersistPayload<'a> {
    /// The nested refusal's own word, on the arms that wrap one.
    pub inner_variant: Option<&'static str>,
    /// Where a non-finite float sits, in the kernel's own prose.
    pub site: Option<String>,
    /// The node the refusal is about.
    pub node: Option<RecipeNodeId>,
    /// The document parameter the refusal is about, as the kernel
    /// speaks it.
    pub name: Option<String>,
    /// The dimension a display unit MEASURES ([`dimension_tag`]).
    pub unit: Option<&'static str>,
    /// The dimension the parameter was DECLARED with.
    pub declared: Option<&'static str>,
    /// The underlying reporter's own words.
    pub detail: Option<&'a str>,
    /// What an unparseable id line looked like.
    pub found: Option<&'a str>,
    /// The id the header line names.
    pub header: Option<DocumentId>,
    /// The id the snapshot carries.
    pub snapshot: Option<DocumentId>,
    /// The reader's line within the body.
    pub line: Option<usize>,
    /// The reader's column within the line.
    pub column: Option<usize>,
    /// The ε this process committed.
    pub process: Option<f64>,
    /// The document's recorded ε.
    pub document: Option<f64>,
}

impl PersistPayload<'_> {
    /// Which attributes this payload CARRIES, in the order the
    /// exception publishes them.
    ///
    /// The destructuring is exhaustive with no `..`, so a field added
    /// to the record and not answered here fails to compile.
    pub fn presence(&self) -> [(&'static str, bool); 14] {
        let Self {
            inner_variant,
            site,
            node,
            name,
            unit,
            declared,
            detail,
            found,
            header,
            snapshot,
            line,
            column,
            process,
            document,
        } = self;
        [
            ("inner_variant", inner_variant.is_some()),
            ("site", site.is_some()),
            ("node", node.is_some()),
            ("name", name.is_some()),
            ("unit", unit.is_some()),
            ("declared", declared.is_some()),
            ("detail", detail.is_some()),
            ("found", found.is_some()),
            ("header", header.is_some()),
            ("snapshot", snapshot.is_some()),
            ("line", line.is_some()),
            ("column", column.is_some()),
            ("process", process.is_some()),
            ("document", document.is_some()),
        ]
    }

    /// The attributes this payload carries, publication order.
    pub fn present(&self) -> Vec<&'static str> {
        self.presence()
            .into_iter()
            .filter_map(|(name, set)| set.then_some(name))
            .collect()
    }

    /// The all-`None` record every arm starts from.
    pub const NONE: Self = Self {
        inner_variant: None,
        site: None,
        node: None,
        name: None,
        unit: None,
        declared: None,
        detail: None,
        found: None,
        header: None,
        snapshot: None,
        line: None,
        column: None,
        process: None,
        document: None,
    };
}

/// A document parameter as the kernel's tag voice speaks it.
fn spoken(var: &pncad::document::SpokenVar) -> String {
    pncad::document::sentence!(pncad::document::Speaker::TAG.var(var)).to_string()
}

/// Flatten one persistence refusal into its payload record.
///
/// The match is EXHAUSTIVE with no wildcard arm: an arm added to
/// `PersistError` fails this build rather than reaching Python with an
/// all-`None` payload nobody chose for it.
pub fn persist_payload(err: &PersistError) -> PersistPayload<'_> {
    use PersistError as E;
    let none = PersistPayload::NONE;
    match err {
        E::NonFinite { site } => PersistPayload {
            site: Some(site.to_string()),
            ..none
        },
        E::ProfileProgram { node, refusal } => PersistPayload {
            inner_variant: Some(program_refusal_tag(refusal)),
            node: Some(node.id()),
            ..none
        },
        E::Distribution { var, fault } => PersistPayload {
            inner_variant: Some(distribution_fault_tag(fault)),
            name: Some(spoken(var)),
            ..none
        },
        E::DisplayUnit {
            var,
            unit,
            declared,
        } => PersistPayload {
            name: Some(spoken(var)),
            unit: Some(dimension_tag(*unit)),
            declared: Some(dimension_tag(*declared)),
            ..none
        },
        // `message` here and at the parse arm, `detail` at the
        // unreadable one: the reporter's own words, one attribute.
        E::Serialize { message } => PersistPayload {
            detail: Some(message.as_str()),
            ..none
        },
        // Which file is in the message.
        E::FileMissing { file: _ } | E::FileMismatched { file: _ } | E::FileUnnamed { file: _ } => {
            none
        }
        E::HeaderId { found } => PersistPayload {
            found: Some(found.as_str()),
            ..none
        },
        E::IdMismatch { header, snapshot } => PersistPayload {
            header: Some(*header),
            snapshot: Some(*snapshot),
            ..none
        },
        E::Parse {
            line,
            column,
            message,
        } => PersistPayload {
            detail: Some(message.as_str()),
            line: Some(*line),
            column: Some(*column),
            ..none
        },
        E::Unreadable {
            line,
            column,
            detail,
        } => PersistPayload {
            detail: Some(detail.as_str()),
            line: Some(*line),
            column: Some(*column),
            ..none
        },
        // A word plus the reader's position, and no `detail`: nothing
        // here needs a sentence to be branchable.
        E::Dimension {
            line,
            column,
            error,
        } => PersistPayload {
            inner_variant: Some(expr_dimension_error_tag(error)),
            line: Some(*line),
            column: Some(*column),
            ..none
        },
        E::IndexBeforeBinders { line, column } => PersistPayload {
            line: Some(*line),
            column: Some(*column),
            ..none
        },
        E::Snapshot(inner) => PersistPayload {
            inner_variant: Some(snapshot_error_tag(inner)),
            ..none
        },
        E::ToleranceConflict { process, document } => PersistPayload {
            process: Some(*process),
            document: Some(*document),
            ..none
        },
        // `value` IS the document's recorded ε, the concept the
        // conflict arm reports as `document`.
        E::ToleranceInvalid { value, k: _ } => PersistPayload {
            document: Some(*value),
            ..none
        },
    }
}
