---
id: a-thread-is-written-by-its-standard-size
kind: unit
title: "M6" threads a hole or a shank in one call, from a table that the document carries
status: dispatched
opened: 2026-12-24
parent: a-thread-cannot-be-authored
priority: P0
cost: H
---

The call takes the rim that the thread starts at, "M6" or "M6 x 1" and a
length, and writes the tap or the die, its mates, the subtraction, and an
assertion that the diameter suits the thread (`crates/sweep/README.md` `[sweep.screw]`).
"M6" refers to a row of a table of threads that is a value in the document.
Reading that table from another document (`docs/DESIGN.md`
`[variables.elsewhere]`) comes with
`a-document-reads-a-font-from-another-document-that-it-pins`. The clearance
is a written length. A letter of the standard needs a table that lists the
clearances by pitch, which waits for a source that can be cited.

**The table and the size as values are in** (`crates/editor-core/src/threads.rs`):
`ThreadTable` with the coarse series, `ThreadSize`, `size.diameter` and
`size.pitch` in a formula, Python, and a line each in the viewer's variables
pane.

**So is the call** (`crates/pncad/src/thread.rs`, `Doc.thread` in Python),
with a clearance written as a length. It asserts that the diameter suits the
size, that the corners of the thread's deepest flat are where the thread
starts, and how long a shank's thread is. What remains is a clearance by the
letter of a standard.

**Review: single, full; letter H.**

## The numbers, and what is known of them

A row of the table ships where sources that do not copy each other agree on
it. What the packages on PyPI and npm hold, compared row by row on 2026-12-27:

| Sizes, coarse pitch | Independent tables that agree |
|---|---|
| M3, M4, M5, M6, M10 | `jscad-fastener` 3.0.5, `@rulecad/rules` 0.9.0, `@code3d/screws` 0.0.1-alpha.17, and `bd-warehouse` 0.4.0 |
| M8, M12 | those, and `screw_thread_lib` 0.0.6 |
| M20, M24 | `jscad-fastener`, `screw_thread_lib` and `bd-warehouse` |
| M1.6, M2, M2.5 | `jscad-fastener`, `@rulecad/rules` and `bd-warehouse` |
| M1.8, M2.2, M3.5, M4.5, M7, M9, M11, M14, M16, M18, M22 | `jscad-fastener` and `bd-warehouse` |
| M1 to M1.4, and M27 to M68 | `jscad-fastener` alone |

No two of them disagree on a coarse pitch. `bd-warehouse` lists a size's
pitches without saying which is coarse, and lists withdrawn ones too, so it
confirms a pitch and never picks one. `@faicad/fai-cq-warehouse` holds the
same 46 metric rows as `bd-warehouse` in the same order and is a copy of it.
The others share no such mark, in order, extent or comments.

**No deviation or tolerance ships yet**, and no way to list one. Two sources are at hand, and the
formulas below are from memory:

- `screw_thread_lib` holds the limits of M8, M12, M20 and M24, from ASME
  B1.13M-2005 by its own comment. With `P` in millimetres they read, in
  micrometres:

  | | `es` of g | `15 + 11 P` | `T_d` of 6 | `T_D1` of 6 | `230 P^0.7` |
  |---|---|---|---|---|---|
  | M8 | 28 | 28.8 | 212 | 265 | 268.9 |
  | M12 | 34 | 34.3 | 265 | 335 | 340.3 |
  | M20 | 42 | 42.5 | 335 | 450 | 436.8 |
  | M24 | 48 | 48 | 375 | 500 | 496.3 |

  A standard's tolerances are rounded to preferred numbers, so the last two
  columns differ by that much.
- `jscad-fastener` has a column that it calls grade 6 of `T_D1` and that
  disagrees with this at all four pitches: 212, 265, 375 and 375. At the first
  two it is a grade below, so its column is probably grade 5 under the wrong
  label. That is a guess. Its deviation of G, `30 + 10 P`, agrees with neither.
