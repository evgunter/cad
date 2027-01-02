//! **R1's independent probes of M10-8** (the arc family, measured before
//! mechanism) — the unit's negative claim attacked with two variants of
//! its own algebra that the unit did not measure:
//!
//! - **A0, the exact constant fold** (`SymRules::const_fold`): `sqrt(c)`
//!   / `abs(c)` of a CONSTANT form whose value is an exact rational
//!   root. The unit's own blocking residuals print `sqrt(1)^58` and
//!   `sqrt(1152921504606847²·2^-114)` — atoms of literal arguments that
//!   cost degree the budget then freezes on. No value is read.
//! - **the EARLY reduction, bounded and ALONGSIDE** (`SymRules::early`):
//!   rules A/B per DAG node in a second memo beside the plain form, at
//!   most 8 substitutions per node, falling back to the un-reduced form
//!   — so it can neither run away nor downgrade a plain-form theorem.
//!
//! EVERY ROW IS EVIDENCE-ONLY (`#[ignore]`d, prints, asserts nothing a
//! gate could read — implementer-discipline §8). Run:
//!
//! ```sh
//! cargo test -p editor-core --test all -- \
//!   m10_8_r1_probes_interval:: --ignored --nocapture
//! ```
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
#![allow(dead_code)]

use std::collections::BTreeMap;
use std::time::Instant;

use editor_core::analysis::{AnalysisPolicy, ParamBox, analyzed_box};
use editor_core::drive::{DriveConfig, SymbolicDials, drive};
use editor_core::{
    Dimension, Distribution, DocEdit, EntityKind, Formula, FreeVar, GeomPred, LoopProgram,
    MeasurePrimitive, NamePat, Node, ProfileDoc, ProfileProgram, RecipeNodeId, Selector, SitedRef,
    SurfaceKindSet, UnitSym, VarName, select_where,
};
use geom_core::sym::report::{DecisionShape, ShapeOutcome};
use geom_core::{SymRules, Tol};

use crate::fixture::{Recorder, len, scl};
use crate::m10_7_plate::plate;
use crate::m10_7_r2_probes_interval::bracket as r2_bracket;
use crate::m10_8_arc_family_interval::replay;
use crate::m10_8_harness::{ceiling, dials, nominal_box};

/// The variants, named. `none` is M10-7's tier; `A_top` the unit's
/// first cut (rule A over the top residual); `A0` R1's constant fold;
/// `AB_early` R1's bounded per-node A/B alongside; `shipped` what
/// ships.
fn variants() -> Vec<(&'static str, SymRules)> {
    let n = SymRules::none();
    vec![
        ("none", n),
        (
            "A_top",
            SymRules {
                sqrt_square: true,
                ..n
            },
        ),
        (
            "A0",
            SymRules {
                const_fold: true,
                ..n
            },
        ),
        (
            "A0+AB_top",
            SymRules {
                const_fold: true,
                sqrt_square: true,
                pythagoras: true,
                ..n
            },
        ),
        ("shipped", SymRules::shipped()),
    ]
}

/// The variants with the per-node A/B reduction too — kept OUT of the
/// ceiling rows because they are minutes per probe on the BigInt ring
/// (the plate's nominal replay: 138 s), and measured on the nominal
/// split only.
fn slow_variants() -> Vec<(&'static str, SymRules)> {
    vec![
        (
            "A0+AB_early",
            SymRules {
                const_fold: true,
                early: true,
                early_ab: true,
                sqrt_square: true,
                pythagoras: true,
                ..SymRules::none()
            },
        ),
        ("all", SymRules::all()),
    ]
}

fn theorems_by_predicate(shapes: &[DecisionShape]) -> BTreeMap<geom_core::Predicate, (u64, u64)> {
    let mut out: BTreeMap<geom_core::Predicate, (u64, u64)> = BTreeMap::new();
    for s in shapes {
        let e = out.entry(s.predicate).or_default();
        match s.outcome {
            ShapeOutcome::Symbolic => e.0 += 1,
            _ => e.1 += 1,
        }
    }
    out
}

fn short(s: &Option<String>) -> String {
    s.as_deref()
        .map_or("-".to_owned(), |s| s.chars().take(150).collect::<String>())
}

