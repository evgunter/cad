//! **Driver-path predicate samples in the K funnel** (E6's T6
//! obligation).
//!
//! The mechanism is the one that already exists and nothing else: the
//! `k_stats` classification funnel, the `Probe` recording scalar, and
//! the thread-local sink `start_recording`/`take_samples` install. What
//! this unit adds is a config dial —
//! [`DriveConfig::k_probe`](editor_core::drive::DriveConfig::k_probe) —
//! that decides WHICH parameter points get sampled: with
//! `KProbe::CertifiedMidpoints`, every leaf the driver certified is
//! replayed at `Probe` over the degenerate box at its own midpoint.
//!
//! Why those points. A certified leaf is one the driver refined until
//! every predicate in it came out definite, so its midpoint is a
//! concrete parameter value at which the kernel's margins are as small
//! as refinement drove them — the "margins driven toward zero by
//! refinement" population E6 names, and the one K has never seen,
//! because every K corpus row to date is an author-chosen nominal.
//!
//! # What a K-REPORT re-examination run would execute
//!
//! ```sh
//! CAD_TOLERANCE_EPS=1e-9 CAD_K_REPORT_OUT=/tmp/driver-eps-1e-9.csv \
//!   cargo test -p editor-core --features probe --test all -- \
//!   m10_3_driver_k_probe_interval:: --ignored --nocapture
//! ```
//!
//! It writes the M2 file convention — `shape,predicate,margin,
//! band_zero,band_escalate,outcome` — with shapes namespaced
//! `driver/<fixture>`, one `# census …` comment line per fixture ahead
//! of that fixture's rows (see [`Population`]: a drive that certified
//! nothing has an empty population, and the census is what says so
//! instead of leaving a reader an empty file to interpret), so a
//! merged CSV stays attributable beside
//! `corpus/<doc>` and `demo/<scene>`. `scripts/k_probe_sweep.sh` runs
//! it into `<outdir>/driver/`, BESIDE the linted CSV rather than
//! inside it: what `k-lint` gates is a distribution whose thresholds
//! were argued over the Band 4 corpus and the tour scenes, and folding
//! a new population into it would move the gate's subject matter, which
//! is a K conversation and not a coverage one. The funnel row is the
//! deliverable here; the K verdict is not.
//!
//! The `probe` feature is needed, and that is inherent: `Probe` is its
//! scalar. The nightly's k-lint probe row builds this file
//! (`--features probe --no-run`), so a compile break here reds the
//! nightly; the PR gate does not build it.
#![cfg(feature = "probe")]
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::fixture;

use std::io::Write;

use editor_core::analysis::{AnalysisPolicy, analyzed_box};
use editor_core::drive::{DriveConfig, KProbe, drive};
use editor_core::{
    Dimension, Distribution, DocEdit, FreeVar, LoopProgram, Node, ProfileDoc, ProfileProgram,
    UnitSym, VarName,
};
use geom_core::Tol;
use geom_core::k_stats::{self, MarginSample, SampleOutcome};

use fixture::Recorder;

/// The fixture: a square extruded by a document-parameter depth, over a
/// box narrow enough that the driver certifies most of it. Deliberately
/// the SAME shape the driver suite drives, so the funnel population and
/// the certification population are the same population.
fn slab(nominal: f64, half: f64) -> ProfileDoc {
    let mut r = Recorder::new();
    r.push(DocEdit::DeclareVar {
        name: VarName::from_static("depth"),
        def: editor_core::VarDecl::Free(FreeVar::Continuous {
            dim: Dimension::Length,
            display_unit: UnitSym::canonical_for(Dimension::Length),
            value: nominal,
            distribution: Some(Distribution::Uniform {
                lo: -half,
                hi: half,
            }),
        }),
    });
    let p = r.insert(Node::Profile(ProfileProgram {
        loops: vec![
            LoopProgram::polygon([(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)])
                .expect("finite square corners"),
        ],
        ids: Vec::new(),
        on: None,
    }));
    r.insert(Node::Extrude {
        profile: p.into(),
        distance: editor_core::Formula::named(VarName::from_static("depth"), Dimension::Length),
        slide: editor_core::straight(),
    });
    r.doc
}

