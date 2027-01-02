//! **Tables of threads and threads' sizes** (`docs/DESIGN.md`
//! `[variables.threads]`), as the variables pane lists and edits them: a
//! table's rows and source, the rows that a size can be, and a size's own
//! diameter and pitch where it is written out.
//!
//! Module kind: **vocabulary** — it names no driver type and no
//! `app`-only crate (`crates/viewer/README.md`, Module boundaries).

use pncad::document::{
    Dimension, DimensionError, Doc, EvalError, Expr, Formula, ProfileProgram, SizeDef, SpokenVar,
    ThreadLength, ThreadName, ThreadRow, ThreadSize, ThreadTable, VarDecl, VarId, VarName, VarRef,
};
use pncad::quantity::WrittenLength;

use crate::props::{self, DefinedRow, VariableRow};

/// **A table of threads or a thread's size**, as the variables pane lists
/// it.
#[derive(Clone, Debug, PartialEq)]
pub struct ThreadsRow {
    /// The variable.
    pub var: VarId,
    /// Its name.
    pub label: SpokenVar,
    /// What it is: `23 threads, M1.6 to M24`; `M6 of threads: diameter
    /// 6 mm, pitch 1 mm`, or in place of the lengths why it has none.
    pub said: String,
    /// What its row opens or edits.
    pub of: ThreadsOf,
}

/// What a [`ThreadsRow`] is of.
#[derive(Clone, Debug, PartialEq)]
pub enum ThreadsOf {
    /// A table, which the pane shows and does not edit.
    Table {
        /// Where its numbers are from.
        source: String,
        /// Its rows, in its order.
        rows: Vec<OfferedSize>,
    },
    /// A size.
    Size(SizeRow),
}

/// **A size's row**: what it can be instead, and the fields it has.
#[derive(Clone, Debug, PartialEq)]
pub struct SizeRow {
    /// The row of its table that it is; `None` for one written out.
    pub row: Option<ThreadName>,
    /// The rows of its table; none where the table is gone.
    pub offered: Vec<OfferedSize>,
    /// What is said after its choice: its table, and for a row its
    /// lengths, or why it has none.
    pub after: String,
    /// Its own diameter and pitch, where it is written out.
    pub written: Vec<LengthRow>,
}

/// One row of a table, as a choice says it.
#[derive(Clone, Debug, PartialEq)]
pub struct OfferedSize {
    /// Its name.
    pub name: ThreadName,
    /// Its name and its lengths: `M6: diameter 6 mm, pitch 1 mm`.
    pub said: String,
}

/// One length of a size that is written out.
#[derive(Clone, Debug, PartialEq)]
pub struct LengthRow {
    /// Which.
    pub which: ThreadLength,
    /// What its field shows.
    pub reads: LengthReads,
}

/// What the field of a [`LengthRow`] shows.
#[derive(Clone, Debug, PartialEq)]
pub enum LengthReads {
    /// A number: the free variable without a name that holds it.
    Number(VariableRow),
    /// A formula, and its value. The row's variable is the size.
    Formula(DefinedRow),
}

/// **What a thread's size becomes**
/// ([`crate::session::SessionOp::SetThreadSize`]).
#[derive(Clone, Debug, PartialEq)]
pub enum SizeTo {
    /// The row of its table that has this name.
    Row(ThreadName),
    /// The diameter and the pitch that it has, written out.
    WrittenOut,
    /// Written out, with this one of its lengths replaced.
    Length {
        /// Which.
        which: ThreadLength,
        /// By what.
        by: LengthEntry,
    },
}

/// What a length's field was given.
#[derive(Clone, Debug, PartialEq)]
pub enum LengthEntry {
    /// A bare number of the field's notation, in metres.
    Number(f64),
    /// A text, which the one parser reads.
    Text(String),
}

/// Which mutant runs.
pub(crate) fn mutant(n: &str) -> bool {
    std::env::var("MUT").is_ok_and(|m| m == n)
}

/// Every table of threads and every thread's size, declaration order.
pub fn threads_rows(doc: &Doc<ProfileProgram>) -> Vec<ThreadsRow> {
    doc.var_ids()
        .iter()
        .filter_map(|&var| {
            let def = doc.var(var)?.def();
            let (said, of) = match (def.threads(), def.size()) {
                (Some(table), _) => {
                    let of = ThreadsOf::Table {
                        source: table.source().to_owned(),
                        rows: offered(table),
                    };
                    (table_said(table), of)
                }
                (None, Some(def)) => size_row(doc, var, def),
                (None, None) => return None,
            };
            Some(ThreadsRow {
                var,
                label: doc.spoken_var(var),
                said,
                of,
            })
        })
        .collect()
}

