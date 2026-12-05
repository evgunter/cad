# EMBEDCHART — design problem: a reflex corner's line a rounding of the grid inside the cell, and where the straddling cell's cut lands

**You are a designer.** Read `docs/prompts/designer.md` in full first.
It binds you, including its report format (`## For Ev`, `## For the
orchestrator`, ≤150 lines). Then read:
- `CLAUDE.md`;
- `docs/DESIGN.md` (certification, intervals, the pcurve/chart model);
- `work/embedchart/program.md`;
- `crates/topo/src/injective.rs`'s module docs, "The ε concessions"
  (seven today), and `on_cell_side` / `within_touch` /
  `sides_are_the_faces` / `Clip::open`;
- the two rows below, whole;
- PR evgunter/cad 8275's body (`gh api repos/evgunter/cad/pulls/8275
  --jq .body`), which just landed the reflex atom.

Read the tree at main `7bbd398b08f96a2c12fc3190a60df8ddaf35b78b`.

## Rows

1. `work/embedchart/a-chart-line-a-rounding-of-the-grid-inside-a-cell-at-a-reflex-corner-is-never-its-side.md`
   (P1). The atom reading (V on the cell's side) is one-sided: a line
   inside the cell by any amount cuts. The bar's meridian is stored at
   u = 0, the window's grid starts at u = −3.49e-16, so the line is a
   rounding inside every cell on that side and refuses at every depth
   (bar 9/20, box edge 18/60). Candidates there, unweighed: (b) a stated
   two-sided touch, an eighth concession that drops a strip of face
   interior past V, possibly far from any edge; (c) the window's grid
   snapped to the face's stored chart lines.
2. `work/embedchart/a-cell-with-a-reflex-vertex-strictly-inside-is-cut-at-the-vertexs-line.md`
   (P1, designed: "D", the walk cuts a straddling cell at V's line, typed
   coordinate on `Outcome::Split`). Its design says the cut value is
   "the mid of V's stored enclosure; V then lies within ulps of the
   children's side, which the touch takes". That was written against the
   **two-sided** touch. Under the one-sided reading now on main, one of
   the two children may see the line a rounding inside it.

## What needs deciding

- Why does the window's grid start at −3.49e-16 and not at the stored
  line? Find where the window/grid is built (`clearance`'s walk, the
  chart extent, `sheets`/copies) and whether its first line is a
  rounding of an extent read from the lift, a copy shift by k·τ, or
  something else.
- Decide between (b), (c), or another reading, so the bar and the box
  edge certify soundly; say what it costs and certifies, and whether it
  adds a concession.
- Decide D's cut value under the one-sided reading: the stored line's
  own value (so a child's side is exactly on the line), the mid of V's
  enclosure, or two cuts. Does (c) and D's cut become one mechanism
  ("cut/grid at a stored line value")? Does an `Interval` line (an
  enclosure, not a point) defeat it, and what then?
- Every cell shape must end read with a soundness argument or refused
  for a stated reason.

## Witnesses

`sweep::all a_reflex_corner_on_a_cells_side::the_bar_on_the_meridian_plane_at_f64`
(pinned refusing), the box edge, the vertex-on-the-face mirrored rows,
and the coaxial seam rebuilt at sweep 0.7 / 0.9 (D's witness; pinned
refusing). Measure on main first. Probe branches from PR 8275's lane:
`origin/embedchart/reflex-present-measure` (`TMP_TR3`, census door).

## Mechanics

You run alone in a cloud session. Read, grep, and if it helps build and
run probes on a throwaway branch `embedchart/design-gridline-<your
letter>` based on `7bbd398b08f96a2c12fc3190a60df8ddaf35b78b`. Use the dev profile at opt-level 1 for the
`all` test crates; release builds run out of memory here.

Never end your turn with a build of yours running. Commits carry no
Co-Authored-By trailer, and your report does not name your model. Do
not open a PR or comment on GitHub. Your final message is your report.