fn documents() -> Vec<(&'static str, ProfileDoc)> {
    let eps = Tol::witness().eps();
    vec![
        ("slab_narrow", slab(1.0, eps / 16.0)),
        ("slab_across_zero", slab(20.0 * eps, 40.0 * eps)),
        // **An ARC-bearing fixture**, so the driver population carries
        // the arc family: the tour's two-hole plate scaled to
        // `1.6e3 * eps` of the real study. That was just above its
        // whole-certifying ceiling before amendment A1 (the driver
        // split once); the ceiling is a fraction of the REAL study now
        // (`m10_10_pins_interval`), so the box certifies whole in ONE
        // leaf whose certified-midpoint replay exercises the symbolic
        // tier on the holes' cylindrical carriers — the population
        // wants the arc family present, not a split. The slabs above
        // contribute `symbolic` samples too (their straight-walled
        // identities discharge through the plain form); what only this
        // fixture contributes is the ARC family's — the constant fold
        // A0's, rule D's, the per-node A/B discharges and the door's,
        // all `symbolic` rows. The scale is epsilon-RELATIVE like the slabs': written as the
        // constant `1e-6` it was 1280x the ceiling at `eps = 1e-12`,
        // where the driver certified nothing and the fixture fell out
        // of the linted population on that row. Cost: ~40 s per
        // epsilon row on the sweep at the default epsilon, measured on
        // hosted CI at the run the PR body names.
        (
            "two_hole_plate_narrow",
            crate::m10_7_plate::plate(5.0e-5 * 1.6e3 * eps, 1.0e-5 * 1.6e3 * eps, Tol::witness()).0,
        ),
    ]
}

/// THE LEAF BUDGET IS SIZED BY THE HARDER FIXTURE, not by the easier
/// one. `slab_narrow` certifies its whole box in a single leaf and
/// would be happy at any budget; `slab_across_zero` straddles the
/// extrude's sign flip, and every box down to depth 7 is still
/// indeterminate there — so at `max_leaves: 256` the driver splits all
/// 255 of them, hits the frontier bound, and refuses the entire
/// 256-leaf frontier `Budget(Leaves)` having certified NOTHING. That
/// is not an eps effect: it is the same at 1e-6, 1e-9 and 1e-12, and
/// it is what took the `dev-probe` k-lint row red (#1343).
///
/// `4096` is the number the driver suite already uses on this same
/// fixture for its own "the witness side must certify" row, and it is
/// what the fixture measurably needs: 0 certified at 256, 344 at 4096.
/// It is a real cost, measured: the dump run goes from about a second
/// to about twenty, so about a minute over the sweep's three eps rows.
/// That cost buys the population this unit exists to sample, so it is
/// paid here rather than shrunk away by moving the fixture off the
/// flip.
fn probing() -> DriveConfig {
    DriveConfig {
        max_leaves: 4096,
        k_probe: KProbe::CertifiedMidpoints,
        ..DriveConfig::default()
    }
}

