# EMBEDCHART — review: grid-on-line (K and W)

Read `briefs/review-common.md` (same branch) first; it binds.

- **PR**: evgunter/cad 8309, branch `embedchart/grid-on-line`.
- **Frozen head**: `168f23db944`.
- **Implementer brief**: `briefs/fix-grid-on-line.md`.
- **Design brief**: `briefs/design-grid-on-line.md`.
- **Rows**:
  - `work/embedchart/a-cell-with-a-reflex-vertex-strictly-inside-is-cut-at-the-vertexs-line.md` (the unit; read its redesign section, K and W);
  - `work/embedchart/a-chart-line-a-rounding-of-the-grid-inside-a-cell-at-a-reflex-corner-is-never-its-side.md`.
- **Measurement branch**: `embedchart/grid-on-line-measure`.
- **Probe branches**: `embedchart/grid-on-line-review-<A|B>`.
- **Review tier: dual.** The other reviewer works independently.

## The change, as reported

- **K** (`clearance::cut_at` → `injective::corner_cut`). Every split the
  injectivity question makes (`split_by` on the metric axes, and
  `split_self`) cuts a cell that holds a **reflex** chart corner strictly
  inside it.
  - It cuts on the axis that halving would take, at the corner's line,
    at that line's face-side bound.
  - If several corners qualify, it takes the one nearest the cell's
    middle. Otherwise it halves.
  - A chart corner is exactly two half-edges meeting, on coordinate lines
    of different axes, with seams not counted. Reflex means both edges
    run away from the face side of the other's line.
  - **Convex corners are dropped**, against designer B's probe. Counting
    them sends the seam's mirrored A∪B at Interval to Budget(Depth 40).
- **W** (`cover::PeriodicChartWindow::finish` and the private
  `turn_window`). A channel whose widened span reaches a turn gets no
  slack. Its window is one turn, starting from the middle of the widest
  gap between the stored lines; the high end is
  `(g + TURN_CEILING).next_up()`. A new cover row checks it with an
  exact two-sum over 4,096 anchors.
- `on_cell_side` is unchanged: seven concessions.
- **Measured**:
  - bar f64: 10/20 → 2/20;
  - box edge census: 24/78 → 8/78;
  - vertex-on-face f64: 2/20 → 0/20;
  - seam 0.7/0.9: 4/4 → 0/4;
  - vertex Interval: 10/20 → 2/20;
  - bar Interval: re-pinned to TORI (the refusal moved pair);
  - tour: verdicts identical on 85 bodies.
- **Census**: `injective.rs` pin 284/95 → 288/99.

## Claims to falsify

1. **K is a walk choice only.** The children cover the parent, and no
   presentation, `Zero` or separator changes. Find any reader that
   depends on where a cell's sides fall and certifies differently because
   a side lands **exactly** on a stored line, for example `on_cell_side`,
   `within_touch`, `vacuous` or `sides_are_the_faces`. Is a side exactly
   on the face-side bound always read as the side, at both scalars? At
   `Interval` the line is an enclosure: which bound is the "face-side"
   bound, and is the opposite child sound?
2. **Reflex detection is decided.** Look at the cases where the reflex
   test is undecided or wrong: a corner whose edge is a seam half, a
   corner at the window's end, and a corner on a turn-shifted copy. A
   wrong reflex reading must only cost a halving, never a false
   certificate.
3. **W is sound.** The window is at least one true turn: check the
   two-sum argument and the 1,286 anchors that round below 2π without
   `next_up`. "The middle of the widest gap" for a channel with no
   stored lines, a line exactly at the gap's ends, or two equal gaps.
   Does any reader assume the window is the old hull plus slack, for
   example `sheets`, `chart_slack`, `within_turn`, the extent, or the
   copies' turn counts?
4. **Every moved pin is true.** For each pin that now embeds, check the
   oracle, not the code's output: the bar ×8 f64, the seam off-grid, and
   the vertex-on-face Interval ×8. For the re-pins, check why the
   refusal moved pair: the bar Interval goes to TORI 4v1/5v3.
5. **The wedge-through-collar pin.** Designer B of the clip-end pair
   measured `a_wedge_through_a_collar_holds_beside_the_seam_in_every_pose`
   as Embedded at `33126c47e`, and as panicking at
   `assert_refuses_at_the_wall_beside_the_seam`'s let-else at
   `582bdc11a`. At the frozen head the test still asserts a refusal at
   the wall (`self_intersection_proves_injectivity.rs:8481`). Run it.
   - If it is red, that is a must-fix: re-pin it with an argument.
   - Note that `embedchart/clip-end-k` (in flight) also moves this pin
     to Embedded.
6. **The convex-corner drop.** Is dropping convex corners a soundness
   question, or only a coverage choice? Is the measurement that justifies
   it right?
7. **The mutants.** Run them, and look for one that the rows miss.

## Siblings

- PR 8302 (torus-wedge) is in its fix pass and adds one census read.
- `embedchart/clip-end-k` (in flight) changes `boundary_of`'s `images`
  ends and unifies `Lift::corner` with `iso_of`. Its designer A proposes
  one corner helper on `Boundary` that both `corner_cut` and the image
  ends would read. Say whether `corner_cut`'s corner definition matches
  "a coordinate line" as `iso_of` reads it (harmonic constant channels
  included). A mismatch there is the P3 two-definitions row again.

Hosted CI's per-PR gate selects only the slow tests the diff names or
whose files it edits, so run the moved rows yourself.
