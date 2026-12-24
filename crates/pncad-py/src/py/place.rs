//! The absolute placement value: `Frame`.
//!
//! Dimensioned throughout: lengths cross as `Length`, angles as `Angle`, and
//! a bare float appears only where the Rust side is itself a
//! dimensionless direction or a matrix entry.

use pyo3::prelude::*;
use pyo3::types::PyString;

use super::quantity::{Angle, Length};
use crate::errors::ErrorClass;
use crate::py::typed_err;
use pncad::document as d;
use pncad::tolerance::Tol;

/// Raise `FrameError` carrying the refusal's stable tag and the arm's
/// payload.
///
/// The machine payload is `variant` plus the fields, each present on
/// every arm and `None` where that arm does not carry it. The tuple
/// is positional and the match is exhaustive, so an arm added
/// kernel-side arrives here as a compile error rather than as a
/// silently unprojected payload.
///
/// **The degenerate arm's `input` does not get an attribute of its
/// own**: it IS the `variant`, which `crate::tags::frame_error_tag`
/// mints per input (`degenerate_aim`, `degenerate_roll_reference`, ...), so
/// a second spelling of the same word would publish one fact twice.
///
/// What the degenerate arm does carry is the CLASSIFIER's payload,
/// present when the margin landed in the ambiguity band and absent
/// when it was a definite zero: `margin` (the in-band value),
/// `margin_low` / `margin_high` (the enclosure's bounds, where the
/// classifier saw an enclosure rather than a value), `zero` and
/// `escalate` (the band it was classified against), and `predicate`
/// (the decision's name, where the kernel attached one). A poisoned
/// margin carries the band and no number.
///
/// `zero` and `escalate` are one concept across two arms and cross on
/// one pair of names: the band a margin was classified against, and
/// the thresholds a `BandError::Empty` could not form a band from.
/// `value` is likewise the rejected number of either `InvalidValue`
/// or `InvalidLeverArm`.
///
/// The classifier half is [`crate::escalation::escalation`] rather
/// than a fork written here: one projection of the escalation, under
/// these same words, is what keeps its spellings from drifting.
pub(crate) fn frame_err(py: Python<'_>, err: &pncad::geom_core::FrameError) -> PyErr {
    use pncad::geom_core::{BandError, FrameError as E};

    let none = || py.None();
    let text = |s: &str| PyString::new(py, s).unbind().into_any();
    // `f64`'s conversion is INFALLIBLE (its error type is
    // `Infallible`), so this one degrades nowhere: the match is total.
    let real = |x: f64| -> Py<PyAny> {
        match x.into_pyobject(py) {
            Ok(value) => value.into_any().unbind(),
        }
    };
    let maybe = |x: Option<f64>| match x {
        Some(x) => real(x),
        None => none(),
    };
    let word = |t: Option<&'static str>| match t {
        Some(t) => text(t),
        None => none(),
    };

    let (inner, margin, margin_low, margin_high, zero, escalate, predicate, field, value) =
        match err {
            E::Degenerate {
                indeterminate: None,
                ..
            } => (
                none(),
                none(),
                none(),
                none(),
                none(),
                none(),
                none(),
                none(),
                none(),
            ),
            E::Degenerate {
                indeterminate: Some(i),
                ..
            } => {
                // The margin's fork is `crate::escalation`'s, shared
                // with the frame witness mint's refusal.
                let e = crate::escalation::escalation(i);
                (
                    none(),
                    maybe(e.margin),
                    maybe(e.margin_low),
                    maybe(e.margin_high),
                    real(e.zero),
                    real(e.escalate),
                    word(e.predicate),
                    none(),
                    none(),
                )
            }
            // Nothing was classified: the door refused before any
            // margin reached the funnel, so the whole payload is
            // absent exactly as it is for a definite zero. Both format
            // arms are that case — overflowed and underflowed alike.
            E::NonFiniteLength { .. } | E::UnderflowedLength { .. } => (
                none(),
                none(),
                none(),
                none(),
                none(),
                none(),
                none(),
                none(),
                none(),
            ),
            E::Band(inner) => {
                let (which, v, z, e) = match inner {
                    BandError::InvalidValue { field, value } => (
                        text(crate::tags::band_field_tag(field)),
                        real(*value),
                        none(),
                        none(),
                    ),
                    BandError::InvalidLeverArm { value } => (none(), real(*value), none(), none()),
                    BandError::Empty { zero, escalate } => {
                        (none(), none(), real(*zero), real(*escalate))
                    }
                };
                (
                    text(crate::tags::band_error_tag(inner)),
                    none(),
                    none(),
                    none(),
                    z,
                    e,
                    none(),
                    which,
                    v,
                )
            }
        };
    typed_err(
        py,
        ErrorClass::Frame,
        // `FrameError` implements `Display`, so the human message is
        // the kernel's own prose (including its recourse);
        // the machine payload is the `variant` tag and the fields.
        err.to_string(),
        &[
            ("variant", text(crate::tags::frame_error_tag(err))),
            ("inner_variant", inner),
            ("margin", margin),
            ("margin_low", margin_low),
            ("margin_high", margin_high),
            ("zero", zero),
            ("escalate", escalate),
            ("predicate", predicate),
            ("field", field),
            ("value", value),
        ],
    )
}

