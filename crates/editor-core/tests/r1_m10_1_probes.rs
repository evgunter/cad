//! **R1 review probes for M10-1** (distributions in the document).
//!
//! Independent consumer suite: every row here derives what the PR
//! CLAIMS from the spec and the ratified design (E1/E2), not from a
//! re-reading of its diff. Written against the public surface only.
//!
//! The sampled rows follow implementer-discipline §8: counterexample
//! searches drawing a fresh seed per run from `test_utils::fuzz` — the
//! one harness every randomized sweep in the tree draws from, logged
//! unconditionally, replayed by `CAD_FUZZ_SEED`, with every count a
//! multiple of `CAD_FUZZ_EFFORT`.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

// `tests/corpus/` is named because the corpus these rows measure is assembled
// there. A marker's own file is implicit; a sibling helper module is not.
test_utils::gated_to![
    "crates/editor-core/src/distribution.rs",
    "crates/editor-core/src/analysis.rs",
    "crates/editor-core/src/measure.rs",
    "crates/geom-core/src/tolerance.rs",
    "crates/topo/src/props.rs",
    "crates/topo/src/props/",
    "crates/editor-core/tests/corpus/",
];

use crate::corpus;

use test_utils::fuzz;

use editor_core::test_support::evaluate;
use editor_core::{
    AnalysisPolicy, CancelToken, DEFAULT_QUANTILE_MASS, Dimension, Distribution, DocEdit,
    DocumentId, EvalOptions, FreeVar, MeasureUnavailable, OffsetInterval, ProfileDoc, VarName,
    analyzed_box, apply, box_mass, tail_mass,
};
use geom_core::Tol;

/// A variable as the free mass doors' refusals speak it.
/// The variable `doc` declares as `name`, or an id it never minted.
fn v(doc: &editor_core::ProfileDoc, name: &str) -> editor_core::VarId {
    doc.var_named(name).unwrap_or(editor_core::VarId::new(0, 0))
}

fn sp(name: &'static str) -> editor_core::SpokenVar {
    editor_core::SpokenVar::new(
        editor_core::VarId::new(0, 0),
        Some(editor_core::VarName::from_static(name)),
    )
}

fn p(name: &'static str) -> VarName {
    VarName::from_static(name)
}

/// An independent oracle for `P(lo <= X <= hi)`, X ~ N(0, sigma²):
/// adaptive Simpson integration of the density — shares no code with
/// the implementation's `libm::erf` route.
fn normal_mass_oracle(sigma: f64, lo: f64, hi: f64) -> f64 {
    let density = |x: f64| {
        let t = x / sigma;
        (-0.5 * t * t).exp() / (sigma * (2.0 * std::f64::consts::PI).sqrt())
    };
    // Clip to ±12σ: the mass beyond is < 1e-32, far below the 1e-9
    // comparisons the consumers below make.
    let a = lo.max(-12.0 * sigma);
    let b = hi.min(12.0 * sigma);
    if a >= b {
        return 0.0;
    }
    let n = 20_000; // even; Simpson error ~ (b-a)^5 / n^4, ample here
    let h = (b - a) / n as f64;
    let mut sum = density(a) + density(b);
    for i in 1..n {
        let x = a + i as f64 * h;
        sum += density(x) * if i % 2 == 1 { 4.0 } else { 2.0 };
    }
    sum * h / 3.0
}

