---
id: a-copys-slides-enter-a-datums-reach-as-their-net-displacement
kind: issue
title: A copy carrying a datum's chart counts its slides as the motion's net displacement, where its own fold and a direct placement count each written slide
status: open
opened: 2026-12-01
priority: P3
cost: E
---


Found by review of the fix for
`a-datum-readers-reach-counts-the-datums-origin-twice`.

A copy that reads a datum hands that datum's chart its reach about the
datum's origin. The reach is the copy's own reach plus the distance from
where its solved motion stands its origin to the datum's origin
(`crates/editor-core/src/eval/wire.rs` `fold_with`, the `reach_past`
call near line 1104). The copy's written slides therefore enter as their
net displacement.

The copy's own fold arm and a direct placement count each written slide
by `|by|` (`crates/editor-core/src/mate/solve.rs` `arm_of`, `let slid`
near line 1266). DESIGN `[placement.values]` says the band is levered by
"the reach of what the turn carries … written slides included"
(`docs/DESIGN.md` near line 1799).

Where a copy's slides cancel, or run back toward the datum, the datum's
chart is decided over less than the same copy placed directly would be.
The question is which the clause means: each slide's lever, or where the
slides stand the copy. A slide runs along an axis the turn carries, so
each one is levered separately even when they cancel. That reading
favours `Σ|by|`.
