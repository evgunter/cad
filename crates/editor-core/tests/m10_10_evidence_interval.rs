//! **M10-10's measurement bench** — the form-level mechanism (rule D:
//! trig of `atan` made exact; rules A/B per node made affordable) on
//! the five documents, read the way M10's closed
//! `first-refusal-at-twice-the-ceiling-is-an-order-artefact`
//! prescribes: a bound is the OVER-BAND SET at ceiling + δ, never the
//! first name a drive reports at a multiple of the ceiling.
//!
//! Every row here is an `#[ignore]`d evidence probe that prints and
//! asserts nothing a gate could read (implementer-discipline §8); the
//! positive pins live in `m10_10_pins_interval.rs`. Run them:
//!
//! ```sh
//! cargo test -p editor-core --test all -- \
//!   m10_10_evidence_interval:: --ignored --nocapture --test-threads 1
//! ```
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::BTreeMap;

use editor_core::ProfileDoc;
use editor_core::analysis::{AnalysisPolicy, ParamBox, analyzed_box};
use geom_core::sym::report::{DecisionShape, ShapeOutcome};
use geom_core::{SymRules, Tol};

use crate::m10_8_harness::{distinct_atoms, nominal_box};

/// The retry ladder the env-driven rows run: `CAD_M10_10_RETRY=default`
/// is the drive's shipped ladder (`editor_core::drive::DEFAULT_SYM_RETRY`),
/// `ring_512` one retry at a 512-bit ring, unset or `none` is one attempt
/// per rung (`SymRetry::none()`).
fn retry_from_env() -> geom_core::SymRetry {
    match std::env::var("CAD_M10_10_RETRY").as_deref() {
        Err(_) | Ok("none") => geom_core::SymRetry::none(),
        Ok("default") => editor_core::drive::DEFAULT_SYM_RETRY,
        // One retry at a wider ring and nothing else: whether a decision
        // the first attempt leaves numeric on a `Coefficient` freeze is
        // the ring's width and not a missing rule.
        Ok("ring_512") => geom_core::SymRetry {
            bits: Some(512),
            ..geom_core::SymRetry::none()
        },
        Ok(other) => panic!("unknown retry {other:?}: none | default | ring_512"),
    }
}

/// One replay at `Sym<Interval>` under `rules` and the ladder
/// [`retry_from_env`] names.
fn replay(
    doc: &ProfileDoc,
    box_: &ParamBox,
    rules: SymRules,
    tol: Tol,
) -> (Vec<DecisionShape>, Option<String>, geom_core::SymCounts) {
    crate::m10_8_arc_family_interval::replay_retried(doc, box_, rules, retry_from_env(), tol)
}

/// A named study: a document as a function of the SCALE of its real
/// study, so a ceiling is a multiple of the study a user would ask for.
type NamedStudy = (&'static str, Box<dyn Fn(f64) -> ProfileDoc>);

/// The five documents M10-9 measured, at the same scales, and the
/// three that author an arc at a bulge other than the circle kernel's
/// `1`: R1's circular-segment boss (a literal `bulge = 2`, a major
/// arc) and R2's D-tab twice (`bulge = 0.4` as a literal, and as a
/// document parameter). The fixtures stay beside the probe rows that
/// own them; this list is the index every env-driven row here reads
/// by name (`CAD_M10_10_DOC`, `CAD_M10_10_DOCS`), and the default set
/// the over-band rows run. The two dyadic CONTROLS are [`controls`],
/// reachable by name only.
fn documents(tol: Tol) -> Vec<NamedStudy> {
    vec![
        (
            "two_hole_plate",
            Box::new(move |s: f64| crate::m10_7_plate::plate(5.0e-5 * s, 1.0e-5 * s, tol).0)
                as Box<dyn Fn(f64) -> ProfileDoc>,
        ),
        (
            "r2_filleted_bracket",
            Box::new(move |s: f64| crate::m10_7_r2_probes_interval::bracket(s, tol).0),
        ),
        (
            "r1_annulus",
            Box::new(move |s: f64| crate::m10_8_r1_probes_interval::annulus(s, tol).0),
        ),
        (
            "r2_rounded_pad",
            Box::new(move |s: f64| crate::m10_8_r2_probes_interval::pad(s, tol).0),
        ),
        (
            "r2_link",
            Box::new(move |s: f64| crate::m10_9_r2_probes_interval::link(s, tol).0),
        ),
        (
            "r1_segment_boss",
            Box::new(move |s: f64| crate::m10_10_r1_probes_interval::segment_boss(s, tol).0),
        ),
        (
            "r2_d_tab_literal",
            Box::new(move |s: f64| crate::m10_10_r2_probes_interval::d_tab(s, false, tol).0),
        ),
        (
            "r2_d_tab_parameter",
            Box::new(move |s: f64| crate::m10_10_r2_probes_interval::d_tab(s, true, tol).0),
        ),
    ]
}

/// The dyadic-bulge CONTROLS (`d_tab_at`'s docs): the D-tab at `bulge
/// = 0.5`, literal and parameter, whose sagitta coefficients fit the
/// ring, so what stands there is the sign alone. Not in [`documents`]:
/// the parameter control's whole-box replay costs ~8 s a probe in a
/// dev build, so the over-band rows take them only by name
/// (`CAD_M10_10_DOCS=r2_d_tab_parameter_dyadic`).
fn controls(tol: Tol) -> Vec<NamedStudy> {
    vec![
        (
            "r2_d_tab_literal_dyadic",
            Box::new(move |s: f64| {
                crate::m10_10_r2_probes_interval::d_tab_at(s, false, 0.5, tol).0
            }),
        ),
        (
            "r2_d_tab_parameter_dyadic",
            Box::new(move |s: f64| crate::m10_10_r2_probes_interval::d_tab_at(s, true, 0.5, tol).0),
        ),
    ]
}

/// The named study `CAD_M10_10_DOC` selects (default the plate), from
/// [`documents`] or [`controls`].
fn document_from_env(tol: Tol) -> NamedStudy {
    let name = std::env::var("CAD_M10_10_DOC").unwrap_or_else(|_| "two_hole_plate".into());
    documents(tol)
        .into_iter()
        .chain(controls(tol))
        .find(|(n, _)| *n == name)
        .unwrap_or_else(|| panic!("no document {name:?}"))
}

/// The four identity residuals the staged walk names, in its order.
const THE_FOUR: [geom_core::Predicate; 4] = [
    geom_brep::CertifyRead::MappedSource.erased(),
    geom_brep::CertifyRead::OnSurface2.erased(),
    geom_brep::EnvelopeRead::MapResidual.erased(),
    geom_brep::CertifyRead::WitnessOnSurface2.erased(),
];

/// The atom KINDS a rendered form carries, counted by name.
fn atoms_of(rendered: &str) -> BTreeMap<&'static str, usize> {
    let mut out = BTreeMap::new();
    let count = |kind: &str| rendered.matches(kind).count();
    for (name, n) in [
        ("sin", count("sin(")),
        ("cos", count("cos(")),
        // `tan(` is a suffix of `atan(`, so `atan(` matches are
        // subtracted; `atan(` never matches inside `atan2(` (the `2`
        // sits between), so nothing is subtracted there — the first
        // cut subtracted it anyway and the column underflowed to
        // 18446744073709548540 on the pad (R1 MIN-4, R2 m4).
        ("tan", count("tan(") - count("atan(")),
        ("atan", count("atan(")),
        ("atan2", count("atan2(")),
        ("sqrt", count("sqrt(")),
        ("abs", count("abs(")),
    ] {
        if n > 0 {
            out.insert(name, n);
        }
    }
    out
}

