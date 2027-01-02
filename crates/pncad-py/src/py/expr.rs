//! The expression READ side: `Formula`, and the two typed refusals the
//! doors that make and read one raise.
//!
//! The document layer's fourth vocabulary, after nodes, names and
//! values. A recipe slot is not always a number — `width / 2.0 -
//! margin` is a perfectly ordinary thing for a slot to hold — and a
//! consumer showing that slot needs its VALUE, which it cannot obtain
//! without the evaluator. That is the whole of this module's reason:
//! the façade's own words for it are "a panel that shows a slot
//! before editing it needs this".
//!
//! # Two doors, and the receiver they hang off
//!
//! The curated free functions are `parse_formula`, `eval` and
//! `eval_count`, and all three take a per-document table — `parse_formula`
//! the declared DIMENSIONS, the two evaluators the bound VALUES. So
//! all three arrive in Python as `Doc` methods (`py/doc.rs`), the
//! shape `Evaluation.face_frame` already has and for its reason: the
//! answer is only meaningful against the document that supplies the
//! table, and threading the table in separately would let the two
//! drift. `VarEnv` itself therefore never crosses — it is built
//! inside the door from the document in hand, exactly as
//! `Evaluation` already builds one for `select_where`.
//!
//! # `Doc.eval` is not `evaluate(doc)`
//!
//! Two evaluations live in this library and they are not the same
//! verb. `evaluate(doc)` runs the RECIPE and answers geometry;
//! `Doc.eval(expr)` runs one expression's arithmetic and answers a
//! number. The Rust façade had the same collision and settled it by
//! module path (`editor_core::expr::eval`, because `editor_core::eval`
//! names the module too); here the receiver and the argument settle
//! it, and the names stay the kernel's own.
//!
//! # Dimensioned out, text in
//!
//! An expression knows its dimension, so [`super::doc::Doc::eval`]
//! answers `Length` for a length and `Angle` for an angle — the
//! crossing rule `py/place.rs` states and `py/readback.rs` follows,
//! not the raw kernel-unit `f64` the Rust `eval` returns. A `Count`
//! expression is exact and has its own door, `eval_count`; asking the
//! continuous one for a count is a typed refusal from the kernel
//! (`count_expr_in_continuous_eval`), never a silent promotion.
//!
//! Inward there are two doors, and they answer different questions.
//! `parse_formula` is the checking parser whose every reduction runs the
//! smart constructors, so it reaches the whole algebra — the
//! operators, the functions, the unit suffixes, the parameter
//! references — through a single call, with exactly the refusals the
//! constructors raise. The dozen individual builders are deliberately
//! not bound: they would be a second spelling of one grammar, and the
//! text is the spelling a panel already has in hand.
//!
//! The LITERAL constructors are the other door, and they are not a
//! second spelling of the parser: they are what an authoring caller
//! holding a `Length` has, where the parser wants a string it would
//! have to build. `Formula.literal` stores the canonical row for the
//! value's own dimension, `Formula.written_length` / `Formula.written_angle`
//! store the notation the author wrote, and `Formula.count` is the exact
//! integer a structural slot takes. They are the four kernel
//! constructors a Rust author reaches for, mirrored — and since every
//! dimensioned slot door takes a `Formula`, they are how a slot is
//! given a number at all. `Formula.length_in` and `Formula.angle_in` are
//! the kernel's sugar over the written pair, mirrored too: one call
//! at an authored number, and exactly the composition they spell.

use pyo3::prelude::*;
use pyo3::types::{PyAny, PyString};

use crate::errors::{ErrorClass, dimension_tag};
use crate::py::doc::VarName;
use crate::py::typed_err;
use crate::tags::{eval_error_tag, expr_dimension_error_tag, parse_error_tag};
use pncad::document as d;

/// One literal argument, as it crossed: the canonical `f64` and the
/// dimension the caller's own type says it is in.
///
/// A `Length`, an `Angle` or a bare `float`, and anything else is a
/// `TypeError` naming the three — the boundary refusal for an
/// argument that is not a quantity at all, rather than one whose
/// dimension is wrong.
fn quantity(obj: &Bound<'_, PyAny>) -> PyResult<(f64, d::Dimension)> {
    if let Ok(length) = obj.extract::<PyRef<'_, super::quantity::Length>>() {
        return Ok((length.0.meters(), d::Dimension::Length));
    }
    if let Ok(angle) = obj.extract::<PyRef<'_, super::quantity::Angle>>() {
        return Ok((angle.0.radians(), d::Dimension::Angle));
    }
    if let Ok(scalar) = obj.extract::<f64>() {
        return Ok((scalar, d::Dimension::Scalar));
    }
    Err(pyo3::exceptions::PyTypeError::new_err(
        "a literal is a Length, an Angle or a float — the value's own \
         type is the dimension it is written in",
    ))
}

