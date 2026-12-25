//! **M7-4 acceptance: the wild corpus.** STEP files nobody on this
//! project authored — real translator output from four license-
//! verified veins, kept verbatim under `tests/fixtures/wild/` with a
//! provenance comment each (see the crate's `NOTICE`).
//!
//! What makes these rows different from the M7-1 (own-corpus) and
//! M7-2 (FreeCAD) suites is the absence of a ground truth we control.
//! There is no generator whose closed form we can differentiate
//! against, and no writer whose bits we can compare to: a wild file's
//! only independent description is what an independent implementation
//! makes of it. So every census and volume here is stated against a
//! **FreeCAD 1.1.2 oracle run on the unmodified upstream file**,
//! recorded in each fixture's `.expect` sidecar with the run cited,
//! and the comparison is honest about what it is — agreement between
//! two readers, not a proof.
//!
//! Where the two disagree by construction, the sidecar says so: Open
//! CASCADE splits a periodic carrier at its seam on import and counts
//! the seam edge and its vertices, and the kernel does not (D7 —
//! adopt what the file states, do not heal it); conversely the
//! kernel's band re-mint seams a SEAMLESS periodic band at the
//! surface's own u_ref azimuth (a reported `StructureNormalization`,
//! never silent), which can count MORE than OCC's healing where OCC
//! re-charts a seam onto an existing rim vertex instead. Those
//! fixtures carry `KERNEL_EDGES` / `KERNEL_VERTICES` lines beside
//! the oracle's.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::common;

use std::path::PathBuf;

use common::arena_census;
use geom_core::Tol;
use step_import::{ImportOptions, StepImport, StepImportError, import_step};

/// The imports-class corpus: files that import to a first-class,
/// tier-valid body, each with an oracle-derived `.expect` sidecar, read at
/// [`options`]'s ε_in.
pub(crate) const WILD_IMPORTS: [(&str, Settles); 14] = [
    ("adafruit/328_2500mAh_battery.step", AtTheSecondTrip),
    ("adafruit/1982_MPR121.step", AtTheSecondTrip),
    ("adafruit/805_slide_switch.step", AtTheSecondTrip),
    ("adafruit/931_OLED_128x32_I2C.step", AtTheSecondTrip),
    ("adafruit/64_Halfsize_Breadboard.step", AtTheSecondTrip),
    ("stepcode/sg1-c5-214.stp", AtTheSecondTrip),
    // Edges on a marched cylinder × sphere loop, one of them across the
    // loop's start. Two of its corners are roots on marched loops, each
    // searched for from the digits the file prints, and the second trip
    // moves them by 1.2e-12 m.
    ("stepcode/TAIL_TURBINE.stp", AtTheThirdTrip),
    // The two band-class fixtures, refusal-class until M7-5's seam
    // re-mint (`the_band_re_mint_reports_its_normalizations`).
    ("nist/nist_ftc_11_asme1_rb.stp", AtTheSecondTrip),
    ("occ-oss/cq_red_cube_blue_cylinder.step", AtTheSecondTrip),
    // Open CASCADE's `SURFACE_CURVE` and `SEAM_CURVE` edges, read as the
    // 3-D curves they state.
    ("occ-oss/b123d_nema17_bracket.step", AtTheSecondTrip),
    // Siemens NX, by ST-Developer.
    ("openbot/Name_Back.step", AtTheSecondTrip),
    // Zoo's writer: a cylinder in an AP242 file.
    (
        "zoo/helix_defaults_negative_extrude_output.step",
        AtTheSecondTrip,
    ),
    // Five solids placed as an assembly, AP242.
    ("partcad/Arm.step", AtTheSecondTrip),
    // A seamless band with two holes through it, their edges marched
    // and their samples taken afresh at every trip
    // (`a-marched-hole-edges-samples-move-within-the-band-at-every-round-trip`).
    (CUSTOM_SHAFT, WithinTheBand),
];

const CUSTOM_SHAFT: &str = "odri/motor_antigravity_4004_custom_shaft.step";

/// **The ε_in (metres) that the custom shaft is read at**: the one its
/// refusal at its own names. It declares 1e-8 m and prints its holes' edges
/// up to 1.6e-7 m off their cylinders between the ends and the middle, where
/// they lie on them (`a_file_less_exact_than_it_declares_names_the_uncertainty_that_reads_it`).
const CUSTOM_SHAFT_EPS_IN: f64 = 2e-7;

/// How `name` is imported: at the ε_in it declares, but for the one file
/// that states itself less exactly than that.
fn options(name: &str) -> ImportOptions {
    ImportOptions {
        eps_in: (name == CUSTOM_SHAFT).then_some(CUSTOM_SHAFT_EPS_IN),
    }
}

/// What a second round trip of a file's export through this project's own
/// writer and reader does to it.
#[derive(Clone, Copy)]
pub(crate) enum Settles {
    /// It is byte-identical to the first's.
    AtTheSecondTrip,
    /// The third is byte-identical to the second's, and not the second to
    /// the first's.
    AtTheThirdTrip,
    /// It never does: every trip moves its points, each within ε of the
    /// last and all within ε of the first body's.
    WithinTheBand,
}
use Settles::{AtTheSecondTrip, AtTheThirdTrip, WithinTheBand};