/// **§1 — THE RESIDUALS, RENDERED**, at one document's NOMINAL
/// (`CAD_M10_10_DOC`, default the plate) under the chosen tier
/// (`CAD_M10_10_RULES`): every decide site decides at a point, so this
/// is where every residual's form is built. Per predicate the outcome
/// split, and for the staged walk's four plus every other predicate
/// that kept a residual NUMERIC with a form, the first rendered forms
/// — PLAIN beside EARLY (A0 folded, the walk rule D runs in) — with
/// their sizes and the atom kinds each carries, and the DAG below each
/// explained to `CAD_M10_10_EXPLAIN` levels.
#[test]
#[ignore = "evidence-only: renders one document's identity residuals at the nominal"]
fn m10_10_the_four_residuals_rendered_at_the_nominal() {
    let tol = Tol::witness();
    let rules = rules_from_env();
    // `CAD_M10_10_EXPLAIN=<levels>` renders the DAG below each shown
    // residual to that depth, naming the node the early walk froze.
    geom_core::sym::report::explain_depth(
        std::env::var("CAD_M10_10_EXPLAIN")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(0),
    );
    let (name, at) = document_from_env(tol);
    let doc = at(1.0);
    let analyzed = analyzed_box(&doc, &AnalysisPolicy::default());
    // `CAD_M10_10_PROFILE`: the tier's cost profile around the replay,
    // and its freezes by (cause, op) printed after the split — the
    // cause (`Terms` / `Degree` / `Coefficient`) of every freeze a
    // numeric residual stands on.
    let profiled = std::env::var("CAD_M10_10_PROFILE").is_ok();
    if profiled {
        geom_core::sym::profile::start_profile();
    }
    let (shapes, refusal, counts) = replay(&doc, &nominal_box(&analyzed), rules, tol);
    // Per decision the tier was asked, the freeze causes its own walks
    // made (`DecisionRecord::causes`: a node is charged to the decision
    // that first built it, so a later decision on a node already frozen
    // reads none).
    let mut causes: Vec<Option<String>> = vec![None; shapes.len()];
    if profiled {
        let p = geom_core::sym::profile::take_profile();
        let records: Vec<_> = p
            .decisions
            .iter()
            .filter(|d| d.origin == geom_core::sym::profile::Origin::Decision)
            .collect();
        let asked: Vec<usize> = (0..shapes.len())
            .filter(|&i| {
                !matches!(
                    shapes[i].outcome,
                    ShapeOutcome::Definite(_) | ShapeOutcome::Invalid
                )
            })
            .collect();
        assert_eq!(
            records.len(),
            asked.len(),
            "one decision record per decision the tier was asked"
        );
        for (&i, d) in asked.iter().zip(&records) {
            causes[i] = Some(format!("{:?} {:?}", d.answered, d.causes));
        }
        println!("-- freezes by (cause, op), every walk and origin:");
        for ((cause, op), f) in p.freezes_by_cause() {
            println!(
                "   {cause:?} {op}: {} (kid terms {:?}, kid degree {:?})",
                f.count, f.terms_range, f.degree_range
            );
        }
        print!("{}", p.rung_table());
    }
    println!(
        "== {name} at the nominal, rules {rules:?}, retry {:?}: {counts:?}; refusal {refusal:?}",
        retry_from_env()
    );
    print_split(&shapes);
    // `CAD_M10_10_DUMP=<path>`: every decision the tier was ASKED and
    // left numeric, one JSON line each (predicate, its index in the
    // predicate's evaluation order, outcome, plain and early forms,
    // explanation) — the per-decision record a cause table is read off.
    if let Ok(path) = std::env::var("CAD_M10_10_DUMP") {
        use std::io::Write as _;
        let mut out = std::io::BufWriter::new(std::fs::File::create(&path).expect("dump file"));
        let mut index: BTreeMap<geom_core::Predicate, usize> = BTreeMap::new();
        for (k, s) in shapes.iter().enumerate() {
            let i = index.entry(s.predicate).or_default();
            let at = *i;
            *i += 1;
            // `Invalid` is a domain violation the tier is never asked
            // about, and `Definite` a sign the numeric channel settled.
            // `CAD_M10_10_DUMP_ASKED`: every decision the tier was asked,
            // whatever it answered — a theorem's line carries no form (the
            // report renders none) but carries its causes, so a decision
            // that moves between two trees is read on both.
            let asked = !matches!(s.outcome, ShapeOutcome::Definite(_) | ShapeOutcome::Invalid);
            let numeric = matches!(
                s.outcome,
                ShapeOutcome::NumericZero | ShapeOutcome::Indeterminate
            );
            if !(numeric || asked && std::env::var("CAD_M10_10_DUMP_ASKED").is_ok()) {
                continue;
            }
            let line = serde_json::json!({
                "predicate": s.predicate.name(),
                "index": at,
                "outcome": format!("{:?}", s.outcome),
                "plain": s.form,
                "early": s.early_form,
                "explain": s.explain,
                "enclosure": s.enclosure,
                "causes": causes[k],
            });
            writeln!(out, "{line}").expect("dump write");
        }
    }
    let show = std::env::var("CAD_M10_10_SHOW")
        .ok()
        .and_then(|v| v.parse::<usize>().ok())
        .unwrap_or(2);
    // The four first, in the walk's order, then any other predicate
    // that kept a residual numeric WITH a form (a decision the numeric
    // channel answered inside the band or could not, where the tier
    // had built the form and declined it).
    let mut preds: Vec<geom_core::Predicate> = THE_FOUR.to_vec();
    for s in &shapes {
        if s.form.is_some() && !preds.contains(&s.predicate) {
            preds.push(s.predicate);
        }
    }
    // `CAD_M10_10_NEEDLES=a,b,…`: per predicate, how many of its
    // still-numeric decisions carry each substring in the PLAIN form
    // (nothing folded, so no freeze hides an atom) and in the EARLY
    // form (what stood after the rules) — a count of a route's reach
    // that renders nothing.
    if let Some(needles) = std::env::var("CAD_M10_10_NEEDLES")
        .ok()
        .filter(|s| !s.trim().is_empty())
    {
        for needle in needles.split(',').map(str::trim) {
            println!("-- decisions carrying {needle:?} (plain / early / numeric):");
            for pred in &preds {
                let (mut plain, mut early, mut all) = (0, 0, 0);
                for s in shapes.iter().filter(|s| s.predicate == *pred) {
                    let Some(f) = &s.form else { continue };
                    all += 1;
                    plain += usize::from(f.contains(needle));
                    early +=
                        usize::from(s.early_form.as_deref().is_some_and(|e| e.contains(needle)));
                }
                if all > 0 {
                    println!("   {pred:<34} {plain:>3} / {early:>3} / {all:<3}");
                }
            }
        }
    }
    for pred in preds {
        // The outcomes in evaluation order — nine per curve, so the
        // sample index of each numeric decision can be read off.
        let sequence: String = shapes
            .iter()
            .filter(|s| s.predicate == pred)
            .map(|s| match s.outcome {
                ShapeOutcome::Symbolic => 'S',
                _ => 'n',
            })
            .collect();
        println!("-- {pred} in evaluation order: {sequence}");
        let mut seen = 0;
        for s in shapes.iter().filter(|s| s.predicate == pred) {
            if s.outcome == ShapeOutcome::Symbolic {
                continue;
            }
            seen += 1;
            if seen > show {
                continue;
            }
            println!("-- {pred} #{seen} [{:?}] sizes {:?}", s.outcome, s.sizes);
            if let Some(f) = &s.form {
                println!("   PLAIN atoms {:?}\n   {f}", atoms_of(f));
            }
            if let Some(f) = &s.early_form {
                println!("   EARLY atoms {:?}\n   {f}", atoms_of(f));
            }
            if let Some(x) = &s.explain {
                println!("   EXPLAIN\n{x}");
            }
        }
        println!("   ({seen} numeric {pred} decisions)");
    }
}

