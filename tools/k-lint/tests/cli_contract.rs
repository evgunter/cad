//! The CLI's THREE EXIT VOICES, pinned.
//!
//! The lint is a gate: a finding fails the CI row. That only works if
//! the three outcomes stay mechanically distinguishable — a finding, a
//! harness that could not run, and a clean sweep — so each gets an
//! executable pin here rather than living in prose. The discipline
//! message is asserted by stable substrings (the wording is polish;
//! the substance — "do NOT change the geometry", the numbered
//! recourse, "the one forbidden move" — is the contract).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use k_lint::EXPECTED_HEADER as HEADER;
use std::process::{Command, Output};

/// Writes `text` to a uniquely named file under the test's scratch dir
/// and returns the path.
fn csv(name: &str, text: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("k-lint-cli-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join(name);
    std::fs::write(&path, text).unwrap();
    path
}

fn run(args: &[&std::path::Path]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_k-lint"))
        .args(args)
        .output()
        .expect("k-lint binary runs")
}

fn stdout(o: &Output) -> String {
    String::from_utf8(o.stdout.clone()).unwrap()
}
fn stderr(o: &Output) -> String {
    String::from_utf8(o.stderr.clone()).unwrap()
}

/// VOICE (c): a clean sweep exits 0 and says so on stdout, with
/// nothing on stderr.
#[test]
fn clean_exits_zero() {
    // Definite, far above the band; and a zero at machine noise.
    let path = csv(
        "clean.csv",
        &format!(
            "{HEADER}\n\
             demo/az,volume_backstop,2.0,1e-9,1e-8,positive\n\
             demo/az,pm_census_ee_span,1e-16,1e-9,1e-8,zero\n"
        ),
    );
    let out = run(&[&path]);
    assert_eq!(out.status.code(), Some(0), "clean sweep exits 0");
    assert!(stdout(&out).contains("clean — no margin crowds a decision boundary"));
    assert_eq!(stderr(&out), "", "a clean run is silent on stderr");
}

/// VOICE (a): a finding FAILS, and the failure leads with the
/// interpretation discipline. This is the gate flip's whole content.
#[test]
fn findings_fail_with_the_discipline_message() {
    // An in-band (indeterminate) sample — rule 1, the #99 class — plus
    // a definite margin below the baseline floor.
    let path = csv(
        "findings.csv",
        &format!(
            "{HEADER}\n\
             demo/bracket,carrier_line_circle,2.315e-6,1e-6,1e-5,indeterminate\n\
             demo/bracket,volume_backstop,3.9e-6,1e-9,1e-8,positive\n"
        ),
    );
    let out = run(&[&path]);
    assert_eq!(
        out.status.code(),
        Some(2),
        "findings exit 2 — nonzero, and distinct from harness breakage"
    );
    // The flags themselves still print, in full, on stdout.
    let so = stdout(&out);
    assert!(
        so.contains("2 samples (0 symbolic, 2 classified), 2 flagged"),
        "summary line: {so}"
    );
    assert!(so.contains("FLAG demo/bracket:carrier_line_circle"), "{so}");

    // The verdict is on stderr, so it survives a redirected stdout.
    let se = stderr(&out);
    for pin in [
        "GATE FAILED",
        "the margin distribution changed",
        "crowd a decision",
        "do NOT change the geometry",
        "evidence ABOUT THE MARGIN DISTRIBUTION",
        "not a geometry defect",
        "Recourse, in order",
        "docs/K-REPORT.md",
        "demote this row to advisory",
        "Changing geometry to get under a lint threshold is the one forbidden move",
    ] {
        assert!(se.contains(pin), "discipline message missing {pin:?}: {se}");
    }
    assert!(se.contains("2 margin(s)"), "the count is reported: {se}");
}

/// **The flags are counted by decision, past the listing's cap**: 250
/// flags of one decision and one of another, sorted last in the file, are
/// both in the counts, the most flagged first, while the listing stops at
/// 200.
#[test]
fn every_flag_is_counted_by_decision_past_the_cap() {
    let mut text = format!("{HEADER}\n");
    for _ in 0..250 {
        text.push_str("demo/a,near_the_floor,3e-5,1e-9,1e-8,positive\n");
    }
    text.push_str("demo/a,in_the_band,2e-9,1e-9,1e-8,indeterminate\n");
    let out = run(&[&csv("by-decision.csv", &text)]);
    assert_eq!(out.status.code(), Some(2), "the counts gate nothing new");
    let so = stdout(&out);
    let most = "near_the_floor: 250 flagged — rule 1: 0, rule 2: 0, rule 3: 250";
    let least = "in_the_band: 1 flagged — rule 1: 1, rule 2: 0, rule 3: 0";
    let at = |line: &str| {
        so.find(line)
            .unwrap_or_else(|| panic!("missing {line:?}: {so}"))
    };
    assert!(at(most) < at(least), "the most flagged first: {so}");
    assert_eq!(so.matches("  FLAG ").count(), 200, "the listing is capped");
    assert!(
        !so.contains("FLAG demo/a:in_the_band"),
        "and hides it: {so}"
    );
}

/// VOICE (b): harness breakage — a malformed row — is its OWN voice.
/// Same failing row, different meaning: the lint could not run, so it
/// says nothing about geometry and must not print the discipline text.
#[test]
fn malformed_csv_is_harness_breakage_not_a_finding() {
    let path = csv(
        "malformed.csv",
        &format!("{HEADER}\ndemo/az,volume_backstop,NOT_A_FLOAT,1e-9,1e-8,positive\n"),
    );
    let out = run(&[&path]);
    assert_eq!(out.status.code(), Some(1), "harness breakage exits 1");
    let se = stderr(&out);
    assert!(
        se.contains("malformed sweep row (harness breakage)"),
        "breakage names itself: {se}"
    );
    assert!(
        !se.contains("forbidden move") && !se.contains("GATE FAILED"),
        "breakage must not wear the findings voice: {se}"
    );
}

/// An unknown outcome string is breakage too (a sweep-format drift
/// that scored silently CLEAN would disarm the whole gate).
#[test]
fn unknown_outcome_is_harness_breakage() {
    let path = csv(
        "unknown-outcome.csv",
        &format!("{HEADER}\ndemo/az,volume_backstop,2.0,1e-9,1e-8,perhaps\n"),
    );
    let out = run(&[&path]);
    assert_eq!(out.status.code(), Some(1));
    assert!(stderr(&out).contains("harness breakage"));
}

/// A missing file, and no arguments at all, are breakage as well.
#[test]
fn missing_input_is_harness_breakage() {
    let missing = csv("exists.csv", "").with_file_name("nope.csv");
    let out = run(&[&missing]);
    assert_eq!(out.status.code(), Some(1));
    assert!(stderr(&out).contains("cannot read"));

    let out = run(&[]);
    assert_eq!(out.status.code(), Some(1));
    assert!(stderr(&out).contains("usage: k-lint"));
}

/// **A driver population is LINTED, and its symbolic column is
/// reported** — the row that would have caught the E6 gate going dark.
///
/// The symbolic identity tier writes `symbolic` rows; this lint
/// refused that token as harness breakage and exited 1 on the first one,
/// so every driver CSV was rejected unread while the CI row still
/// reported success (a separate `PIPESTATUS` defect, fixed in ci.yml).
/// Two things are pinned here: the file parses at all, and the counts
/// SAY how many of its samples never met a threshold, so a population
/// that is mostly symbolic cannot read as a clean classified one.
#[test]
fn a_symbolic_population_lints_clean_and_says_how_much_of_it_was_symbolic() {
    let path = csv(
        "driver-symbolic.csv",
        &format!(
            "{HEADER}\n\
             driver/slab_narrow,witness_at_mid_parameter,0e0,1e-100,1e-50,symbolic\n\
             driver/slab_narrow,carrier_endpoint_start,0e0,1e-100,1e-50,symbolic\n\
             driver/plate,carrier_endpoint_end,0e0,1e-100,1e-50,symbolic\n\
             driver/slab_narrow,volume_backstop,2.0,1e-9,1e-8,positive\n"
        ),
    );
    let out = run(&[&path]);
    assert_eq!(
        out.status.code(),
        Some(0),
        "a symbolic zero answers to no rule, so this file is clean: {}",
        stderr(&out)
    );
    let so = stdout(&out);
    assert!(
        so.contains("4 samples (3 symbolic, 1 classified), 0 flagged"),
        "the per-file line separates the two populations: {so}"
    );
    assert!(
        so.contains("TOTAL over 1 file(s): 4 samples (3 symbolic, 1 classified)"),
        "and so does the TOTAL: {so}"
    );
}

/// Findings anywhere in a MULTI-FILE run fail the whole run, and every
/// file is scanned first: the CI row lints all three ε rows in one
/// invocation, so an early clean file must not short-circuit the
/// verdict and a late one must not erase it.
#[test]
fn findings_in_any_file_fail_the_run() {
    let clean = csv(
        "multi-clean.csv",
        &format!("{HEADER}\ndemo/az,volume_backstop,2.0,1e-9,1e-8,positive\n"),
    );
    let dirty = csv(
        "multi-dirty.csv",
        &format!("{HEADER}\ndemo/az,volume_backstop,0.0,1e-6,1e-5,invalid\n"),
    );
    let out = run(&[&clean, &dirty, &clean]);
    assert_eq!(out.status.code(), Some(2));
    let so = stdout(&out);
    assert_eq!(
        so.matches("1 samples (0 symbolic, 1 classified), 0 flagged")
            .count(),
        2,
        "both clean files were scanned and reported: {so}"
    );
    assert!(stderr(&out).contains("1 margin(s)"));
}

/// Rule (2)'s ZERO arm is a tally, never a finding: a zero-classified
/// margin above `band_zero / 10²` prints per predicate with the
/// largest `|m| / band_zero` and the row it came from, and the run
/// exits 0. The rows are the lily's at 1e-12, where a root slack is the
/// arithmetic's own rounding and sits in the window by construction.
#[test]
fn the_zero_arm_is_tallied_and_does_not_gate() {
    let path = csv(
        "zero-arm.csv",
        &format!(
            "{HEADER}\n\
             demo/lily_walls,circle_torus_root_slack,1.9291935961799184e-14,1e-12,1e-11,zero\n\
             demo/lily_walls,circle_torus_root_slack,3.14912307142162e-13,1e-12,1e-11,zero\n\
             demo/lily_walls,circle_torus_meridian,1.0416e-14,1e-12,1e-11,zero\n\
             demo/az,pm_census_ee_span,5.3e-15,1e-12,1e-11,zero\n"
        ),
    );
    let out = run(&[&path]);
    let (so, se) = (stdout(&out), stderr(&out));
    assert_eq!(out.status.code(), Some(0), "the zero arm never gates: {se}");
    assert!(se.is_empty(), "no verdict to print: {se}");
    assert!(
        so.contains("4 classified), 0 flagged"),
        "a zero-arm sample is not a flag: {so}"
    );
    for pin in [
        "rule 2 zero arm (tallied, not gating): 3 zero-classified margin(s) above band_zero/10^2",
        "circle_torus_root_slack: 2, largest |m|/band_zero = 3.149e-1 — the margin uses 31% \
         of eps here (demo/lily_walls line 3, |m|=3.14912307142162e-13, band_zero=1e-12)",
        "circle_torus_meridian: 1, largest |m|/band_zero = 1.042e-2",
        "rule 2 zero arm (tallied, not gating) 3",
    ] {
        assert!(so.contains(pin), "tally missing {pin:?}: {so}");
    }
    assert!(
        !so.contains("pm_census_ee_span"),
        "a zero margin under band_zero/10^2 is not tallied: {so}"
    );
    assert!(
        so.contains("k-lint: clean on every gating rule — 3 zero-arm margin(s) tallied"),
        "the verdict line says what was tallied rather than reporting a bare clean: {so}"
    );
}

/// A `not_shown` sample answers to no rule, whatever its margin, and is
/// tallied by decision, the most first, so nobody sweeps again to see what
/// was set aside.
#[test]
fn what_was_not_shown_is_tallied_by_decision_and_does_not_gate() {
    let path = csv(
        "not-shown.csv",
        &format!(
            "{HEADER}\n\
             demo/lily,EndRunRead::Run,3e-8,1e-9,1e-8,not_shown\n\
             demo/lily,LinePatchRead::Winding,5e-9,1e-9,1e-8,not_shown\n\
             demo/lily,LinePatchRead::Winding,-2e-8,1e-9,1e-8,not_shown\n\
             demo/lily,LinePatchRead::Winding,2.0,1e-9,1e-8,positive\n"
        ),
    );
    let out = run(&[&path]);
    let so = stdout(&out);
    assert_eq!(out.status.code(), Some(0), "{so}");
    assert!(so.contains("4 classified), 0 flagged"), "{so}");
    let tally = "  not shown (tallied, no rule reads them): 3 sample(s) that settled nothing, by \
                 decision:\n    LinePatchRead::Winding: 2\n    EndRunRead::Run: 1\n";
    assert!(so.contains(tally), "{so}");
}

/// Rule (2)'s DEFINITE arm still gates beside a zero-arm tally: the
/// tally neither fails the run nor hides the finding next to it.
#[test]
fn the_definite_arm_still_fails_beside_a_zero_arm_tally() {
    let path = csv(
        "definite-arm.csv",
        &format!(
            "{HEADER}\n\
             demo/lily_walls,circle_torus_root_slack,3.14912307142162e-13,1e-12,1e-11,zero\n\
             demo/x,volume_backstop,3e-7,1e-9,1e-8,positive\n"
        ),
    );
    let out = run(&[&path]);
    let (so, se) = (stdout(&out), stderr(&out));
    assert_eq!(out.status.code(), Some(2), "the definite arm gates: {so}");
    assert!(
        so.contains("rule 2 — definite within 10^2 of the escalation threshold: 1"),
        "{so}"
    );
    assert!(
        so.contains("rule 2 zero arm (tallied, not gating): 1 zero-classified"),
        "{so}"
    );
    assert!(
        se.contains("1 margin(s)"),
        "only the definite sample gates: {se}"
    );
}