/// Raise `FrameError` for numbers that state no motion: the tag of the
/// kernel's refusal, and every payload attribute `None`, since nothing
/// was classified.
fn motion_err(py: Python<'_>, err: &pncad::geom_core::RigidMotionError) -> PyErr {
    let tag = crate::tags::rigid_motion_error_tag(err);
    let fields = [
        "inner_variant",
        "margin",
        "margin_low",
        "margin_high",
        "zero",
        "escalate",
        "predicate",
        "field",
        "value",
    ];
    let mut payload = vec![("variant", PyString::new(py, tag).unbind().into_any())];
    payload.extend(fields.map(|field| (field, py.None())));
    typed_err(py, ErrorClass::Frame, err.to_string(), &payload)
}

/// A turn written with a translation as it refuses: the axis at the edit
/// door's own words, the rest as [`motion_err`].
fn placement_err(py: Python<'_>, refusal: d::PlacementRefusal) -> PyErr {
    match refusal {
        d::PlacementRefusal::Axis(axis) => super::doc::edit_err(py, &d::EditError::from(axis)),
        d::PlacementRefusal::Motion(err) => motion_err(py, &err),
    }
}

/// A dimensioned triple as the kernel's bare metres.
fn meters(v: (Length, Length, Length)) -> [f64; 3] {
    [v.0.0.meters(), v.1.0.meters(), v.2.0.meters()]
}

/// Bare metres as the dimensioned triple they always were.
fn lengths(v: [f64; 3]) -> (Length, Length, Length) {
    let len = |x: f64| Length(pncad::quantity::Length::from_meters(x));
    (len(v[0]), len(v[1]), len(v[2]))
}

/// An ABSOLUTE placement: a rotation and a translation, the rigid map
/// that puts a prototype somewhere in the world.
///
/// It is what a placement's pose reads back as. It is built through the
/// constructors below, each of which makes a rigid motion or refuses,
/// and read back as its matrix; no door takes twelve numbers for one. A
/// mirror is a construction (`Node.mirror`), never a frame.
#[pyclass(frozen, module = "pncad", from_py_object)]
#[derive(Clone, Copy)]
pub(crate) struct Frame(pub(crate) pncad::geom_core::RigidMotion<f64>);

#[pymethods]
impl Frame {
    /// The pure translation by `v` — the identity linear part. A
    /// component that is not a finite number raises `FrameError`, variant
    /// `non_finite`.
    #[staticmethod]
    fn translation(py: Python<'_>, v: (Length, Length, Length)) -> PyResult<Self> {
        let by = pncad::geom_core::Vec3::from_array(meters(v));
        pncad::geom_core::RigidMotion::translation(by)
            .map(Self)
            .map_err(|err| motion_err(py, &err))
    }

    /// Rotate by `angle` about the axis through the WORLD ORIGIN with
    /// direction `axis`, THEN translate by `v`.
    ///
    /// The axis is normalized here, so the same input gives the same
    /// expression and the same bits wherever it is built.
    ///
    /// A zero (or non-finite) axis has no definite direction and is
    /// refused HERE, naming the axis and its role
    /// (`EditError`, `placement_axis`) — never read as "no rotation",
    /// and never reported as a frame that is not finite. An angle or a
    /// translation that is not a finite number raises `FrameError`,
    /// variant `non_finite`.
    #[staticmethod]
    fn rotate_then_translate(
        py: Python<'_>,
        axis: (f64, f64, f64),
        angle: &Angle,
        v: (Length, Length, Length),
    ) -> PyResult<Self> {
        // The BAND is the run's tolerance configuration, not the
        // axis: it crosses as the band refusal it is (`ChecksError`'s
        // arm, the one door in this crate whose subject is a whole
        // document's tolerance), never wearing the axis's words.
        let band = pncad::geom_core::Band::linear(Tol::witness())
            .map_err(|error| super::checks::checks_err(py, &d::ChecksError::Band { error }))?;
        d::rotate_then_translate([axis.0, axis.1, axis.2], angle.0.radians(), meters(v), band)
            .map(Self)
            .map_err(|refusal| placement_err(py, refusal))
    }