/// The per-predicate outcome split of one replay
/// (`m10_8_harness::split`), printed.
fn print_split(shapes: &[DecisionShape]) {
    for (pred, row) in &crate::m10_8_harness::split(shapes) {
        println!("   {pred:<34} {row:?} (symbolic/numeric)");
    }
}

/// The rule set `CAD_M10_10_RULES` names (the shipped set unset).
fn rules_from_env() -> SymRules {
    std::env::var("CAD_M10_10_RULES").map_or(SymRules::shipped(), |v| rules_named(&v))
}

/// A rule set by name, for the env-driven rows.
fn rules_named(name: &str) -> SymRules {
    match name.trim() {
        "shipped" => SymRules::shipped(),
        "none" => SymRules::none(),
        "all" => SymRules::all(),
        "shut" => SymRules::shipped_without_the_door(),
        "off" => SymRules::without_the_algebra(),
        // M10-10's tier over today's normal form: the shipped set with
        // rules F, G, H and the decision read shut. (SYM-5's rule E, the
        // quotient's common factor, is the form's lowest terms now and
        // has no dial.)
        "no_fgh" => SymRules::without_rules_f_g_h_and_the_read(),
        // SYM-8's differential: the shipped set with rule F (the
        // manifest sign, both arms) SHUT and nothing else.
        "no_f" => SymRules::without_rule_f(),
        // SYM-5's tier bit for bit: rules F, G and the decision read
        // shut together.
        "sym5" => SymRules::without_rules_f_g_and_the_read(),
        // DECIDE-3's differential for the decision read: the shipped set
        // with the read shut and rule G on.
        "no_reads" => SymRules::without_the_reads(),
        // DECIDE-4's differential: the shipped set with rule G's exact
        // quotient shut, which is SYM-9's tier bit for bit.
        "no_q" => SymRules::without_root_quotient(),
        // The kept-atom ladder's FIRST attempt on the shipped set as a
        // rule set of its own (`SymRetry::kept_atom`'s rule-G mask, which
        // a session intersects with its own rules: rule G and its
        // conjunct dials shut), so a decision the ladder answers on that
        // attempt is rendered where this set leaves it numeric.
        "no_g" => SymRules::without_canonical_root(),
        // Rule H's differential: the shipped set with angle sums shut.
        "no_h" => SymRules::without_angle_sum(),
        // The cost breakdown: rule D alone, and rules A/B per node alone.
        "d_only" => SymRules {
            trig_of_atan: true,
            trig_of_asin: true,
            ..SymRules::without_the_algebra()
        },
        "ab_only" => SymRules {
            early_ab: true,
            sqrt_square: true,
            pythagoras: true,
            ..SymRules::without_the_algebra()
        },
        // Rules A/B over the TOP residual only (`discharge`'s site,
        // consulted once the plain and early walks have declined),
        // without the per-node walk: the second site the A/B dials
        // switch on, disclosed as D17 and measured apart.
        "top_only" => SymRules {
            sqrt_square: true,
            pythagoras: true,
            ..SymRules::without_the_algebra()
        },
        // The shipped set WITHOUT the top-residual site's dials would
        // be `early_ab` alone — but the two share the dials, so the
        // top site's contribution is read as shipped minus `ab_only`
        // plus the per-node walk: `d_ab_pernode_only` is rule D with
        // per-node A/B and the top site OFF is not expressible; what
        // IS measurable is `top_only` (the top site alone) and
        // `d_top_only` (rule D with the top site, no per-node walk).
        "d_top_only" => SymRules {
            trig_of_atan: true,
            trig_of_asin: true,
            sqrt_square: true,
            pythagoras: true,
            ..SymRules::without_the_algebra()
        },
        other => panic!(
            "unknown rule set {other:?}: shipped | none | all | shut | off | no_fgh | no_f | sym5 \
             | no_reads | no_q | no_h | d_only | ab_only | top_only | d_top_only"
        ),
    }
}