/// The documents at their REAL study: the plate, R2's bracket, and R1's
/// own eccentric annulus (below).
fn documents(tol: Tol) -> Vec<(&'static str, ProfileDoc)> {
    vec![
        ("two_hole_plate", plate(5.0e-5, 1.0e-5, tol).0),
        ("r2_filleted_bracket", r2_bracket(1.0, tol).0),
        ("r1_annulus", annulus(1.0, tol).0),
    ]
}

/// **Claim 2/3: the whole-box replay at the real study under each
/// variant** — counts, first refusal, wall time per leaf replay; then
/// the per-predicate theorem split at the nominal against `none`, with
/// the HURT list (a predicate that lost theorems = a downgrade).
///
/// A warm-up replay precedes the table because the shape report
/// attributes decisions made outside any predicate scope to the LAST
/// predicate name set on the thread (the unit's table shows this as the
/// `AssertionRead::Bound` / `geom_brep::CertifyRead::WitnessAtMid` 9-count shift).
///
/// EVIDENCE-ONLY.
#[test]
#[ignore = "evidence-only: R1's variants on the three documents"]
fn r1_variants_whole_box_and_nominal_split() {
    // `CAD_M10_8_SLOW=1` adds the per-node A/B variants (minutes each).
    let slow = std::env::var("CAD_M10_8_SLOW").is_ok();
    let mut variants = variants();
    if slow {
        variants.extend(slow_variants());
    }
    let variants = || variants.clone();
    let tol = Tol::witness();
    for (name, doc) in documents(tol) {
        let analyzed = analyzed_box(&doc, &AnalysisPolicy::default());
        let real = ParamBox::of(&analyzed);
        let nominal = nominal_box(&analyzed);
        println!("== {name}: WHOLE-BOX replay at the real study, per variant");
        for (label, rules) in variants() {
            let t = Instant::now();
            let (shapes, refusal, counts) = replay(&doc, &real, rules, tol);
            let dt = t.elapsed().as_secs_f64();
            let th: u64 = shapes
                .iter()
                .filter(|s| matches!(s.outcome, ShapeOutcome::Symbolic))
                .count() as u64;
            println!(
                "   {label:<12} {dt:>7.2}s counts={counts:?} theorems(report)={th}; first refusal: {}",
                short(&refusal)
            );
        }
        println!(
            "== {name}: NOMINAL split per variant (theorem/numeric), HURT = lost theorems vs none"
        );
        let _ = replay(&doc, &nominal, SymRules::none(), tol);
        let base = theorems_by_predicate(&replay(&doc, &nominal, SymRules::none(), tol).0);
        for (label, rules) in variants() {
            let t = Instant::now();
            let (shapes, _, counts) = replay(&doc, &nominal, rules, tol);
            let dt = t.elapsed().as_secs_f64();
            let split = theorems_by_predicate(&shapes);
            let mut helped = vec![];
            let mut hurt = vec![];
            for (p, (th, nu)) in &split {
                let (bth, bnu) = base.get(p).copied().unwrap_or((0, 0));
                if *th > bth {
                    helped.push(format!("{p}:{bth}/{bnu}->{th}/{nu}"));
                }
                if *th < bth {
                    hurt.push(format!("{p}:{bth}/{bnu}->{th}/{nu}"));
                }
            }
            println!(
                "   {label:<12} {dt:>7.2}s counts={counts:?}\n      helped {helped:?}\n      HURT   {hurt:?}"
            );
        }
    }
}

