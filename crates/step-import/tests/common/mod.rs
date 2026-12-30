//! Shared helpers for the acceptance suites: fixture loading, sidecar
//! parsing (both the OCC-side `EXPECT_*` and kernel-side `KERNEL_*`
//! field families), and censuses.
//!
//! **Comparison discipline (M7-1 spec §2 row 3):** every comparison in
//! these suites is counts, certified scalars, or structural
//! invariants. Nothing here pairs arena order against the writer's
//! walk order — the known trap (`memories/step-curved-subset.md`): the
//! two coincide on simple extrusions and diverge on boolean results.
#![allow(dead_code)] // loaded once per consumer; each uses a subset
#![allow(unreachable_pub)] // why: root Cargo.toml, the `unreachable_pub` stanza
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

pub mod step_text;

use std::path::PathBuf;

use geom_core::Tol;
use topo::{AtRestBody, Body};

/// `body` finished through the at-rest gate: what the export door
/// takes. An imported body passed the gate already; the export door's
/// type asks for the verdict, so it is taken again here.
pub fn at_rest(body: &Body<f64>) -> AtRestBody<f64> {
    topo::test_support::finished("the exported body", body.clone(), Tol::witness())
}

/// The committed solid corpus, in `fixture_corpus()` file order.
/// `loft_prism` joined at M7-3 (14 → 15): the first NURBS-walled
/// fixture, whose row-1 exclusion reason — the
/// `B_SPLINE_SURFACE_WITH_KNOTS` vocabulary refusal — that unit
/// retired (the S9 flip recorded in `review_k3_probe.rs`).
///
/// `nonuniform_loft` and `swept_elbow` joined at the #210 corpus fold
/// (15 → 17): the exportable class #207's skin-fit fix opened — a loft
/// whose sections are NON-uniformly spaced, and the tree's first
/// curved-path `sweep_body`. Both are non-rational NURBS-walled, so
/// they put M7-3's surface arm, its IsoCurve seam rung and its rim
/// pcurve re-mint on bodies the writer could not produce until #210.
///
/// `voided` is the first hollow body: one `BREP_WITH_VOIDS`.
pub const SOLID_FIXTURES: &[&str] = &[
    "cube",
    "die",
    "kiss_assembly",
    "cut_cylinder",
    "boss_union",
    "notched",
    "washer",
    "ball",
    "cone",
    "donut",
    "lily_lantern",
    "filleted_die",
    "die_pips",
    "composed_die",
    "loft_prism",
    "nonuniform_loft",
    "swept_elbow",
    "voided",
];

/// The lofts whose files state a flat wall as a spline surface, as a
/// foreign file may and as this kernel's export did while a loft stored
/// one: what the import promotes to a plane. The export's own corpus
/// states each such wall as a plane.
pub const SPLINE_PLANE_WALLS: [&str; 3] = [
    "spline-plane-walls/loft_prism",
    "spline-plane-walls/nonuniform_loft",
    "spline-plane-walls/swept_elbow",
];

/// A fixture file's text: the export's corpus, or this crate's own for a
/// name of [`SPLINE_PLANE_WALLS`].
pub fn fixture(name: &str, ext: &str) -> String {
    if SPLINE_PLANE_WALLS.contains(&name) {
        let path = format!("{}/tests/fixtures/{name}.{ext}", env!("CARGO_MANIFEST_DIR"));
        return std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("reading {path}: {e}"));
    }
    let path: PathBuf = [
        env!("CARGO_MANIFEST_DIR"),
        "..",
        "step-export",
        "tests",
        "fixtures",
        &format!("{name}.{ext}"),
    ]
    .iter()
    .collect();
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("reading {path:?}: {e}"))
}

