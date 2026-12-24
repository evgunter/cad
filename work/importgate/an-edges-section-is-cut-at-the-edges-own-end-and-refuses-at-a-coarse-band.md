---
id: an-edges-section-is-cut-at-the-edges-own-end-and-refuses-at-a-coarse-band
kind: issue
title: "import: an edge between two ruled surfaces refuses at a coarse band where its section is marched to the ball that ends at the edge itself"
status: open
opened: 2026-12-24
priority: P3
cost: M
---

Found by `importgate/curved-rings` (2026-12-24). An imported edge's section
is swept and marched in the edge's own ball, whose boundary passes through
the edge's farthest points. The sweep's cuts now stand off that boundary
(`Sweeper::cut_at`), but two readings there can still be undecided when the
band is wide beside the edge:

- the march's exit: "whether the traced branch has left the domain's slab is
  undecided" (`BuildQuestion::SectionExit`, whose lever is a smaller tolerance);
- a sweep cell (`ruling_cut`) where the loop runs within the band along the
  boundary for the whole cell, so that every angle `cut_at` offers is in the
  band. The refusal's number is then the band's edge, not a distance, so it
  offers no ε_in to try (`Refusal::SectionInBand`).

Measured on two files of the wild corpus, both of which get past these edges
at ε 1e-9 and at 1e-12:

| file | ε 1e-7 | ε 1e-6 |
|---|---|---|
| `odri/motor_antigravity_4004_custom_shaft.step`, a hole of radius 0.1 mm | `#43`, the march's exit | `#33`, `ruling_cut` (pinned in `tier_gate.rs`) |
| `low_cost_robot/gripper_trigger.step` | `#345`, the march's exit | `#351`, the march's exit |

The shaft also refuses at the march's exit at a run ε of 1e-8 (measured by
the review of PR 10265).

Tried and taken out: the importer handing the sweep the edge's ball widened
by an eighth. It cured the gripper at both ε and not the shaft, and it made
the caller's number the lever of the pair's pose readings, which
`scripts/gates/lever-doors.sh` refuses. What is wanted is a domain for the
sweep and the march apart from the region the pose is levered at.

Also tried, and not enough alone: dropping a first cut no offered angle
decides, as `Sweeper::tiled` does for the discriminant. The shaft then
refuses at the march's exit.

## Done when

Both files get past these edges at ε 1e-7 and 1e-6 with the pose levers
still read off the edge's own region.
