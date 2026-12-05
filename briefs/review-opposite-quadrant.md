# EMBEDCHART — review: opposite-quadrant (a chart corner held by no clip names Zero::Point)

Read `briefs/review-common.md` (same branch) first; it binds.

- **PR**: evgunter/cad 8336, branch `embedchart/opposite-quadrant`.
- **Frozen head**: `ee1992136a9093bb97ea9c9039527728281543d1`. Hosted `gate ok` is green, with main d7f9266d4 merged.
- **Implementer brief**: `briefs/fix-opposite-quadrant.md`.
- **Rows**:
  - `work/embedchart/a-cell-in-the-quadrant-opposite-a-reflex-chart-corner-names-no-zero.md`: the unit, closed in the PR.
  - New: `work/embedchart/a-cell-opposite-a-reflex-corner-whose-line-lies-a-rounding-inside-it-names-no-corner.md`.
  - Evidence added: `a-cell-a-few-ulps-short-of-a-shared-edges-line-reads-its-end-with-no-zero.md`.
- **Measurement branch**: `embedchart/opposite-quadrant-measure`. Measurement only. It carries the census door, TMP_OQ/TMP_OQC and the env-gated PROBE_TWO_SIDED.
- **Probe branches**: `embedchart/opposite-quadrant-review-<A|B>`.
- **Review tier: dual.** The other reviewer works independently.

## The change, as reported (`crates/topo/src/injective.rs`)

- **`chart_corners`**: `corner_cut`'s chart-corner reading, lifted out as a function. `corner_cut` reads it unchanged. There is no fourth corner notion.
- **`rect_corners`**: finds a near vertex that is a chart corner whose two lines, each placed as a clip's would be, touch a rectangle side one-sidedly. The touch is `within_touch` with `(0, few_ulps)`, read as `on_cell_side` reads it.
- **`zero_of` rule 3**: such a vertex, if loose and held by no clip, names `Point(s,t,V)`.
- **`present_chart_in`**: moves the corner's two sides out to the lines' outward bounds.
- **Soundness, as the implementer argues it**:
  - The rectangle only grows.
  - V lies at the corner within its lines' enclosures, as at a two-clip corner point, and exactly so at f64.
  - `sign_on`'s Point reading is unchanged.
  - There is no new ε concession: the touch only decides that the lines are the cell's sides.
  - A V that lies a rounding inside is refused.
- **Contract note**: `Zero::Point` can now name a corner whose sides are the cell's own, not the face's edges. The implementer checked every reader: `sign_on`, `tied_side`, `corner_axes`/`wedges_apart`, `heading`, `past_read`, `through_read`.
- **Measured**:
  - Notched half donut (census door): 2/4 → 0/4 (Refused → Embedded).
  - π/4 seam, every line cut (PROBE_LINES): 10/10 → 0/10.
  - Box edge: 8/78 unchanged, not reached.
  - The other 3,043 census asks and 140 body rows are unchanged.
  - Tour walk: 82/85, all 87 WALK lines identical.
- **New body row**: `a_reflex_corner_on_a_cells_side::the_notched_half_donut_is_embedded_at_f64`, five poses × both scalars.
  - f64: 4/5 embedded. The mirrored pose is pinned refusing, because V's line is 3.3e-16 inside the cell.
  - Interval: 5/5 pinned refusing, at the clip-end row's shape.
  - It was test-merged with clip-end-k (PR 8328): the Interval exits move but stay plane×torus.
- **Mutants**: five were run and each went red. They are: fix off; sides not moved out; touch dropped; touch dropped with sides not moved (a false sign); touch read two-sided.

## Claims to falsify

1. **The grown rectangle is sound.**
   - Moving the corner's two sides out to the lines' outward bounds must keep the rectangle a superset of the face's part in the cell.
   - It must also never put V anywhere but at the rectangle's corner, at both scalars.
   - At `Interval`, which bound is "outward"? Is the corner then still V within V's enclosure?
   - Find a pose where the moved side takes in a point of another face's part, or of the other quadrant, that the separator then signs wrongly.
2. **The one-sided touch decides "the line is the cell's side".**
   - `within_touch` with `(0, few_ulps)`: is `few_ulps` a concession in disguise?
   - Could a line lying few_ulps *outside* the cell, past the touch, make the corner name V while the face's part does not reach V? If so, there is an ε concession that the "no new concession" claim hides.
   - Compare `on_cell_side`'s seven existing concessions.
3. **"Loose and held by no clip" is the right gate.**
   - Find a vertex that passes `rect_corners` but is the end of a clip on a neighbouring side, or one where another zero (curve, side) should win.
   - Does rule 3's order in `zero_of` let a Point shadow a truer zero?
4. **Every reader of `Zero::Point` holds for a corner whose sides are the cell's.** Re-check the implementer's sweep rather than trusting it. Pay most attention to `corner_axes`/`wedges_apart` and `heading`: do they read the face's edge directions or the rectangle's, and does the answer change when the sides are not the edges?
5. **The mutants are load-bearing and the body row pins real behaviour.**
   - Re-run at least the "touch dropped and sides not moved" mutant, which gave a false sign.
   - Check that the new slow body row is named in the PR so hosted CI's gate runs it.
6. **The filed rows are honest.**
   - Is the "rounding inside" case truly a refusal and not a false sign?
   - Is the PROBE_TWO_SIDED rejection argued correctly?
7. **Style and contract text**: ordinary review-common items. `injective.rs` is claimed by embed, embedcone, embedcorner and embedsmooth. Flag any doc text that now under-describes `Zero::Point`.
