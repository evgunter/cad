---
id: a-wall-shallow-in-a-band-is-told-as-the-cap-at-some-depths
kind: issue
title: A wall shallow in a band is told that work ran out at some depths
status: open
opened: 2026-12-24
priority: P3
cost: M
---

Which of two words a refusal ends on is wrong at some depths. The
request is refused either way, with the same recourse.

`crates/sweep/src/blend/reach.rs`, `leads_to_floor`: a clearance walk that is out
of cells looks for a cell that no more work would certify, depth first, among
the cells it has left. Where a face lies shallow in the band's material, or just
touches it, the look can end without one, and the refusal is
`BlendError::ReachSpent` where `FaceClearance` is true. On the ball island of
`crates/sweep/tests/blend_band_reach_oracle.rs` (the witness band, whose
`escalate` is 10 nm) the word is not monotone in depth:

| Into the material | Said |
|---|---|
| 1 mm, 10 µm, 7 µm | the floor |
| 100 µm, 9 µm, 3 µm, 1 µm, and at exact contact | the cap |

Twenty times the reads (`FLOOR_READS`) gave the same words at every depth tried.
The public docs say that a floor can be told as the cap (`BlendError::ReachSpent`
and the table in `crates/sweep/README.md`), and the row
`an_island_a_hair_off_its_band_runs_out_of_cells_and_one_across_it_does_not`
holds one such depth as a miss, and
`two_boss_feet_meter_each_other_and_say_which_stop_they_met` holds an exact
contact.

**What would mend it:** a point of the face's surface where the reach is surely
not clear proves that no cell holding it is ever certified, at any depth. The
look reads the middles of cells, which stand off the surface. Their feet on it
would be such points.

## 2026-12-25: both rows are red at ε 1e-6, pinned there (GREEN)

Since PR 10835 added them (a hosted probe on its merge `10a73c176ad`, and on main):

- `an_island_a_hair_off_its_band_runs_out_of_cells_and_one_across_it_does_not`: at 9 µm into the
  material it is told the floor, where the row wants the cap. 9 µm lies inside the band's
  escalation at that ε (1e-5).
- `two_boss_feet_meter_each_other_and_say_which_stop_they_met`: at the exact touch the clearance
  escalates (`FaceClearance`, margin -4.1e-6 in the band 1e-6 to 1e-5) and is told neither stop.

Both are pinned at those stops at 1e-6, so they go red the day either reads otherwise there.
