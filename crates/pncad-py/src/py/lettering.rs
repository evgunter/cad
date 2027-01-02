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
        let text = match string {
            StringArg::Var(var) => read(var),
            StringArg::String(string) => d::TextDecl::from(string).into(),
        };
        // What is left out is the kernel's to say.
        let mut entry = d::TextEntry::new(text, height.formula(py, d::Dimension::Length)?);
        let pair =
            |[x, y]: [SlotArg; 2], dim| Ok::<_, PyErr>([x.formula(py, dim)?, y.formula(py, dim)?]);
        if let Some((x, y)) = at {
            entry.at = pair([x, y], d::Dimension::Length)?;
        }
        if let Some((x, y)) = along {
            entry.along = pair([x, y], d::Dimension::Scalar)?;
        }
        if let Some(font) = font {
            entry.font = match font {
                FontArg::Font(font) => font.0.into(),
                FontArg::Var(var) => read(var),
            };
        }
        if let Some((along, across)) = anchor {
            let unknown = |word: &str, known: &str| {
                pyo3::exceptions::PyValueError::new_err(format!(
                    "a text's anchor has no place \"{word}\": it is one of {known}"
                ))
            };
            entry.anchor = d::TextAnchor {
                along: match along.as_str() {
                    "start" => d::TextAlong::Start,
                    "middle" => d::TextAlong::Middle,
                    "end" => d::TextAlong::End,
                    word => return Err(unknown(word, "\"start\", \"middle\" and \"end\"")),
                },
                across: match across.as_str() {
                    "baseline" => d::TextAcross::Baseline,
                    "middle" => d::TextAcross::Middle,
                    "top" => d::TextAcross::Top,
                    word => return Err(unknown(word, "\"baseline\", \"middle\" and \"top\"")),
                },
            };
        }
        Ok(Self(entry))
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