/// A Python int as it crossed, or `None` for one wider than an `i128`:
/// the caller refuses that typed, so PyO3's `OverflowError` never
/// reaches Python. An argument that is not an int keeps its own error.
fn wide_int(part: &Bound<'_, PyAny>) -> PyResult<Option<i128>> {
    match part.extract::<i128>() {
        Ok(n) => Ok(Some(n)),
        Err(err) if err.is_instance_of::<pyo3::exceptions::PyOverflowError>(part.py()) => Ok(None),
        Err(err) => Err(err),
    }
}

/// Raise `LiteralError` for a value the expression layer refused,
/// carrying the refusal's stable tag and the offending number.
fn literal_err(py: Python<'_>, value: f64, err: &d::DimensionError) -> PyErr {
    let tag = expr_dimension_error_tag(err);
    let value_obj = match value.into_pyobject(py) {
        Ok(bound) => bound.unbind().into_any(),
        Err(failed) => return failed.into(),
    };
    typed_err(
        py,
        ErrorClass::Literal,
        format!("literal {value}: {err}"),
        &[
            ("kind", PyString::new(py, tag).unbind().into_any()),
            ("value", value_obj),
        ],
    )
}

/// Build a dimensioned literal expression, refusing at the boundary.
pub(crate) fn literal(py: Python<'_>, value: f64, dim: d::Dimension) -> PyResult<d::Formula> {
    d::Formula::literal(value, dim).map_err(|err| literal_err(py, value, &err))
}

/// **A dimension-checked expression** — the recipe's arithmetic, as a
/// value.
///
/// Built by `Doc.parse_formula` or by one of the four literal
/// constructors below (or `length_in` / `angle_in`, the composition
/// of two of them): the dimension checker runs at CONSTRUCTION, so
/// an ill-dimensioned tree does not exist to be handed around, and
/// every door runs those checks on the way in.
///
/// It is what every dimensioned slot takes — `Node.extrude(profile,
/// Formula.written_length(w))` — which is the Rust edit's own
/// authored type (`AuthoredNode`'s `Extrude { distance: Formula }`)
/// reaching Python unchanged, lowered to the stored [`Expr`] at the
/// edit door. A slot therefore takes a literal, a written literal or
/// a parsed tree with no second seat and no conversion.
///
/// Read it three ways. `dimension` says what it measures, and it is
/// the fact that decides which evaluator answers. `text` is the
/// source it reads back as — `unparse`, the text door outward, which
/// is what a panel showing a stored expression needs. `params` names
/// the document parameters it references, which is what tells a
/// consumer when a value it displayed has gone stale.
///
/// **It nests at most 128 levels** along its longest chain from the
/// root to a leaf; a constructor that would nest deeper refuses
/// `nested_too_deep`. The operators associate to the left, so a flat
/// chain of more than 128 terms refuses, and the same terms grouped
/// (`(a + b) + (c + d)`) nest less.
///
/// **No `__hash__`.** Equality is the kernel's own `PartialEq`, and
/// that is an IEEE comparison of the literals inside — so `0.0` and
/// `-0.0` are equal expressions while their bit patterns are not, and
/// there is no hash that respects the first without lying about the
/// second. `FreeVar` folds `-0.0` and hashes; an expression TREE has
/// no such cheap fold, so it stays unhashable rather than shipping a
/// hash that disagrees with `==` on a value a document can hold.
#[pyclass(frozen, module = "pncad", from_py_object)]
#[derive(Clone)]
pub(crate) struct Formula(pub(crate) d::Formula);

#[pymethods]
impl Formula {
    /// A continuous literal in the CANONICAL unit for its dimension
    /// — `Formula::literal`, and the door a slot takes a computed
    /// quantity through.
    ///
    /// `value` is a `Length`, an `Angle` or a bare `float`, and the
    /// argument's own type is the literal's dimension: there is no
    /// second fact to keep in step and no dimension to spell. What it
    /// stores is the canonical row — metres, radians, the
    /// dimensionless one — so `Formula.literal(25 * mm)` reads back
    /// `0.025 m`. A value written in a unit the document should
    /// remember is [`Self::written_length`]'s or
    /// [`Self::written_angle`]'s, not this door's.
    ///
    /// A `Count` is not reachable here and that is the kernel's rule,
    /// not a narrowing: a count is an exact integer, so it has its
    /// own door ([`Self::count`]).
    ///
    /// The refusal is `Formula::literal`'s OWN error type, matched — not
    /// predicted: the binding carries no pre-check of its own, so it
    /// cannot drift from what the kernel refuses. The exception
    /// carries `kind` (the stable tag) AND `value`, the offending
    /// number — the kernel error deliberately carries no float, but
    /// the boundary has it in hand.
    #[staticmethod]
    fn literal(py: Python<'_>, value: &Bound<'_, PyAny>) -> PyResult<Self> {
        let (canonical, dim) = quantity(value)?;
        Ok(Self(literal(py, canonical, dim)?))
    }

