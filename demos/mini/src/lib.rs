//! The visual demo tour: builds the highlight bodies through the
//! kernel's public profile/sweep/boolean/split APIs plus the M4 recipe
//! layer, narrates each stop (operations, topology census, genus,
//! validation tiers, exact vs meshed mass properties), and exports
//! binary STL + (where the analytic subset allows) AP214 STEP per
//! body, plus a scene manifest (`scenes.json`) for the render step
//! (`demos/render.sh` — headless FreeCAD importing OUR STEP files,
//! matplotlib as fallback) and, per face, its `(u, v)` chart with its
//! trim loops drawn on it (`uv/*.svg` + `uv.json`, the renderer-free
//! third lane — see [`uvdump`] and `demos/render-uv.sh`).
//!
//! Usage: `cargo run --release -- <outdir>` (from `demos/tour/`).
//!
//! # The demos' purpose (Ev, 2026-08-09 — binding for every edit here)
//!
//! These scenes exist to demonstrate REAL, NATURAL library usage —
//! the way a user would actually write the model. Consequences:
//!
//! - It is always acceptable to update a demo in a way that is NOT
//!   byte-identical when the point is better authoring; mechanical
//!   migrations (imports, plumbing) should still prove byte-identity
//!   because there the diff proves nothing changed.
//! - If some aspect of a demo is AWKWARD to write through the public
//!   surface, that awkwardness is a LIBRARY FINDING: record it (gap
//!   comment here + the orchestrator's log) as something to fix in
//!   the library — never quietly work around it, and never contort
//!   the demo to hide it.
//! - Standing goal: every demo authorable through the Python
//!   bindings; what a demo cannot do through the curated document
//!   surface is a named gap, not a private exception.
//!
//! # The layer the scenes are composed at
//!
//! Every scene is generic over the run scalar `S` ([`scalar::Scalar`])
//! and every number in it is an `f64` literal or an `f64` expression,
//! so a scene is COMPOSED at `f64` — in the kernel's own `Point3<f64>`
//! and `Vec3<f64>` — and LIFTED to `S` at the door it is handed to.
//! The lift has two spellings and they divide on one line: where the
//! components are written at the door it is
//! [`pncad::authoring`]'s `p2`/`v2`/`p3`/`v3`, and where an
//! already-composed `f64` value crosses — a frame a scene built, a
//! turtle's point, a stored carrier — it is `map(S::from_f64)`, once,
//! on the value. [`lily`] states the rule in full and is the worked
//! example; it holds for every scene here.

#![allow(dead_code, unused_imports, unused_variables, clippy::unwrap_used, clippy::expect_used, clippy::panic)]

pub mod booleans;
pub mod bool_bodies;
pub mod projectbox;
pub mod cutaway;
pub mod lily;
pub mod scalar;
pub mod skinned;
pub mod teapot;
pub mod walls;
pub mod world;
pub mod uvdump;

use pncad::document::ProfileDoc;
use pncad::geom_core::Tol;
use pncad::mesh::validate::{check_mesh, signed_volume, triangle_count};
use pncad::prelude::{Evaluation, RecipeNodeId};
use pncad::topo::readback::euler_counts;
use pncad::topo::{AtRestBody, Body, Budget, ContactRecords, EulerCounts, Question, Settle};

/// One body of a tour scene: its own STL/STEP exports, its own
/// validation posture. `contacts` is `Some` exactly when the body is a
/// boolean result — tier 3′ then runs `validate_pseudomanifold` with
/// the op's OWN contact records.
pub struct SceneBody {
    pub name: String,
    pub body: Body<f64>,
    pub contacts: Option<ContactRecords>,
    /// Whether this body is an ASSEMBLY at rest, whose tier-3′ verdict
    /// was taken at the assembly door rather than here. See
    /// [`SceneBody::at_rest`].
    at_rest: bool,
    /// Base RGB for the render manifest.
    color: [f64; 3],
    /// Render transparency, 0–100 (0 = opaque, the default). Carried
    /// in the manifest so
    /// it is a property of the SCENE rather than of a renderer: a
    /// shape whose point is what happens INSIDE it (a neck entering a
    /// body wall) cannot be read from an opaque render at any camera.
    transparency: u8,
    /// The durable name of every face of this body, where the scene
    /// built it from an evaluated document and could hand one over.
    /// See [`SceneBody::named`].
    face_names: Option<tess_meter::FaceNames>,
    /// `Some(δ)` when the scene asks this body for a finer chordal
    /// deviation than its own [`TourStop::delta`]. See [`SceneBody::finer`].
    delta: Option<f64>,
    /// The STEP file the body's document wrote, where it came out of
    /// one; `None` writes the body itself. See [`SceneBody::of_node`].
    step: Option<String>,
}

