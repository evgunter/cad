---
id: a-met-resolution-can-rest-on-an-area-whose-lever-is-unmet
kind: issue
title: A resolution can answer met on an area whose lever is unmet
status: closed
closed: 2026-12-26
branch: quad/area-refines
opened: 2026-12-23
priority: P2
cost: M
---


The meter divides a flux width by three times the middle of the area's
enclosure (`mean_boundary_displacement`,
`crates/geom-brep/src/props/quad/run.rs`). The middle is within a factor
two of the true area only where the lever is met, `hi ≤ 3·lo`
(`lever_met`, `crates/geom-brep/src/props/quad/trimmed.rs`).

Nothing downstream asks that. A climb that ends short of the lever holds
its area as it stands (`climb_area`: no level is worth taking, or the
work ran out), and `whole_width_len`
(`crates/topo/src/props.rs`) sums those areas and takes the middle. An
enclosure such as `[−1, 10]·A` has its middle at 4.5 times the true area,
so `Stop::Met` can be answered at 4.5 times the length asked for.

The volume and area enclosures stay sound: what is wrong is only the word
`Met` beside them. Read off the code, not built: a body's other faces
usually carry the sum's lever.

Which point of the enclosure the meter divides by is a ratified metering
decision (that function's docs), so this is not a local fix.

## Done when

`Met` is answered only where the summed area meets the lever, or the
meter's lever is a certified lower bound, with the pinned widths that
move listed.

## Closed (2026-12-26, `quad/area-refines`)

By the second of the two ways above, and mostly by PR 10431: the meter divides
by three times the least area (`mean_boundary_displacement`), so a width is
never read shorter than it is, however wide the area. What was left is that an
area too wide kept a met width from being reported. The walk refines the area
now where that is what the meter waits on (`topo::props`, `resolution_waits`).
