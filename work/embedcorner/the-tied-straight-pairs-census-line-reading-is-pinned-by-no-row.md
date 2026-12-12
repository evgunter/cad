---
id: the-tied-straight-pairs-census-line-reading-is-pinned-by-no-row
kind: issue
title: Tier 3's census line reading of a tied straight pair is pinned by no row: dropping it reds nothing over topo and sweep
status: open
opened: 2026-12-12
priority: P3
---


Found by `embedcorner/coincident-tie-to-gate` (PR 8844), mutant M10.

`tied_vertex::tied_vertex_errors` calls a straight pair that curves
alike a coincidence only where two readings agree:
- its sense is decided the same way (`same_way`);
- the census reads the two lines overlapping along a length
  (`census::line_overlap`).

The orchestrator ruled that on PR 8844. Mutant M10 drops the census
reading, keeping `same_way` alone. It turned nothing red over the ci
set of topo and sweep (hosted probe of `…-mut-M10`).

**What the reading guards.** Take a pair that leaves the vertex decided
the same way, but whose sine, levered at the arm, reads in band rather
than Zero. The census's parallel screen escalates on it, so it reads no
overlap, and the pair keeps main's silent pass (`Settled::SubBand`).
Without the reading, the pair would be handed to the gate and refused
`UnrecordedContact` while the census reads no overlap.

**Owed:** a body row with two edges leaving a vertex at an in-band
angle, otherwise legal, pinning which of the two happens. It belongs
with
`a-short-arm-straight-pair-passes-tier-3-silently-though-its-sense-is-undecided`,
whose ruling decides whether that silent pass stands.