impl SceneBody {
    /// A non-boolean body, planar or curved. STEP export is REQUIRED
    /// to succeed: since M5 PR 13 the writer covers every surface and
    /// carrier kind these bodies carry.
    pub fn plain(name: impl Into<String>, color: [f64; 3], body: Body<f64>) -> Self {
        Self {
            name: name.into(),
            body,
            contacts: None,
            at_rest: false,
            color,
            transparency: 0,
            face_names: None,
            delta: None,
            step: None,
        }
    }

    /// The same body, rendered see-through (`t` = 0–100). Only for
    /// shapes whose subject is interior — the Klein bottle's neck
    /// inside its own body wall is the founding case.
    fn transparent(mut self, t: u8) -> Self {
        self.transparency = t;
        self
    }

    /// The same body, meshed at chordal deviation `delta` where the
    /// rest of its scene takes [`TourStop::delta`]: a small feature on one
    /// body (a glyph's inner arc) is paid for on that body alone.
    ///
    /// Finer only — [`SceneBody::delta`] refuses a `delta` that is not
    /// strictly under the scene's, so the scene's budget is the
    /// coarsest any of its bodies is meshed at.
    pub fn finer(mut self, delta: f64) -> Self {
        self.delta = Some(delta);
        self
    }

    /// The chordal deviation this body is meshed at, in a scene whose
    /// own is `scene`.
    ///
    /// # Panics
    ///
    /// If the body's [`SceneBody::finer`] budget is not strictly finer
    /// than `scene`.
    pub fn delta(&self, scene: f64) -> f64 {
        match self.delta {
            None => scene,
            Some(d) => {
                assert!(
                    d > 0.0 && d < scene,
                    "{}: a per-body delta {d:e} must be finer than its scene's {scene:e}",
                    self.name
                );
                d
            }
        }
    }

    /// A door's finished RESULT, validated as [`Self::seamed`] against
    /// the contact records it holds.
    fn finished(
        name: impl Into<String>,
        color: [f64; 3],
        body: pncad::topo::AtRestBody<f64>,
    ) -> Self {
        let contacts = body.records().clone();
        Self::seamed(name, color, body.into_body(), contacts)
    }

    /// A boolean RESULT: validated at tier 3′ against the op's own
    /// contact records rather than through the plain geometric gate.
    /// Curved results (M5 PR 11's boss ∪ plate, whose cylinder walls
    /// and circle seam arcs are what the curved arms were written for)
    /// take this door too — the contacts, not the surface kind, are
    /// what it is about.
    fn seamed(
        name: impl Into<String>,
        color: [f64; 3],
        body: Body<f64>,
        contacts: ContactRecords,
    ) -> Self {
        Self {
            name: name.into(),
            body,
            contacts: Some(contacts),
            at_rest: false,
            color,
            transparency: 0,
            face_names: None,
            delta: None,
            step: None,
        }
    }

    /// An ASSEMBLY at rest: a multi-solid product whose contacts are
    /// the records the at-rest census wrote for the touches between
    /// its copies (A5's at-rest door).
    ///
    /// Its tier-3′ verdict is taken by the at-rest check —
    /// `CheckId::AtRest`, run in the scene — which reads the census
    /// together with the records the gather wrote; the plain
    /// `validate_pseudomanifold` call below sees the body alone. So
    /// this door REPORTS what the plain call said and leaves the
    /// verdict to the scene, which asserts it.
    ///
    /// **This is a NARROWING of the harness, and it is deliberate.**
    /// Where `seamed` panics on any tier-3′ refusal, this arm prints,
    /// so a regression that moved a body from certified to refused
    /// would pass `run_body` unremarked. The gate that catches such a
    /// change is the scene's own `assemble` call, which panics unless
    /// the gate certifies; a body taking this door without that
    /// assertion beside it would be validated by nobody.
    fn at_rest(
        name: impl Into<String>,
        color: [f64; 3],
        body: Body<f64>,
        contacts: ContactRecords,
    ) -> Self {
        Self {
            name: name.into(),
            body,
            contacts: Some(contacts),
            at_rest: true,
            color,
            transparency: 0,
            face_names: None,
            delta: None,
            step: None,
        }
    }

