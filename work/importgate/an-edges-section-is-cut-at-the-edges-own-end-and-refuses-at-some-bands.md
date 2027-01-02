---
id: an-edges-section-is-cut-at-the-edges-own-end-and-refuses-at-some-bands
kind: issue
title: "import: an edge between two ruled surfaces refuses at some bands, coarse and fine, where its section is marched to the ball that ends at the edge itself"
status: closed
opened: 2026-12-24
closed: 2026-12-26
pr: 11562
branch: importgate/marched-results
priority: P0
cost: H
---

Found by `importgate/curved-rings` (2026-12-24). An imported edge's section
is swept and marched in the edge's own ball, whose boundary passes through
the edge's farthest points. The sweep's cuts now stand off that boundary
(`Sweeper::cut_at`), but two readings there can still be undecided:

- **the march's exit**: "whether the march of the section of an edge's
  surfaces has gone past the edge's own end is undecided"
  (`BuildQuestion::SectionExit`). It turns on where one step of the march
  lands beside the edge's end, which moves with the band, so it is not a
  refusal of coarse bands alone and a smaller tolerance does not always
  answer it. The refusal says so;
- **a sweep cell** (`ruling_cut`) where the loop runs within the band along
  the boundary for the whole cell, so that every angle `cut_at` offers is in
  the band. The refusal's number is then the band's edge, not a distance, so
  it offers no ε_in to try (`Refusal::SectionInBand`). This one is of a band
  wide beside the edge.

Measured on two files of the wild corpus, at the file's own ε_in and these
run ε (found by the review of PR 10265 on 25 values, and run again on the 18
here):

| file | the march's exit | `ruling_cut` | past these edges |
|---|---|---|---|
| `odri/motor_antigravity_4004_custom_shaft.step`, a hole of radius 0.1 mm | 1.2e-9 and 1e-8 (`#33`), 2e-9 and 1e-7 (`#43`) | 1e-6 (`#33`, pinned in `tier_gate.rs`) | 1e-10, 5e-10, 1e-9, 1.1e-9, 1.3e-9, 1.5e-9, 1.7e-9, 1.9e-9, 2.1e-9, 2.6e-9, 3e-9, 5e-9, 7e-9 |
| `low_cost_robot/gripper_trigger.step` | 1.1e-9 and 1e-7 (`#345`), 1e-6 (`#351`, pinned) | none | the other 15 |

Since PR 10536 the shaft is refused at the 1e-8 m it declares, for how far its
printed edges stand off its surfaces, so its row above was taken before that.
At an ε_in from 1.8e-7 to 2.2e-7 m it imports, and from 2.3e-7 m on it refuses at
`ruling_cut` (`#33`): this row leaves the file a window that narrow.

At 1.2e-9 the shaft's hole is over 80,000 ε across. The two files' pins at
1e-9 stand 10 to 20% of ε from a value that refuses, so a change to a march's
steps can move them.

Tried and taken out: the importer handing the sweep the edge's ball widened
by an eighth. It cured the gripper at both ε and not the shaft, and it made
the caller's number the lever of the pair's pose readings, which
`scripts/gates/lever-doors.sh` refuses. What is wanted is a domain for the
sweep and the march apart from the region the pose is levered at.

Also tried, and not enough alone: dropping a first cut no offered angle
decides, as `Sweeper::tiled` does for the discriminant. The shaft then
refuses at the march's exit.

## Done when

Both files get past these edges at each ε above, with the pose levers still
read off the edge's own region.

## Our own everyday results at ε 1e-6 (2026-12-26, P0)

Found by `importgate/marched-results`: results of one or two Booleans, exported
and read back in one process. Rods have a half length of 1.5, cones 1. Lengths
are in metres.

| result | operation | refusal |
|---|---|---|
| rods 0.5 and 0.3 at 90°, on one centre | union, subtraction | the march's exit, 3.99e-6 |
| the same, 0.19 off | subtraction | the march's exit, 8.67e-6 |
| rods 0.5 and 0.3 at 60°, 0.1 off | union, subtraction | the march's exit, 9.85e-6 |
| the first union with a slot cut in it, two sizes | subtraction | the march's exit, 3.99e-6 |
| rod 0.5 bored 0.3 twice at 90° | subtraction | the march's exit, 3.99e-6 |
| rod 0.5 with a chamfer of 0.1 and a hole of 0.15 across it, 0.1 down | subtraction | the march's exit, 4.61e-6 |
| rod 0.5 with a chamfer of 0.2 and a hole of 0.05 across it, 0.1 down | subtraction | the march's exit, 2.43e-6 |
| cone 0.8 to 0.2 and a rod 0.25 at 60° | all three | `EdgeSection`, 9.99999995e-6 |
| cone 0.6 to 0.4 and a rod 0.2 at 90°, 0.15 off | all three | where the surfaces meet, [-5.7e-4, 1.0e-4] |
| cone 0.6 to 0.4 and cone 0.3 to 0.1 at 90° | intersection | where the surfaces meet, [-3.8e-3, 1.8e-2] |

The first ten results carry this row's reading of the march's exit. That the
seven with a cone are this row's too is inferred from their readings and was
not traced. At ε 1e-9 the rods of the first row and the chamfered shafts come
back. At 1.37e-12 only the first row's union was run, and it comes back.

## 2026-12-26: the march's exit is answered (`ssi/region-bounds-the-search`)

A march ends at the crossing of the ball, wherever its steps land, and
decides no margin there, so "whether the march ... has gone past the
edge's own end" is no longer a question (`BuildQuestion::SectionExit` is
gone). What is left of this row is the sweep cell (`ruling_cut`).

## An ordinary part at the default band

`shell/drilled-rod-vertex` met the march's exit on an ordinary part, at the
default band: a run of radius 10 mm less a through hole of radius 1.5 mm
crossing it at 25 degrees, both seams at 0, written to STEP and read back,
refuses on one edge with a margin of -9.5e-9 inside (1e-9, 1e-8). The same
part at 28 and at 30 degrees, and with a hole of 3 mm at 25, reads back.

## Closed: an edge's section is listed past the edge (2026-12-26)

Import lists an edge's section over a ball wider than the edge's own
(`geom_brep::section_domain`), and the pose's levers stay the edge's region. A
cell in the band along the ball's sphere is asked of the next wider ball, and
so is a marched branch whose cut falls within a span of its fit of the edge.

- Both files get past these edges at all 18 ε. The gripper refuses at a later
  edge (`#422`) at each; the shaft imports at 1e-6 and refuses for its printed
  misses at the finer ones.
- All 17 results above come back with their counts from 3e-6 to 1e-9. The cones
  had this row's cause.
- An edge that ends beside a crease of its printed spline is not cut there unless
  a wall beside it has a crease of its own; that case is
  `a-crease-beside-an-edges-end-splits-off-a-sliver-which-refuses`.
