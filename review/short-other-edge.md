# Review B: PR 8062, short-other-edge (frozen head `b667d58cbb`)

**Verdict: APPROVE.** No claim was falsified. Every PR mutant reproduces.
The one-ulp mutant on the new strict decision goes red. The tour's split
drops reproduce, and they come back when `F` stops being admitted. There is
no MAJOR. The two MINORs are prose and a missing work row.

**What I ran** (on the head, debug unless marked; on branch
`embedcorner/review-short-other-edge-b`):

- `cargo test -p topo --lib injective::`: 302 green (298 plus 4 probes).
- Four probe rows, `presentation_rows::probe_*`, committed on that branch.
- 18 mutants, each run over `injective::`.
- `demos/tour` `embed_walk` in release, at the head and at the head with M0.
- CI run 47020164444: its jobs and kernel log, through `gh api`.
- `scripts/work.py lint`: ok.

Not run: `self_intersection_proves_injectivity`. It is in the slow set, and
the PR reports it green locally.

## Claims

1. **HOLDS.** Only `F` is admitted.
   - Probes that read `Local`: a lone vertex beside `F` (ruling and curve);
     the wall's own other end in the cell (ruling and plane); the ruling's
     far end named in reach.
   - Two-edge loop (ruling cut to `(1, top)`, `O` bulging from there back to
     `V`, holds taken from `chart_ball`): `Local` with `F` in `R` on the
     line, and with `F` out of the cell inside its ball. `leaves_line`
     refuses the bulge's turn back.
   - A closed `O` gives `far_end = V`. M8a, M8b and M8c each go red.
2. **HOLDS.**
   - One ulp past the plane's side, `v.0 > -1e-300` (U1): red. A wall from
     `F` dipping 1e-9 under `y = 0` past `V`: `Local`.
   - Ruling: the `up` wall stored a turn back still reads; `across` stored
     a turn back reads `Local`.
   - `graph_beside` made non-strict (U2): red, on a row that predates this
     PR.
   - `above` reads `in_frame`'s interval image, so `v.0` is a true lower
     bound. A `W` touching `E`'s carrier never clears it (fail-closed).
3. **HOLDS** (inspection and rows). `leaving` signs `O`'s height derivative
   over the graph for every `τ` in the columns. A straight `O` is monotone
   in the column coordinate from `V`. So `F`, if it is in `R`, is strictly
   on the face side. Every other edge at `F` is a wall, read over `R` by
   `wall_within`, `above` or `graph_beside`. The bulge row goes red under
   M2; the continuation walls go red under M1 and M3.
4. **HOLDS: the guards are dead, not "defence that bites at a seam".** M6,
   M7, M9 and the combined M679 all survive.
   - Parity: every vertex of a face's loops meets an even number of edge
     uses. `O` gives `F` one, and a seam (`uses.len() > 1`) gives two. So
     `F` always has another edge that is not filtered (a wall,
     `arc: None` included), or that edge is `E`, whose ends the curve
     reading admits already. The PR's "analytic seam at `F`" cell does not
     exist.
   - Second guard: `F` on the run inside the columns is in `R` (`rb` holds
     the run's range). Off the columns it is outside `R`, and
     `line_onward`'s `passes` holds that line.
   - M6 with `passes` removed (M6P) is red on the existing
     `a_run_with_a_third_edge_in_reach_is_not_read`. `passes` removed alone
     (P) survives. The two back each other. I found no cell where the guard
     alone stands.
5. **HOLDS.** The reds match the PR's.
   - M0: the 3 rows. M1: ruling row and third-wall row. M2
     (`Positive => return Ok(())`): ruling row and 7 others. M3, M4: plane
     row. M5: curve row and 3 others. M8a, M8b, M8c: the rows the PR names.
     M6, M7, M9: none.
   - Beyond the brief: U1 and U2 red. "Admit `F` for every corner" (M679,
     no conic, run or straight filter, re-clear with `F`): **no red**, and
     sound by claim 4. P survives; M6P is red.
6. **HOLDS.**
   - The head walk is byte-identical to the PR's `walk-after.txt` (85
     lines; 82 hold; `bench`, `bench60`, `bench90` still
     `Crosses (1v1, 8v1)`).
   - Head with M0 (`far_end` returns `V`): byte-identical to the PR's `walk-before.txt` (main), so all four split drops come from admitting `F`. I did not re-run the census table.