    /// **This body came out of an evaluated document, so its faces
    /// have durable names** — the budget sweep writes them into its
    /// `name` column, where `tools/tess-lint` can eventually join on
    /// something a face reorder does not move.
    ///
    /// The scenes that can take this door are the ones that still hold
    /// the evaluation when they hand the body over; a scene built
    /// through the verbs or the kernel directly has no document to
    /// name from, its rows carry an EMPTY name, and that is the honest
    /// answer rather than a gap to paper over.
    fn named(mut self, ev: &Evaluation<f64>, node: RecipeNodeId) -> Self {
        self.face_names = Some(face_names(ev, node, &self.body));
        self
    }

    /// **This body is `node`'s value in `ev`**, so its STEP file leaves
    /// through the document's own door ([`node_step`]) rather than the
    /// body writer.
    fn of_node(mut self, ev: &Evaluation<f64>, node: RecipeNodeId, tol: Tol) -> Self {
        self.step = Some(node_step(&self.name, ev, node, tol));
        self
    }

    /// **This body is `doc`'s product in `ev`**, so its STEP file is
    /// the whole document's ([`product_step`]).
    fn of_product(mut self, doc: &ProfileDoc, ev: &Evaluation<f64>, tol: Tol) -> Self {
        self.step = Some(product_step(&self.name, doc, ev, tol));
        self
    }
}

/// The STEP options every tour export writes under: the body's name as
/// its product name.
fn step_options(name: &str) -> pncad::step_export::StepOptions {
    pncad::step_export::StepOptions {
        product_name: name.to_owned(),
        ..Default::default()
    }
}

/// **`node`'s value in `ev` as a STEP file named `name`**, through the
/// document's export door ([`pncad::export::step_for_node`]).
///
/// # Panics
///
/// If the door refuses.
pub fn node_step(name: &str, ev: &Evaluation<f64>, node: RecipeNodeId, tol: Tol) -> String {
    pncad::export::step_for_node(ev, node, &step_options(name), tol)
        .unwrap_or_else(|e| panic!("{name}: the document's STEP door refused: {e}"))
}

/// **`doc`'s product in `ev` as a STEP file named `name`**, through the
/// whole document's export door ([`pncad::export::export_document_step`]).
///
/// # Panics
///
/// If the door refuses.
pub fn product_step(name: &str, doc: &ProfileDoc, ev: &Evaluation<f64>, tol: Tol) -> String {
    pncad::export::export_document_step(ev, doc, &step_options(name), tol).unwrap_or_else(|e| {
        panic!(
            "{name}: the document's STEP door refused: {}",
            e.spoken(doc)
        )
    })
}

/// Every face of `body` named through the façade's own door
/// (`pncad::select::face_name`), rendered flat for one CSV field.
///
/// **The rendering is the ratified structural serialization (F3) with
/// one substitution, and both halves of that matter.** A
/// `StableName`'s `Display` is prose — *"the end cap of node 3"* —
/// words for a person, which nothing parses back into a name, so the
/// token would not be a key at all. Its serde form
/// carries the whole derivation path. A `StableName` holds no strings
/// anywhere (every payload is a closed enum or an integer), so the
/// only `,` its JSON can contain is a structural separator and the
/// only `;` it can contain is none: swapping the one for the other is
/// injective, and it is what makes the token a single CSV field.
///
/// # Panics
///
/// If `node`'s table does not name a face of `body` — the caller has
/// paired an evaluation with a body that did not come out of it, and
/// every name it DID hand over would then be on the wrong face.
pub fn face_names(
    ev: &Evaluation<f64>,
    node: RecipeNodeId,
    body: &Body<f64>,
) -> tess_meter::FaceNames {
    body.faces()
        .map(|(key, _)| {
            let name = pncad::select::face_name(ev, node, 0, key).unwrap_or_else(|e| {
                panic!("node {node:?} does not name face {key:?} of the body it evaluated: {e:?}")
            });
            let token = serde_json::to_string(name)
                .expect("a StableName is structurally serializable (F3)")
                .replace(',', ";");
            let name = tess_meter::FaceName::new(token)
                .expect("a StableName's JSON has no comma left in it and is never empty");
            (key, name)
        })
        .collect()
}

