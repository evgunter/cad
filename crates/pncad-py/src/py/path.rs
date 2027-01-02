//! The PATHS profile-authoring lattice, bound state-for-state.
//!
//! The lattice renders as DISTINCT classes, each
//! exposing only its state's legal continuations, so an off-lattice
//! call is an `AttributeError` — the runtime shadow of the Rust
//! typestate's E0599. There are no `isinstance` ladders and no runtime
//! state flags; the class IS the state.
//!
//! The Python layer re-implements no BODY. Every verb clones its
//! `PartialPath` and calls the SAME generic Rust method, so geometry
//! refusals fire at the call site as the same typed `PathError` the
//! Rust surface returns (§2.4 of the unit spec). Cloning is the
//! documented fork the algebra already permits (`PartialPath` derives
//! `Clone` for motif exploration); it mints no new closure door,
//! because every lowered result still passes the verify layer.
//!
//! What it DOES re-spell is the vocabulary: which verbs exist, which
//! arc modes exist, and which modes each state admits are written out
//! by hand here and again in `pncad.pyi`, because a `#[pymethods]`
//! block is not generated from `transition_table!`. Neither copy is
//! reached by any compile error the kernel can raise, so a verb or a
//! mode the kernel gains is simply absent from Python. The crate's
//! `surface_census` is what makes that absence loud: its rosters are
//! matches on `Verb` and `ArcMode`, so a vocabulary that grows stops
//! the census compiling until the growth is dispositioned here.
//!
//! One class per Rust type, with two deliberate identifications:
//! `PathDirected` carries BOTH `Directed` flavors (`HasPos<Plain>` and
//! `HasPos<WithIncoming>`), because the Rust impl that gives them
//! their methods is one impl generic over the flavor — the method sets
//! are the same set, so splitting the class would invent an asymmetry
//! Rust does not have; and `Open`, the entry of a chain whose first side
//! is a filleted arc, is its own class, distinct from a fillet's arrival
//! `PathOpen`, because Rust's `Open` genuinely lacks `.to(Start)` (there
//! is no `Start` yet at the entry).

use pyo3::prelude::*;
use pyo3::types::PyString;

use pncad::document as d;
use pncad::geom_core::{Point2, Vec2};
use pncad::profile as pf;
use pncad::profile::path::{HasAng, HasPos, NoAng, NoPos, Plain, WithIncoming};

use super::expr::SlotArg;
use super::quantity::{Angle, Length};
use super::step::{AuthoredStep, last_step};
use super::typed_err;
use crate::errors::ErrorClass;
use crate::tags::{corner_reason_tag, path_error_tag, recorded_program_error_tag};
use pncad::tolerance::Tol;

/// The lattice's runtime value, at one state.
type Path<P, A> = pf::PartialPath<f64, P, A>;
type KPathError = pf::PathError<f64>;

/// The kernel's refusal, raised where the verb was written.
///
/// `variant` is the refusal's stable tag; `corners` is the
/// `no_corner_of_pair` envelope projected as a list of
/// `(x, y, reason)` rows — one per REFUSING corner, which is not the
/// same as one per derived corner (a pair derives up to two) — in the
/// kernel's own order (nearest the bracketing anchors first), with
/// `reason` the entry's own tag. Every attribute is set on every arm,
/// `None` where the arm carries no corner list, so handling reads
/// `err.corners` without first branching on `err.variant`.
fn path_err(py: Python<'_>, err: &KPathError) -> PyErr {
    let corners = match err.refusal() {
        pf::PathError::NoCornerOfPair { corners, .. } => {
            let rows: Vec<(f64, f64, &'static str)> = corners
                .iter()
                .map(|c| (c.at.x, c.at.y, corner_reason_tag(&c.reason)))
                .collect();
            match rows.into_pyobject(py) {
                Ok(list) => list.unbind().into_any(),
                Err(failed) => return failed,
            }
        }
        _ => py.None(),
    };
    typed_err(
        py,
        ErrorClass::Path,
        err.to_string(),
        &[
            (
                "variant",
                PyString::new(py, path_error_tag(err)).unbind().into_any(),
            ),
            ("corners", corners),
        ],
    )
}

/// A `(Length, Length)` argument as the profile-frame point it is.
fn pt(p: (Length, Length)) -> Point2<f64> {
    Point2::new(p.0.0.meters(), p.1.0.meters())
}

// ------------------------------------------------------------------
// Tokens and results
// ------------------------------------------------------------------

/// The type of the `Start` token — the bound entry, as a value.
///
/// `Start` is a first-class directed point, legal wherever a target
/// goes, and USING it is closing, structurally: the endpoint IS the
/// start point by reference, so closure never depends on re-typed
/// coordinates value-matching. There is deliberately no `close()`.
#[pyclass(frozen, module = "pncad", from_py_object, name = "StartToken")]
#[derive(Clone, Copy)]
pub(crate) struct StartToken;

#[pymethods]
impl StartToken {
    fn __repr__(&self) -> &'static str {
        "Start"
    }

    /// `Start` arrived at along `direction`: `arc_onto`'s closing target.
    fn __call__(&self, direction: Direction) -> StartArrives {
        StartArrives(direction)
    }

    /// `Start` with the seam's tangent joint DECLARED — the seam's
    /// arrival declaration. The kernel checks the arriving direction
    /// against `Start`'s own and refuses a seam that contradicts it;
    /// undeclared, a zero-turn seam refuses instead.
    fn arrives_tangent(&self) -> ArrivesTangentToken {
        ArrivesTangentToken
    }
}

/// The type of `Start.arrives_tangent()`: `Start` with the seam's
/// joint declared tangent.
///
/// A target of every closer: `line_to`, `arc_onto`, `arc_to` in every
/// mode that names its endpoint, `End` among them, and the closing
/// `Center` and `Via` arrivals. Where the leg's data fix its end direction
/// the kernel checks it; on `arc_onto` and the `Via` arrival it supplies
/// `Start`'s direction and the close completes at the verb.
#[pyclass(frozen, module = "pncad", from_py_object, name = "ArrivesTangentToken")]
#[derive(Clone, Copy)]
pub(crate) struct ArrivesTangentToken;

#[pymethods]
impl ArrivesTangentToken {
    fn __repr__(&self) -> &'static str {
        "Start.arrives_tangent()"
    }
}

/// A written direction, built by `toward(dx, dy)` or `angle(theta)`:
/// which one is kept, since a ray's components are exact and an angle's
/// are its sine and cosine.
#[pyclass(frozen, module = "pncad", from_py_object)]
#[derive(Clone, Copy)]
pub(crate) struct Direction(pf::Direction<f64>);

#[pymethods]
impl Direction {
    fn __repr__(&self) -> String {
        match self.0 {
            pf::Direction::Angle(theta) => format!("angle({theta:?} * rad)"),
            pf::Direction::Toward { dx, dy } => format!("toward({dx:?}, {dy:?})"),
        }
    }
}

/// The type of `Start(direction)`: the entry, with the direction the
/// closing arc arrives along. A target of `arc_onto`, which classifies
/// the seam as every closer does.
#[pyclass(frozen, module = "pncad", from_py_object)]
#[derive(Clone, Copy)]
pub(crate) struct StartArrives(Direction);

#[pymethods]
impl StartArrives {
    fn __repr__(&self) -> String {
        format!("Start({})", self.0.__repr__())
    }
}

/// The direction at `theta` from the profile's +x.
#[pyfunction]
fn angle(theta: Angle) -> Direction {
    Direction(pf::angle(theta.0.radians()))
}

/// The direction of the ray `(dx, dy)`, kept exactly; only its ratio is
/// read.
#[pyfunction]
fn toward(dx: f64, dy: f64) -> Direction {
    Direction(pf::toward(dx, dy))
}

/// Travel sense about a centre — structural, never a value.
#[pyclass(eq, eq_int, frozen, hash, module = "pncad", from_py_object)]
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum ArcSweep {
    /// Counterclockwise (positive included angle; positive bulge).
    Ccw,
    /// Clockwise (negative included angle; negative bulge).
    Cw,
}

impl ArcSweep {
    pub(crate) fn to_kernel(self) -> pf::ArcSweep {
        match self {
            Self::Ccw => pf::ArcSweep::Ccw,
            Self::Cw => pf::ArcSweep::Cw,
        }
    }
}

/// Which half-plane of the departure tangent a DERIVED carrier centre
/// sits on — structural, the one discrete bit the endpoint-free and
/// radius modes carry. `Left` of travel curves the arc counterclockwise.
#[pyclass(eq, eq_int, frozen, hash, module = "pncad", from_py_object)]
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum ArcSide {
    /// Centre on the left of travel (counterclockwise arc).
    Left,
    /// Centre on the right of travel (clockwise arc).
    Right,
}

impl ArcSide {
    fn to_kernel(self) -> pf::ArcSide {
        match self {
            Self::Left => pf::ArcSide::Left,
            Self::Right => pf::ArcSide::Right,
        }
    }
}

/// **Kernel-growth tripwires** for the two structural bits an arc
/// spec carries.
///
/// `to_kernel` matches on the MIRROR — a closed local enum — so it
/// says nothing about the kernel growing, and a sense or a side added
/// there would leave Python silently short of it. These matches are
/// over the KERNEL enums, with no wildcard arm, so the addition
/// breaks this build instead. They are never called: the type-checked
/// match is the whole product, which the leading underscore says.
///
/// The vocabularies one level up — the verbs and the arc modes — are
/// too large for this shape, because their Python spelling is a
/// method name rather than a variant; `surface_census` carries them,
/// on the same principle.
#[allow(
    dead_code,
    reason = "compile-time exhaustiveness tripwires; the match is the check, no caller needed"
)]
const fn _binds_every_arc_sweep(kernel: pf::ArcSweep) -> ArcSweep {
    match kernel {
        pf::ArcSweep::Ccw => ArcSweep::Ccw,
        pf::ArcSweep::Cw => ArcSweep::Cw,
    }
}

#[allow(
    dead_code,
    reason = "compile-time exhaustiveness tripwires; the match is the check, no caller needed"
)]
const fn _binds_every_arc_side(kernel: pf::ArcSide) -> ArcSide {
    match kernel {
        pf::ArcSide::Left => ArcSide::Left,
        pf::ArcSide::Right => ArcSide::Right,
    }
}

/// A closed loop and the program that produced it.
///
/// Closing verbs return this; `Node.profile` builds the document node
/// from the RECORDED program, so what Python authored and what the
/// document replays are the same steps, not two spellings.
#[pyclass(frozen, module = "pncad", from_py_object)]
#[derive(Clone)]
pub(crate) struct ClosedLoop(pub(crate) Loop);

