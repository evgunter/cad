# EMBEDCHART — review: torus-wedge

Read `briefs/review-common.md` (same branch) first; it binds.

- **PR**: evgunter/cad 8302, branch `embedchart/torus-wedge`.
- **Frozen head**: `7070a6ec2478e2d1b679a6c2cb59729ba85f0c16`. If the branch moved, review the head you
  fetched and say so.
- **Implementer brief**: `briefs/fix-torus-wedge.md` and
  `briefs/trace-then-fix-common.md`.
- **Row**: `work/embedchart/a-torus-corner-of-two-wall-arcs-leaving-one-side-of-its-column-reads-no-run.md`.
- **Measure branch**: `origin/embedchart/torus-wedge-measure`
  (MEASUREMENT ONLY; `measure/embedchart-torus-wedge.md`; `TMP_GATE` at
  both at-rest doors).
- **Probe branch**: `embedchart/torus-wedge-review-<your letter>`.

## What the PR claims

A torus corner of two wall images that both leave V on one side of its
v column (a **wedge**) is now read as a run over u:
- `wedge`: one test of the shape, asked by `present_walls` and
  `reading_in`.
- `reading_in` gives `Reading::Wedge` when both arcs read as curves
  and the other arc spans less than a turn (`walls_run`).
  `present_curved` presents it over u, either as one run
  (`curve_onward`, its scope widened to two torus wall images) or as
  the shared wall alone, where the other arc is decided onto its face
  side (`leaves_curve`).
- `graph_read`'s `runs_on` admits `walls_run` on a torus.
- `wedge_advances`: where either arc's piece at V is not decided to
  advance along u (near t = 0, π), the corner stays `Structural`.

The soundness argument:
- a wall image's reach on the other axis is under a turn (v at unit
  rate over a span under a turn; `u = u0 + κ·atan2(f, d)`, f ≥ 0,
  within half a turn);
- so `apart`'s copies −1, 0, +1 hold every other run off R, and the
  run's own copy a turn away misses R.

What moved:
- fat corner bar: 25 → 185 Embedded (160 refused → Embedded, 0
  Crosses);
- the torus-wall-corner lens: Departure ×10 → Embedded ×10, re-pinned
  `the_lens_holds_in_every_pose`;
- pierced ring: unchanged;
- tour walk: identical.

Mutants: `curve_onward`'s advance check dropped → red, on a new row
and on the existing cusp row. `walls_run`'s turn guard is called a
premise and pinned by no row.

## Claims to falsify

1. **The run is a graph over u.** Check that both arcs are monotone in u
   over the whole of the cell's part, not only at V's piece. Build a
   wedge where one arc turns (t near 0 or π) inside the cell but not at
   V's piece, so `wedge_advances` passes and the run is not a graph.
   Is a piece-level advance decided over the piece the cell reaches, or
   only at V?
2. **The copy argument.** `u = u0 + κ·atan2(f, d)` within half a turn
   assumes f ≥ 0 and the form of the spiric's chart image. Check it for
   every wall image a torus face can carry (both nappes, an off-axis
   plane, d near 0, κ sign). Find a wall image whose u reach exceeds
   half a turn, or a pair whose runs `apart` misses.
3. **`walls_run`'s turn guard.** It is said to be a premise that no row
   makes load-bearing. Either show that it is implied, or build the row
   where it decides (an other arc whose span is a turn or more).
4. **`curve_onward`'s widened scope** (EMBEDCORNER, PR 8028). Confirm
   that nothing a plane or cylinder corner certifies moves, and that the
   widening is keyed to two torus wall images only. Read its periodic
   handling against `apart`.
5. **The shared-wall-alone branch.** Where the other arc is decided onto
   its face side, the shared wall is read alone. Confirm that this
   reading is the existing `leaves_curve` one, and that the decision
   reads the right side on both loop senses (the lane's slip).
6. **The moves are true.** Sample bar bodies that moved to Embedded and
   check embeddedness with an independent oracle. Build a near-miss: a
   bar variant whose walls truly cross near V, which must not certify.
7. **The sweep** and its blind spot (a wedge that is `Local` at every
   depth, and a `None` reading typed by `beside_curve`). Are the 80
   remaining bar refusals each at a named exit?
8. **Couplings and docs**: `present_corner`'s new `Reading::Wedge` arm,
   `runs_on`, the corrected comment on both-shared walls, and the
   nextest rename.

## Siblings and main

Live on this track:
- `embedchart/grid-on-line` (`clearance.rs` split/window);
- `embedchart/endpoint-census` (PR 8295: `ChartCurve::at`/`rate`/
  `deck` now refuse a non-certifying box, which may meet the spiric's
  clamped f here);
- `embedchart/extent-meet-disjoint` (main red).

Test-merge with 8295 and say what the bar reads with both PRs in.

Main's reds, out of scope: the coaxial-seam `Interval` panic in
`extent_of` (being fixed); GREEN's filed slow-set rows.
