//! **A pose defined at its reader's seat** (D10): `PoseDef`, the Python
//! spelling of `editor_core::pose::PoseDef` authored as an operand.
//!
//! No pose is free and none is defined from nothing: each constructor
//! reads geometry (a face as a plane, a carrier's axis or centre, a
//! vertex's point), moves another pose by a slide or a spin, or
//! constructs from other poses. A `PoseDef` is passed where an
//! operand is read; the edit door mints the pose variable there, as it
//! mints a selection authored at a seat. A pose defined at two seats is
//! two variables, each defined the same way.

use pyo3::prelude::*;

use pncad::document as d;
use pncad::document::pose::{PoseDef as Def, PoseRole, PoseSlot, RoleRead as Read};

use super::doc::{OperandArg, name_from_text};
use super::expr::SlotArg;

/// **A pose defined where it is read**: pass it to an operand that reads
/// a pose (a split's `tool`, a profile's frame, a circular rule's axis).
#[pyclass(module = "pncad", frozen, from_py_object)]
#[derive(Clone)]
pub(crate) struct PoseDef {
    /// The authored operand: a pose definition.
    pub(crate) inner: d::Operand,
}

/// **A finer pose read through a role** at a seat of a coarser kind
/// (D10): a frame's `"x"`, `"y"` or `"z"` axis, its `"origin"`, or its
/// `"xy"`, `"yz"` or `"zx"` plane; a plane's `"normal"`; an axis's
/// `"direction"`; a pivot's `"axis"` or `"point"`; a flag's `"plane"` or
/// `"line"`. The role is part of the read, so a frame read as its
/// z axis is the frame's one variable, read once.
#[pyclass(module = "pncad", frozen, from_py_object)]
#[derive(Clone)]
pub(crate) struct RoleRead {
    read: d::Operand,
    role: PoseRole,
}

/// The role words a read names.
pub(crate) fn role_of(word: &str) -> PyResult<PoseRole> {
    Ok(match word {
        "x" => PoseRole::X,
        "y" => PoseRole::Y,
        "z" => PoseRole::Z,
        "origin" => PoseRole::Origin,
        "xy" => PoseRole::Xy,
        "yz" => PoseRole::Yz,
        "zx" => PoseRole::Zx,
        "normal" => PoseRole::Normal,
        "direction" => PoseRole::Direction,
        "axis" => PoseRole::Axis,
        "point" => PoseRole::Point,
        "plane" => PoseRole::Plane,
        "line" => PoseRole::Line,
        other => {
            return Err(pyo3::exceptions::PyValueError::new_err(format!(
                "not a pose role: {other:?} — one of \"x\", \"y\", \"z\", \"origin\", \"xy\", \
                 \"yz\", \"zx\" (a frame's), \"normal\" (a plane's), \"direction\" (an axis's), \"axis\", \
                 \"point\" (a pivot's), \"plane\" or \"line\" (a flag's)"
            )));
        }
    })
}

/// The word a role is named by in Python ([`role_of`]'s inverse).
pub(crate) fn role_word(role: PoseRole) -> &'static str {
    match role {
        PoseRole::X => "x",
        PoseRole::Y => "y",
        PoseRole::Z => "z",
        PoseRole::Origin => "origin",
        PoseRole::Xy => "xy",
        PoseRole::Yz => "yz",
        PoseRole::Zx => "zx",
        PoseRole::Normal => "normal",
        PoseRole::Direction => "direction",
        PoseRole::Axis => "axis",
        PoseRole::Point => "point",
        PoseRole::Plane => "plane",
        PoseRole::Line => "line",
    }
}

impl RoleRead {
    /// `read` read through `role`.
    pub(crate) fn of(read: d::Operand, role: PoseRole) -> Self {
        Self { read, role }
    }
}

/// **A mate's side as its `repr` says it**: the read, or the
/// `RoleRead` it is where it reads through a role.
pub(crate) fn side_repr(side: &Read<d::Operand>) -> String {
    match side.role {
        None => side.read.to_string(),
        Some(role) => format!("RoleRead({}, {:?})", side.read, role_word(role)),
    }
}

