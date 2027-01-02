---
id: path-sweeps-leg-two-turn-escalates-its-mapped-source-at-interval-at-1e-12
kind: issue
title: editor-core: the path_sweeps corpus document's node 72 (leg 2's turn) escalates its minted edge's mapped source at Interval at 1e-12, so two corpus rows are red there (since PR 8577 added it)
status: open
opened: 2026-12-23
priority: P2
cost: M
---


Found by GREEN's lane A (`green/four-rows-1220`), from
`work/green/main-red-four-rows-red-before-the-nightly-1220-window-that-no-open-row-names.md`.

## Measured

At ε 1e-12, on main `4a8d1258f4` (hosted probe 51172909047), the
`path_sweeps` corpus document's node 72 fails at `Interval`, where at
`f64` it builds. It refuses at `PathSweep(Build { place: Leg 2, source:
Turn { leg 2, … DescriptionUncertified { edge: Minted, error: Escalated {
check: MappedSource, cause: Indeterminate { margin: [0, 1.014e-12] … } } } } })`.
Nodes 97 and 105 are poisoned through it. Two rows read it:

- `m4_pr8_corpus_interval::every_document_evaluates_green_at_interval`
  (`crates/editor-core/tests/m4_pr8_corpus_interval.rs:27`): "path_sweeps:
  3 node(s) did not evaluate green under Interval";
- `m10_p_fence::the_corpus_evaluation_at_interval_has_the_f64_outcomes`
  (`crates/editor-core/tests/m10_p_fence.rs:352`): node 72 reads `failed`
  where `f64` reads its body and points, and 97 and 105 read `poisoned
  through` it.

The default ε and 1e-6 pass both rows.

Bisected on hosted probes: green at `0ebf7a56a1` (51207939954 and the
probes before it), red at `23ac90945c` (PR 8597's merge, `work/` only).
The one merge between them that touches code is PYDOOR's PR 8577
(`pydoor/sweep-eval`, merge `9d479e7bc7`, 2026-12-06), which adds the
`path_sweeps` document to the corpus. So both rows have been red at
1e-12 since that document arrived. The enclosure's width (about one
band) is what escalates.

GREEN pinned both rows red at 1e-12 alone with `pinned_red::row`.

## The question

Should leg 2's turn certify its minted edge at `Interval` at 1e-12? If
it should, fix the mapped-source reading (or the turn's geometry) so
the edge certifies, and drop both pins. If its escalation is the
document's honest answer at that band, give the document a pose that
clears it, or a named reading in both rows.

Reproduce:

    CAD_TOLERANCE_EPS=1e-12 cargo nextest run --profile ci -p editor-core --ignore-default-filter \
      -E 'binary_id(editor-core::all) & (test(=m10_p_fence::the_corpus_evaluation_at_interval_has_the_f64_outcomes) | test(=m4_pr8_corpus_interval::every_document_evaluates_green_at_interval))'

## 2026-12-24: at the least ε, 1.37e-12, the stop is the edge's envelope

The mapped source's `[0, 1.014e-12]` is under the zero at 1.37e-12, and node 72 stops one reading later: `DescriptionUncertified { edge: Keyed(EdgeKey(21v1)), error: Row { surface: SurfaceKey(10v1), refusal: ImageEscalated { check: Envelope, .. } } }`, enclosure `[0, 1.4369e-12]` (`geom_brep::EnvelopeRead::Envelope`). Main at `bdca7df337` reads the same at that ε, so the admission floor's branch does not move it.

A third row reads the node, and is red and unpinned: `m10_di_dual_corpus::at_rest_census_verdicts_match_f64_at_interval` stops at `path_sweeps`, whose census has no body to look at under `Interval`. It is red on main at 1e-12 with the same text. At 1.37e-12 main stops before it, on `loft_prism`, whose pin there does not name that ε.

**2026-12-28 (GREEN, lane C, round 13).** A third row reads it:
`m10_di_dual_corpus::at_rest_census_verdicts_match_f64_at_interval` at the
least ε, where the `Interval` census of `path_sweeps` has no body ("node … is
poisoned by the failure at node …") and the `f64` census reads one. `loft_prism`'s
pin stopped that row before it reached `path_sweeps` until the pin came off, so
it is pinned there at the least ε on this row.
