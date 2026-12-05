# EMBEDCHART — a curve zero on its own edge runs an ulp past V (implementer brief)

- **Branch**: `embedchart/curve-ulp-past-v`, from main `240036efcf448fb9d3bb0a064ae2a90c847dac3a` (the row is filed on the orchestrator's branch and lands with the next state sync; read it from `origin/embedchart/orchestrator` if main lacks it).
- **Review tier: single.** This is a small unit.
- **Row**: `work/embedchart/a-curve-zero-on-its-own-edge-runs-an-ulp-past-the-vertex-so-the-graph-refuses-it.md` (P1).

Read `briefs/trace-then-fix-common.md` (same branch) first; it binds.
Then read the row whole, and the two designers' probes:
- `origin/embedchart/design-square-run-A` (`TMP_U`, which trims every
  zero on the run's vertex: broader than the rule);
- `origin/embedchart/design-square-run-B` (`TMP_SQ_CLAMP` in
  `ending`, `TMP_SQ_DIAG`).

## The fix

A face's zero curve on the shared edge, not read past it, is the edge's
own points, so read it within that edge's span. Choose one of these, and
argue it in the doc:
- **at the source**: `Params::nearest` moves a turn without widening,
  or `stops` is filled for a curve at its edge's end vertices, by key;
- **at the read**: `Along::ending` clamps to the edge's span where
  `past.is_none()`.

Prefer the source if it is small and does not change other readers of
`Params::nearest`. Trace every caller you touch.

**Adds no ε concession.** The clamp narrows a reading to the points the
edge is.

## Rows

- A unit row: a curve zero ending at V by key, overshooting by an ulp,
  is read within its span. Its mutant (no fix) goes red.
- The tie bar, `germ_plane_torus_frame::a_nearest_tie_in_band…`: its 3
  refusals must leave the `graph_run` exit. They may still refuse
  elsewhere (designer B: they then fail to sign). Re-pin them with their
  new exit, and say which.
- The fat corner bar census door (on `embedchart/torus-wedge-measure`):
  report the 24 `graph_of:graph_run` stamps before and after. Split that
  stamp into the advance check and the past-V check, so the counts are
  separable.

This unit should move no verdict toward Embedded by itself, except
where the existing graph now signs. Report every move, with its
argument.

## Siblings

`embedchart/clip-end-k` (PR 8328, in review soon) changes
`boundary_of`'s image ends. Designer B finds the ulp in
`Params::nearest`, not in `boundary_of`; confirm that there is no
overlap.

Hosted CI's per-PR gate selects only the slow tests the diff names or
whose files it edits, so run the moved rows yourself. Two known
main-reds are not yours:
- `a_flush_union_at_the_session_boxs_wall_holds` at eps 1e-12;
- `germ_circle_torus::a_coaxial_seam_on_the_torus_is_placed_by_its_arc`.

Open a PR, and do not merge it. Report via send_message to "@parent".
