//! **Every crate that decides a predicate name runs a roster, and every
//! name a predicate literal references is one some crate decides.**
//!
//! A roster (`crates/<crate>/tests/recourse_roster.rs`, on the shared
//! harness `test_utils::source::roster_violations`) holds that its
//! crate's census reads every site it meets. This row walks every
//! crate's `src`, and **a crate with a decide site that runs no roster
//! is red**: read off the tree, with no list of crates excused.
//!
//! **References.** A literal a `predicate` field or comparison names
//! (`predicate: Some("…")`, `d.predicate == Some("…")`, every
//! alternative of a `Some("a" | "b")` pattern), in a crate's `src` or
//! its `tests/`, is a second spelling of a name some door decides. It
//! has to resolve against the union of every crate's census (its `src`,
//! each roster crate's built with its own roster's carriers via
//! `test_utils::source::crate_roster`, and the names its `tests/`
//! decide), so a fixture that outlives a rename is red here.
//!
//! - **A deliberate negative** — a hand-built cause, a name asserted
//!   absent — says so with `// UNDECIDED-NAME: <why>` on the line above,
//!   its why its own. The marker belongs to test code alone (a
//!   `#[cfg(test)]` item, a file a test-only `mod` mounts, or `tests/`):
//!   one in production code is red, since a production name nothing
//!   decides needs a home, not a marker. And it ratchets the other way
//!   too: a marked name some census decides is red ("drop the marker").
//! - **A hold.** A crate that decides names and runs no roster
//!   (`crates/<crate>/tests/recourse_roster.rs`, whose carriers the
//!   census reads with) holds a name only where it spells it as decided
//!   — a `const` of it (`test_utils::source::held_spellings`) — never at
//!   a reference or an arbitrary literal. Once a roster reads it, the
//!   name resolves on its own.
//! - **A closed type's table** (profile's `Gate`, sweep's blend
//!   decisions, geom-brep's pose and pair decisions, editor-core's
//!   `decisions!`) is no hold: its crate's roster declares it
//!   (`NameCarrier::Table`), so its names are in the census union like
//!   any other, and a label table no roster declares holds nothing.
//!
//! **When it runs.** It walks the whole tree, so it is in the slow set:
//! a PR runs it only when the PR names it, and the nightly every night.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::{BTreeMap, BTreeSet};
use test_utils::source::{
    PredicateCensus, SiteNames, crate_roster, held_spellings, holds_rust_sources, predicate_census,
    repo_root, test_references,
};

/// A crate as this row reads it.
struct Crate {
    census: PredicateCensus,
    runs_roster: bool,
    /// The names its `tests/` decide, which a suite's own reference may
    /// name.
    test_names: BTreeSet<String>,
    /// The references its `tests/` hold, found and marked, each
    /// `(name, <file>:<line>)` relative to `tests`.
    test_refs: (SiteNames, SiteNames),
}

/// Every crate under `crates/` with a `src`, read once.
fn crates() -> BTreeMap<String, Crate> {
    let root = repo_root(env!("CARGO_MANIFEST_DIR")).join("crates");
    let mut out = BTreeMap::new();
    for entry in std::fs::read_dir(&root).expect("a readable crates directory") {
        let dir = entry.expect("a readable entry").path();
        let src = dir.join("src");
        if !src.is_dir() {
            continue;
        }
        let roster = crate_roster(&dir);
        let runs_roster = roster.is_some();
        let carriers = roster.unwrap_or_default();
        let name = dir.file_name().unwrap().to_string_lossy().into_owned();
        let tests = dir.join("tests");
        let test_names = if holds_rust_sources(&tests) {
            predicate_census(&tests, &[]).names
        } else {
            BTreeSet::new()
        };
        out.insert(
            name,
            Crate {
                census: predicate_census(&src, &carriers),
                runs_roster,
                test_names,
                test_refs: test_references(&tests),
            },
        );
    }
    out
}