/// CLAIM 4 (accounting honesty), independently derived: for sampled
/// priceable forms and sampled boxes, `box_mass` matches an
/// integration oracle, stays in `[0, 1]`, and complements sum to 1.
#[test]
fn sampled_masses_match_an_independent_integration_oracle() {
    let mut rng = fuzz::start("sampled_masses_match_an_independent_integration_oracle");
    let rounds = fuzz::scaled(40);
    for round in 0..rounds {
        let sigma = rng.range(1e-4, 2.0);
        let (slo, shi) = (-rng.range(0.0, 3.0 * sigma), rng.range(0.0, 3.0 * sigma));
        let (a, b) = {
            let x = rng.range(-4.0 * sigma, 4.0 * sigma);
            let y = rng.range(-4.0 * sigma, 4.0 * sigma);
            (x.min(y), x.max(y))
        };
        // A THUNK, not a string: this runs `scaled(40)` times and the
        // message is wanted only on the round that fails.
        let ctx = || {
            format!(
                "round {round}: sigma {sigma}, sub ({a}, {b}) ({})",
                fuzz::replay()
            )
        };

        // Normal against the oracle.
        let got = box_mass(&sp("x"), &Distribution::Normal { sigma }, (a, b)).expect("priceable");
        let want = normal_mass_oracle(sigma, a, b);
        assert!(
            (got - want).abs() < 1e-9,
            "{}: normal {got} vs {want}",
            ctx()
        );

        // TruncatedNormal against the renormalized oracle.
        let t = Distribution::TruncatedNormal {
            sigma,
            lo: slo,
            hi: shi,
        };
        if shi > slo {
            let got = box_mass(&sp("x"), &t, (a, b)).expect("priceable");
            let denom = normal_mass_oracle(sigma, slo, shi);
            let numer = normal_mass_oracle(sigma, a.max(slo), b.min(shi)).max(0.0);
            let want = if a.max(slo) < b.min(shi) {
                numer / denom
            } else {
                0.0
            };
            assert!(
                (got - want).abs() < 1e-8,
                "{}: truncated ({slo}, {shi}) {got} vs {want}",
                ctx()
            );
        }

        // Uniform against the exact ratio.
        let u = Distribution::Uniform { lo: slo, hi: shi };
        if shi > slo {
            let got = box_mass(&sp("x"), &u, (a, b)).expect("priceable");
            let overlap = (b.min(shi) - a.max(slo)).max(0.0);
            let want = overlap / (shi - slo);
            assert!(
                (got - want).abs() < 1e-12,
                "{}: uniform ({slo}, {shi}) {got} vs {want}",
                ctx()
            );
        }

        // Complements: mass(sub) + mass(left of sub) + mass(right of
        // sub) = 1 for every priceable form (BIG covers any support
        // drawn above; the normal's residue beyond it is < 1e-300).
        const BIG: f64 = 1e9;
        for dist in [
            Distribution::Normal { sigma },
            Distribution::Uniform { lo: slo, hi: shi },
            t,
        ] {
            if matches!(
                dist,
                Distribution::Uniform { lo, hi } | Distribution::TruncatedNormal { lo, hi, .. }
                if hi <= lo
            ) {
                continue;
            }
            let inside = box_mass(&sp("x"), &dist, (a, b)).expect("priceable");
            let left = box_mass(&sp("x"), &dist, (-BIG, a)).expect("priceable");
            let right = box_mass(&sp("x"), &dist, (b, BIG)).expect("priceable");
            // The seam points a and b are each counted twice by the
            // three closed intervals; a continuous density puts zero
            // mass on a point, so the sum is still 1.
            assert!(
                (inside + left + right - 1.0).abs() < 1e-9,
                "{}: {dist:?} partition {inside} + {left} + {right}",
                ctx()
            );
        }
    }
}

/// CLAIM 4: `TruncatedNormal`'s tail on its own support is EXACTLY
/// zero — `==`, not "small" — across sampled supports and sigmas.
#[test]
fn truncated_normal_tail_is_exactly_zero_on_its_own_support() {
    let mut rng = fuzz::start("truncated_normal_tail_is_exactly_zero_on_its_own_support");
    for round in 0..fuzz::scaled(50) {
        let sigma = rng.range(1e-6, 10.0);
        let lo = -rng.range(0.0, 5.0 * sigma);
        let hi = rng.range(f64::MIN_POSITIVE, 5.0 * sigma);
        let dist = Distribution::TruncatedNormal { sigma, lo, hi };
        assert_eq!(
            tail_mass(&sp("t"), &dist, &OffsetInterval { lo, hi }),
            Ok(0.0),
            "round {round}: sigma {sigma} support ({lo}, {hi}) ({})",
            fuzz::replay()
        );
    }
}