/// **A mate's side as Python reads it back**: a `PoseDef` read plainly,
/// a `RoleRead` read through a role.
pub(crate) fn side_object(py: Python<'_>, side: &Read<d::Operand>) -> PyResult<Py<PyAny>> {
    Ok(match side.role {
        None => Py::new(
            py,
            PoseDef {
                inner: side.read.clone(),
            },
        )?
        .into_any(),
        Some(role) => Py::new(py, RoleRead::of(side.read.clone(), role))?.into_any(),
    })
}

#[pymethods]
impl RoleRead {
    /// `of` read through `role`.
    #[new]
    fn new(of: OperandArg, role: &str) -> PyResult<Self> {
        Ok(Self {
            read: of.read(),
            role: role_of(role)?,
        })
    }

    /// The role, as its word.
    #[getter]
    fn role(&self) -> &'static str {
        role_word(self.role)
    }

    fn __repr__(&self) -> String {
        format!("RoleRead({}, {:?})", self.read, role_word(self.role))
    }
}

/// **What a pose seat reads**: an operand read plainly, or one read
/// through a role.
#[derive(FromPyObject, Clone)]
pub(crate) enum PoseArg {
    /// Through a role.
    Role(RoleRead),
    /// Plainly.
    Plain(OperandArg),
}

impl PoseArg {
    /// The authored read.
    pub(crate) fn read(self) -> Read<d::Operand> {
        match self {
            Self::Role(role) => Read::through(role.read, role.role),
            Self::Plain(plain) => Read::plain(plain.read()),
        }
    }
}

fn scalar(py: Python<'_>, slot: PoseSlot, arg: &SlotArg) -> PyResult<d::Formula> {
    scalar_at(
        py,
        slot.dimension(),
        arg,
        &format!("pose's {}", slot.label()),
    )
}

/// **A move's or a value's number at `expected`**: `arg` read at that
/// dimension, a lone `0` the constant zero of it (VR6). `what` names
/// the slot in the refusal.
pub(crate) fn scalar_at(
    py: Python<'_>,
    expected: d::Dimension,
    arg: &SlotArg,
    what: &str,
) -> PyResult<d::Formula> {
    let formula = arg.formula(py, expected)?;
    if formula.dim() == expected {
        return Ok(formula);
    }
    if formula.is_zero() {
        return Ok(d::Formula::zero(expected));
    }
    let found = formula.dim();
    Err(pyo3::exceptions::PyValueError::new_err(format!(
        "the {what} reads {} {expected}, not {} {found}",
        expected.article(),
        found.article()
    )))
}

fn select(at: super::doc::BodyArg, name: &str) -> PyResult<d::Operand> {
    Ok(d::Operand::select(at.read(), vec![name_from_text(name)?]))
}

fn def(inner: Def<d::Operand, d::Formula>) -> PoseDef {
    PoseDef {
        inner: d::Operand::Pose(Box::new(inner)),
    }
}

#[pymethods]
impl PoseDef {
    /// **A face read as a plane**: its carrier's plane, with the face's
    /// outward normal. `at` is the body the face is read out of — one
    /// member of a family read `xs[i]`, by the member's own name — and
    /// `face` one of the names a selector answers with. A curved face
    /// refuses `pose_read` at `evaluate`.
    #[staticmethod]
    fn plane(at: super::doc::BodyArg, face: &str) -> PyResult<Self> {
        Ok(def(Def::Plane {
            face: select(at, face)?,
        }))
    }

    /// **An axis read off geometry**: a cylinder's, a cone's or a
    /// torus's axis, a straight edge's line, or a circular edge's axis.
    /// `name` names a face or an edge of the body `at` reads.
    #[staticmethod]
    fn axis(at: super::doc::BodyArg, name: &str) -> PyResult<Self> {
        Ok(def(Def::Axis {
            of: select(at, name)?,
        }))
    }

