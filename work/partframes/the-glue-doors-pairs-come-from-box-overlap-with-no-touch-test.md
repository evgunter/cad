---
id: the-glue-doors-pairs-come-from-box-overlap-with-no-touch-test
kind: issue
title: The glue door's candidate pairs come from box overlap with no touch test, so which pairs are read depends on the frame
status: open
opened: 2026-12-11
priority: P3
cost: M
---

Found by ONEROUND on 2026-12-05 (PR 8330, since retired) and re-read against `origin/main` at `c87e3da600` on 2026-12-11.

## The code fact

`boolean::glue::decided_glue` takes its candidate pairs from `overlapping_pairs(GLUE_PAIRS, a, b, ..)`, which admits two faces whose axis-aligned boxes overlap within the band. No test asks whether the two faces touch. So which pairs are read at all depends on the frame the bodies are written in.

## What is measured, and what is not

- **Measured on main:** the walled body (a slab x in [-50, 1] whose top leans 0.3 eps per unit, a wall [1, 2] x [0, 1] x [-1, 1], a level slab x in [2, 53]) united with [1.2, 2] x [0, 1] x [0, 1], whose bottom stands 0.2 short of the leaning top. It builds axis-aligned and turned 45 degrees about z, at volume 104 both times, tier 3 green. In the turned frame the two faces' boxes overlap, but main reads a candidate pair over one ball round both faces, which reads the 51-long top apart from the tool's bottom. So this body does not show the frame on main.
- **Measured on PR 8330's head** (a door that held a pair on a reading over each face alone, now retired): the same body refused turned and built axis-aligned.
- **Not measured:** whether, on main, a candidate pair whose faces never touch can be read one carrier over the ball round both, and so put a face into a class through the output stage's lowering. A pose for it: two short coplanar faces a little apart, turned so their boxes overlap.

Pinned by `two_long_tops_beside_a_wall::a_short_tool_beside_a_leaning_top_builds_turned_or_not` (topo), both frames building.
