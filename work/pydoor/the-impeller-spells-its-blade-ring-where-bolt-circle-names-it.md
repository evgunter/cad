---
id: the-impeller-spells-its-blade-ring-where-bolt-circle-names-it
kind: issue
title: The impeller spells its blade ring as circular_pattern with RingStep::Full, which is what pncad::pattern::bolt_circle names
status: closed
opened: 2026-12-10
priority: P1
cost: E
refs: [the-tours-pattern-scenes-write-their-yields-by-hand]
closed: 2026-12-12
pr: 9038
branch: pydoor/impeller-bolt-circle
---


`demos/tour/src/impeller.rs:302` writes the impeller's blade ring as
`pncad::pattern::circular_pattern(.., RingStep::Full(pe("blades")))`.
`pncad::pattern::bolt_circle` (`crates/pncad/src/pattern.rs:254`,
2026-10-28) is exactly that call by name: "a full ring of `count`
copies of `source` about `axis`". No demo calls it.

The fix is one call: `bolt_circle(&doc, &k, pe("blades"), source,
target, axis)` in place of the `circular_pattern` call. Its digest
should not move, because the node is the same. Check whether
`heatsink` (`demos/tour/src/heatsink.rs:252`, `linear_pattern`) or
`assembly` have the same kind of preset a reader would reach for
first.

The same module's `recognise` (the display-only reading of a
placement back as the pattern it is) has no demo caller either. Where
the impeller's narration describes the ring, it can read it back
through `recognise` rather than restating it. That shows the round
trip a GUI would show.

`formwords/the-tours-pattern-scenes-write-their-yields-by-hand` is
the neighbouring row on the same sites, the yields and the splice. The
two can land together.

## Closed (2026-12-12, PR 9038)

The impeller's blade ring is `pncad::pattern::bolt_circle(&doc, &k,
pe("blades"), ..)`, the same node as the `circular_pattern(..,
RingStep::Full(..))` it replaces, and its `ops` text names it. Heatsink
and assembly have no preset to reach for: `bolt_circle` is the only named
preset in `pncad::pattern`, and both scenes are one-index
`linear_pattern` rows. No demo now calls `circular_pattern`. The
`recognise` read-back was left out: the narration is a static string
written before the recipe exists, and reading the ring back there would
not read naturally.
