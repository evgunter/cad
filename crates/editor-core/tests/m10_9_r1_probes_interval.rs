//! **R1's independent probes of M10-9 at document scale** — the
//! registered-identity door driven on documents the unit did not
//! measure, and the walk of refusals past the plate's ceiling.
//!
//! EVERY ROW IS EVIDENCE-ONLY (`#[ignore]`d, prints; the D13 bit row is
//! the one exception and it asserts) — implementer-discipline §8. Run:
//!
//! ```sh
//! cargo test -p editor-core --test all -- \
//!   m10_9_r1_probes_interval:: --ignored --nocapture
//! ```
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
#![allow(dead_code)]

use std::time::Instant;

use editor_core::analysis::{AnalysisPolicy, ParamBox, analyzed_box};
use editor_core::drive::{DriveConfig, drive};
use editor_core::{
    Dimension, Distribution, DocEdit, EntityKind, Formula, FreeVar, GeomPred, LoopProgram,
    MeasurePrimitive, NamePat, Node, ProfileDoc, ProfileProgram, RecipeNodeId, Selector, SitedRef,
    SurfaceKindSet, UnitSym, VarName, select_where,
};
use geom_core::{SymRules, Tol};

use crate::fixture::{Recorder, len, scl};
use crate::m10_8_arc_family_interval::replay;
use crate::m10_8_harness::{ceiling, certifies_whole, dials};

/// The two rule sets this unit is a differential between.
fn rows() -> [(&'static str, SymRules); 2] {
    [
        ("door OFF", SymRules::shipped_without_the_door()),
        ("door ON ", SymRules::shipped()),
    ]
}

/// **D13 — `Curve3::circle_at` is the old `eval` arm, bit for bit.**
/// The delegation is only sound for the value channel if the
/// association did not change; this asserts it at `f64` and at
/// `Interval`.
#[test]
fn r1_circle_at_and_eval_agree_bit_for_bit() {
    use geom::Curve3;
    use geom_core::interval::Interval;
    use geom_core::{Point3, Vec3};
    let cases = [
        (
            0.3_f64, 0.7, -1.1, 0.0, 0.0, 1.0, 2.75, 0.6, 0.8, 0.0, 1.234,
        ),
        (-3.5, 0.25, 7.0, 0.0, 1.0, 0.0, 0.125, 0.0, 0.0, 1.0, -0.77),
        (
            1e3,
            -1e-3,
            5.0,
            0.0,
            0.0,
            -1.0,
            1e-4,
            1.0,
            0.0,
            0.0,
            core::f64::consts::PI,
        ),
    ];
    for (cx, cy, cz, ax, ay, az, r, ux, uy, uz, t) in cases {
        let c = Point3::new(cx, cy, cz);
        let a = Vec3::new(ax, ay, az);
        let u = Vec3::new(ux, uy, uz);
        let door = Curve3::circle_at(&geom::Frame::new(c, a, u), geom_core::Size::fixture(r), t);
        let via = Curve3::circle(c, a, geom_core::Size::fixture(r), u).eval(t);
        assert_eq!(
            (door.x.to_bits(), door.y.to_bits(), door.z.to_bits()),
            (via.x.to_bits(), via.y.to_bits(), via.z.to_bits()),
            "f64 at t={t}"
        );
        let iv = |v: f64| Interval::from_bounds(v, v);
        let ci = Point3::new(iv(cx), iv(cy), iv(cz));
        let ai = Vec3::new(iv(ax), iv(ay), iv(az));
        let ui = Vec3::new(iv(ux), iv(uy), iv(uz));
        let door_i = Curve3::circle_at(
            &geom::Frame::new(ci, ai, ui),
            geom_core::Size::fixture(iv(r)),
            iv(t),
        );
        let via_i = Curve3::circle(ci, ai, geom_core::Size::fixture(iv(r)), ui).eval(iv(t));
        assert_eq!(
            format!("{:?}{:?}{:?}", door_i.x, door_i.y, door_i.z),
            format!("{:?}{:?}{:?}", via_i.x, via_i.y, via_i.z),
            "Interval at t={t}"
        );
    }
}

/// **THE OVER-BAND SET PAST THE PLATE'S CEILING** (claim 3): at a
/// ladder of scales above the measured ceiling, every predicate over
/// the band with its enclosure, door open and shut. The question this
/// answers is whether the tail past the door is more identity-shaped
/// residuals or a real margin. The name a drive stops on is not
/// printed: at any of these scales it is evaluation order.
#[test]
#[ignore = "evidence-only: the plate's refusal walk above its ceiling"]
fn r1_the_refusal_walk_past_the_plates_ceiling() {
    let tol = Tol::witness();
    let eps = tol.eps();
    for mult in [1.0_f64, 2.0, 4.0, 16.0, 64.0, 256.0, 1024.0] {
        let s = 7.787e2 * eps * mult;
        let doc = crate::m10_7_plate::plate(5.0e-5 * s, 1.0e-5 * s, tol).0;
        let analyzed = analyzed_box(&doc, &AnalysisPolicy::default());
        let box_ = ParamBox::of(&analyzed);
        for (label, r) in rows() {
            let (shapes, _, counts) = replay(&doc, &box_, r, tol);
            println!(
                "   x{mult:<7} {label}: sym={} num={}\n{}",
                counts.symbolic,
                counts.numeric,
                crate::m10_8_harness::render_over_band(&crate::m10_8_harness::over_band_set(
                    &shapes
                ))
            );
        }
    }
}

/// **The plate's ceiling, bisected here** (claim 3), door on and off, so
/// the PR's `[7.787e2, 7.817e2]·ε` is a number this review took rather
/// than one it read.
#[test]
#[ignore = "evidence-only: R1's own bisection of the plate ceiling"]
fn r1_the_plate_ceiling_bisected_both_ways() {
    let tol = Tol::witness();
    let eps = tol.eps();
    let at = |s: f64| crate::m10_7_plate::plate(5.0e-5 * s, 1.0e-5 * s, tol).0;
    for (label, r) in rows() {
        let (lo, hi, per) = ceiling(&at, r, tol, 1.0e2 * eps, 1.0e4 * eps, 12);
        println!(
            "   plate {label}: [{:.4e}, {:.4e}]·eps ({per:.2}s/probe)",
            lo / eps,
            hi / eps
        );
    }
}

// ---------------------------------------------------------------- e2e

/// **R1's OWN arc-bearing document**: a disc with a five-arc split bore
/// (`LoopProgram::CircleSplit`, `n = 5`) — five swept arc carriers per
/// wall instead of one seamless circle, which is the registrant's own
/// site five times over, and no other M10 fixture authors it.
///
/// Study: the bore radius Normal (σ), the bore's offset and the outer
/// radius Uniform (±), all scaled together, so a ceiling is a multiple
/// of a study a user would ask for.
pub(crate) fn split_bore_disc(scale: f64, tol: Tol) -> (ProfileDoc, RecipeNodeId, RecipeNodeId) {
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
        6.0e-3,
        Distribution::Uniform {
            lo: -5.0e-5 * scale,
            hi: 5.0e-5 * scale,
        },
    );
    declare(
        &mut r,
        "offset",
        1.5e-3,
        Distribution::Uniform {
            lo: -5.0e-5 * scale,
            hi: 5.0e-5 * scale,
        },
    );
    declare(
        &mut r,
        "bore_r",
        2.0e-3,
        Distribution::Normal {
            sigma: 1.0e-5 * scale,
        },
    );
    let thickness = Formula::div(plen("outer_r"), scl(4.0)).expect("Length / Scalar");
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
            LoopProgram::CircleSplit {
                centre: [plen("offset"), len(0.0)].into(),
                radius: plen("bore_r"),
                n: 5,
                phase: Formula::zero(Dimension::Angle),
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
            assert!(!faces.is_empty(), "an arc wall is cylindrical: {node:?}");
            SitedRef::new(node, faces.remove(0))
        };
        vec![wall(disc), wall(bore)]
    };
    let web = MeasurePrimitive::Distance { a: 0, b: 1 };
    let measured = r.measure(&[web], &refs);
    let (measure, measure_value) = (measured.measures[0], measured.outputs[0]);
    let assertion = r.insert(Node::Assertion(editor_core::Claim::Value {
        value: crate::fixture::read_var(&r.doc, measure_value),
        bound: len(2.0e-3),
        relation: editor_core::AssertionRelation::AtLeast,
    }));
    (r.doc, measure, assertion)
}

