# Review B: lens-second-order (PR 8188, frozen head `774bcff4b`)

**Verdict: APPROVE-WITH-FIXES.** No MAJOR. One soundness guard the argument names is pinned by no row
(MINOR-1, shown by mutant). Probes and the mutant harness are on
`embedcorner/review-lens-second-order-b` (`TMP_MUT` takes a comma-separated list; probe rows are named `probe_*`).

## Claims

1. **Taylor at each end: HOLDS.** With `n` the parallel's `dv` (the axis) or the plane's in-plane normal to `E`,
   `H = n̂·(C − V)` is linear, so `H″ = n̂·C″` (the brief's formula with `g′ = g″ = 0`). `lens_bends` encloses it over
   the run's parameters, divides by `|C′|²` (so `C′ ∋ 0` fails the decision), decides it toward the face, and levers
   the sagitta at `tie.arm`. `lsign`, `llever` red their rows; the 0.99/1.01 sagitta rows straddle the escalation.
   I added a second-end near miss (first end clear, second 1% under): refused; `llever` and `loneend` red it.
2. **The middle: HOLDS.** `lens_runs` over `walked` (the hull of `R` and the cell). Probes: a run through the
   circle's widest point (where `H″` turns over) is refused; the middle a hair (1e-12) inside `R` is refused;
   the PR's middle-in-`R` row reds under `lmiddle`. A crossing outside `R` is outside the presentation's claim.
3. **Pitfall 2: HOLDS.** `lhull` (whole span) and my `lhullr` (hull of the pieces meeting `R`) both red
   the body row: the lens half refuses `Edge(6v1) Departure` again. Two ends 1e-12 apart: two disjoint runs,
   each from its own end, with no gap read through (probe).
4. **Pitfall 5: HOLDS (mirror, reverse, either normal).** Unit probes: mirrored (`n = −y`, and `n = +y` with `face = −1`) and
   reversed (leaving along `−x`) lenses part like the control. At body level the four poses include a mirror. A
   new probe moves the witness to 4 other tilt/azimuth shapes × 4 poses: half 1 is `Embedded` in all 16 and half 0 refuses
   typed (`Edge Departure`). Swapping which face is A was not exercised separately. The opposite-ways lens refuses (row).
5. **Near misses: HOLDS.** At the unit level only, as the PR discloses. No body negative exists: split halves are always valid.
6. **Guards and mutants: HOLDS for the table. One gap: MINOR-1.** Every table mutant reds its row alone: lens_reading_rows
   on the frozen head, and the body row for `nolens`, `lhull`, `ltoward`. All 45 pairs of the ten unit-level mutants
   red. No disclosed cover exists, and none is needed. Masking seen, harmless: under `lsign,ltoward` the `lsign` rows pass, and only
   `ltoward`'s rows red. New mutants: `lfirst` and `loverlap` red **nothing**. `lsecond` reds only the one-end rows.
7. **Composition: HOLDS.** `departure`, `first_order` and the exit are untouched. The exit keys on an empty
   `Facts::ties` list, and `lens_leaves` only reads ties, returning `Local` when there are none. So MINOR-1's disclosure stays true.
   Judgment (a), as a presentation, is sound: the claim is about the face's own region in `R` (a superset above
   the line, nothing below), which is what a presentation states; the carrier arm then parts the pair. No
   other reading changes on a cell that had one: the lens arm fires only where `corner_of` used to return `None`, and
   `lens_reading → None` (any non-cylinder, or `whole`) makes `present_corner` return `None`, so `curved_walls`
   falls back as before. `corner_read` passes `at = [v]`, so it never makes a lens corner.
8. **Nothing certifies that should not: HOLDS on what exists.** I re-tallied both census files on the measure branch:
   2841/97/233 → 2887/97/187. The only per-test multisets that differ are the four witnesses (+32, +4, +5, +5 E). No
   Crosses moves. The tour: base and head files identical, as stated. `a_hole_sharing_the_rim…` fails in the boolean
   (`TiedVertexUnread HigherOrder`) before the question: untouched, as claimed. The witness rows pass on the head.
9. **CI: HOLDS.** Run 47306686879, kernel: the only FAIL lines are `ruled_region_rows::a_cones_circle_legs…` (×3 ε).
   app, corrupt input and lint are green.

**Dispatch items.**
- (1) The three shapes: consistent with my probes. Half 0 refuses `Edge Departure` at every shape and pose,
  and the lens half certifies. I did not re-trace the two vertex keys at `P`: *likely*.