    /// **A point read off geometry**: a sphere's, a torus's or a
    /// circle's centre, a cone's apex, or a vertex's point.
    #[staticmethod]
    fn point(at: super::doc::BodyArg, name: &str) -> PyResult<Self> {
        Ok(def(Def::Point {
            of: select(at, name)?,
        }))
    }

    /// **A flag read off a face and one of its edges**: the face's plane,
    /// the edge's line, and the side of it the face lies on. Two flags
    /// mated put the edges on one line and lay the faces in one plane,
    /// looking the same way: a flag mate has no sense, so to stack two
    /// faces, flip one side,
    /// `Mate(PoseDef.flag(block, bottom, low), PoseDef.flip(PoseDef.flag(plate, top, front)))`.
    /// Unflipped, the block stands inside the plate. `face` and
    /// `edge` are names in the body `at` reads. A curved face, a curved
    /// edge, an edge of another face, and an edge the face lies on both
    /// sides of refuse `pose_read` at `evaluate`.
    #[staticmethod]
    fn flag(at: super::doc::BodyArg, face: &str, edge: &str) -> PyResult<Self> {
        Ok(def(Def::Flag {
            face: select(at.clone(), face)?,
            edge: select(at, edge)?,
        }))
    }

    /// **A pose cut by one that crosses it**: `pose` held whole, and `by`
    /// read only for what `pose` leaves open.
    ///
    /// - A plane cut by a plane is a flag: the line the two cross in, and
    ///   the side of it behind `by`, where the material of a face read as
    ///   `by` is. The two faces need share no edge. Its `"line"` is the
    ///   axis the two planes meet in, `RoleRead(PoseDef.cut(a, b), "line")`.
    /// - A plane cut by an axis, or an axis cut by a plane, is a pivot on
    ///   the first, at the point where they cross.
    /// - A flag cut by a plane is a frame: its origin where the flag's line
    ///   crosses the plane, `z` the flag's normal and `x` along its line.
    ///
    /// Any other pair refuses `pose_shape` at the edit, and two that do not
    /// cross refuse `pose_degenerate` at `evaluate`.
    #[staticmethod]
    fn cut(pose: PoseArg, by: PoseArg) -> Self {
        def(Def::Cut {
            pose: pose.read(),
            by: by.read(),
        })
    }

    /// **A pivot read off geometry**: a circular edge's axis and centre,
    /// a cone's axis and apex, or a torus's axis and centre. Any other
    /// carrier refuses `pose_read` at `evaluate`.
    #[staticmethod]
    fn pivot(at: super::doc::BodyArg, name: &str) -> PyResult<Self> {
        Ok(def(Def::Pivot {
            of: select(at, name)?,
        }))
    }

    /// **A pivot read off a flat face and one of its vertices**: the axis
    /// through the vertex along the face's outward normal. A curved face
    /// and a vertex of another face refuse `pose_read` at `evaluate`.
    #[staticmethod]
    fn pivot_at(at: super::doc::BodyArg, face: &str, vertex: &str) -> PyResult<Self> {
        Ok(def(Def::PivotAt {
            face: select(at.clone(), face)?,
            vertex: select(at, vertex)?,
        }))
    }

    /// **A pose slid** along a direction by the length `by`: any pose but
    /// a direction moved, its kind kept. `along` is a
    /// direction, or an axis read for its direction (a frame's
    /// `RoleRead(frame, "x")`, a plane's `RoleRead(plane, "normal")`).
    #[staticmethod]
    fn slide(py: Python<'_>, pose: PoseArg, along: PoseArg, by: SlotArg) -> PyResult<Self> {
        Ok(def(Def::Slide {
            pose: pose.read(),
            along: along.read(),
            by: scalar(py, PoseSlot::Slide, &by)?,
        }))
    }

    /// **A pose spun** about an axis by the angle `by`, right-handed:
    /// any pose turned about the line, its kind kept.
    #[staticmethod]
    fn spin(py: Python<'_>, pose: PoseArg, about: PoseArg, by: SlotArg) -> PyResult<Self> {
        Ok(def(Def::Spin {
            pose: pose.read(),
            about: about.read(),
            by: scalar(py, PoseSlot::Spin, &by)?,
        }))
    }