/// The class a refusal's message must name.
#[derive(Clone, Copy)]
enum Class {
    /// This text, at every ε it is pinned at.
    Says(&'static str),
    /// The one its `tier_gate` pin at the run's ε names
    /// ([`crate::tier_gate::refusal_at_run_eps`]).
    ByEps,
}
use Class::{ByEps, Says};

/// The refusal corpus: files whose typed refusal is itself the
/// contract being pinned. Each entry is the fixture and the substring
/// its message must carry — the class, not the prose.
const WILD_REFUSALS: [(&str, Class); 12] = [
    // **Two refusals retired under this row, and it is still a
    // refusal.** The M7-4 Leg D instancing gate went in M8 (all seven
    // occurrences materialize under their own frames); the D7 ladder's
    // edge #685 went in #327 — its carrier is a rational quadratic
    // that IS a circle (deg 2, 7 points, weights `1, ½, …`, the 3×120°
    // form, r = 5 mm), stage-1 curve recognition certifies it against
    // an EXACT ring-composite bound and promotes it to `Curve3::Circle`,
    // and the build's arc-rim path (the `step_rim_on_wall` check +
    // `RevolvedPoint` at the full period) carries it. Every edge of
    // every instance now adopts and every pcurve mints and certifies.
    //
    // **The fragment carries the refusing door by name**, not a
    // preamble a different regression would also match. Still the
    // class and not the prose — no residual widths, no keys.
    //
    // **This fragment is checked elsewhere.** dm1 stays in the table —
    // the obligation sweep and the dialect pin read the whole corpus —
    // but `wild_refusals_are_typed_and_name_their_class` skips it (see
    // that row's `continue`): importing dm1 costs ~30× the other three
    // refusal fixtures together, and the disposition is asserted by
    // `tier_gate.rs`'s three ε_in cells and structurally by
    // `r1_dm1_probe`.
    //
    // The fragment is the assembled body's at-rest gate's: every
    // component adopts and mints its pcurves (the l-bracket wall `#382`,
    // split at its C⁰ knots, holds its arc rims on rows stated at end
    // weights 1 and 2), and the bolts and nuts sit on the bracket, so
    // two instances share vertex positions the gate finds unrecorded.
    ("stepcode/dm1-id-214.stp", Says("is an unrecorded contact")),
    // Its cylinder #5130 bites parallel planes #5116 and #5144 by 56.8 µm, in
    // the band of the file's ε_in ≈ 34 µm: whether it is tangent is the
    // file's ambiguity, refused at the snap at every ε.
    (
        "nist/nist_ftc_09_asme1_rd.stp",
        Says("(step_import::Reading::SnapRelation) lies in the band"),
    ),
    // `a-shape-aspects-own-representation-refuses-the-solids`.
    (
        "stepcode/io1-cm-214.stp",
        Says("(ADVANCED_FACE) is outside the imported subset"),
    ),
    // Each file below refuses for one cause its tracker row owns.
    // `an-imported-tangency-with-no-closed-form-locus-refuses`.
    (
        "openbot/glue_connector_bottom.step",
        Says("a tangency of its plane and its cone with no closed-form locus"),
    ),
    // `degenerate-toroidal-surface-imports-as-a-spindle-sheet`.
    (
        "openbot/glue_connector_top_A.step",
        Says("(DEGENERATE_TOROIDAL_SURFACE) is outside the imported subset"),
    ),
    // `an-edge-shorter-than-the-files-band-is-built-at-one-point-and-refuses-as-running-backward`; at a coarse ε
    // the march of a section edge stops short of it
    // (`an-edges-section-is-cut-at-the-edges-own-end-and-refuses-at-some-bands`).
    ("low_cost_robot/gripper_trigger.step", ByEps),
    // `an-untyped-uncertainty-value-refuses`.
    (
        "zoo/cube.step",
        Says("expected UNCERTAINTY_MEASURE_WITH_UNIT(LENGTH_MEASURE(value)"),
    ),
    // `an-assembly-that-places-an-empty-component-refuses`.
    (
        "cad_to_dagmc/extrude_rectangle.stp",
        Says("an assembly placement no component's placement chain reaches"),
    ),
    // `dm1s-touching-instances-refuse-at-the-aggregate-gate-unrecorded`.
    (
        "foxtrot/abstract_pca.step",
        Says("is an unrecorded contact"),
    ),
    // `three-assemblies-refuse-past-their-uncertainties`: Creo assemblies
    // whose parts declare different uncertainties, each read at its own. In
    // one part of each, ten times that reaches a real feature.
    (
        "framework/13_5_hinge_l_assy.stp",
        Says("a circle's radius, which must be positive"),
    ),
    (
        "framework/ExpansionCard_SelfTapping.stp",
        Says("(step_import::Reading::SnapRelation) lies in the band"),
    ),
    // `a-surface-of-linear-extrusion-is-refused-at-import`.
    (
        "framework/FRAMEWORK_DESKTOP_BLANK_TILE.stp",
        Says("(SURFACE_OF_LINEAR_EXTRUSION) is outside the imported subset"),
    ),
];

/// Whether the wild fixture `name` refuses at the run's ε, by its
/// `tier_gate` pin ([`crate::tier_gate::refuses_at_run_eps`]).
pub(crate) fn refuses_at_this_eps(name: &str) -> Option<bool> {
    crate::tier_gate::refuses_at_run_eps(&format!("tests/fixtures/wild/{name}"))
}

/// A wild fixture's text (bytes as committed — CRLF line endings and
/// column-72 string folds included, which is the point).
pub(crate) fn wild(name: &str) -> String {
    let path: PathBuf = [
        env!("CARGO_MANIFEST_DIR"),
        "tests",
        "fixtures",
        "wild",
        name,
    ]
    .iter()
    .collect();
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("reading {path:?}: {e}"))
}

/// A fixture's oracle sidecar, as `KEY=value` lines.
struct Oracle {
    census: (usize, usize, usize, usize, usize),
    volume_mm3: f64,
    /// How far the two readers' volumes may stand apart beyond rounding,
    /// `VOLUME_MOVE_MM3` where the sidecar states and explains one.
    volume_move_mm3: f64,
}

fn oracle(name: &str) -> Oracle {
    let text = wild(&format!("{name}.expect"));
    let get = |key: &str| -> String {
        text.lines()
            .find_map(|l| l.strip_prefix(&format!("{key}=")).map(str::to_owned))
            .unwrap_or_else(|| panic!("{name}.expect: no {key} line"))
    };
    let num = |key: &str| get(key).parse::<usize>().unwrap();
    // A `KERNEL_*` line, where present, is what a faithful import must
    // produce; the oracle's own count is what OCC reports after
    // splitting periodic carriers at their seams.
    let kernel = |key: &str, fallback: &str| {
        text.lines()
            .find_map(|l| l.strip_prefix(&format!("{key}=")))
            .map_or_else(|| num(fallback), |v| v.parse().unwrap())
    };
    Oracle {
        census: (
            num("ORACLE_SOLIDS"),
            num("ORACLE_SHELLS"),
            num("ORACLE_FACES"),
            kernel("KERNEL_EDGES", "ORACLE_EDGES"),
            kernel("KERNEL_VERTICES", "ORACLE_VERTICES"),
        ),
        volume_mm3: get("ORACLE_VOLUME_MM3").parse().unwrap(),
        volume_move_mm3: text
            .lines()
            .find_map(|l| l.strip_prefix("VOLUME_MOVE_MM3="))
            .map_or(0.0, |v| v.parse().unwrap()),
    }
}

