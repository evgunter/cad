---
id: a-lump-whose-parts-touch-has-no-names-once-it-is-cut-out
kind: issue
title: A lump whose parts touch along a line builds when it is cut out of a plate, and its names refuse
status: open
opened: 2026-12-28
priority: P1
cost: M
---

A frame and a plug whose corners touch the sides of its hole, united, and the lump then cut from a plate, as a
document: `Subtract { from: plate, tool: Union(frame, plug) }` refuses `Naming(SharedRim { found: NotAdjacent })`. The
body builds, with its right volume. So the user gets no part.

**Measured** (review of PR 11960, `crates/editor-core/tests/rv_names.rs` there):

| | names |
|---|---|
| the lump cut out as a pocket, or through, at 1, 2, 3 and 4 touches | refuse |
| the lump cut out as a closed void | refuse |
| the same, no touch | hold |
| the frame cut out, and then the plug | hold, at each number of touches |
| the lump united with the plate, or its parts one by one | hold |

**Older than the division of a floor at a touch** (`crates/topo/src/boolean/loop_touch.rs`): on main at `71bb90b4ada`,
which does not have it, the closed void refuses the same `SharedRim` at 1 to 4 touches, and has its names with no touch and
with its parts cut one by one (hosted run 52211645903). The pocket and the through cut have no body there.

**What it likely is**: the cut turns the material over, and the line of touch, which was the plug's own edge on the
frame's wall, is then an edge between faces that the namer looks for beside each other and does not find so
(`crates/editor-core/src/names/borders.rs`). Not traced.

**Done when** each line of the table holds, the names the same in both orders of the union.
