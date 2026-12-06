# Review 2a: the one vertex reading, second round (PR 8191, frozen head `0d8f3fc5cd`)

**Verdict: APPROVE-WITH-FIXES.** No same-side input the guard admits was found to cross; P1 and
B's skewed crossing refuse; the opposite-side form is unchanged; the census door is byte-identical.
The `mraw` cover disclosure is false: `mraw` reds with the guard intact (MAJOR-1, DEMONSTRATED),
so the fix is a row and a corrected text, as for round one's `mhull`.

Probes: `embedcorner/review-one-vertex-reading-2-a`, `crates/topo/src/injective.rs`,
`mod crease_rows::review_probe_2a` (end of file), on the head with the lane's `final-mutants.patch`
applied (`TMP_MUT=<names>`). Line numbers are the head's. Band: zero `1e-9`, escalation `1e-8`, K 10.

## MAJOR-1 (DEMONSTRATED): `mraw` reds with the guard intact; its disclosure's reason is wrong

The PR body (its only home; no site text names `mraw`) says the raw and projected leans differ by
`O(η²)` under the guard, "under any enclosure's width". The guard bounds `η·arm` by the band's zero
(`opening`, `:1866`), not `η` by anything small: `η ≤ zero/arm`. At `arm = 5e-4` it admits
`η = 1e-6`, and the raw lean is then the projected one times `1/√(1+η²)`, `2.5e-13` less at lean
0.5: over 1000× an enclosure's width here.

- **`mraw_is_red_with_the_guard_intact`**: X an unskewed corner on the ray, Y the unit circle
  over ±0.01 on a chart skewed `10⁻⁶` along the ray (guard at 0.5·zero), the excess set
  `1.25e-13` past the head's threshold `fold_y + esc/arm`. The head reads; under `mraw` it refuses.
  Control (`mraw_pair_threshold_control`): `1.25e-13` under refuses, `±1e-9` as expected.
- **What does hold: `mraw` cannot certify a crossing** (sure, by algebra). The raw-vs-projected
  gap is at most `η² ≤ η·zero/arm`, and `parts` needs the excess past `esc/arm = K·zero/arm`;
  with `η ≤ 1 ≤ K` the gap never carries a refused excess past it. So the red is completeness, as
  `mhull`'s was. The disclosure should say this, and carry the row.
- A corollary worth stating at the guard: **guard and `parts` together give `η < excess/K ≤ 0.2`**
  wherever the case reads. So "decided zero at the band" never admits a steep face, whatever the
  arm.

## Claims

1. **The f·r̂ = 0 argument: HOLDS** (likely). A corner's tied side is the rectangle's whole side
   (`Arms::Corner(p.span(side))`, `:1965`) and a through side's two arms cover its span; a curve's
   run is monotone in its column coordinate past both ends of the cell's columns
   (`present_curved` step 1, `:7424`), so every column, and every face point, has its tied point.
   Every line's velocity is in `f = p.leaving(s)`, the chart's jet over the whole rectangle
   (`:2931`). At the arm's end the face reaches no slice past its last tied point when `f·r̂ = 0`:
   the rectangle's other side is a line in that slice. Not built (the fixtures do not hold faces).
2. **The η residual: HOLDS as far as the doc derives it; one gap by inspection (MINOR-1)** (likely).
   - Term by term: shift `≤ η·L` (`off` normalised by `|f||r|`, `:2061`); place error
     `≤ η·L·max|g′|` with `steep` the hull over every arm of `|g1·a/g1·r|·|r|/|a|` (`:2051`);
     depth `≥ σ·L` (`sine` over the whole rectangle); per unit depth `η·max|g′|/σ`. The code's
     `fold` (`:1870`) is that, taken at the enclosures' upper ends (`steep` holds 0 at the vertex,
     so the fold enters at its `hi`, which the lane's "four thresholds" counts right).
   - Inside the fold: the lane's row refuses. **Just outside** (`the_fold_edge_from_outside`, the
     lane's fold fixture with the excess set off Y's own fold): `fold + 1.05·thr` reads,
     `fold + 0.95·thr` and `0.95·fold` refuse. `mfold` reds it at `0.95·thr`, past the fold, which
     the lane's row (inside the fold only) does not pin.
   - **With η ≠ 0, the arm-end question does get worse**: MINOR-1.