/// A parsed `.expect` sidecar.
///
/// Two censuses live in one sidecar: `EXPECT_*` records what
/// FreeCAD/OCC *reports after importing* the exported file (degenerate
/// pole edges added, periodic carriers seam-split — normalisations
/// that are exactly the healing D7 forbids, so the kernel keeps its
/// own census), and `KERNEL_*` records the NATIVE body's census plus
/// its certified volume at FULL precision (the literal is the export
/// writer's round-tripping float printer's output). The `KERNEL_*`
/// fields cannot rot: step-export's `tests/kernel_sidecars.rs`
/// staleness row asserts them against the live kernel every run.
#[derive(Clone, Debug)]
pub struct Expect {
    pub solids: usize,
    pub shells: usize,
    pub faces: usize,
    pub edges: usize,
    pub vertices: usize,
    pub volume_mm3: f64,
    pub kernel_solids: usize,
    pub kernel_shells: usize,
    pub kernel_faces: usize,
    pub kernel_edges: usize,
    pub kernel_vertices: usize,
    /// Parses back to the exact bits of (native certified volume ×
    /// 1e9) — the printer's round-trip guarantee. For quadrature
    /// bodies this is the enclosure MIDPOINT at the corpus's declared
    /// uncertainty ε = 1e-9 (the enclosure is a function of ambient
    /// ε); the bracket is `± kernel_volume_pad_mm3`.
    pub kernel_volume_mm3: f64,
    /// The certified half-width of the native volume enclosure at
    /// ε = 1e-9, in mm³ — `0.0` for closed-form-only bodies.
    pub kernel_volume_pad_mm3: f64,
}

/// Parses a `.expect` sidecar's `KEY=value` lines.
pub fn expect_sidecar(name: &str) -> Expect {
    let text = fixture(name, "expect");
    let get = |key: &str| -> String {
        text.lines()
            .find_map(|l| l.strip_prefix(&format!("{key}=")).map(str::to_owned))
            .unwrap_or_else(|| panic!("{name}.expect: missing {key}= line"))
    };
    Expect {
        solids: get("EXPECT_SOLIDS").parse().unwrap(),
        shells: get("EXPECT_SHELLS").parse().unwrap(),
        faces: get("EXPECT_FACES").parse().unwrap(),
        edges: get("EXPECT_EDGES").parse().unwrap(),
        vertices: get("EXPECT_VERTICES").parse().unwrap(),
        volume_mm3: get("EXPECT_VOLUME_MM3").parse().unwrap(),
        kernel_solids: get("KERNEL_SOLIDS").parse().unwrap(),
        kernel_shells: get("KERNEL_SHELLS").parse().unwrap(),
        kernel_faces: get("KERNEL_FACES").parse().unwrap(),
        kernel_edges: get("KERNEL_EDGES").parse().unwrap(),
        kernel_vertices: get("KERNEL_VERTICES").parse().unwrap(),
        kernel_volume_mm3: get("KERNEL_VOLUME_MM3").parse().unwrap(),
        kernel_volume_pad_mm3: get("KERNEL_VOLUME_PAD_MM3").parse().unwrap(),
    }
}

/// The body's `(solids, shells, faces, edges, vertices)` — order-free
/// arena lengths, the five a STEP file states.
///
/// **Named for the quantity, not for "the census".** `step-export`'s
/// suites carry a three-component census of the same body and neither
/// is the other's tuple; one name over two field sets is the drift
/// `topo-arena-census-duplicate-spellings` is about. Both read the
/// kernel's ONE producer of arena lengths rather than re-walking the
/// arenas, so a transposition here is a transposition of named fields.
pub fn arena_census(body: &Body<f64>) -> (usize, usize, usize, usize, usize) {
    let c = topo::test_support::arena_counts(body);
    (c.solids, c.shells, c.faces, c.edges, c.vertices)
}

/// **The options an own-corpus fixture imports under.** No fixture
/// needs anything of its own: `kiss_assembly`'s corner kiss at
/// (1, 1, 1), the corpus's only touching assembly, is recorded by the
/// shared tier-3′ gate as a contact between its two instances
/// (`topo::record_at_rest`).
pub fn own_import_options() -> step_import::ImportOptions {
    step_import::ImportOptions::default()
}

