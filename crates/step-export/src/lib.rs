//! STEP (ISO 10303-21 / AP214) export of finished kernel bodies — the
//! in-house analytic-subset writer (M4 PR 7, discharging the F6
//! decision, 2026-07-23: in-house subset writer, adopt nothing at
//! runtime — ruststep and truck-stepio stay dev-only parse-back
//! oracles).
//!
//! # What this is, and what it is not
//!
//! An EXPORT writer: a finished body ([`topo::AtRestBody`], the
//! at-rest gate's verdict kept; certified analytic geometry — planar
//! since M4, curved since M5 PR 13) is serialized to a Part 21
//! exchange file whose data section is the AP214 advanced-B-rep
//! product structure. Import lives in its own crate, `step-import`.
//! The F6 spike established that no adoptable crate writes conformant STEP
//! (ruststep has no writer at all; truck-stepio's writer ships
//! preamble/entity defects unfixable through its API), so this writer
//! is in-house and the external crates appear as **dev-dependency
//! parse-back oracles in the tests only**.
//!
//! # Conformance decisions (the truck-stepio defect list, in reverse)
//!
//! - **Schema**: `AUTOMOTIVE_DESIGN { 1 0 10303 214 1 1 1 1 }` (AP214
//!   ed. 2), and the data section's `APPLICATION_PROTOCOL_DEFINITION`
//!   says `'automotive_design', 2000` — the FILE_SCHEMA names the AP
//!   the data section actually uses (truck's names a resource schema
//!   over an AP214 body — the disqualifying defect class). AP214 over
//!   AP203 because AP203 ed. 1 conformance drags the config-control
//!   person/organization/approval apparatus into every file; AP214's
//!   product skeleton is the minimal one every importer accepts, and
//!   the spike's AP214 prototype was reconstructed intact by an
//!   independent importer and by FreeCAD/OCC.
//! - **Units**: `SI_UNIT($, .METRE.)` — unprefixed metres, because
//!   kernel-internal geometry IS metres by D6/D4 ¶4. No hardcoded
//!   millimetre lie (truck defect 3).
//! - **Uncertainty**: `UNCERTAINTY_MEASURE_WITH_UNIT` wraps the value
//!   in the `LENGTH_MEASURE(...)` select (truck emits the bare real —
//!   a Part 21 typing error), and the value is the run's ambient
//!   tolerance ε (D4 ¶1) unless overridden in [`StepOptions`].
//! - **Topology**: `ADVANCED_FACE` under
//!   `ADVANCED_BREP_SHAPE_REPRESENTATION` with `FACE_OUTER_BOUND` for
//!   outer loops (truck emits `FACE_SURFACE`/`FACE_BOUND`, violating
//!   the ABSR WHERE rules). Rings emit as `FACE_BOUND`.
//! - **Product structure**: real `PRODUCT` chain with a caller-visible
//!   product name ([`StepOptions::product_name`]), not a hardcoded
//!   empty string.
//!
//! # The analytic subset (M5 PR 13: the curved subset)
//!
//! The writer's printers are the two closed matches in `writer.rs`,
//! one per kernel geometry enum. **Every arm is an exact native AP214
//! entity, with two exceptions that the file itself declares** — the
//! whole point of writing this in-house was to export analytic
//! geometry *as* analytic geometry rather than as a B-spline
//! approximation, which is the carrier story truck-stepio could not
//! serve. The first is `Curve3::Spiric`: a bicircular quartic of
//! genus 1 has no rational parameterization, so AP214 has no entity
//! for it at all, and the writer emits an APPROXIMATING spline whose
//! bound the header's `FILE_DESCRIPTION` states (the row below, and
//! [`spiric_export_spline`]). The second is a screw's wall, which
//! AP214 has no entity for either: the writer emits its certified fit,
//! and the same header states the bound that the certificate proves.
//! Read "exact" in the tables as the rule, and those two rows as the
//! declared exceptions:
//!
//! | kernel `Surface` | AP214 entity | exact? |
//! |---|---|---|
//! | `Plane` | `PLANE` | yes, identity |
//! | `Cylinder` | `CYLINDRICAL_SURFACE` | yes, identity |
//! | `EllipticCylinder` | `SURFACE_OF_LINEAR_EXTRUSION` of its section `ELLIPSE` along its unit axis | yes, identity |
//! | `Cone` | `CONICAL_SURFACE` (apex placement, `radius = 0`) | yes as a LOCUS; `v` differs by the fixed factor cos α (STEP's `v` is axial, the kernel's is slant arc length) — invisible without pcurves |
//! | `Sphere` | `SPHERICAL_SURFACE` | yes, identity |
//! | `Spheroid` | `SURFACE_OF_REVOLUTION` of its half meridian, a rational cubic `B_SPLINE_CURVE_WITH_KNOTS` | yes as a LOCUS, to the rounding of the control points and weights; `u` is the kernel's and `v` is the spline's parameter on `[0, 1]`, not the latitude — invisible without pcurves |
//! | `Torus` | `TOROIDAL_SURFACE` | yes, identity |
//! | `Nurbs` (described) | `B_SPLINE_SURFACE_WITH_KNOTS`, or the `RATIONAL_B_SPLINE_SURFACE` complex instance when any weight ≠ 1 | yes, structure for structure |
//! | `Approx`, a screw's wall | `B_SPLINE_SURFACE_WITH_KNOTS`, its fit | **no — an approximation**: no AP214 entity sweeps by a screw, so the header states the certified bound of the fit; past the file's uncertainty it refuses typed |
//! | `Spindle` | — | refuses: `DEGENERATE_TOROIDAL_SURFACE` has no printer here |
//! | `Approx`, an offset | — | refuses (see below) |
//!
//! | kernel `Curve3` | AP214 entity | exact? |
//! |---|---|---|
//! | `Line` | `LINE` (unit `VECTOR`) | yes, identity |
//! | `Circle` | `CIRCLE` | yes, identity |
//! | `Ellipse` | `ELLIPSE` | yes, identity, for one held at its centre; one held on its arc is written about its derived centre, so the file's curve stands off the kernel's by that centre's rounding at the semi-axes' scale (about `u·a`): `ELLIPSE` is placed at a centre and nowhere else, the format's limit |
//! | `Spiric` | `B_SPLINE_CURVE_WITH_KNOTS` (export-only quintic interpolant) | **no — an approximation**: AP214 has no entity for a bicircular quartic, so the arm fits a quintic through the carrier's own `v` samples, certified within a quarter of the file's uncertainty, and the header states the bound it met; past the node cap it refuses typed |
//! | `Nurbs` | `B_SPLINE_CURVE_WITH_KNOTS`, or the `RATIONAL_B_SPLINE_CURVE` complex instance when any weight ≠ 1 | yes, structure for structure |
//!
//! "Identity" is meant literally: each kernel frame `(origin, axis,
//! u_ref)` is ISO 10303-42's `axis2_placement_3d` field for field, and
//! each variant's evaluation formula is the schema's formula for the
//! matching entity, so the two parameterizations agree — not merely the
//! point sets — except where a row says otherwise. Nothing is
//! renormalized, reordered, or offset.
//!
//! **Conics do not take the rational-quadratic road.** The NURBS Book
//! §7.3–7.4 form (shape factor `k = w₀w₂/w₁²`, arcs ≥ 180° needing
//! infinite control points) is representationally exact and is the
//! kernel's declared export/tessellation form for conics — but AP214
//! *has* `CIRCLE` and `ELLIPSE`, so using it here would be an equally
//! exact, strictly worse encoding: it discards the axes and centre
//! every reader consumes, reparameterizes the curve for nothing, and
//! trades a five-float record for a control/weight/knot triple. The
//! native entity wins wherever it exists, which for a conic that an edge
//! runs on is everywhere.
//!
//! **A spheroid's meridian does take it.** Swept whole, an `ELLIPSE` crosses
//! the axis and covers the surface twice, and Open CASCADE then reads some
//! faces with a pole on them as valid solids of the wrong volume. AP214
//! takes no trimmed curve there, so the half that covers the surface once is
//! an exact rational B-spline (`writer.rs`, `half_meridian`). Open CASCADE's
//! volume of a body read from it is out by up to 5.5e-7, relative, which is
//! its integral's error and not the surface's.
//!
//! **What still refuses**, typed and named, never silently degraded,
//! through [`StepExportError::UnsupportedSurface`]: a spindle torus, and
//! an offset (`Surface::Approx` on an offset's description), which refuses
//! rather than printing its fit in the place of a surface that the format
//! has an entity for (`OFFSET_SURFACE` is its own conversation).
//! A solid of several shells is told apart by their volumes before any is
//! written, so a cavity walled by a spheroid refuses as
//! [`StepExportError::ShellUnclassified`]. *Not yet*: a spheroid face has no
//! measured volume
//! (`work/ovoid/a-spheroid-face-measures-its-closed-form-volume-and-area.md`).
//! A DESCRIBED NURBS surface exports natively as
//! `B_SPLINE_SURFACE_WITH_KNOTS` since M6-3 (the loft walls; the
//! rational complex instance for weighted nets), and a NURBS carrier
//! as `B_SPLINE_CURVE_WITH_KNOTS` (the loft seams).
//!
//! # Export only — reading is `step-import`'s
//!
//! This crate WRITES STEP and does not read it. The kernel's reader is
//! the `step-import` crate, which imports exactly the exchange
//! structure this writer emits and closes the round trip in its own
//! tests (`crates/step-import/tests/roundtrip.rs`). The writer depends
//! on no reader: "round trip" in these docs means a reader — the
//! kernel's own or another CAD system's (the FreeCAD/OCC acceptance
//! below) — reconstructing our geometry.
//!
//! # Orientation mapping (cites the ratified conventions, adds none)
//!
//! - A face's outward normal is its stored surface normal with
//!   `topo::Face::sense` folded in (M5 S10; before S10 the stored normal
//!   simply WAS the outward normal — the M1 interior-left
//!   ratification, restated in `geom_brep::enters`). STEP has a field
//!   that means exactly this, so the mapping is an identity and not a
//!   conversion: `ADVANCED_FACE`'s `same_sense` is `Face::sense`,
//!   emitted `.T.`/`.F.` — negated only on a face of a void's shell,
//!   which is written reversed on purpose (below). The surface's
//!   `AXIS2_PLACEMENT_3D` axis
//!   stays the stored **chart** normal (with `ref_direction` the
//!   stored `u_ref`, ⊥ normal by the same convention) — correct
//!   precisely *because* `same_sense` carries the flip: the reversal
//!   is stated once, in the field the schema provides for it, and the
//!   exported surface stays the true surface. The sweep constructors
//!   mint `sense: false` on walls whose material lies against the
//!   chart normal — concave extrude walls, revolve's
//!   bore/cone/sphere/torus bands, and the under-side annulus that
//!   rides with them — and a boolean keeps a face on its operand's
//!   plane record wherever that record's chart faces out of the result.
//! - An edge's certified carrier parameter runs `start(he_plus) →
//!   end(he_plus)` (the M2 forward contract on `Edge::he_plus`), so
//!   every `EDGE_CURVE` has `same_sense = .T.` with its vertices taken
//!   from `he_plus`; an `ORIENTED_EDGE` is `.T.` exactly when the
//!   loop's half-edge is the edge's plus half.
//! - Outer loops as stored run counterclockwise about the outward
//!   normal and rings clockwise (interior-left), which is precisely
//!   STEP's convention for `FACE_OUTER_BOUND`/`FACE_BOUND` with
//!   orientation `.T.` — the stored direction is emitted unchanged.
//!   This holds for either face sense and the flag does not follow
//!   it: the schema *composes* a bound's orientation with the owning
//!   face's `same_sense`, so with the sense already emitted above, a
//!   second flip here would double-count it. The flag is `.F.` only on
//!   a void's shell, every face of which is written reversed (below).
//!
//! # Solids, shells, and voids
//!
//! A solid at rest is one piece of material: one `Outer` shell and the
//! `Void` shells of its cavities (tier 3, check 10). So the solid
//! itself is the association ISO 10303-42's `brep_with_voids` states
//! between a void and its outer shell, and each solid exports as one
//! representation item:
//!
//! - a one-shell solid as a `MANIFOLD_SOLID_BREP` over its
//!   `CLOSED_SHELL`;
//! - a solid with cavities as `BREP_WITH_VOIDS(name, #outer, (voids…))`,
//!   its `Outer` shell as the outer `CLOSED_SHELL` and each `Void`, in
//!   stored order, as an `ORIENTED_CLOSED_SHELL('', *, #shell, .F.)`.
//!
//! **The void's orientation.** An `oriented_closed_shell` with
//! orientation `.F.` *is* its `closed_shell_element` with every face
//! reversed (Part 42, `oriented_closed_shell.cfs_faces`), and
//! `brep_with_voids` takes its voids with orientation `.F.`: the
//! element is written as a closed shell in its own right, its faces
//! pointing out of the cavity it encloses (into the material), and the
//! `.F.` turns them to face away from the material, the way every face
//! of a solid does. A kernel `Void` shell already points its faces into
//! its cavity, away from the material, so the element is that shell
//! with every face reversed — `same_sense` negated and each bound
//! `.F.` — and the `.F.` reverses it back. Open CASCADE writes and
//! reads a void the same way (its writer reverses the void shell and
//! states `.F.`; its reader reverses a `.F.` void back), so a foreign
//! reader sees the cavity's material on the side the kernel does.
//!
//! The roles are read off `topo::classify_shells_of`, the kernel's one
//! shell-role reader, for every multi-shell solid before anything is
//! emitted; a shell whose volume the door cannot measure at its
//! reporting target refuses as [`StepExportError::ShellUnclassified`].
//! Single-shell solids are never classified: the at-rest gate owns a
//! lone shell's orientation, and their records are the ones a
//! `MANIFOLD_SOLID_BREP` always carried.
//!
//! # Determinism (D9)
//!
//! Same body value + same options ⇒ **byte-identical** file. Entity
//! ids are allocated in a single fixed traversal (solids → shells →
//! faces → outer-then-rings → loop cycle order; vertex/edge entities
//! minted at first encounter), hash maps are used for lookup only —
//! no hash iteration anywhere on the write path — and every real is
//! printed by the shortest round-trip formatter (`real.rs`): the
//! printed token parses back to the identical f64 bits, a `-0.0` to
//! `0.0`'s. There is no
//! wall-clock anywhere: the header timestamp is
//! [`StepOptions::timestamp`], a fixed string.
//!
//! # Fail loud (D4/D9)
//!
//! Every unrepresentable input is a typed [`StepExportError`]: no
//! lossy fallbacks, no NaN smuggling (`NaN`/`±∞` refuse at the float
//! printer with the offending context named). The door takes a
//! finished body, so a mid-surgery one (null scaffolding, empty loops,
//! a key that does not resolve) is refused by the at-rest gate before
//! the writer sees it, and the writer reads what that gate holds as an
//! invariant: a broken one panics rather than refusing.
//!
//! # External acceptance
//!
//! The parse-back oracles prove syntax and reconstructed topology; the
//! acceptance gate for "real CAD systems read our files" is external
//! (the admesh pattern, STEP-shaped): `scripts/check_step.sh` runs a
//! headless FreeCAD/OCC import over the committed fixtures in
//! `tests/fixtures/` and asserts validity, entity counts, and volume.

