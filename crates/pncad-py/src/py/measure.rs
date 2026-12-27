//! **Authoring a measurement** (ERROR-DESIGN E3/E10, CONTACT-DESIGN
//! C5): the vocabulary a `Node.measure`, a `Node.assertion` and a
//! `Node.clearance` are built from.
//!
//! The READING half ships in `py/value.rs` — `Value.measure` answers a
//! `Measurement`, `Evaluation.reading` a measured value no node holds,
//! and `Value.assertion` a `Verdict`. This module is the other
//! direction: what a Python caller WRITES so that there is a value and
//! a verdict to read.
//!
//! # One measure, one primitive; arithmetic is a formula
//!
//! A [`MeasurePrimitive`] is one closed-form measurement of two
//! references, or the count of one body's solids, and `Node.measure` is
//! the node holding it; its value is
//! the node's output (`Doc.output`). Arithmetic over measured values is
//! an ordinary `Formula` over those outputs, which an assertion reads
//! or a definition names: there is no second arithmetic language.
//!
//! # The references cross as pairs, or as poses
//!
//! Each reference to a cell is a kernel `SitedRef` — a `StableName` and
//! the node its carrier is READ AT — and it crosses as the `(NodeId,
//! str)` pair `Mate` already takes each of its two face sides as, or as
//! `(Var, str)` where the node has several outputs. The
//! type itself never crosses: a name is opaque text by the ordinal-28
//! contract, and a read site is a node id, so a class wrapping the two
//! would add ceremony and no reach. A `distance` or a `gap` reference
//! may instead be a pose (D10 `[assertions.quiet]`): a `PoseDef` read
//! off a cell, or a pose `Var`, such as a split's tool.
//!
//! **The read site is what makes a measure report PLACED geometry.**
//! Selecting a face from a transform's own selection door and
//! measuring it gives the moved number; naming the minting node gives
//! the authored one. Both are legal and they are different questions.
//!
//! # A clearance is a requirement, not a measure
//!
//! The minimum distance between two bodies is never a value: it is
//! stated as a requirement, `Node.clearance`, whose verdict comes from
//! the certified sweep at its bounds. Its seats are the same `(NodeId,
//! str)` pairs a cell reference here takes.

use pyo3::prelude::*;

use crate::errors::dimension_tag;
use pncad::document as d;

use super::doc::NodeId;

/// **Which measurement a measure computes**, and of which references.
///
/// Five verbs. `distance` and `angle` are the two geometric readings,
/// `gap` is C5's SIGNED mating gap, `diameter` is how wide one round face
/// or edge is, and `solids` counts a body's solids.
///
/// The shape is `StationMove`'s: a frozen value class of static
/// constructors, one per kernel arm, spelled in snake case. Each
/// reference is a `(node, name)` pair: the entity's stable name, and the
/// node its carrier is READ AT, or its output where it has several
/// (`Doc.output`). A text that is not a name
/// refuses here with `ValueError`.
#[pyclass(frozen, module = "pncad", from_py_object)]
#[derive(Clone)]
pub(crate) struct MeasurePrimitive {
    /// The primitive, each reference the operand it is read as.
    pub(crate) inner: d::MeasurePrimitive<d::Operand>,
    /// The references as they were passed, in argument order.
    refs: Refs,
}

/// A primitive's references as they were passed: two cells or poses, the
/// one body a count reads, or the one cell a diameter does.
#[derive(Clone)]
enum Refs {
    Two([MeasureRef; 2]),
    Body(super::doc::SelectAt),
    Cell(MeasureRef),
}

/// **Where a cell is read**: a node at its one output, a variable (one of
/// several outputs, by `Doc.output`), or one member of a family read by
/// index (`xs[i]`), whose cells are named by the member's own names.
pub(crate) type CellAt = super::doc::SelectAt;

