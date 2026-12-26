---
id: a-revolve-vertex-read-as-on-the-axis-is-recorded-nowhere
kind: issue
title: A revolve reads a vertex as on the axis, and a loft a corner or side as fixed between sections, from values; this changes the cells and nothing records it
status: open
opened: 2026-12-23
priority: P2
cost: M
design: true
---

Found by the designers of `a-revolves-wall-classification-is-no-door-row`,
by reading.

`crates/sweep/src/revolve/axis.rs` reads each profile vertex's distance
from the axis and sets `VertexClass::pinned` where it is no radius. A
pinned vertex sweeps a pole and an unpinned one a rim circle, and a
segment with both ends pinned sweeps no wall at all. So the reading
changes which cells the body has, which `[verdicts.consumers]` calls a
structural act and says is recorded. `sweep::revolve` records only the
half turn's coplanar caps, so the `unproven-coincidence` lint never hears
that a shaft is solid only at the numbers typed.

**The open question** is noise. A solid shaft is ordinarily drawn with a
typed 0 for its axis end, and a typed number is a variable, so recording
the act as it stands could report every solid of revolution. Say what a
document that means "on the axis" writes, and whether the finding is
worth its noise where it is not written, before building.

**No false proof was found.** A cone whose tip is drawn at `(x, h)`, `x` a
variable at 0, set into a plate whose top is at `h`: the door proves the
tip on the plate's face, and rightly, since the tip is at height `h` for
every `x` (at `x = 0.1` the pair builds too and proves the same). The
pinned vertex is stored where its two coordinates place it, which reads
`x`, so a row that turns on `x` reads it. The act changes which cells there
are and not the form of any, so there is no form here to mark.

**The full turn is the same question.** `crates/editor-core/src/eval/wire.rs`
wires `Revolution::Full` where the typed angle reads as a whole turn
(`Decision::RevolveFullTurn`), and `Revolution::Partial` otherwise. The
walls' surfaces are the same either way; what depends on it is that the
walls close on themselves and there are no caps. A document that means
"all the way round" at a typed 2π is told nothing. Settle the two
together.

## Merged from a-lofts-pinned-corner-is-read-from-values-and-recorded-nowhere

`crates/sweep/src/loft/stacking.rs` decides from values whether a corner
is one world point in two adjacent sections (`corner_pinned`) and whether
a whole side is one curve in both (`rim_pinned`). A pinned corner is one
vertex where a moving one sweeps an edge, and a held side sweeps no wall,
so this too changes which cells the body has, and nothing records it.
The noise question is the same one, and one answer should serve both.

A false proof is possible on paper here: two sections sharing a corner at
`(0, k)` and `(0, h)` with `k = h` at the numbers keep the first
section's point, so a row that reads it as the second's would prove for
every `h`. No such row could be built, since every union tried at the
loft's caps refuses at the spline wall's corner (`NormalAtSplineCrease`,
`SplineCrossingUnsettled`). The mark is owed with the first boolean that
builds there.