    /// **The point at `(x, y, z)` in `frame`**: the frame's origin slid
    /// along its x, its y and its z axis, each by its length.
    #[staticmethod]
    fn point_in(
        py: Python<'_>,
        frame: OperandArg,
        x: SlotArg,
        y: SlotArg,
        z: SlotArg,
    ) -> PyResult<Self> {
        let at = [
            scalar(py, PoseSlot::Slide, &x)?,
            scalar(py, PoseSlot::Slide, &y)?,
            scalar(py, PoseSlot::Slide, &z)?,
        ];
        Ok(def(Def::point_in(&frame.read(), at)))
    }

    /// **The frame through an axis and a point**: origin the foot of
    /// the point on the axis, `z` the axis, `x` towards the point. A
    /// point on the axis refuses `pose_degenerate` at `evaluate`.
    #[staticmethod]
    fn through(axis: PoseArg, point: PoseArg) -> Self {
        def(Def::Through {
            axis: axis.read(),
            point: point.read(),
        })
    }

    /// **The opposite sense** of any pose but a point (a flag keeps the
    /// side its face lies on). A flip of a flip is the pose it flips: the edit door
    /// normalises it there, and a point, which has no sense, refuses. A
    /// plane, axis, pivot or direction mate holds its own sense
    /// (`MateSense`), so a flip on such a mate's side, or a frame's flip
    /// read through a plane or axis it reverses, refuses `mate_reversed`;
    /// a flag or a frame turned over is a flip on its mate's side.
    #[staticmethod]
    fn flip(pose: PoseArg) -> Self {
        def(Def::Flip { pose: pose.read() })
    }

    fn __repr__(&self) -> String {
        format!("PoseDef({})", self.inner)
    }
}

/// **The line a revolve turns its profile about**, in the profile's own
/// coordinates: along one of a profile's straight pieces, or the
/// profile's x or y axis moved in its plane. Every form lies in the
/// plane and has a direction, so nothing about either is checked.
#[pyclass(module = "pncad", frozen, from_py_object)]
#[derive(Clone)]
pub(crate) struct Pose2Def {
    /// The kernel's line, authored.
    pub(crate) inner: d::Pose2Def<d::Formula>,
}

/// The sketch axis a moved line starts from.
fn sketch_axis(word: &str) -> PyResult<d::SketchAxis> {
    match word {
        "x" => Ok(d::SketchAxis::X),
        "y" => Ok(d::SketchAxis::Y),
        other => Err(pyo3::exceptions::PyValueError::new_err(format!(
            "a profile's own axes are \"x\" and \"y\", not {other:?}"
        ))),
    }
}

/// The word [`sketch_axis`] reads `axis` from.
fn sketch_axis_word(axis: d::SketchAxis) -> &'static str {
    match axis {
        d::SketchAxis::X => "x",
        d::SketchAxis::Y => "y",
    }
}

/// Why no `Pose2Def` here is a point.
const NO_LINE: &str = "a `Pose2Def` is made by `along` and `moved` and read off a revolve's \
                       axis, each of them a line, and a point is none";

#[pymethods]
impl Pose2Def {
    /// The line along the straight `piece`, through its start and the way
    /// it is drawn. It follows the piece through every edit of the
    /// profile. A piece the profile no longer draws refuses `axis_piece`
    /// at `evaluate`, and the line is never pointed at another.
    #[staticmethod]
    fn along(piece: super::step::Piece) -> Self {
        Self {
            inner: d::Pose2Def::along(piece.drawn()),
        }
    }

