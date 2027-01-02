//! **Text in a profile**: a font, and a string drawn in one among a
//! profile's other loops (`pncad::document::TextEntry`).

use pncad::document as d;
use pyo3::prelude::*;

use super::doc::{VarArg, VarName};
use super::expr::SlotArg;

/// A font that a document holds: the font file, and the version of the
/// reader that draws with it.
#[pyclass(frozen, module = "pncad", from_py_object)]
#[derive(Clone)]
pub(crate) struct Font(pub(crate) d::Font);

#[pymethods]
impl Font {
    /// The font of straight lines that ships with the program.
    #[staticmethod]
    fn straight() -> Self {
        Self(d::Font::straight())
    }

    fn __eq__(&self, other: &Self) -> bool {
        self.0 == other.0
    }

    fn __repr__(&self) -> String {
        if self.0 == d::Font::straight() {
            "Font.straight()".to_owned()
        } else {
            format!("Font({})", self.0.file.hash())
        }
    }
}

/// The minted id of a character of a text.
#[pyclass(frozen, module = "pncad", from_py_object)]
#[derive(Clone, Copy)]
pub(crate) struct CharId(pub(crate) d::CharId);

#[pymethods]
impl CharId {
    fn __repr__(&self) -> String {
        format!("CharId({})", self.0.0)
    }

    fn __eq__(&self, other: &Self) -> bool {
        self.0 == other.0
    }

    fn __hash__(&self) -> u64 {
        self.0.0.digest()
    }
}

/// The string of a text: written in place, or read from a variable.
#[derive(FromPyObject)]
enum StringArg {
    /// A variable, by identity or by name.
    Var(VarArg),
    /// The string itself.
    String(String),
}

/// The font of a text: in place, or read from a variable.
#[derive(FromPyObject)]
enum FontArg {
    /// The font itself.
    Font(Font),
    /// A variable, by identity or by name.
    Var(VarArg),
}

fn read(var: VarArg) -> d::Operand {
    match var {
        VarArg::Id(var) => d::Operand::Var(var.0),
        VarArg::Name(VarName(name)) => d::Operand::Name(name),
    }
}

/// A line of text among a profile's loops.
#[pyclass(frozen, module = "pncad", from_py_object)]
#[derive(Clone)]
pub(crate) struct Text(d::TextEntry<d::Formula>);

impl Text {
    /// The entry of the profile's list of loops.
    pub(crate) fn entry(&self) -> d::LoopEntry<d::Formula> {
        d::LoopEntry::Text(self.0.clone())
    }
}

#[pymethods]
impl Text {
    #[new]
    #[pyo3(signature = (string, *, height, at=None, along=None, anchor=None, font=None))]
    fn new(
        py: Python<'_>,
        string: StringArg,
        height: SlotArg,
        at: Option<(SlotArg, SlotArg)>,
        along: Option<(SlotArg, SlotArg)>,
        anchor: Option<(String, String)>,
        font: Option<FontArg>,
    ) -> PyResult<Self> {
        let pair = |pair: Option<(SlotArg, SlotArg)>, dim, left_out: [f64; 2]| match pair {
            Some((x, y)) => Ok([x.formula(py, dim)?, y.formula(py, dim)?]),
            None => {
                let [x, y] = left_out.map(|v| d::Formula::literal(v, dim));
                let refused = |_| {
                    pyo3::exceptions::PyValueError::new_err("a default of a text is no literal")
                };
                Ok::<_, PyErr>([x.map_err(refused)?, y.map_err(refused)?])
            }
        };
        let unknown = |word: &str, known: &str| {
            pyo3::exceptions::PyValueError::new_err(format!(
                "a text's anchor has no place \"{word}\": it is one of {known}"
            ))
        };
        let (on_line, across) = match &anchor {
            Some((on_line, across)) => (on_line.as_str(), across.as_str()),
            None => ("start", "baseline"),
        };
        let anchor = d::TextAnchor {
            along: match on_line {
                "start" => d::TextAlong::Start,
                "middle" => d::TextAlong::Middle,
                "end" => d::TextAlong::End,
                word => return Err(unknown(word, "\"start\", \"middle\" and \"end\"")),
            },
            across: match across {
                "baseline" => d::TextAcross::Baseline,
                "middle" => d::TextAcross::Middle,
                "top" => d::TextAcross::Top,
                word => return Err(unknown(word, "\"baseline\", \"middle\" and \"top\"")),
            },
        };
        Ok(Self(d::TextEntry {
            text: match string {
                StringArg::Var(var) => read(var),
                StringArg::String(string) => d::Operand::Text(string.into()),
            },
            font: match font {
                Some(FontArg::Font(font)) => d::Operand::Font(font.0),
                Some(FontArg::Var(var)) => read(var),
                None => d::Operand::Font(d::Font::straight()),
            },
            height: height.formula(py, d::Dimension::Length)?,
            at: pair(at, d::Dimension::Length, [0.0, 0.0])?,
            along: pair(along, d::Dimension::Scalar, [1.0, 0.0])?,
            anchor,
        }))
    }

    fn __repr__(&self) -> String {
        format!("Text({})", self.0.text)
    }
}

pub(crate) fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<Font>()?;
    m.add_class::<CharId>()?;
    m.add_class::<Text>()?;
    Ok(())
}
