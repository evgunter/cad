# Delta review 2: PR 8062's second fix (`a4e399dbdb` → `4634454e27`)

**Verdict: APPROVE-WITH-FIXES.** MAJOR-1 is fixed in the plane corner and
pinned. `far_end` refuses off the edge, and the empty-`uses` refusal moves no
production reading. The only fix wanted is a record: the claim "W1 reds 4
rows" does not reproduce (MINOR-A).

The main merge `dfd0ff743` carries no branch edits: its branch-side
`injective.rs` diff equals `a4e`'s, line for line. The delta reviewed is
therefore `3023c3217` and `4634454e2`.

**What I ran** (debug, on this branch merged with `4634454e27`):

- `cargo test -p topo --lib injective::`: 324 green, which is the PR's 321
  plus my 3 probes. Two probes were flipped to assert the new refusals, and
  each comment records the old `Of`.
- Mutants T1, T2 and W1 over `injective::`.
- W1 over the whole `topo --lib`.
- CI run 47096768714, its jobs and kernel log, read through `gh api`.

## Items

1. **Strictness — HOLDS for the plane corner. The line corner keeps the
   relaxation, filed and not fixed.**
   - The plane corner's `above` (`injective.rs:8269-8281`) is the pre-fix
     `wall_told(in_frame(h), span, [false; 2], (x, y), v.0 > 0)`. It reads
     all of `R` and is strict whatever `y.0` is.
   - The plane row now asserts my probe case (cell at `v = (0, 0.06)`):
     `Local`.
   - Two mutants on `wall_told`'s test both red the plane row, on "a wall on
     the line's continuation": T1 (`v.0 > -5e-324`, one ulp) and T2
     (`v.0 >= 0.0`).
   - The coordinate-line corner still passes `wall_within`.
     `probe_ruling_corner_reads_…` still reads `Of` where the cell stops at
     the ruling.
   - That case is filed P1
     (`a-wall-crossing-a-line-at-a-cell-side-the-line-bounds-is-read-by-wall-within`)
     and named at `wall_within` (`:4387-4389`). It predates this PR, as the
     first delta review said.
   - So "strict wherever the cell lies" is true of the plane corner only.
2. **`wall_paths` refusing an empty `uses` — HOLDS: no other reading moves.**
   - The callers are `beside_line` (`:4317`), `walls_read` (`:8625`) and
     `graph_beside` (`:9477`). Each one treats `None` as a refusal.
   - Production rims are built in `clearance.rs:4373-4399`. There `uses`
     maps the face's half-edges grouped by edge, so each group is non-empty.
     `posed_boundary` (`:3692`) maps the uses one to one.
   - The only `Rim`s with no use are test fixtures.
   - Under W1 (guard removed), `injective::` reds only my
     `probe_a_wall_with_no_use_…`. MINOR-A covers the "4 rows" claim.
3. **`far_end`'s `None` — HOLDS: it refuses.**
   - It is now `End::of(o, v)?.pick((ends[1], ends[0]))`. Start gives
     `ends[1]`, Finish gives `ends[0]`, and a closed edge gives `v`.
   - Both line corners call `.ok_or(Unpresented::Local)?`.
   - In `graph_read`, `None` leaves `far` as `None`, so no far end is
     admitted. That is the conservative arm.
4. **Nothing else weakens — HOLDS.**
   - The line corner's `walls_read` with `wall_within(h, span, periodic,
     whole, r)` is the old `off`.
   - `walls_read` lost the `frame` closure, which closes my Style item on
     it.
   - The widened row's wall now has a real harmonic use, and its doc no
     longer claims a vacuous read.
   - NOTE-1 (a non-harmonic wall read through `in_frame`'s frame) is named in
     the PR body.
   - CI 47096768714 is on `4634454e27…`. `test (kernel)` has 1 of 8017
     failing, `a_cones_circle_legs_read_no_chart_frame_at_the_escalation`,
     at default, 1e-6 and 1e-12 (tracked under `work/green/`). App, lint,
     corrupt input and the meter are green.

## Findings

- **MINOR-A (DEMONSTRATED).** "W1 reds 4 rows" does not reproduce.
  - Over `injective::`, W1 reds none of the PR's rows. Once the widened
    row's wall has a use, no row has a wall without one.
  - Over the whole `topo --lib`, W1 adds only my probe. The other 4 reds
    (`every_offered_tolerance_passes_just_below_it`,
    `no_source_file_folds_the_bit_by_hand`,
    `no_file_outside_the_mint_pins_a_chart_branch`, and
    `the_square_wall_arm_agrees_with_the_traced_section`, which passed on
    rerun) have nothing to do with W1. The first three also fail locally
    without the mutant, and CI has them green.
  - So the guard is pinned by no PR row. The record should say so, or adopt
    my probe as the row.
- **NOTE-A.** The P1 row stands. The coordinate-line corner reads a wall
  across its continuation where the cell stops at the line. The same holds
  for any `wall_within` caller whose `r` side equals a cell side;
  `beside_line` is worth a sweep under that row.
