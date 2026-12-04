# Review B: PR 8159 `embedcorner/coordinate-line-corner`, frozen head `a7b17f0c4`

**Verdict: APPROVE-WITH-FIXES.** I found no MAJOR. One MINOR: the code doc names the wrong defence
for the one surviving mutant (ML). Probes are on this branch, in `injective.rs`'s
`presentation_rows`, between `REVIEW B PROBES` markers: `rb_*` and `rb3_*`. They are never to be merged.
Runs were on the dev profile, over topo's `injective::` rows: 370 rows plus my 17.

## Per claim

1. **Admission: HOLDS.**
   - A lone vertex in the cell refuses (`rb_c1_lone_vertex…`). It is red under MA.
   - A wall's own far end in the cell refuses: the PR row is red under MA.
   - A second edge at `F` refuses, but by the three-wall arm's count: `beside_wall` takes exactly
     three local edges, so the reading never sees it. This is the reason, not the strict wall test.
   - A zero-length `O` refuses, and so does an `O` 1e-15…1e-11 long. Below the band, the refusal
     is `leaves_line`'s: `rb_c1_o_below_the_band…` is red under M1.
   - A triangle of lines, `F` = `V′`, needs inconsistent fixture data on these charts; by
     inspection, `V′`'s other edge touches the line there, so `wall_past` refuses it.
2. **One domain: HOLDS.**
   - `leaves_line`, `wall_past` and `wraps`/`chart_regular` are all asked of
     `hull_of(R, cell)` (`injective.rs:8614-8632`, `8638-8648`, `8573-8584`).
   - A wall wholly across the ruling, never touching it, stored at 0 and ±1 turn, refuses
     (`rb3_c2_wall_only_across_on_every_copy`). It is red under MR, so the hull wall test pins
     the periodic case.
   - Cone apex across the rim: the PR's `a_cones_rim_corner_reads_no_cell_reaching_the_apex…`
     is red under MD. So the P2 row's case was read wrongly before and is refused now.
   - Sphere pole: not built; same `chart_regular(hy)`: UNSURE, by inspection.
3. **`leaves_line` on a straight `O`: HOLDS.**
   - Collinear `O` (leaving tangent along the line) refuses.
   - An image leaning into the face by d: d = 1e-15, 1e-12 and 1e-9 refuse; 1e-6 and 1e-3 read.
   - Leaning across, by 1e-15, 1e-9 or 1e-3: every case refuses.
   - From the far end: the PR's row covers both `End`s, red under M1. Rounding: one `Interval` rate.
4. **Strict wall test: HOLDS.**
   - A wall on `E` and a wall on the line's continuation below `V` refuse. They are red under MS.
   - A wall tangent to the continuation past `V`, touching or one ulp across, refuses. One ulp off
     refuses too, conservatively; 1e-6 off reads (`rb3_c4_…`).
   - One ulp each side: the PR's row is red under MS and MU.
5. **Arm boundary: HOLDS, by inspection and the PR's row.**
   - `present_chart` sends a cell to `curved_walls` iff a local edge is curved.
   - `corner_of` takes exactly two walls, so a pair of lines reaches the reading only through
     `beside_wall`'s three-wall arm (`injective.rs:5737-5750`).
   - Its `find_map(… .and_then(Result::ok))` falls through when the line pair errs: no cell read
     on main is lost, and no `Structural` refusal escapes the new arm.
   - `corner_read`/`unread_corner`: `lines()` short-circuits (`:4284`); MB reds the PR's row.
6. **Mutants reproduce: HOLDS, but one defence's stated reason is wrong (MINOR-1).**
   - All 13 reproduce on the frozen head (`mutants.py`, paths adapted).
   - Counts match the table except M1: 18 PR rows red, against the table's 14. The table predates
     the merge of main into the head.
   - MR, ML and MD each red exactly the rows the table names.
7. **Nothing certifies that should not: HOLDS, from the records and CI. I did not re-run it.**
   - The records on `…-measure` match the body.
   - Walk: every verdict is the same; `bench`, `bench60` and `bench90` read `Crosses (1v1, 8v1)`
     both times; only the four split counts move.
   - Census: rounded cylinder 108 E 28 R → 120 E 16 R (witness cells: torus `4v1` × cylinders
     across `7v1`, the 1.08e-4 ruling and an ellipse); other fixtures differ only in `ms`.
   - The suite's negatives are green in CI (fast and slow sets).
8. **CI: HOLDS.** `test (kernel)` on `a7b17f0c4` is red only on: the cone-legs row
   (`ruled_region_rows::a_cones_circle_legs…`, every ε); and in the slow set,
   `a_cone_cut_out_through_its_base…` and `a_nodes_corners_hold_and_its_lens_refuses`.
   Main's push CI skips the tests, so other lanes' CI is the evidence. Cone-legs is red on
   `scalar/a-value-view-door…` (run 47260884454) and `green/p1-batch-a` (47262026679); the two
   slow rows on `embedcorner/second-order-arm` (47255692328). The new body row passed (5.8 s).

## Findings

**MINOR-1, DEMONSTRATED: the ML survivor's defence names the wrong guard.**
- Where: `injective.rs:8609-8613`. The doc says a copy of a straight `O` a turn on "meets the hull
  only in a cell a turn wide, which `sheets` refuses".
- Probe: `rb_c2_long_o_whose_copy_meets_the_cell`. `O` is a parallel 2π − 0.03 long, so its copy
  meets a cell 0.1 wide.
  - On the head, under ML alone and under MR alone, it refuses.
  - Under ML+MR together it **reads**.
  - So in the row harness `sheets` refuses nothing here. What does refuse is the wall test over
    the hull at `F`'s wall, and `O`'s walk over the hull covers for the wall test.
