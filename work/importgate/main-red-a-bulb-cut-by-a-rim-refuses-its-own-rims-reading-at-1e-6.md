---
id: main-red-a-bulb-cut-by-a-rim-refuses-its-own-rims-reading-at-1e-6
kind: issue
title: main red at 1e-6: the shallow-cut bulb refuses at import, its rim's reading against itself in band
status: open
opened: 2026-12-26
priority: P1
cost: E
---

Found by `importgate/marched-results` on 2026-12-26 at 74aafd7e87c, a merge of
main (`2fbbdaef7aa` did not have it, and neither did the main merged at
7f1cf03845b). With that branch's change switched off the answers are the same.

At ε 1e-6 two rows of `step-import` are red, at the import of
`tests/fixtures/doubling/bulb_shallow_cut.step`:

- `a_printed_rim_is_read_on_its_own_stretch::a_bulb_a_rim_cuts_across_is_reported_at_its_depth`
- `tier_gate::every_corpus_import_passes_the_shared_gate`, which wants
  `Pass(1, 1, 6, 12, 8)`

Both get two `LoopSelfMeetingUndecided` verdicts, an edge read against itself:

    Escalated(Indeterminate { margin: Value(9.983286369243303e-6), band: Band {
    zero: 1e-6, escalate: 9.999999999999999e-6 }, predicate:
    Some("geom::CarrierRead::PieceClear") })

The rim's own curve reads as clear of itself by just under the escalation band.
At ε 1e-9 both pass.

**Suspect, by its subject and not bisected:** `1f35f4c706a` (PR 10556,
`restfront/spline-loops`).

**Done when** both rows are green at 1e-6, with the bulb admitted or its refusal
shown to be true.