fn solid(name: &str) -> (topo::Body<f64>, f64) {
    match import_step(wild(name), &options(name), Tol::witness()) {
        Ok(StepImport::Solid { body, eps_in, .. }) => (body.into_body(), eps_in),
        Ok(StepImport::Wireframe { .. }) => panic!("{name}: a solid was expected"),
        Err(e) => panic!("{name}: {e_at}", e_at = e.render()),
    }
}

// ---- The scale window --------------------------------------------

/// The ambient-ε window in which this corpus can CERTIFY, measured
/// end to end on the committed files. The table below was measured
/// with `nist_ftc_09` among the imports-class fixtures; it now refuses
/// at every ε, on a tangency its file's band leaves undecided
/// ([`WILD_REFUSALS`]).
///
/// The wild corpus is bounded on both sides, and each bound is a fact
/// about the files rather than about the kernel (re-measured
/// 2026-08-07 at the M7-5 band flip, 9 imports-class fixtures):
///
/// | ambient ε | outcome over the 9 imports-class fixtures |
/// |---|---|
/// | 1e-12 | 8 certify; `nist_ftc_09` refuses at the D7 adoption ladder |
/// | 1e-11 | 8 certify; the same one refuses |
/// | 1e-10 | 8 certify; `nist_ftc_09` refuses at the pcurve loop unwrap |
/// | 1e-9 (default) … 1e-8 | all 9 import, all three tiers green |
/// | 1e-7 | 9 certify (outside the pinned window; see below) |
/// | 1e-6 | 9 certify (outside the pinned window; see below) |
///
/// **The floor** is the wild's own contribution to this story, and the
/// FreeCAD corpus has nothing like it: a NIST inch translator prints
/// ~12 significant digits, so a coordinate carries ~1e-13 m of print
/// truncation on a 100 mm part, and at ε = 1e-12 that truncation is
/// larger than the band the adoption gates decide in. The file is not
/// wrong and the kernel is not wrong; the file simply does not state
/// itself to that precision, and the gate says so by name instead of
/// certifying a carrier it cannot. The floor MOVED between M7-4's
/// measurement and M7-5's re-measurement — at ε = 1e-10 `nist_ftc_09`
/// now refuses typed at the pcurve re-mint's single-branch unwrap
/// (measured identically on this branch and on the main it forked
/// from, so the drift predates the band unit; the two band fixtures
/// themselves import and certify at EVERY decade 1e-12 … 1e-6) — so
/// the pinned floor is now the measured 1e-9.
///
/// **The ceiling**: M7-4 measured refusals above 1e-8 (the pcurve
/// mint gate); at the M7-5 re-measurement all 9 certify at 1e-7 and
/// 1e-6 under [`assert_sub_tolerance_obligation`]. Certifying is a
/// weaker row than the full oracle comparison, and re-ratifying a
/// wider window would change what the hosted 1e-6 matrix row
/// exercises — that re-widening is a recorded pickup, not done here;
/// the pinned ceiling stays 1e-8.
///
/// Outside the window the certifying rows skip LOUDLY, and
/// [`no_wild_file_panics`] carries [`assert_sub_tolerance_obligation`]
/// over the whole corpus in their place — never nothing.
const WILD_EPS_FLOOR: f64 = 1e-9;
const WILD_EPS_CEILING: f64 = 1e-8;

/// Whether the ambient ε is inside the window this corpus certifies in.
///
/// INVARIANT: the obligation that replaces a skipped certifying row is
/// a property of the CORPUS, not of the row — it sweeps all 23
/// fixtures and asserts the same thing whichever row asked. So it is
/// asserted ONCE per run, by [`no_wild_file_panics`], and this gate
/// only says which side of the window we are on and prints the loud
/// skip. Three rows call it; running the sweep here ran the whole
/// corpus three extra times for one claim.
fn wild_scale_gate(row: &str) -> bool {
    let eps = geom_core::Tol::witness().get().eps;
    if (WILD_EPS_FLOOR..=WILD_EPS_CEILING).contains(&eps) {
        return true;
    }
    println!(
        "{row}: outside the wild corpus's certifying window — ambient ε {eps:e} m is not in \
         [{WILD_EPS_FLOOR:e}, {WILD_EPS_CEILING:e}]. The every-ε obligation is asserted \
         over the whole corpus by `no_wild_file_panics` instead of this row's certifying one."
    );
    false
}

/// The obligation that holds at ANY ε: every committed wild file's
/// outcome is TYPED — imported with tiers 1 and 2 green and tier 3
/// either green or declining in band, or refused — and never a body
/// the kernel then calls geometrically false.
///
/// A row that returns early having asserted nothing is a green tick
/// for work not done. Outside the window this is what the wild corpus
/// still claims, and it is the claim that matters most there: a
/// foreign file the kernel cannot certify at the ambient tolerance is
/// REFUSED, not handed out wrong.
fn assert_sub_tolerance_obligation(row: &str) {
    let eps = geom_core::Tol::witness().get().eps;
    let mut certified = 0;
    for name in WILD_IMPORTS
        .iter()
        .map(|(n, _)| n)
        .chain(WILD_REFUSALS.iter().map(|(n, _)| n))
    {
        match import_step(wild(name), &ImportOptions::default(), Tol::witness()) {
            Ok(StepImport::Solid { body, .. }) => {
                assert_eq!(
                    topo::validate(&*body),
                    Ok(()),
                    "{row}/{name}: tier 1 at ε {eps:e}"
                );
                assert_eq!(
                    topo::validate_closed(&*body),
                    Ok(()),
                    "{row}/{name}: tier 2 at ε {eps:e}"
                );
                match topo::validate_geometric(&*body, Tol::witness()) {
                    Ok(()) => certified += 1,
                    Err(errs) => {
                        assert!(
                            errs.iter().all(|e| matches!(
                                e,
                                topo::ValidationError::VolumeUncomputable { .. }
                                    | topo::ValidationError::PlanarFaceEscalated { .. }
                                    | topo::ValidationError::PlanarBoundaryEscalated { .. }
                                    | topo::ValidationError::CensusEscalated { .. }
                            )),
                            "{row}/{name}: tier 3 at ε {eps:e} reports a definite geometric \
                             falsehood, not an escalation — a foreign body like this must \
                             never have been imported: {errs:?}"
                        );
                        println!(
                            "{row}/{name}: tier 3 declines at ε {eps:e} (in-band escalation, \
                             not a wrong answer): {errs:?}"
                        );
                    }
                }
            }
            Ok(StepImport::Wireframe { .. }) => panic!("{row}/{name}: not a wireframe"),
            // A typed refusal is the other half of the obligation, and
            // outside the window it is the expected half.
            Err(e) => println!(
                "{row}/{name}: refuses typed at ε {eps:e}: {e_at}",
                e_at = e.render()
            ),
        }
    }
    println!("{row}: {certified} of 23 wild fixtures still certify at ε {eps:e}");
}