3. **The guard: HOLDS** (sure). `square` (`:1866`) decides `off·arm` zero on both faces, `off` an
   enclosure over the whole rectangle. For a curve, `f` is the chart's derivative across the side
   the face is on, over the whole cell: the columns' velocity. P1
   (`an_oblique_crease_that_crosses_is_not_read_apart`) and B's skewed crossing refuse on the head;
   I compared both to the originals on `-a`/`-b`: same images, spans and tie. Mutants: `mfr` reds
   B's row; `mfold` reds the fold row (and my edge row); P1 needs both (`mfr,mfold`), as tabled.
   **No other admitted crossing found.** Tried: a large `η` under a small arm (the guard admits
   `η ≤ zero/arm`), but `parts` then needs the excess past `K·zero/arm`, so `η < excess/K ≤ 0.2`
   wherever the case reads; and the arm-end drift (MINOR-1), which needs cells far past the arm.
4. **The opposite-side form: HOLDS** (sure). `opening` returns `x.sine + y.sine` on `flip`
   (`:1860`) and `parts([o])` sums its rates, as the base's `parts([x.sine, y.sine])`. `tied_read`'s
   departing, slope and bend lines are the base `tied_side`'s byte for byte; `level` and step 4 are
   unchanged. `steep`'s `reduce(..)?` cannot be `None` (an arm always exists).