#![cfg_attr(not(test), deny(clippy::disallowed_methods))]
use std::collections::HashMap;

use geom_core::Tol;
use topo::{AtRestBody, EdgeKey, FaceKey};

mod real;
mod spiric;
mod writer;

pub use real::fmt_real;
// Public so that a test can hold the spline against the carrier itself:
// the document alone does not show how far apart they are.
pub use spiric::spiric_export_spline;

/// Typed export failure (closed enum, D4 ¶3). Every variant names the
/// offending entity or value — the writer never silently degrades
/// output, and panics only on a broken kernel invariant.
#[derive(Debug)]
pub enum StepExportError {
    /// A real value on the write path (coordinate, direction component,
    /// uncertainty) is NaN or ±∞ — unrepresentable as a Part 21 real.
    NonFiniteReal {
        /// The offending value.
        value: f64,
        /// Which quantity was being printed (static description).
        context: &'static str,
    },
    /// A header/product string contains characters outside Part 21's
    /// basic alphabet — the writer refuses rather than emit an
    /// encoding it cannot promise importers read back. [`quoted`]
    /// decides the band and this arm's `Display` states it; neither
    /// number is repeated here.
    UnrepresentableString {
        /// Which string field was being quoted (static description).
        context: &'static str,
    },
    /// A face's surface has no printer. Since M5 PR 13 every
    /// ELEMENTARY_SURFACE prints (plane, cylinder, cone, sphere,
    /// torus) and since M6-3 described NURBS surfaces print as
    /// `B_SPLINE_SURFACE_WITH_KNOTS`, so the live cases are the spindle
    /// torus, whose AP214 entity has no printer here, an offset,
    /// which refuses rather than print its fit in the place of the
    /// format's own entity, and a screw's wall whose fit is further from
    /// it than the uncertainty that the file states. Typed refusal, never
    /// a B-spline approximation of an analytic surface.
    UnsupportedSurface {
        /// The face whose surface is out of subset.
        face: FaceKey,
        /// The surface variant's name.
        kind: &'static str,
    },
    /// An edge's certified carrier cannot be printed: a spiric whose
    /// export-only spline is refused, or is not certified within a
    /// quarter of the file's uncertainty under the node cap.
    UnsupportedCurve {
        /// The edge whose carrier is out of subset.
        edge: EdgeKey,
        /// The carrier variant's name, and why its spline is refused.
        kind: &'static str,
    },
    /// The body holds no solid: the empty body, which is finished. An
    /// empty DATA section would be a conformance defect, so the writer
    /// refuses.
    NothingToExport,
    /// `topo::classify_shells_of` refused a shell of a multi-shell
    /// solid. On a body at rest its role reading is check 10's and
    /// cannot refuse here, so the refusal is the door's measurement of
    /// the shell's volume at the reporting target
    /// (`topo::ShellClassifyError::Props`); it names the shell.
    ShellUnclassified {
        /// The door's refusal.
        source: Box<topo::ShellClassifyError>,
    },
    /// An explicit [`StepOptions::uncertainty_m`] is not finite and
    /// strictly positive.
    InvalidUncertainty {
        /// The rejected value.
        value: f64,
    },
    /// An I/O failure from the output sink.
    Io(std::io::Error),
}