/// One document's driver sweep: what the drive certified, and the
/// samples the funnel received while it replayed those leaves'
/// midpoints.
///
/// **AN EMPTY CERTIFIED SET IS AN OUTCOME, NOT A FAULT** (issues 1296,
/// 1304, 1342 — one defect reported from three lanes). A drive that
/// refuses every leaf has certified nothing, so the certified-midpoint
/// replay has nothing to sample and this population is legitimately
/// empty. The row used to `assert!` over that state, and because
/// `scripts/k_probe_sweep.sh` runs its three ε rows in one loop, the
/// panic took the whole sweep down with it — so no branch could
/// produce a k-lint verdict at ANY ε (1304), and the failure printed
/// the ε row it happened to die on, which read as a tolerance defect
/// it was not.
///
/// **What actually emptied it, measured**: the leaf budget, not the
/// tolerance. These fixtures are ε-relative, so what they certify does
/// not move with ε — 1 and 344 leaves at every one of 1e-2, 1e-6,
/// 1e-9 and 1e-12 (measured 2026-09-03) — and the drive that certified
/// nothing was the `max_leaves: 256` one recorded at [`probing`]
/// (#1343, since raised to 4096). The panic is gone anyway: a budget
/// is a run dial, a report is not the place to die over one, and the
/// row below plants the empty population deliberately to prove it.
///
/// So the count rides BESIDE the samples, every caller says what it
/// found, and the claim the row makes is the biconditional below
/// rather than a floor that only holds when the dials are generous.
struct Population {
    /// How many leaves the drive certified — the population's size at
    /// its source, and the only thing that can explain an empty
    /// sample set.
    certified: usize,
    /// Every margin the funnel received during the certified-midpoint
    /// replay.
    samples: Vec<MarginSample>,
}

impl Population {
    /// The census line: what this fixture's drive certified and how
    /// many margins came out of it, at the ε the run was given.
    ///
    /// Written into the dump AND onto the terminal, because the two
    /// readers are different: the CSV's reader is whoever re-examines
    /// K months from now and needs to know an empty file was an empty
    /// POPULATION, and the terminal's is whoever is watching the sweep
    /// wonder why a row is quiet.
    fn census(&self, shape: &str) -> String {
        format!(
            "# census driver/{shape} eps={:e} certified={} samples={}",
            Tol::witness().eps(),
            self.certified,
            self.samples.len()
        )
    }
}

fn run_doc(doc: &ProfileDoc) -> Population {
    run_doc_with(doc, &probing())
}

/// The same drive at a caller's config — the seam the empty-population
/// row below needs, so that row can plant an empty certified set with
/// the ONE dial that produces one rather than by hunting for a
/// tolerance where the ε-relative fixtures stop certifying (they do
/// not: the fixtures scale with ε, which is why the original defect
/// was a budget and not a tolerance).
fn run_doc_with(doc: &editor_core::ProfileDoc, config: &DriveConfig) -> Population {
    let analyzed = analyzed_box(doc, &AnalysisPolicy::default());
    k_stats::start_recording();
    let v = drive(
        doc,
        &analyzed,
        config,
        &editor_core::Stop::default(),
        Tol::witness(),
    )
    .expect("the fixture's nominal builds");
    Population {
        samples: k_stats::take_samples(),
        certified: v.certified().len(),
    }
}

