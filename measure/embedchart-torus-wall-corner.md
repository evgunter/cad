# EMBEDCHART torus-wall-corner: measure (lane `embedchart-torus-wall-corner`)

MEASUREMENT ONLY, never merges. Row:
`work/embedchart/a-torus-wall-meeting-another-wall-or-a-parallel-reads-no-corner.md`.

## Tree and harness

- **Base**: `origin/embedchart/trace-curved-presentation` (`8d0a9cf108`:
  the census door `TMP_GATE`, the departure note, the presentation probe
  `TMP_CVP` and `TMP_CVS`) merged with `origin/main` (`2b5af53c6`): the
  baseline. Then `embedchart/torus-wall-corner` merged in: the fix.
- **Added here**: `TMP_TWC` prints, off unless set: why a wall run
  through a corner is no graph (`graph-run`: column, `Leaves`, the
  straight edge's direction and ends), why a two-wall run is
  (`walls-cusp`, `walls-sides`: each arc's `σ`, `plus`, which end
  `V` is), and why `graph_of` does not sign a torus run (`graph_of
  none: <step>`, `graph none`/`graph some` with both signs).
- **Profile**: dev at `CARGO_PROFILE_DEV_OPT_LEVEL=1`. `sweep` + `mesh`
  `all` cold: 15.5 min. Each test is run by its binary directly,
  `--exact --nocapture --test-threads=1`, with a 1500 s cap. Times are
  per test (`logs/runs.txt` in the lane's scratchpad).
- **Witnesses**: the nine of the presentation trace's shape T/C
  (`germ_plane_torus_frame::a_nearest_tie…`,
  `germ_plane_torus_spiric::{the_donuts…, the_fat_corner_bars_lens…}`,
  `germ_torus_doors::a_chord_across_the_hole…`, `mesh` `lift_probes`
  ×2, `reach_probes` ×3). All asks are `f64`. Each runs with the probe
  (`TMP_CVP=1 TMP_CVS=1`) and without it ("plain").

## The trace holds on main

The baseline reproduces the trace's counts exactly: donuts 67 E / 42 R,
fat bar 25 / 240, the reflex tests 7/3, 2/1, 59/3, 101/3, 76/21,
19/12, `ringed…` 81/24. Every torus exit is where the trace named it.
Without the probe these are `leaves_graph`'s reflex return
(`@6644`), `leaves_line`'s reflex at the vertex (`@7306`) and
`beside_curve`'s unread corner (`@5154`). With the probe they are
`split:unpresented … Torus:Structural` at those sites, the plane
`Of(Curve)`.

## Verdicts: none moved

Per ask, in order, every verdict is identical between base and fix,
with the probe and without it (`diff` of the `TMPGATE` lines: 0 lines
on all 18 pairs of logs). Nothing moved to `Embedded`, nothing moved
from it, and nothing reads `Crosses`.

## Where the torus side ends now (probe on)

| witness (R) | base torus exit | fix torus exit |
|---|---|---|
| `a_nearest_tie…` (3) | `@7306` ×3 | run presented, `split:unparted` ×3 |
| donuts (42) | `@5154` two-wall ×6, `@6644`/`@7306` reflex ×18, both-stuck d0 ×18 | run presented, `split:unparted` ×28; column typing `@5422` ×8; torus×torus `@2950` ×6 (surfaced) |
| fat bar (240) | `@5154` two-wall ×184, … | `present_walls` wedge `Structural` ×184 (and ×6 both-stuck at d5–9); `@5192` vertex-alone two-wall ×32; d0 both-stuck ×12; torus×torus `@2950` ×6 |
| chord (1) | `@7306` | column typing `@5422` |
| `lift_probes` ×2 (3 each) | `@6644` ×2, `@7306` | unparted run ×2, `@5422` ×1 |
| `a_ring_stored…` (21) | `@6644` ×14, `@7306` ×7 | unparted run ×14, `@5422` ×7 |
| `a_torus_wall_holding…` (12) | `@6644` ×8, `@7306` ×4 | unparted run ×8, `@5422` ×4 |
| `ringed…` (24) | `@6644` ×8, `@7306` ×4, … | `@5422` ×12, the rest as base |

Line numbers are the measure tree's. `@5422` is `present_curved`'s
column loop: the `v` column is `Structural` and the `u` column
`Local`. `@5192` is `beside_curve`'s unread corner. `@2950` is
`present_chart`'s line with no placed sheet, in torus×torus pairs that
already refused. They surface because the plane/torus pair no longer
stops at depth 0.

## Why the torus still refuses (`TMP_TWC`)

- **Reflex wall/parallel, `v` column**: `graph-run column=V
  leaves=Reflex`, thousands per witness, every time. A parallel does not
  advance in `v`, so the run is no graph over `v`. It is read over `u`,
  and wherever `u` is only `Local` the cell is typed `Structural`
  (filed:
  `a-curved-cell-is-typed-structural-where-one-column-is-and-the-other-is-local`).
- **Reflex run presented, unparted**: on the chord, all 16 `graph_of`
  calls with a torus run return `None` at `graph_run`. The parallel
  does not advance along the shared spiric's tangent: the two meet
  nearly square in space (filed:
  `a-run-turning-square-at-its-vertex-is-signed-by-no-separator`).
- **Fat bar two-wall corners**: about 91,700 `walls-cusp` prints, all
  with opposite `σ` and equal `plus`: a wedge, both arcs leaving `V` on
  one side of its `v` column. That is a graph over `u`, which no reading
  builds (filed:
  `a-torus-corner-of-two-wall-arcs-leaving-one-side-of-its-column-reads-no-run`).
  The donuts' two-wall corners are side sectors: they print nothing,
  are read as runs over `v`, and end unparted with the reflex ones.

## Body rows (no probe)

`a_torus_wall_corner_waits_on_the_planes_side::{the_pierced_ring…,
the_lens…}` pass in five poses at both scalars. The pierced ring
refuses on plane×torus in all ten runs; the lens on plane×plane
(the end square against its side). 7 s and 1 s at opt-level 1.
