//! The mesh door: tessellation, mesh read-back, and STL.
//!
//! Steps 4 and 5 of the guide's ladder — *author → validate → measure
//! → tessellate → cross-check → export*. Rust runs them with
//! `tessellate` plus `mesh::validate`'s re-derivations; this module
//! binds the first and hands Python the mesh's own arrays so the
//! cross-check is a computation the caller can write, which is what
//! makes it INDEPENDENT of the exact measure it is checked against.
//!
//! # What crosses, and what does not
//!
//! `Mesh` is a handle over the kernel's own value. Its two ratified
//! contracts survive the crossing:
//!
//! * **the shared position buffer** — [`Mesh::positions`] is the one
//!   array every triangle indexes into, so adjacent faces sharing a
//!   boundary share indices and watertightness is checkable from
//!   Python by index equality, never by comparing coordinates;
//! * **patch separability** — [`Mesh::patch`] answers one face's
//!   triangles, and [`Mesh::triangles`] is those same patches
//!   concatenated in the fixed order the STL writers walk.
//!
//! The per-edge boundary polylines cross in that same index alphabet
//! ([`Mesh::boundaries`]): the surface is drawn from the triangles and
//! the MODEL's edges from these, which is what a wireframe or a
//! hidden-line view is made of.
//!
//! What does NOT cross is the mesh's back-references. `FacePatch::face`,
//! `BoundaryPolyline::edge` and the two vertex back-references are
//! arena keys (`FaceKey`, `EdgeKey`, `VertexKey`), and keeping those
//! unnameable is what the whole curation is for — so a patch is
//! addressable by INDEX here, and a polyline is a run of position
//! indices with nothing else in it.
//!
//! **The door from a patch to a `StableName` is the honest shape, and
//! it exists on both sides**: `NodePick`'s `patch_names` /
//! `boundary_names` (`py/pick.rs`) answer one name per patch and per
//! polyline, in mesh order, with the key never leaving the kernel.
//! That is what makes a patch or a polyline INDEX a usable handle
//! rather than a dead end — it is the argument of `NodePick`, not of this
//! module, because only a value that owns its pairing may invert a
//! key at all.
//!
//! # δ is a `Length`
//!
//! The chordal budget is a distance in metres (`0.5 * mm`), not the
//! kernel's ε and not a bare float: D6 puts it in the closed
//! `{Length, Angle, Count}` set, so it crosses as a `Length` like
//! every other distance the surface takes. Nothing is pre-checked —
//! zero, negative and non-finite budgets are the kernel's own
//! `InvalidChordalTolerance`, raised where the call was written.

use std::sync::Arc;

use pyo3::IntoPyObjectExt;
use pyo3::prelude::*;
use pyo3::types::{PyBytes, PyString};

use crate::errors::{ErrorClass, StlRefusal};
use crate::py::quantity::Length;
use crate::py::typed_err;
use crate::tags::tessellate_error_tag;
use pncad::mesh;
use pncad::stl;

