---
id: a-closed-forms-one-run-asks-its-curve-monotone-past-the-vertex
kind: issue
title: A closed form's one run through a vertex asks the curve continued past the vertex to be monotone, which the run's argument does not need: relaxed, one unit row and nine of 79 sampled tests read more cells, no verdict moved
status: open
opened: 2026-12-03
priority: P3
cost: E
design: true
---


Found by `embedchart/fold-back` (soundness condition 5 of its brief): the measurement it asked for, closed-form behaviour left unchanged there.

## What

`graph_read` (`crates/topo/src/injective.rs`) reads a corner whose other edge `O` is not decided onto the curve's face side as one run: the curve up to the vertex, then `O`. For a closed-form row (`Pcurve::extends_past_span` true) the curve's pieces run on past the vertex (`through_of`'s continued span), and `monotone_run` asks the run to pass both column ends, so the continued curve past the vertex must be monotone across the columns too. The run's argument does not read that part: past the vertex the run is `O` (`line_onward`, `curve_onward`). A row with no form past its span asks nothing past the vertex (`monotone_run`'s `stop`).

## Measured (`embedchart/fold-back-measure`, `TMP_RELAX`, on PR 8050 `6186177a`)

The switch retries an axis that refused, for a closed form whose other edge is no arc of its conic, with the curve over its own span and the run stopped at the vertex, read as one run only (never the fold-back).
- `topo` `injective::` unit rows: one moves, `presentation_rows::a_run_out_on_one_axis_is_stuck_only_with_the_other`: the 0.3 cell at the reflex corner is presented as one run, where it pins `Local`.
- 79 sweep tests (every 8th matching `cylind|slot|boss|hole|cone`) through the census door: in 9 the switch presents cells that refused (from 4 to 4160 cells a test), and no test's verdict counts move (2735 Embedded, 129 Crosses, 373 Refused with it; the 9 the same without). Three tests timed out at 400 s either way.

## Owed

Whether to drop the ask for closed forms: sound by the run's own argument, it re-pins the unit row above (to the presented run) and reaches more cells, but nothing measured certifies more. A design call for this track's orchestrator, not a defect.