/// A table of threads in words.
fn table_said(table: &ThreadTable) -> String {
    match table.rows() {
        [] => "no threads".to_owned(),
        [one] => format!("1 thread, {}", one.name),
        [first, .., last] => {
            format!(
                "{} threads, {} to {}",
                table.rows().len(),
                first.name,
                last.name
            )
        }
    }
}

/// The rows of `table`, as a choice offers them.
fn offered(table: &ThreadTable) -> Vec<OfferedSize> {
    (table.rows().iter())
        .map(|row| OfferedSize {
            name: row.name.clone(),
            said: format!("{}: {}", row.name, lengths_said(row)),
        })
        .collect()
}

/// The two lengths of a table's row in words.
fn lengths_said(row: &ThreadRow) -> String {
    let [diameter, pitch] = [row.diameter, row.pitch]
        .map(|length| props::shown_text(Some(length.unit().def()), length.meters()));
    format!("diameter {diameter}, pitch {pitch}")
}

/// The size `var`, defined by `def`: in words, and its row.
fn size_row(doc: &Doc<ProfileProgram>, var: VarId, def: &SizeDef) -> (String, ThreadsOf) {
    let table = props::variable_label(doc, def.table());
    let held = doc.var(def.table()).and_then(|held| held.def().threads());
    let (said, row, after, written) = match def.size() {
        ThreadSize::Written { diameter, pitch } => {
            let after = format!("of {table}");
            let [d, p] =
                [diameter, pitch].map(|expr| props::shown_formula(doc, &doc.written(expr)));
            let written = [
                (ThreadLength::Diameter, diameter),
                (ThreadLength::Pitch, pitch),
            ]
            .map(|(which, expr)| LengthRow {
                which,
                reads: length_reads(doc, var, expr),
            });
            let said = format!("diameter {d}, pitch {p}, {after}");
            (said, None, after, written.into())
        }
        ThreadSize::Row(name) => {
            let lengths = match row_of(doc, var) {
                Ok(row) => lengths_said(&row),
                Err(fault) => {
                    let speaker = pncad::document::Speaker::of(doc);
                    crate::nodes::said_in(doc, &pncad::document::Said(&fault, speaker).sentence())
                }
            };
            let after = format!("of {table}: {lengths}");
            let said = format!("{name} {after}");
            (said, Some(name.clone()), after, Vec::new())
        }
    };
    let of = SizeRow {
        row,
        offered: held
            .map(|t| {
                let mut o = offered(t);
                if mutant("order") {
                    o.reverse();
                }
                o
            })
            .unwrap_or_default(),
        after,
        written,
    };
    (said, ThreadsOf::Size(of))
}

/// What a written length's field shows.
fn length_reads(doc: &Doc<ProfileProgram>, size: VarId, expr: &Expr) -> LengthReads {
    if let Some(var) = held_number(doc, expr)
        && let Some(pncad::document::FreeVar::Continuous {
            value,
            display_unit,
            ..
        }) = doc.free(var)
    {
        return LengthReads::Number(VariableRow {
            var,
            label: doc.spoken_var(var),
            dimension: Dimension::Length,
            value: props::SlotValue::Continuous(*value),
            unit: Some(display_unit.def()),
        });
    }
    LengthReads::Formula(DefinedRow {
        var: size,
        label: doc.spoken_var(size),
        dimension: Dimension::Length,
        definition: props::Definition::of(doc, &doc.written(expr)),
        value: props::reading(doc, expr, Dimension::Length),
    })
}

/// The free variable without a name that `expr` is a bare read of: what
/// holds a number written at a size.
#[must_use]
pub(crate) fn held_number(doc: &Doc<ProfileProgram>, expr: &Expr) -> Option<VarId> {
    let var = expr.as_var()?;
    ((doc.var_name(var).is_none() || mutant("named")) && doc.free(var).is_some()).then_some(var)
}

/// The row of its table that the size `var` is.
///
/// # Errors
///
/// Why it has no lengths: its table is gone or lacks its name.
pub(crate) fn row_of(doc: &Doc<ProfileProgram>, var: VarId) -> Result<ThreadRow, EvalError> {
    let read = Expr::size_length(var, ThreadLength::Pitch);
    props::evaluated(&read, Dimension::Length, doc.nominal_env())?;
    let def = doc.var(var).and_then(|held| held.def().size());
    let row = def.and_then(|def| {
        let ThreadSize::Row(name) = def.size() else {
            return None;
        };
        let table = doc.var(def.table())?.def().threads()?;
        table.row(name).cloned()
    });
    Ok(row.unwrap_or_else(|| unreachable!("a row's lengths evaluate where its table has it")))
}