/// A `(node, name)` pair, `(output, name)` or `(xs[i], name)`, as the
/// operand a seat reads: the one-name selection of the body, or of the member.
pub(crate) fn sited((at, name): (CellAt, String)) -> PyResult<d::Operand> {
    let name = super::doc::name_from_text(&name)?;
    Ok(match at {
        CellAt::Plain(at) => d::Operand::select(at.read(), vec![name]),
        CellAt::Member(read) => d::Operand::select(read.body(), vec![name]),
    })
}

/// **One reference of a measure**: a `(node, name)` pair naming a cell
/// (`(output, name)` where the node has several outputs),
/// or, for a `distance` or a `gap`, a pose: one defined where it is read
/// (`PoseDef`, such as `PoseDef.axis(...)` off a face), or a pose `Var`.
#[derive(FromPyObject, Clone)]
pub(crate) enum MeasureRef {
    /// A cell, by the node or the member it is read at and its name
    /// there.
    Cell((CellAt, String)),
    /// A pose defined at the seat.
    Pose(super::pose::PoseDef),
    /// A variable, read as itself.
    Var(super::doc::Var),
}

impl MeasureRef {
    /// The operand the kernel reads.
    fn operand(&self) -> PyResult<d::Operand> {
        Ok(match self {
            Self::Cell(pair) => sited(pair.clone())?,
            Self::Pose(pose) => pose.inner.clone(),
            Self::Var(var) => d::Operand::Var(var.0),
        })
    }

    /// The reference as it was passed.
    fn object(&self, py: Python<'_>) -> PyResult<Py<PyAny>> {
        Ok(match self {
            Self::Cell((at, name)) => (body_object(py, at)?, name.clone())
                .into_pyobject(py)?
                .into_any()
                .unbind(),
            Self::Pose(pose) => Py::new(py, pose.clone())?.into_any(),
            Self::Var(var) => Py::new(py, *var)?.into_any(),
        })
    }
}

impl MeasurePrimitive {
    /// The primitive `make` builds over `a` and `b`.
    fn of(
        a: MeasureRef,
        b: MeasureRef,
        make: fn(d::Operand, d::Operand) -> d::MeasurePrimitive<d::Operand>,
    ) -> PyResult<Self> {
        Ok(Self {
            inner: make(a.operand()?, b.operand()?),
            refs: Refs::Two([a, b]),
        })
    }
}

#[pymethods]
impl MeasurePrimitive {
    /// The distance between two referenced entities — a `Length`.
    ///
    /// The v1 carrier scope is the kernel's: a pair of carriers the
    /// closed form has no arm for refuses at `evaluate`
    /// (`measure_unsupported`), naming the pair, and never guesses.
    ///
    /// A reference may be a pose instead: a point, an axis or a plane
    /// read off a cell (`PoseDef.point`, `PoseDef.axis`,
    /// `PoseDef.plane`), or a split's tool. Two axes read as one
    /// scalar, zero where they are one line or meet; an assertion
    /// `= 0` over the poses read off an unproven coincidence's cells
    /// quiets it.
    #[staticmethod]
    fn distance(a: MeasureRef, b: MeasureRef) -> PyResult<Self> {
        Self::of(a, b, |a, b| d::MeasurePrimitive::Distance { a, b })
    }

    /// The angle between two referenced entities — an `Angle`.
    #[staticmethod]
    fn angle(a: (CellAt, String), b: (CellAt, String)) -> PyResult<Self> {
        Self::of(MeasureRef::Cell(a), MeasureRef::Cell(b), |a, b| {
            d::MeasurePrimitive::Angle { a, b }
        })
    }