// ---- Row 1: the wild imports -------------------------------------

/// **Row 1.** Every imports-class wild fixture imports at default ε,
/// lands tier-1/2/3 valid, matches the oracle's census (with the
/// stated seam divergence), and agrees with the oracle's volume.
///
/// The volume tolerance is `1e-11` RELATIVE and is a claim about
/// arithmetic, not about modeling: the two readers sum the same
/// per-face divergence contributions in different orders over up to
/// 158 faces, so they may differ in the last few bits and must not
/// differ anywhere else. The measured spread over this corpus is
/// ~1e-16 to ~1e-13 relative; nothing here is near the budget, and a
/// fixture that moved to it would be reporting a real disagreement. A
/// file whose printed edges stand off its surfaces is read differently
/// by the two (the kernel builds each edge from its two surfaces), and
/// its sidecar states by how much.
#[test]
fn wild_files_import_and_agree_with_the_oracle() {
    if !wild_scale_gate("wild_files_import_and_agree_with_the_oracle") {
        return;
    }
    for (name, _) in WILD_IMPORTS {
        let (body, eps_in) = solid(name);
        let e = oracle(name);
        assert_eq!(arena_census(&body), e.census, "{name}: census");
        assert!(eps_in.is_finite() && eps_in > 0.0, "{name}: ε_in {eps_in}");

        assert_eq!(topo::validate(&body), Ok(()), "{name}: tier 1");
        assert_eq!(topo::validate_closed(&body), Ok(()), "{name}: tier 2");
        assert_eq!(
            topo::validate_geometric(&body, Tol::witness()),
            Ok(()),
            "{name}: tier 3"
        );

        let props = topo::mass_properties(
            &topo::test_support::finished("the measured body", body.clone(), Tol::witness()),
            Tol::witness(),
            topo::test_support::pinned_resolution(Tol::witness()),
        )
        .unwrap_or_else(|e| {
            panic!(
                "{name}: {e_at}",
                e_at = e.render(geom_brep::recourse::Reading::AtRest)
            )
        });
        let volume_mm3 = props.enclosure.volume * 1e9;
        let tolerance =
            1e-11 * e.volume_mm3.abs() + e.volume_move_mm3 + props.enclosure.volume_pad * 1e9;
        assert!(
            (volume_mm3 - e.volume_mm3).abs() <= tolerance,
            "{name}: volume {volume_mm3} mm3 vs the oracle's {} mm3 (tolerance {tolerance})",
            e.volume_mm3
        );
    }
}

/// **Row 1's dialect pin.** The corpus is not a set of files that
/// happen to work: each of the measured dialect gaps is present in
/// something committed here, so a regression in one of the legs
/// cannot pass this suite by importing a corpus that stopped
/// exercising it.
///
/// **Sibling, same job, same crate:** `freecad.rs`'s
/// `the_committed_freecad_corpus_still_says_what_chart_and_units_quote`
/// pins the FreeCAD corpus's dialect facts. The two ask different
/// questions on purpose — this row is `any(corpus contains X)`, because
/// its claim is *"each gap is present in something committed"*; that one
/// is all-or-none per file, because `chart`'s and `units`' claims are
/// universally quantified over their corpus. A third corpus claim
/// belongs beside whichever of these matches its quantifier.
#[test]
fn the_committed_corpus_still_carries_the_dialects_it_was_chosen_for() {
    let all: Vec<String> = WILD_IMPORTS
        .iter()
        .map(|(n, _)| n)
        .chain(WILD_REFUSALS.iter().map(|(n, _)| n))
        .map(|n| wild(n))
        .collect();
    let any = |pred: &dyn Fn(&str) -> bool| all.iter().any(|t| pred(t));

    // Leg A: a string folded across a raw newline, and CRLF endings.
    assert!(
        any(&|t| t.contains("2500mAh batt\nery")),
        "an ST-Developer column-72 fold inside a string literal"
    );
    assert!(any(&|t| t.contains("\r\n")), "CRLF line endings");
    assert!(
        any(&|t| t.contains("/* name */")),
        "a comment inside an entity record"
    );
    // Leg B: conversion-based units, and a unit cluster the geometry's
    // context never references.
    assert!(any(&|t| t.contains("CONVERSION_BASED_UNIT")), "Leg B");
    assert!(
        any(&|t| t.contains("MASS_UNIT")),
        "an unreferenced unit kind"
    );
    assert!(
        any(&|t| t.contains("PARAMETRIC_REPRESENTATION_CONTEXT")),
        "an OCC 2D-SPACE parametric context"
    );
    // Leg C: a VECTOR magnitude that is not 1, and non-unit ratios.
    assert!(any(&|t| t.contains("VECTOR('',#131,10.)")), "Leg C");
    // Leg D: an assembly transform PRESENT and — since M7-6 —
    // genuinely TRAVERSED on a wild file: `dm1-id-214`'s geometry
    // resolves clean through `resolve_shape` (stage-1 promotion), so
    // the assembly layer reads its seven per-component transforms for
    // real. Since M8 it no longer refuses them: each occurrence's
    // `REPRESENTATION_RELATIONSHIP` says which component the map
    // places, and the seven materialize as seven placed instances of
    // the three breps. The file's remaining refusal is a geometry one
    // (the WILD_REFUSALS row). Per-instance placement CORRECTNESS —
    // that each frame lands on its own component and on no other — is
    // pinned on planted mutations of `twobody_importexport`'s real
    // transforms, per solid, in
    // `freecad.rs::refusals_survive_the_dialect_relaxations` (d).
    assert!(any(&|t| t.contains("ITEM_DEFINED_TRANSFORMATION")), "Leg D");
    // The knots-implied spline sub-types (M7-6 vocabulary): the
    // corpus carries both QUASI_UNIFORM forms (dm1's 31 curves + 5
    // surfaces), read with synthesized clamped knots.
    assert!(
        any(&|t| t.contains("QUASI_UNIFORM_CURVE"))
            && any(&|t| t.contains("QUASI_UNIFORM_SURFACE")),
        "the QUASI_UNIFORM vocabulary"
    );
    // Leg E: an EDGE_CURVE stated against its carrier.
    assert!(
        any(&|t| t.contains(",.F.) ;") || t.contains(",.F.);")),
        "Leg E"
    );
    // Open CASCADE's default edge geometry: a 3-D curve with its pcurves.
    assert!(
        any(&|t| t.contains("= SURFACE_CURVE(") && t.contains("= SEAM_CURVE(")),
        "SURFACE_CURVE and SEAM_CURVE edges"
    );
    // And the schema-default placement fields.
    assert!(
        any(&|t| t.contains(",$) ;") || t.contains(",$);")),
        "a defaulted frame"
    );
}

