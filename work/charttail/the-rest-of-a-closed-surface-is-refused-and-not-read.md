---
id: the-rest-of-a-closed-surface-is-refused-and-not-read
kind: issue
title: The chart-region door refuses a face that lies outside its outer loop on a closed surface, and does not read it
status: open
opened: 2026-12-25
priority: P2
cost: M
---

On a torus, a sphere, a spindle's sheet and a spline closed both ways, both
sides of a loop are regions. A face whose outer loop runs against its sense
lies outside what that loop's polygon bounds, and the door refuses the pair as
`ChartRegionError::RestOfSurface` (`crates/topo/src/chart_region.rs`,
`ScaledFace::build`; PR 11121). The refusal ends in "not yet": no reading takes
the polygon as a hole.

**What refuses though it has an answer.** The rest against a patch elsewhere or
across its edge (they share an area), against one inside its hole (apart),
against another rest or itself (an area), and a patch with a hole whose stored
outer loop is the hole's. A notched donut in its own mould is such a pair.

**P2 and not P1:** the refusal is typed and names the face, and little meets it.
Over `topo`'s fast set one pair outside that PR's own rows does (the far face of
a cut sphere asked against itself, in `pole_slit_tests`), none over `sweep`'s
(its review's count), and no finished body. Check 6 refuses such a body today,
except where it does not read the face's side; the torus's cover census lifts
that, and then finished bodies reach the door.

## Which face is named first can change the refusal

A patch too thin to have a turn, against a wide rest, refuses `Escalated` or
`DegenerateLoop` one way round and `RestOfSurface` the other (all five kinds, at
ε = 1e-6; PR 11121's review, finding 5). `one_record_overlap`
(`crates/topo/src/census.rs`) stops at `Escalated` and goes on from
`RestOfSurface` to the faces' own reading, so on such a pair the census could
refuse in one order and answer in the other. That step was read and not built,
and no wrong answer was seen.

**Done** when such a pair is read, its polygon taken as a hole, and answers
alike in both orders.
