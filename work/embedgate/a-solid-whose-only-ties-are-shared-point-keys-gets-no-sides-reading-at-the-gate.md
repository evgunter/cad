---
id: a-solid-whose-only-ties-are-shared-point-keys-gets-no-sides-reading-at-the-gate
kind: issue
title: census::confirm_only reads nothing when a solid holds no record, so a solid whose only in-solid ties are shared point keys gets no sides reading at the gate
status: closed
opened: 2026-12-06
priority: P1
cost: E
refs: [a-planar-slit-keel-or-pinch-inside-one-solid-reads-as-a-crossing-at-the-gate]
closed: 2026-12-28
---


## Finding

Read by both designers of the self-contact fork (PR 8574, 2026-12-06),
not run. `topo/src/census/confirm_only.rs` `confirm_only` reads sides
only inside `if !contacts.is_empty()`, and never seeds from point keys;
`sweep_self_touch_points` reads point-key ties, but only in the
discovery direction, which the gate does not run. So a pinch on one
point key, with no record, is never read for sides at the gate: a
wrong-sided point-key pinch (a crossing at a shared point) would pass
tier 3′ there. Under PR 8574's recommendation the gate reads sides at
every tie, point keys included, so this becomes load-bearing when that
lands; until then the embedding question reads such a pinch as a
crossing anyway.

- 2026-12-23 — P1, from P2: a design page marks this as *Not yet*, and
  the gate would pass a wrong-sided pinch unread, and DESIGN carries the
  exception.

## Read 2026-12-26 (nothing run)

Does the finding still hold? Yes for the function: `confirm_only` (`crates/topo/src/census/confirm_only.rs`) takes its snapshot and calls `census::confirm_records` only inside `if !contacts.is_empty()`, and has no reading outside it but `decided_apart`, which is also over the records.
It is wider than a body with no record: `confirm_records` is handed the records (`Among::Records`), so a body with one record elsewhere likely leaves its unrecorded shared-point ties unread too. The one call of `sweep_self_touch_points` found is in `crates/topo/src/census.rs`, not in `confirm_only`.
Next step: a fix has to seed from point keys, and not only drop the `is_empty` guard.
- 2026-12-28 — closed: the gate reads them. `census::ties::tied_point_sides`, called
  by the gate, reads the sides at every point where two vertices of one solid
  share a key, with a record or without (9bb5ee9885, PR 8650). The row
  `the_gate_reads_the_sides_at_every_tied_point` holds it. DESIGN's *Not yet* went
  with this row.