/// Raise `TessellateError` mirroring the kernel's refusal: `variant`
/// is the arm's stable tag, and the arms' NUMBERS and prose notes ride
/// as attributes, always present and `None` where inapplicable so a
/// stub-guided read cannot `AttributeError`.
///
/// The human message is the kernel's own `Display` prose, as at every
/// other door on this surface; the machine payload is the `variant`
/// tag (see `crate::tags`).
fn tessellate_err(py: Python<'_>, err: &mesh::TessellateError) -> PyErr {
    use mesh::TessellateError as T;
    let none = || py.None().into_any();
    let mut fields: Vec<(&str, Py<PyAny>)> = vec![
        (
            "variant",
            PyString::new(py, tessellate_error_tag(err))
                .unbind()
                .into_any(),
        ),
        ("value", none()),
        ("bound", none()),
        ("requested", none()),
        ("note", none()),
    ];
    let float = |v: f64| match v.into_pyobject(py) {
        Ok(bound) => Ok(bound.unbind().into_any()),
        Err(failed) => Err(PyErr::from(failed)),
    };
    // Exhaustive on purpose: an arm added kernel-side arrives here as
    // a compile error rather than as a silently unprojected payload.
    let projected = match err {
        T::InvalidChordalTolerance { value } => float(*value).map(|v| fields[1] = ("value", v)),
        T::ResolutionOverflow { count } => float(*count).map(|v| fields[1] = ("value", v)),
        T::StepNotPositive { step, .. } => float(*step).map(|v| fields[1] = ("value", v)),
        T::CertificateExceeded {
            bound, requested, ..
        } => float(*bound).and_then(|b| {
            fields[2] = ("bound", b);
            float(*requested).map(|r| fields[3] = ("requested", r))
        }),
        T::RoundingUnresolved {
            bound,
            requested,
            allowance,
            ..
        } => float(*bound).and_then(|b| {
            fields[2] = ("bound", b);
            float(*requested).and_then(|r| {
                fields[3] = ("requested", r);
                float(*allowance).map(|a| fields[1] = ("value", a))
            })
        }),
        // The triangle's height rides as the value and the allowance it
        // does not exceed as the bound; its corners are in the message.
        T::UnresolvedWinding { unresolved, .. } => float(unresolved.height).and_then(|h| {
            fields[1] = ("value", h);
            float(unresolved.allowance).map(|a| fields[2] = ("bound", a))
        }),
        T::UnsupportedNurbsFace { note, .. } | T::UnsupportedCurve { note, .. } => {
            fields[4] = ("note", PyString::new(py, note).unbind().into_any());
            Ok(())
        }
        T::MissingEntity { what } => {
            fields[4] = ("note", PyString::new(py, what).unbind().into_any());
            Ok(())
        }
        T::Band { error } => {
            fields[4] = (
                "note",
                PyString::new(py, &error.to_string()).unbind().into_any(),
            );
            Ok(())
        }
        // The axis and the door's reason, in words; the face is a key.
        T::OuterLoopEnclosesNoArea { error, .. } => {
            fields[4] = (
                "note",
                PyString::new(py, &error.to_string()).unbind().into_any(),
            );
            Ok(())
        }
        // The door's cause, as a sortable word; the face and the ring
        // it may name are keys.
        T::DomainUnread { cause, .. } => {
            let word = cause.name();
            fields[4] = ("note", PyString::new(py, word).unbind().into_any());
            Ok(())
        }
        // The cause is the sortable word; face and edge are keys.
        T::SphereTrimShape { cause, .. } => {
            fields[4] = ("note", PyString::new(py, cause.name()).unbind().into_any());
            Ok(())
        }
        // The key-only arms: the offending entity is an arena key, so
        // there is nothing to project that a caller may hold.
        T::Triangulation { .. }
        | T::SelfTouchingTrimLoop { .. }
        | T::PinchWedge { .. }
        | T::BoundaryBoundsNoRegion { .. }
        | T::ChordedLoopsDoNotBoundFace { .. }
        | T::TrimLoopOrientation { .. }
        | T::FoldedTriangle { .. }
        | T::ChordLensUncut { .. }
        | T::TieChainsApart { .. } => Ok(()),
    };
    if let Err(failed) = projected {
        return failed;
    }
    // The tessellator reads the body at rest.
    typed_err(
        py,
        ErrorClass::Tessellate,
        err.render(pncad::geom_brep::recourse::Reading::AtRest),
        &fields,
    )
}