/// CLAIM 4: the Band answers ONLY on the overlap topologies where
/// every measure consistent with it agrees, enumerated exhaustively —
/// an enumeration, not a fuzz (implementer-discipline §8).
#[test]
fn band_answers_are_exactly_the_measure_free_ones() {
    let band = Distribution::Band { lo: -1.0, hi: 1.0 };
    let cases: [(f64, f64, Option<f64>); 9] = [
        (-3.0, -2.0, Some(0.0)), // disjoint left
        (2.0, 3.0, Some(0.0)),   // disjoint right
        (-3.0, 3.0, Some(1.0)),  // strictly covers
        (-1.0, 1.0, Some(1.0)),  // exactly the support
        (-3.0, -1.0, None),      // touches at lo: an atom could sit there
        (1.0, 3.0, None),        // touches at hi
        (-3.0, 0.0, None),       // partial from the left
        (0.0, 3.0, None),        // partial from the right
        (-0.5, 0.5, None),       // strictly inside
    ];
    for (a, b, expected) in cases {
        let got = box_mass(&sp("bore"), &band, (a, b));
        match expected {
            Some(v) => assert_eq!(got, Ok(v), "({a}, {b})"),
            None => assert_eq!(
                got,
                Err(MeasureUnavailable::BandHasNoMeasure { param: sp("bore") }),
                "({a}, {b}) is shape-dependent and must refuse"
            ),
        }
        // tail_mass agrees door-for-door where the interval is one an
        // analyzed box can be (lo <= 0 <= hi).
        if a <= 0.0 && b >= 0.0 {
            let tail = tail_mass(&sp("bore"), &band, &OffsetInterval { lo: a, hi: b });
            match expected {
                Some(v) => assert_eq!(tail, Ok(1.0 - v), "tail over ({a}, {b})"),
                None => assert!(tail.is_err(), "tail over ({a}, {b}) must refuse"),
            }
        }
    }
}

/// CLAIM re the bisection: deterministic (bit-identical across calls),
/// monotone in the requested mass, and the box it draws actually holds
/// at least (within an ulp's worth of scaling) the requested mass.
#[test]
fn the_quantile_box_is_deterministic_monotone_and_covers_its_mass() {
    let mut rng = fuzz::start("the_quantile_box_is_deterministic_monotone_and_covers_its_mass");
    let dist = Distribution::Normal { sigma: 1.0 };
    let doc = {
        let doc = ProfileDoc::empty(DocumentId::derive("r1-quantile"), Tol::witness());
        apply(
            &doc,
            &DocEdit::DeclareVar {
                name: p("n"),
                def: editor_core::VarDecl::Free(FreeVar::continuous_with(
                    Dimension::Length,
                    0.0,
                    dist,
                )),
            },
            Tol::witness(),
        )
        .expect("applies")
        .doc
    };
    let hi_for = |mass: f64| {
        let policy = AnalysisPolicy::new(mass).expect("valid mass");
        analyzed_box(&doc, &policy)
            .get(v(&doc, "n"))
            .expect("axis")
            .offsets
            .hi
    };
    let mut masses: Vec<f64> = (0..fuzz::scaled(20))
        .map(|_| rng.range(1e-6, 1.0 - 1e-12))
        .collect();
    masses.push(DEFAULT_QUANTILE_MASS);
    masses.sort_by(f64::total_cmp);
    let mut prev: Option<(f64, f64)> = None;
    for &mass in &masses {
        let z1 = hi_for(mass);
        let z2 = hi_for(mass);
        assert_eq!(
            z1.to_bits(),
            z2.to_bits(),
            "same request, same box, bit for bit (mass {mass}) ({})",
            fuzz::replay()
        );
        let covered = box_mass(&sp("n"), &dist, (-z1, z1)).expect("priced");
        assert!(
            covered >= mass - 1e-12,
            "box for mass {mass} covers only {covered} ({})",
            fuzz::replay()
        );
        if let Some((pm, pz)) = prev {
            assert!(
                z1 >= pz,
                "monotone: mass {pm} -> {pz}, mass {mass} -> {z1} ({})",
                fuzz::replay()
            );
        }
        prev = Some((mass, z1));
    }
}