/// **Claim 2: does the whole-certifying box MOVE under R1's variants?**
/// The bracket and the plate, `none` against each variant, with the
/// cost per probe.
///
/// EVIDENCE-ONLY.
#[test]
#[ignore = "evidence-only: R1's ceilings per variant"]
fn r1_ceilings_per_variant() {
    let tol = Tol::witness();
    let eps = tol.eps();
    let plate_at = |scale: f64| plate(5.0e-5 * scale, 1.0e-5 * scale, tol).0;
    let bracket_at = |scale: f64| r2_bracket(scale, tol).0;
    let annulus_at = |scale: f64| annulus(scale, tol).0;
    /// A document at a scale, with the sweep's ends.
    type Swept<'a> = (&'a str, &'a dyn Fn(f64) -> ProfileDoc, f64, f64);
    let docs: [Swept<'_>; 3] = [
        ("two_hole_plate", &plate_at, eps, eps * 1.0e7),
        ("r2_filleted_bracket", &bracket_at, 1.0e-9, 1.0e-1),
        ("r1_annulus", &annulus_at, 1.0e-9, 1.0e1),
    ];
    for (name, doc_at, lo, hi) in docs {
        for (label, rules) in variants() {
            let (c_lo, c_hi, per) = ceiling(doc_at, rules, tol, lo, hi, 12);
            println!(
                "   {name:<20} {label:<12} ceiling in [{c_lo:.3e}, {c_hi:.3e}] of the study; {per:.2}s per probe"
            );
        }
    }
}

// ------------------------------------------------ R1's own document

/// **R1's own arc-bearing document: an ECCENTRIC ANNULUS** — a disc
/// (radius `outer_r`, uniform) with an off-centre bore (centre offset
/// `offset`, uniform; radius `bore_r`, normal), extruded through a
/// DIVISION of a parameter, measuring the wall between the two
/// cylindrical faces and asserting a floor on it. Every wall is an arc
/// carrier: the pure arc family, no straight edge in the profile at all.
///
/// `scale` multiplies every tolerance; `1.0` is the study a user would
/// ask for.
pub(crate) fn annulus(scale: f64, tol: Tol) -> (ProfileDoc, RecipeNodeId, RecipeNodeId) {
    let plen = |n: &'static str| Formula::named(VarName::from_static(n), Dimension::Length);
    let mut r = Recorder::new();
    let declare = |r: &mut Recorder, n: &'static str, value: f64, distribution: Distribution| {
        r.push(DocEdit::DeclareVar {
            name: VarName::from_static(n),
            def: editor_core::VarDecl::Free(FreeVar::Continuous {
                dim: Dimension::Length,
                value,
                display_unit: UnitSym::canonical_for(Dimension::Length),
                distribution: Some(distribution),
            }),
        });
    };
    declare(
        &mut r,
        "outer_r",
        4.0e-3,
        Distribution::Uniform {
            lo: -5.0e-5 * scale,
            hi: 5.0e-5 * scale,
        },
    );
    declare(
        &mut r,
        "offset",
        1.0e-3,
        Distribution::Uniform {
            lo: -5.0e-5 * scale,
            hi: 5.0e-5 * scale,
        },
    );
    declare(
        &mut r,
        "bore_r",
        0.75e-3,
        Distribution::Normal {
            sigma: 1.0e-5 * scale,
        },
    );
    let thickness = Formula::div(plen("outer_r"), scl(5.0)).expect("Length / Scalar");
    let disc_profile = r.insert(Node::Profile(ProfileProgram {
        loops: vec![
            LoopProgram::Circle {
                centre: [len(0.0), len(0.0)].into(),
                radius: plen("outer_r"),
            }
            .into(),
        ],
        ids: Vec::new(),
        on: None,
    }));
    let disc = r.insert(Node::Extrude {
        profile: disc_profile.into(),
        distance: thickness.clone(),
        slide: editor_core::straight(),
    });
    let bore_profile = r.insert(Node::Profile(ProfileProgram {
        loops: vec![
            LoopProgram::Circle {
                centre: [plen("offset"), len(0.0)].into(),
                radius: plen("bore_r"),
            }
            .into(),
        ],
        ids: Vec::new(),
        on: None,
    }));
    let bore = r.insert(Node::Extrude {
        profile: bore_profile.into(),
        distance: thickness,
        slide: editor_core::straight(),
    });
    // The bore joins the disc's space where it is drawn.
    let bore = r.against(disc, bore, &geom_core::RigidMotion::identity());
    let refs = {
        let ev: editor_core::Evaluation<f64> = editor_core::test_support::evaluate(
            &r.doc,
            None,
            &editor_core::CancelToken::new(),
            &editor_core::EvalOptions::default(),
            tol,
        );
        let env = r.doc.var_env::<f64>();
        let wall = |node: RecipeNodeId| {
            let mut faces = select_where(
                &ev,
                node,
                &Selector::of(NamePat::of_kind(EntityKind::Face)),
                &[GeomPred::SurfaceKind(SurfaceKindSet::just(
                    geom::SurfaceKind::Cylinder,
                ))],
                &env,
                tol,
            )
            .expect("the surface-kind atom is exact");
            faces.sort();
            assert!(!faces.is_empty(), "a circle extrude has a cylindrical wall");
            SitedRef::new(node, faces.remove(0))
        };
        vec![wall(disc), wall(bore)]
    };
    // wall = distance(outer wall, bore wall) = outer_r − offset − bore_r.
    let wall = MeasurePrimitive::Distance { a: 0, b: 1 };
    let measured = r.measure(&[wall], &refs);
    let (measure, measure_value) = (measured.measures[0], measured.outputs[0]);
    let assertion = r.insert(Node::Assertion(editor_core::Claim::Value {
        value: crate::fixture::read_var(&r.doc, measure_value),
        bound: len(2.25e-3 - 1.0e-4),
        relation: editor_core::AssertionRelation::AtLeast,
    }));
    (r.doc, measure, assertion)
}