/// Scene presentation: the classic matplotlib view spec (elevation and
/// azimuth in degrees, plus which axis is display-up); the renderers
/// derive their cameras from it.
pub struct View {
    elev: f64,
    azim: f64,
    up: char,
}

/// One tour stop = one rendered scene (possibly several bodies). Named
/// `TourStop`, not `Stop`, so it is never read as the measurement's
/// [`pncad::topo::Stop`], which this file also matches on.
pub struct TourStop {
    pub name: &'static str,
    /// Montage caption (defaults to `name` when empty).
    caption: String,
    /// Whether the scene is a montage panel (aux proof renders — the
    /// silhouette shadow views — render standalone only).
    montage: bool,
    story: &'static str,
    ops: &'static str,
    /// The chordal deviation every body is meshed at, unless it asks
    /// for a finer one ([`SceneBody::finer`]).
    delta: f64,
    note: Option<String>,
    view: View,
    pub bodies: Vec<SceneBody>,
}

/// A body entry for the scene manifest: file stems + render color.
///
/// Both stems are unconditional: every tour body tessellates and
/// exports both files, and [`run_body`] fails the tour on any refusal
/// rather than emitting a body without one. The format's `step` is
/// nullable for the wild-corpus generator, whose STEP is an input
/// fixture rather than something it exported (`demos/manifest.py`).
struct ManifestBody {
    stl: String,
    step: String,
    color: [f64; 3],
    transparency: u8,
}

/// Whether a boolean result declares no contacts, which is how its
/// body is routed: a TRANSVERSE curved boolean declares none and takes
/// plain tier 3, because the 3′ census is exact-on-planar by ruling
/// (C12.4/OQ5: a TOUCHING curved result refuses there — pinned in
/// `sweep/tests/m5_pr9_boss_union.rs`); a result that declares some
/// takes 3′ with them.
fn declares_no_contacts(contacts: &ContactRecords) -> bool {
    contacts.cell_pairs().next().is_none()
}

/// What a user sees taking a hollow body through STEP: the export, and
/// the re-import, which ships one solid with the same shell roles.
pub struct StepRoundTrip {
    /// The re-imported solid's `Void` shells.
    pub voids: usize,
    /// The re-imported body's certified volume (m³).
    pub volume: f64,
}

/// Exports `body` and imports the text back through the public doors,
/// panicking, named by `label`, on a refusal at either. The re-import
/// is one solid of one `Outer` shell with as many cavities as the body
/// has, whose certified volume overlaps the body's own (both enclosures
/// of one true volume, plus a fold-order slop of `1e-12·|V|`)
/// ([`StepRoundTrip`]).
pub fn step_round_trip(label: &str, body: &Body<f64>, tol: Tol) -> StepRoundTrip {
    let finished = pncad::topo::finish(pncad::topo::Built::of(body.clone()), tol)
        .unwrap_or_else(|e| panic!("{label}: the at-rest gate refused: {e:?}"));
    let text = pncad::step_export::step_string(&finished, &step_options(label), tol)
        .unwrap_or_else(|e| panic!("{label}: STEP export refused: {e:?}"));
    read_back(label, &text, &finished, tol)
}