/// What a [`ClosedLoop`] holds.
#[derive(Clone)]
pub(crate) enum Loop {
    /// Drawn by the kernel as it was written: its recording is its
    /// program.
    Drawn(pf::ClosedLoop<f64>),
    /// A complete-loop program form with a formula or a variable among
    /// its arguments: the document draws it when it evaluates, at the
    /// values its variables hold then.
    Written(d::LoopProgram<d::Formula>),
}

impl ClosedLoop {
    fn drawn(loop_: pf::ClosedLoop<f64>) -> Self {
        Self(Loop::Drawn(loop_))
    }
}

#[pymethods]
impl ClosedLoop {
    /// How many vertices the lowered loop has — the arc's two tangent
    /// points included, the trimmed-away virtual corner not. A loop
    /// written with a formula is not lowered until the document
    /// evaluates it, and raises ValueError.
    #[getter]
    fn vertex_count(&self) -> PyResult<usize> {
        match &self.0 {
            Loop::Drawn(drawn) => Ok(drawn.loop_.vertices().len()),
            Loop::Written(_) => Err(pyo3::exceptions::PyValueError::new_err(
                "a loop written with a formula is drawn only when the document evaluates it, \
                 so it has no vertices yet",
            )),
        }
    }

    /// How many steps the program has.
    #[getter]
    fn step_count(&self) -> usize {
        match &self.0 {
            Loop::Drawn(drawn) => drawn.program.len(),
            Loop::Written(program) => program.authored_steps(),
        }
    }

    /// The handle of the loop's last step — the closing verb's, or the
    /// one step of a `circle`, `circle_split`, `ellipse` or `rectangle`.
    #[getter]
    fn step(&self) -> AuthoredStep {
        match &self.0 {
            Loop::Drawn(drawn) => last_step(&drawn.program),
            Loop::Written(program) => {
                match d::AuthoredStep::of_program(program, program.authored_steps() - 1) {
                    Some(h) => AuthoredStep(h),
                    None => unreachable!("a complete-loop form authors its one step"),
                }
            }
        }
    }
}

/// An ended path: the open chain and the program that produced it.
///
/// `PathDirectedPoint.end()` returns this; `Node.path` builds the
/// document node from the RECORDED program, as `Node.profile` does from
/// a `ClosedLoop`.
#[pyclass(frozen, module = "pncad", from_py_object)]
#[derive(Clone)]
pub(crate) struct OpenPath(pub(crate) pf::OpenPath<f64>);

#[pymethods]
impl OpenPath {
    /// How many legs the lowered chain has: each line, arc and ellipse
    /// arc drawn, a fillet's arc among them.
    #[getter]
    fn leg_count(&self) -> usize {
        self.0.chain.legs().count()
    }

    /// How many steps the recorded program has.
    #[getter]
    fn step_count(&self) -> usize {
        self.0.program.len()
    }

    /// The handle of the path's last step.
    #[getter]
    fn step(&self) -> AuthoredStep {
        last_step(&self.0.program)
    }
}

/// Where along its path a path sweep refused: a drawn leg, or the
/// corner after one.
///
/// `variant` is which (`"leg"` or `"corner_after"`), and `index` the
/// drawn leg, or the drawn leg before the corner. Legs count from zero
/// in the order the path draws them, corners not counted, as
/// `PathPlace` counts in Rust; the refusal's message spells the same
/// place from one.
#[pyclass(frozen, eq, hash, module = "pncad", skip_from_py_object)]
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct PathPlace {
    variant: &'static str,
    index: usize,
}

impl PathPlace {
    fn of(place: d::PathPlace) -> Self {
        let index = match place {
            d::PathPlace::Leg { leg } => leg,
            d::PathPlace::CornerAfter { after } => after,
        };
        Self {
            variant: crate::tags::path_place_tag(&place),
            index,
        }
    }
}

#[pymethods]
impl PathPlace {
    /// Which place: `"leg"` or `"corner_after"`.
    #[getter]
    fn variant(&self) -> &'static str {
        self.variant
    }

    /// The drawn leg, or the drawn leg before the corner, from zero.
    #[getter]
    fn index(&self) -> usize {
        self.index
    }

    fn __repr__(&self) -> String {
        format!("PathPlace({}={})", self.variant, self.index)
    }
}

/// The place along its path a node's refusal names: a path sweep's
/// refusal wherever it names a leg or a corner, and no other refusal.
pub(crate) fn place_of(kind: &d::NodeErrorKind) -> Option<PathPlace> {
    use d::NodeErrorKind as K;
    match kind {
        K::PathSweep(refusal) => match refusal {
            d::PathSweepRefusal::Cusp { leg }
            | d::PathSweepRefusal::EllipseLeg { leg }
            | d::PathSweepRefusal::Bend { leg, .. } => Some(d::PathPlace::Leg { leg: *leg }),
            d::PathSweepRefusal::Corner { after, .. } => {
                Some(d::PathPlace::CornerAfter { after: *after })
            }
            d::PathSweepRefusal::Build { place, .. } => *place,
        }
        .map(PathPlace::of),
        K::Expr { .. }
        | K::Profile(_)
        | K::ProfileReplay { .. }
        | K::RepeatedProfile { .. }
        | K::ProfileLaneReplay { .. }
        | K::Trace(_)
        | K::Extrude(_)
        | K::Revolve(_)
        | K::Tube(_)
        | K::Split(_)
        | K::ContactCarry { .. }
        | K::Blend { .. }
        | K::Boolean { .. }
        | K::Transform(_)
        | K::Mirror(_)
        | K::Motion(_)
        | K::Skin { .. }
        | K::Loft(_)
        | K::ScrewSweep(_)
        | K::MissingInput { .. }
        | K::ToleranceConflict { .. }
        | K::ParamBox { .. }
        | K::Seed { .. }
        | K::RecordRefused
        | K::RecordMispaired(_)
        | K::WrongOperand { .. }
        | K::NoSuchPiece { .. }
        | K::PieceShape { .. }
        | K::UnresolvedRead { .. }
        | K::AxisPiece { .. }
        | K::LoftStrut { .. }
        | K::SelectResolve { .. }
        | K::EmptyOperand { .. }
        | K::NotFinished { .. }
        | K::PastSessionBox { .. }
        | K::UnfinishedLeaf { .. }
        | K::MemberOutOfRange { .. }
        | K::MemberLeftOut { .. }
        | K::MemberRefused { .. }
        | K::TwoBinders { .. }
        | K::YieldsNothing { .. }
        | K::IndexCount { .. }
        | K::IndexCountOutOfRange { .. }
        | K::DegenerateDirection { .. }
        | K::NonFiniteDirection { .. }
        | K::UnderflowedDirection { .. }
        | K::Band(_)
        | K::MissingSlot { .. }
        | K::Escalated { .. }
        | K::MeasureEscalated { .. }
        | K::PlacementAxisEscalated { .. }
        | K::PoseDirectionEscalated { .. }
        | K::PoseRead { .. }
        | K::PoseDegenerate { .. }
        | K::PoseScalar { .. }
        | K::CountOutOfRange { .. }
        | K::UnschedulableCycle
        | K::Naming(_)
        | K::FoldStep { .. }
        | K::Shell { .. }
        | K::ShellLaneUnsupported { .. }
        | K::Draft { .. }
        | K::DraftLaneUnsupported { .. }
        | K::LeastDraft { .. }
        | K::WitnessBifurcation(_)
        | K::Part { .. }
        | K::Mate(_)
        | K::CrossingUnverified { .. }
        | K::SpaceMismatch { .. }
        | K::MeasureRefUnreadable { .. }
        | K::MeasureNonFinite { .. }
        | K::MeasureNotParallel { .. }
        | K::MeasureUnsupported(_)
        | K::PayloadExpr { .. }
        | K::AssertionDimension { .. } => None,
    }
}

/// A leg's target: an authored absolute point, `Start`, or `Start`
/// with the seam's tangent joint declared.
///
/// The Rust surface dispatches these through target TRAITS, so one
/// verb name serves all three and the return type follows the target.
/// The extraction here is that dispatch, at the boundary, once.
#[derive(FromPyObject)]
enum PyTarget {
    Point((Length, Length)),
    Start(StartToken),
    StartArriving(ArrivesTangentToken),
}

/// `arc_onto`'s target: where the arc ends and the direction it arrives
/// along.
#[derive(FromPyObject)]
enum OntoTarget {
    Point((Length, Length), Direction),
    Start(StartArrives),
    StartArriving(ArrivesTangentToken),
}

/// A leg landing at a bound position.
fn out_point(
    py: Python<'_>,
    r: Result<Path<HasPos<WithIncoming>, NoAng>, KPathError>,
) -> PyResult<Py<PyAny>> {
    match r {
        Ok(p) => Ok(Py::new(py, PathDirectedPoint(p))?.into_any()),
        Err(err) => Err(path_err(py, &err)),
    }
}

/// A leg that closed the loop.
fn out_closed(py: Python<'_>, r: Result<pf::ClosedLoop<f64>, KPathError>) -> PyResult<Py<PyAny>> {
    match r {
        Ok(loop_) => Ok(Py::new(py, ClosedLoop::drawn(loop_))?.into_any()),
        Err(err) => Err(path_err(py, &err)),
    }
}

// ------------------------------------------------------------------
// `ArcData`: the §2c arc-spec modes as standalone value types
// ------------------------------------------------------------------

/// The endpoint a spec authors, extracted once at the boundary.
#[derive(Clone, Copy)]
enum Tgt {
    Point(Point2<f64>),
    Start,
    StartArriving,
}

impl Tgt {
    fn of(t: PyTarget) -> Self {
        match t {
            PyTarget::Point(p) => Self::Point(pt(p)),
            PyTarget::Start(_) => Self::Start,
            PyTarget::StartArriving(_) => Self::StartArriving,
        }
    }
}

/// Mode `Bulge(p, b)` — chord-relative, so it is admissible exactly
/// where the chord exists: leg targets and the fused verbs' incoming
/// specs. Never an arrival (an arrival has no chord yet).
#[pyclass(frozen, module = "pncad", from_py_object)]
#[derive(Clone, Copy)]
pub(crate) struct Bulge {
    p: Tgt,
    b: f64,
}

#[pymethods]
impl Bulge {
    #[new]
    fn new(p: PyTarget, b: f64) -> Self {
        Self { p: Tgt::of(p), b }
    }
}

/// Mode `Via(q, p)` — the arc THROUGH an authored point.
#[pyclass(frozen, module = "pncad", from_py_object)]
#[derive(Clone, Copy)]
pub(crate) struct Via {
    q: Point2<f64>,
    p: Tgt,
}