// ---- Row 2: the cross-dialect fixed point --------------------------

/// **Row 2.** A wild body written out by this project's own writer and
/// read back is the SAME body — census exactly, every geometric datum
/// bit-preserved, volume to summation order (the in-row comment says
/// why that last budget is ulps rather than zero) — and the second
/// export is byte-identical to the first.
///
/// This is the sharpest statement the wild corpus supports. The first
/// import is an interpretation of a foreign dialect; everything after
/// it is this project talking to itself, so any difference is ours.
#[test]
fn wild_bodies_are_a_fixed_point_of_our_own_dialect() {
    if !wild_scale_gate("wild_bodies_are_a_fixed_point_of_our_own_dialect") {
        return;
    }
    for (name, settles) in WILD_IMPORTS {
        let (body, _) = solid(name);
        let options = step_export::StepOptions {
            product_name: name.to_owned(),
            ..step_export::StepOptions::default()
        };
        let first =
            step_export::step_string(&crate::common::at_rest(&body), &options, Tol::witness())
                .unwrap_or_else(|e| {
                    panic!(
                        "{name}: {e_at}",
                        e_at = e.render(geom_brep::recourse::Reading::Build)
                    )
                });
        let Ok(StepImport::Solid { body: again, .. }) =
            import_step(&first, &ImportOptions::default(), Tol::witness())
        else {
            panic!("{name}: the re-import must be a solid");
        };
        assert_eq!(
            arena_census(&body),
            arena_census(&again),
            "{name}: census across the wire"
        );
        // Volume across the wire: the same per-face contributions,
        // summed in each body's face-ARENA order — which is the
        // assembly walk's mef order, keyed by the input's entity
        // NUMBERING. A wild file may number a shell's records in an
        // order our canonical re-numbering does not reproduce
        // (measured on `cq_red_cube_blue_cylinder` at the M7-5 flip:
        // its cube shell's interleaved ids close faces in a different
        // order than the re-import of our own export does, while
        // every carrier, parameter interval, and vertex of the two
        // bodies compares BIT-equal). Only the summation order moves,
        // so the honest exactness budget is a few ulps of the total,
        // not zero; the sharper claims still hold exactly — the
        // census above, and the byte-identical second export below.
        let (v1, v2) = (
            topo::test_support::pinned_volume(
                "the measured body",
                &topo::test_support::finished("the measured body", body.clone(), Tol::witness()),
                Tol::witness(),
            ),
            topo::test_support::pinned_volume(
                "the measured body",
                &topo::test_support::finished(
                    "the measured body",
                    again.clone().into_body(),
                    Tol::witness(),
                ),
                Tol::witness(),
            ),
        );
        // A file that settles later moves points at its second trip, each
        // within ε, and its volume by at most the surface they lie on
        // times that.
        let moved = match settles {
            AtTheSecondTrip => 0.0,
            AtTheThirdTrip | WithinTheBand => v1.surface_area * Tol::witness().get().eps,
        };
        assert!(
            (v1.volume - v2.volume).abs() <= 4.0 * f64::EPSILON * v1.volume.abs() + moved,
            "{name}: volume across the wire, to summation order: {} vs {}",
            v1.volume,
            v2.volume
        );
        // **The fixed point is our own output's**: the build rebuilds
        // every cache from the description, so the export of the wild
        // file's import may differ from its re-import's by the rounding a
        // construction seeded from the wild file's digits leaves; the
        // second round trip reproduces the first's output byte for byte.
        let second =
            step_export::step_string(&crate::common::at_rest(&again), &options, Tol::witness())
                .unwrap();
        let Ok(StepImport::Solid {
            body: third_body, ..
        }) = import_step(&second, &ImportOptions::default(), Tol::witness())
        else {
            panic!("{name}: the second re-import must be a solid");
        };
        let third = step_export::step_string(
            &crate::common::at_rest(&third_body.into_body()),
            &options,
            Tol::witness(),
        )
        .unwrap();
        match settles {
            AtTheSecondTrip => assert_eq!(
                second, third,
                "{name}: the second round trip's export must be byte-identical to the first's"
            ),
            AtTheThirdTrip => assert_eq!(
                third,
                round_trip(name, &third),
                "{name}: the third round trip's export must be byte-identical to the second's"
            ),
            // `an_export_that_never_settles_stays_within_its_band`'s.
            WithinTheBand => {}
        }
    }
}
/// `text`, our own export of `name`, read back and written out again.
fn round_trip(name: &str, text: &str) -> String {
    exported(name, &reimported(name, text))
}

/// `text`, our own export of `name`, read back.
fn reimported(name: &str, text: &str) -> topo::Body<f64> {
    let Ok(StepImport::Solid { body, .. }) =
        import_step(text, &ImportOptions::default(), Tol::witness())
    else {
        panic!("{name}: every re-import must be a solid");
    };
    body.into_body()
}

