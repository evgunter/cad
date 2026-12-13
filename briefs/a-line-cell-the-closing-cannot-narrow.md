# Unit brief — a line's chart cell the closing cannot narrow

**Branch** `scalar/a-line-cell-the-closing-cannot-narrow`, from base `3220734c95f080fd2d22d32fe344ef4b3e82ad6c` (origin/main).
**Row** `work/scalar/a-lines-chart-cell-the-closing-cannot-narrow-keeps-the-cells-length-as-its-reach.md`.
**Ratified text** `crates/geom-core/README.md` DL5.2 as ruled on `[ev]` PR 8145 (a searched crossing's check encloses the root).
**Precedent** PR 8161, which built `line_patch.rs`'s closing and its `Measure` fields (`closing`, `unclosed`).

## Measure first

- Build a fixture on which the closing stops short (`Closing::Unread` or `Closing::Depth`): a shallow crossing near a patch seam is where the row says to look. Pin what the door and the face reading then answer.
- Count how often it happens where bodies are built (the suites that cross a line with a spline chart; python and the demos if they reach it), by reading `Measure`'s fields in a throwaway instrument you do not commit.

## What must be true

- A row that pins the un-narrowed case, and a line × chart **trim-edge** row beside the circle's (`topo::boolean::face_reading_rows::a_circles_bisected_crossing_on_the_trim_edge_reads_the_edge`).
- If the un-narrowed case reaches real bodies, the closing gets another way to narrow (the row suggests a cut along the line's advance where the chart's cuts all refuse), so the reach is the enclosure the search proved and not the cell's length. If it does not, say so with the count, and leave the reach sound and wide.

## Coupled lane running now

`scalar/the-composite-states-its-enclosure` works in `curve_face/composite/` and may change `cross.rs`'s `Along` / `Proposal`. Keep your change inside `line_patch.rs` and its rows where you can.