/// **THE E2E EXERCISE**: R1's annulus driven with the tier on at each
/// rule set, and off — receipts, decisions, the render, the stackup and
/// the assertion, at the real study and two narrower ones.
///
/// EVIDENCE-ONLY.
#[test]
#[ignore = "evidence-only: R1's own end-to-end arc study"]
fn r1_annulus_end_to_end() {
    let tol = Tol::witness();
    for scale in [1.0_f64, 1.0e-3, 1.0e-6] {
        let (doc, measure, assertion) = annulus(scale, tol);
        let analyzed = analyzed_box(&doc, &AnalysisPolicy::default());
        let mut sets: Vec<(&str, SymbolicDials)> =
            vec![("RULES OFF", editor_core::drive::SymbolicDials::rules_off())];
        for (l, r) in variants() {
            sets.push((l, dials(r)));
        }
        for (name, d) in sets {
            let t = Instant::now();
            let v = drive(
                &doc,
                &analyzed,
                &DriveConfig {
                    symbolic: d,
                    max_leaves: 128,
                    ..DriveConfig::default()
                },
                &editor_core::Stop::default(),
                tol,
            );
            let dt = t.elapsed().as_secs_f64();
            match v {
                Err(e) => println!("== scale {scale:e} {name:<12} {dt:>6.1}s: REFUSED {e}"),
                Ok(v) => {
                    println!(
                        "== scale {scale:e} {name:<12} {dt:>6.1}s: receipt={:?} decisions={:?}",
                        v.receipt(),
                        v.decisions()
                    );
                    if scale == 1.0 || name == "RULES OFF" {
                        println!("{}", v.render(&doc, &analyzed));
                    }
                    let stack = editor_core::stackup::stackup(
                        &doc,
                        crate::fixture::output(&doc, measure),
                        &analyzed,
                        &v,
                        None,
                        false,
                        None,
                        &editor_core::Stop::default(),
                        tol,
                    );
                    println!("   stackup: {stack:?}");
                    let a = editor_core::drive::assertion_at(
                        &doc,
                        assertion,
                        v.root(),
                        d,
                        &editor_core::Stop::default(),
                        tol,
                    )
                    .expect("the replay is not stopped");
                    println!("   assertion at the root box: {a:?}");
                }
            }
        }
        // The first refusal at the real box, with the blocking shapes.
        let (shapes, refusal, counts) =
            replay(&doc, &ParamBox::of(&analyzed), SymRules::none(), tol);
        println!(
            "   whole-box replay (none): {counts:?}; first refusal {}",
            short(&refusal)
        );
        let mut seen = BTreeMap::new();
        for s in shapes.iter().filter(|s| {
            matches!(
                s.outcome,
                ShapeOutcome::Indeterminate | ShapeOutcome::Invalid | ShapeOutcome::NumericZero
            )
        }) {
            let n: &mut usize = seen.entry(s.predicate).or_default();
            if *n < 1 {
                *n += 1;
                let f = s.form.as_deref().unwrap_or("-");
                println!(
                    "   [{:?}] {}: {}",
                    s.outcome,
                    s.predicate,
                    f.chars().take(300).collect::<String>()
                );
            }
        }
    }
}