    /// C5's SIGNED gap between a mating pair — a `Length`.
    ///
    /// **Argument order is the mating ROLE, not a symmetry.** `outer`
    /// is the containing carrier (the plane the offset is measured
    /// FROM, the outer of two nested faces) and `inner` the contained
    /// one, authored rather than inferred from which radius is larger.
    /// Two faces are read by both material sides: an opposed pair (a
    /// rod on a plate, two rods side by side, a pin in a bore) reads
    /// the same in either order, an aligned one (a flush pair) negates.
    ///
    /// Each reference names a face, an edge or a vertex, or is a plane
    /// pose (a split's tool) against a vertex. Between a face and an
    /// edge or a vertex, or an edge and a vertex, the
    /// higher-dimensional cell's material reads the other in either
    /// seat; between two edges or two vertices the outer's reads the
    /// inner.
    #[staticmethod]
    fn gap(outer: MeasureRef, inner: MeasureRef) -> PyResult<Self> {
        Self::of(outer, inner, |outer, inner| d::MeasurePrimitive::Gap {
            outer,
            inner,
        })
    }

    /// **The number of solids in a body** — a `Count`: `0` for the empty
    /// value, the body of no solids, which every body seat reads by its
    /// algebra. An assertion over it states that a body exists
    /// (`solids(x) >= 1`) or is one piece (`solids(x) = 1`). The body
    /// is a node, a variable, or one member of a family, `xs[k]`, so
    /// inside a binder `solids(xs[k])` counts each member in turn.
    #[staticmethod]
    fn solids(of: super::doc::SelectAt) -> Self {
        let read = match &of {
            super::doc::MemberOr::Member(member) => d::Operand::source(member.body()),
            super::doc::MemberOr::Plain(at) => at.read(),
        };
        Self {
            inner: d::MeasurePrimitive::Solids { of: read },
            refs: Refs::Body(of),
        }
    }

    /// **The diameter of what is round** — a `Length`: twice the radius
    /// of a cylinder's or a sphere's face, or of a circular edge, whole
    /// or a part of its turn, as a pair `(node, name)`. A face or an edge
    /// that is not round refuses at `evaluate` (`measure_unsupported`),
    /// naming what it is.
    #[staticmethod]
    fn diameter(of: MeasureRef) -> PyResult<Self> {
        Ok(Self {
            inner: d::MeasurePrimitive::Diameter { of: of.operand()? },
            refs: Refs::Cell(of),
        })
    }

    /// The verb, as the one stable word: `"distance"`, `"angle"`,
    /// `"gap"`, `"solids"` or `"diameter"` — the kernel's own `verb()`, which
    /// is also what its refusals name themselves with.
    #[getter]
    fn verb(&self) -> &'static str {
        self.inner.verb()
    }

    /// What this primitive measures: `"length"`, `"angle"` or
    /// `"count"`. Fixed per verb — E3's "the quantity kind rides the
    /// expression".
    #[getter]
    fn dimension(&self) -> &'static str {
        dimension_tag(self.inner.dim())
    }

    /// The references, in ARGUMENT order, as they were passed (a
    /// `(node, name)` pair, a `PoseDef` or a `Var`): a `gap`'s pair
    /// reads `(outer, inner)` and not a re-sorted one, a `solids` reads
    /// its one body, and a `diameter` its one cell.
    #[getter]
    fn refs<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, pyo3::types::PyTuple>> {
        let objects = match &self.refs {
            Refs::Two(refs) => refs
                .iter()
                .map(|r| r.object(py))
                .collect::<PyResult<Vec<_>>>()?,
            Refs::Body(of) => vec![body_object(py, of)?],
            Refs::Cell(of) => vec![of.object(py)?],
        };
        pyo3::types::PyTuple::new(py, objects)
    }

    fn __eq__(&self, other: &Self) -> bool {
        self.inner == other.inner
    }

    /// A hash of the verb and each reference's [`hash_read`]: read off
    /// `inner`, the operands `==` compares, and never off `refs`, which
    /// keeps the spelling. `(op, name)` and `(op[()], name)` are one
    /// read written twice.
    fn __hash__(&self) -> u64 {
        use std::hash::{Hash, Hasher};
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        self.inner.verb().hash(&mut hasher);
        for read in self.inner.refs() {
            hash_read(read, &mut hasher);
        }
        hasher.finish()
    }

    fn __repr__(&self) -> String {
        format!("MeasurePrimitive.{}(…)", self.inner.verb())
    }
}

