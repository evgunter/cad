---
id: a-flats-edge-across-a-rod-joint-refuses-as-if-its-corners-passed
kind: issue
title: A flat across two crossed rods refuses to move, as if its corners passed, where the direct cut keeps every edge
status: closed
opened: 2026-12-29
closed: 2026-12-29
pr: 12328
priority: P1
cost: M
---

Found by the review of PR 12060, by one-face moves, and not traced. No loop and
no shell: `MovedCornersPass`, from `replace_face::corners_in_order`, whose words
are false here.

- Two rods at a right angle, of radii 1 m and 0.5 m, cut by the flat `y < -0.43`
  and by a second, mildly tilted one; the first moved by 0.10 m or 0.167 m. The
  direct cut keeps all 15 edges. The poses are in
  `crates/step-import/examples/probe12060.rs` at 99bde7e2e2f3.

## What it is

**The refusal is true, and this row's claim was false.** The first pose: the
flat at `y < -0.4317125`, the second cut past height 0.2752315 along (-0.16494,
-0.27757, 0.94644). The second cut's line leaves the flat across the thicker
rod's side, beside the corner where the two rods' outlines meet. By the closed
forms it goes over that corner where the flat has risen by 0.0729. The door
serves 0.05 and 0.07 and refuses from 0.076.

The direct cut keeps 15 edges by count alone. The short edge on the thicker rod
is gone, and one on the thinner is in its place, so no move of the body's own
edges lands there.

Over 45 random joints and 238 moves of their flats and notches (the review's
draws `notch 1` and `tilted 2`), `MovedCornersPass` refused 12, and in none does
the direct cut have the same edges by the surfaces that they lie between.

The same draws found a refusal that is false, on another row:
`work/shell/a-slanted-cut-refuses-a-small-move-as-off-its-region.md`.

## Done when

Each move lands where the direct cut does and passes tier 3, with a row, or
refuses in words that are true.

Held by `a_flats_short_edge_is_used_up_where_the_second_cut_passes_its_corner`.