impl StepExportError {
    fn write(
        &self,
        f: &mut core::fmt::Formatter<'_>,
        at: Option<geom_brep::recourse::ReadAt>,
    ) -> core::fmt::Result {
        match self {
            Self::NonFiniteReal { value, context } => write!(
                f,
                "step export: {context} is {value}, which has no Part 21 real representation"
            ),
            Self::UnrepresentableString { context } => write!(
                f,
                "step export: {context} contains characters outside Part 21's basic \
                 alphabet (0x20..=0x7E)"
            ),
            Self::UnsupportedSurface { face, kind } => {
                write!(
                    f,
                    "step export: face {face}'s surface ({kind}) has no STEP printer: \
                     planes, cylinders, cones, spheres, spheroids, ring tori and exact \
                     NURBS surfaces print, and no other is written as though it were one \
                     of them"
                )?;
                if at.is_some() {
                    f.write_str(
                        ". Recourse: build that face on a surface that prints, or \
                         export the body's mesh as STL",
                    )?;
                }
                Ok(())
            }
            Self::UnsupportedCurve { edge, kind } => {
                write!(
                    f,
                    "step export: edge {edge}'s curve cannot be written ({kind}): STEP \
                     has no entity for a spiric, the curve of a plane that cuts a torus \
                     parallel to its axis, so the file holds a spline that is certified \
                     to lie within a quarter of its stated uncertainty"
                )?;
                if at.is_some() {
                    f.write_str(
                        ". Recourse: export at a larger uncertainty, or export the \
                         body's mesh as STL. A body far from the origin can also \
                         be moved nearer it, where a finer uncertainty is met",
                    )?;
                }
                Ok(())
            }
            Self::NothingToExport => {
                f.write_str("step export: the body is empty: it holds no solid to write")?;
                if at.is_some() {
                    f.write_str(". Recourse: export a body that holds a solid")?;
                }
                Ok(())
            }
            Self::ShellUnclassified { source } => write!(
                f,
                "step export: a shell of a multi-shell solid cannot be classified \
                 outer or void: {}",
                // The shell door's own reading, at a build, whichever door
                // reads the export.
                // reads-at: build — the shell door's own reading, at a build, whichever door reads
                // the export
                geom_brep::recourse::read_at(source.as_ref(), geom_brep::recourse::at_build(at))
            ),
            Self::InvalidUncertainty { value } => write!(
                f,
                "step export: uncertainty override {value} is not finite and strictly \
                 positive"
            ),
            Self::Io(e) => write!(f, "step export: I/O failure: {e}"),
        }
    }
}