/// Raise `StlError` with the refusing party's own message, a stable
/// `variant`, and the arm's payload.
///
/// Every attribute is present on every arm and `None` where that arm
/// does not carry it, so `getattr` never raises and a caller reads
/// the payload without first branching on `variant`.
///
/// `detail` is one concept under two spellings — the underlying
/// reporter's own words, whether that reporter is the output sink or
/// the UTF-8 decoder — and crosses on one name. A mesh that bounds no
/// region (`mesh::read_bounds`, the writers' door) carries δ and what
/// failed; its faces cross as the indices of their patches in `mesh`,
/// the keys being arena keys a caller does not hold.
///
/// The `variant` is [`crate::tags::stl_refusal_tag`] over the whole
/// refusal, read once above the match: this door's arms decide the
/// PAYLOAD, and the word is the tag module's for every arm including
/// the binding's own. That is what puts each of them where the tag
/// inventory reads it. It pins those words; it does not stop a raise
/// site elsewhere spelling one, and what makes this the only site is
/// that nothing else raises `ErrorClass::StlExport`.
fn stl_err(py: Python<'_>, mesh: &mesh::Mesh, refusal: StlRefusal<'_>) -> PyErr {
    use StlRefusal as R;
    use mesh::BoundaryFailure as F;
    use stl::{BinaryHeaderError as H, SolidNameError as N, StlError as W};

    let variant = crate::tags::stl_refusal_tag(refusal);

    // A field whose own construction failed degrades to `None` rather
    // than replacing the export's refusal with a boundary one.
    let obj = |v: PyResult<Py<PyAny>>| v.ok();
    let any = |v: Bound<'_, PyAny>| Some(v.unbind());
    let text = |s: &str| any(PyString::new(py, s).into_any());
    // `u64`'s and `i64`'s conversions are INFALLIBLE (their error type is
    // `Infallible`), so these degrade nowhere: the matches are total.
    let int = |n: u64| match n.into_pyobject(py) {
        Ok(value) => any(value.into_any()),
    };
    let signed = |n: i64| match n.into_pyobject(py) {
        Ok(value) => any(value.into_any()),
    };
    let length = |x: f64| obj(Length(pncad::quantity::Length::from_meters(x)).into_py_any(py));
    let point = |p: [f64; 3]| {
        let [x, y, z] = p.map(length);
        obj((x, y, z).into_py_any(py))
    };
    // The faces a refusal names are its own mesh's patches' faces.
    let patch_of = |f: &pncad::topo::FaceKey| {
        mesh.patches
            .iter()
            .position(|p| p.face == *f)
            .unwrap_or_else(|| unreachable!("a refusal names a face of its own mesh's patches"))
    };
    let patches = |faces: &[pncad::topo::FaceKey]| {
        let indices: Vec<usize> = faces.iter().map(patch_of).collect();
        obj(indices.into_py_any(py))
    };

    let mut f = StlFields::default();
    let message = match refusal {
        R::Write(err @ W::DegenerateTriangle { triangle: t }) => {
            f.triangle = obj((t[0], t[1], t[2]).into_py_any(py));
            err.to_string()
        }
        R::Write(err @ W::TooManyTriangles { count: c }) => {
            f.count = int(*c as u64);
            err.to_string()
        }
        R::Write(err @ W::Io(source)) => {
            f.detail = text(&source.to_string());
            err.to_string()
        }
        R::Name(err @ N::Unrepresentable { character: c }) => {
            f.character = text(&c.to_string());
            err.to_string()
        }
        R::Header(err @ H::TooLong { len: bytes }) => {
            f.len = int(*bytes as u64);
            err.to_string()
        }
        R::Header(err @ H::SniffsAscii) => err.to_string(),
        R::NotUtf8(source) => {
            f.detail = text(&source.to_string());
            format!("stl export: the ASCII writer emitted non-UTF-8 bytes: {source}")
        }
        R::Bounds(err) => {
            match &err.failure {
                // A mesh no file can hold: no δ changes it, and its message
                // names none.
                F::IndexOutOfRange { index: i } | F::NotFinite { index: i } => {
                    f.index = int(u64::from(*i));
                }
                F::Edge {
                    from,
                    to,
                    forward,
                    backward,
                    faces,
                } => {
                    f.chordal = length(err.chordal);
                    let (a, b) = (point(from.map(f64::from)), point(to.map(f64::from)));
                    f.edge = obj((a, b).into_py_any(py));
                    f.forward = int(u64::from(*forward));
                    f.backward = int(u64::from(*backward));
                    f.patches = patches(faces);
                }
                F::Winding { at, winding, faces } => {
                    f.chordal = length(err.chordal);
                    f.at = point(*at);
                    f.winding = signed(*winding);
                    f.patches = patches(faces);
                }
                F::Side {
                    at,
                    face,
                    behind,
                    front,
                    faces,
                } => {
                    f.chordal = length(err.chordal);
                    f.at = point(*at);
                    f.patch = int(patch_of(face) as u64);
                    f.behind = signed(*behind);
                    f.front = signed(*front);
                    f.patches = patches(faces);
                }
            }
            err.to_string()
        }
    };
    let field = |v: Option<Py<PyAny>>| v.unwrap_or_else(|| py.None());
    typed_err(
        py,
        ErrorClass::StlExport,
        message,
        &[
            ("variant", field(text(variant))),
            ("triangle", field(f.triangle)),
            ("index", field(f.index)),
            ("count", field(f.count)),
            ("character", field(f.character)),
            ("len", field(f.len)),
            ("detail", field(f.detail)),
            ("chordal", field(f.chordal)),
            ("edge", field(f.edge)),
            ("forward", field(f.forward)),
            ("backward", field(f.backward)),
            ("at", field(f.at)),
            ("winding", field(f.winding)),
            ("patch", field(f.patch)),
            ("behind", field(f.behind)),
            ("front", field(f.front)),
            ("patches", field(f.patches)),
        ],
    )
}