    /// A continuous literal from an AUTHORED length — the value and
    /// the notation it was written in, together
    /// (`Formula::written_length`).
    ///
    /// The door a recipe records `25 mm` through rather than the
    /// canonical `0.025 m`: the unit is presentation metadata, it
    /// round-trips through the file, and it is what a reader sees
    /// when the slot is shown. `WrittenLength.in_unit(25.0, mm)` is
    /// the value; there is no dimension to spell, because an authored
    /// length is a length.
    ///
    /// Refuses what [`Self::literal`] refuses and nothing more: a
    /// non-finite value. A unit that measures the wrong quantity
    /// cannot be written, so the mismatch has no door here.
    #[staticmethod]
    fn written_length(py: Python<'_>, written: &super::quantity::WrittenLength) -> PyResult<Self> {
        d::Formula::written_length(written.0)
            .map(Self)
            .map_err(|err| literal_err(py, written.0.meters(), &err))
    }

    /// A continuous literal from an AUTHORED angle —
    /// [`Self::written_length`]'s mirror, and everything that door
    /// says holds here with an `AngleUnit`.
    #[staticmethod]
    fn written_angle(py: Python<'_>, written: &super::quantity::WrittenAngle) -> PyResult<Self> {
        d::Formula::written_angle(written.0)
            .map(Self)
            .map_err(|err| literal_err(py, written.0.radians(), &err))
    }

    /// A length authored as `value` in `unit`, in ONE call — exactly
    /// `Formula.written_length(WrittenLength.in_unit(value, unit))`
    /// (`Formula::length_in`).
    ///
    /// Sugar over the two doors and nothing besides: the same stored
    /// notation, the same `LiteralError` for a non-finite value, no
    /// type of its own. It is what an authoring caller holding a
    /// number and a unit writes at every authored length;
    /// [`Self::written_length`] stays the door for a `WrittenLength`
    /// already in hand.
    #[staticmethod]
    fn length_in(py: Python<'_>, value: f64, unit: &super::quantity::LengthUnit) -> PyResult<Self> {
        d::Formula::length_in(value, unit.0)
            .map(Self)
            .map_err(|err| literal_err(py, value, &err))
    }

    /// An angle authored as `value` in `unit`, in one call —
    /// [`Self::length_in`]'s mirror, exactly
    /// `Formula.written_angle(WrittenAngle.in_unit(value, unit))`.
    #[staticmethod]
    fn angle_in(py: Python<'_>, value: f64, unit: &super::quantity::AngleUnit) -> PyResult<Self> {
        d::Formula::angle_in(value, unit.0)
            .map(Self)
            .map_err(|err| literal_err(py, value, &err))
    }

    /// A `Count` literal — an exact integer, and the door every
    /// structural slot takes its value through (`Formula::count`).
    ///
    /// Total: a count is an integer and every integer is a count, so
    /// there is nothing to refuse. It is a separate door from
    /// [`Self::literal`] for the reason spec D4 gives — a count is
    /// exact, and reaching it through a float would be the implicit
    /// promotion the kernel refuses.
    #[staticmethod]
    fn count(value: i64) -> Self {
        Self(d::Formula::count(value))
    }

    /// The exact rational constant `num / den` (`Formula::ratio`):
    /// inside a formula a constant, at a slot's root a written
    /// dimensionless value. `LiteralError` with `kind`
    /// `"constant_out_of_range"` for a denominator that is not
    /// positive, or where the reduced numerator or denominator exceeds
    /// 2^53 — any Python int, however wide; its `value` is the
    /// quotient, or the numerator where there is none.
    #[staticmethod]
    fn ratio(py: Python<'_>, num: &Bound<'_, PyAny>, den: &Bound<'_, PyAny>) -> PyResult<Self> {
        let (n, q) = (wide_int(num)?, wide_int(den)?);
        let out = || d::DimensionError::ConstantOutOfRange {
            text: format!("{num}/{den}"),
        };
        #[allow(clippy::cast_precision_loss)]
        let value = match (n, q) {
            (Some(n), Some(q)) if q > 0 => n as f64 / q as f64,
            (Some(n), _) => n as f64,
            (None, _) => num.extract::<f64>().unwrap_or(0.0),
        };
        let reduced = match (n, q) {
            (Some(n), Some(q)) if q > 0 => {
                let (mut a, mut b) = (n.unsigned_abs(), q.unsigned_abs());
                while b != 0 {
                    (a, b) = (b, a % b);
                }
                let g = a.max(1);
                let (n, q) = (n / g.cast_signed(), q / g.cast_signed());
                i64::try_from(n).ok().zip(u64::try_from(q).ok())
            }
            _ => None,
        };
        let refused = |err: d::DimensionError| literal_err(py, value, &err);
        let (n, q) = reduced.ok_or_else(|| refused(out()))?;
        d::Formula::ratio(n, q).map(Self).map_err(refused)
    }