/// `body`, the import of `name`, written out.
fn exported(name: &str, body: &topo::Body<f64>) -> String {
    let options = step_export::StepOptions {
        product_name: name.to_owned(),
        ..step_export::StepOptions::default()
    };
    step_export::step_string(&crate::common::at_rest(body), &options, Tol::witness()).unwrap()
}

/// **A file whose export never settles stays within its band**
/// ([`Settles::WithinTheBand`]): over [`DRIFT_TRIPS`] round trips no trip
/// moves a point of an edge by more than ε, and none leaves one more than ε
/// from the first re-import's.
///
/// The points are the edges', each read at the same shares of its span
/// ([`edge_points`]), and not the printed control points: a trip slides an
/// edge's end along its curve, and a control point of a long span stands
/// off the curve and slides farther than the curve does.
#[test]
fn an_export_that_never_settles_stays_within_its_band() {
    if !wild_scale_gate("an_export_that_never_settles_stays_within_its_band") {
        return;
    }
    let eps = Tol::witness().get().eps;
    for (name, _) in WILD_IMPORTS
        .iter()
        .filter(|(_, settles)| matches!(settles, WithinTheBand))
    {
        let mut body = reimported(name, &exported(name, &solid(name).0));
        let origin = edge_points(&body);
        assert!(!origin.is_empty(), "{name}: edges to read");
        let mut was = origin.clone();
        for k in 1..=DRIFT_TRIPS {
            body = reimported(name, &exported(name, &body));
            let is = edge_points(&body);
            assert_eq!(origin.len(), is.len(), "{name}: the edges of trip {k}");
            let far = |from: &[geom_core::Point3<f64>]| {
                from.iter()
                    .zip(&is)
                    .map(|(p, q)| (*p - *q).norm())
                    .fold(0.0, f64::max)
            };
            let (step, drift) = (far(&was), far(&origin));
            assert!(step <= eps, "{name}: trip {k} moves a point {step:e} m");
            assert!(
                drift <= eps,
                "{name}: trip {k} leaves a point {drift:e} m from the first re-import's"
            );
            was = is;
        }
    }
}

/// Every edge of `body` read at 33 even shares of its span, its ends among
/// them, in the arena's order.
fn edge_points(body: &topo::Body<f64>) -> Vec<geom_core::Point3<f64>> {
    body.edges()
        .filter_map(|(_, e)| body.get_curve_geom(e.curve)?.certified())
        .flat_map(|c| {
            let (t0, t1) = c.params();
            (0..=32).map(move |k| c.carrier().eval(t0 + (t1 - t0) * f64::from(k) / 32.0))
        })
        .collect()
}

/// **A file less exact than it declares is refused with how far off it is
/// and an ε_in that reads it**: the custom shaft at its own 1e-8 m, and at
/// the very number the refusal names it is a solid; every other row of this
/// file reads it there. Red if the refusal names what is proved of the first
/// edge, or the first edge's own bound: the file refuses at both.
#[test]
fn a_file_less_exact_than_it_declares_names_the_uncertainty_that_reads_it() {
    if !wild_scale_gate("a_file_less_exact_than_it_declares_names_the_uncertainty_that_reads_it") {
        return;
    }
    let read = |eps_in| {
        import_step(
            wild(CUSTOM_SHAFT),
            &ImportOptions { eps_in },
            Tol::witness(),
        )
    };
    let refused = read(None).map(|_| ()).unwrap_err();
    let StepImportError::Interpretation {
        refusal: step_import::InterpretationRefusal::EvidenceMiss { miss, .. },
        ..
    } = &refused
    else {
        panic!("a miss past the band: {}", refused.render());
    };
    // Measured apart from this reader, on the file's own digits: its eight
    // hole edges stand 1.07e-7 to 1.58e-7 m off their cylinders.
    assert!(
        (1.07e-7..2e-7).contains(miss),
        "how far off it is: {miss:e}"
    );
    let text = refused.render();
    assert!(text.contains("miss each other by at least "), "{text}");
    let (_, named) = text
        .split_once("import with ε_in ≥ ")
        .expect("a value named");
    let named: f64 = named.split_once(" m").unwrap().0.parse().unwrap();
    assert!(named == CUSTOM_SHAFT_EPS_IN, "{text}");
    assert!(
        matches!(read(Some(named)), Ok(StepImport::Solid { eps_in, .. }) if eps_in == named),
        "it imports at the ε_in named"
    );
    assert!(
        read(Some(*miss)).is_err(),
        "what is proved of the first edge alone does not read the file"
    );
}

/// How many round trips a file that never settles is held to its band over:
/// one past the twelve that the shaft's drift repeats in at ε 1e-9 (79 trips
/// repeat the same twelve bit for bit), so these cover the whole cycle. The
/// band `[tolerance.boundary]` promises is the body's; that the drift of a
/// printed sample stays in it is measured here and promised nowhere.
const DRIFT_TRIPS: usize = 13;

// ---- Row 3: the refusals -------------------------------------------