geom_brep::ended_by_write!(StepExportError);

impl std::error::Error for StepExportError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io(e) => Some(e),
            Self::ShellUnclassified { source } => Some(source.as_ref()),
            _ => None,
        }
    }
}

/// Export options: everything that lands in the file besides the body.
///
/// Determinism (D9): the writer is a pure function of `(body, options)`
/// — equal inputs give byte-identical files. In particular the header
/// timestamp is **this fixed string**, never a wall-clock read; callers
/// wanting a real timestamp supply one (ISO 8601, e.g.
/// `2026-07-23T12:00:00`).
#[derive(Clone, Debug, PartialEq)]
pub struct StepOptions {
    /// The product name: `PRODUCT` id/name, the `MANIFOLD_SOLID_BREP`
    /// name, and the header's file name (with `.step` appended).
    /// Part 21 basic alphabet only (apostrophes and backslashes are
    /// escaped for you).
    pub product_name: String,
    /// The header `FILE_NAME` time_stamp field, verbatim. Fixed epoch
    /// placeholder by default (determinism over false freshness).
    pub timestamp: String,
    /// The header author field (empty by default).
    pub author: String,
    /// The header organization field (empty by default).
    pub organization: String,
    /// The header originating_system field (empty by default).
    pub originating_system: String,
    /// The `UNCERTAINTY_MEASURE_WITH_UNIT` length value in meters:
    /// `Some(ε)` explicit (must be finite and > 0), `None` states the
    /// ε of the tolerance the export is given (D4 ¶1 — the one ε the
    /// body was built under).
    pub uncertainty_m: Option<f64>,
}