- (2) Judgment (a): see claim 7.
- (3) Judgment (b): sound, and stated truly. `W` is a line, so `|y|` along it is bounded by its ends: both within the band
  means all of it is. Below-line face points between `W` and the line within the band are exactly what goes unread.
  `F` is decided at `V` by the same `Margin::of` decision. One gap in the stated reach: `W`'s face side is not checked.
  It follows from the loop's order (`W` leaves `F` away from `E`), which is sound for a valid loop.
- (4) "Every guard reds a row on its own": true for the table, but the table omits two guards the argument names (MINOR-1/2).

## Findings

- **MINOR-1 (DEMONSTRATED by mutant): the run's extent is pinned by no row.** The argument reads `H″` "over the piece of
  `O` leaving `W` inside reach": the whole run (`lens_runs`, `params`, `injective.rs` ~10541). `lfirst` reads
  `H″` over the run's first piece only and reds no row, neither unit nor body. It is a soundness guard: probe
  `probe_a_run_whose_later_piece_turns_over_is_not_parted` (a run reaching past the circle's widest point, the
  middle out of `R`) is refused on the head and **parted under `lfirst`**. Pin a row of that shape. `lhull` cannot stand in:
  it widens the run rather than shrinking it.
- **MINOR-2 (by mutant): the runs-disjoint check (`runs > 1`) is pinned by no row** (`loverlap` reds nothing). It is likely a
  defence, since overlapping runs over a closed loop cannot both bend toward the face past the band (∫H″ ≈ 0). It is not
  disclosed as a defence.
- **NOTE: "both ends read" is pinned one way only.** `loneend` (drop the second end) reds a row. Dropping the first end
  (`lsecond`) reds only the one-end rows, by accident of `all` over nothing. No row has a bad first end and a good second.

## Style

Exercised: Q1, Q2, Q3, Q4, Q5, Q7. Q8 only partly: the lens region (~10300–10620), `corner_of`/`present_corner`/`curved_walls`
and `graph_read`'s lens branch. `injective.rs` is 40k lines and was not read end to end. Q6: no unscheduled deviation;
shapes 2 and 3 are filed P1.

- `injective.rs:10302` `HORN_PIECES` is named for 8142's dropped horn reading, and its only users are the lens's. The name
  points at a reading that no longer exists. *sure*
- `corner_of`'s doc (~7800): "A lens is read at one end like any corner, and its other end is refused by every reading"
  now sits beside a `Corner::lens` that reads both ends. The sentence is true only of the one-end-in-cell case, and reads
  as general. *likely*
- `chord_on`'s `place` (~9420) re-derives `present_plane_corner`'s affine frame. `lin` divides by `len²` (affine units)
  and `place` by `len` (metres): two spellings of one frame, a few lines apart. Its `one` re-spells `on_vertex`'s decision
  (`Margin::of` at `SELF_INTERSECTION_CORNER_VERTEX`) without speeds. It is one of several ad-hoc "decided zero" closures;
  look also at `is_zero`. *likely*
- `lens_reading`'s doc says "The one reading of a lens … Any other lens has no reading", but the plane lens is read too,
  as an ordinary corner through `chord_on`. "One reading" names one of the three spellings. *likely*
- `lens_leaves` (8 args, `allow(too_many_arguments)`) takes the face as `(n, face: ±1)`: two encodings of one direction.
  Its callers pass `[e.key; 2]`/`(n, sigma)`, `[e.key, wk]`/`(n, 1.0)` and `[o.key; 2]`/`(n, ±1)` with `e` and `o` swapped.
  The `lens_graph` call passes the read curve as `o`, so the role names flip between call sites. *unsure (taste)*
- `present_plane_corner` tries `chord_on` before `corner_reach` on every plane line corner. A `chord_on` hit whose
  `corner_beside` or `lens_leaves` fails returns `Local` by `?`, never reaching the old path. That path refused such
  corners anyway, so no verdict moves, but the PR's "no other corner's reading changes" now rests on that. *unsure*
- On a cylinder, a `Corner::lens` whose `present_line_corner` fails returns `Some(Err)` (`Reflex::Unread`). That
  short-circuits `curved_walls`' fallbacks (`vertex_corner`, `curves_corner`, `beside_curve`), which ran on these cells
  before. The refusal's shape can change (a `beside_curve` `Structural` could become `Local`). No census move shows it. *unsure*
- `lens_runs` cuts the chart curve `h` at the carrier's span, and `lens_bends` reads the carrier's `C″` at those
  parameters. That assumes the pcurve shares the edge's parameter, which is checked only at the two ends (`on_vertex`). It is the
  project's convention elsewhere too, but nothing here enforces it. *unsure*
- `lens_runs` uses a fixed 64 pieces with no refinement, so a lens whose runs need finer pieces refuses at every depth.
  This is completeness only, and no witness needs it. *unsure*
