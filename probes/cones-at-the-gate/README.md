# The cone tests at the gate, diagnosed

Measurement only, for EMBEDGATE's cone lane (2026-12-23). Tree:
`embedgate/merge-main-2` at `0df9d83fea`, default ε, `f64`, dev at
`opt-level = 1`. Neither 1e-6 nor 1e-12 was run.

- `trace-and-switches.patch`: applies to that tree. `CAD_GATE_LOG`,
  `CAD_CELL_LOG` log each refusal, and how each side read in the cells the
  walk split (`CAD_GATE_PASS=1` lets the body finish). `CAD_PROTO` is a sum of
  trial switches. **They are trials, not fixes**: no soundness argument, no
  must-refuse rows. 8 also skips a turn check that a fix has to hold.
  - 1: a plane through a shared vertex chosen from a collapsed side's own two
    end rulings and the partner's corner axes (`planes_through`).
  - 2: with two shared rulings near, each ruling's own plane is tried too
    (`planes_through`).
  - 4: a cell that touches a line from outside along its whole side, and holds
    no line, is vacuous whatever other line has it on its face side
    (`present_chart_in`).
  - 8: a chart cell at a slit the pair shares is read as its two sides
    (`present_chart`, `turns_beside`).
  - 16: a cone's corner of a coordinate line and a curve, at a vertex shared
    alone, is read as a quadrant (`line_quadrant_chart`, `vertex_corner_in`).
  - 64: a cone face's region reads spline edges (PR 9891 does this properly).
- `runs.tsv`: each run. Exit 101 on `the_hollows_refuse_whole…` is its own pin,
  which asserts the refusal; 124 is a 600 s cap.
- `refusing-cells.txt`: one refusal of each shape for each test: both faces'
  edges, and the deepest classes of cell.