    /// The profile's `axis`, `"x"` or `"y"`, slid by `slides` along x and
    /// y and turned by `spin` about where it stands, counterclockwise.
    /// Each number is a slot of the revolve (`axis_slide_x`,
    /// `axis_slide_y`, `axis_spin`), and one left out is zero.
    #[staticmethod]
    #[pyo3(signature = (axis, slides = None, spin = None))]
    fn moved(
        py: Python<'_>,
        axis: &str,
        slides: Option<(SlotArg, SlotArg)>,
        spin: Option<SlotArg>,
    ) -> PyResult<Self> {
        let axis = sketch_axis(axis)?;
        let number = |at: d::LineMove, arg: Option<&SlotArg>| match arg {
            Some(arg) => super::doc::slot_expr(py, d::SlotId::AxisLine(at), arg),
            None => Ok(d::Formula::zero(at.dimension())),
        };
        let slides = [
            number(d::LineMove::SlideX, slides.as_ref().map(|by| &by.0))?,
            number(d::LineMove::SlideY, slides.as_ref().map(|by| &by.1))?,
        ];
        let spin = number(d::LineMove::Spin, spin.as_ref())?;
        Ok(Self {
            inner: d::Pose2Def::moved(axis, slides, spin),
        })
    }

    /// `"along"` or `"moved"`.
    #[getter]
    fn kind(&self) -> &'static str {
        match self.inner {
            d::Pose2Def::Along { .. } => "along",
            d::Pose2Def::Moved { .. } => "moved",
            d::Pose2Def::Written { .. }
            | d::Pose2Def::Centre { .. }
            | d::Pose2Def::Vertex { .. } => unreachable!("{NO_LINE}"),
        }
    }

    /// The piece the line runs along; `None` for a moved axis.
    #[getter]
    fn piece(&self) -> PyResult<Option<super::step::Piece>> {
        self.inner
            .piece()
            .map(super::step::Piece::of_read)
            .transpose()
    }

    /// The axis moved, `"x"` or `"y"`; `None` for a line along a piece.
    #[getter]
    fn axis(&self) -> Option<&'static str> {
        match self.inner {
            d::Pose2Def::Along { .. }
            | d::Pose2Def::Written { .. }
            | d::Pose2Def::Centre { .. }
            | d::Pose2Def::Vertex { .. } => None,
            d::Pose2Def::Moved { axis, .. } => Some(sketch_axis_word(axis)),
        }
    }

    /// The slides along x and y, as the formulas they were written as;
    /// `None` for a line along a piece.
    #[getter]
    fn slides(&self) -> Option<(super::expr::Formula, super::expr::Formula)> {
        match &self.inner {
            d::Pose2Def::Along { .. }
            | d::Pose2Def::Written { .. }
            | d::Pose2Def::Centre { .. }
            | d::Pose2Def::Vertex { .. } => None,
            d::Pose2Def::Moved { slides: [x, y], .. } => Some((
                super::expr::Formula(x.clone()),
                super::expr::Formula(y.clone()),
            )),
        }
    }

    /// The turn, as the formula it was written as; `None` for a line
    /// along a piece.
    #[getter]
    fn spin(&self) -> Option<super::expr::Formula> {
        match &self.inner {
            d::Pose2Def::Along { .. }
            | d::Pose2Def::Written { .. }
            | d::Pose2Def::Centre { .. }
            | d::Pose2Def::Vertex { .. } => None,
            d::Pose2Def::Moved { spin, .. } => Some(super::expr::Formula(spin.clone())),
        }
    }

    /// The same line: the same piece, or the same axis moved by equal
    /// formulas.
    fn __eq__(&self, other: &Self) -> bool {
        self.inner == other.inner
    }

    fn __repr__(&self) -> PyResult<String> {
        Ok(match &self.inner {
            d::Pose2Def::Along { piece } => {
                let piece = super::step::Piece::of_read(piece)?;
                format!("Pose2Def.along({})", piece.repr())
            }
            d::Pose2Def::Moved {
                axis,
                slides: [x, y],
                spin,
            } => format!(
                "Pose2Def.moved({:?}, slides=({x}, {y}), spin={spin})",
                sketch_axis_word(*axis)
            ),
            d::Pose2Def::Written { .. }
            | d::Pose2Def::Centre { .. }
            | d::Pose2Def::Vertex { .. } => unreachable!("{NO_LINE}"),
        })
    }
}

pub(crate) fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<PoseDef>()?;
    m.add_class::<Pose2Def>()?;
    m.add_class::<RoleRead>()?;
    Ok(())
}
