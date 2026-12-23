---
id: a-met-resolution-can-rest-on-an-area-whose-lever-is-unmet
kind: issue
title: A resolution can answer met on an area whose lever is unmet
status: open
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
next one is past `AREA_LEVEL_WORK`), and `whole_width_len`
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