/// CLAIM 5: `bit_eq` and the document diff both see the new field —
/// every pair of DIFFERENT annotations (all four forms, `None`
/// included, both orders) on an otherwise identical parameter is
/// unequal and diffs as a param change.
#[test]
fn every_annotation_pair_is_visible_to_bit_eq_and_diff() {
    let annotations: [Option<Distribution>; 6] = [
        None,
        Some(Distribution::Band { lo: -0.1, hi: 0.1 }),
        Some(Distribution::Uniform { lo: -0.1, hi: 0.1 }),
        Some(Distribution::Normal { sigma: 0.1 }),
        Some(Distribution::TruncatedNormal {
            sigma: 0.1,
            lo: -0.1,
            hi: 0.1,
        }),
        // Same form as [3], different bits: the depth beyond the tag.
        Some(Distribution::Normal { sigma: 0.2 }),
    ];
    let doc_for = |ann: Option<Distribution>| {
        let doc = ProfileDoc::empty(DocumentId::derive("r1-bit-eq"), Tol::witness());
        let value = match ann {
            None => FreeVar::continuous(Dimension::Length, 1.0),
            Some(d) => FreeVar::continuous_with(Dimension::Length, 1.0, d),
        };
        apply(
            &doc,
            &DocEdit::DeclareVar {
                name: p("q"),
                def: editor_core::VarDecl::Free(value),
            },
            Tol::witness(),
        )
        .expect("applies")
        .doc
    };
    for (i, a) in annotations.iter().enumerate() {
        for (j, b) in annotations.iter().enumerate() {
            let (da, db) = (doc_for(*a), doc_for(*b));
            let same = i == j;
            assert_eq!(
                da.bit_eq(&db),
                same,
                "annotations {a:?} vs {b:?}: bit_eq must be {same}"
            );
            let diff = da.diff(&db);
            // A declare mints from the variable's kind alone, so both
            // documents hold ONE variable `q`, and its definition moved.
            let q = da.var_named("q").expect("declared");
            assert_eq!(db.var_named("q"), Some(q), "one identity either way");
            assert_eq!(
                diff.vars,
                if same { vec![] } else { vec![q] },
                "annotations {a:?} vs {b:?}: diff"
            );
        }
    }
}

/// CLAIM 1 (zero evaluation impact), the memo half: a
/// DISTRIBUTION-ONLY edit to the corpus's parametric document reuses
/// EVERY node of the prior evaluation — it invalidates nothing.
#[test]
fn a_distribution_only_edit_invalidates_no_memoized_evaluation() {
    let d = corpus::plate_param::document();
    let full = corpus::eval::<f64>(&d.doc);
    assert!(corpus::failures(&full).is_empty(), "corpus doc is green");
    let annotated = apply(
        &d.doc,
        &DocEdit::DefineVar {
            var: p(corpus::plate_param::HOLE_R).into(),
            def: editor_core::VarDecl::Free(FreeVar::continuous_with(
                Dimension::Length,
                corpus::plate_param::HOLE_R_VALUE,
                Distribution::Normal { sigma: 1e-4 },
            )),
            fresh: Vec::new(),
        },
        Tol::witness(),
    )
    .expect("a distribution-only edit applies")
    .doc;
    let after = evaluate::<f64>(
        &annotated,
        Some(&full),
        &CancelToken::new(),
        &EvalOptions::default(),
        Tol::witness(),
    );
    assert!(corpus::failures(&after).is_empty(), "still green");
    assert_eq!(
        (after.recomputed, after.reused),
        (0, d.doc.len()),
        "a distribution edit recomputes NOTHING: same nominal, same keys"
    );
    // And the headline geometry is bit-identical.
    let result = d.result.expect("plate_param has a headline body");
    let (before_body, after_body) = (
        corpus::body_of(&full, result),
        corpus::body_of(&after, result),
    );
    let (mb, ma) = (
        topo::mass_properties(
            &topo::test_support::finished(
                "the measured body",
                topo::Body::clone(&before_body),
                Tol::witness(),
            ),
            Tol::witness(),
            topo::test_support::pinned_resolution(Tol::witness()),
        )
        .expect("props"),
        topo::mass_properties(
            &topo::test_support::finished(
                "the measured body",
                topo::Body::clone(&after_body),
                Tol::witness(),
            ),
            Tol::witness(),
            topo::test_support::pinned_resolution(Tol::witness()),
        )
        .expect("props"),
    );
    assert_eq!(mb.enclosure.volume.to_bits(), ma.enclosure.volume.to_bits());
    assert_eq!(
        mb.enclosure.surface_area.to_bits(),
        ma.enclosure.surface_area.to_bits()
    );
}

