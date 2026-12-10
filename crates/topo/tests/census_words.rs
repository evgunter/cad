//! **Every census predicate a node's verdict log carries has words**
//! (`topo::decision_words`): a finish that runs the census logs its
//! decisions, and an editor's diagnosis names the one that flipped.

#![allow(clippy::expect_used)]

use std::collections::BTreeSet;

use geom_core::Tol;
use topo::Body;
use topo::test_support::{CylFrame, cyl_wall_sheet, holed_block, seamless_drum, straddle_seat};

/// The `pm_census_*` predicates tier 3′ logs over `body`, its census
/// among them.
fn logged(body: &Body<f64>) -> BTreeSet<&'static str> {
    let tol = Tol::witness();
    let (_, log) = geom_core::k_stats::detached(|| {
        topo::validate_pseudomanifold(body, &Default::default(), tol)
    });
    let names = log.recorded().verdicts.iter().map(|v| v.predicate);
    names.filter(|p| p.starts_with("pm_census_")).collect()
}

/// **Each `pm_census_*` predicate tier 3′ logs over a seat straddling a
/// post, a holed block, a drum and a cylinder wall has words.**
///
/// Red where the census logs a predicate `decision_words` has no words
/// for, or (the anti-vacuity half) where it no longer logs the edge–face
/// residual and the parallel read the gate's flip moved diagnoses onto.
#[test]
fn every_census_predicate_on_the_log_has_words() {
    let tol = Tol::witness();
    let mut wall = Body::<f64>::new();
    cyl_wall_sheet(
        &mut wall,
        CylFrame::canonical(1.0),
        (0.0, 3.0),
        (0.0, 1.0),
        tol,
    );
    let bodies = [
        straddle_seat(tol).body,
        holed_block::<f64>(4.0, &[1.0, 3.0], tol),
        seamless_drum::<f64>(0.8125, 1.0, tol),
        wall,
    ];
    let logged: BTreeSet<&str> = bodies.iter().flat_map(logged).collect();
    for p in ["pm_census_ef_residual", "pm_census_ee_parallel"] {
        assert!(logged.contains(p), "the census logs no {p}: {logged:?}");
    }
    let wordless: Vec<&str> = logged
        .iter()
        .copied()
        .filter(|p| topo::decision_words(p).is_none())
        .collect();
    assert!(
        wordless.is_empty(),
        "logged with no words: {wordless:?} (of {logged:?})"
    );
}

/// **Every `pm_census_*` name topo's production sources spell has
/// words**: each string literal naming a census predicate outside a
/// test item, in any file but the words table itself, read by
/// `topo::decision_words`. The row above is what a run logs; this one
/// is every name a run could log, whether or not a fixture reaches it.
///
/// Red where a census predicate is spelled with no words for it, or
/// (the anti-vacuity half) where the scan finds fewer names than the
/// census's passes spell.
///
/// Blind to a name assembled at runtime, which no literal spells, and
/// to a literal with `//` before it on its own line (read as a comment,
/// though a string such as `"a//b"` can put it there).
#[test]
fn every_census_name_spelled_has_words() {
    use test_utils::source::{balanced_end, code_only, repo_root, rust_sources};
    let root = repo_root(env!("CARGO_MANIFEST_DIR"));
    let table = root.join("crates/topo/src/boolean/mod.rs");
    let mut names = BTreeSet::new();
    for path in rust_sources(&root.join("crates/topo/src")) {
        if path == table {
            continue;
        }
        let text = std::fs::read_to_string(&path).expect("a readable source");
        if !text.contains("\"pm_census_") {
            continue;
        }
        let bare = code_only(&text);
        // Each `#[cfg(test)]` item: to its `;`, or its body's `}`.
        let tests: Vec<std::ops::RangeInclusive<usize>> = bare
            .match_indices("#[cfg(test)]")
            .map(|(at, _)| {
                let open = at + bare[at..].find(['{', ';']).expect("an item");
                let end = match bare.as_bytes()[open] {
                    b'{' => balanced_end(&bare, open).expect("a closed item"),
                    _ => open,
                };
                at..=end
            })
            .collect();
        // A literal: blank in the code view, past no `//` on its line,
        // and in no test item.
        for (at, _) in text.match_indices("\"pm_census_") {
            let line = &text[text[..at].rfind('\n').map_or(0, |i| i + 1)..at];
            if bare.as_bytes()[at] != b' '
                || line.contains("//")
                || tests.iter().any(|t| t.contains(&at))
            {
                continue;
            }
            let name: String = text[at + 1..].chars().take_while(|c| *c != '"').collect();
            names.insert(name);
        }
    }
    assert!(
        names.len() > 40,
        "the scan found {} census names: {names:?}",
        names.len()
    );
    let wordless: Vec<&String> = names
        .iter()
        .filter(|p| topo::decision_words(p).is_none())
        .collect();
    assert!(wordless.is_empty(), "spelled with no words: {wordless:?}");
}