/// **The ceilings and the over-band set at ceiling + δ**, per document,
/// under a chosen rule set (`CAD_M10_10_RULES`, default shipped) —
/// the bracket at both ends of a 16-step log bisection, and every
/// predicate over the band at the refusing end with its enclosure.
/// `CAD_M10_10_DOCS` names a comma-separated subset of [`documents`]
/// and [`controls`] (the controls run only when named). Evidence-only;
/// the default set is eight documents and takes minutes. Run once per
/// ε row (the tolerance is a `OnceLock`).
#[test]
#[ignore = "evidence-only: the ceilings and the over-band set at ceiling + delta"]
fn m10_10_ceilings_and_the_over_band_set() {
    let tol = Tol::witness();
    let eps = tol.eps();
    let rules = rules_from_env();
    println!("== eps = {eps:e}, rules {rules:?}");
    let only = std::env::var("CAD_M10_10_DOCS")
        .ok()
        .filter(|s| !s.trim().is_empty());
    let defaults: Vec<&'static str> = documents(tol).iter().map(|(n, _)| *n).collect();
    for (name, at) in documents(tol).into_iter().chain(controls(tol)) {
        let wanted = match only.as_deref() {
            Some(list) => list.split(',').any(|n| n.trim() == name),
            None => defaults.contains(&name),
        };
        if !wanted {
            continue;
        }
        let (lo, hi, per) = crate::m10_8_harness::ceiling_with(
            &*at,
            editor_core::drive::SymbolicDials {
                retry: retry_from_env(),
                ..crate::m10_8_harness::dials(rules)
            },
            tol,
            1.0e-1 * eps,
            1.0e1,
            16,
        );
        println!(
            "   {name:<20}: certifies x{lo:e}, refuses x{hi:e} ({per:.2}s/probe) \
             [= {:.4e}·eps .. {:.4e}·eps]",
            lo / eps,
            hi / eps
        );
        if !(lo.is_finite() && hi.is_finite()) {
            continue;
        }
        let doc = at(hi);
        let analyzed = analyzed_box(&doc, &AnalysisPolicy::default());
        let (shapes, _, counts) = replay(&doc, &ParamBox::of(&analyzed), rules, tol);
        println!("      at ceiling+delta ({:.4e}·eps): {counts:?}", hi / eps);
        println!(
            "{}",
            crate::m10_8_harness::render_over_band(&crate::m10_8_harness::over_band_set(&shapes))
        );
    }
}

