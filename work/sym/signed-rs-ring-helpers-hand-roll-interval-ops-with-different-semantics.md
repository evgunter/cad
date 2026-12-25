---
id: signed-rs-ring-helpers-hand-roll-interval-ops-with-different-semantics
kind: issue
title: sym/signed.rs's ring_abs, ring_min and ring_max hand-roll Interval's ops without its decoration, under a retired type's names
status: open
opened: 2026-10-01
priority: P3
cost: E
refs: [the-decision-read-answers-theorems-the-must-carry-stations-would-prove]
---

`crates/geom-core/src/sym/signed.rs`'s deep enclosure (`enclose_indet`)
encloses the `abs`, `min` and `max` atoms through `ring_abs`, `ring_min`
and `ring_max`. They were written against `RingInterval`, a type that
`Interval` replaced: they keep its name, hand-build their results with
`from_bounds`, and do not carry the decoration forward the way
`Interval`'s own `abs`, `min` and `max` do.

The `sqrt` half of the original finding (PR 2468's review) is fixed: that
arm goes through `Interval::sqrt` on the clamped radicand, with the
argument stated beside it.

**Done when** the three helpers are gone, their callers use `Interval`'s
own ops (or the reason for dropping the decoration is stated at
`enclose_indet`), and the counts `m10_9_pins_interval` and
`sym_9_retry_interval` pin are re-read after it.

**2026-12-24 (tracker clean-up):** Trimmed to what remains. P3 and E, from P2 and M: three small helpers on one enclosure, with no wrong read known.
