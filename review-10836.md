(review 10836) APPROVE-WITH-FIXES

Read at b387c2499 (the brief named fd80a1be0f; the two differ in two files
under `work/` alone). Nothing found gives a wrong bound. The fixes are one
false size, two rows and some text.

## MAJOR
None.

## MINOR
1. **The memo's bound in bytes is false for light charts** (sure).
   `offset_meters.rs`, `ARM_CELLS_HELD` ("about 110 MB") and the PR body
   ("at most 2^17 cells a thread, about 110 MB"). The weight counts cells and
   not keys, and a refused chart weighs 1 whatever its size. A 3x3 creased
   integral chart holds a key of 95 words for a weight of 1 (measured: 6000
   refused charts all held, where main held at most 4096 entries). So 2^17
   one-cell or refused charts are allowed, 32 times main's count of entries,
   each with its key beside the 824 bytes. A one-span bicubic's key is about
   1 KB, so by arithmetic such charts can hold more than twice the size
   stated. Reached only over very many distinct charts (boxes of parameters
   are such a source), so no blocker.
2. **Two planted faults survived the lane's rows** (sure), both on what the
   PR rests on: a chart weighed as one cell (nothing then bounds the memo in
   bytes), and `chart_key` without the weights. The second's code is older
   than this PR, but its key now serves `chart_arm` too.
   `a_held_chart_weighs_its_cells_and_is_keyed_by_its_weights`, pushed here,
   goes red on each.

## NOTE
3. **"No thrash where one body has more" is false of the memo by itself, and
   I saw no harm on a body** (sure of both measurements). Three rational
   charts of 200 spans (600 span cells against 512 held), read in turn 12
   times: 0 hits, 12 misses, 69 s; two such charts: 10 hits, 14 s. On main
   `ChartArmCells::spans` held 4096 charts and would have missed 3 times.
   But a circle lofted through 150 sections at degree 3 (about 590 span
   cells by my count of its knots), notched: main 432 s, here 292 s, one run
   each, on a loaded machine. Say the limit in the docs, or file it.
4. **The sibling memo keeps the old rule** (sure by reading).
   `span_cell_cells` holds up to 4096 entries of up to 64 cells, about
   216 MB a thread by the same arithmetic. The body calls a count of charts
   "no real bound"; the same holds there. Fix it or file it.
5. **The composite rule reads its remainder in the order that this PR found
   wider** (sure by reading; the gain is not measured on a body).
   `QuotientIntegrand::column_uu_composite` slices in `u` first with `u` a
   piece's box, on main and here. The body calls that rule "already right",
   which holds of its repeats and not of its width. On 24 drawn charts the
   integral of f over a box read `u` first was wider every time, by 0.002 %
   to 25 %. It is the rule for walls whose weight varies along the loft, the
   lily's among them. Worth a row.
6. **The decoration is not in the key** (sure), and the docs' "whole
   question" does not say so. `Com` and `Def` numbers with the same ends
   share one, as the open row in `work/pcert/limb-2s-round-memo-keys-...`
   says of its memos. I could not make it matter: integral and rational
   charts, all `Com`, all `Def` and four mixes of the two, gave the same
   bits in all of 19968 numbers each. A docs line is enough.
7. **The gate has not run.** On both heads "gate ok" is a success with every
   test, lint and tools job skipped, since the PRs are drafts. Mark ready and
   read the run before the merge.

## The claims
1. Holds, but for item 6. The cells read the chart and the cut: no
   tolerance, mode or thread-local. Knots and weights are points by
   `NurbsSurface::new`, so only control points can be boxes. Signed zeros
   key apart.
2. Not as stated: items 1, 3 and 4. The clearing is sound. nextest gives
   each test a process, so there it is one memo to a test; I found no caller
   of the arm on a worker pool (`mass_properties`' pool does not read it).
3. Holds by reading: nothing in `patch_bound` or `spline::derivative`
   decides or records. The `read-pins-testing` run is item U1.
4. Holds. The remainder's column equals the same nodes read one integrand
   at a time to the bit, polynomial and rational, over a point and over
   boxes 2e-9 to 0.08 wide (new row). Volume, pad, area and stop print the
   same on five bodies whole and notched, one of them also pocketed, to 17
   digits (pads to 7). Item 5 is the other place that is reordered; it is
   main's.
5. Holds on what I counted, in 10^9 instructions, main then here: cylinder
   notched 0.0983, 0.0982; polygon loft notched 9.98, 9.66; the polygon
   loft whole and measured 0.6239, 0.6241 (+0.03 %); the circle loft whole
   and measured 15.756, 15.758.
6. Hold, but for item 2.

## Planted faults
| Fault | Lane's rows | With mine |
|---|---|---|
| the key without the cut | red | |
| the key without the weights | **survives** | red |
| the weight not restarted at a clear | red | |
| a chart weighed as one cell | **survives** | red |
| every node of an exact piece at the middle `u` | red | |
| `N_u` without `S_u x S_uv` in the column | red | red |
| the slopes' `f` from `S_u` twice | red | red |

"Survives" is of `geom-brep`'s own `offset_meters`, `memo`, `trimmed` and
`dihedral` tests; I did not try the faults on `topo` or `sweep`.

## Style
Questions exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7.
- `memo.rs`, module docs (Q4, sure): "a memo holds at most `CAPACITY`
  entries" is still in bold as the **one capacity rule**, and a second rule
  follows it.
- `offset_meters.rs`, `ArmCells` and `refined` (Q2, likely): a rational
  chart is asked for as `Refined` and keyed as unrefined, which the enum's
  docs reconcile. A cut computed from the chart would leave nothing to
  reconcile.
- `memo.rs`, `read_weighed`'s `(most, weigh)` tuple (Q7, unsure): the limit
  is given at the call and not with the memo, so two callers of one memo
  could disagree.
- `trimmed.rs`, `flux_slopes` (Q5, sure): it answers `(f, (f_u, f_v))`, and
  its name says slopes. `PolyIntegrand::flux_and_slopes` only wraps it.
- `trimmed.rs`, `column_partials` (Q1, likely): it spells the first partial's
  cross products again beside `normal_partials`, as `column_uu_composite`
  already did.
- Rewrapped text left at odd widths: `chart_arm_cells`, `flux_slopes`,
  `flux_uu_of`, `slice_u` (sure).

## Not checked
- U1: the slow rows on spline walls, run on 10837's head, which contains
  this. `topo`: 135 rows picked by name, 133 pass. The two that fail,
  `review_cleave_nurbs_lane`'s M7-8 cube rows, are main's known red
  (`work/green/main-red-the-unminted-m7-8-cube-...`). Both are red on
  the merge base too. `sweep`'s are in the 10837 report.
- The table's figures for `row` and the lily: those bodies need the probe
  branch's own forms. Closed (periodic) walls and trims with inner loops had
  no body of mine. Interval, dual and Sym bodies end to end: read only.