/// **Row 3.** Every refusal-class fixture refuses TYPED, and its
/// message carries the class it was committed for. A refusal that
/// drifted to a different class would be a silent change in what this
/// importer claims to understand.
///
/// `dm1-id-214` is in [`WILD_REFUSALS`] — the obligation sweep and the
/// dialect pin read the whole table — but its disposition is pinned by
/// `r1_dm1_probe::dm1_no_longer_refuses_at_the_instancing_gate`, not
/// here; see the `continue` below.
#[test]
fn wild_refusals_are_typed_and_name_their_class() {
    for (name, class) in WILD_REFUSALS {
        // **dm1's row lives in `r1_dm1_probe`.** Its disposition —
        // the arc-rim pick's refusal at every band, past the
        // retired `#389` gap (#388), with the gap's tripwire and the
        // l-bracket witness beside it — is pinned there STRUCTURALLY,
        // on the typed variants, which is strictly more than the
        // substring this loop checks, plus the entity-naming
        // check moved there with it. dm1 alone costs ~30× the other
        // three fixtures put together to import, so it is imported
        // once per run, where the sharper assertions are.
        if name.contains("dm1-id-214") {
            continue;
        }
        match refuses_at_this_eps(name) {
            Some(true) => {}
            Some(false) => {
                match import_step(wild(name), &ImportOptions::default(), Tol::witness()) {
                    Ok(StepImport::Solid { body, .. }) => assert_eq!(
                        topo::validate_geometric(&body, Tol::witness()),
                        Ok(()),
                        "{name}: imports tier-3 valid at this ε"
                    ),
                    other => panic!("{name}: imports a solid at this ε, got {other:?}"),
                }
                continue;
            }
            None => {
                test_utils::vacuity::stood_down(
                    name,
                    "its refusal's class: its disposition is not pinned at this ε",
                );
                continue;
            }
        }
        let err = import_step(wild(name), &ImportOptions::default(), Tol::witness())
            .err()
            .unwrap_or_else(|| panic!("{name}: this fixture must refuse"));
        let message = err.render();
        let class = match class {
            Says(class) => class,
            ByEps => crate::tier_gate::refusal_at_run_eps(&format!("tests/fixtures/wild/{name}"))
                .expect("its pin at this ε is a refusal"),
        };
        assert!(
            test_utils::pinned_text::reads(&message, class),
            "{name}: refusal must name {class:?}, got: {message}"
        );
        // Typed and entity-named: every variant here points at
        // something in the file a reader can go and look at.
        let names_something = match &err {
            StepImportError::Syntax { line, .. } => *line > 0,
            StepImportError::UnsupportedEntity { id, .. }
            | StepImportError::Topology { id, .. }
            | StepImportError::Adoption { id, .. }
            | StepImportError::NotYetSupported { id, .. }
            | StepImportError::BuildEscalated { id, .. }
            | StepImportError::Interpretation { id, .. }
            | StepImportError::Structure { id, .. }
            | StepImportError::MalformedRecord { id, .. }
            | StepImportError::UnsupportedUnit { id, .. } => *id > 0,
            // The shared at-rest gate's verdict names the
            // `MANIFOLD_SOLID_BREP` it was asked about, and each
            // verdict inside names the kernel entity it is about —
            // the same "go and look at it" obligation, one layer in.
            // A quadrature that runs out of schedule is not among
            // them: check 7 decides a SIGN, and an admitted body whose
            // volume is unmeasurable imports with the refusal on its
            // enclosure. A verdict on the assembled body names no one
            // solid (`None`).
            StepImportError::TierInvalid { solid, errors, .. } => {
                solid.is_none_or(|id| id > 0) && !errors.is_empty()
            }
            other => panic!("{name}: unexpected refusal kind: {other:?}"),
        };
        assert!(names_something, "{name}: the refusal must name an entity");
    }
}

/// **The band re-mint, pinned as data.** Open CASCADE never splits a
/// periodic face: a cylinder's or torus's lateral band arrives as its
/// two full-period rim circles with no seam generator between them,
/// and in the kernel's face model (one outer loop plus rings) the ring
/// adoption would make of the second rim winds the chart's period, a
/// loop whose chart walk does not close on its start (`topo::loop_windings`).
/// Until M7-5 that was a NAMED refusal on
/// both fixtures here; the band seam re-mint (`normalize::band_seam`)
/// retired it by minting the seam generator at the surface's own
/// u_ref azimuth and re-writing each band as one single-loop face.
///
/// This row pins the flip's honesty: the mint is REPORTED, never
/// silent, and its census mapping is exactly the one derived from
/// first principles — a rim whose vertex already sits at the u_ref
/// azimuth splits nowhere (ftc_11's cylinders), every other rim
/// splits once (cq's two rims; ftc_11's tori, whose rim vertices sit
/// at −π/2 and π), and every band gains exactly one seam edge.
///
/// The re-mint leaves the file's own rim vertices at valence 2 where it
/// splits a rim elsewhere, two arcs of one circle meeting there, and
/// the import ends with the join (`docs/DESIGN.md`, maximal edges):
/// each such vertex is joined and reported after the bands, as a
/// `JoinedEdges` record keyed by the least face the joined edge bounds.
/// One pinned band mapping: the `ADVANCED_FACE` entity id, the
/// boundary census the file states for it, and the census the re-mint
/// leaves — each census as (faces, edges, vertices).
type BandCensusRow = (u64, (usize, usize, usize), (usize, usize, usize));

#[test]
fn the_band_re_mint_reports_its_normalizations() {
    use step_import::{FaceCensus, NormalizationKind};
    let rows: [(&str, &[BandCensusRow], &[u64]); 2] = [
        (
            "occ-oss/cq_red_cube_blue_cylinder.step",
            // One cylinder band; both rim vertices half a turn from
            // u_ref, so both rims split, and the file's own rim
            // vertices are joined away, each keyed by the cap its rim
            // bounds.
            &[(54, (1, 2, 2), (1, 5, 4))],
            &[44, 50],
        ),
        (
            "nist/nist_ftc_11_asme1_rb.stp",
            // Two cylinder bands whose rim vertices sit AT u_ref (no
            // splits), two torus bands splitting both rims each —
            // rims #128 and #91 shared ACROSS bands, so those splits
            // also patch the neighbouring band's minted loop.
            &[
                (95, (1, 2, 2), (1, 3, 2)),
                (135, (1, 2, 2), (1, 3, 2)),
                (175, (1, 2, 2), (1, 5, 4)),
                (187, (1, 2, 2), (1, 5, 4)),
            ],
            // The two rim vertices the tori's splits leave at valence
            // 2, both on rims face #163 bounds.
            &[163, 163],
        ),
    ];
    for (name, expected, joined) in rows {
        let Ok(StepImport::Solid { normalizations, .. }) =
            import_step(wild(name), &ImportOptions::default(), Tol::witness())
        else {
            panic!("{name}: the band fixture imports first-class since M7-5");
        };
        let face_census = |(faces, edges, vertices)| FaceCensus {
            faces,
            edges,
            vertices,
        };
        // The band's own records: the build's vertex moves are the
        // ledger's too, and not this row's subject.
        let got: Vec<_> = normalizations
            .iter()
            .filter(|n| {
                !matches!(
                    n.kind,
                    NormalizationKind::VertexBuilt { .. } | NormalizationKind::CarrierBuilt { .. }
                )
            })
            .map(|n| (n.face, n.kind, n.file_census, n.kernel_census))
            .collect();
        let want: Vec<_> = expected
            .iter()
            .map(|&(face, file, kernel)| {
                (
                    face,
                    NormalizationKind::SeamlessPeriodicBand,
                    face_census(file),
                    face_census(kernel),
                )
            })
            .chain(joined.iter().map(|&face| {
                (
                    face,
                    NormalizationKind::JoinedEdges,
                    face_census((0, 2, 1)),
                    face_census((0, 1, 0)),
                )
            }))
            .collect();
        assert_eq!(got, want, "{name}: the reported band normalizations");
    }
}