#[pymethods]
impl Via {
    #[new]
    fn new(q: (Length, Length), p: PyTarget) -> Self {
        Self {
            q: pt(q),
            p: Tgt::of(p),
        }
    }
}

/// Mode `Center(c, winding, p)` — the arc ABOUT an authored centre.
/// From a bare point it supplies the direction retroactively; from a
/// bound direction it is inadmissible, because the derived tangent
/// would have to value-match the direction already authored.
#[pyclass(frozen, module = "pncad", from_py_object)]
#[derive(Clone, Copy)]
pub(crate) struct Center {
    c: Point2<f64>,
    winding: ArcSweep,
    p: Tgt,
}

#[pymethods]
impl Center {
    #[new]
    fn new(c: (Length, Length), winding: ArcSweep, p: PyTarget) -> Self {
        Self {
            c: pt(c),
            winding,
            p: Tgt::of(p),
        }
    }
}

/// `ellipse_to`'s spec, `Stretched(c, along, factor, winding, p)`: the
/// circle about `c` through the tip, stretched by `factor` along
/// `along`, ending at `p`. `along` may have any length but zero.
#[pyclass(frozen, module = "pncad", from_py_object)]
#[derive(Clone, Copy)]
pub(crate) struct Stretched {
    c: Point2<f64>,
    along: Vec2<f64>,
    factor: f64,
    winding: ArcSweep,
    p: Tgt,
}

#[pymethods]
impl Stretched {
    #[new]
    fn new(
        c: (Length, Length),
        along: (f64, f64),
        factor: f64,
        winding: ArcSweep,
        p: PyTarget,
    ) -> Self {
        Self {
            c: pt(c),
            along: Vec2::new(along.0, along.1),
            factor,
            winding,
            p: Tgt::of(p),
        }
    }
}

impl Stretched {
    /// The kernel's spec, ending at `p`.
    fn ending<P>(self, p: P) -> pf::Stretched<f64, P> {
        pf::Stretched {
            c: self.c,
            along: self.along,
            factor: self.factor,
            winding: self.winding.to_kernel(),
            p,
        }
    }
}

/// Mode `Radius(r, side)` — the centre is DERIVED from the directed
/// anchor, so tangency holds by construction and nothing is authored
/// twice. The arrival mode, and the one mode an on-carrier tip takes.
#[pyclass(frozen, module = "pncad", from_py_object)]
#[derive(Clone, Copy)]
pub(crate) struct Radius {
    r: Length,
    side: ArcSide,
}

#[pymethods]
impl Radius {
    #[new]
    fn new(r: Length, side: ArcSide) -> Self {
        Self { r, side }
    }
}

impl Radius {
    fn to_kernel(self) -> pf::Radius<f64> {
        pf::Radius {
            r: self.r.0.meters(),
            side: self.side.to_kernel(),
        }
    }
}

/// Endpoint-free mode `Sweep(r, side, angle)` — the arc analog of
/// `line(len)`: tangent-departing, endpoint DERIVED.
#[pyclass(frozen, module = "pncad", from_py_object)]
#[derive(Clone, Copy)]
pub(crate) struct Sweep {
    r: Length,
    side: ArcSide,
    angle: Angle,
}

#[pymethods]
impl Sweep {
    #[new]
    fn new(r: Length, side: ArcSide, angle: Angle) -> Self {
        Self { r, side, angle }
    }
}

impl Sweep {
    fn to_kernel(self) -> pf::Sweep<f64> {
        pf::Sweep {
            r: self.r.0.meters(),
            side: self.side.to_kernel(),
            angle: self.angle.0.radians(),
        }
    }
}

/// Endpoint-free mode `ArcLen(r, side, len)` — as `Sweep`, with the
/// extent authored as an arc length.
#[pyclass(frozen, module = "pncad", from_py_object)]
#[derive(Clone, Copy)]
pub(crate) struct ArcLen {
    r: Length,
    side: ArcSide,
    len: Length,
}

#[pymethods]
impl ArcLen {
    #[new]
    fn new(r: Length, side: ArcSide, len: Length) -> Self {
        Self { r, side, len }
    }
}

impl ArcLen {
    fn to_kernel(self) -> pf::ArcLen<f64> {
        pf::ArcLen {
            r: self.r.0.meters(),
            side: self.side.to_kernel(),
            len: self.len.0.meters(),
        }
    }
}

/// Mode `End(p)` — the arc leaving along the bound direction and
/// ending at `p`: its radius, side and extent are DERIVED. From a bare
/// point it is inadmissible, because the point fixes no departure.
#[pyclass(frozen, module = "pncad", from_py_object)]
#[derive(Clone, Copy)]
pub(crate) struct End {
    p: Tgt,
}

#[pymethods]
impl End {
    #[new]
    fn new(p: PyTarget) -> Self {
        Self { p: Tgt::of(p) }
    }
}

/// The modes a POINT tip admits — as a sharp leg, and as a fused
/// verb's incoming side.
#[derive(FromPyObject, Clone, Copy)]
enum PointSpec {
    Bulge(Bulge),
    Via(Via),
    Center(Center),
}

/// An arc spec written at a POINT tip. Rust makes an inadmissible pair a
/// missing trait impl; here [`Self::aimed`] is that matrix, so a mode
/// that takes a direction is a `TypeError` that says how to give it one,
/// with no kernel call made.
#[derive(FromPyObject, Clone, Copy)]
enum PointArg {
    /// A mode that fixes its own departure.
    Aimed(PointSpec),
    /// A mode that takes the bound direction, and none is bound.
    Heads(DirectedIncomingSpec),
}

impl PointArg {
    /// The spec, where it fixes its own departure, as `verb` needs at a
    /// tip in `state`.
    fn aimed(self, verb: pf::Verb, state: pf::TipState) -> PyResult<PointSpec> {
        match self {
            Self::Aimed(spec) => Ok(spec),
            // No direction gives a leg this mode: its end is the fillet's.
            Self::Heads(DirectedIncomingSpec::Radius(_)) if verb == pf::Verb::ArcTo => {
                Err(pyo3::exceptions::PyTypeError::new_err(format!(
                    "an arc by its radius alone ends where a fillet starts. Recourse: write it in \
                     {} or {}, or give this arc its end",
                    pf::Verb::ArcFillet.noun(),
                    pf::Verb::ArcFilletArc.noun(),
                )))
            }
            Self::Heads(_) => {
                let recourse = pf::path::words::Heading::first(verb, state)
                    .map(|heading| format!(". Recourse: {heading}"))
                    .unwrap_or_default();
                Err(pyo3::exceptions::PyTypeError::new_err(format!(
                    "this arc does not say how it leaves, and no direction is bound here{recourse}"
                )))
            }
        }
    }
}

/// The endpoint-free pair, among the modes [`DirectedSpec`] admits.
#[derive(FromPyObject, Clone, Copy)]
enum TangentSpec {
    Sweep(Sweep),
    ArcLen(ArcLen),
}

/// The modes a DIRECTED tip's fused verbs admit as an incoming: the
/// endpoint-free pair, the arc known by its end, and the circle of a
/// radius tangent to the bound direction at the tip.
#[derive(FromPyObject, Clone, Copy)]
enum DirectedIncomingSpec {
    Sweep(Sweep),
    ArcLen(ArcLen),
    End(End),
    Radius(Radius),
}

/// The modes a DIRECTED tip's sharp leg admits: the endpoint-free pair,
/// the arc known by its end, and a POINT tip's three, whose departure is
/// checked against the bound direction.
#[derive(FromPyObject, Clone, Copy)]
enum DirectedSpec {
    Bulge(Bulge),
    Via(Via),
    Center(Center),
    Sweep(Sweep),
    ArcLen(ArcLen),
    End(End),
}

/// The modes an ARRIVAL admits (`Bulge` is absent — an arrival has no
/// chord to be relative to).
#[derive(FromPyObject, Clone, Copy)]
enum ArrivalSpec {
    Center(Center),
    Radius(Radius),
    Via(Via),
}

/// The type of `Ahead`: the side of a fillet that is the ray along the
/// bound direction.
#[pyclass(frozen, module = "pncad", from_py_object, name = "AheadToken")]
#[derive(Clone, Copy)]
pub(crate) struct AheadToken;

#[pymethods]
impl AheadToken {
    fn __repr__(&self) -> &'static str {
        "Ahead"
    }
}

/// The type of `Line.along(...)`.
#[pyclass(frozen, module = "pncad", from_py_object)]
#[derive(Clone, Copy)]
pub(crate) struct Along(Point2<f64>, Direction);

/// The type of `Line.ends_at(...)`.
#[pyclass(frozen, module = "pncad", from_py_object)]
#[derive(Clone, Copy)]
pub(crate) struct EndsAt(ArrivingEnd);

/// The type of `Arc.radius(...)`.
#[pyclass(frozen, module = "pncad", from_py_object)]
#[derive(Clone, Copy)]
pub(crate) struct ArrivingRadius {
    spec: Radius,
    at: Point2<f64>,
    dir: Direction,
}

/// The type of `Arc.via(...)`.
#[pyclass(frozen, module = "pncad", from_py_object)]
#[derive(Clone, Copy)]
pub(crate) struct ArrivingVia {
    q: Point2<f64>,
    end: ArrivingEnd,
}

/// Where a side ends and the direction it arrives along, extracted once
/// at the boundary.
#[derive(Clone, Copy)]
enum ArrivingEnd {
    Point(Point2<f64>, Direction),
    Start(Direction),
    StartArriving,
}

impl ArrivingEnd {
    fn of(end: OntoTarget) -> Self {
        match end {
            OntoTarget::Point(p, dir) => Self::Point(pt(p), dir),
            OntoTarget::Start(StartArrives(dir)) => Self::Start(dir),
            OntoTarget::StartArriving(_) => Self::StartArriving,
        }
    }
}

/// The lines a fillet arrives on.
#[pyclass(frozen, module = "pncad")]
pub(crate) struct Line;

#[pymethods]
impl Line {
    /// The line through a point along a direction, `(p, direction)`. The
    /// fillet ends at its tangent point on it. The point only fixes the
    /// line: it need not be on the path.
    #[staticmethod]
    fn along(line: ((Length, Length), Direction)) -> Along {
        Along(pt(line.0), line.1)
    }

    /// The line that ends at `end`: `(p, direction)`, `Start(direction)`
    /// to close at a corner, or `Start.arrives_tangent()` to close
    /// smoothly along the entry's own line.
    #[staticmethod]
    fn ends_at(end: OntoTarget) -> EndsAt {
        EndsAt(ArrivingEnd::of(end))
    }
}