5. **B's rows and the mutants: HOLDS but `mraw`** (sure). All 19 mutants of `final-mutants.patch`
   re-run singly on the 469 `injective::` rows (my probes skipped): each reds exactly its table's
   rows; `mraw` reds none. All 171 pairs of the 19 red at least one row (run on the union of the
   singles' red rows). `mhull`'s doc (`a_curve_over_a_wide_span_is_read_on_its_arms`) now says the
   velocity across the ray changes sign: true. `mraw`: MAJOR-1. Body-level mutants not re-run.
6. **The join against `continues`: checked, HOLDS** (likely). The lane checks rather than shows:
   `join_of` (`:8842`) requires the carrier one `Circle`/`Ellipse` (`mjconic` reds), the span a
   whole turn, and `through_of` reads `t0 ± (½ + 1/64)` turns (`:7302`), under one period either
   side, so the conic passes `V` once there. `past_read`'s doc names this (`:13893`).
7. **The re-base: HOLDS** (likely). The diff against the base touches `injective.rs` in 13 hunks,
   all the unit's; `curved_walls` passes `join_of` where it passed `None`; `through_of`'s closed
   edge refusal is kept except for the join. No `tied_corner`, `Tied::`, `tied_for`, `relative_curvature`,
   or `enum Kind` remains (grep). Nothing of 8188/8195's is reverted that I found.
8. **Nothing certifies that should not: HOLDS** (sure). I re-ran the 90-test door myself
   (`census.sh`, `final-gate.patch`, `TMP_GATE=1`) on `f597ffeaee` and `0d8f3fc5cd`, no lane runs
   reused: 3159 asks each, 2926/97/2/70/64 on both; base and head sorted-identical, and each equal
   to the lane's file; the 97 `Crosses` lines byte-identical in order; the two reds the same on
   both (the plate, `a_plane_tangent_to_a_hole_answers_every_op`). The 16 alone, run myself with
   the row's assert turned into a print: base 8 `Budget{Depth 40}`, 4 `Vertex(2v1)`,
   4 `Vertex(6v3)`; head 16 `Embedded`. The tour walk: the lane's `final-walk-*` are identical
   (82/85); not re-run.
9. **The texts: mostly HOLD** (likely). `tied_parted`'s doc, `opening`'s and `TiedSide`'s fields
   say what the code does. Gaps: the doc's per-face fold (MINOR-1); the module concession
   (`:177-200`) names no `off` term (Style); the work rows' citations are stale (Style). The P3 rows
   are enough for a cold lane. The body names the narrowing against `h_A`/`h_B` and its cost
   ("nothing measured", the 16 at `≤ 2e-14`).
10. **CI: HOLDS for kernel; the brief's app premise is wrong** (sure). Run 47621350797: kernel red
    only on `a_solid_holding_a_tied_vertex_is_read_at_second_order` (log checked). App is
    **green**, not red on the seat8 digests: the base's app job (run 47605021402) is red, the
    head's green. The log's 04:12Z entry says 8188's run was green only because its slow set
    skipped editor-core; the same is likely here. Not a defect of the PR.

## Findings

- **MAJOR-1 (DEMONSTRATED)**: above.
- **MINOR-1 (BY-INSPECTION, unsure): the fold's per-face argument fails at slices past a face's
  tied side.** With `f·r̂ ≠ 0` a line runs `η·L` along the ray, so a corner's lines reach behind the
  vertex, and a side's past its arm's end. There the face has no "own slice" place
  (`tied_parted` doc, `:1762-1766`); comparing against the other face's tied point instead brings
  in the *other* face's slope, `steep_y·η_x/σ_x`, which no fold term carries (a straight corner
  folds 0 against a steep partner). I found no crossing: with `η·arm ≤ zero`, the drift over a
  cell no longer than the arm is under the band, and every crossing I set up needed the cell
  `≳ R·√(R/zero)` long or a radius under the tolerance. But nothing ties the cell to the arm
  (the lane's own band row reads a `1.4e-4` arm on a `0.01` cell).
- **MINOR-2 (sure): the 06:20Z ruling's "P1 at body level" is not met.** The body argues no sweep
  op builds it and says tier 3's refusal is not established. Disclosed, not scheduled.
- **MINOR-3 (sure): `mfr`, `mfold` and `mleanband` are each pinned by one row**, and `mends`,
  `mopp`, `mjconic` by one row between them. My edge row is a second for `mfold`.

## Style

Questions exercised: Q1, Q2, Q3, Q4, Q5, Q6. Q8: `tied_parted` through `lean` and the join path
read whole, not the 46k-line file. Q7 in passing.

- **Q6, false cover (sure).** The `mraw` disclosure is the sixth false cover disclosure on this
  program, and like `mhull`'s it gives a reason in the wrong quantity (enclosure width, not the
  band at the arm). It lives only in the PR body, where nothing re-reads it. Look at every
  "green, disclosed" row of the table the same way.
- **Q1, `:2051-2060` (likely).** `slope` is `c1·a/c1·r`, unnormalised; `steep` is the same
  quotient times `|r|/|a|`. One quantity, two spellings, differing on a non-unit tie. The bends are
  unnormalised too, so `fold` mixes a normalised steep with sines and leans that are.
- **Q5, `:177-200` (likely).** The module's concession lists what the second-order arm concedes
  at a vertex (slopes, the bend's sagitta) but not the same-side case's `off`, which it now
  concedes to the band at the arm, nor that the conceded drift grows with the cell past the arm.
- **Q6/Q4 (sure).** The new work rows cite lines from before the last commits: the fork row's
  `one_conic` `:9418`, `one_conic_read` `:9430`, `continues` `:9536`, `lies_back` `:9619` (now
  9509/9521/9627/9710); the general-bound row's `opening` `:1847` (1853); the closed Through
  row's `:1902` and `side_through` `:5936` (1970, 6012).
- **Q6 (likely).** The general-bound P3 records neither the fold the head already carries nor
  that guard + `parts` give `η < excess/K`; a cold lane would re-derive both.
- **Q3 (likely).** The fold row and my edge row both put the steep slope on the skewed face. No
  row has the steep slope on the *unskewed* face, the MINOR-1 shape.
- **Q7 (unsure).** `opening` returns an `Option<Interval>` that `tied_parted` then bands, and the
  guard lives in `opening` while `level` and the bends live in `tied_parted`: the same-side case's
  conditions are split across two functions.
