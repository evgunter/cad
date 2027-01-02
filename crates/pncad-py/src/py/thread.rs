//! **A table of threads and a thread's size** (DESIGN
//! `[variables.threads]`), as Python holds them. A formula reads a size's
//! lengths by text, `screw.pitch` (`Doc.parse_formula`).

use pyo3::prelude::*;

use pncad::document as d;

use super::doc::{NodeId, Var, table_err};
use super::expr::Expr;
use super::quantity::WrittenLength;

/// **A table of threads**: what its numbers were taken from, and its rows,
/// each a thread's name, its nominal diameter and its pitch. No two rows
/// have one name, and every length is positive.
#[pyclass(frozen, module = "pncad", from_py_object)]
#[derive(Clone)]
pub(crate) struct ThreadTable(pub(crate) d::ThreadTable);

#[pymethods]
impl ThreadTable {
    /// The table of `rows`, whose numbers are `source`'s. Raises
    /// `EditError`: `thread_table_no_source`, `thread_table_name`,
    /// `thread_table_twice` or `thread_table_not_positive`.
    #[new]
    fn new(
        py: Python<'_>,
        source: String,
        rows: Vec<(String, WrittenLength, WrittenLength)>,
    ) -> PyResult<Self> {
        let rows = rows
            .into_iter()
            .map(|(name, diameter, pitch)| {
                Ok(d::ThreadRow {
                    name: d::ThreadName::new(name)?,
                    diameter: diameter.0,
                    pitch: pitch.0,
                })
            })
            .collect::<Result<Vec<_>, d::ThreadTableFault>>();
        rows.and_then(|rows| d::ThreadTable::new(source, rows))
            .map(Self)
            .map_err(|fault| table_err(py, &fault))
    }

    /// The ISO metric coarse threads, M1.6 to M24 (60 degrees).
    #[staticmethod]
    fn iso_metric_coarse() -> Self {
        Self(d::ThreadTable::iso_metric_coarse())
    }

    /// What its numbers were taken from.
    #[getter]
    fn source(&self) -> &str {
        self.0.source()
    }

    /// Its rows, in the order written: name, diameter, pitch.
    #[getter]
    fn rows(&self) -> Vec<(String, WrittenLength, WrittenLength)> {
        self.0
            .rows()
            .iter()
            .map(|row| {
                (
                    row.name.as_str().to_owned(),
                    WrittenLength(row.diameter),
                    WrittenLength(row.pitch),
                )
            })
            .collect()
    }

    fn __eq__(&self, other: &Self) -> bool {
        self.0 == other.0
    }

    pub(crate) fn __repr__(&self) -> String {
        format!(
            "ThreadTable({:?}, {} rows)",
            self.0.source(),
            self.0.rows().len()
        )
    }
}

/// **A thread's size as a document holds it** (`Doc.thread_size`): a row
/// of its table by `name`, or a `diameter` and a `pitch` written out.
#[pyclass(frozen, module = "pncad")]
pub(crate) struct ThreadSize {
    table: Var,
    size: d::ThreadSize<d::Expr>,
}

impl ThreadSize {
    /// The size `def`, whose table is `table`.
    pub(crate) fn of(table: Var, def: &d::SizeDef) -> Self {
        Self {
            table,
            size: def.size().clone(),
        }
    }

    fn written(&self, which: d::ThreadLength) -> Option<Expr> {
        self.size.written(which).cloned().map(Expr)
    }
}

#[pymethods]
impl ThreadSize {
    /// The table that it is a size of.
    #[getter]
    fn table(&self) -> Var {
        self.table.clone()
    }

    /// The row's name, or `None` for a size written out.
    #[getter]
    fn name(&self) -> Option<&str> {
        match &self.size {
            d::ThreadSize::Row(name) => Some(name.as_str()),
            d::ThreadSize::Written { .. } => None,
        }
    }

    /// The written diameter, or `None` for a row, whose diameter the
    /// table holds.
    #[getter]
    fn diameter(&self) -> Option<Expr> {
        self.written(d::ThreadLength::Diameter)
    }

    /// The written pitch, or `None` for a row.
    #[getter]
    fn pitch(&self) -> Option<Expr> {
        self.written(d::ThreadLength::Pitch)
    }

    fn __repr__(&self) -> String {
        match &self.size {
            d::ThreadSize::Row(name) => format!("ThreadSize({:?})", name.as_str()),
            d::ThreadSize::Written { diameter, pitch } => format!(
                "ThreadSize(diameter={}, pitch={})",
                d::unparse(diameter, &|_| None),
                d::unparse(pitch, &|_| None)
            ),
        }
    }
}

/// **What `Doc.thread` wrote**: the body with the thread in it, the
/// placement of the tap or the die, and the two assertions on the
/// diameter that it was cut in.
#[pyclass(frozen, module = "pncad", from_py_object)]
#[derive(Clone)]
pub(crate) struct Threaded {
    /// The threaded body.
    #[pyo3(get)]
    pub(crate) body: NodeId,
    /// The placement, whose spin says where the thread starts.
    #[pyo3(get)]
    pub(crate) placed: NodeId,
    /// The least that the diameter may be, and the most.
    #[pyo3(get)]
    pub(crate) checks: (NodeId, NodeId),
}

#[pymethods]
impl Threaded {
    fn __repr__(&self) -> String {
        format!("Threaded(body={})", self.body.__repr__())
    }
}

/// **How loose a thread is**: a length on the diameter, or the letter of a
/// standard, which refuses while no table lists clearances.
#[derive(FromPyObject)]
pub(crate) enum FitArg {
    /// A letter.
    Letter(String),
    /// A length.
    Length(super::expr::SlotArg),
}

impl FitArg {
    /// The clearance as a formula.
    pub(crate) fn formula(&self, py: Python<'_>) -> PyResult<d::Formula> {
        match self {
            Self::Letter(letter) => Err(pyo3::exceptions::PyValueError::new_err(format!(
                "no table of threads lists the clearance of the fit {letter:?}. Recourse: write \
                 the clearance on the diameter as a length, fit=0.05 * mm"
            ))),
            Self::Length(length) => length.formula(py, d::Dimension::Length),
        }
    }
}

/// Registers the module's classes.
pub(crate) fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<ThreadTable>()?;
    m.add_class::<ThreadSize>()?;
    m.add_class::<Threaded>()?;
    Ok(())
}