    /// Rotate by `num/den` of a turn about the axis through the WORLD
    /// ORIGIN with direction `axis`, THEN translate by `v`: the
    /// rotation's sine and cosine read from the fraction, so a whole
    /// number of quarter turns about a coordinate axis has columns of
    /// `0` and `±1` exactly. Refuses the axis as `rotate_then_translate`
    /// does; a zero `den` is a `ValueError`.
    #[staticmethod]
    fn rotate_by_turns_then_translate(
        py: Python<'_>,
        axis: (f64, f64, f64),
        num: i64,
        den: u64,
        v: (Length, Length, Length),
    ) -> PyResult<Self> {
        let turns = pncad::geom_core::Turns::new(num, den).ok_or_else(|| {
            pyo3::exceptions::PyValueError::new_err(
                "a fraction of a turn has a nonzero denominator",
            )
        })?;
        let band = pncad::geom_core::Band::linear(Tol::witness())
            .map_err(|error| super::checks::checks_err(py, &d::ChecksError::Band { error }))?;
        d::rotate_by_turns_then_translate([axis.0, axis.1, axis.2], turns, meters(v), band)
            .map(Self)
            .map_err(|refusal| placement_err(py, refusal))
    }

    /// The frame at `eye` whose local **+Z aims at** `target`, with
    /// local +X placed by `roll_reference`.
    ///
    /// The roll reference fixes the one degree of freedom aiming
    /// leaves: local +X runs along `roll_reference × aim`. A reference
    /// PARALLEL to the aim fixes nothing, and refuses rather than
    /// picking a fallback — as does an aim of no definite length
    /// (coincident eye and target).
    #[staticmethod]
    fn point_at(
        py: Python<'_>,
        eye: (Length, Length, Length),
        target: (Length, Length, Length),
        roll_reference: (f64, f64, f64),
    ) -> PyResult<Self> {
        use pncad::geom_core::{Point3, Vec3};
        pncad::geom_core::linalg::frame::point_at(
            Point3::from_array(meters(eye)),
            Point3::from_array(meters(target)),
            Vec3::new(roll_reference.0, roll_reference.1, roll_reference.2),
            Tol::witness(),
        )
        .map(Self)
        .map_err(|err| frame_err(py, &err))
    }

    /// The linear part's columns: `columns[j]` is the image of basis
    /// vector `j` — dimensionless, as the matrix entries are.
    ///
    /// Tuples, not lists: the frame is frozen, and a mutable read-back
    /// would let a caller edit a copy and believe the placement moved.
    #[getter]
    #[allow(clippy::type_complexity)]
    fn columns(&self) -> ((f64, f64, f64), (f64, f64, f64), (f64, f64, f64)) {
        let [c0, c1, c2] = self.0.linear().to_cols_array();
        (
            (c0[0], c0[1], c0[2]),
            (c1[0], c1[1], c1[2]),
            (c2[0], c2[1], c2[2]),
        )
    }

    /// The image of the coordinate origin, as a displacement from it —
    /// the Rust value's own `origin`, read back.
    ///
    /// `translation` is this class's pure-translation CONSTRUCTOR.
    #[getter]
    fn origin(&self) -> (Length, Length, Length) {
        lengths(self.0.origin().to_array())
    }

    /// The linear part's determinant — `+1`, within rounding.
    #[getter]
    fn determinant(&self) -> f64 {
        self.0.linear().determinant()
    }

    /// BIT-exact frame equality — Rust's `RigidMotion::bit_eq`, crossing
    /// unchanged (the `SketchPlane` precedent): `0.0` and `-0.0` are
    /// different placements here.
    ///
    /// Bit equality is the only equality a frame can honestly offer:
    /// it carries no ε, and "the same placement up to tolerance" is a
    /// geometric question the kernel answers about BODIES.
    fn __eq__(&self, other: &Self) -> bool {
        self.0.bit_eq(&other.0)
    }

    fn __repr__(&self) -> String {
        let [c0, c1, c2] = self.0.linear().to_cols_array();
        let t = self.0.origin().to_array();
        format!(
            "Frame(columns=(({}, {}, {}), ({}, {}, {}), ({}, {}, {})), \
             origin=({}, {}, {}))",
            c0[0], c0[1], c0[2], c1[0], c1[1], c1[2], c2[0], c2[1], c2[2], t[0], t[1], t[2]
        )
    }
}

/// Register the placement vocabulary on the module.
pub(crate) fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<Frame>()?;
    Ok(())
}