/// The arcs a fillet arrives on.
#[pyclass(frozen, module = "pncad")]
pub(crate) struct Arc;

#[pymethods]
impl Arc {
    /// The arc about `c` that ends at `p`, the same value as
    /// `Center(c, winding, p)`.
    #[staticmethod]
    fn center(c: (Length, Length), winding: ArcSweep, p: PyTarget) -> Center {
        Center::new(c, winding, p)
    }

    /// The arc of radius `r` that arrives at `at` along `direction`, its
    /// centre on `side` of it.
    #[staticmethod]
    fn radius(
        r: Length,
        side: ArcSide,
        at: (Length, Length),
        direction: Direction,
    ) -> ArrivingRadius {
        ArrivingRadius {
            spec: Radius::new(r, side),
            at: pt(at),
            dir: direction,
        }
    }

    /// The arc through `q` that ends at `end`, as `Line.ends_at` writes
    /// it. A fillet that would trim past `q` refuses.
    #[staticmethod]
    fn via(q: (Length, Length), end: OntoTarget) -> ArrivingVia {
        ArrivingVia {
            q: pt(q),
            end: ArrivingEnd::of(end),
        }
    }
}

/// The side a fillet leaves a POINT tip along.
#[derive(FromPyObject, Clone, Copy)]
enum FromPoint {
    Ahead(AheadToken),
    Arc(PointArg),
}

/// The side a fillet leaves a DIRECTED tip along.
#[derive(FromPyObject, Clone, Copy)]
enum FromDirected {
    Ahead(AheadToken),
    Aimed(PointSpec),
    Heads(DirectedIncomingSpec),
}

/// The side a fillet arrives on.
#[derive(FromPyObject, Clone, Copy)]
enum FilletTo {
    Along(Along),
    EndsAt(EndsAt),
    Center(Center),
    Radius(ArrivingRadius),
    Via(ArrivingVia),
}

/// A fillet's round: a length between two straight sides, and
/// `Radius(r, side)` where either side is an arc. Rust makes the other
/// pairings a missing trait impl, and here each is a `TypeError` that says
/// what to write, with no kernel call made.
#[derive(FromPyObject, Clone, Copy)]
enum Round {
    Length(Length),
    Sided(Radius),
}

impl Round {
    fn between_lines(self) -> PyResult<f64> {
        match self {
            Self::Length(r) => Ok(r.0.meters()),
            Self::Sided(_) => Err(pyo3::exceptions::PyTypeError::new_err(
                "two lines meet at one corner, so the round between them has no side. Recourse: \
                 give its radius as a length",
            )),
        }
    }

    fn beside_an_arc(self) -> PyResult<pf::Radius<f64>> {
        match self {
            Self::Sided(round) => Ok(round.to_kernel()),
            Self::Length(_) => Err(pyo3::exceptions::PyTypeError::new_err(
                "an arc can meet the other side at two corners, and the path turns left at one \
                 and right at the other. Recourse: write the round as Radius(r, side), with the \
                 side it turns to",
            )),
        }
    }
}

/// A fused verb's incoming side ends at its own authored anchor, so a
/// `Start` target there names no anchor.
fn incoming_needs_anchor(py: Python<'_>) -> PyErr {
    let _ = py;
    pyo3::exceptions::PyTypeError::new_err(
        "a fused verb's incoming spec authors the incoming side's anchor, so its `p` must be a \
         point; `Start` belongs to an arc (`arc_to`) or to the arrival spec, which closes",
    )
}

/// A `Radius` arrival awaiting both binders, in either order.
#[pyclass(frozen, module = "pncad")]
pub(crate) struct PathRadiusArrival(pf::path::RadiusArrival<f64>);

/// A `Radius` arrival with its anchor bound, director pending.
#[pyclass(frozen, module = "pncad")]
pub(crate) struct PathRadiusArrivalAt(pf::path::RadiusArrivalAt<f64>);

/// A `Radius` arrival with its director bound, anchor pending.
#[pyclass(frozen, module = "pncad")]
pub(crate) struct PathRadiusArrivalDir(pf::path::RadiusArrivalDir<f64>);

/// A `Via` arrival: the anchor rides the spec, one director pending.
#[pyclass(frozen, module = "pncad")]
pub(crate) struct PathViaArrival(pf::path::ViaArrival<f64>);

/// A `Via` arrival that CLOSES: one director pending at the entry.
#[pyclass(frozen, module = "pncad")]
pub(crate) struct PathViaArrivalStart(pf::path::ViaArrivalStart<f64>);

#[pymethods]
impl PathRadiusArrival {
    /// The handle of the step the verb that produced this state
    /// recorded: what `Doc.step` and `Doc.piece` bind in a profile.
    #[getter]
    fn step(&self) -> AuthoredStep {
        last_step(self.0.recorded())
    }

    /// Bind the arrival's anchor — a real on-carrier point.
    fn at(&self, p: (Length, Length)) -> PathRadiusArrivalAt {
        PathRadiusArrivalAt(self.0.clone().at(pt(p)))
    }

    /// Bind the arrival direction at the anchor.
    fn angle(&self, theta: Angle) -> PathRadiusArrivalDir {
        PathRadiusArrivalDir(self.0.clone().angle(theta.0.radians()))
    }

    /// Bind the arrival direction as exact components.
    fn toward(&self, py: Python<'_>, dx: f64, dy: f64) -> PyResult<PathRadiusArrivalDir> {
        let tol = Tol::witness();
        self.0
            .clone()
            .toward(dx, dy, tol)
            .map(PathRadiusArrivalDir)
            .map_err(|err| path_err(py, &err))
    }
}

#[pymethods]
impl PathRadiusArrivalAt {
    /// The handle of the step the verb that produced this state
    /// recorded: what `Doc.step` and `Doc.piece` bind in a profile.
    #[getter]
    fn step(&self) -> AuthoredStep {
        last_step(self.0.recorded())
    }

    /// Bind the remaining director; the centre follows from it.
    fn angle(&self, py: Python<'_>, theta: Angle) -> PyResult<PathDirectedPoint> {
        let tol = Tol::witness();
        self.0
            .clone()
            .angle(theta.0.radians(), tol)
            .map(PathDirectedPoint)
            .map_err(|err| path_err(py, &err))
    }

    /// Bind the remaining director as exact components.
    fn toward(&self, py: Python<'_>, dx: f64, dy: f64) -> PyResult<PathDirectedPoint> {
        let tol = Tol::witness();
        self.0
            .clone()
            .toward(dx, dy, tol)
            .map(PathDirectedPoint)
            .map_err(|err| path_err(py, &err))
    }
}

#[pymethods]
impl PathRadiusArrivalDir {
    /// The handle of the step the verb that produced this state
    /// recorded: what `Doc.step` and `Doc.piece` bind in a profile.
    #[getter]
    fn step(&self) -> AuthoredStep {
        last_step(self.0.recorded())
    }

    /// Bind the remaining anchor.
    fn at(&self, py: Python<'_>, p: (Length, Length)) -> PyResult<PathDirectedPoint> {
        let tol = Tol::witness();
        self.0
            .clone()
            .at(pt(p), tol)
            .map(PathDirectedPoint)
            .map_err(|err| path_err(py, &err))
    }
}

#[pymethods]
impl PathViaArrival {
    /// The handle of the step the verb that produced this state
    /// recorded: what `Doc.step` and `Doc.piece` bind in a profile.
    #[getter]
    fn step(&self) -> AuthoredStep {
        last_step(self.0.recorded())
    }

    /// Bind the arrival direction at the spec's anchor.
    fn angle(&self, py: Python<'_>, theta: Angle) -> PyResult<PathDirectedPoint> {
        let tol = Tol::witness();
        self.0
            .clone()
            .angle(theta.0.radians(), tol)
            .map(PathDirectedPoint)
            .map_err(|err| path_err(py, &err))
    }

    /// Bind the arrival direction as exact components.
    fn toward(&self, py: Python<'_>, dx: f64, dy: f64) -> PyResult<PathDirectedPoint> {
        let tol = Tol::witness();
        self.0
            .clone()
            .toward(dx, dy, tol)
            .map(PathDirectedPoint)
            .map_err(|err| path_err(py, &err))
    }
}

#[pymethods]
impl PathViaArrivalStart {
    /// The handle of the step the verb that produced this state
    /// recorded: what `Doc.step` and `Doc.piece` bind in a profile.
    #[getter]
    fn step(&self) -> AuthoredStep {
        last_step(self.0.recorded())
    }

    /// Bind the seam direction, closing the loop.
    fn angle(&self, py: Python<'_>, theta: Angle) -> PyResult<ClosedLoop> {
        let tol = Tol::witness();
        self.0
            .clone()
            .angle(theta.0.radians(), tol)
            .map(ClosedLoop::drawn)
            .map_err(|err| path_err(py, &err))
    }

    /// Bind the seam direction as exact components.
    fn toward(&self, py: Python<'_>, dx: f64, dy: f64) -> PyResult<ClosedLoop> {
        let tol = Tol::witness();
        self.0
            .clone()
            .toward(dx, dy, tol)
            .map(ClosedLoop::drawn)
            .map_err(|err| path_err(py, &err))
    }
}

/// The fillet off `$from` from the tip `$path`, onto each side there is.
/// `$line` and `$arc` are the rounds onto a line and onto an arc, each
/// read only where it is used.
macro_rules! fillet_onto {
    ($py:expr, $path:expr, $from:expr, ($line:expr, $arc:expr), $to:expr) => {{
        let (path, from, tol) = ($path, $from, Tol::witness());
        match $to {
            FilletTo::Along(Along(p, dir)) => out_point(
                $py,
                path.fillet_one(from, $line?, pf::Line::along((p, dir.0)), tol),
            ),
            FilletTo::EndsAt(EndsAt(end)) => match end {
                ArrivingEnd::Point(p, dir) => {
                    let to = pf::Line::ends_at((p, dir.0));
                    out_point($py, path.fillet_one(from, $line?, to, tol))
                }
                ArrivingEnd::Start(dir) => {
                    let to = pf::Line::ends_at(pf::Start.arrives(dir.0));
                    out_closed($py, path.fillet_one(from, $line?, to, tol))
                }
                ArrivingEnd::StartArriving => {
                    let to = pf::Line::ends_at(pf::Start.arrives_tangent());
                    out_closed($py, path.fillet_one(from, $line?, to, tol))
                }
            },
            FilletTo::Center(Center { c, winding, p }) => {
                let winding = winding.to_kernel();
                leg_ending!($py, p, |p| path.fillet_one(
                    from,
                    $arc?,
                    pf::Arc::center(c, winding, p),
                    tol
                ))
            }
            FilletTo::Radius(ArrivingRadius { spec, at, dir }) => {
                let spec = spec.to_kernel();
                let to = pf::Arc::radius(spec.r, spec.side, at, dir.0);
                out_point($py, path.fillet_one(from, $arc?, to, tol))
            }
            FilletTo::Via(ArrivingVia { q, end }) => match end {
                ArrivingEnd::Point(p, dir) => {
                    let to = pf::Arc::via(q, (p, dir.0));
                    out_point($py, path.fillet_one(from, $arc?, to, tol))
                }
                ArrivingEnd::Start(dir) => {
                    let to = pf::Arc::via(q, pf::Start.arrives(dir.0));
                    out_closed($py, path.fillet_one(from, $arc?, to, tol))
                }
                ArrivingEnd::StartArriving => {
                    let to = pf::Arc::via(q, pf::Start.arrives_tangent());
                    out_closed($py, path.fillet_one(from, $arc?, to, tol))
                }
            },
        }
    }};
}