7. **HOLDS, with MINOR-2.**
   - (a) is filed P0 with three witnesses. (c) is filed P3, and its three
     readings exist as named.
   - The margins evidence matches the measure doc (6.2e-15 to 4.4e-17 at
     depths 17 to 24).
   - The unit is closed with `pr: 8062`.
   - (d) is pre-existing and scoped to `P`, the cell's part past the line.
     Its "far end … in `P` … `wall_within` refuses it" covers only `F` in
     `P`.
8. **HOLDS.** Run 47020164444 is on `head_sha b667d58cbb…`. Kernel failed 1
   of 7967 tests: `ruled_region_rows::a_cones_circle_legs_read_no_chart_frame_at_the_escalation`,
   `left: 30, right: 29`, tracked by three `work/green/` rows on main. App,
   lint, corrupt input and the meter are green.

## Findings

- **MINOR-1 (BY-INSPECTION). The M6/M7/M9 guards are not scheduled.** The
  PR calls them "defence, and that is a finding" but files no row. An
  unpinned defence has a row by precedent:
  `work/embed/leaves-lines-scan-of-a-chart-curves-other-copies-is-pinned-by-no-row.md`.
  Per claim 4, that row should say "dead by parity and `passes`", not "pin
  at a seam".
- **MINOR-2 (BY-INSPECTION). (d) should cover `F` outside the cell.** Take
  `O` entering `P` from outside `R`, with `F` out of the cell but in `near`
  or the cell's ball. Before this PR, `F` in reach refused that cell by
  accident. Now `F` is admitted, and its wall lies outside `whole`, so
  nothing reads it. The hazard is still (d)'s own, and the admission only
  widens it. I could not build such an `O` from a cylinder's real chart
  curves (they are monotone in `u`, and `sheets` refuses whole-turn
  returns). (d) needs one line on this.
- **NOTE-1.** Some prose admits fewer vertices than the curve reading does.
  `present_corner` step 1 says "no end of a wall is but `F`", and
  `far_end`'s doc says "the one vertex but `v`". The curve reading also
  admits `E`'s ends.
- **NOTE-2.** The plane corner now also admits a third wall with no end in
  reach. That is sound, but only its negatives are pinned.

## Style

Exercised Q1–Q7. Q8 in part: `injective.rs` is 30,890 lines, and I read
about 4200–4330, 5640–5680 and 6420–8960. The prose sweep
(`verbatim|re-derived|ported from|mirror of|by hand|same … as|must
match|twin`) over the PR's added lines was clean. That says nothing about
undisclosed copies.

- `injective.rs:7597-7616` (`above`), beside `:7475-7484` (`off`) and
  `wall_within` at `:4205`. The plane corner's new check is
  `wall_within(h', span, [false; 2], (x, y), (x, (0.0, y.1)))` written out
  by hand (`inside` with `r0 = 0 > c0` reduces to `v.lo > 0`). That is a
  third spelling of "the wall strictly on the face side in `R`". The PR
  body's "as the chart corner does" is the reconciling prose (Q1).
  **likely**
- `:8303-8313` against `:8375-8412`. Admitting `F` is decided early
  (`!conic && !run && straight`); the path taken is decided later
  (`run || leaves != Face`). They agree only because the re-clear passes
  `None`, so two places in one function must stay in step. A type could
  carry "decided onto the face side" instead (Q7). **likely**
- `:8316`. `clear`'s parameter `far` shadows the outer `far`. **unsure**
- `:6539-6552`, `:7917-7920` and `:5483-5485`. Vertex-admission prose is
  stated once for three readings whose lists differ (the curve admits `E`'s
  ends). This is a class: sweep every "admits only" sentence in the corner
  readings (Q5). **likely**
- `:7515`: "The line's own far end needs no span check: it is out of
  reach." When `E`'s far end is `F` (a two-edge loop) it can be in reach.
  It is then outside `R` (or refused in `R` by `leaves_line`), so the true
  premise is "out of `R`". The doc rotted; the code is right (Q4).
  **unsure**
- The PR body's "M6, M7 and M9 are defence, and that is a finding" has no
  `work/` row: disclosed, not scheduled (Q6; MINOR-1). **sure**
- `:19736-19748`, the plane row's "a wall on the line's continuation". It
  is built with `F` dangling (no wall from it). It can go red (M4, U1), but
  only on a boundary that is open at `F` (Q3). **unsure**
- `corner_beside` (`:7947`) reads both `near` and `piece.local`;
  `present_plane_corner` (`:7578`) reads only the reach ball's `Local`, on
  the strength of "`R` holds the cell". The asymmetry predates this PR
  (`reach_holds_only`) (Q1). **unsure**
