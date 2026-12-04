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