/// The fillet off the arc `$from`, whose round has a side whatever it
/// arrives on.
macro_rules! fillet_off_arc {
    ($py:expr, $path:expr, $from:expr, $round:expr, $to:expr) => {{
        let round: Round = $round;
        fillet_onto!(
            $py,
            $path,
            $from,
            (round.beside_an_arc(), round.beside_an_arc()),
            $to
        )
    }};
}

/// `fillet_one` from the directed tip `$path`, in either of its rows.
macro_rules! directed_fillet {
    ($py:expr, $path:expr, $from:expr, $round:expr, $to:expr) => {{
        let (path, round) = ($path, $round);
        match $from {
            FromDirected::Ahead(_) => fillet_onto!(
                $py,
                path,
                pf::Ahead,
                (round.between_lines(), round.beside_an_arc()),
                $to
            ),
            FromDirected::Aimed(from) => {
                point_incoming!($py, from, |from| fillet_off_arc!(
                    $py,
                    path.clone(),
                    from,
                    round,
                    $to
                ))
            }
            FromDirected::Heads(from) => {
                directed_incoming!($py, from, |from| fillet_off_arc!(
                    $py,
                    path.clone(),
                    from,
                    round,
                    $to
                ))
            }
        }
    }};
}

/// `Ahead` from a tip with no direction, which has no ray.
fn ahead_of_nothing() -> PyErr {
    pyo3::exceptions::PyTypeError::new_err(
        "`Ahead` runs along the bound direction, and none is bound here. Recourse: give a \
         direction first (`angle` or `toward`)",
    )
}

/// The ARRIVAL half of a fused verb: one arm per admissible arrival
/// mode, each re-typing the boundary value as the kernel spec its row
/// takes and boxing the state that mode completes into.
macro_rules! arrival {
    ($py:expr, $spec2:expr, |$s:ident| $call:expr) => {
        match $spec2 {
            ArrivalSpec::Center(Center {
                c,
                winding,
                p: Tgt::Point(t),
            }) => {
                let $s = pf::Center {
                    c,
                    winding: winding.to_kernel(),
                    p: t,
                };
                out_point($py, $call)
            }
            ArrivalSpec::Center(Center {
                c,
                winding,
                p: Tgt::Start,
            }) => {
                let $s = pf::Center {
                    c,
                    winding: winding.to_kernel(),
                    p: pf::Start,
                };
                out_closed($py, $call)
            }
            ArrivalSpec::Center(Center {
                c,
                winding,
                p: Tgt::StartArriving,
            }) => {
                let $s = pf::Center {
                    c,
                    winding: winding.to_kernel(),
                    p: pf::Start.arrives_tangent(),
                };
                out_closed($py, $call)
            }
            ArrivalSpec::Radius(spec) => {
                let $s = spec.to_kernel();
                match $call {
                    Ok(a) => Ok(Py::new($py, PathRadiusArrival(a))?.into_any()),
                    Err(err) => Err(path_err($py, &err)),
                }
            }
            ArrivalSpec::Via(Via {
                q,
                p: Tgt::Point(t),
            }) => {
                let $s = pf::Via { q, p: t };
                match $call {
                    Ok(a) => Ok(Py::new($py, PathViaArrival(a))?.into_any()),
                    Err(err) => Err(path_err($py, &err)),
                }
            }
            ArrivalSpec::Via(Via { q, p: Tgt::Start }) => {
                let $s = pf::Via { q, p: pf::Start };
                match $call {
                    Ok(a) => Ok(Py::new($py, PathViaArrivalStart(a))?.into_any()),
                    Err(err) => Err(path_err($py, &err)),
                }
            }
            ArrivalSpec::Via(Via {
                q,
                p: Tgt::StartArriving,
            }) => {
                let $s = pf::Via {
                    q,
                    p: pf::Start.arrives_tangent(),
                };
                out_closed($py, $call)
            }
        }
    };
}

/// A fused verb's INCOMING half from a point tip: the self-aiming
/// modes, whose `p` is the incoming side's own anchor.
macro_rules! point_incoming {
    ($py:expr, $spec:expr, |$s:ident| $call:expr) => {
        match $spec {
            PointSpec::Bulge(Bulge {
                p: Tgt::Point(t),
                b,
            }) => {
                let $s = pf::Bulge { p: t, b };
                $call
            }
            PointSpec::Via(Via {
                q,
                p: Tgt::Point(t),
            }) => {
                let $s = pf::Via { q, p: t };
                $call
            }
            PointSpec::Center(Center {
                c,
                winding,
                p: Tgt::Point(t),
            }) => {
                let $s = pf::Center {
                    c,
                    winding: winding.to_kernel(),
                    p: t,
                };
                $call
            }
            _ => return Err(incoming_needs_anchor($py)),
        }
    };
}

/// The endpoint-free pair off a directed tip, which derives its own
/// endpoint from the bound departure.
macro_rules! tangent_incoming {
    ($spec:expr, |$s:ident| $call:expr) => {
        match $spec {
            TangentSpec::Sweep(spec) => {
                let $s = spec.to_kernel();
                $call
            }
            TangentSpec::ArcLen(spec) => {
                let $s = spec.to_kernel();
                $call
            }
        }
    };
}

/// A fused verb's INCOMING half from a directed tip.
macro_rules! directed_incoming {
    ($py:expr, $spec:expr, |$s:ident| $call:expr) => {
        match $spec {
            DirectedIncomingSpec::Sweep(spec) => {
                let $s = spec.to_kernel();
                $call
            }
            DirectedIncomingSpec::ArcLen(spec) => {
                let $s = spec.to_kernel();
                $call
            }
            DirectedIncomingSpec::End(End { p: Tgt::Point(p) }) => {
                let $s = pf::End { p };
                $call
            }
            DirectedIncomingSpec::Radius(spec) => {
                let $s = spec.to_kernel();
                $call
            }
            DirectedIncomingSpec::End(_) => return Err(incoming_needs_anchor($py)),
        }
    };
}

/// A leg that ends at the target `$p`, which `$call` reads as `$t`: a
/// point leaves the tip there, and `Start` closes.
macro_rules! leg_ending {
    ($py:expr, $p:expr, |$t:ident| $call:expr) => {
        match $p {
            Tgt::Point($t) => out_point($py, $call),
            Tgt::Start => {
                let $t = pf::Start;
                out_closed($py, $call)
            }
            Tgt::StartArriving => {
                let $t = pf::Start.arrives_tangent();
                out_closed($py, $call)
            }
        }
    };
}

/// `arc_to` in a mode that fixes its own departure, from the tip `$path`
/// in any of its rows.
macro_rules! self_aiming_leg {
    ($py:expr, $path:expr, $spec:expr) => {{
        let (path, tol) = ($path, Tol::witness());
        match $spec {
            PointSpec::Bulge(Bulge { p, b }) => {
                leg_ending!($py, p, |p| path.arc_to(pf::Bulge { p, b }, tol))
            }
            PointSpec::Via(Via { q, p }) => {
                leg_ending!($py, p, |p| path.arc_to(pf::Via { q, p }, tol))
            }
            PointSpec::Center(Center { c, winding, p }) => {
                let winding = winding.to_kernel();
                leg_ending!($py, p, |p| path.arc_to(pf::Center { c, winding, p }, tol))
            }
        }
    }};
}

/// `arc_to` from the directed tip `$path`, in either of its rows.
macro_rules! directed_leg {
    ($py:expr, $path:expr, $spec:expr) => {{
        let (path, tol) = ($path, Tol::witness());
        match $spec {
            DirectedSpec::Bulge(spec) => self_aiming_leg!($py, path, PointSpec::Bulge(spec)),
            DirectedSpec::Via(spec) => self_aiming_leg!($py, path, PointSpec::Via(spec)),
            DirectedSpec::Center(spec) => self_aiming_leg!($py, path, PointSpec::Center(spec)),
            DirectedSpec::Sweep(spec) => {
                let free = TangentSpec::Sweep(spec);
                out_point($py, tangent_incoming!(free, |s| path.arc_to(s, tol)))
            }
            DirectedSpec::ArcLen(spec) => {
                let free = TangentSpec::ArcLen(spec);
                out_point($py, tangent_incoming!(free, |s| path.arc_to(s, tol)))
            }
            DirectedSpec::End(End { p }) => {
                leg_ending!($py, p, |p| path.arc_to(pf::End { p }, tol))
            }
        }
    }};
}

/// `ellipse_to` from the tip `$path`, in either of its rows.
macro_rules! ellipse_leg {
    ($py:expr, $path:expr, $spec:expr) => {{
        let (path, spec, tol) = ($path, $spec, Tol::witness());
        leg_ending!($py, spec.p, |p| path.ellipse_to(spec.ending(p), tol))
    }};
}

/// `arc_onto` `$target`, from the tip `$path` in any of its rows.
macro_rules! onto_leg {
    ($py:expr, $path:expr, $target:expr) => {{
        let (path, tol) = ($path, Tol::witness());
        match $target {
            OntoTarget::Point(p, dir) => out_point($py, path.arc_onto((pt(p), dir.0), tol)),
            OntoTarget::Start(StartArrives(dir)) => {
                out_closed($py, path.arc_onto(pf::Start.arrives(dir.0), tol))
            }
            OntoTarget::StartArriving(_) => {
                out_closed($py, path.arc_onto(pf::Start.arrives_tangent(), tol))
            }
        }
    }};
}

