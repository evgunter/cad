---
id: an-elbow-near-its-neutral-point-refuses-at-the-least-eps
kind: issue
title: At the least eps an elbow whose seam stands just off its neutral point refuses on a tied bound's bend, where it built before
status: open
opened: 2026-12-26
priority: P1
cost: M
---

## The finding

At `ε = 1.37e-12` (`.config/least-eps`) the hollow pipe of radii 1 and 0.6
united with its elbow, bend radius 3, the elbow's seam `δ` off the bend's
neutral point (`neutral_off_the_seam`,
`crates/editor-core/tests/a_pipe_unions_with_its_elbow.rs`), refuses for small
`δ` with `CurvedSectorSideUnsupported`, its verdict a Zero of margin 0.0. The
refusal's likely source is `unproved_bend`
(`crates/topo/src/boolean/sectors.rs`); that was read off the code and not
traced.

| `δ` | `35ae273702b` | `664a38318a0` and `8942e62d46c` (`lever/corner-side-2-fix`) |
| --- | --- | --- |
| 30ε | builds at the closed form | refuses |
| 0.1√ε, 0.3√ε | not run | refuses |
| 0.7√ε | not run | builds at the closed form |

At 1e-9 and 1e-6 all three build. `lever/side-over-the-face` changes none of
it: its merge with `664a38318a0` reads the same. Which commit between the two
columns brought it is not bisected.

Two rows of that file are red for it at the least ε:
`an_edge_ending_near_a_neutral_point_stops_where_its_distance_says` and
`an_elbow_whose_neutral_point_sits_in_band_of_a_station_glues_a_junction`.

## What it wants

A body that built at the least ε on the base goes on building.