/// `body` written to STEP and read back. `None` at a coarse ε where the
/// import cannot tell an edge's end from a step of its section's march, or
/// how a short edge's section runs beside its end
/// (`work/importgate/an-edges-section-is-cut-at-the-edges-own-end-and-refuses-at-some-bands.md`).
pub fn read_back(label: &str, body: &AtRestBody<f64>) -> Option<AtRestBody<f64>> {
    let tol = Tol::witness();
    let text = step_export::step_string(body, &step_export::StepOptions::default(), tol)
        .unwrap_or_else(|e| panic!("{label}: it exports, got {e:?}"));
    match step_import::import_step(&text, &own_import_options(), tol) {
        Ok(step_import::StepImport::Solid { body, .. }) => Some(body),
        Ok(other) => panic!("{label}: no solid, {other:?}"),
        Err(e) => {
            let said = e.render();
            let undecided = [
                "has gone past the edge's own end is undecided",
                "how the edge's two surfaces meet is undecided",
            ];
            let undecided = undecided.iter().any(|words| said.contains(words));
            assert!(
                undecided && tol.eps() > 1e-7,
                "{label}: it reads back, got {said}"
            );
            test_utils::vacuity::stood_down(label, "its import at a coarse ε");
            None
        }
    }
}

/// Imports a fixture's committed `.step`, panicking on refusal (the
/// suites' entry point for files that must import).
pub fn import_fixture(name: &str) -> step_import::StepImport {
    let text = fixture(name, "step");
    step_import::import_step(&text, &own_import_options(), Tol::witness())
        .unwrap_or_else(|e| panic!("importing {name}: {e_at}", e_at = e.render()))
}

/// A committed half-cap fixture's text — issue 723's π-rad witness,
/// one solid stated at four coordinate precisions under
/// `tests/fixtures/halfcap/`. `name` carries its extension.
pub fn halfcap_fixture(name: &str) -> String {
    let path = format!(
        "{}/tests/fixtures/halfcap/{name}",
        env!("CARGO_MANIFEST_DIR")
    );
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("reading {path}: {e}"))
}

/// `halfcap_nosplit.step`'s solid as the file states it: its meridian
/// arc ONE edge through the pole. Import makes the pole a vertex
/// (`chart_singularity_vertex.rs`), so the arc ships as two edges
/// meeting there; the vertex is killed here by hand and the arc
/// re-described across it, reaching the stated state as construction
/// state for the rows that read the pole-crossing arc itself.
pub fn halfcap_with_its_arc_through_the_pole(tol: Tol) -> Body<f64> {
    use topo::construction::Construct;
    let Ok(step_import::StepImport::Solid { body, .. }) = step_import::import_step(
        halfcap_fixture("halfcap_nosplit.step"),
        &step_import::ImportOptions::default(),
        tol,
    ) else {
        panic!(
            "halfcap_nosplit must import as a solid at eps {:e}",
            tol.eps()
        );
    };
    let mut body = body.into_body();
    let (centre, axis, radius) = body
        .faces()
        .find_map(|(fk, _)| match body.face_surface(fk) {
            Ok(geom::Surface::Sphere { frame, radius, .. }) => {
                let (center, axis) = (frame.origin(), frame.axis());
                Some((center, axis, *radius))
            }
            _ => None,
        })
        .expect("a sphere face");
    let pole = body
        .vertex_points()
        .find(|(_, p)| (*p - (centre + axis * radius.get())).norm() < 1e-12)
        .map(|(v, _)| v)
        .expect("the pole vertex import mints");
    // The two meridian halves meeting at the pole, as (edge, carrier,
    // interval, the half-edge leaving the far end toward the pole).
    let halves: Vec<_> = body
        .edges()
        .filter_map(|(e, d)| {
            let c = body.get_curve_geom(d.curve)?.certified()?;
            let (plus, minus) = (d.he_plus, d.he_minus);
            let (start, end) = body.edge_vertices(e)?;
            let toward = if end == pole {
                plus
            } else if start == pole {
                minus
            } else {
                return None;
            };
            Some((e, c.carrier().clone(), c.params(), end == pole, toward))
        })
        .collect();
    let [first, second] = halves.as_slice() else {
        panic!("two meridian halves at the pole: {}", halves.len());
    };
    // `ending` runs into the pole, `leaving` out of it, on one carrier.
    let (ending, leaving) = if first.3 {
        (first, second)
    } else {
        (second, first)
    };
    let tau = core::f64::consts::TAU;
    let shift = ((ending.2.1 - leaving.2.0) / tau).round() * tau;
    let whole = geom_brep::EdgeCurveSpec::arc_of_circle(
        geom_brep::StatedCurve::new(ending.1.clone()),
        ending.2.0,
        leaving.2.1 + shift,
    )
    .expect("a circle arc");
    body.kev_describing(leaving.4, &[(ending.0, whole)], tol)
        .expect("the pole vertex is killed and the arc runs across it");
    body
}