/// The straight leg to `$target`, off one position-holding state.
macro_rules! line_leg {
    ($py:expr, $path:expr, $target:expr) => {{
        let (path, tol) = ($path, Tol::witness());
        match $target {
            PyTarget::Point(p) => out_point($py, path.line_to(pt(p), tol)),
            PyTarget::Start(_) => out_closed($py, path.line_to(pf::Start, tol)),
            PyTarget::StartArriving(_) => {
                out_closed($py, path.line_to(pf::Start.arrives_tangent(), tol))
            }
        }
    }};
}

/// A `Point` state = {position}: the two flavors Rust distinguishes by
/// type, written once.
///
/// Both flavors get the same director pair, legs and fused verbs; the
/// directed flavor adds what only an incoming tangent can answer.
/// The macro generates the whole `#[pymethods]` block, because a
/// `macro_rules!` invocation INSIDE one would not be expanded before
/// PyO3 reads the impl.
macro_rules! point_state {
    ($cls:ident, $flavor:ident, $state:ident, $doc:literal, { $($extra:tt)* }) => {
        #[doc = $doc]
        #[pyclass(frozen, module = "pncad")]
        pub(crate) struct $cls(Path<HasPos<$flavor>, NoAng>);

        #[pymethods]
        impl $cls {
            /// The handle of the step the verb that produced this state
            /// recorded: what `Doc.step` and `Doc.piece` bind in a
            /// profile.
            #[getter]
            fn step(&self) -> AuthoredStep {
                last_step(self.0.recorded())
            }

            /// Bind the outgoing direction (`Point -> Directed`).
            fn angle(&self, py: Python<'_>, theta: Angle) -> PyResult<PathDirected> {
                let tol = Tol::witness();
                self.0
                    .clone()
                    .angle(theta.0.radians(), tol)
                    .map(|d| PathDirected(Directed::$flavor(d)))
                    .map_err(|err| path_err(py, &err))
            }

            /// Bind the outgoing direction as exact components.
            fn toward(&self, py: Python<'_>, dx: f64, dy: f64) -> PyResult<PathDirected> {
                let tol = Tol::witness();
                self.0
                    .clone()
                    .toward(dx, dy, tol)
                    .map(|d| PathDirected(Directed::$flavor(d)))
                    .map_err(|err| path_err(py, &err))
            }

            /// A straight leg to `target`.
        fn line_to(&self, py: Python<'_>, target: PyTarget) -> PyResult<Py<PyAny>> {
            line_leg!(py, self.0.clone(), target)
        }

        /// The SHARP arc leg, one verb over the self-aiming modes:
        /// `Bulge(p, b)` chord-relative, `Via(q, p)` through a point,
        /// `Center(c, winding, p)` about a centre. `p=Start` closes;
        /// `Bulge(Start.arrives_tangent(), b)` closes declaring the seam.
        fn arc_to(&self, py: Python<'_>, spec: PointArg) -> PyResult<Py<PyAny>> {
            let spec = spec.aimed(pf::Verb::ArcTo, pf::TipState::$state)?;
            self_aiming_leg!(py, self.0.clone(), spec)
        }

        /// An arc of an ellipse, a circle stretched along one direction:
        /// `Stretched(c, along, factor, winding, p)`. `p=Start` closes.
        fn ellipse_to(&self, py: Python<'_>, spec: Stretched) -> PyResult<Py<PyAny>> {
            ellipse_leg!(py, self.0.clone(), spec)
        }

        /// The arc to `target` known by how it ARRIVES — the
        /// mirror of `arc_to(End(p))`: `(p, direction)`, or
        /// `Start(direction)` to close, the direction `toward(dx, dy)` or
        /// `angle(theta)`. The departure is derived and
        /// junction-checked. `Start.arrives_tangent()` closes along
        /// `Start`'s own direction.
        fn arc_onto(&self, py: Python<'_>, target: OntoTarget) -> PyResult<Py<PyAny>> {
            onto_leg!(py, self.0.clone(), target)
        }

        /// The fillet between two sides, both written here: off the arc
        /// `from_`, which fixes its own departure, onto `to`, a `Line` or
        /// an `Arc`. `round` is `Radius(r, side)`, `side` being the way
        /// the path turns at the corner.
        #[pyo3(signature = (from_, round, to, /))]
        fn fillet_one(
            &self,
            py: Python<'_>,
            from_: FromPoint,
            round: Round,
            to: FilletTo,
        ) -> PyResult<Py<PyAny>> {
            let from = match from_ {
                FromPoint::Arc(from) => from.aimed(pf::Verb::FilletOne, pf::TipState::$state)?,
                FromPoint::Ahead(_) => return Err(ahead_of_nothing()),
            };
            let path = self.0.clone();
            point_incoming!(py, from, |from| fillet_off_arc!(
                py,
                path.clone(),
                from,
                round,
                to
            ))
        }

        /// The FUSED verb: author the incoming arc (mode per `spec`,
        /// its `p` the incoming side's anchor) and fillet off it in
        /// ONE act — the arc and the trim that shapes it are one
        /// authoring decision, so they are one call. Line arrival.
        fn arc_fillet(
            &self,
            py: Python<'_>,
            spec: PointArg,
            radius: Length,
        ) -> PyResult<PathOpen> {
            let spec = spec.aimed(pf::Verb::ArcFillet, pf::TipState::$state)?;
            let tol = Tol::witness();
            let path = self.0.clone();
            let r = radius.0.meters();
            let out = point_incoming!(py, spec, |s| path.arc_fillet(s, r, tol));
            out.map(PathOpen).map_err(|err| path_err(py, &err))
        }

        /// The fused verb with an ARC arrival too: the arrival's own
        /// mode decides what the chain becomes (a `Center` anchor
        /// lands at a directed point, `Center(p=Start)` closes,
        /// `Radius` and `Via` await their binders).
        fn arc_fillet_arc(
            &self,
            py: Python<'_>,
            spec: PointArg,
            radius: Length,
            spec2: ArrivalSpec,
        ) -> PyResult<Py<PyAny>> {
            let spec = spec.aimed(pf::Verb::ArcFilletArc, pf::TipState::$state)?;
            let tol = Tol::witness();
            let path = self.0.clone();
            let r = radius.0.meters();
            point_incoming!(py, spec, |si| arrival!(py, spec2, |s2| path
                .clone()
                .arc_fillet_arc(si, r, s2, tol)))
        }

            $($extra)*
        }
    };
}

point_state!(
    PathPoint,
    Plain,
    PlainPoint,
    "A plain point: position bound, no incoming carrier — the entry \
     point, or a fillet arrival stopped at its anchor.\n\n\
     `.tangent()` is absent here, and that absence is what makes \
     \"fillets sit between defined geometry\" structural rather than a \
     rule: a plain point has no direction to inherit.",
    {}
);

point_state!(
    PathDirectedPoint,
    WithIncoming,
    DirectedPoint,
    "A leg end: position bound, and the leg's incoming end tangent \
     available as read-only intrinsic data.\n\n\
     The incoming direction is never a slot — it is settable by \
     nothing, and consultable by `.tangent()`, `.turn()` and the \
     junction check.",
    {
        /// Re-use the incoming end tangent as the departure — exact by
        /// construction — and DECLARE the joint tangent on lowering.
        fn tangent(&self) -> PathDirected {
            PathDirected(Directed::WithIncoming(self.0.clone().tangent()))
        }

        /// Depart along the REVERSE of the incoming end tangent, and
        /// DECLARE the reverse-tangent joint on lowering — the
        /// wedge-0/2π authoring door. A junction merely authored
        /// within ε_input of the reverse is still `JunctionCusp`: the
        /// declaration is this verb, never a value.
        fn cusp(&self) -> PathDirected {
            PathDirected(Directed::WithIncoming(self.0.clone().cusp()))
        }

        /// Depart at the incoming tangent rotated by `delta`. A zero
        /// turn lands in the tangent band and refuses (use
        /// `tangent()`); a half turn refuses as a cusp (use `cusp()`).
        fn turn(&self, py: Python<'_>, delta: Angle) -> PyResult<PathDirected> {
            let tol = Tol::witness();
            self.0
                .clone()
                .turn(delta.0.radians(), tol)
                .map(|d| PathDirected(Directed::WithIncoming(d)))
                .map_err(|err| path_err(py, &err))
        }

        /// End the path here, OPEN: the chain lowers as it stands, its
        /// last leg ending at this tip. A leg end is the one state that
        /// ends a path; `Node.path` makes the result a document node.
        fn end(&self, py: Python<'_>) -> PyResult<OpenPath> {
            self.0
                .clone()
                .end(Tol::witness())
                .map(OpenPath)
                .map_err(|err| path_err(py, &err))
        }
    }
);

// ------------------------------------------------------------------
// The entry
// ------------------------------------------------------------------

/// Starts a chain at `p`, its first vertex: a plain point, whose first
/// direction follows it (`.angle`, `.toward`) or is the one a
/// self-aiming leg leaves along.
#[pyfunction]
fn start(p: (Length, Length)) -> PathPoint {
    PathPoint(pf::start(pt(p)))
}

/// The entry of a chain whose first side is an arc that a fillet trims,
/// which names the chain's first point itself. Every other chain begins
/// with `start(p)`.
///
/// `Open` is a token, not a value you construct.
#[pyclass(frozen, module = "pncad")]
pub(crate) struct Open;

#[pymethods]
impl Open {
    /// The ENTRY fused verb: author the entry side ON an arc carrier
    /// — the spec's `p` is the entry anchor and the direction is the
    /// carrier's tangent there, derived rather than authored — and
    /// open a fillet of `radius` off it. Line arrival.
    #[staticmethod]
    fn arc_fillet(py: Python<'_>, spec: Center, radius: Length) -> PyResult<PathOpen> {
        let tol = Tol::witness();
        let Tgt::Point(p) = spec.p else {
            return Err(incoming_needs_anchor(py));
        };
        pf::Open
            .arc_fillet(
                pf::Center {
                    c: spec.c,
                    winding: spec.winding.to_kernel(),
                    p,
                },
                radius.0.meters(),
                tol,
            )
            .map(PathOpen)
            .map_err(|err| path_err(py, &err))
    }

    /// The entry fused verb with an ARC arrival.
    #[staticmethod]
    fn arc_fillet_arc(
        py: Python<'_>,
        spec: Center,
        radius: Length,
        spec2: ArrivalSpec,
    ) -> PyResult<Py<PyAny>> {
        let tol = Tol::witness();
        let Tgt::Point(p) = spec.p else {
            return Err(incoming_needs_anchor(py));
        };
        let si = pf::Center {
            c: spec.c,
            winding: spec.winding.to_kernel(),
            p,
        };
        let r = radius.0.meters();
        arrival!(py, spec2, |s2| pf::Open.arc_fillet_arc(si, r, s2, tol))
    }
}

