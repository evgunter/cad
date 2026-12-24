---
id: a-diff-to-a-shared-fixture-list-skips-the-slow-rows-that-iterate-it
kind: issue
title: The PR gate does not run the slow rows that read a shared fixture list, or a data file by a built name or from another crate, when a diff edits only that data
status: open
opened: 2026-11-17
priority: P3
cost: M
---


Filed by the EXPORT orchestrator from the full review of PR 7077 (`export/void-shells`), 2026-11-17.

## What happened

PR 7077 added a `voided` body to step-export's shared fixture corpus (`crates/step-export/tests/common`, `SOLID_FIXTURES`, the corpus lists the import tests read). Two slow-set rows iterate those lists:
- `step-import` `perf12_census_goldens::the_import_census_verdicts_are_goldened_bit_exact` (a census golden per ε row);
- `step-export` `m5_pr13_curved::the_export_corpus_obeys_the_exactness_frame_sense_and_nurbs_laws`.

The reviewer ran both locally and both went red. Hosted CI on the head (run 44165309662) was green, because `ci.yml` runs only the slow tests a diff *adds or edits*, and this diff edited the list, not the tests. Merged, the PR would have reddened the nightly.

## The class

A slow-set test whose input is a shared list (a fixture corpus, a census table, a named-files array) is coupled to every diff that changes that list. The change filter selects slow tests by the test file's own path or name appearing in the diff, so it cannot see the coupling. Every corpus-iterating slow row is exposed the same way.

## Where to look

- `scripts/ci-filter.py`: how slow-set rows are selected (the "slow-set tests this diff adds or edits" step).
- `.config/nextest.toml`'s `ci` filter: the slow set.
- Candidate shapes, for the owner to weigh: a declared map from a shared-list file to the slow rows that read it; or treating an edit to a `tests/common` / fixture path as an edit to every slow row in that crate.

## Done when

A diff that adds an entry to a shared fixture list runs, on its PR, the slow-set rows that iterate that list.

## Not closed by the file rule (GREEN `green/slow-row-selection`, 2026-11-21)

The slow-set step now also selects a slow row whose own file the diff
edits (`scripts/slow_set.py`, `is_edited`), and a file whose string
literals spell an edited data file's name. Neither reaches this row:
replaying PR 7077's merge `d1d7edf0fd` with only
`crates/step-export/tests/common/mod.rs` and
`crates/step-import/tests/common/mod.rs` in the diff selects nothing
through them (`step-export:file:common` names a module no slow row's path
carries). A helper module's edit reaches its readers only when it moves an
item another file names, which needs item-level reading across files.

2026-12-24 (tracker clean-up), another shape of the gap, from the closed
`a-src-change-that-moves-a-decide-site-skips-its-crates-recourse-roster`: a slow
behaviour row that guards an upstream crate. PR 6815 changed `geom_brep::certify`'s
stated-image route and turned topo's
`a_bending_carrier_on_a_spline_wall_takes_the_general_lane::a_stated_wrong_general_row_keeps_its_term_{f64,interval}`
red on main, unseen until the nightly. Such a row needs selecting by the paths it guards.

## Merged from `a-slow-row-reaching-its-data-file-by-a-built-name-is-not-gated` (2026-12-24, tracker clean-up)

The other half of the gap: a slow row that reaches a data file, a golden or a fixture, in a way no string literal shows. `edited_tokens` (`scripts/check-fast-set-times.py`) treats a Rust file as edited when one of its literals spells the name of an edited non-Rust file. It misses:

- **A name the test builds.** Replaying PR 6956's data-only edits (merge `796eac568e`), five re-cut `crates/step-export/tests/fixtures/*.step` files select nothing: their reader adds the extension to a stem, or walks the directory.
- **A reader in another crate.** ci.yml's slow-set step runs `($pkgs) & <selection>`, with `$pkgs` the change filter's seeds, so a reader in a crate that the diff seeds nothing in is dropped after selection.

A base name that two crates share over-selects, at a few seconds' cost. That is no defect.

A cheap widening: also match a literal that spells the edited file's parent directory (`"tests/fixtures"`). Measure it by replaying the selection over recent merges against the nightly's per-test times.

**Done when** both kinds of edit, to a shared list and to a data file alone, run the slow rows that read them on the PR. The wider canary that Ev priced and put off is `work/vigil/a-stored-data-change-runs-none-of-the-slow-rows-that-read-it.md`.