- The survivor is truly subsumed: a copy of `O` meeting the part across the line needs `F` there,
  or `O` passes back through `V`. But the reason is the wall test at `F`, which is what the code's
  doc must say (claim 6). Production's extent would likely make `sheets` refuse too. That is a
  second guard, not the one argued.

**NOTE-1:** The PR table's M1 count (14) is stale on the frozen head (18); its rows are still red.

## Style
Questions exercised: Q1, Q2, Q3, Q4, Q5 and Q6 fully; Q7 and Q8 partly. I did not read
`injective.rs` end to end (about 38k lines). I read `reading_in`, `present_line_corner`,
`corner_reach`, `far_corner`, `walk_from_vertex`, `curved_walls` and `beside_wall` whole.

- **S1 (Q1, sure).** `reading_in` has two spellings of "an edge's chart path over its span".
  - The straight arm calls `wall_paths` (`:7731`).
  - The curved arm hand-builds `(u.curve.clone()?, (span.0.lo(), span.1.hi()))` (`:7737-7740`).
    That is `wall_paths`' curve branch (`:6693-6694`) verbatim.
  - `Reading::Line`'s anonymous `(ChartCurve, (f64, f64))` is `FarCorner`'s `path`/`span` pair a
    third time.
  - Where else to look: `o.arc … span` in the corner readings (`:8420`, `:8692`).
- **S2 (Q4, likely).** The note "Only presentation rows reach this with a wall beside; no body row of
  `topo`'s suite does, a measurement nothing guards" (`:8639-8640`) is now stale in spirit.
  - The new reading always has a wall beside: the curve leaving `F`.
  - The 12 new census `Embedded` and the new sweep row reach it. The note stays literally true only
    because that row is sweep's, not topo's.
- **S3 (Q1/Q6, likely).** The new body row hard-codes the witness's cut: `n` and
  `d = 0.666_716_894_892_375_5` (`self_intersection_proves_injectivity.rs:11000-11003`).
  - Its doc says `d` is "`10⁻⁴ + 20 ε` below the torus face's least support".
  - `reach_split_gate_window.rs:416` computes that from `support` and `eps` at run time. The
    literal does not move with `CAD_TOLERANCE_EPS`, so the doc's derivation is false off the
    measured ε.
  - It is an undisclosed copy of the witness fixture.
- **S4 (Q2, likely).** MINOR-1's comment, new in this PR, argues rather than cites a guard, and
  does not say that ML and MR cover for each other.
- **S5 (Q3, likely).** `beside_wall`'s three-wall arm count refuses before any guard is read. So a
  probe or row with a fourth local edge cannot exercise the reading.
  - Several of my first probes were vacuous this way; I rebuilt them as `rb3_*`.
  - The PR's refusal rows that the mutants red each hold exactly three.
- **S6 (Q5, unsure).** `Reflex::Unread`'s "a corner of two lines on any chart" (`:7618`) means
  any of the four: a plane's gets no `Reading::Line` (P3 filed).
- **S7 (Q7, unsure).** The straight arm's `regular` `matches!` (`:7724-7730`) restates the curved
  arm's `match s` surface list in a second form; a chart kind added to one misses the other.
- **S8 (Q8, sure).** `injective.rs` (about 38k lines) gains about 380 here; the accumulation is the file's.
- **S9 (Q6, sure).** Disclosed deviations are scheduled or improvements:
  the plane and vertex-alone siblings are a P3 file; the 64-pieces refusal is a P2 file; the
  brief's third bullet (`wall_past` for `leaves_line` from `F`) is a weaker demand, an improvement.

## Delta check: `a7b17f0c4..ea8401c8c` (one commit, no main merge)

**LAND.** No fix is still owed. Mutants were run on the new head over topo's 372 `injective::` rows,
all green unmutated.

1. **Subsumption docs: TRUE.**
   - The ML-guard comment and `walk_from_vertex`'s doc now name the pair: the hull walk, and the
     wall test over the hull at the far end's wall.
   - `a_long_other_line_whose_copy_meets_the_cell_is_not_read` is my `rb_c2_long_o…`.
   - It is red under MLR, and green under ML alone and under MR alone.
2. **Cone two-line row: HOLDS.**
   - Red under MD, together with the rim row (MD: 2).
   - `chart_regular` on a cone is `y.0 > 0.0 || y.1 < 0.0`. So a hull from `v = 1e-9` excludes the
     apex and reads, and one from `v = 0` refuses. The row pins `0.0` and `−0.05`.
3. **Re-counted table: spot-checks match.** M1 18, MLR 5, MD 2. Also ML 2 and MR 2.
4. **Refactors: no reading changes, by inspection.**
   - The straight arm keeps the same four surfaces, the same one-use gate and the same
     `wall_paths` path. The curved arm's path from `wall_paths` equals the old
     `(u.curve, (span.0.lo(), span.1.hi()))` off a plane.
   - The old `curved(o)` gate is gone, so a full coordinate line `O` (iso `full`) now gets a path
     too. `full` needs a closed edge, and `corner_of` makes no corner of one, so no corner reaches
     it. NOTE only.
   - The stale wall-beside note is removed, and `Reflex::Unread` is reworded.
   - The fixture's `d` is stated as the cut at the default ε: `DEFAULT_EPS` is 1e-9, so 20ε is
     2·10⁻⁸, which is true.
5. **CI on `ea8401c8c`: HOLDS.** `test (kernel)` is red only on:
   - the cone legs (fast set, every ε);
   - `a_cone_cut_out_through_its_base…` and `a_nodes_corners_hold_and_its_lens_refuses` (slow set).

   Both new rows and the body row pass.