/// **The standing row**: the funnel actually receives driver-path
/// samples, and only when the dial asks for them.
///
/// A type-check cannot see this — the dial could be read and ignored —
/// so the claim is made by counting what arrived in the sink.
#[test]
fn the_dial_puts_driver_path_margins_in_the_funnel_and_nothing_else_does() {
    let (name, doc) = documents().remove(0);
    let with = run_doc(&doc);
    // The census, on the terminal, at every run — including the run
    // where the population is empty, which is the one a reader would
    // otherwise have to guess at.
    eprintln!("{}", with.census(name));
    // **THE BICONDITIONAL, not a floor.** The dial samples certified
    // leaves and nothing else, so "the drive certified something" and
    // "the funnel received something" are one fact seen twice, and
    // asserting the equivalence keeps the claim SHARP over a drive that
    // certified nothing instead of either going vacuous or reporting a
    // run dial as a defect. A floor (`!samples.is_empty()`) is the
    // version that holds only while the dials are generous, and it is
    // the shape that reddened the sweep.
    assert_eq!(
        with.certified > 0,
        !with.samples.is_empty(),
        "{}: the drive certified {} leaves and the funnel received {} margins — the \
         certified-midpoint replay is the only path into the sink, so those two are the \
         same fact and cannot disagree",
        with.census(name),
        with.certified,
        with.samples.len()
    );
    // Named predicates, real bands: these are the kernel's own
    // decisions, not a parallel stream this unit invented. Both are
    // total over an empty population — the `any` rides the
    // biconditional above rather than restating the floor it replaced.
    assert!(
        with.samples
            .iter()
            .all(|s| s.predicate != geom_core::UNNAMED_PREDICATE)
    );
    assert!(
        with.samples.is_empty() || with.samples.iter().any(|s| s.band_zero > 0.0),
        "a non-empty driver population carries at least one real band"
    );

    // ONE DIAL VARIES. The `with` run used `probing()`, so the `off`
    // run must be `probing()` with the probe turned off and nothing
    // else changed — comparing against `DriveConfig::default()` would
    // have moved `max_leaves` too, and "fewer samples" would then be
    // explicable by a smaller drive.
    let analyzed = analyzed_box(&doc, &AnalysisPolicy::default());
    k_stats::start_recording();
    let _ = drive(
        &doc,
        &analyzed,
        &DriveConfig {
            k_probe: KProbe::Off,
            ..probing()
        },
        &editor_core::Stop::default(),
        Tol::witness(),
    )
    .unwrap();
    let without = k_stats::take_samples();
    // The SHARP claim, not "fewer": the driver evaluates at `Interval`,
    // and `Probe` is the only scalar that records. With the dial off
    // nothing in a drive can reach the sink at all, so the count is
    // exactly zero — a weaker `<` would pass on a drive that merely
    // recorded less.
    assert!(
        without.is_empty(),
        "the dial off recorded {} samples; it must record none",
        without.len()
    );
}

/// **The empty population is REPORTED, not panicked over** (issues
/// 1296, 1304, 1342 — one defect seen from three lanes).
///
/// The plant is the leaf budget, because that is the dial that
/// measurably produces an empty certified set on this fixture: at
/// `max_leaves: 256` the flip-straddling slab splits all 255 interior
/// boxes, hits the frontier bound, and refuses the whole frontier
/// `Budget(Leaves)` having certified nothing (the number recorded at
/// [`probing`]). That is exactly the state the row used to die in, and
/// dying took the sweep's whole ε loop with it.
///
/// What it asserts is the biconditional's other half: no certified
/// leaves, no samples, no panic, and a census line that says which.
///
/// **The plant is a budget of ZERO, and the tier stays ON** (M10-7).
///
/// `max_leaves: 256` was the plant, and the symbolic identity tier took
/// it away: the tier discharges the certification identities that used
/// to widen with the box, so this fixture certifies a MACROSCOPIC leaf
/// almost at once and a smaller leaf budget only reaches it sooner
/// (measured on hosted CI: 33 certified at 256). A first repair here
/// switched the tier OFF to keep the old plant working, and a reviewer
/// was right that that traded the row's subject for its fixture: the
/// population this row exists to describe is the DRIVER's, and the
/// driver ships with the tier on.
///
/// `max_leaves: 0` starves it with the tier on, and it starves it for
/// the honest reason — the driver may not certify a leaf it was never
/// allowed to open, so the whole frontier is refused unexamined and the
/// receipt still balances. That is the same empty-certified-set state,
/// produced by the configuration the driver actually runs.
#[test]
fn an_empty_certified_set_is_reported_rather_than_panicked_over() {
    let (name, doc) = documents().remove(1);
    let starved = run_doc_with(
        &doc,
        &DriveConfig {
            max_leaves: 0,
            ..probing()
        },
    );
    eprintln!("{}", starved.census(name));
    assert_eq!(
        starved.certified,
        0,
        "{}: the plant is a budget too small to reach a certificate; a drive that \
         certified something here is not exercising the empty population",
        starved.census(name)
    );
    assert!(
        starved.samples.is_empty(),
        "{}: nothing certified, so the certified-midpoint replay had nothing to sample",
        starved.census(name)
    );
    assert!(starved.census(name).contains("certified=0 samples=0"));
}

