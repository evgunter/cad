---
id: four-section-trim-rows-are-not-run-at-eps-1e-12
kind: issue
title: the section-trim rows do not take the enclosed-volume check at ε 1e-12: reading the body's volume is most of each row there
status: open
opened: 2026-12-05
priority: P3
cost: M
---


Filed by the unit `a-sphere-or-torus-face-a-spline-section-bounds-meshes`
(PR 8033), on the orchestrator's ruling. A deviation that owes a schedule:
this row is it.

## What

`crates/mesh/tests/spline_section_trims.rs` holds seven rows, each a
quadric pair's six ops built once and read at four δ: the mesh closed,
every triangle wound, every triangle within δ of its surface by sampled
distance, and the body's volume enclosed. At ε 1e-9 and 1e-6 every row
takes all four. At ε 1e-12 every row runs and takes the first three; the
enclosed-volume check alone is not taken there (`the_volume_is_read`, one
`kernel_limit::at_row` and `vacuity::stood_down` for the file). No row
stands down whole.

## Measured at ε 1e-12 (2026-12-05, PR 8033's code, local release, 16 GB)

| row | with the volume check | without it | peak |
|---|---|---|---|
| the turned ball | 171 s | 69 s | 0.5 GB |
| the ball centred outside the wall | 461 s | 125 s | 6.4 GB |
| the cone against a ball | 548 s | 169 s | 6.2 GB |
| a thin rod round the pole | 607 s | 185 s | 3.6 GB |
| the ball centred inside the wall | 849 s | 213 s | 5.2 GB |
| the cone against a tilted rod | 1,543 s | 360 s | 4.1 GB |
| a thin rod by the pole | 1,482 s | 458 s | 3.4 GB |
| all seven | 5,661 s | 1,579 s | |

With the check, a row split as build 55 to 440 s, `tessellate` 8 to 19 s,
the row's own checks 98 to 1,128 s (two at a time). Without it the times
were taken one at a time beside another build, so they are if anything
long. The memory is the booleans' and does not move.

Why: the seven rows with the check are 94 minutes of the nightly's ε 1e-12
legs, which were already at or past their cap; a leg cancelled at its cap
reports nothing for the rows it had not reached. The per-PR gate does not
run these rows at 1e-12 at all (slow-set rows run there at the default ε
only).

## What would let the volume check back in

Nobody has profiled it. What is known: the check reads the body's volume
through `topo::test_support::pinned_volume` inside
`reach_probes::geometry_reading`, once for each δ of each op, so 24 times
a row for 6 bodies; reading it once per body is the first thing to try.
Whether the rest is the reading's own cost at ε 1e-12 or the ε is not
known. The booleans' cost there is
`work/sectarms/a-ball-across-a-cylinder-wall-scaled-a-hundredfold-passes-5-gb-in-the-boolean.md`.

The one-line edit that takes the check again: `the_volume_is_read`
returns `true`.