/// **THE E2E EXERCISE**: R1's split-bore disc driven with the door open
/// and shut at three scales — receipt, decisions, the human render's
/// door line, the stackup and the assertion, plus the first refusal at
/// the real box and its ceiling.
#[test]
#[ignore = "evidence-only: R1's own end-to-end arc study, door on and off"]
fn r1_split_bore_disc_end_to_end() {
    let tol = Tol::witness();
    let eps = tol.eps();
    for scale in [1.0_f64, 1.0e2 * eps, 1.0e-4] {
        let (doc, measure, assertion) = split_bore_disc(scale, tol);
        let analyzed = analyzed_box(&doc, &AnalysisPolicy::default());
        for (label, r) in rows() {
            let t = Instant::now();
            let v = drive(
                &doc,
                &analyzed,
                &DriveConfig {
                    symbolic: dials(r),
                    max_leaves: 32,
                    ..DriveConfig::default()
                },
                &editor_core::Stop::default(),
                tol,
            );
            let dt = t.elapsed().as_secs_f64();
            match v {
                Err(e) => println!("== scale {scale:e} {label} {dt:>6.1}s: REFUSED {e}"),
                Ok(v) => {
                    println!(
                        "== scale {scale:e} {label} {dt:>6.1}s: receipt={:?} decisions={:?}",
                        v.receipt(),
                        v.decisions()
                    );
                    for line in v.render(&doc, &analyzed).to_string().lines().filter(|l| {
                        l.contains("registered") || l.contains("symbolic") || l.contains("certif")
                    }) {
                        println!("      render| {line}");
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
                    println!("      stackup {stack:?}");
                    let a = editor_core::drive::assertion_at(
                        &doc,
                        assertion,
                        v.root(),
                        dials(r),
                        &editor_core::Stop::default(),
                        tol,
                    )
                    .expect("the replay is not stopped");
                    println!("      assertion {a:?}");
                }
            }
        }
        let (shapes, _, counts) = replay(&doc, &ParamBox::of(&analyzed), SymRules::shipped(), tol);
        println!(
            "   whole-box replay (door ON): {counts:?}\n{}",
            crate::m10_8_harness::render_over_band(&crate::m10_8_harness::over_band_set(&shapes))
        );
    }
    // And the ceiling, both ways.
    let at = |s: f64| split_bore_disc(s, tol).0;
    for (label, r) in rows() {
        let (lo, hi, per) = ceiling(&at, r, tol, 1.0e0 * eps, 1.0e5 * eps, 10);
        println!(
            "   split_bore_disc {label}: [{:.4e}, {:.4e}]·eps ({per:.2}s/probe)",
            lo / eps,
            hi / eps
        );
    }
}

/// **The value-channel differential on a document the unit never
/// measured** (claim 1 and 6): the same drive, door on and off, with
/// every line but the receipt's decision line compared.
#[test]
#[ignore = "evidence-only: R1's differential on its own document"]
fn r1_the_door_moves_no_bit_on_r1s_document() {
    let tol = Tol::witness();
    let eps = tol.eps();
    for scale in [1.0e2 * eps, 1.0e-4] {
        let (doc, _, _) = split_bore_disc(scale, tol);
        let analyzed = analyzed_box(&doc, &AnalysisPolicy::default());
        let run = |r: SymRules| {
            drive(
                &doc,
                &analyzed,
                &DriveConfig {
                    max_leaves: 8,
                    symbolic: dials(r),
                    ..DriveConfig::default()
                },
                &editor_core::Stop::default(),
                tol,
            )
            .map(|v| v.serialize())
        };
        let (open, shut) = (
            run(SymRules::shipped()),
            run(SymRules::shipped_without_the_door()),
        );
        match (open, shut) {
            (Ok(o), Ok(s)) => {
                let strip = |t: &str| {
                    t.lines()
                        .filter(|l| !l.starts_with("decisions "))
                        .collect::<Vec<_>>()
                        .join("\n")
                };
                println!(
                    "   scale {scale:e}: identical off the receipt line = {}; receipt moved = {}",
                    strip(&o) == strip(&s),
                    o != s
                );
                for l in o.lines().filter(|l| l.starts_with("decisions ")) {
                    println!("      open| {l}");
                }
                for l in s.lines().filter(|l| l.starts_with("decisions ")) {
                    println!("      shut| {l}");
                }
            }
            (o, s) => println!("   scale {scale:e}: open={o:?} shut={s:?}"),
        }
    }
}

/// **THE ORDER ARTEFACT, in one table** — R1's row, re-cut on what it
/// measured rather than on what it set out to check.
///
/// It prints the pad's blocked-predicate SET at 1×, 2× and 8× its
/// ceiling, door open and shut, beside the single predicate the drive
/// reports as its first refusal. The two disagree, and that is the
/// finding: at 1× exactly one predicate is over the band
/// (`geom_brep::CertifyRead::MappedSource`); at 2× a second joins it, and
/// which of them a drive names is evaluation ORDER — validation runs
/// before certification — not which one bounds the document. M10-9's
/// first cut read the refusal at 2× and reported `profile::Gate::LineSpan` as the
/// pad's bound; it is not, and neither is `profile::Gate::CarrierLineCircle`
/// (`work/blend/fillet-tangency-is-not-the-constructors-node` measures
/// that one directly, by passing it).
#[test]
#[ignore = "evidence-only: the pad's over-band set at multiples of its ceiling"]
fn r1_the_pads_over_band_set_at_multiples_of_its_ceiling() {
    let tol = Tol::witness();
    let eps = tol.eps();
    for mult in [1.0_f64, 2.0, 8.0] {
        let doc = crate::m10_8_r2_probes_interval::pad(2.083e3 * eps * mult, tol).0;
        let analyzed = analyzed_box(&doc, &AnalysisPolicy::default());
        for (label, r) in rows() {
            let (shapes, _, counts) = replay(&doc, &ParamBox::of(&analyzed), r, tol);
            println!(
                "   pad x{mult} {label}: sym={}\n{}",
                counts.symbolic,
                crate::m10_8_harness::render_over_band(&crate::m10_8_harness::over_band_set(
                    &shapes
                ))
            );
        }
        println!(
            "      certifies_whole open={} shut={}",
            certifies_whole(&doc, SymRules::shipped(), tol),
            certifies_whole(&doc, SymRules::shipped_without_the_door(), tol)
        );
    }
}