/// Whether a census found any site: a name, or one it could not read.
fn has_sites(census: &PredicateCensus) -> bool {
    !census.names.is_empty()
        || !census.indirect.is_empty()
        || !census.consts.is_empty()
        || !census.unreadable.is_empty()
}

/// **Every crate with a site runs a roster, and every referenced name
/// resolves.** One walk of the tree for both halves.
#[test]
fn every_deciding_crate_runs_a_roster_and_every_referenced_name_is_decided() {
    // Pinned red at every ε row (the walk reads no ε) while
    // `work/germ/the-coverage-cannot-read-curve-face-pose-meridian-as-decided`
    // stays open: `meridian_rows.rs` references a name the census reads
    // nowhere as decided.
    test_utils::pinned_red::row(
        1e-9,
        &test_utils::pinned_red::EVERY_ROW,
        "the predicate-name coverage",
        &[
            "meridian_rows.rs:",
            "curve_face_pose_meridian — a predicate literal no crate decides",
        ],
        every_referenced_name_is_decided,
    );
}

/// The row [`every_deciding_crate_runs_a_roster_and_every_referenced_name_is_decided`] runs.
fn every_referenced_name_is_decided() {
    let crates = crates();
    let root = repo_root(env!("CARGO_MANIFEST_DIR"));
    let mut out = Vec::new();
    for (name, c) in &crates {
        if has_sites(&c.census) && !c.runs_roster {
            out.push(format!(
                "`{name}` decides predicate names and runs no roster — give it \
                 `tests/recourse_roster.rs` on `test_utils::source::roster_violations`"
            ));
        }
    }
    let union: BTreeSet<String> = crates
        .values()
        .flat_map(|c| c.census.names.iter().chain(&c.test_names).cloned())
        .collect();
    assert!(!union.is_empty(), "the census read no name anywhere");
    let crates_dir = root.join("crates");
    // A crate that runs no roster holds a name only where it spells it
    // as decided — a `const` of it — never at a reference and never at
    // an arbitrary literal.
    let held: BTreeMap<&str, BTreeSet<String>> = crates
        .iter()
        .filter(|(_, c)| !c.runs_roster && has_sites(&c.census))
        .map(|(name, _)| {
            (
                name.as_str(),
                held_spellings(&crates_dir.join(name).join("src")),
            )
        })
        .collect();
    for (name, c) in &crates {
        let sites = c
            .census
            .references
            .iter()
            .map(|(r, site)| (r, format!("crates/{name}/src/{site}")))
            .chain(
                c.test_refs
                    .0
                    .iter()
                    .map(|(r, site)| (r, format!("crates/{name}/tests/{site}"))),
            );
        for (referenced, site) in sites {
            if union.contains(referenced) {
                continue;
            }
            if !held.values().any(|names| names.contains(referenced)) {
                out.push(format!(
                    "{site}: {referenced} — a predicate literal no crate decides: spell it as \
                     the door does, route it through the door's const, or, in test code, mark \
                     a deliberate negative `// UNDECIDED-NAME: <why>` on the line above"
                ));
            }
        }
        // The other half of the marker's ratchet: a marked name some
        // census decides is a reference, and the marker a stale claim.
        let marked = c
            .census
            .marked_references
            .iter()
            .map(|(r, site)| (r, format!("crates/{name}/src/{site}")))
            .chain(
                c.test_refs
                    .1
                    .iter()
                    .map(|(r, site)| (r, format!("crates/{name}/tests/{site}"))),
            );
        for (referenced, site) in marked {
            if union.contains(referenced) || held.values().any(|names| names.contains(referenced)) {
                out.push(format!(
                    "{site}: {referenced} is decided now — drop its `UNDECIDED-NAME` marker"
                ));
            }
        }
        for site in &c.census.misplaced_markers {
            out.push(format!(
                "crates/{name}/src/{site}: an `UNDECIDED-NAME` marker outside test code — a \
                 production name nothing decides needs a home (a door, or the door's const), \
                 not a marker"
            ));
        }
    }
    assert!(out.is_empty(), "{}", out.join("\n"));
}
