---
id: main-red-a-holed-cylinder-walls-interval-trim-overflows-its-stack
kind: issue
title: Main red (slow set): trim_3_windows_interval's holed cylinder wall row overflows its stack
status: open
opened: 2026-12-15
priority: P1
cost: E
---

Found by a reviewer of PR 9310 and relayed by the SPLICE orchestrator, 2026-12-14. Filed by SPLICE lane H. No open row held it.

`crates/editor-core/tests/trim_3_windows_interval.rs`'s `a_holed_cylinder_wall_drops_the_cells_in_its_hole` overflows its stack on main. Its process dies on the overflow, not on an assertion, so it reports nothing about the trim it pins.

Not reproduced by the filing lane. Wanted:
- reproduce on main;
- find whether the overflow is unbounded recursion (a kernel defect) or a deep but finite walk that a larger test thread stack would hold;
- then fix or re-scope.
