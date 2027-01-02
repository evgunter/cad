---
id: an-edges-section-is-cut-at-the-edges-own-end-and-refuses-at-some-bands
kind: issue
title: "import: an edge between two ruled surfaces refuses at some bands, coarse and fine, where its section is marched to the ball that ends at the edge itself"
status: open
opened: 2026-12-24
priority: P3
cost: M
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

## 2026-12-26: the march's exit is answered (`ssi/region-bounds-the-search`)

A march ends at the crossing of the ball, wherever its steps land, and
decides no margin there, so "whether the march ... has gone past the
edge's own end" is no longer a question (`BuildQuestion::SectionExit` is
gone). What is left of this row is the sweep cell (`ruling_cut`).
At the three ε that `tier_gate.rs` runs, the gripper now gets past these edges
and stops at a later one, a line shorter than its band
(`an-edge-shorter-than-the-files-band-is-built-at-one-point-and-refuses-as-running-backward`),
and the shaft refuses as before. The other ε have not been measured again.

`shell/drilled-rod-vertex` met the march's exit on an ordinary part, at the
default band: a run of radius 10 mm less a through hole of radius 1.5 mm
crossing it at 25 degrees, both seams at 0, written to STEP and read back,
refuses on one edge with a margin of -9.5e-9 inside (1e-9, 1e-8). The same
part at 28 and at 30 degrees, and with a hole of 3 mm at 25, reads back.