    /// One full rotation, the exact angle constant (`Formula::turn`): a
    /// right angle is a quarter of it.
    #[staticmethod]
    fn turn() -> Self {
        Self(d::Formula::turn())
    }

    /// The exact angle `turn / den` (`Formula::turn_over`): a right
    /// angle is `Formula.turn_over(4)`. `LiteralError` (`kind`
    /// `"constant_out_of_range"`) for a denominator that is not positive
    /// or is past 2^53 — any Python int, however wide; its `value` is
    /// the denominator, or zero for one no float holds.
    #[staticmethod]
    fn turn_over(py: Python<'_>, den: &Bound<'_, PyAny>) -> PyResult<Self> {
        let wide = wide_int(den)?;
        let refused =
            |err: d::DimensionError| literal_err(py, den.extract::<f64>().unwrap_or(0.0), &err);
        let den = wide.and_then(|n| u64::try_from(n).ok()).ok_or_else(|| {
            refused(d::DimensionError::ConstantOutOfRange {
                text: format!("turn/{den}"),
            })
        })?;
        d::Formula::turn_over(den).map(Self).map_err(refused)
    }

    /// The constant zero at `dimension` (`"length"`, `"angle"`,
    /// `"scalar"` or `"count"`): the one constant of every dimension, a
    /// lone `0` that writes no value (VR6), where `0 * mm` is a written
    /// length.
    #[staticmethod]
    fn zero(dimension: &str) -> PyResult<Self> {
        [
            d::Dimension::Length,
            d::Dimension::Angle,
            d::Dimension::Scalar,
            d::Dimension::Count,
        ]
        .into_iter()
        .find(|&dim| crate::errors::dimension_tag(dim) == dimension)
        .map(|dim| Self(d::Formula::zero(dim)))
        .ok_or_else(|| {
            pyo3::exceptions::PyValueError::new_err(format!(
                "not a dimension: {dimension:?} — one of \"length\", \"angle\", \"scalar\" or \"count\""
            ))
        })
    }

    /// What this expression measures: `"length"`, `"angle"`,
    /// `"count"` or `"scalar"`.
    ///
    /// Correct by construction — the checker computed it as the tree
    /// was built — and the fact a caller branches on to choose
    /// between `Doc.eval` and `Doc.eval_count`.
    #[getter]
    fn dimension(&self) -> &'static str {
        dimension_tag(self.0.dim())
    }

    /// The source text this expression reads back as (`unparse`).
    ///
    /// The text door OUTWARD: what a panel shows in an edit box, and
    /// what `Doc.parse_formula` reads back to an equal expression. It is
    /// a RENDERING, not the caller's original string — whitespace and
    /// redundant parentheses are the parser's to normalise. A name is
    /// written as authored; a reader of a variable by id has no name
    /// here and writes its full id, `#<ordinal>:<16 hex>`, which the parser does
    /// not read.
    #[getter]
    fn text(&self) -> String {
        d::unparse(&self.0, &|_| None)
    }

    /// The number a BARE literal carries, in canonical kernel units
    /// (metres, radians), or `None` for anything else.
    ///
    /// Deliberately narrow, and deliberately not a shortcut around
    /// the evaluator: it answers for `25 mm` and not for `width /
    /// 2.0`, which is exactly the case that made the evaluator's
    /// absence bite. A count literal answers `None` here — a count is
    /// an exact integer, and handing it back as an `f64` would be the
    /// implicit promotion spec D4 refuses.
    #[getter]
    fn literal_value(&self) -> Option<f64> {
        self.0.literal_value()
    }

    /// The variable names this expression reads, in sorted order and
    /// without repeats.
    ///
    /// What tells a consumer WHEN to re-evaluate: a displayed value
    /// is stale exactly when one of these parameters moves. Sorted
    /// and deduplicated rather than given in tree order, because the
    /// question is which names are involved and not how many times
    /// each is written.
    #[getter]
    fn params(&self) -> Vec<VarName> {
        let mut refs = Vec::new();
        self.0.named_reads(&mut refs);
        let mut names: Vec<_> = refs.into_iter().map(|(name, _)| name).collect();
        names.sort();
        names.dedup();
        names.into_iter().map(VarName).collect()
    }

    fn __repr__(&self) -> String {
        format!("Formula({:?}, {})", self.text(), self.dimension())
    }

    /// The kernel's own `PartialEq`: same tree, and IEEE-equal
    /// literals inside it. NOT `bit_eq`, which is the persistence
    /// layer's replay-identity comparison and a different question.
    fn __eq__(&self, other: &Self) -> bool {
        self.0 == other.0
    }
}