// ------------------------------------------------------------------
// PathOpen = {} — a fillet's arrival side
// ------------------------------------------------------------------

/// A fillet's freshly opened arrival side: nothing bound, in either
/// order, and `Start` reachable because the entry is behind us.
#[pyclass(frozen, module = "pncad")]
pub(crate) struct PathOpen(Path<NoPos, NoAng>);

#[pymethods]
impl PathOpen {
    /// The handle of the step the verb that produced this state
    /// recorded: what `Doc.step` and `Doc.piece` bind in a profile.
    #[getter]
    fn step(&self) -> AuthoredStep {
        last_step(self.0.recorded())
    }

    /// Bind the arrival side's anchor — a real on-path point.
    fn at(&self, py: Python<'_>, p: (Length, Length)) -> PyResult<PathPoint> {
        let tol = Tol::witness();
        self.0
            .clone()
            .at(pt(p), tol)
            .map(PathPoint)
            .map_err(|err| path_err(py, &err))
    }

    /// Bind the arrival direction (angle-first order).
    fn angle(&self, py: Python<'_>, theta: Angle) -> PyResult<PathAngle> {
        let tol = Tol::witness();
        self.0
            .clone()
            .angle(theta.0.radians(), tol)
            .map(PathAngle)
            .map_err(|err| path_err(py, &err))
    }

    /// Bind the arrival direction as exact components.
    fn toward(&self, py: Python<'_>, dx: f64, dy: f64) -> PyResult<PathAngle> {
        let tol = Tol::witness();
        self.0
            .clone()
            .toward(dx, dy, tol)
            .map(PathAngle)
            .map_err(|err| path_err(py, &err))
    }

    /// The SEAM FILLET close: the fillet arc becomes the closing
    /// segment and the entry vertex is retrimmed. Both carriers are
    /// bound, nothing is pending, the loop is closed.
    fn to(&self, py: Python<'_>, target: StartToken) -> PyResult<ClosedLoop> {
        let tol = Tol::witness();
        let _ = target;
        self.0
            .clone()
            .to(pf::Start, tol)
            .map(ClosedLoop::drawn)
            .map_err(|err| path_err(py, &err))
    }
}

// ------------------------------------------------------------------
// Angle = {angle}
// ------------------------------------------------------------------

/// Direction bound, position pending. Its only continuations bind the
/// position: `.at(p)` leaves the side open past its anchor, `.to(p)`
/// ENDS the side there.
#[pyclass(frozen, module = "pncad")]
pub(crate) struct PathAngle(Path<NoPos, HasAng>);

#[pymethods]
impl PathAngle {
    /// The handle of the step the verb that produced this state
    /// recorded: what `Doc.step` and `Doc.piece` bind in a profile.
    #[getter]
    fn step(&self) -> AuthoredStep {
        last_step(self.0.recorded())
    }

    /// Bind the position, leaving the side Directed and continuable.
    /// On a fillet arrival this completes both carriers, so the
    /// corner construction and the anchor-fit gates run HERE.
    fn at(&self, py: Python<'_>, p: (Length, Length)) -> PyResult<PathDirected> {
        let tol = Tol::witness();
        self.0
            .clone()
            .at(pt(p), tol)
            .map(|d| PathDirected(Directed::Plain(d)))
            .map_err(|err| path_err(py, &err))
    }

    /// The FAR-END anchor: bind the arrival side's position and END
    /// the side there, at the authored far vertex.
    fn to(&self, py: Python<'_>, anchor: (Length, Length)) -> PyResult<PathDirectedPoint> {
        let tol = Tol::witness();
        self.0
            .clone()
            .to(pt(anchor), tol)
            .map(PathDirectedPoint)
            .map_err(|err| path_err(py, &err))
    }
}

// ------------------------------------------------------------------
// Directed = {position, angle}
// ------------------------------------------------------------------

/// Which position the bound direction sits on. Rust distinguishes the
/// two by type but gives them their methods through ONE impl generic
/// over the flavor, so the method SETS are equal and one Python class
/// is the faithful mirror; this enum is the phantom parameter, erased.
enum Directed {
    Plain(Path<HasPos<Plain>, HasAng>),
    WithIncoming(Path<HasPos<WithIncoming>, HasAng>),
}

/// Both bits bound — the only state legs and `fillet` consume.
///
/// The outgoing angle is a slot filled at most once, so there is no
/// second director here: `angle`, `toward`, `tangent` and `turn` are
/// absent, and a double director is an `AttributeError`.
#[pyclass(frozen, module = "pncad")]
pub(crate) struct PathDirected(Directed);

#[pymethods]
impl PathDirected {
    /// The handle of the step the verb that produced this state
    /// recorded: what `Doc.step` and `Doc.piece` bind in a profile.
    #[getter]
    fn step(&self) -> AuthoredStep {
        match &self.0 {
            Directed::Plain(p) => last_step(p.recorded()),
            Directed::WithIncoming(p) => last_step(p.recorded()),
        }
    }

    /// A straight leg of the given length along the bound direction.
    fn line(&self, py: Python<'_>, len: Length) -> PyResult<PathDirectedPoint> {
        let tol = Tol::witness();
        let out = match &self.0 {
            Directed::Plain(p) => p.clone().line(len.0.meters(), tol),
            Directed::WithIncoming(p) => p.clone().line(len.0.meters(), tol),
        };
        out.map(PathDirectedPoint).map_err(|err| path_err(py, &err))
    }

    /// The same leg to `target`, which must lie on the bound direction's
    /// ray: `.tangent().line_to(...)` is a straight continuation.
    fn line_to(&self, py: Python<'_>, target: PyTarget) -> PyResult<Py<PyAny>> {
        match &self.0 {
            Directed::Plain(p) => line_leg!(py, p.clone(), target),
            Directed::WithIncoming(p) => line_leg!(py, p.clone(), target),
        }
    }

    /// Open a fillet of radius `radius`: this side's departure ray is
    /// consumed, and the arrival side opens unbound.
    ///
    /// The corner is never authored — it exists only as the carrier
    /// intersection, and the arc is fitted there and trims both sides
    /// once the arrival is Directed too.
    fn fillet(&self, py: Python<'_>, radius: Length) -> PyResult<PathOpen> {
        let tol = Tol::witness();
        let out = match &self.0 {
            Directed::Plain(p) => p.clone().fillet(radius.0.meters(), tol),
            Directed::WithIncoming(p) => p.clone().fillet(radius.0.meters(), tol),
        };
        out.map(PathOpen).map_err(|err| path_err(py, &err))
    }

    /// Open a fillet with an ARC arrival: line incoming (this side's
    /// departure ray), the arrival carrier authored by `spec`.
    fn fillet_arc(&self, py: Python<'_>, radius: Length, spec: ArrivalSpec) -> PyResult<Py<PyAny>> {
        let tol = Tol::witness();
        let r = radius.0.meters();
        match &self.0 {
            Directed::Plain(p) => {
                let path = p.clone();
                arrival!(py, spec, |s| path.clone().fillet_arc(r, s, tol))
            }
            Directed::WithIncoming(p) => {
                let path = p.clone();
                arrival!(py, spec, |s| path.clone().fillet_arc(r, s, tol))
            }
        }
    }

    /// The SHARP arc leg from a bound direction. `Sweep` and `ArcLen`,
    /// the arc analogs of `line(len)`, and `End(p)` leave along it, the
    /// endpoint or the shape DERIVED. `Bulge`, `Via` and `Center` fix
    /// their own departure, and raise `departure_off_direction` where it
    /// is off the bound one. `p=Start` closes.
    fn arc_to(&self, py: Python<'_>, spec: DirectedSpec) -> PyResult<Py<PyAny>> {
        match &self.0 {
            Directed::Plain(p) => directed_leg!(py, p.clone(), spec),
            Directed::WithIncoming(p) => directed_leg!(py, p.clone(), spec),
        }
    }

    /// The fused verb from a bound direction: author the incoming arc
    /// and fillet off it in one act. The arc is an endpoint-free mode's,
    /// `End(p)`'s run on past `p`, or with `Radius` the circle tangent
    /// to the direction at the tip.
    fn arc_fillet(
        &self,
        py: Python<'_>,
        spec: DirectedIncomingSpec,
        radius: Length,
    ) -> PyResult<PathOpen> {
        let tol = Tol::witness();
        let r = radius.0.meters();
        let out = match &self.0 {
            Directed::Plain(p) => {
                let path = p.clone();
                directed_incoming!(py, spec, |s| path.arc_fillet(s, r, tol))
            }
            Directed::WithIncoming(p) => {
                let path = p.clone();
                directed_incoming!(py, spec, |s| path.arc_fillet(s, r, tol))
            }
        };
        out.map(PathOpen).map_err(|err| path_err(py, &err))
    }

    /// The fused verb with an arc arrival too.
    fn arc_fillet_arc(
        &self,
        py: Python<'_>,
        spec: DirectedIncomingSpec,
        radius: Length,
        spec2: ArrivalSpec,
    ) -> PyResult<Py<PyAny>> {
        let tol = Tol::witness();
        let r = radius.0.meters();
        match &self.0 {
            Directed::Plain(p) => {
                let path = p.clone();
                directed_incoming!(py, spec, |si| arrival!(py, spec2, |s2| path
                    .clone()
                    .arc_fillet_arc(si, r, s2, tol)))
            }
            Directed::WithIncoming(p) => {
                let path = p.clone();
                directed_incoming!(py, spec, |si| arrival!(py, spec2, |s2| path
                    .clone()
                    .arc_fillet_arc(si, r, s2, tol)))
            }
        }
    }

    /// The fillet between two sides, both written here: from `Ahead`, the
    /// ray along the bound direction, or off the arc `from_`, onto `to`, a
    /// `Line` or an `Arc`. `round` is a length between two straight sides,
    /// and where a side is an arc `Radius(r, side)`, `side` being the way
    /// the path turns at the corner.
    #[pyo3(signature = (from_, round, to, /))]
    fn fillet_one(
        &self,
        py: Python<'_>,
        from_: FromDirected,
        round: Round,
        to: FilletTo,
    ) -> PyResult<Py<PyAny>> {
        match &self.0 {
            Directed::Plain(p) => directed_fillet!(py, p.clone(), from_, round, to),
            Directed::WithIncoming(p) => directed_fillet!(py, p.clone(), from_, round, to),
        }
    }

    /// The arc to `target` known by how it ARRIVES, its derived
    /// departure CHECKED against the bound direction.
    fn arc_onto(&self, py: Python<'_>, target: OntoTarget) -> PyResult<Py<PyAny>> {
        match &self.0 {
            Directed::Plain(p) => onto_leg!(py, p.clone(), target),
            Directed::WithIncoming(p) => onto_leg!(py, p.clone(), target),
        }
    }