/// **What stands in the way, rendered**: one document
/// (`CAD_M10_10_DOC`, default the plate) replayed at one scale of its
/// real study (`CAD_M10_10_SCALE`, a multiple of ε unless
/// `CAD_M10_10_ABSOLUTE` is set), the over-band set, and for each
/// over-band predicate the first blocked decision's early form with
/// the DAG below it explained to `CAD_M10_10_EXPLAIN` levels — the row
/// that says which atom a residual still carries and which node the
/// early walk froze.
#[test]
#[ignore = "evidence-only: renders what bounds one document at one scale"]
fn m10_10_what_stands_rendered() {
    let tol = Tol::witness();
    let eps = tol.eps();
    let rules = rules_from_env();
    let scale: f64 = std::env::var("CAD_M10_10_SCALE")
        .ok()
        .and_then(|v| v.parse().ok())
        .expect("CAD_M10_10_SCALE names the scale of the real study");
    let scale = if std::env::var("CAD_M10_10_ABSOLUTE").is_ok() {
        scale
    } else {
        scale * eps
    };
    geom_core::sym::report::explain_depth(
        std::env::var("CAD_M10_10_EXPLAIN")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(0),
    );
    let (name, at) = document_from_env(tol);
    let doc = at(scale);
    let analyzed = analyzed_box(&doc, &AnalysisPolicy::default());
    let (shapes, refusal, counts) = replay(&doc, &ParamBox::of(&analyzed), rules, tol);
    println!(
        "== {name} at x{scale:e} ({:.4e}·eps): {counts:?}",
        scale / eps
    );
    println!("   the drive stops at {refusal:?}");
    let set = crate::m10_8_harness::over_band_set(&shapes);
    println!("{}", crate::m10_8_harness::render_over_band(&set));
    for e in &set {
        let Some(s) = shapes.iter().find(|s| {
            s.predicate == e.predicate
                && matches!(
                    s.outcome,
                    ShapeOutcome::Indeterminate | ShapeOutcome::Invalid
                )
        }) else {
            continue;
        };
        println!(
            "-- {} [{:?}] enclosure {:?} sizes {:?}",
            e.predicate, s.outcome, s.enclosure, s.sizes
        );
        if let Some(f) = &s.early_form {
            println!("   EARLY atoms {:?}\n   {f}", atoms_of(f));
        }
        if let Some(x) = &s.explain {
            println!("   EXPLAIN\n{x}");
        }
    }
}

/// **The stackup hulls under both rule sets** — the two ε-scale
/// studies whose worst-case padding M10-4 pinned per half-width (the
/// two-hole plate at `ε/8`, the bore/pin fit at `ε/8`): the drive's
/// leaves and the certified worst-case hull with the algebra off and
/// on, so a padding that moved is read against the LEAVES that moved
/// it. The hull is the union of per-leaf interval enclosures, and an
/// enclosure's dependency padding is proportional to its leaf's width:
/// a tier that certifies a box in fewer, wider leaves certifies a wider
/// hull, and that is the whole of what this row measures.
#[test]
#[ignore = "evidence-only: the stackup hulls with the algebra on and off"]
fn m10_10_the_stackup_hulls_under_both_rule_sets() {
    use editor_core::drive::{DriveConfig, drive};
    use editor_core::stackup::stackup;

    let tol = Tol::witness();
    let eps = tol.eps();
    let half = eps / 8.0;
    let plate = crate::m10_4_stackup_interval::plate(
        Some(crate::m10_4_stackup_interval::uniform(half)),
        Some(crate::m10_4_stackup_interval::uniform(half)),
    );
    let fit = crate::m10_4_r2_probes_interval::fit(Some(crate::m10_4_r2_probes_interval::uniform(
        -half, half,
    )));
    let docs: [(&str, &ProfileDoc, editor_core::VarId, f64); 2] = [
        ("two_hole_plate eps/8", &plate.0, plate.1, 4.0 * half),
        ("bore_pin_fit eps/8", &fit.0, fit.1, 2.0 * half),
    ];
    for (name, doc, measure, true_range) in docs {
        let analyzed = analyzed_box(doc, &AnalysisPolicy::default());
        for (label, rules) in [
            ("algebra OFF (M10-9)", SymRules::without_the_algebra()),
            ("algebra ON  (rules) ", rules_from_env()),
        ] {
            let verdict = drive(
                doc,
                &analyzed,
                &DriveConfig {
                    max_leaves: 1024,
                    symbolic: crate::m10_8_harness::dials(rules),
                    ..DriveConfig::default()
                },
                &editor_core::Stop::default(),
                tol,
            )
            .expect("the document builds");
            let report = stackup(
                doc,
                measure,
                &analyzed,
                &verdict,
                None,
                false,
                None,
                &editor_core::Stop::default(),
                tol,
            )
            .unwrap_or_else(|e| panic!("{e}"));
            let wc = report.worst_case;
            println!(
                "   {name:<22} {label}: {:?}; hull [{:.6e}, {:.6e}] over {} leaves; padding {:.3} half-widths",
                verdict.receipt(),
                wc.lo,
                wc.hi,
                wc.leaves,
                ((wc.hi - wc.lo) - true_range) / half
            );
            for leaf in verdict.certified() {
                let spans: Vec<String> = leaf
                    .box_
                    .axes()
                    .iter()
                    .map(|(n, a)| {
                        format!(
                            "{}={:?}",
                            editor_core::test_support::var_text(&doc.spoken_var(*n)),
                            a.span()
                        )
                    })
                    .collect();
                println!("      leaf {spans:?}");
            }
        }
    }
    // With `CAD_M10_10_CEILINGS` set: each fixture's whole-certifying
    // half-width under the shipped set, bisected between `ε/8` and the
    // authored radius — the number M10-4's rows are scaled against.
    if std::env::var("CAD_M10_10_CEILINGS").is_ok() {
        let whole = |doc: &ProfileDoc| {
            let analyzed = analyzed_box(doc, &AnalysisPolicy::default());
            let v = drive(
                doc,
                &analyzed,
                &DriveConfig {
                    max_leaves: 1,
                    ..DriveConfig::default()
                },
                &editor_core::Stop::default(),
                tol,
            )
            .expect("builds");
            v.receipt().splits == 0 && v.receipt().certified == 1
        };
        let fixtures: [(&str, &dyn Fn(f64) -> ProfileDoc); 2] = [
            ("two_hole_plate (m10_4)", &|h: f64| {
                crate::m10_4_stackup_interval::plate(
                    Some(crate::m10_4_stackup_interval::uniform(h)),
                    Some(crate::m10_4_stackup_interval::uniform(h)),
                )
                .0
            }),
            ("bore_pin_fit", &|h: f64| {
                crate::m10_4_r2_probes_interval::fit(Some(
                    crate::m10_4_r2_probes_interval::uniform(-h, h),
                ))
                .0
            }),
        ];
        for (name, at) in fixtures {
            let (mut lo, mut hi) = (half, 0.1);
            println!(
                "   {name}: lo {lo:e} whole={} hi {hi:e} whole={}",
                whole(&at(lo)),
                whole(&at(hi))
            );
            for _ in 0..20 {
                let mid = 0.5 * (lo + hi);
                if whole(&at(mid)) {
                    lo = mid;
                } else {
                    hi = mid;
                }
            }
            println!(
                "   {name}: whole-certifying half-width bracket [{lo:e}, {hi:e}] at eps {eps:e}"
            );
        }
    }
}

