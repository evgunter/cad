---
id: an-edge-within-the-band-strip-of-a-glued-line-is-not-read-as-a-touch
kind: issue
title: An edge that passes a glued tangent line within the band's strip, meeting it nowhere, keeps the crossing layer's refusal rather than being read as a touch
status: open
opened: 2026-12-01
priority: P2
cost: M
---


Filed by `tang/glued-locus-touch` (PR 7936), from its first review's M1.

## The strip

Beside a glued tangent line the two carriers part to second order: a
point at lateral offset `s` from the line, on one carrier, stands
`s²/2R` off the other (`R` the pair's relative radius). The zero band is
therefore a strip of half-width `√(2R·zero)` about the line, not the
line, and the escalation band one of `√(2R·escalate)`.

The crossing layer reads an edge touching the partner on the line from
the glue's decision (`boolean/reduce.rs` `touch_on_glued_locus`). An
edge the arms deferred that meets the line nowhere has come within the
strip off it. It keeps its deferral and refuses `CurvedPierceUnsupported`
as before the line was read. That is typed, but it is a touch (a rim
passing within the band of a wall it is tangent to) that the kernel
could answer.

## The pose

The flat-cap boss against the unit disc with a bore whose rim passes
the ruling at `s`
(`sweep/tests/a_touch_on_a_glued_tangent_line_reads_the_glues_decision.rs`
`a_bore_rim_beside_the_glued_line_refuses_within_the_strip`):
- at the default ε, `s = 3e-5` and `1e-4` refuse, and `1e-3` answers;
- at 1e-6, `1e-3` refuses as well;
- at 1e-12, all three answer.

## Owed

Read such an edge as a touch at its nearest approach to the line, with
the margin that decided it in the band, or decide that it stays a
refusal and say so in C7's terms. The pin turns either way.

## A second case (PR 7936's second review, NOTE-1)

The strip is read only where the edge meets the line nowhere. An edge that does meet the line, at a point that lands outside the partner face (`Landing::Out`) at a shallow angle, can still pass within the strip beside the line inside the face's trim. `touch_on_glued_locus` answers no event there, without reading the strip. No row reaches it today. It belongs with this row's reading.