/// **The re-import of `text`**, a STEP file written for `exported`,
/// held to the same claims as [`step_round_trip`]. For a file that a
/// document door wrote.
pub fn read_back(label: &str, text: &str, exported: &AtRestBody<f64>, tol: Tol) -> StepRoundTrip {
    let back = match pncad::step_import::import_step(text, &Default::default(), tol) {
        Ok(pncad::step_import::StepImport::Solid { body, .. }) => body,
        Ok(_) => panic!("{label}: the STEP re-import is not a solid"),
        Err(e) => panic!("{label}: STEP re-import refused: {e:?}"),
    };
    let roles = |body: &pncad::topo::AtRestBody<f64>, which: &str| {
        let rows = pncad::topo::classify_shells(body, tol)
            .unwrap_or_else(|e| panic!("{label}: the {which} shells classify: {e:?}"));
        let count = |role| rows.iter().filter(|row| row.role == role).count();
        (
            count(pncad::topo::ShellRole::Outer),
            count(pncad::topo::ShellRole::Void),
        )
    };
    let (outers, voids) = roles(&back, "re-imported");
    assert_eq!(
        back.solids().count(),
        1,
        "{label}: re-imported as one solid"
    );
    assert_eq!(
        outers, 1,
        "{label}: the re-imported solid has one outer shell"
    );
    assert_eq!(
        voids,
        roles(exported, "exported").1,
        "{label}: the re-import keeps the exported body's cavities"
    );
    let measured = |body: &pncad::topo::AtRestBody<f64>, which: &str| {
        pncad::topo::mass_properties(body, tol, printed())
            .unwrap_or_else(|e| panic!("{label}: the {which} body measures: {e:?}"))
            .enclosure
    };
    let (built, read) = (
        measured(exported, "exported"),
        measured(&back, "re-imported"),
    );
    assert!(
        (read.volume - built.volume).abs()
            <= read.volume_pad + built.volume_pad + 1e-12 * built.volume.abs(),
        "{label}: re-imported volume {} ± {} against the exported {} ± {}",
        read.volume,
        read.volume_pad,
        built.volume,
        built.volume_pad
    );
    StepRoundTrip {
        voids,
        volume: read.volume,
    }
}

/// The mesh's own surface area: the sum over its triangles, written
/// here rather than read off the kernel.
///
/// `mesh::validate`'s helpers are the tour's mesh-side oracle and it
/// has no area door; more to the point, an area the CALLER sums over
/// the triangles it was handed is a property of the mesh, which is
/// exactly what a chordal slack has to be metered on.
fn mesh_area(mesh: &pncad::mesh::Mesh) -> f64 {
    let mut area = 0.0;
    for patch in &mesh.patches {
        for tri in &patch.triangles {
            let a = mesh.positions[tri[0] as usize];
            let b = mesh.positions[tri[1] as usize];
            let c = mesh.positions[tri[2] as usize];
            area += (b - a).cross(c - a).norm() * 0.5;
        }
    }
    area
}

/// **What the tour may spend on a measurement**: 2^16 readings of the
/// measured surface, which buys a one-span rational face the round the
/// kernel's own questions were calibrated on.
pub const BUDGET: Budget = Budget::readings(65536.0);

/// **The tour's stated precision**: every number it prints is read to
/// 1.024 µm of mean boundary displacement over the measured surface, a
/// fixed length whatever ε a run is at, within [`BUDGET`]. A row whose
/// own claim needs a finer width states that one.
pub fn printed<T: pncad::geom_core::Real>() -> Question<T> {
    Settle::Resolution(pncad::quantity::Length::from_meters(1.024e-6)).within(BUDGET)
}

/// **The body a scene body finishes as**, the one body the tour and
/// the budget sweep measure and mesh: finished with the contacts it
/// declares. Where an at-rest body does not finish with its census's
/// records, it is finished as its solids alone, as the measurement door
/// reads it, that refusal is narrated as its one 3′ line, and the flag
/// is set; any other refusal is fail-loud.
pub(crate) fn finished(sb: &SceneBody, tol: Tol) -> (AtRestBody<f64>, bool) {
    let label = &sb.name;
    let built = pncad::topo::Built::of(sb.body.clone());
    let built = match &sb.contacts {
        Some(contacts) => built.recording(contacts.clone()),
        None => built,
    };
    match pncad::topo::finish(built, tol) {
        Ok(finished) => (finished, false),
        Err(e) if sb.at_rest => {
            println!(
                "   [{label}] tier-3' at rest: the body does not finish with its records ({e}); \
                 finished as its solids alone"
            );
            (crate::booleans::at_rest(&sb.body, tol), true)
        }
        Err(e) => panic!("{label}: tier-3 validation failed: {e}"),
    }
}

