# Probe of R (regions everywhere), on planes, over main's joined fold
**R fails by the rule you fixed: shape 5 has silent missing dividers. It passes shapes 1 to 4 whole, where `Obstacles` fails 1 to 3.**
The failure is in one half of R only: which piece *borders* a fragment. The other half, which fragments *touch*, gave no wrong table in shapes 1 to 4, and I saw no wrong link in 5.
No plane shape that `Obstacles` names is refused by R (what would have moved me), except where main's naming refuses the union too.
## Tables (every member order; "obs" is `Obstacles`; numbers are orders per table; the right table is underlined by *r*)
| Shape | Orders | obs | R | R without the re-run |
|---|---|---|---|---|
| 1 far half | 24 | 24*r* | 24*r* | same |
| 1 beside | 6 | 4*r* / 2 | 6*r* | same |
| 1 near half | 24 | 16*r* / 8 | 24*r* | same |
| 2 near, 5 members | 120 | 81*r* / 39 | 120*r* | same |
| 2 far, 5 members | 120 | 119*r* / 1 | 120*r* | same |
| 3 counterexample | 120 | 40*r* / 80 | 120*r* | same |
| 4 three at a point, exact; δ = ±0.3ε, ±30ε, ±1000ε | 24 each | 24*r* | 24*r* | same |
| 4 the same, turned 0.3 rad, without -30ε | 24 each | 24*r* | 24*r* | same |
| 5 steep wall (90°), tops 0.3ε apart | 2 × 120 | 40*r* / 80 | 120*r* | same |
| 5 wall at 3° | 2 × 120 | 40*r* / 80 | 70*r*, **50 refuse** | same |
| 5 wall at 1° | 2 × 120 | 40*r* / 80 | 70*r*, **20 refuse, 30 silent wrong** | same |
| 5 wall at 0.3° | 2 × 120 | 40*r* / 80 | 70*r*, **50 silent wrong** | same |

- **Shape 4.** The tables say what is true: `b2` is cited for δ ≥ 0 and at -0.3ε (one place), and not at -30ε or -1000ε (apart).
  At ±3ε the kernel's fold refuses in all 24 orders, so neither reader is reached. Turned at -30ε, naming refuses in band in all 24
  orders *before* faces are read, so that cell of the table is unmeasured for both readers.
- **Shape 5** was run with `c` meeting `a` at `x = 1`, and with `c` overlapping it from 0.9. The counts are alike.
## Shape 5: what goes wrong
- **When:** in exactly the orders where two rims at different heights are joined before `m` arrives (`a` and `c`, or `c` and `d`): 50 of 120.
- **Why:** the join makes one straight edge from `a`'s rim (`z = 1`) to `c`'s (`z = 1 + 0.3ε`), and `m`'s shallow wall cuts *that* edge.
  At 0.3° the full shift is 57.3ε. The finished corner lies at `x = 0.5 + 14.3ε`, one quarter of it, which is where the joined edge is a quarter
  up (`x = 0.5` of 0 to 2). The other side gives three quarters. The fragment's edge is still at 0.5, so the door reads "apart".
  (Found from the printed coordinates in `diag/`; I did not switch the join off to confirm it.)
- **The re-run is not the repair.** With and without it, R's answer was the same in all 960 orders. It did run (6 or 7 pairs an order) and
  did move the records, but the cut corners come from the members' own edges, which the re-description leaves in place. So C2 point 3
  and B2 point 3 name a true gap and the wrong cause. No reading of the pairs can know the joined edge: only the fold has it.
- **What main does there:** its naming refuses the *whole union* in those same 50 orders: in band at 3°, and at 0.3° with "a side no pairwise
  judgement classified". So no order that is *named* today gets a wrong table from R (70 of 70 right, where `Obstacles` is wrong in all 70).
  That is luck, not a guard: another reader refuses. It is also a defect of its own, a union that refuses by order. I have not filed it.
## Existing `emit_union_borders` rows (37 rows, 1025 split faces read by both)
- **Planes: 12 differ, R right in all 12.** Near half: 8 orders, `Obstacles` omits the diamond. Beside: 2 orders, 2 faces each, `Obstacles`
  over-links. Both are the pinned known-wrong tables.
- **41 are curved walls** (4 rows), refused by R as asked, all named by `Obstacles`. Curved carriers must be read before any switch.
- With R's answer published, 31 rows pass and 6 fail: the 2 pinned wrong tables, and the 4 curved rows.
## What it means
- **R as designed is out**, and so is my C2 repair. A shallow wall with tops within ε is legal input, and the divider goes missing in silence.
- **Links by region hold**: shapes 1 to 4, and no fault seen in 5 (I did not print the links there). They fix B's counterexample, which not joining does not.
- **Borders should come from the fold's own cells**: each step's discard already records the edges it bordered, on the edge really cut. That is
  B's side of the argument, and `[intrinsic.absolute]`'s. **I now recommend links by region and borders by identity.** `unsure` whether
  B's mixture or this split is the better form; neither was built.
- Joining only at the end should also remove this shift, since `m` would cut `a`'s own rim. Predicted, not run.
## Limits of the probe
- Links use the kernel's `overlap_as` and `place`. Borders use my own `f64` distances at ε and 10ε, not a certified door.
- About 520 lines and 100 of test. Union only, all fixtures planar. Pair booleans, intersect, subtract, `split_corner`, line rows and `uncut` rows are not exercised by the shapes.
- "Right by hand": shapes 1 and 3 by the pinned rows and B's sets; 2, 4 and 5 by my own drawing. R's undecided rule never had to save a table.
- First shape-5 try, tops 0.8ε apart: naming refused in band before the faces in every sampled order, so I used 0.3ε. Those logs are deleted.
## Files (all in `/tmp/claude-0/s/830063305417/scratchpad/joined-probe/`)
`probe-r.patch` (uncommitted, still applied in the checkout); `old-unjoined.patch` (the reverted one); logs `s1.*`, `s2/` to `s5/`, `rows/`, `rows_use/`, `diag/`;
`tab.py`, `diff.py`, `cross.py` rebuild the tables; `shards.sh`, `rows.sh` rerun them.