- Q3: the negative side of every guard is reachable only through `lens_reading_rows`' hand-built fixtures, as disclosed under
  8142's P2 class row. MINOR-1/2 show that the fixtures' coverage was chosen guard by guard from the table, not from the
  argument's sentences. *likely*

## Appendix: the fix delta, `a72eb41e1..92e9a84a5` (frozen head `92e9a84a5`)

**Verdict: LAND.** Nothing owed. I did not have the 10:20Z fix list, so I read the delta against both reviews' findings.

1. **Every guard reds its unit row alone: HOLDS.** I ran the mutant harness (`embedcorner/lens-second-order-mutants`, which is 5d381ce3
   plus the mutants and nothing else in `injective.rs`). All 15 lens rows pass bare. Each of the 17 unit mutants reds the row the
   table names: `lcellarm`, `lvertex`, `lfirst`, `loverlap`, `lorder`, `lsecond` and `lfall` included. `nolens` reds no unit
   row and reds the body row, as tabled.
2. **The table's pairings: HOLDS, row by row.**
   - `llever` reds the threshold row and `a_lens_is_levered_at_its_ties_arm`, and is credited with the threshold only.
   - `lcellarm` (`Lever::session_box`) reds only `a_lens_is_levered_at_its_ties_arm`, and passes the body row.
   - Under `lorder`, `nolens`, `lhull` and `ltoward` the body row goes red. It passes under `lfall`, `lfirst`, `lcellarm` and `lvertex`.
     That matches "the body row reds only under the completeness mutants".
   - Extra reds the table does not list, all harmless:
     - `lhull` and `ltoward` also red the `plane_lens` control.
     - `lsecond` also reds the one-end rows, because `all` runs over nothing.
3. **The fallthrough: HOLDS. It is sound, and no later reading certifies what the lens reading refused.**
   - `lens_or_on` drops only an `Err` from a `Corner::lens`. `curved_walls` then runs `vertex_corner`, `curves_corner` and
     `beside_curve` on exactly the cells where `corner_of` returned `None` before this PR. So those cells get the readings
     they had on main before 8188, each sound by its own region argument.
   - On the plane, a `chord_on` hit that `lens_leaves` does not decide now goes to `corner_reach`, as before the PR.
   - Any later reading's certificate is therefore one main already gave. A near miss the lens reading refuses (a sagitta
     1% under the escalation, the first end or the second) is not certified by any reading that main did not already
     certify it by. Main walked these cells to the depth floor.
   - `vertex_corner` needs a vertex shared alone, so it cannot read a cell holding both coincident vertex keys.
   - `lfall` reds its row. `lorder,lfall` and `nolens,lfall` red the body row.
   - Not exercised: a body whose lens refusal falls through to a certificate. None exists in the witnesses.
4. **The chord concession's two sides: HOLDS.**
   - Where `W` dips below the line within the band, the face points between them go unread, as before.
   - Where `W` lies above the line, the sliver between `y = 0` and `W` is below `W`, so it is not face. It sits in the
     presented `y ≥ 0` rectangle, so the presentation is a superset of the face, which can cost a certificate but never
     gives a wrong one.
   - The zero side is checked on the line `y = 0` (`side_on`), not on `W`'s points, so the sliver adds no false zero.
5. **CI run 47319139963 on `92e9a84a5`: HOLDS.** Kernel's only FAIL rows are `a_cones_circle_legs_read_no_chart_frame_at_the_escalation`.
   app, corrupt input and lint are green.
6. **Pairs and the exit: HOLDS.**
   - All 136 pairs of the 17 unit mutants red at least one unit row.
   - `departure`, `first_order` and the composed exit are untouched by the delta, which changes no `Facts::ties` reader
     but `lens_leaves`. The fallthrough changes only which presentation a cell gets. Nothing makes an empty tie list, so
     the exit stays unreachable from tier 3 and its disclosure stays true.
   - Re-run of my 16-shape body probe on the fix head (4 tilt/azimuth shapes × 4 poses): the lens half is `Embedded` in all
     16, half 0 refuses typed, no `Crosses`.

**My findings, closed.**
- MINOR-1: `lfirst` now reds the adopted row.
- MINOR-2: `loverlap` reds `a_lens_curve_wholly_in_r_gives_no_runs`.
- NOTE: `lsecond` reds the new mirror row.
- Style:
  - `HORN_PIECES` is now `PIECES`, with its shared-count note.
  - The `corner_of` and `lens_reading` docs are corrected.
  - `LensVertex` replaces the two parallel arrays, the role swap at `lens_graph` is named, and `too_many_arguments` is gone.
- Open, not owed:
  - `chord_on`'s `place` and `one` still re-derive the affine frame and the vertex decision. *likely; style only*