impl Default for StepOptions {
    fn default() -> Self {
        Self {
            product_name: "part".to_owned(),
            timestamp: "1970-01-01T00:00:00".to_owned(),
            author: String::new(),
            organization: String::new(),
            originating_system: String::new(),
            uncertainty_m: None,
        }
    }
}

/// Serializes `body` as an AP214 Part 21 exchange file (crate docs for
/// the mapping, subset, and conformance decisions) and returns it as a
/// string.
///
/// # Errors
///
/// [`StepExportError`] — out-of-subset geometry, the empty body,
/// non-finite values, an option the file cannot state. Finished planar
/// bodies from the public construction APIs export cleanly.
pub fn step_string(
    body: &AtRestBody<f64>,
    options: &StepOptions,
    tol: Tol,
) -> Result<String, StepExportError> {
    writer::write_document(body, options, tol)
}

/// [`step_string`], written to an [`std::io::Write`] sink.
///
/// # Errors
///
/// As [`step_string`], plus [`StepExportError::Io`] from the sink.
pub fn write_step<W: std::io::Write>(
    body: &AtRestBody<f64>,
    options: &StepOptions,
    sink: &mut W,
    tol: Tol,
) -> Result<(), StepExportError> {
    let document = step_string(body, options, tol)?;
    sink.write_all(document.as_bytes())
        .map_err(StepExportError::Io)
}