/// **What a slot takes** (VARIABLES-DESIGN VR9; INTENT-LITERALS Q9): a
/// variable the document holds, read by every slot handed it — which
/// is how two slots share one; a [`Formula`]; or a value, written
/// (`WrittenLength`, `WrittenAngle`, which keep their unit) or bare (a
/// `Length` or an `Angle` in the canonical unit, a `float` as a
/// dimensionless number, an `int` as a count, or as a number at a slot
/// that reads one). A value or a formula
/// mints the slot's own anonymous variable at the edit door; a `Var`
/// is the variable itself.
#[derive(FromPyObject)]
pub(crate) enum SlotArg {
    /// A variable the document holds.
    Var(super::doc::Var),
    /// A formula.
    Formula(Formula),
    /// A length and the unit it was written in.
    WrittenLength(super::quantity::WrittenLength),
    /// An angle and the unit it was written in.
    WrittenAngle(super::quantity::WrittenAngle),
    /// A length, canonical.
    Length(super::quantity::Length),
    /// An angle, canonical.
    Angle(super::quantity::Angle),
    /// A truth value, which is no number: it stays the count its `int`
    /// is. Before `Count`: a Python `bool` is also an `int`.
    Truth(Truth),
    /// A count. Before `Scalar`: a Python `int` is also a `float`.
    Count(i64),
    /// An `int` wider than a count holds.
    Wide(Wide),
    /// A dimensionless number.
    Scalar(f64),
}

/// A Python `bool`, and nothing else.
pub(crate) struct Truth(bool);

impl<'a, 'py> FromPyObject<'a, 'py> for Truth {
    type Error = PyErr;

    fn extract(obj: Borrowed<'a, 'py, PyAny>) -> PyResult<Self> {
        Ok(Self(obj.cast::<pyo3::types::PyBool>()?.is_true()))
    }
}

/// A Python `int` that no count holds: the float nearest it, and its text
/// where that float is another number.
pub(crate) struct Wide {
    nearest: f64,
    inexact: Option<String>,
}

impl<'a, 'py> FromPyObject<'a, 'py> for Wide {
    type Error = PyErr;

    fn extract(obj: Borrowed<'a, 'py, PyAny>) -> PyResult<Self> {
        let written = obj.cast::<pyo3::types::PyInt>()?;
        // An int past every float has none near it.
        let nearest = written.extract::<f64>().unwrap_or(f64::INFINITY);
        let exact = nearest.is_finite() && PyAnyMethods::eq(&**written, nearest)?;
        Ok(Self {
            nearest,
            inexact: (!exact).then(|| written.to_string()),
        })
    }
}

/// `LiteralError` for the whole number `written`, which no float is
/// exactly; `nearest` is the one closest to it.
fn inexact_err(py: Python<'_>, written: &str, nearest: f64) -> PyErr {
    let value = match nearest.into_pyobject(py) {
        Ok(bound) => bound.unbind().into_any(),
        Err(failed) => return failed.into(),
    };
    typed_err(
        py,
        ErrorClass::Literal,
        format!(
            "the whole number {written} is too large to hold exactly: a number is a float, \
             which counts whole numbers one by one up to 2^53. Recourse: write a float"
        ),
        &[
            (
                "kind",
                PyString::new(py, "constant_out_of_range")
                    .unbind()
                    .into_any(),
            ),
            ("value", value),
        ],
    )
}