fn outcome_str(o: SampleOutcome) -> &'static str {
    // The ONE spelling of the sweep's outcome vocabulary lives
    // on the enum, because `tools/k-lint` has to read what this
    // writes and a hand-kept copy on each side of that boundary
    // silently disarmed the E6 driver gate once already.
    o.token()
}

/// The K-REPORT dump: every driver-path sample as CSV, in the M2 file
/// convention, shapes namespaced `driver/<fixture>`, each fixture's
/// rows preceded by its [`Population`] census line.
#[test]
#[ignore = "the K sweep's dump run; drives every fixture and writes a CSV"]
fn k_report_driver_dump() {
    let mut out: Box<dyn Write> = match std::env::var("CAD_K_REPORT_OUT") {
        Ok(path) => Box::new(std::fs::File::create(path).expect("the dump path is writable")),
        Err(_) => Box::new(std::io::stdout()),
    };
    writeln!(
        out,
        "shape,predicate,margin,band_zero,band_escalate,outcome"
    )
    .expect("the header writes");
    for (name, doc) in documents() {
        let population = run_doc(&doc);
        // THE CENSUS FIRST, and unconditionally. A fixture that
        // certified nothing writes this line and no rows, which is the
        // honest shape of an empty population: the file says which
        // fixture was driven, at what ε, and that it yielded nothing —
        // where a bare header would leave a reader unable to tell an
        // empty population from a harness that died before writing.
        // It is a `#` comment line so every row in the file stays the
        // M2 convention.
        let census = population.census(name);
        writeln!(out, "{census}").expect("the census line writes");
        eprintln!("{census}");
        for s in population.samples {
            writeln!(
                out,
                "driver/{name},{},{:e},{:e},{:e},{}",
                s.predicate,
                s.margin,
                s.band_zero,
                s.band_escalate,
                outcome_str(s.outcome)
            )
            .expect("a row writes");
        }
    }
}

/// PROBE, never merged: the dump both ways, row for row.
#[test]
fn zz_k_dump_both_ways() {
    let dump = |way: u8| {
        geom_core::k_stats::WAY.store(way, std::sync::atomic::Ordering::Relaxed);
        let mut rows = Vec::new();
        for (name, doc) in documents() {
            let population = run_doc(&doc);
            rows.push(population.census(name));
            for s in population.samples {
                rows.push(format!("{name},{},{:e},{:e},{:e},{}", s.predicate, s.margin, s.band_zero, s.band_escalate, outcome_str(s.outcome)));
            }
        }
        rows
    };
    let (own, full) = (dump(0), dump(2));
    let mut kinds = std::collections::BTreeMap::<String, usize>::new();
    for (a, b) in full.iter().zip(&own).filter(|(a, b)| a != b) {
        let (x, y): (Vec<_>, Vec<_>) = (a.split(',').collect(), b.split(',').collect());
        let key = if x.len() == 6 && y.len() == 6 { format!("{} band {} : {} -> {}{}", x[1], x[3], x[5], y[5], if x[..5] == y[..5] { "" } else { " AND MORE" }) } else { format!("{a} / {b}") };
        *kinds.entry(key).or_default() += 1;
    }
    let tally = |r: &[String]| { let mut m = std::collections::BTreeMap::<String, usize>::new(); for l in r { *m.entry(l.rsplit(',').next().unwrap_or("").chars().take(60).collect()).or_default() += 1; } m };
    panic!("KDUMP rows {} {}\nKDUMP full {:?}\nKDUMP own {:?}\n{}", full.len(), own.len(), tally(&full), tally(&own), kinds.iter().map(|(k, n)| format!("KDUMP {n} {k}")).collect::<Vec<_>>().join("\n"));
}
