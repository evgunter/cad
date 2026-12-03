# Review A — PR 8062 `embedcorner/short-other-edge` @ `b667d58cbb`

**Verdict: APPROVE-WITH-FIXES.** No certificate I could build goes wrong at
the frozen head. Every falsification probe on all three readings refuses
where it should and reads where it should. The fixes are about records,
not soundness. (1) The PR's account of why M6/M7/M9 survive leaves out a
guard that is doing work: `line_onward`'s `passes`, whose comment calls
it not load-bearing. (2) The brief's "F for every corner" mutant and
"E's far end admitted" mutant both survive with no row. (3) The plane
row's fixture puts `W`'s far vertex somewhere other than the end of its
arc.

## Executed

- Worktree at `b667d58cbb`; probe rows `probe_plane_far_end`,
  `probe_curve_far_end` and `probe_ruling_far_end` in `presentation_rows`,
  on this branch (`30b38b17e`).
- `cargo test -p topo --lib injective::` (debug): 298/298 at the head,
  301/301 with the probes.
- Mutant runner `review/short-other-edge-mutants.py`. Each mutant runs
  over `injective::` plus the probes.
- `demos/tour` `embed_walk`, release, at the head.
- CI run 47020164444: read its jobs and kernel log through the API.

## Claims

**1. Only `F` is admitted: HOLDS. One sub-case is pinned by no row (MINOR-2).**
- `W`'s own far end in the cell refuses in all three readings: plane,
  curve, and ruling (also when only geometry finds the vertex).
- The plane two-edge loop (`E` the chord `F→V`, `O` the arc) is `Local`
  with the cell holding `F`, and with a tight cell around `V`.
- A closed `O` gives `far_end = V` (checked by reading the code).
- A short read edge whose far end `Q` is in the cell is `Local`. This
  holds with the next edge arriving at `Q` from below (the face comes
  round `Q`) and from above.
- But under **M10**, where both line corners also admit
  `far_end(e, vertex)`, all 301 tests still pass. That includes both
  `Q` probes, which stay `Local`: any wall leaving `Q` touches `y = 0`,
  so the strict wall check refuses it. "E's far end still refuses" is
  true, but only as a defence, and no row pins it.

**2. `W` is decided strictly on `E`'s face side over `R`: HOLDS.**
- Plane:
  - `W` from `F` parallel to `E` is read, since `y = F.y > 0`.
  - `W` crossing `y = 0` inside `R` is `Local`. The same `W` with the
    cell cut to `u ≤ 1.01`, so that it crosses outside `R`, is read
    (`Of`), which is correct.
  - `W` ending 1e-12 below `y = 0` inside `R` is `Local`.
- Ruling: `W` stored a turn on is read when it is on the face side, and
  `Local` when it is stored a turn on and crosses the continuation.
- Curve: `W` crossing the arc in the columns is `Local`. `W` running
  vertically up from `F` inside the circle is read.
- One-ulp wrong-side mutants all go red:
  - U1, plane `v.0.next_up() > 0`: red on the PR's plane row.
  - U2, `wall_within`'s `lo.next_up() > r0` / `hi.next_down() < r1`:
    red on 2 existing ruling rows.
  - U3, `graph_beside`'s `ell.0.next_up() > l.1`: red on
    `a_curve_with_a_wall_beside_it_reads_every_copy_of_the_wall_strictly`.

**3. The connectivity argument as built: HOLDS (probes in 2).**
- `W` turning back across `E` inside `R` refuses in all three readings.
- `O` bulging back toward the line is the PR's own ruling row, and M2
  turns it red.
- Gap (d) is real and pre-existing. Its claim that "`F` in `P` is safe
  because `W` is refused" holds except where the edge leaving `F` is a
  seam (`no_boundary`), which filters it before any check
  (`injective.rs:8901`). Not constructed. UNSURE.

**4. The curve-reading guards: PARTLY FALSIFIED (the account, not the code). MINOR-1, DEMONSTRATED.**
- **Mall**: `far` with no filter at all (conic, run and curved `O`)
  *plus* `F` admitted on the run path's re-clear. All 301 tests pass,
  every probe included.