/// `StlError`'s payload, each field `None` on an arm that does not
/// carry it.
#[derive(Default)]
struct StlFields {
    triangle: Option<Py<PyAny>>,
    index: Option<Py<PyAny>>,
    count: Option<Py<PyAny>>,
    character: Option<Py<PyAny>>,
    len: Option<Py<PyAny>>,
    detail: Option<Py<PyAny>>,
    chordal: Option<Py<PyAny>>,
    edge: Option<Py<PyAny>>,
    forward: Option<Py<PyAny>>,
    backward: Option<Py<PyAny>>,
    at: Option<Py<PyAny>>,
    winding: Option<Py<PyAny>>,
    patch: Option<Py<PyAny>>,
    behind: Option<Py<PyAny>>,
    front: Option<Py<PyAny>>,
    patches: Option<Py<PyAny>>,
}

/// A tessellated body: one shared position buffer and one triangle
/// patch per face.
#[pyclass(frozen, module = "pncad")]
pub(crate) struct Mesh {
    pub(crate) inner: Arc<mesh::Mesh>,
}

impl Mesh {
    /// Every patch's triangles in the fixed export order — the walk
    /// both STL writers make, so `triangles` and an exported file
    /// agree facet for facet.
    fn all_triangles(&self) -> impl Iterator<Item = (u32, u32, u32)> + '_ {
        self.inner
            .patches
            .iter()
            .flat_map(|patch| patch.triangles.iter().map(|t| (t[0], t[1], t[2])))
    }
}

#[pymethods]
impl Mesh {
    /// The shared position buffer, in the kernel's minting order:
    /// topology vertices first, then per-edge chord points, then
    /// per-face interior grid points.
    #[getter]
    fn positions(&self) -> Vec<(Length, Length, Length)> {
        let len = |x: f64| Length(pncad::quantity::Length::from_meters(x));
        self.inner
            .positions
            .iter()
            .map(|p| (len(p.x), len(p.y), len(p.z)))
            .collect()
    }

    /// δ, the chordal budget the mesh was tessellated at: what a refusal
    /// to write it names.
    #[getter]
    fn chordal(&self) -> Length {
        Length(pncad::quantity::Length::from_meters(self.inner.chordal))
    }

    /// Every triangle, as index triples into `positions`, in the fixed
    /// export order. Winding is OUTWARD against each triangle's own face
    /// (counterclockwise seen from outside the material), so a
    /// divergence-theorem volume over these triangles is the body's where
    /// the mesh bounds a region; its sign alone does not say that it
    /// does.
    #[getter]
    fn triangles(&self) -> Vec<(u32, u32, u32)> {
        self.all_triangles().collect()
    }

    /// How many faces the mesh carries a patch for.
    #[getter]
    fn patch_count(&self) -> usize {
        self.inner.patches.len()
    }

    /// How many triangles the mesh carries in total.
    #[getter]
    fn triangle_count(&self) -> usize {
        pncad::mesh::validate::triangle_count(&self.inner)
    }

    /// **Every edge's chord polyline**, as index sequences into
    /// `positions`, in the kernel's edge order — the alphabet
    /// `triangles` speaks, one polyline per model edge.
    ///
    /// This is what a wireframe or a hidden-line view is drawn from:
    /// the surface is the triangles, the MODEL's edges are these. Each
    /// polyline runs in its edge's intrinsic direction and carries at
    /// least two indices; consecutive pairs are the segments. An edge
    /// that closes on itself repeats its single vertex index at both
    /// ends, so a closed edge is `line[0] == line[-1]` — decided on
    /// indices, never on coordinates, exactly as watertightness is.
    ///
    /// The polylines are answered whole rather than one at a time,
    /// because unlike a patch there is no concatenated spelling for
    /// them to be separable FROM: a run of indices means nothing once
    /// it is joined to the next edge's. Their POSITION in this list is
    /// the handle `NodePick.boundary_names` inverts, entry for entry,
    /// the way patch order pairs with `NodePick.patch_names`.
    ///
    /// The polyline's source edge and its two vertices are arena keys
    /// and stay in the kernel, which is why this is indices and not a
    /// value class: there would be nothing else in it.
    #[getter]
    fn boundaries(&self) -> Vec<Vec<u32>> {
        self.inner
            .boundaries
            .iter()
            .map(|line| line.points.clone())
            .collect()
    }

    /// One face's triangles, by patch index — the addressability the
    /// `Mesh` value promises. The face itself is an arena key and does
    /// not cross, so the index is the handle.
    fn patch(&self, index: usize) -> PyResult<Vec<(u32, u32, u32)>> {
        let patch = self.inner.patches.get(index).ok_or_else(|| {
            pyo3::exceptions::PyIndexError::new_err(format!(
                "patch index {index} out of range ({} patches)",
                self.inner.patches.len()
            ))
        })?;
        Ok(patch.triangles.iter().map(|t| (t[0], t[1], t[2])).collect())
    }

