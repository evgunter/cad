//! The authoring façade: one crate to depend on.
//!
//! # The contract
//!
//! 1. **One dependency, closed over error payloads.** Everything an
//!    authoring consumer needs is reachable from `pncad`. The kernel
//!    crates are re-exported as modules (`pncad::profile`,
//!    `pncad::topo`, …), so a consumer's manifest names `pncad` and
//!    nothing else — including the *payload types of error enums*,
//!    which are otherwise the leak that forces a second `path`
//!    dependency: `topo::BooleanError::Escalated` carries a
//!    `geom_core::Indeterminate` that `topo` does not re-export, so a
//!    `topo`-only consumer can receive the error and not spell its
//!    payload. Re-exporting the owning crates closes
//!    that whole class rather than one case, at the cost of a longer
//!    path for the few payloads that sit below their owner's root
//!    (`geom_core::spline::KnotAlgebraError`,
//!    `sweep::blend::BlendError`, `topo::boolean::ContainError`,
//!    `mesh::validate::MeshError`) — a longer path, never a second
//!    crate — and it required **zero kernel edits**, which is the
//!    rule other crates cite when they need a payload type and find
//!    its owner does not re-export it: the answer is a direct edge on
//!    the owning crate, never a new re-export added to somebody
//!    else's root. `tests/all.rs` is the pin: it matches on the
//!    cross-crate payloads using only `pncad::` paths, and a guard
//!    test there reads its own source and fails if any kernel crate
//!    is named outside one.
//! 2. **A prelude.** [`prelude`] is the curated common surface,
//!    derived from what the demo corpus actually imports rather than
//!    from taste: the profile vocabulary, the four body operations,
//!    the validation ladder, mass properties, tessellation, the
//!    STL/STEP export doors, and the document layer's entry points.
//!    Everything else stays one module hop away.
//! 3. **f64-first seams.** The kernel is generic over
//!    [`geom_core::Real`] so it can run at `f64`, at certified
//!    intervals, and at dual numbers. Authoring code should not pay
//!    for that: [`authoring`] holds the thin constructors that take
//!    plain `f64` and embed it, so a scene writes `p3(0.0, 0.0, 1.0)`
//!    instead of `Point3::new(S::from_f64(0.0), …)`. Generic
//!    instantiation stays the kernel's interior; the seam pays the
//!    conversion once, exactly (`from_f64` is an exact embedding for
//!    every implementor).
//! 4. **Fail-loud, typed errors.** The façade adds no `unwrap`, no
//!    silent default, and no softening: every wrapper here returns
//!    the kernel's own `Result` with the kernel's own error type. A
//!    façade that panicked where the kernel refused would be a worse
//!    library than no façade.
//!
//! # What the façade itself contains
//!
//! No geometry and no numeric behavior. The **authoring** surface is
//! re-exports and thin wrappers that do nothing but call into the
//! kernel: every [`authoring`] seam but two is a single kernel
//! constructor call. The two are the fallible pair — [`validated`],
//! the two-call form (`Profile::new` then `Profile::validate`) the
//! demo corpus wrote by hand at every scene, and [`polygon`], the
//! PATHS-lattice chain a coordinate table lowers to, which classifies
//! every corner at authoring and so can refuse one.
//!
//! **[`workspace`] is not that, deliberately.** It is a real
//! subsystem: it scans a directory of save files, reads each one's
//! `id:` header, refuses a duplicate id naming both claimants,
//! resolves a `DocRef` through the full load door and checks the
//! content pin it recomputes, writes new and rewritten files, mints
//! random document ids from OS entropy, and implements
//! [`document::PartResolver`] so an evaluation can cross the
//! document seam. It lives here rather than in `editor-core` because
//! the kernel is deterministic by construction: ambient randomness
//! and the filesystem are exactly what must stay out of it, so the
//! layer allowed to hold them is this one. What it adds is I/O and
//! identity — still no geometry and still no numerics.
//!
//! **[`tolerance`] is not that either**, and it is the third thing this
//! section has to name. It re-exports `geom_core`'s ε vocabulary and
//! adds three doors that *report* the run's committed ε and where it
//! came from. Two of them — [`tolerance::report`] and
//! [`tolerance::eps_source`] — **commit the ambient bootstrap as a side
//! effect of being asked**, exactly as `Tolerance::get` does, so a
//! program that later loads a document turns that load into a
//! `ToleranceConflict` by having asked. That is the one place in this
//! façade where calling a wrapper changes the run, and
//! [`tolerance::committed_report`] is the door that does not; the
//! module says so at each of the three. **So the section's *"no numeric
//! behavior"* is true of the geometry and false of ε**: nothing here
//! computes a number, and two doors here can decide which ε every later
//! predicate is evaluated at. Stating that is the whole reason this
//! module is named in a section about what the façade contains.
//!
//! [`validated`]: authoring::validated
//! [`polygon`]: authoring::polygon
//!
//! # Start here
//!
//! **[`guide::journey`] is the guide** — quickstart, then the
//! canonical journey from authoring to export, in Rust and Python
//! side by side. Every code block in it is a doctest, so it cannot
//! drift from this crate. The rest of the written documentation:
//!
//! - [`guide::examples`] — the corpus as the example set: every tour
//!   scene and corpus document, and what each demonstrates.
//! - [`guide::fail_loud`] — the refusal vocabulary, layer by layer.
//!   If something refused and you want to know why, start there.
//! - [`guide::selecting`] — naming and selecting entities: the
//!   materializers, the pattern language, the geometric filters, and
//!   the detect/declare protocol. The worked examples for
//!   [`select`].
//! - [`guide::meshing`] — the ladder's tessellate and cross-check
//!   rungs from the bindings' side: what a mesh carries across, and
//!   how a caller re-derives closure and volume from it.
//! - [`guide::assembly`] — parts, instances and mates: the workspace
//!   store, the identity/pin/reference split, `evaluate`'s resolver
//!   and memo, the solve and the at-rest gate, split/inline and the
//!   pin-update door.
//! - [`guide::north_star_audit`] — what the Python bindings can
//!   author today, and the named gaps.
//!
//! The example corpus proper is `demos/tour`: 34 stops across 15
//! scene modules that depend on this crate and nothing else, each
//! running the same ladder — author a profile, build a body, validate
//! it at tiers 1→2→3/3′, measure its mass properties, tessellate,
//! cross-check the mesh against the exact measure, export. That
//! ladder is what the guide teaches.
//!
//! # A seventeen-line example
//!
//! ```
//! use geom_core::Tol;
//! use pncad::prelude::*;
//!
//! let tol = Tol::witness();
//! let square: ClosedLoop<f64> = start(p2(0.0, 0.0))
//!     .line_to(p2(1.0, 0.0), tol)?
//!     .line_to(p2(1.0, 1.0), tol)?
//!     .line_to(p2(0.0, 1.0), tol)?
//!     .line_to(Start, tol)?;
//! let profile = validated(SketchPlane::<f64>::xy(), vec![square.into()], tol)?;
//! let body = extrude(&profile, Extrusion::straight(real(1.0), ExtrudeSide::Along), tol)?.body;
//! // The door finishes its result: `body` is tier-3 valid, at rest.
//! decisions! { enum Asked { UnitCube } }
//! let unit = Settle::Contains { lo: 1.0 - 1e-6, hi: 1.0 + 1e-6, name: Asked::UnitCube.erased() };
//! let asked = unit.within(Budget::readings(64.0));
//! assert_eq!(mass_properties(&body, tol, asked)?.stop, Stop::Settled(SettleVerdict::Holds(true)));
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```

#![cfg_attr(not(test), deny(clippy::disallowed_methods))]
// ---------------------------------------------------------------
// Module re-exports: the whole authoring surface, one hop away.
// ---------------------------------------------------------------

// NOT re-exported as a module: the document layer is exposed
// through the curated `document` + `select` surfaces instead. Its
// arena keys are body-lineage-scoped and must not leave editor-core,
// and a whole-crate re-export would hand them out one hop past that
// seal. Kernel crates keep their module re-exports below —
// they carry geometry, not keys into a particular evaluation.
/// Geometry: the analytic `Curve3`/`Surface` kinds, NURBS curves in
/// 2-D and 3-D and NURBS surfaces, fitting, projection.
pub use geom;
/// B-rep geometry primitives: surface/curve kinds, pcurves, section
/// classification. Mostly interior, but it owns error payload types
/// that surface through `topo` and `sweep` refusals.
// Its edge specs (`EdgeCurveSpec`, `EdgeDescriptionSpec`) stay nameable
// here because public doors outside topo's construction tier read and
// write them: `EdgeCurve::{mint, certify, certify_stated}` certify one
// into an edge curve, and `EdgeCurve::{split_specs, restated_spec,
// restated_in_chart, restated_at, restated_on_pair}` return them.
// None of those mutates a body; the doors that do are the tier, which
// `topo` below leaves out.
pub use geom_brep;
/// The numeric foundation: points, vectors, transforms, the [`Real`]
/// scalar trait, and the tolerance environment.
///
/// [`Real`]: geom_core::Real
pub use geom_core;
/// Certified tessellation and the mesh validation cross-checks.
pub use mesh;
// `profile` is NOT re-exported whole:
// `pncad::profile::ProfileLoop::polygon` was the measured leak of the
// raw authoring tier past the curated surface. `pub mod profile`
// below is the narrowed replacement — a curated module in place of a
// whole-crate re-export, applied to one nameability.
/// The D6 API-boundary quantity layer: `Length`/`Angle`/
/// `Count` newtypes, the unit table + constants (`25.0 * MM`), and
/// the display formatter. NOTE: `quantity::Length` is the public
/// quantity type; `geom_core::predicate::Margin<T>` is the
/// kernel-internal classify-seam margin type — different things, and
/// only the former is prelude surface.
pub use quantity;
/// STEP AP214 export.
pub use step_export;
/// STEP import and its adoption diagnostics.
pub use step_import;
/// STL export, binary and ASCII.
pub use stl;
/// The body operations: extrude, revolve, loft, the sweeps along a path
/// and along a screw, and the blends.
pub use sweep;
// `topo` is NOT re-exported whole: its construction tier (the Euler
// operators and the description setters) is the kernel's internal API.
// `pub mod topo` below is the curated replacement.

// `bvh` is deliberately NOT re-exported: it is an interior
// acceleration structure. No demo scene, no export corpus, and no
// document-layer path names it, and that measurement is what decides
// the re-export. Re-export it the day a consumer needs it.

pub mod analysis;
pub mod authoring;
pub mod document;
pub mod export;
pub mod guide;
pub mod pattern;
pub mod prelude;
pub mod profile;
pub mod select;
pub mod tolerance;
pub mod topo;
pub mod trace;
pub mod workspace;