/// The imported solid body, panicking on a wireframe disposition.
pub fn import_body(name: &str) -> (Body<f64>, f64) {
    match import_fixture(name) {
        step_import::StepImport::Solid { body, eps_in, .. } => (body.into_body(), eps_in),
        step_import::StepImport::Wireframe { .. } => {
            panic!("{name} imported as a wireframe, expected a solid")
        }
    }
}

/// The committed FreeCAD 1.1.2 corpus (M7-2), in generator order.
pub const FREECAD_FIXTURES: [&str; 13] = [
    "box",
    "cylinder",
    "cone_trunc",
    "cone_apex",
    "sphere",
    "torus",
    "box_hole",
    "fuse_boxes",
    "box_fillet_edge",
    "box_fillet_corner",
    "compound_two",
    "box_importexport",
    "twobody_importexport",
];

/// A committed FreeCAD fixture's text.
pub fn freecad_fixture(name: &str) -> String {
    let path: PathBuf = [
        env!("CARGO_MANIFEST_DIR"),
        "tests",
        "fixtures",
        "freecad",
        &format!("{name}.step"),
    ]
    .iter()
    .collect();
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("reading {path:?}: {e}"))
}

/// **The arc section**: a square of half-width `s` with a
/// quarter-circle bulge on the `+x` side — the arc-bearing profile
/// whose lofted wall is RATIONAL (weights `1, cos 45°, 1` over one 90°
/// sub-arc: its sweep `4·atan(tan(π/8))` rounds just past π/2, which
/// the sub-arc rule's η keeps at one; C6), and so the cheapest profile
/// these suites have that puts an imported body's enclosure on the
/// QUADRATURE lane rather than on a closed form.
///
/// One copy for this crate's suites. `sweep`'s own copy lives in
/// `crates/sweep/tests/common/`; the two are not folded together
/// because cross-crate constant deduplication is LIB-U6's territory
/// and that module's routing rule says so out loud.
pub fn arc_section(s: f64) -> sweep::Section {
    use profile::test_support::bulge_loop;
    let v = |x: f64, y: f64, bulge: f64| (geom_core::Point2::new(x, y), bulge);
    vec![bulge_loop(vec![
        v(-s, -s, 0.0),
        // tan(π/8): a quarter-circle bulge-out.
        v(s, -s, 0.4142135623730951),
        v(s, s, 0.0),
        v(-s, s, 0.0),
    ])]
}

/// Loft placements: the given heights, each scaled by `s`, as pure
/// `+z` translations.
pub fn stacked(z: &[f64], s: f64) -> Vec<profile::SketchPlane<f64>> {
    z.iter()
        .map(|h| profile::SketchPlane::xy_at(geom_core::Point3::new(0.0, 0.0, h * s)))
        .collect()
}

