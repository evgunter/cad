---
id: a-revolve-vertex-read-as-on-the-axis-is-recorded-nowhere
kind: issue
title: A revolve reads a profile vertex as on the axis from its values, which changes the cells, and nothing records it
status: open
opened: 2026-12-23
priority: P2
cost: M
design: true
---

Found by the designers of `a-revolves-wall-classification-is-no-door-row`,
by reading; no scene was built.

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
