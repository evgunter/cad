---
id: the-curved-pairs-rests-refuse-head-floor-in-four-poses-with-the-rest-ask-wired
kind: issue
title: The curved pair's rests refuse HeadFloor in four of its five poses at f64 with the rest ask wired onto today's main
status: closed
opened: 2026-12-23
closed: 2026-12-23
priority: P1
cost: M
---

**Closed 2026-12-23.** Both rows of
`a_curved_pair_parting_beside_a_shared_arc` are green with the rest ask
wired, on `embed/rest-ask-wired` at `d0b18b5c6f` (opt level 1, 123 s for the
two): the question is asked 20 times and every rest it asks clears. Which of the readings mended since
took the four poses was not traced.

Found by PR 9867's fix pass (2026-12-23), in a scratch merge of
`embed/near-run-chord` (main at `9ab7ea79f4` merged in) with
`embed/rest-ask-wired` (`0281f3210d`). On `embed/near-run-chord` alone,
with the ask unwired, the row is green at both scalars.

`sweep::all`'s
`a_curved_pair_parting_beside_a_shared_arc::the_difference_holds_in_every_pose_at_f64`
(`crates/sweep/tests/a_curved_pair_parting_beside_a_shared_arc.rs:195`)
fails on the merge. As built, both solids are `Embedded`. Turned, a hundred
units out, mirrored and on non-dyadic coordinates, both refuse:

| solid | faces | edge | head reached |
|---|---|---|---|
| first | 6v3, 7v3 | 7v1 | 1.1e-8 |
| second | 3v1, 10v9 | 3v1 | 1.1e-8 |

`Budget { stop: HeadFloor }`, from `short_head`
(`crates/topo/src/clearance/part_distance.rs:2262` on that merge): the head
stopped at the cutter's floor, and the point it reached is not read clear
of the other face. The `Interval` row passes.

**It is not the near run's chord.** With main's near-run reading put back
in the same merge the same poses refuse `HeadFloor` on the same edges,
except that the second solid a hundred units out refuses `RunFloor` on 3v1
and 4v1 first, which is
`a-near-runs-chord-is-run-on-by-its-distance-from-the-origin`'s defect.

Not traced: why the head's end does not read clear, whether
`embed/rest-ask-wired` shows it before main is merged in, and whether it is
`a-rests-head-stops-short-where-the-faces-feet-lie-in-a-sliver-beside-its-trim`.

**Done when** the row is green at `f64` with the rest ask wired.