impl SlotArg {
    /// The formula this argument is, at a slot that reads `dim`: a
    /// variable is read at the slot's own dimension (the edit door
    /// refuses one whose kind is another), a value is the literal of
    /// its own dimension.
    pub(crate) fn formula(&self, py: Python<'_>, dim: d::Dimension) -> PyResult<d::Formula> {
        match self {
            Self::Var(var) => Ok(d::Formula::var(var.0, dim)),
            Self::Formula(formula) => Ok(formula.0.clone()),
            Self::WrittenLength(w) => {
                d::Formula::written_length(w.0).map_err(|err| literal_err(py, w.0.meters(), &err))
            }
            Self::WrittenAngle(w) => {
                d::Formula::written_angle(w.0).map_err(|err| literal_err(py, w.0.radians(), &err))
            }
            Self::Length(l) => literal(py, l.0.meters(), d::Dimension::Length),
            Self::Angle(a) => literal(py, a.0.radians(), d::Dimension::Angle),
            // A whole number at a slot that reads a number is that number
            // (`turns=5`), as the stub's `float` says.
            #[allow(clippy::cast_precision_loss)]
            Self::Count(n) if dim == d::Dimension::Scalar => {
                let number = *n as f64;
                // Compared where neither saturates.
                #[allow(clippy::cast_possible_truncation)]
                if number as i128 == i128::from(*n) {
                    literal(py, number, d::Dimension::Scalar)
                } else {
                    Err(inexact_err(py, &n.to_string(), number))
                }
            }
            Self::Truth(truth) => Ok(d::Formula::count(i64::from(truth.0))),
            Self::Wide(Wide {
                nearest,
                inexact: Some(written),
            }) => Err(inexact_err(py, written, *nearest)),
            Self::Wide(wide) => literal(py, wide.nearest, d::Dimension::Scalar),
            Self::Count(n) => Ok(d::Formula::count(*n)),
            Self::Scalar(x) => literal(py, *x, d::Dimension::Scalar),
        }
    }
    /// The dimension a value or a formula carries of itself, for an
    /// expression offered where no dimension is fixed (an operand,
    /// whose refusal names it). A variable has none of its own and
    /// `DocEdit.set_param` writes one there as a read; asked anyway, it
    /// answers a length.
    pub(crate) fn own_dimension(&self) -> d::Dimension {
        match self {
            Self::Formula(formula) => formula.0.dim(),
            Self::WrittenAngle(_) | Self::Angle(_) => d::Dimension::Angle,
            Self::Count(_) | Self::Truth(_) => d::Dimension::Count,
            Self::Scalar(_) | Self::Wide(_) => d::Dimension::Scalar,
            Self::Var(_) | Self::WrittenLength(_) | Self::Length(_) => d::Dimension::Length,
        }
    }
}

/// **A stored expression** — what a document holds once the edit door
/// has lowered a [`Formula`]: every variable it reads, read by id.
///
/// Read-only: a document hands one back (`Doc.definition`), and a
/// caller reads it — what it measures, the text it reads back as, the
/// number a bare literal carries — or writes it into another formula
/// through its text. `Doc.unparse` reads one; nothing else takes one,
/// for an edit carries a `Formula`.
///
/// **No `__hash__`**, for [`Formula`]'s reason.
#[pyclass(frozen, module = "pncad", from_py_object)]
#[derive(Clone)]
pub(crate) struct Expr(pub(crate) d::Expr);

/// The one door that reads either form: `Doc.unparse`.
#[derive(FromPyObject)]
pub(crate) enum EitherForm {
    Formula(Formula),
    Expr(Expr),
}

#[pymethods]
impl Expr {
    /// What this expression measures: `"length"`, `"angle"`,
    /// `"count"` or `"scalar"`.
    #[getter]
    fn dimension(&self) -> &'static str {
        dimension_tag(self.0.dim())
    }

    /// The source text this expression reads back as (`unparse`), a
    /// variable written as its full id, `#<ordinal>:<16 hex>`; `Doc.unparse`
    /// writes the names a document holds.
    #[getter]
    fn text(&self) -> String {
        d::unparse(&self.0, &|_| None)
    }

    fn __repr__(&self) -> String {
        format!("Expr({:?}, {})", self.text(), self.dimension())
    }

    /// The kernel's own `PartialEq`, as [`Formula`]'s.
    fn __eq__(&self, other: &Self) -> bool {
        self.0 == other.0
    }
}

/// Raise `EvalError` for a name a formula reads that the document's
/// lowering does not answer ([`d::NameFault`]): a name no variable
/// holds, or one a variable holds at another kind. The word is
/// [`crate::tags::name_fault_tag`]'s, the one map: `unlowered_name`
/// is the edit door's lowering refusal, which no kernel `EvalError`
/// spells, and `var_kind_mismatch` the word the evaluator's own arm
/// speaks for the same fact. It rides `EvalError` because the doors
/// that raise it (`Doc.eval`, `Doc.eval_count`,
/// `GeomPred.plane_distance`) are the evaluation surface's, with
/// `name` the name as written and, for a kind, `expected` the dimension
/// it is read at and `found` the one its variable holds.
pub(crate) fn name_fault_err(py: Python<'_>, fault: &d::NameFault) -> PyErr {
    let none = || py.None();
    let text = |s: &str| PyString::new(py, s).unbind().into_any();
    let (expected, found, message) = match fault.why {
        d::Unlowered::Unheld => (
            none(),
            none(),
            format!(
                "the name {} reads no variable — no variable holds it at the dimension it is \
                 read at; declare it, or read a declared variable",
                fault.name
            ),
        ),
        d::Unlowered::Kind { declared, .. } => (
            text(crate::errors::var_kind_tag(fault.read)),
            text(crate::errors::var_kind_tag(declared)),
            fault.to_string(),
        ),
    };
    let fields = [
        ("variant", text(crate::tags::name_fault_tag(fault))),
        ("name", text(fault.name.as_str())),
        ("expected", expected),
        ("found", found),
        ("count", none()),
    ];
    typed_err(py, ErrorClass::Eval, message, &fields)
}