- **M6p**: M6 plus `line_onward`'s `passes` removed
  (`injective.rs:7210`). Red on
  `a_run_with_a_third_edge_in_reach_is_not_read`'s second assertion
  ("the line ends inside the columns", with no wall at `F` at all).
- My probe has a short tangent `O` with `F` in the cell and the edge
  from `F` made a seam (two uses). It reads `Local` at the head and
  under Mall. Under M6p it reads `Of`, which is a false run certificate
  in that fixture.
- So M6 survives because of `passes`, not, as the PR says, because "a
  run admits no wall beside".
- The PR names "an analytic seam at `F`" as the only cell where the
  guard alone stands. It is not: `passes` holds that cell too.
- The comment at `injective.rs:7205-7207` ("which [`beside_of`]
  refuses … not load-bearing beside it") now describes one half of a
  pair of guards that each cover for the other. Deleting either one
  turns nothing red.
- `curve_onward`'s pass-the-far-end check is the same shape for M9
  (checked by reading the code).
- The seam probe can serve as the guard's row if the fix pass wants
  one.

**5. Mutants reproduce: HOLDS for the ones re-run.**
- M0 is red on the three new rows.
- M1 is red on the ruling row and on
  `a_rulings_corner_with_a_third_wall…`.
- M3 and M4 are red on the plane row.
- M5 is red on the curve row plus 3 existing rows, the same as the
  PR's table.
- M2, M8a/b/c, and M6/M7/M9 alone were not re-run. Mall is their union
  and survives.
- The brief's extra mutants:
  - "Admits `F` for every corner" is Mall for the curve reading and M10
    for the line corners. **Neither goes red: finding (MINOR-2).**
  - The one-ulp mutants go red (claim 2).

**6. Nothing new certifies: HOLDS.**
- The tour `embed_walk` at the head reproduces the measurement branch's
  `walk-after.txt` **bit-identically**: 82 of 85 hold, `bench`,
  `bench60` and `bench90` read `Crosses (1v1, 8v1)`, and `tiltedcut_*`
  and `cutaway_*` match the reported 541/78/1079/2173.
- I did not rebuild "before". The drops come from the author's
  `walk-before.txt`.
- Which of the two new admissions buys the drops is UNSURE: the far end,
  or the plane corner's new third wall, which can enter with no `F` at
  all.
- The `injective::` negatives are green under the head. I did not run
  the slow `self_intersection_proves_injectivity`.

**7. Rows filed: HOLDS.**
- (a) carries the two witnesses and the window cut's moved exit, with
  measurements.
- (c) is P3 with no witness, and says why the plane two-line argument
  does not carry over.
- (d) is the pre-existing `P` gap. Its far-end claim is as in item 3.
- The evidence added to EMBED's margins row matches the measurement file
  (rises 6.2e-15 … 4.4e-17).
- The unit's row can close.

**8. CI: HOLDS.**
- Run 47020164444, `head_sha` `b667d58cbbf3…`, completed.
- `test (kernel)` has 1 failure in 7967:
  `ruled_region_rows::a_cones_circle_legs_read_no_chart_frame_at_the_escalation`
  (`left: 30`). It is tracked under `work/green/` (three files).
- app, lint, corrupt input and mesh budget are green.

## Findings

- **MINOR-1 (DEMONSTRATED).** The PR body's argument for M6, M7 and M9
  ("the wall at `F` refuses"; "the guard bites only at an analytic
  seam") misses `line_onward`'s `passes` (`injective.rs:7205-7215`) and
  `curve_onward`'s equivalent.
  - These, together with the re-clear's `None`, are each the other's
    defence. M6p goes red on an existing row and turns the seam probe
    into a false `Of`.
  - The `line_onward` comment calling `passes` not load-bearing is now
    misleading.
- **MINOR-2 (DEMONSTRATED).** The brief's "F for every corner" mutants
  survive the whole `injective::` suite: Mall (curve) and M10 (line
  corners admitting `E`'s own far end).
  - The refusals they remove are defences backed by the strict wall
    checks, and no row pins them.
  - The PR discloses M6/M7/M9 but not M10. Its body says "E's far end
    still refuses (that is the next row's shape)", and no row turns red
    if it stops.
- **MINOR-3 (DEMONSTRATED).** In
  `a_planes_line_corner_whose_arc_is_short_reads_the_wall_from_its_far_end`,
  `W`'s far vertex is not at the end of `W`'s arc. `quarter` places a
  line's far end at `origin + dir.get()`, a unit length away
  (`injective.rs:16919`), and the row's re-placement loop skips edge 21
  on purpose.
  - Probe: a `W` arc ending inside the cell, with its vertex left where
    `quarter` puts it, reads `Of`; with the vertex placed correctly it
    reads `Local`.
  - So the row never exercises "a vertex of `W` other than `F`", and its
    positive reads a boundary whose vertices disagree with its curves.
- **NOTE-1.** `!th.conic` in `far`'s filter (`injective.rs:8308`) looks
  redundant with `straight(..)?`: a conic's next arc is curved in a
  harmonic chart. That is one reason the conic half of M7 cannot go red.
  UNSURE whether a parallel on a cylinder ever reaches `graph_read` as
  a conic.
- **NOTE-2.** In the plane corner, a wall beside with no `F` involved
  (a free third wall) is newly admitted. This is disclosed. I could not
  build one on the quarter disc that meets `R` without crossing `O` or
  `W`, so it is unprobed.

## Style

Questions exercised: Q1 (prose and constants sweep over the diff; grepped
`walls_beside(` and `wall_paths(` sites), Q2 (blame on the
`present_line_corner` comment), Q3 (by mutants), Q4 (the `passes`
comment), Q6, Q7. Q5 only for the touched doc comments. **Q8 not done**:
`injective.rs` is 30 890 lines, and I read about 1 500 lines around the
changes.

- `injective.rs:7578-7584`: `present_plane_corner` now spells
  `walls_beside(piece, &Local::of(b, reach.ball(), band), …)` inline.
  PR 8024 (`the-corner-presentations-each-spell-their-reach-preamble`,
  closed 2026-12-02) gave this preamble one home, `reach_holds_only`.
  This is a fresh instance of the duplication that fix closed. It also
  differs from its sibling: `corner_beside` (`:7947`) reads both the
  ball's `Local` and `piece.local`, while the plane corner reads only
  the ball. **likely**
- `injective.rs:7475-7486` vs `:7594-7613`: two spellings of "every
  beside wall's `wall_paths` told on the face side". One is the line
  corner's `off` through `wall_within`, the other the plane corner's
  `above` through `wall_told`, with `_ => false` for a non-harmonic
  path. Other sites to sweep: `:4143` (`beside_line`) and `graph_beside`
  `:8803`. **likely**
- `injective.rs:8742-8758` vs `:8876-8882`: `beside_of` and `alone` are
  one rule spelled twice. The new doc says "Empty, with no `far`, is
  [`alone`]", which is a reconciling comment (Q2). **likely**
- `injective.rs:7435`: "The line admits only the vertex" now heads a
  comment that goes on to admit a second vertex. The old sentence is
  kept (blame `6df7bf573`) and the new text is appended
  (`b3a2820d04`). **sure**
- `injective.rs:6547-6548` (`present_corner` step 1): "No vertex is in
  reach but `V`, `E`'s other end and `F`". For both line corners `E`'s
  other end is *refused*, and only the curve reading admits it. As a
  shared step it is an upper bound, which hides the asymmetry M10 shows
  is unpinned. **likely**
- `injective.rs:7203-7207`: the "not load-bearing" comment on `passes`
  is false under the guard pair this PR set up (MINOR-1). This is the
  documentation-costume shape of Q4: the code holds and the text
  undersells the guard. **sure**
- PR body: the "§5 sweep" names its own blind spot (the read edge's far
  end), which is good practice. But its mutant table lists no mutant
  for that blind spot, and M10 survives. **likely**
- Q3: the plane row's "lone vertex" assertion is the only vertex
  refusal in that reading, and its walls' far vertices are misplaced
  (MINOR-3). Other rows built with `quarter` and a non-unit `segment`
  share the defect: the
  `an_edge_in_reach_of_the_widened_corner_refuses`-family is worth
  sweeping. This is a class, not an instance. **likely**
- `injective.rs:8300-8310`: the closure `clear` gains a second
  parameter, `far`, that shadows the outer `far`. The run path passes
  `None` explicitly while the first call passes the outer value. Easy
  to misread. **unsure**