/// CLAIM 1, the environment half at BOTH ends of a doc's life: the
/// param env never differs, and a distribution-only edit round-tripped
/// through persistence still evaluates to the same environment.
#[test]
fn the_var_env_is_blind_to_annotations_even_after_a_round_trip() {
    let plain = {
        let doc = ProfileDoc::empty(DocumentId::derive("r1-env"), Tol::witness());
        apply(
            &doc,
            &DocEdit::DeclareVar {
                name: p("d"),
                def: editor_core::VarDecl::Free(FreeVar::continuous(Dimension::Angle, 0.25)),
            },
            Tol::witness(),
        )
        .expect("applies")
        .doc
    };
    let annotated = {
        let doc = ProfileDoc::empty(DocumentId::derive("r1-env"), Tol::witness());
        apply(
            &doc,
            &DocEdit::DeclareVar {
                name: p("d"),
                def: editor_core::VarDecl::Free(FreeVar::continuous_with(
                    Dimension::Angle,
                    0.25,
                    Distribution::Uniform {
                        lo: -0.01,
                        hi: 0.02,
                    },
                )),
            },
            Tol::witness(),
        )
        .expect("applies")
        .doc
    };
    assert_eq!(
        plain.var_env::<f64>().bindings,
        annotated.var_env::<f64>().bindings
    );
    let text = editor_core::save(&annotated, Tol::witness()).expect("saves");
    let back = editor_core::load(&text, Tol::witness()).expect("loads");
    assert_eq!(
        plain.var_env::<f64>().bindings,
        back.var_env::<f64>().bindings,
        "the annotation survives the file, the environment never sees it"
    );
}

/// CLAIM 3 hardening: `analyzed_box` + `tail_mass` compose over a
/// MIXED document (all four forms + fixed + count) without a refusal
/// anywhere a measure exists, and the box's axes are exactly the
/// continuous params.
#[test]
fn a_mixed_document_analyzes_end_to_end() {
    let mut doc = ProfileDoc::empty(DocumentId::derive("r1-mixed"), Tol::witness());
    let sets: [(&str, FreeVar); 6] = [
        (
            "band",
            FreeVar::continuous_with(
                Dimension::Length,
                1.0,
                Distribution::Band { lo: -0.1, hi: 0.1 },
            ),
        ),
        (
            "uniform",
            FreeVar::continuous_with(
                Dimension::Length,
                2.0,
                Distribution::Uniform { lo: -0.2, hi: 0.05 },
            ),
        ),
        (
            "normal",
            FreeVar::continuous_with(Dimension::Scalar, 0.5, Distribution::Normal { sigma: 0.01 }),
        ),
        (
            "truncated",
            FreeVar::continuous_with(
                Dimension::Angle,
                0.1,
                Distribution::TruncatedNormal {
                    sigma: 0.05,
                    lo: -0.1,
                    hi: 0.1,
                },
            ),
        ),
        ("fixed", FreeVar::continuous(Dimension::Length, 3.0)),
        ("count", FreeVar::Count { value: 6 }),
    ];
    for (name, value) in sets {
        doc = apply(
            &doc,
            &DocEdit::DeclareVar {
                name: p(name),
                def: editor_core::VarDecl::Free(value),
            },
            Tol::witness(),
        )
        .expect("applies")
        .doc;
    }
    let b = analyzed_box(&doc, &AnalysisPolicy::default());
    assert_eq!(
        b.params().len(),
        4,
        "four toleranced axes; the untoleranced length and the count are constants"
    );
    assert_eq!(b.varying().count(), 4, "four declared variable");
    for (name, axis) in b.params() {
        let Some(dist) = axis.distribution else {
            assert!(axis.offsets.is_fixed());
            continue;
        };
        let tail = tail_mass(&b.spoken(*name), &dist, &axis.offsets)
            .expect("every analyzed box is priceable");
        match dist {
            Distribution::Normal { .. } => assert!(tail > 0.0 && tail < 0.005),
            _ => assert_eq!(tail, 0.0, "{name:?}: bounded forms leave nothing out"),
        }
    }
}