    /// The ellipse arc `spec` draws, its own departure checked against
    /// the bound direction: `.tangent().ellipse_to(...)` is a smooth
    /// joint into one.
    fn ellipse_to(&self, py: Python<'_>, spec: Stretched) -> PyResult<Py<PyAny>> {
        match &self.0 {
            Directed::Plain(p) => ellipse_leg!(py, p.clone(), spec),
            Directed::WithIncoming(p) => ellipse_leg!(py, p.clone(), spec),
        }
    }
}

// ------------------------------------------------------------------
// The complete-loop program forms
// ------------------------------------------------------------------

/// The argument written at a length role of a complete-loop form.
fn length(py: Python<'_>, arg: &SlotArg) -> PyResult<d::Formula> {
    arg.formula(py, d::Dimension::Length)
}

/// The circle primitive: a one-step COMPLETE-LOOP program form, not a
/// chain — `circle(centre, r)` IS the whole loop, so there is nothing
/// to continue, close or bind, and it authors NO seam.
///
/// Written in lengths, the kernel draws it here and refuses where it is
/// called. With a formula or a variable among its arguments it is the
/// document's `LoopProgram::Circle`, drawn when the document evaluates
/// it; each argument is checked against its slot where the loop enters
/// a profile.
#[pyfunction]
fn circle(py: Python<'_>, centre: (SlotArg, SlotArg), radius: SlotArg) -> PyResult<ClosedLoop> {
    if let (SlotArg::Length(x), SlotArg::Length(y), SlotArg::Length(r)) =
        (&centre.0, &centre.1, &radius)
    {
        let tol = Tol::witness();
        return pf::circle(pt((*x, *y)), r.0.meters(), tol)
            .map(ClosedLoop::drawn)
            .map_err(|err| path_err(py, &err));
    }
    Ok(ClosedLoop(Loop::Written(d::LoopProgram::Circle {
        centre: [length(py, &centre.0)?, length(py, &centre.1)?],
        radius: length(py, &radius)?,
    })))
}

/// The declared-subdivision closed carrier: one circle authored WITH
/// its seam structure — `n` arcs of equal sweep, the first vertex at
/// `phase` from the +x axis, counterclockwise.
///
/// `n` is a STRUCTURAL count and crosses as a plain integer, because
/// that is the type the kernel door takes; a negative one is refused
/// by the boundary extraction itself. The other arguments are read as
/// [`circle`]'s are.
#[pyfunction]
fn circle_split(
    py: Python<'_>,
    centre: (SlotArg, SlotArg),
    radius: SlotArg,
    n: u32,
    phase: SlotArg,
) -> PyResult<ClosedLoop> {
    if let (SlotArg::Length(x), SlotArg::Length(y), SlotArg::Length(r), SlotArg::Angle(a)) =
        (&centre.0, &centre.1, &radius, &phase)
    {
        let tol = Tol::witness();
        return pf::circle_split(pt((*x, *y)), r.0.meters(), n as usize, a.0.radians(), tol)
            .map(ClosedLoop::drawn)
            .map_err(|err| path_err(py, &err));
    }
    Ok(ClosedLoop(Loop::Written(d::LoopProgram::CircleSplit {
        centre: [length(py, &centre.0)?, length(py, &centre.1)?],
        radius: length(py, &radius)?,
        n,
        phase: phase.formula(py, d::Dimension::Angle)?,
    })))
}

/// The argument written at a direction's role: a number, whole or not.
/// `None` for a variable or a formula, and for a value that is no plain
/// number, which its slot refuses.
fn number(arg: &SlotArg) -> Option<f64> {
    match arg {
        SlotArg::Scalar(x) => Some(*x),
        #[allow(clippy::cast_precision_loss, reason = "as Python's own `float(n)`")]
        SlotArg::Count(n) => Some(*n as f64),
        _ => None,
    }
}

/// The whole ellipse as written: a one-step COMPLETE-LOOP program form
/// that keeps its centre, the direction its first semi-axis `a` lies
/// along, read by its ratio alone, and its two semi-axes, `a` along it
/// and `b` across it, either the longer. It lowers to one full turn
/// counterclockwise at the end of `a`, its piece 0. Its arguments are
/// read as [`circle`]'s are, the direction's as numbers.
#[pyfunction]
fn ellipse(
    py: Python<'_>,
    centre: (SlotArg, SlotArg),
    along: (SlotArg, SlotArg),
    a: SlotArg,
    b: SlotArg,
) -> PyResult<ClosedLoop> {
    let ratio = (number(&along.0), number(&along.1));
    if let (
        SlotArg::Length(x),
        SlotArg::Length(y),
        (Some(dx), Some(dy)),
        SlotArg::Length(a),
        SlotArg::Length(b),
    ) = (&centre.0, &centre.1, ratio, &a, &b)
    {
        let tol = Tol::witness();
        let (centre, along) = (pt((*x, *y)), Vec2::new(dx, dy));
        return pf::ellipse(centre, along, a.0.meters(), b.0.meters(), tol)
            .map(ClosedLoop::drawn)
            .map_err(|err| path_err(py, &err));
    }
    let scalar = |arg: &SlotArg| match number(arg) {
        Some(x) => SlotArg::Scalar(x).formula(py, d::Dimension::Scalar),
        None => arg.formula(py, d::Dimension::Scalar),
    };
    Ok(ClosedLoop(Loop::Written(d::LoopProgram::Ellipse {
        centre: [length(py, &centre.0)?, length(py, &centre.1)?],
        along: [scalar(&along.0)?, scalar(&along.1)?],
        a: length(py, &a)?,
        b: length(py, &b)?,
    })))
}

/// The axis-aligned rectangle as written: a one-step COMPLETE-LOOP
/// program form that keeps its centre, width and height, lowering to
/// four legs counterclockwise from the lower-left corner, its seam at
/// that corner. Its sides are pieces 0..3: bottom, right, top, left.
/// Its arguments are read as [`circle`]'s are.
#[pyfunction]
fn rectangle(
    py: Python<'_>,
    centre: (SlotArg, SlotArg),
    width: SlotArg,
    height: SlotArg,
) -> PyResult<ClosedLoop> {
    if let (SlotArg::Length(x), SlotArg::Length(y), SlotArg::Length(w), SlotArg::Length(h)) =
        (&centre.0, &centre.1, &width, &height)
    {
        let tol = Tol::witness();
        return pf::rectangle(pt((*x, *y)), w.0.meters(), h.0.meters(), tol)
            .map(ClosedLoop::drawn)
            .map_err(|err| path_err(py, &err));
    }
    Ok(ClosedLoop(Loop::Written(d::LoopProgram::Rectangle {
        centre: [length(py, &centre.0)?, length(py, &centre.1)?],
        width: length(py, &width)?,
        height: length(py, &height)?,
    })))
}

// ------------------------------------------------------------------
// The recorded program, lifted to the document vocabulary
// ------------------------------------------------------------------

/// Lift the RECORDED program through the document layer's own door.
///
/// The lift is `LoopProgram::from_recorded` (editor-core, beside the
/// literal authoring helpers): one seam between the two authoring
/// surfaces, shared by both host languages. Only the refusal mapping
/// is binding work.
pub(crate) fn loop_program(
    py: Python<'_>,
    closed: &ClosedLoop,
) -> PyResult<d::LoopProgram<d::Formula>> {
    match &closed.0 {
        Loop::Drawn(drawn) => recorded_program(py, &drawn.program),
        Loop::Written(program) => Ok(program.clone()),
    }
}

/// [`loop_program`] for an ended path's one chain.
pub(crate) fn path_program(
    py: Python<'_>,
    open: &OpenPath,
) -> PyResult<d::LoopProgram<d::Formula>> {
    recorded_program(py, &open.0.program)
}

fn recorded_program(
    py: Python<'_>,
    steps: &[pf::Step<f64>],
) -> PyResult<d::LoopProgram<d::Formula>> {
    d::LoopProgram::from_recorded(steps).map_err(|err| {
        typed_err(
            py,
            ErrorClass::Literal,
            err.to_string(),
            &[(
                "variant",
                PyString::new(py, recorded_program_error_tag(&err))
                    .unbind()
                    .into_any(),
            )],
        )
    })
}

pub(crate) fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<Open>()?;
    m.add_class::<PathOpen>()?;
    m.add_class::<PathAngle>()?;
    m.add_class::<PathPoint>()?;
    m.add_class::<PathDirectedPoint>()?;
    m.add_class::<PathDirected>()?;
    m.add_class::<StartToken>()?;
    m.add_class::<ArrivesTangentToken>()?;
    m.add_class::<ClosedLoop>()?;
    m.add_class::<OpenPath>()?;
    m.add_class::<PathPlace>()?;
    m.add_class::<ArcSweep>()?;
    m.add_class::<ArcSide>()?;
    m.add_class::<PathRadiusArrival>()?;
    m.add_class::<PathRadiusArrivalAt>()?;
    m.add_class::<PathRadiusArrivalDir>()?;
    m.add_class::<PathViaArrival>()?;
    m.add_class::<PathViaArrivalStart>()?;
    m.add_class::<Direction>()?;
    m.add_class::<AheadToken>()?;
    m.add_class::<Line>()?;
    m.add_class::<Arc>()?;
    m.add_class::<Along>()?;
    m.add_class::<EndsAt>()?;
    m.add_class::<ArrivingRadius>()?;
    m.add_class::<ArrivingVia>()?;
    m.add_class::<StartArrives>()?;
    m.add_class::<Bulge>()?;
    m.add_class::<Via>()?;
    m.add_class::<Center>()?;
    m.add_class::<Stretched>()?;
    m.add_class::<Radius>()?;
    m.add_class::<Sweep>()?;
    m.add_class::<ArcLen>()?;
    m.add_class::<End>()?;
    m.add_function(wrap_pyfunction!(angle, m)?)?;
    m.add_function(wrap_pyfunction!(toward, m)?)?;
    m.add_function(wrap_pyfunction!(start, m)?)?;
    m.add_function(wrap_pyfunction!(circle, m)?)?;
    m.add_function(wrap_pyfunction!(circle_split, m)?)?;
    m.add_function(wrap_pyfunction!(ellipse, m)?)?;
    m.add_function(wrap_pyfunction!(rectangle, m)?)?;
    // `Start` is a VALUE in the Rust prelude, so it is a value here:
    // `line_to(Start)` reads the same in both languages.
    m.add("Start", Py::new(m.py(), StartToken)?)?;
    m.add("Ahead", Py::new(m.py(), AheadToken)?)?;
    Ok(())
}