/// **The plate's REAL study driven whole** — ±0.05 mm on the spacing,
/// σ = 0.01 mm on each radius, the tour's own drive (1024 leaves):
/// the receipt, the certified leaves, the refusals BY CLASS with the
/// predicates they name, and the stackup's answer. `CAD_M10_10_SCALE`
/// scales the study (default 1).
#[test]
#[ignore = "evidence-only: drives the plate's real study whole and prints the receipt"]
fn m10_10_the_plates_real_study_driven_whole() {
    use std::collections::BTreeMap;

    use editor_core::drive::{DriveConfig, drive};
    use editor_core::stackup::stackup;

    let tol = Tol::witness();
    let scale: f64 = std::env::var("CAD_M10_10_SCALE")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(1.0);
    let max_leaves: usize = std::env::var("CAD_M10_10_LEAVES")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(1024);
    let (doc, measure, _) = crate::m10_7_plate::plate(5.0e-5 * scale, 1.0e-5 * scale, tol);
    let analyzed = analyzed_box(&doc, &AnalysisPolicy::default());
    let t = std::time::Instant::now();
    let verdict = drive(
        &doc,
        &analyzed,
        &DriveConfig {
            max_leaves,
            ..DriveConfig::default()
        },
        &editor_core::Stop::default(),
        tol,
    )
    .expect("the nominal builds");
    println!(
        "== plate x{scale:e} at {max_leaves} leaves: {:?} in {:.2}s; {} certified, {} refused",
        verdict.receipt(),
        t.elapsed().as_secs_f64(),
        verdict.certified().len(),
        verdict.refused().len()
    );
    let mut classes: BTreeMap<String, usize> = BTreeMap::new();
    for leaf in verdict.refused() {
        let key = format!("{:?}", leaf.reason);
        let key = key
            .split(['{', '('])
            .next()
            .unwrap_or(&key)
            .trim()
            .to_owned();
        *classes.entry(key).or_default() += 1;
    }
    println!("   refusals by class: {classes:?}");
    let mut shown = 0;
    for leaf in verdict.refused() {
        if shown < 6 {
            println!("   {:?}", leaf.reason);
            shown += 1;
        }
    }
    println!("{}", verdict.render(&doc, &analyzed));
    match stackup(
        &doc,
        measure,
        &analyzed,
        &verdict,
        None,
        true,
        None,
        &editor_core::Stop::default(),
        tol,
    ) {
        Ok(report) => println!("   stackup OK:\n{}", report.render(&doc, &analyzed)),
        Err(e) => println!("   stackup refused: {e}"),
    }
}

