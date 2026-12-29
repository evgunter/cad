---
id: the-nearest-whole-turn-and-what-is-left-is-written-at-five-places
kind: issue
title: The whole turn nearest a value, and what is left past it, is written out at five places in the embedding certificate
status: open
opened: 2026-12-29
priority: P4
---

Found by the review of PR 12195. `crates/topo/src/injective.rs` rounds a value's
distance from another to whole turns in several places, each with its own
arithmetic for what is left: `turns_toward` (with `wrap`), `past_turns`,
`copies_near`, `ChartCurve::deck`, and `posed_extent`, which writes
`turns_toward`'s formula by hand twice. `at_its_pole` does it by half turns.

They ask different things of what is left, so this is a matter of one helper for
the rounding and its remainder, and not of one rule for how much may be left.

## Done when

The rounding is written once, and each place says what it asks of the remainder.
