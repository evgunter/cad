---
id: a-solid-whose-only-ties-are-shared-point-keys-gets-no-sides-reading-at-the-gate
kind: issue
title: census::confirm_only reads nothing when a solid holds no record, so a solid whose only in-solid ties are shared point keys gets no sides reading at the gate
status: open
opened: 2026-12-06
priority: P1
cost: E
refs: [a-planar-slit-keel-or-pinch-inside-one-solid-reads-as-a-crossing-at-the-gate]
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