/// **The cost per leaf** — one whole-box replay of each document at a
/// scale it certifies with the algebra OFF, timed with the algebra on
/// and off (`SymRules::shipped` against `SymRules::without_the_algebra`),
/// plus the plate at its REAL study (scale 1), which is the
/// affordability line's own number. `CAD_M10_10_DOCS` names a subset.
#[test]
#[ignore = "evidence-only: prints the leaf cost with the algebra on and off"]
fn m10_10_leaf_cost_with_and_without_the_algebra() {
    let tol = Tol::witness();
    let eps = tol.eps();
    let only = std::env::var("CAD_M10_10_DOCS")
        .ok()
        .filter(|s| !s.trim().is_empty());
    let scales: [(&str, f64); 7] = [
        ("two_hole_plate", 1.0e2 * eps),
        ("two_hole_plate", 1.0),
        ("r2_filleted_bracket", 1.0e1 * eps),
        ("r1_annulus", 1.0e1 * eps),
        ("r2_rounded_pad", 1.0e2 * eps),
        ("r2_link", 1.0e1 * eps),
        ("r1_segment_boss", 1.0e2 * eps),
    ];
    let docs = documents(tol);
    for (name, scale) in scales {
        if only
            .as_deref()
            .is_some_and(|l| !l.split(',').any(|n| n.trim() == name))
        {
            continue;
        }
        let at = &docs
            .iter()
            .find(|(n, _)| *n == name)
            .expect("a named document")
            .1;
        let doc = at(scale);
        // The "on" column is `CAD_M10_10_RULES` (the shipped set unset),
        // so the cost of each rule alone is one env var away. The two
        // rules columns run one attempt per rung (`m10_8_harness::dials`,
        // `SymRetry::none()`); the LADDER columns run the "on" rules with
        // the kept-atom ladder (`SymRetry::kept_atom`), with the drive's
        // (that and its ring attempt), and with the two masks in the
        // other order, so what the ladder costs a
        // leaf is its own differential. `CAD_M10_10_TAKES` (default 1)
        // times each column that many times and prints the fastest.
        let takes: usize = std::env::var("CAD_M10_10_TAKES")
            .ok()
            .and_then(|s| s.parse().ok())
            .unwrap_or(1);
        let ladder = geom_core::SymRetry::kept_atom();
        let reversed = geom_core::SymRetry {
            without: [ladder.without[1], ladder.without[0]],
            ..ladder
        };
        let on = rules_from_env();
        for (label, dials) in [
            (
                "algebra OFF (M10-9)",
                crate::m10_8_harness::dials(SymRules::without_the_algebra()),
            ),
            ("algebra ON  (rules) ", crate::m10_8_harness::dials(on)),
            (
                "ON + the ladder     ",
                editor_core::drive::SymbolicDials {
                    retry: ladder,
                    ..crate::m10_8_harness::dials(on)
                },
            ),
            (
                "ON + the drive's    ",
                editor_core::drive::SymbolicDials {
                    retry: editor_core::drive::DEFAULT_SYM_RETRY,
                    ..crate::m10_8_harness::dials(on)
                },
            ),
            (
                "ON + ladder reversed",
                editor_core::drive::SymbolicDials {
                    retry: reversed,
                    ..crate::m10_8_harness::dials(on)
                },
            ),
            (
                "ON + rule-G mask only",
                editor_core::drive::SymbolicDials {
                    retry: geom_core::SymRetry {
                        without: [ladder.without[0], None],
                        ..ladder
                    },
                    ..crate::m10_8_harness::dials(on)
                },
            ),
            (
                "ON + rule-A mask only",
                editor_core::drive::SymbolicDials {
                    retry: geom_core::SymRetry {
                        without: [ladder.without[1], None],
                        ..ladder
                    },
                    ..crate::m10_8_harness::dials(on)
                },
            ),
        ] {
            // `CAD_M10_10_COLUMNS=a,b,…` keeps the columns whose label
            // contains one of the words (`OFF`, `rules`, `the ladder`, …),
            // so one rule set's cost on the pad is not six pad replays.
            if let Ok(cols) = std::env::var("CAD_M10_10_COLUMNS")
                && !cols.split(',').any(|c| label.contains(c.trim()))
            {
                continue;
            }
            // `CAD_M10_10_PROFILE` installs the tier's cost profile
            // around each take and prints what the retry memos held
            // (`SymProfile::retry_forms`) beside the DAG — the growth
            // guard's measurement. Its hooks cost time, so a timing
            // table is taken with it unset.
            let profiled = std::env::var("CAD_M10_10_PROFILE").is_ok();
            let mut best = f64::INFINITY;
            let mut leaf = (false, geom_core::SymCounts::default());
            let mut held = (Vec::new(), 0);
            let mut tables = String::new();
            for _ in 0..takes.max(1) {
                if profiled {
                    geom_core::sym::profile::start_profile();
                }
                let t = std::time::Instant::now();
                leaf = crate::m10_8_harness::whole_box_leaf(&doc, dials, tol);
                best = best.min(t.elapsed().as_secs_f64());
                if profiled {
                    let p = geom_core::sym::profile::take_profile();
                    held = (p.retry_forms.clone(), p.nodes / p.sessions.max(1));
                    // The decision read's own table (`ReadProfile`), the
                    // measurement `decide_6_read_cost_interval` takes in
                    // dev; rule G's (`RootProfile`) and the walks' times,
                    // the one `decide_7_rule_g_cost_interval` takes.
                    tables = p.read.render() + &p.root.render() + &p.render();
                }
            }
            if profiled {
                println!(
                    "   {name:<20} {label}: retry memos {:?} (DAG {} nodes a session)",
                    held.0, held.1
                );
                print!("{tables}");
            }
            let d = leaf.1;
            println!(
                "   {name:<20} x{scale:<10.3e} {label}: certifies_whole={} in {best:.3}s \
                 [{}, {}] retried {}",
                leaf.0, d.symbolic, d.numeric, d.retried
            );
        }
    }
}

/// **SYM-12 Phase 1.2 — the `copysign` census at the nominal.** Every
/// document (`CAD_M10_10_DOCS` names a subset) replayed at its
/// NOMINAL under `CAD_M10_10_RULES` (default shipped) with the shape
/// report installed and no explanation, and per predicate: how many of
/// its decisions stayed numeric with a rendered early form, how many
/// of THOSE carry a `copysign` atom and how many an `abs` atom, and
/// the distinct atoms of each kind across the replay with their
/// arguments (to the render's own nesting depth) — which is what says
/// WHICH mint site's atom reaches a decision the tier is asked, and
/// whether the signed argument's form is one the manifest-sign
/// predicate could ever read. A document whose replay renders no
/// `copysign` atom is one the sites never reach at a decision.
#[test]
#[ignore = "evidence-only: the copysign/abs atom census per document at the nominal"]
fn sym12_the_copysign_census_at_the_nominal() {
    let tol = Tol::witness();
    let rules = rules_from_env();
    println!("== rules {rules:?}");
    let only = std::env::var("CAD_M10_10_DOCS")
        .ok()
        .filter(|s| !s.trim().is_empty());
    let defaults: Vec<&'static str> = documents(tol).iter().map(|(n, _)| *n).collect();
    for (name, at) in documents(tol).into_iter().chain(controls(tol)) {
        let wanted = match only.as_deref() {
            Some(list) => list.split(',').any(|n| n.trim() == name),
            None => defaults.contains(&name),
        };
        if !wanted {
            continue;
        }
        let t = std::time::Instant::now();
        let doc = at(1.0);
        let analyzed = analyzed_box(&doc, &AnalysisPolicy::default());
        let (shapes, refusal, counts) = replay(&doc, &nominal_box(&analyzed), rules, tol);
        println!(
            "   {name} ({:.2}s) {counts:?}\n      first refusal {:?}",
            t.elapsed().as_secs_f64(),
            refusal
                .as_deref()
                .map(|r| crate::m10_8_harness::head(r, 160))
        );
        let mut per: BTreeMap<geom_core::Predicate, (usize, usize, usize)> = BTreeMap::new();
        let mut atoms: BTreeMap<&'static str, Vec<String>> = BTreeMap::new();
        for s in &shapes {
            let Some(f) = &s.early_form else { continue };
            let e = per.entry(s.predicate).or_default();
            e.0 += 1;
            for (kind, slot) in [("copysign", 1usize), ("abs", 2usize)] {
                let found = distinct_atoms(f, kind);
                if !found.is_empty() {
                    if slot == 1 {
                        e.1 += 1;
                    } else {
                        e.2 += 1;
                    }
                }
                let list = atoms.entry(kind).or_default();
                for a in found {
                    if !list.contains(&a) {
                        list.push(a);
                    }
                }
            }
        }
        for (pred, (rendered, with_copysign, with_abs)) in &per {
            println!(
                "      {pred:<36} rendered {rendered:>4}  with copysign {with_copysign:>4}  with abs {with_abs:>4}"
            );
        }
        // The totals the table quotes, printed rather than summed by
        // hand (a hand sum was off by one on three documents once).
        println!(
            "      TOTAL rendered {} over {} predicates; with copysign {}; with abs {}",
            per.values().map(|e| e.0).sum::<usize>(),
            per.len(),
            per.values().map(|e| e.1).sum::<usize>(),
            per.values().map(|e| e.2).sum::<usize>()
        );
        for (kind, list) in &atoms {
            println!("      distinct {kind} atoms: {}", list.len());
            for a in list.iter().take(12) {
                println!("         {}", crate::m10_8_harness::head(a, 240));
            }
        }
    }
}