fn run_body(
    sb: &SceneBody,
    delta: f64,
    outdir: &str,
    dumps: &mut Vec<uvdump::FaceDump>,
    tol: Tol,
) -> ManifestBody {
    let label = &sb.name;

    // Tiers 1 + 2 on every body.
    pncad::topo::validate(&sb.body)
        .unwrap_or_else(|e| panic!("{label}: tier-1 structural validation failed: {e:?}"));
    pncad::topo::validate_closed(&sb.body)
        .unwrap_or_else(|e| panic!("{label}: tier-2 closed-solid validation failed: {e:?}"));

    // Tier 3 / 3′, once: the body finishes ([`finished`]), and that
    // finished body is what the tour measures and meshes. A boolean
    // result's records are then held to 3′ (`validate_pseudomanifold`,
    // the census from the finish's kept verdict); everything else stands
    // on the plain geometric gate (on contact-free bodies the two
    // agree). The measurement continues the finish's own certificate
    // (`AtRestBody::measure`), so a body is measured by the gate it
    // passed and not a second time after it
    // (`work/perf/gate-then-measure-pays-two-quadratures.md`).
    //
    // The at-rest arm TOLERATES a 3′ refusal: the scene asserts the
    // verdict at the assembly door, so the tour narrates it and carries
    // on.
    let (finished, solids_alone) = finished(sb, tol);
    match &sb.contacts {
        // The refusal above is the at-rest verdict, narrated once.
        Some(_) if solids_alone => {}
        Some(contacts) if sb.at_rest => match finished.validate_pseudomanifold(contacts, tol) {
            Ok(()) => println!("   [{label}] tier-3' at rest: every declaration certified"),
            Err(e) => println!(
                "   [{label}] tier-3' at rest: {} finding(s), attributed at the assembly \
                 door (the scene asserts the verdict)",
                e.len()
            ),
        },
        Some(contacts) => finished
            .validate_pseudomanifold(contacts, tol)
            .unwrap_or_else(|e| {
                panic!("{label}: tier-3' (contact-record) validation failed: {e:?}")
            }),
        None => {}
    }
    let measured = finished
        .measure(printed())
        .unwrap_or_else(|refusal| panic!("{label}: mass properties failed: {refusal}"));

    let counts = euler_counts(&sb.body);
    let genus = counts
        .h()
        .unwrap_or_else(|refusal| panic!("{label}: {refusal}"));
    let EulerCounts { v, e, f, r, s } = counts;
    println!(
        "   [{label}] topology: {v} vertices, {e} edges, {f} faces, {r} rings, \
         {s} shell(s) -> genus {genus}; validation: {}",
        match (sb.contacts.is_some(), sb.at_rest) {
            (true, true) => "tiers 1-2 + 3' AT REST, against the census's at-rest records",
            (true, false) => "tiers 1-2 + 3' on the RESULT body with its declared contacts",
            (false, _) => "tiers 1-3 (structural, closed-solid census, geometric/+V)",
        }
    );

    // Tessellate the finished body, self-check the mesh, and compare
    // its signed volume against the exact one as an end-to-end sanity
    // ribbon.
    let mesh = pncad::mesh::tessellate(&finished, delta, tol).expect("tessellate");
    check_mesh(&mesh).unwrap_or_else(|e| panic!("{label}: check_mesh failed: {e:?}"));
    let v_mesh = signed_volume(&mesh);
    match measured.stop {
        // The number: volume, area and their pads. Curved-CUT faces
        // contribute certified quadrature enclosures, so `volume` is a
        // bracket midpoint with half-width `volume_pad` (0.0 on
        // closed-form bodies).
        pncad::topo::Stop::Met => {
            let props = &measured.enclosure;
            let rel = ((v_mesh - props.volume) / props.volume).abs();
            let certified = if props.volume_pad > 0.0 {
                format!(" (certified enclosure ± {:.1e})", props.volume_pad)
            } else {
                String::new()
            };
            println!(
                "   [{label}] exact: V = {:.6} m^3{certified}, A = {:.6} m^2; mesh (delta = \
                 {:.0e}): {} triangles, V_mesh = {v_mesh:.6} ({:.3}% off exact — chordal, \
                 inscribed)",
                props.volume,
                props.surface_area,
                delta,
                triangle_count(&mesh),
                rel * 100.0
            );
        }
        // The bracket, which has no number in it — so the row cannot
        // print a percentage off exact, and what it does instead is
        // ask whether the mesh's own volume falls inside the certified
        // bracket at all.
        //
        // WHAT IT IS WORTH, said plainly: a containment test against
        // an ENCLOSURE is monotone-wrong by nature — a wider bracket
        // is easier to pass, so a quadrature that gave up early makes
        // this row weaker rather than louder. It is the same
        // end-to-end sanity ribbon the row above prints and not a pin
        // on either side of it; the kernel's own certification is what
        // pins the bracket.
        //
        // THE SLACK is the mesh's chordal budget, metered on the
        // MESH's own area rather than the certificate's: `delta` is
        // how far a triangle may stand from the exact surface, so the
        // volume between the two is at most `delta` times the area
        // over which they differ, and the mesh's area is an exact
        // property of the mesh where the certificate's is the
        // unconverged midpoint of an area enclosure. The widening is
        // TWO-SIDED because the deviation is: a chord cuts inside the
        // surface across a convex feature and stands outside it across
        // a concave one, so a mesh volume may land on either side of
        // the exact one.
        pncad::topo::Stop::Floor | pncad::topo::Stop::Wall => {
            let enclosure = measured.enclosure.enclosure();
            let slack = delta * mesh_area(&mesh);
            assert!(
                v_mesh > enclosure.volume_lo - slack && v_mesh < enclosure.volume_hi + slack,
                "{label}: mesh signed volume {v_mesh} is outside the certified bracket \
                 [{}, {}] widened by the chordal slack {slack:e}",
                enclosure.volume_lo,
                enclosure.volume_hi
            );
            println!(
                "   [{label}] exact: V in [{:.6e}, {:.6e}] m^3, certified bracket \
                 (tier 3 certified the sign; the printed precision is under the width this \
                 body's quadrature stops at, so it has no volume NUMBER to print), \
                 A = {:.6} m^2; mesh (delta = {:.0e}): {} triangles, \
                 V_mesh = {v_mesh:.6e} (inside the bracket, chordal slack ±{slack:.1e})",
                enclosure.volume_lo,
                enclosure.volume_hi,
                enclosure.surface_area,
                delta,
                triangle_count(&mesh),
            );
        }
        pncad::topo::Stop::Settled(_) | pncad::topo::Stop::Band => {
            unreachable!("{label}: a resolution decides nothing: {:?}", measured.stop)
        }
    }

    // STL export — fail-loud on any refusal. The binary format's
    // 80-byte header is the one caller-visible identity it carries, so
    // it gets this body's name, exactly as the STEP export below sets
    // `product_name`.
    let stl_options = pncad::stl::BinaryOptions {
        header: pncad::stl::BinaryHeader::new(label.clone())
            .unwrap_or_else(|e| panic!("{label}: STL header refused: {e}")),
    };
    let stl_name = format!("{label}.stl");
    let stl_path = format!("{outdir}/{stl_name}");
    let bounds = pncad::mesh::read_bounds(&mesh)
        .unwrap_or_else(|e| panic!("{label}: the mesh is not written: {e}"));
    let mut stl_buf = Vec::new();
    pncad::stl::write_binary(&bounds, &stl_options, &mut stl_buf)
        .unwrap_or_else(|e| panic!("{label}: STL write failed: {e:?}"));
    std::fs::write(&stl_path, &stl_buf).expect("write stl");
    let stl = stl_name.clone();

    // The STEP lane (#88): AP214 export beside every STL. The writer's
    // analytic subset is the whole elementary-surface vocabulary
    // (plane/cylinder/cone/sphere/torus) with line/circle/ellipse/NURBS
    // carriers, all as EXACT native AP214 entities, and a solid with
    // cavities leaves as BREP_WITH_VOIDS, so any refusal fails the tour.
    // A body that came out of a document leaves through the document's
    // door, and the body writer, handed the same body, must write the
    // same file.
    let step = format!("{label}.step");
    let finished = pncad::topo::finish(pncad::topo::Built::of(sb.body.clone()), tol)
        .unwrap_or_else(|e| panic!("{label}: the STEP lane's at-rest gate refused: {e:?}"));
    let written = pncad::step_export::step_string(&finished, &step_options(label), tol)
        .unwrap_or_else(|e| panic!("{label}: STEP export failed: {e:?}"));
    let doc = match &sb.step {
        None => written,
        Some(document) => {
            if *document != written {
                let first = document
                    .lines()
                    .zip(written.lines())
                    .enumerate()
                    .find(|(_, (d, w))| d != w)
                    .map_or_else(
                        || "one file is the other's prefix".to_owned(),
                        |(n, (d, w))| format!("line {}: door `{d}`, writer `{w}`", n + 1),
                    );
                panic!(
                    "{label}: the document's STEP door and the body writer write different \
                     files for the same body ({} and {} bytes; {first})",
                    document.len(),
                    written.len()
                );
            }
            document.clone()
        }
    };
    std::fs::write(format!("{outdir}/{step}"), doc).expect("write step");
    println!("   [{label}] exported {stl} + {step}");

    // The UV lane (`demos/render-uv.sh`): every face's chart domain as
    // its own SVG. Runs beside the exports rather than in a separate
    // pass because the pcurve caches are a property of THIS body — a
    // reader that re-imported the STEP would be looking at re-minted
    // ones, which is a different question.
    let faces = uvdump::emit(label, &sb.body, outdir, tol);
    let refused = faces.iter().filter(|f| f.note.is_some()).count();
    println!(
        "   [{label}] uv: {} face chart(s) dumped to uv/{}",
        faces.len(),
        if refused > 0 {
            format!(" ({refused} could not be walked — drawn as labeled failure cells)")
        } else {
            String::new()
        }
    );
    dumps.extend(faces);

    ManifestBody {
        stl,
        step,
        color: sb.color,
        transparency: sb.transparency,
    }
}

