# The rest ask, wired

Read `briefs/_common-1222.md` first (branch `embed/w3-briefs`). Row:
`work/embed/the-rest-of-an-edge-that-meets-what-two-faces-share-is-asked-past-where-it-first-leaves-the-band.md`.

**Branch:** `embed/rest-ask-wired`, cut from `origin/embed/rest-head-strata` (PR 9718), whose fix pass is finishing. When 9718 merges, or its head moves, merge it in; do not wait for it.

## What

`docs/DESIGN.md` `[topology.tiers]` asks three distances beside what two faces share. The second, the rest of an unshared edge that meets what they share, is built as a reading (`Keyed::rests_beside`, `split`, `within_band_from`, `distance_to_face`, in `crates/topo/src/clearance/part_distance.rs`) and asked by nothing. Ask it: `part_distance::ask` asks each pair's rests beside the part ask and the wholeness ask.

- The clause's two levels are the contract: a head within the band to the model's precision, a rest more than the band. An edge with no rest refuses by name. An edge of no extent is asked nothing.
- **At box scalars the ask stands down**, until `the-rest-ask-at-box-scalars-needs-the-edge-read-correlated-with-the-other-faces-carrier` is done. Decide the stand-down from the scalar in one place, say it in the doc of what stands down, and hold it with a row. Those pairs keep today's reading by the cell walk. A point `Interval` body is not a family: say what the condition reads and why a point body falls on the side it does.
- An earlier trial (`c4894d83d8` on `embed/rest-of-an-edge`) is evidence, not a base. The row's four groups say what it broke.

## Measure first

With the ask wired and nothing else changed, run topo's and sweep's CI sets and the slow rows of the embedding question, and sort each verdict that moves:

1. **Refuses, and the clause asks for it.** The row's fourth group: the whole turned slab at a strut's edge with no rest, and the band-thin face of `a_face_wholly_within_the_band…_refused_by_wholeness`. Update such a row with the edge's closed-form distances beside the new verdict. One that pinned a reason keeps a detector for that reason.
2. **Refuses, and the edge truly has a rest past the band.** A defect in the reading. Trace it to the head, the rest or the trim, and report it before repairing: the repair may belong on PR 9718.
3. **A body that `main` proves invalid now refuses by the rest first.** Report the counts, and whether the message got less useful.

The first three groups should be gone: the trim (PR 9713), the short head (PR 9718), and the box families (the stand-down). Say so for each by name, the fin crown, the vertex-alone pyramid at s = 1e-5 and 1e-6, the taper's control, the lens wall and EMBEDCORNER's three witnesses included.

Also measure the cost: time for the embedding question over the sweep set and the demo tour, before and after, and the slowest rest.

## Rows and mutants

Rows for the two shapes the tracker row names: an edge that swings away and returns into the band beside the shared cell, and an edge with both ends on shared vertices that bows into the band between them. Each has a clear twin that reads `Embedded`, at f64, in the poses the file's other rows use. Mutants, each red on a row: the ask off; a head taken for the rest; the no-rest refusal read as clear; the stand-down off; the stand-down at every scalar.

## Tracker

Close the row, and close or re-word the rows it unblocks only where the wiring settles them. `no-run-gates-a-cells-certificate-…` (PR 8537) waits on this one: leave its row alone and say in the report whether anything you measured bears on it.

**Review tier: single, FULL, letter M** (EMBED orchestrator, 2026-12-22, before any draw): the ask can only add refusals, so a mistake costs a valid body and cannot admit a bad one; the reading it calls had two reviews. Copy this line into the row.

Marker: `REST ASK READY <head>`. Then hold the head still. If group 2 is not empty, send `REST ASK FINDING <head>` as soon as you know it, and carry on with the rest.