/// **The census's claim, GATED where it is affordable.** "No `copysign`
/// atom from any mint site reaches a decision the tier is asked" is
/// what `manifest.rs`'s header rests on for every site outside the
/// orthonormal basis, and the row above that measures it is
/// `#[ignore]`d. This row asserts it on the five documents whose
/// nominal replay with the shape report is seconds (the plate 2.3 s,
/// the annulus 2.2 s, R1's boss 1.4 s, the D-tabs 1.6 s and 6.4 s, dev
/// build), with rule F ON and SHUT — shut so that an atom the positive
/// arm would fold still stands and the SITE is what is counted. The
/// link (14.8 s) and the bracket (105 s) are measured by the row above
/// and left out of the gate for their cost; the pad's nominal replay
/// with the report is not takeable on a small box at all.
#[test]
fn sym12_no_copysign_atom_reaches_a_decision_on_the_cheap_documents() {
    let tol = Tol::witness();
    let cheap = [
        "two_hole_plate",
        "r1_annulus",
        "r1_segment_boss",
        "r2_d_tab_literal",
        "r2_d_tab_parameter",
    ];
    for (name, at) in documents(tol) {
        if !cheap.contains(&name) {
            continue;
        }
        let doc = at(1.0);
        let analyzed = analyzed_box(&doc, &AnalysisPolicy::default());
        for (label, rules) in [
            ("shipped", SymRules::shipped()),
            ("no_f", SymRules::without_rule_f()),
        ] {
            let (shapes, _, _) = replay(&doc, &nominal_box(&analyzed), rules, tol);
            let mut standing: Vec<(geom_core::Predicate, String)> = Vec::new();
            let mut rendered = 0usize;
            for s in &shapes {
                let Some(f) = &s.early_form else { continue };
                rendered += 1;
                for a in distinct_atoms(f, "copysign") {
                    standing.push((s.predicate, crate::m10_8_harness::head(&a, 200)));
                }
            }
            println!(
                "   {name} {label}: {rendered} numeric residuals rendered, {} copysign atoms",
                standing.len()
            );
            assert!(
                standing.is_empty(),
                "{name} ({label}): a copysign atom reached a decision the tier is asked — the \
                 mint-site census in `manifest.rs`'s header is stale: {standing:?}"
            );
        }
    }
}

/// **The per-predicate split at the NOMINAL, per document, under a
/// chosen rule set** (`CAD_M10_10_RULES`, default shipped;
/// `CAD_M10_10_DOCS` names a subset of [`documents`] and [`controls`]).
/// The pins hold these tables one rule set at a time
/// (`m10_10_pins_interval`, `m10_bulge_interval`); this row prints them
/// all under any set, which is how a new dial's differential — every
/// predicate that moved, and in which column — is read on all eight
/// documents at once rather than one pin at a time.
#[test]
#[ignore = "evidence-only: the per-document splits at the nominal under a named rule set"]
fn m10_10_splits_at_the_nominal_under_a_rule_set() {
    let tol = Tol::witness();
    let rules = rules_from_env();
    println!("== rules {rules:?}, retry {:?}", retry_from_env());
    let only = std::env::var("CAD_M10_10_DOCS")
        .ok()
        .filter(|s| !s.trim().is_empty());
    let defaults: Vec<&'static str> = documents(tol).iter().map(|(n, _)| *n).collect();
    for (name, at) in documents(tol).into_iter().chain(controls(tol)) {
        let wanted = match only.as_deref() {
            Some(list) => list.split(',').any(|n| n.trim() == name),
            None => defaults.contains(&name),
        };
        if !wanted {
            continue;
        }
        let t = std::time::Instant::now();
        let table = crate::m10_8_harness::split_at_the_nominal_retried(
            &at(1.0),
            rules,
            retry_from_env(),
            tol,
        );
        println!("   {name} ({:.2}s)", t.elapsed().as_secs_f64());
        for (pred, row) in table {
            println!("      {pred:<36} {row:?}");
        }
    }
}