/// **The structure normalizations of an import's ledger**: every entry but
/// the build's moves (`VertexBuilt`, `CarrierBuilt`), which the build
/// records for any move of a vertex or carrier off what the file printed,
/// rounding included, and which change no face, edge or vertex.
pub fn structural(
    normalizations: Vec<step_import::StructureNormalization>,
) -> Vec<step_import::StructureNormalization> {
    normalizations
        .into_iter()
        .filter(|n| {
            !matches!(
                n.kind,
                step_import::NormalizationKind::VertexBuilt { .. }
                    | step_import::NormalizationKind::CarrierBuilt { .. }
            )
        })
        .collect()
}

/// Each surface key of `body` worn by more than one face: its wearers,
/// each with its sense, in key order.
pub fn shared_surfaces(body: &Body<f64>) -> Vec<Vec<(topo::FaceKey, bool)>> {
    let mut by: std::collections::BTreeMap<_, Vec<(topo::FaceKey, bool)>> =
        std::collections::BTreeMap::new();
    for (k, f) in body.faces() {
        by.entry(f.surface)
            .or_default()
            .push((k, f.sense.same_sense()));
    }
    by.into_values().filter(|w| w.len() > 1).collect()
}

/// Each face of `body` named by its corners: its vertices' points,
/// rounded to the micrometre, sorted. A name a round trip through a
/// file keeps.
pub fn corner_names(body: &Body<f64>) -> std::collections::BTreeMap<topo::FaceKey, Vec<[i64; 3]>> {
    let mut out: std::collections::BTreeMap<topo::FaceKey, Vec<[i64; 3]>> =
        std::collections::BTreeMap::new();
    for (v, p) in body.vertex_points() {
        for f in body.faces_of_vertex(v).unwrap_or_default() {
            out.entry(f).or_default().push(micrometres([p.x, p.y, p.z]));
        }
    }
    for corners in out.values_mut() {
        corners.sort_unstable();
        corners.dedup();
    }
    out
}

/// A point rounded to the micrometre.
pub fn micrometres(p: [f64; 3]) -> [i64; 3] {
    p.map(|c| (c * 1e6).round() as i64)
}

/// **Every chart singularity a body reaches is a vertex of it, in one of
/// the two forms the kernel admits**: the tip of ONE wrap edge, which a
/// single face walks out and back (one half-edge leaves the vertex), or
/// the meeting of two edges each with a face of its own on either side.
/// Panics, naming `name`, on anything else: a doubled tip, a third edge.
pub fn assert_singular_points_are_vertices(name: &str, b: &Body<f64>) {
    let points: Vec<_> = b.vertex_points().collect();
    let wraps = |edge: topo::EdgeKey| {
        let e = b.get_edge(edge).unwrap();
        b.face_of_half_edge(e.he_plus) == b.face_of_half_edge(e.he_minus)
    };
    for (fk, _) in b.faces() {
        let singular: Vec<geom_core::Point3<f64>> = match *b.face_surface(fk).unwrap() {
            geom::Surface::Sphere { frame, radius } => {
                let (center, axis) = (frame.origin(), frame.axis());
                vec![center + axis * radius.get(), center - axis * radius.get()]
            }
            geom::Surface::Cone(cone) => vec![cone.apex()],
            _ => continue,
        };
        for s in singular {
            let Some((v, _)) = points.iter().find(|(_, p)| (*p - s).norm() <= 1e-9) else {
                continue;
            };
            let leaving: Vec<topo::EdgeKey> = b
                .edges()
                .flat_map(|(_, e)| [e.he_plus, e.he_minus])
                .filter_map(|h| {
                    let he = b.get_half_edge(h).unwrap();
                    (he.start == *v).then_some(he.edge)
                })
                .collect();
            match leaving.as_slice() {
                [e] => assert!(
                    wraps(*e),
                    "{name}: one edge ends at {s:?}, and it is not a wrap edge"
                ),
                [a, b_] => assert!(
                    !wraps(*a) && !wraps(*b_),
                    "{name}: a wrap edge ends at {s:?} beside another edge"
                ),
                _ => panic!("{name}: {} edges end at {s:?}", leaving.len()),
            }
        }
    }
}