/// Runs one stop and appends its scene entry to the manifest.
///
/// Every stop contributes a scene: [`run_body`] fails the tour rather
/// than dropping a body, so there is no bodiless scene to suppress and
/// no "this stop is entirely behind a frontier" state to report. A
/// stop that genuinely could not be drawn would have to say so where
/// it is built — see the STEP arm in `run_body`.
fn run_stop(
    stop: &TourStop,
    outdir: &str,
    manifest: &mut String,
    dumps: &mut Vec<uvdump::FaceDump>,
    tol: Tol,
) {
    println!("\n== {} ==", stop.name);
    println!("   {}", stop.story);
    println!("   built by: {}", stop.ops);
    if let Some(note) = &stop.note {
        println!("   note: {note}");
    }
    let bodies: Vec<ManifestBody> = stop
        .bodies
        .iter()
        .map(|sb| run_body(sb, sb.delta(stop.delta), outdir, dumps, tol))
        .collect();
    manifest.push_str(&scene_json(stop, &bodies));
}

/// One scene's manifest entry (hand-rolled JSON — fixed schema, no
/// string content beyond file stems and captions we control).
fn scene_json(stop: &TourStop, bodies: &[ManifestBody]) -> String {
    let caption = if stop.caption.is_empty() {
        stop.name.to_string()
    } else {
        stop.caption.clone()
    };
    // The wild-corpus generator writes this same field set, scene
    // keys and body keys alike, INDEPENDENTLY. The agreement is
    // deliberate and unenforced: no shared type, no crate edge, and
    // nothing compares the two emitters — two fields do not pay for
    // that. What holds it together is that one reader
    // (`demos/manifest.py`) walks both manifests and reads every key
    // rather than defaulting any, so a drift on either side fails the
    // first render loudly instead of drawing something plausible.
    let body_entries: Vec<String> = bodies
        .iter()
        .map(|b| {
            format!(
                "{{\"stl\": \"{}\", \"step\": \"{}\", \"color\": [{}, {}, {}], \
                 \"transparency\": {}}}",
                b.stl, b.step, b.color[0], b.color[1], b.color[2], b.transparency
            )
        })
        .collect();
    format!(
        "  {{\"name\": \"{}\", \"caption\": \"{}\", \"montage\": {}, \"view\": \
         {{\"elev\": {}, \"azim\": {}, \"up\": \"{}\"}}, \"bodies\": [{}]}}",
        stop.name,
        caption.replace('"', "'"),
        stop.montage,
        stop.view.elev,
        stop.view.azim,
        stop.view.up,
        body_entries.join(", ")
    )
}