// ---- Row 4: the no-panic sweep -------------------------------------

/// **Row 4 — the wild contract, pinned forever.** Every committed
/// wild fixture goes through `import_step` under `catch_unwind` and
/// must come back with a *result*: imported or refused, never a
/// panic, never a hang.
///
/// This is the row the corpus exists for: the fail-loud contract
/// meeting data nobody here wrote, worth an assertion that can never
/// be quietly dropped as the subset widens.
/// **Two cells, because in-window the corpus is already swept.**
///
/// INVARIANT: every one of the 26 committed fixtures goes through
/// `import_step` on every run, and a panic in any of them is red.
///
/// * INSIDE the window, this row does nothing but pin the corpus
///   count. All 26 are imported with an EXACT disposition by the two
///   rows above — [`wild_files_import_and_agree_with_the_oracle`]
///   walks all 14 `WILD_IMPORTS` (census, three tiers, oracle volume)
///   and [`wild_refusals_are_typed_and_name_their_class`] walks 11 of
///   the 12 `WILD_REFUSALS`, with `dm1-id-214`'s disposition pinned by
///   `r1_dm1_probe::dm1_no_longer_refuses_at_the_instancing_gate`.
///   A panic anywhere in those 26 imports fails a row that asserts
///   strictly more than "did not panic", so a fourth sweep of the same
///   corpus would buy nothing.
/// * OUTSIDE it, those rows skip (their certifying claims do not hold
///   there), so this row is the corpus's only sweep — and it runs
///   [`assert_sub_tolerance_obligation`] ONCE, under the `catch_unwind`
///   that makes "never a panic" a distinct verdict from "refused
///   typed".
#[test]
fn no_wild_file_panics() {
    let names: Vec<&str> = WILD_IMPORTS
        .iter()
        .map(|(n, _)| n)
        .chain(WILD_REFUSALS.iter().map(|(n, _)| n))
        .copied()
        .collect();
    assert_eq!(names.len(), 26, "the whole committed wild corpus");
    let eps = geom_core::Tol::witness().get().eps;
    if (WILD_EPS_FLOOR..=WILD_EPS_CEILING).contains(&eps) {
        println!(
            "no_wild_file_panics: ambient ε {eps:e} m is inside [{WILD_EPS_FLOOR:e}, \
             {WILD_EPS_CEILING:e}] — all 26 fixtures are imported with an exact \
             disposition by the certifying rows, which a panic would fail first."
        );
        return;
    }
    let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        assert_sub_tolerance_obligation("no_wild_file_panics");
    }));
    assert!(
        outcome.is_ok(),
        "the wild corpus unwound at ε {eps:e} — the wild contract is a RESULT, always \
         (the panic's own message and location are on stderr above)"
    );
}

// ---- Row 6: ε_in through a conversion factor ------------------------

/// **Row 6.** A file whose lengths are stated in a conversion-based
/// unit carries its declared uncertainty in that unit too, and ε_in
/// must arrive in kernel metres having passed through the same
/// factor. `nist_ftc_09` states its length unit as an `INCH` that the
/// file itself defines as `2.54E1` of a `.MILLI. .METRE.`, and its
/// `distance_accuracy_value` as `1.331353158630E-3` of that inch. The
/// asserted ε_in is the product, exactly: a reader that took the
/// uncertainty at face value would be spending a budget 39× too
/// small, and one that "knew" an inch without reading the record
/// would be right here and wrong on the next file.
#[test]
fn eps_in_scales_through_the_conversion_factor_and_the_override_wins() {
    if !wild_scale_gate("eps_in_scales_through_the_conversion_factor_and_the_override_wins") {
        return;
    }
    let name = "nist/nist_ftc_09_asme1_rd.stp";
    let text = wild(name);
    assert!(
        text.contains("(CONVERSION_BASED_UNIT('INCH',#5777)LENGTH_UNIT()NAMED_UNIT(*))"),
        "the fixture's length unit is a conversion unit"
    );
    assert!(
        text.contains("#5777=LENGTH_MEASURE_WITH_UNIT(LENGTH_MEASURE(2.54E1),#5776)")
            && text.contains("#5776=(LENGTH_UNIT()NAMED_UNIT(*)SI_UNIT(.MILLI.,.METRE.))"),
        "whose factor the file states over its own millimetre"
    );
    assert!(
        text.contains("LENGTH_MEASURE(1.331353158630E-3),#5778"),
        "and whose uncertainty is stated in that inch"
    );
    // The file refuses at the build (a tangent edge printed off the
    // tangency the snap made exact, `WILD_REFUSALS`), and the refusal is
    // read at the ε_in the import door resolved.
    let eps_in = match import_step(&text, &ImportOptions::default(), Tol::witness()) {
        Err(StepImportError::Interpretation { file, .. }) => file.eps_in(),
        other => panic!("{name}: refuses at the build, got {other:?}"),
    };
    // 1.331353158630e-3 inch x 2.54e1 mm/inch x 1e-3 m/mm, exactly, and
    // rounded once (the file's decimals through the unit door), by exact
    // arithmetic outside this tree (Python's `Fraction`).
    let expected = 3.381_637_022_920_2e-5;
    assert_eq!(eps_in, expected, "ε_in is a length like any other");
    assert!(
        (eps_in - 3.381_637e-5).abs() < 1e-11,
        "which is ~34 µm, the file's intent: {eps_in}"
    );

    let overridden = match import_step(
        &text,
        &ImportOptions {
            eps_in: Some(2.5e-7),
        },
        Tol::witness(),
    ) {
        Ok(imported) => imported.eps_in(),
        Err(
            StepImportError::NotYetSupported { file, .. }
            | StepImportError::BuildEscalated { file, .. }
            | StepImportError::Interpretation { file, .. },
        ) => file.eps_in(),
        Err(other) => panic!("{name}: imports or refuses at the build, got {other:?}"),
    };
    assert_eq!(overridden, 2.5e-7, "the per-call override wins");
}