    /// Write ASCII STL and answer the text, where each solid's mesh
    /// bounds a region (`mesh::read_bounds`); otherwise `StlError`,
    /// naming δ and what failed.
    ///
    /// `solid_name` is the `solid <name>` name, and it is validated:
    /// a character outside the printable ASCII the single-line grammar
    /// admits refuses here, as `StlError` with a
    /// `solid_name_unrepresentable` variant, rather than being
    /// sanitized into a file no parser can read. Omitted, the name is
    /// the Rust default — the generic part name `AsciiOptions::default`
    /// carries, so the file this door writes with no arguments is the
    /// file a Rust caller gets with none. Its options are a literal
    /// naming every field, held to `AsciiOptions` by the surface
    /// census's options roster.
    #[pyo3(signature = (solid_name=None))]
    fn to_stl_ascii(&self, py: Python<'_>, solid_name: Option<&str>) -> PyResult<String> {
        let defaults = stl::AsciiOptions::default();
        let options = stl::AsciiOptions {
            solid_name: solid_name
                .map(stl::SolidName::new)
                .transpose()
                .map_err(|err| stl_err(py, &self.inner, StlRefusal::Name(&err)))?
                .unwrap_or(defaults.solid_name),
        };
        let bounds = mesh::read_bounds(&self.inner)
            .map_err(|err| stl_err(py, &self.inner, StlRefusal::Bounds(&err)))?;
        let mut out = Vec::new();
        stl::write_ascii(&bounds, &options, &mut out)
            .map_err(|err| stl_err(py, &self.inner, StlRefusal::Write(&err)))?;
        // The writer emits ASCII by construction (the name is
        // validated printable-ASCII and the numbers are formatted), so
        // a decode failure here would be a kernel defect, surfaced
        // rather than lossily replaced.
        String::from_utf8(out).map_err(|err| stl_err(py, &self.inner, StlRefusal::NotUtf8(&err)))
    }

    /// Write binary STL and answer the bytes, where each solid's mesh
    /// bounds a region (`mesh::read_bounds`); otherwise `StlError`,
    /// naming δ and what failed.
    ///
    /// `header` is the 80-byte header field's free text —
    /// conventionally the producer. It is validated: a header that
    /// does not fit, or one that would make the file sniff as ASCII
    /// STL, refuses here as `StlError` rather than being truncated or
    /// written. Omitted, the header is the Rust default — the
    /// producer text `BinaryOptions::default` carries, not 80 zero
    /// bytes. Its options are a literal naming every field, held to
    /// `BinaryOptions` by the surface census's options roster.
    #[pyo3(signature = (header=None))]
    fn to_stl_binary<'py>(
        &self,
        py: Python<'py>,
        header: Option<&str>,
    ) -> PyResult<Bound<'py, PyBytes>> {
        let defaults = stl::BinaryOptions::default();
        let options = stl::BinaryOptions {
            header: header
                .map(stl::BinaryHeader::new)
                .transpose()
                .map_err(|err| stl_err(py, &self.inner, StlRefusal::Header(&err)))?
                .unwrap_or(defaults.header),
        };
        let bounds = mesh::read_bounds(&self.inner)
            .map_err(|err| stl_err(py, &self.inner, StlRefusal::Bounds(&err)))?;
        let mut out = Vec::new();
        stl::write_binary(&bounds, &options, &mut out)
            .map_err(|err| stl_err(py, &self.inner, StlRefusal::Write(&err)))?;
        Ok(PyBytes::new(py, &out))
    }

    fn __repr__(&self) -> String {
        format!(
            "Mesh({} positions, {} patches, {} triangles)",
            self.inner.positions.len(),
            self.patch_count(),
            self.triangle_count()
        )
    }
}

/// Tessellate a body at a chordal budget — the free `mesh::tessellate`
/// as a method on the value it takes, the posture `mass_properties`
/// and the validators already set.
pub(crate) fn tessellate(
    py: Python<'_>,
    body: &pncad::topo::AtRestBody<f64>,
    chordal: &Length,
) -> PyResult<Mesh> {
    let tol = pncad::tolerance::Tol::witness();
    mesh::tessellate(body, chordal.0.meters(), tol)
        .map(|m| Mesh { inner: Arc::new(m) })
        .map_err(|err| tessellate_err(py, &err))
}

/// Register the mesh surface on the module.
pub(crate) fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<Mesh>()?;
    Ok(())
}