/// Raise the refusal of a formula that does not lower against a
/// document: a name, as [`name_fault_err`] raises it, or a fresh-table
/// read, which only an edit's own table resolves (a formula Python
/// builds holds none).
pub(crate) fn lower_fault_err(py: Python<'_>, fault: &d::LowerFault) -> PyErr {
    match fault {
        d::LowerFault::Name(fault) => name_fault_err(py, fault),
        d::LowerFault::Fresh(fault) => {
            let none = || py.None();
            let text = |s: &str| PyString::new(py, s).unbind().into_any();
            let fields = [
                ("variant", text(crate::tags::fresh_fault_tag(fault))),
                ("name", none()),
                ("expected", text(crate::errors::var_kind_tag(fault.read))),
                (
                    "found",
                    fault
                        .held
                        .map_or_else(none, |held| text(crate::errors::var_kind_tag(held))),
                ),
                ("count", none()),
            ];
            typed_err(py, ErrorClass::Eval, fault.to_string(), &fields)
        }
        d::LowerFault::Quantity { dim } => {
            let none = || py.None();
            let text = |s: &str| PyString::new(py, s).unbind().into_any();
            let fields = [
                ("variant", text(crate::tags::lower_fault_tag(fault))),
                ("name", none()),
                ("expected", text(dimension_tag(*dim))),
                ("found", none()),
                ("count", none()),
            ];
            typed_err(py, ErrorClass::Eval, fault.to_string(), &fields)
        }
    }
}

/// Raise `ParseError` carrying the refusal's stable tag, its byte
/// offset, and the arm's payload.
///
/// The message is the parser's own `Display` — which for a parser IS
/// the recourse, since it states the position and what the grammar
/// wanted — and the machine payload is `variant` plus the fields,
/// each present on every arm and `None` where that arm does not carry
/// it. `pos` is on every arm and so is never `None`.
///
/// The two numeric fields of `WrongArity` are `arity` and `given`
/// rather than the kernel's `expected`/`found`: those two names are
/// already taken here by the grammar's own STRINGS, and one attribute
/// that is sometimes a word and sometimes a number is a payload a
/// caller cannot branch on. `given` is deliberately not spelled
/// `args`, which is unusable — see [`crate::py::typed_err`].
pub(crate) fn parse_err(py: Python<'_>, err: &d::ParseError) -> PyErr {
    use d::ParseError as P;

    let none = || py.None();
    let text = |s: &str| PyString::new(py, s).unbind().into_any();
    // `usize`'s conversion into Python is INFALLIBLE (its error type
    // is `Infallible`), so this match is total and degrades nowhere.
    let int = |n: usize| -> Py<PyAny> {
        match n.into_pyobject(py) {
            Ok(value) => value.into_any().unbind(),
        }
    };

    // Every field on every arm, `None` where the arm does not carry
    // it: the `ReadbackError` shape, so `getattr` never raises and a
    // caller reads the payload without first branching on `variant`.
    // The tuple is positional and the match is exhaustive, so an arm
    // added kernel-side arrives here as a compile error rather than
    // as a silently unprojected payload.
    let (pos, char_, expected, found, wanted_text, symbol, name, arity, given, kind) = match err {
        P::UnexpectedChar { pos, ch } => (
            *pos,
            text(&ch.to_string()),
            none(),
            none(),
            none(),
            none(),
            none(),
            none(),
            none(),
            none(),
        ),
        P::UnexpectedEnd { pos, expected } => (
            *pos,
            none(),
            text(expected),
            none(),
            none(),
            none(),
            none(),
            none(),
            none(),
            none(),
        ),
        P::UnexpectedToken {
            pos,
            found,
            expected,
        } => (
            *pos,
            none(),
            text(expected),
            text(found),
            none(),
            none(),
            none(),
            none(),
            none(),
            none(),
        ),
        P::TrailingInput { pos, found } => (
            *pos,
            none(),
            none(),
            text(found),
            none(),
            none(),
            none(),
            none(),
            none(),
            none(),
        ),
        P::MalformedNumber { pos, text: t }
        | P::IntegerOverflow { pos, text: t }
        | P::RatioPartNotInteger { pos, text: t } => (
            *pos,
            none(),
            none(),
            none(),
            text(t),
            none(),
            none(),
            none(),
            none(),
            none(),
        ),
        P::UnknownUnit { pos, symbol } => (
            *pos,
            none(),
            none(),
            none(),
            none(),
            text(symbol),
            none(),
            none(),
            none(),
            none(),
        ),
        P::NoNumber { pos, name, kind: _ } => (
            *pos,
            none(),
            none(),
            none(),
            none(),
            none(),
            text(name.as_str()),
            none(),
            none(),
            none(),
        ),
        P::UnknownFunction { pos, name }
        | P::UnknownParam { pos, name }
        | P::UnknownSizeLength { pos, word: name } => (
            *pos,
            none(),
            none(),
            none(),
            none(),
            none(),
            text(name),
            none(),
            none(),
            none(),
        ),
        P::WrongArity {
            pos,
            name,
            expected,
            found,
        } => (
            *pos,
            none(),
            none(),
            none(),
            none(),
            none(),
            text(name),
            int(*expected),
            int(*found),
            none(),
        ),
        P::Dimension { pos, error } => (
            *pos,
            none(),
            none(),
            none(),
            none(),
            none(),
            none(),
            none(),
            none(),
            text(expr_dimension_error_tag(error)),
        ),
    };
    let fields = [
        ("variant", text(parse_error_tag(err))),
        ("pos", int(pos)),
        ("char", char_),
        ("expected", expected),
        ("found", found),
        ("text", wanted_text),
        ("symbol", symbol),
        ("name", name),
        ("arity", arity),
        ("given", given),
        ("kind", kind),
    ];
    typed_err(py, ErrorClass::Parse, err.to_string(), &fields)
}

