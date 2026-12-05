# EMBEDCHART — design problem: a run that turns square at its vertex is signed by no separator

**You are a designer.** Read `docs/prompts/designer.md` in full first.
It binds you, including its report format (`## For Ev`, `## For the
orchestrator`, at most 150 lines). Then read:
- `CLAUDE.md`;
- `docs/DESIGN.md`: certification, separators, and the chart model;
- `work/embedchart/program.md`;
- `crates/topo/src/injective.rs`: the separator arms of `sign_on`
  (`Zero::Curve`), `graph_of` / `graph_run`, `planes_through`,
  the carrier arm, and `present_corner`'s `Reading::Wall` /
  `Reading::Wedge` with `run_from_line` and `curve_onward`;
- the row below, whole;
- PR evgunter/cad 8302's body (`gh api repos/evgunter/cad/pulls/8302
  --jq .body`), which just landed the torus wedge, and EMBEDCORNER's
  PR 8036 (`graph_run`).

Read the tree at main `0435536df019246f6f67d9b68dbd6c74819ca815`.

## Row

`work/embedchart/a-run-turning-square-at-its-vertex-is-signed-by-no-separator.md`
(P1). A torus reflex corner is presented as one run, `Zero::Curve`
(`RunOn`). Two shapes reach it:
- a spiric wall and a parallel, through `Reading::Wall` and
  `run_from_line`;
- since PR 8302, two wall images (`Reading::Wedge`).

Only the graph separator signs a `Zero::Curve`, and `graph_of`
returns `None` at `graph_run`. The run's next edge does not advance
along the shared edge's tangent `t`, because the two meet about square
in space. On the fat corner bar this is the exit of 24 of the 80
remaining refusals. On the donuts, chord and lift probes it ends
`budget/d40-44 split:unparted`.

The row's own sketch, which nobody has weighed yet: a separator whose
zero set follows the run.
- **(G)** a graph over a direction that both edges advance along away
  from the turn, for example the bisector of the two tangents at V, not
  `t`;
- **(J)** two graphs joined at V.
Whether `graph_of` takes its direction from the run, not from the
shared edge, changes what the graph arm certifies. Find other options
if they are better: for example a separator through V built from the
two faces' normals, or presenting the corner differently so an
existing separator signs it.

## What needs deciding

- **Trace first.** Measure on main at the bar's 24 and on one donut.
  Get the angle at V and both edges' tangents, and confirm that
  `graph_run` is the only exit.
- **Pick a separator reading.** State what it certifies, and the
  soundness argument: its zero set contains the run, and its sign on
  each face side is decided. State what it costs, whether it adds a
  concession, and how it composes with `graph_of`'s existing callers.
  Every cell shape it reads must either end read with an argument, or be
  refused for a stated reason.
- **Interactions with other work in flight.** `embedchart/clip-end-k`
  changes `boundary_of`'s image ends, and `embedchart/grid-on-line`
  (PR 8309) cuts cells at reflex chart corners. Say whether either moves
  your witnesses.

## Witnesses

- `germ_plane_torus_spiric::the_fat_corner_bars_lens_is_the_true_body`:
  the 24 `graph_of:graph_run` stamps. The census door is on
  `embedchart/torus-wedge-measure`.
- `germ_torus_doors::a_chord_across_the_hole_is_pierced_not_passed`.
- The donuts and the `lift_probes` rows named in the row.

Push probes to `embedchart/design-square-run-<A|B>`. Report via
send_message to "@parent". Another designer weighs the same problem
independently.