/// Quotes `s` as a Part 21 string literal: surrounding apostrophes,
/// `'` doubled, `\` doubled; any character outside the basic alphabet
/// (0x20..=0x7E) is a typed refusal.
///
/// **This match arm is where the writer's band is decided.** The
/// crate states it in exactly two other places — the refusal a caller
/// reads ([`StepExportError::UnrepresentableString`]'s `Display`) and
/// the row that pins both bounds (`tests/export.rs`'s
/// `part21_basic_alphabet_bounds`). Anything else that needs to
/// mention the alphabet names it without the numbers.
///
/// The band is the writer's alone: `step_import` carries a string as its
/// file wrote it and has no alphabet to refuse by. The identical band in
/// `stl`'s `SolidName` is another rule, and does not move with this one.
fn quoted(s: &str, context: &'static str) -> Result<String, StepExportError> {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('\'');
    for ch in s.chars() {
        match ch {
            '\'' => out.push_str("''"),
            '\\' => out.push_str("\\\\"),
            ' '..='~' => out.push(ch),
            _ => return Err(StepExportError::UnrepresentableString { context }),
        }
    }
    out.push('\'');
    Ok(out)
}

/// Lookup-only id caches for entities shared across the walk: vertices
/// and edges are referenced by every adjacent face, and a surface by
/// every face that wears it, so one surface entity is written per
/// surface key (`[import]`, "Records follow the file"). Hash maps are
/// never iterated — output order is the traversal's (D9).
#[derive(Default)]
struct SharedIds {
    vertex_points: HashMap<topo::VertexKey, u64>,
    edge_curves: HashMap<EdgeKey, u64>,
    surfaces: HashMap<topo::SurfaceKey, u64>,
}