/// Raise `EvalError` carrying the refusal's stable tag and the arm's
/// payload.
///
/// The message is the evaluator's own `Display` and the machine
/// payload is `variant` plus the fields, on the shape [`parse_err`]
/// uses. The dimension fields cross as the tag strings
/// `crate::errors::dimension_tag` names, which is the spelling
/// `Formula.dimension` and `Measurement.dimension` already answer in —
/// the kernel's `Dimension` type itself does not cross, by the
/// census's own reading of it.
///
/// `doc` names the variables an id-keyed arm carries; with none, or for
/// a variable it holds no name for, the arm carries the full id.
pub(crate) fn eval_err(
    py: Python<'_>,
    err: &d::EvalError,
    doc: Option<&pncad::document::ProfileDoc>,
) -> PyErr {
    use d::EvalError as E;
    let sentence = doc.map_or_else(
        || err.to_string(),
        |doc| d::Said(err, d::Speaker::of(doc)).sentence().to_string(),
    );
    let var_text = |var: &d::VarId| {
        doc.and_then(|doc| doc.var_name(*var))
            .map_or_else(|| var.full().to_string(), |name| name.as_str().to_owned())
    };

    let none = || py.None();
    let text = |s: &str| PyString::new(py, s).unbind().into_any();
    let dim = |d: d::Dimension| text(dimension_tag(d));
    // `i64`'s conversion is infallible for the same reason `usize`'s
    // is in `parse_err`.
    let int = |n: i64| -> Py<PyAny> {
        match n.into_pyobject(py) {
            Ok(value) => value.into_any().unbind(),
        }
    };

    // A size's refusal is what refuses whatever reads it, through however
    // many definitions: the variant is its own, and the sentence names the
    // definitions between.
    let mut cause = err;
    while let E::DefinitionRefused { source, .. } = cause {
        cause = source;
    }
    let err = match cause {
        E::NoThread(_) | E::ThreadLengthNotPositive { .. } => cause,
        _ => err,
    };

    let (name, expected, found, count) = match err {
        // A leaf only the edit door resolves: the lowering's own words.
        E::Unlowered(fault) => return lower_fault_err(py, fault),
        // The defined variable read; its definition's own refusal is
        // the sentence's.
        E::UnresolvedVar { var }
        | E::OutputRead { var }
        | E::DefinitionRefused { var, .. }
        | E::LooseNumber { var }
        | E::ThreadLengthNotPositive { size: var, .. }
        | E::IndexOutsideMember { var } => (text(&var_text(var)), none(), none(), none()),
        E::NoThread(missing) => (text(missing.name.as_str()), none(), none(), none()),
        E::VarKindMismatch { var, bound, read } => {
            (text(&var_text(var)), dim(*read), dim(*bound), none())
        }
        E::ContinuousExprInCountEval { found } => (none(), none(), dim(*found), none()),
        E::CountToScalarOutOfRange(value) | E::ModByNonPositive(value) => {
            (none(), none(), none(), int(*value))
        }
        E::CountExprInContinuousEval | E::CountOverflow | E::NonFiniteResult => {
            (none(), none(), none(), none())
        }
    };
    let fields = [
        ("variant", text(eval_error_tag(err))),
        ("name", name),
        ("expected", expected),
        ("found", found),
        ("count", count),
    ];
    typed_err(py, ErrorClass::Eval, sentence, &fields)
}

/// Register the expression vocabulary on the module.
pub(crate) fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<Formula>()?;
    m.add_class::<Expr>()?;
    Ok(())
}
