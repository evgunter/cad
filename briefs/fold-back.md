# EMBEDCHART — a corner of a row with no form past its end (implementer brief)

Unit row:
`work/embedchart/a-corner-of-a-row-with-no-form-past-its-end-refuses-where-the-boundary-reads-it.md`
(P0). It is on `origin/embedchart/orchestrator` until the state sync
lands.

- **Branch**: `embedchart/fold-back`.
- **Review tier: dual.** This is a new reading of a face near a vertex,
  exactly where a reading certifies too much.

Read `briefs/trace-then-fix-common.md` (same branch) first; it binds.

## Stacked on PR 8050

This unit builds on `embedchart/chart-image` (PR 8050), which is in
its fix pass now.
- Branch from `origin/embedchart/chart-image`.
- Merge it again (merge commit) whenever it moves.
- Once 8050 is on main, merge `origin/main`.
- Open your PR against `main`, as a **draft** whose body's first line
  says it is stacked on 8050. Mark it ready only after 8050 has
  merged.

## What is decided (do not re-open)

Read the carrier row's section "Decided: a corner reads a row only
over its own span (2026-12-03)" in
`work/embedchart/curved-presentation-reads-plane-and-cylinder-images-only.md`.
In short, for a curved edge `E` whose row has no form past the vertex
`V` (`Pcurve::extends_past_span` false), with `O` the corner's other
edge, straight in the chart:

- **Fold-back (new).** `O` does not advance past `V`'s column on an
  axis `E` is a graph over, and is decided to leave onto the face's
  side. Then `R` stops at `V`'s column, `E` is read up to `V`, and the
  zero is `E` within its span.
- **One run (exists).** `O` advances past the column. Read `E` up to
  `V`, then `O`, reached **without** continuing `E`.
- **Otherwise:**
  - `O` turns back reflex → `Structural`;
  - undecided → `Local`;
  - `O` curved, or `E`'s next arc → unchanged.
- **Closed-form rows keep their continuation exactly as today.**
  Measured: dropping it costs 196 certified asks.
- **Never** read a row past its end by any extension, polynomial or
  tangent.

## Soundness conditions the designers named (all required)

1. **The fold-back condition.** State it as "`O` stays in the closed
   half on `E`'s side of `V`'s column". Do not use probe A's
   `advance ≤ 0` interval test, which the designer called weak.
2. **Check over the unclipped hull of the cell and `V`.** Two checks
   are needed:
   - nothing bounds the face there except `E` and `O`;
   - **no other copy of `E`** (a whole turn over) reaches there.

   Probe B checked copies only over `E`'s own columns; check them over
   the unclipped columns.
3. **`toward`, the direction `E`'s column coordinate moves into `V`,
   comes from the run.** Probe B read it from the last 64th of the
   span; do not.
4. **`O` stays strictly on `E`'s face side wherever it crosses `E`'s
   columns.** This is `leaving`'s existing rate check, read over `E`'s
   own parameters.
5. **The run's monotone check asks for the continued curve, which the
   argument does not need.** Probe B's unit row
   `a_run_out_on_one_axis_is_stuck_only_with_the_other` shows it.
   - For rows with no form past `V`, the run must not ask for it.
   - For closed forms, decide by measurement whether relaxing it moves
     anything. If it does, file a row; do not change closed-form
     behaviour here.

## Rows the unit needs

- A fold-back positive, and a clip negative: `O` turning back onto the
  non-face side must refuse.
- A copy of `E` lying in the clipped-off columns must refuse.
- A mutant dropping the "does not advance" test, red.
- A mutant reading the copies over `E`'s columns only, red.
- A witness for the run on a row with no form past its end. None was
  measured; build one.
- A pin of what remains refused `Structural`: lifting 8050's refusal
  moved none of the 279 unit rows, so nothing pins it now.
- **Body rows.** Both cone cavities (wedge, frustum), cap × cone across
  the hyperbola, asked alone. Use the census door's face list, or the
  API's face-pair door if one exists. Run them in the program's five
  poses at both scalars. The whole solids then refuse at the
  cone × cone distance walk (EMBEDWALK's), so pin that exit by its
  pair.

## Probes to start from (unreviewed, never to merge)

- `origin/embedchart/design-rpe-A` `27e36bd54`, with
  `measure/design-rpe-A.md`.
- `origin/embedchart/design-rpe-B` `6baa23e35`, with
  `measure/embedchart-design-rpe-B.md`. Env switches: `RPE_OFF`,
  `RPE_NOCLIP`, `RPE_ALL`, `RPE_FACES`.

Both carry the census door ported to 8050's `embedded(&Geometric,
faces)`.

## Also

- Re-measure through the census door:
  - the spline section row (`mesh lift_probes::the_spline_section_bodies_read_lifts_that_close`);
  - the nine plane/torus witnesses;
  - the tour.

  Say what each exits at.
- 8050's fix pass files the hyperbola-minted-as-NURBS row (EMBEDCONE);
  do not duplicate it.