/// The size `var` of `doc` with its diameter and pitch written out, each as
/// it reads now: what it is written by, or its row's number.
///
/// # Errors
///
/// [`row_of`]'s.
pub(crate) fn written_out(
    doc: &Doc<ProfileProgram>,
    var: VarId,
    def: &SizeDef,
) -> Result<ThreadSize<Formula>, EvalError> {
    let length = |length: WrittenLength| {
        Formula::written_length(length)
            .unwrap_or_else(|fault| unreachable!("a table holds finite lengths: {fault}"))
    };
    Ok(match def.size() {
        ThreadSize::Written { diameter, pitch } => ThreadSize::Written {
            diameter: Formula::from(diameter),
            pitch: Formula::from(pitch),
        },
        ThreadSize::Row(_) => {
            let row = row_of(doc, var)?;
            ThreadSize::Written {
                diameter: if mutant("unit") {
                    length(WrittenLength::in_unit(
                        row.diameter.meters(),
                        pncad::quantity::M,
                    ))
                } else {
                    length(row.diameter)
                },
                pitch: length(row.pitch),
            }
        }
    })
}

/// `size` with the length `which` replaced by `by`.
///
/// # Errors
///
/// `by` is no length.
pub(crate) fn with_length(
    size: ThreadSize<Formula>,
    which: ThreadLength,
    by: Formula,
) -> Result<ThreadSize<Formula>, DimensionError> {
    if by.dim() != Dimension::Length && (!by.is_zero() || mutant("zero")) {
        return Err(DimensionError::ThreadLengthOther {
            which,
            found: by.dim(),
        });
    }
    Ok(match (size, which) {
        (ThreadSize::Written { pitch, .. }, ThreadLength::Diameter) => ThreadSize::Written {
            diameter: by,
            pitch,
        },
        (ThreadSize::Written { diameter, .. }, ThreadLength::Pitch) => ThreadSize::Written {
            diameter,
            pitch: by,
        },
        (row @ ThreadSize::Row(_), _) => row,
    })
}

/// **A table that a new size can be a row of**.
#[derive(Clone, Debug, PartialEq)]
pub struct OfferedTable {
    /// The document's, or `None` for the coarse table, which the size
    /// brings with it.
    pub table: Option<VarId>,
    /// Its name.
    pub label: String,
    /// Its rows.
    pub rows: Vec<OfferedSize>,
}

/// The coarse table in words, where the document has given it no name.
const COARSE: &str = "ISO metric coarse";

/// **The tables that a new size is offered**: the document's own, or the
/// ISO metric coarse threads where it has none.
#[must_use]
pub fn tables_offered(doc: &Doc<ProfileProgram>) -> Vec<OfferedTable> {
    let held: Vec<OfferedTable> = (doc.var_ids().iter())
        .filter_map(|&var| {
            let table = doc.var(var)?.def().threads()?;
            Some(OfferedTable {
                table: Some(var),
                label: props::variable_label(doc, var),
                rows: offered(table),
            })
        })
        .collect();
    if !held.is_empty() && !mutant("coarse") {
        return held;
    }
    let coarse = ThreadTable::iso_metric_coarse();
    vec![OfferedTable {
        table: None,
        label: COARSE.to_owned(),
        rows: offered(&coarse),
    }]
}

/// **What declares the size `name`**, the row `row` of `table`, in order:
/// itself, after the coarse table where `table` is `None`.
pub(crate) fn declared(
    doc: &Doc<ProfileProgram>,
    name: &VarName,
    table: Option<VarId>,
    row: &ThreadName,
) -> Vec<(VarName, VarDecl)> {
    let size = ThreadSize::Row(row.clone());
    let table = if mutant("first") {
        table.and_then(|_| {
            doc.var_ids()
                .iter()
                .copied()
                .find(|v| doc.var(*v).is_some_and(|h| h.def().threads().is_some()))
        })
    } else {
        table
    };
    let Some(table) = table else {
        let called = table_name(doc, name);
        let coarse = VarDecl::Threads(ThreadTable::iso_metric_coarse());
        let size = VarDecl::size(VarRef::Name(called.clone()), size);
        return vec![(called, coarse), (name.clone(), size)];
    };
    vec![(name.clone(), VarDecl::size(table, size))]
}

/// A name for a new table that `doc` has not given and that is not `size`.
fn table_name(doc: &Doc<ProfileProgram>, size: &VarName) -> VarName {
    let first = VarName::from_static("threads");
    let free = |name: &VarName| {
        (name != size || mutant("selfname"))
            && (doc.var_named(name.as_str()).is_none() || mutant("taken"))
    };
    if free(&first) {
        return first;
    }
    (2_u64..)
        .filter_map(|n| VarName::new(format!("threads{n}")).ok())
        .find(free)
        .unwrap_or(first)
}