/// Hashes the node or variable `read` reads at. Coarser than `==`,
/// never finer: a formula in a read (a member's index, a pose's
/// distance) is left out, since formulas written differently can be
/// equal.
fn hash_read(read: &d::Operand, hasher: &mut std::collections::hash_map::DefaultHasher) {
    use std::hash::Hash;
    match read {
        d::Operand::Node(node) => (0u8, node).hash(hasher),
        d::Operand::Var(var) => (1u8, var).hash(hasher),
        d::Operand::Select { body, .. } => {
            2u8.hash(hasher);
            hash_read(&body.read, hasher);
        }
        d::Operand::Source(body) => {
            3u8.hash(hasher);
            hash_read(&body.read, hasher);
        }
        _ => 4u8.hash(hasher),
    }
}

/// Where a cell or a count's one body is read, as it was passed.
fn body_object(py: Python<'_>, of: &super::doc::SelectAt) -> PyResult<Py<PyAny>> {
    use super::doc::{AtArg, MemberOr};
    Ok(match of {
        MemberOr::Plain(AtArg::Node(node)) => Py::new(py, *node)?.into_any(),
        MemberOr::Plain(AtArg::Var(var)) => Py::new(py, *var)?.into_any(),
        MemberOr::Member(read) => Py::new(py, read.clone())?.into_any(),
    })
}

/// The relation an assertion states between its value and its bound
/// (D10: `≥`, `≤`, `=`).
///
/// Rust has ONE `AssertionRelation` — the kernel enum the recipe node
/// carries — and this is its binding. The mirror exists because
/// `#[pyclass]` cannot be attached to a type from another crate; the
/// obligation it owes the kernel is that every kernel relation has a
/// member here, which [`_binds_every_kernel_relation`] enforces.
#[pyclass(eq, eq_int, frozen, hash, module = "pncad", from_py_object)]
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum AssertionRelation {
    /// The measured quantity must be at least the bound.
    AtLeast,
    /// The measured quantity must be at most the bound.
    AtMost,
    /// The measured quantity must equal the bound, at the document's
    /// tolerance.
    Equal,
}

#[pymethods]
impl AssertionRelation {
    /// The relation as it reads in a report: `">="`, `"<="` or `"="`.
    ///
    /// The kernel's own `symbol()`, not a second rendering.
    #[getter]
    fn symbol(&self) -> &'static str {
        self.to_kernel().symbol()
    }
}

impl AssertionRelation {
    pub(crate) fn to_kernel(self) -> d::AssertionRelation {
        match self {
            Self::AtLeast => d::AssertionRelation::AtLeast,
            Self::AtMost => d::AssertionRelation::AtMost,
            Self::Equal => d::AssertionRelation::Equal,
        }
    }
}

/// Every kernel relation has a member on the Python mirror.
///
/// The direction is the load-bearing one: `to_kernel` matches on
/// `Self`, a closed local enum, so it says nothing about the kernel growing. This match is over the
/// KERNEL enum, so a relation added there breaks this build and the
/// binding must be written. Never called; the type-checked match is
/// the whole product.
const fn _binds_every_kernel_relation(kernel: d::AssertionRelation) -> AssertionRelation {
    match kernel {
        d::AssertionRelation::AtLeast => AssertionRelation::AtLeast,
        d::AssertionRelation::AtMost => AssertionRelation::AtMost,
        d::AssertionRelation::Equal => AssertionRelation::Equal,
    }
}

/// Register the measurement authoring vocabulary on the module.
pub(crate) fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<MeasurePrimitive>()?;
    m.add_class::<AssertionRelation>()?;
    Ok(())
}
