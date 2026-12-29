---
id: a-flats-edge-across-a-rod-joint-refuses-as-if-its-corners-passed
kind: issue
title: A flat across two crossed rods refuses to move, as if its corners passed, where the direct cut keeps every edge
status: open
opened: 2026-12-29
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

## Done when

Each move lands where the direct cut does and passes tier 3, with a row, or
refuses in words that are true.
