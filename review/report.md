# Review of PR 11952's rework at 00513850f9

## Verdict: NOT-MERGEABLE-AS-IS

One MAJOR, five MINOR, five NOTE. Inside a carrier's domain the new argument is right: I derived it, and
found no lost foot and no other foot in any population of mine. On ellipses the saving is real (18.2 s to
0.83 s on a leaf). What stops it is cost: inside a symbolic session, where the boxes are
driven, each foot on a spline now forms the second derivative of **the whole net**, and nothing is held. On a
64-span cubic that makes `settle_foot` 5 to 62 times slower than main's.

`file:line` is at the frozen head; `one_foot.rs` and `rows.rs` are `crates/geom/src/curves/one_foot.rs` and
`.../one_foot/rows.rs`. Outputs are in `review/outputs.txt`; the probes are `one_foot/d8_probe.rs`.

## MAJOR

**M1. At `Sym`, a foot on a spline costs the whole net, once for each width asked.** `one_foot.rs:646`
(`rates_hi` in `slope_bounds`), `places.rs:292`, `carrier_speed.rs` `accel_hi_over`. DEMONSTRATED
(`d8_sym_long`, `d8_sym_long_doors`).

`NurbsCurve3::accel_upper_bound_over` reads a table of every span (`accel_spans`, `nurbs.rs`). It is held by
`session_memo`, which holds nothing inside a symbolic session. A closed spline's `accel_upper_bound` is the
same. Main's search read neither. `one_root` asks it at each width on the way up, and both times that a
bracket is looked for, so at least twice a foot.

Four feet on a polynomial cubic, `q` on the curve with its `x` moving by `w`, ε 1e-6, **optimised** build:

| spans | `w` | `settle_foot`, main | now | `on_carrier`, main | now |
|---|---|---|---|---|---|
| 4 | 0 | 41 ms | 119 ms | 39 ms | 100 ms |
| 4 | 1e-6 | 317 ms | 134 ms | 683 ms | 300 ms |
| 16 | 0 | 41 ms | 631 ms | 45 ms | 621 ms |
| 16 | 1e-3 | 383 ms | 513 ms | 0.90 s | 2.9 s |
| 64 | 0 | 41 ms | 2,560 ms | 44 ms | 2,499 ms |
| 64 | 1e-9 | 178 ms | 2,018 ms | 186 ms | 1,938 ms |
| 64 | 1e-3 | 533 ms | 2,510 ms | 1.8 s | 14.5 s |

- One search of degree 5 over 64 spans: 24 ms to 1,523 ms. A closed spline of 11 knots: 8 ms to 455 ms.
- It is linear in the net and has no cap. `nurbs.rs:227` says "a long net has hundreds of spans".
- Short nets over wide boxes gain, since main's tries are then dear. Long ones lose at every box I ran.
- Outside a session it is paid once a curve: the first foot goes from 0.84 to 19 ms at 64 spans and from
  0.59 to 93 ms at 400, at `Interval` and at `DualInterval` alike, and later feet cost no more than main's.
- **No row and no number of the PR can see it.** Every count is of the carrier's jet (`rows.rs:577`), and
  `rates_hi` is not counted. The filed row prices splines in reads too ("218,281 carrier reads for 244,742").
- I timed the public doors, and not a document whose leaf reads a long spline.

## MINOR

**m1. Past a clamped spline's end the slope's bound is no bound, and the search again gives another foot, or
refuses one.** `one_foot.rs:607-609` ("at every member"), `:646`. DEMONSTRATED (`d8_cluster`,
`d8_truth_beyond`). A search held to nothing can reach past the domain, where the curve is its end span
extended. `nurbs.rs` says so itself: "Past an end no bound holds". `rates_hi` is asked over `t ± half`
all the same and answers the span's own bound, finite.
- In 80,000 draws `one_root` held 16,992 times, and the slope changed sign in the bracket in 51.
- 120,000 unheld calls of `proved` on short domains: 3 another foot, 4 refused, 11 found where main found none.
- One, `#5955`: domain [0, 1.573e-4], `t` = 1.0737e-4 **inside it**. Main's foot is at −6.0173e-4 (reach
  7e-12) and the new one at −8.0508e-3 (reach 1.5e-5), both outside the domain.
- Another, `#12886`: domain [0, 3.334e-4], `t` = 1.09e-3. Main's foot is **in the domain**, at 2.8939e-4, and
  the new answer is `Farthest`.
- Why not MAJOR: through `settle_foot` held to nothing, from seeds in the domain, 12,000 draws have no
  difference. `Curve3::foot` and the certificate's foot hold a spline to its domain. `offset_derive`,
  `pair_section` (a closed component) and the public doors can pass no hold. Whether a clamped spline reaches the
  first two so, I did not settle.

**m2. "Up to four times as wide, 6 times in 262,000" is not the limit, and a yes can become an undecided.**
`one_foot.rs:568-577`. DEMONSTRATED (`d8_hunt`). Over 480,000 whole searches on circles and ellipses, 38
brackets are wider: mostly 2 to 4 times, and also 8, 16 and **64**. A closed spline gave 8. Nothing bounds
it: where the first width fails and a wider one is proved, no narrower one is asked at all, and the walk
down stops at its first gap.
- `on_carrier` reads it. An ellipse of semi-axes 1.966 and 0.814 about x = 28.0, the point on it, reach 3.5e-15
  for main and 1.4e-14 now: at a band of 8.4e-15 main says `On` and the new search escalates
  (`CarrierRead::Gap`), at `foot(..).on_carrier`, `foot_within(..).on_carrier` and `on_carrier`.
- Those bands are under the least ε that a run admits (1.37e-12). At six admitted bands from there to 1e-9, 1,140,000
  points of ellipses within the session's box lose no `On`. So I know of no run that it turns.
- No caller turned an undecided into a yes or a no.

**m3. No row holds that a corner inside the bracket voids the bound.** `rows.rs:854`. DEMONSTRATED. Mutant 9
reads the infinite `|C″|` at a crease as a finite one. All 18 rows of `one_foot` are green, and it loses a
foot: a quadratic of 2 spans, `t` = 0.02624, held to its domain, main's foot at 0.022812 with reach 9e-14,
the mutant `Farthest`. The crease case is where R1's m1 came from.

**m4. The audit's row F55 now describes another code.** `docs/predicate-dimension-audit.md:2846` on.
BY-INSPECTION. It says that `proved`'s `falls` is "the one proof taken outside a detached frame", which is no
longer so, and that "on every refusal path the route supersedes its own attempts' records first". The farthest
path now splices its record live (`one_foot.rs:588`). R2's n5 and its Style named this row.

**m5. The body's account of cost is of reads alone.** BY-INSPECTION, with M1. It gives reads and tries as the saving,
lists a far spline under "Not cured" as if it cost what main's did, and says nowhere that a bound over the whole
net is new work.

## NOTE

- **n1.** Mutants 14 (`one_root` asked of a quarter of the width) and 15 (the fall's middle in place of its
  enclosure) are green on every row. Neither lost a foot in 67,200 searches each. But the bound's claim is for
  every member of a box, and `the_slope_bounds_hold_across_the_bracket` gives it only points. DEMONSTRATED.
- **n2.** `slope_bounds` takes `half` as the bracket's half, and `t ± half` is rounded. Just below a power of two
  the first widths can be wider than `half` by a large part of it. It is some units in the last place, and I
  found no harm. BY-INSPECTION.
- **n3.** At a knot where `C″` jumps and that is exactly the bracket's upper end, the bound leaves out the span
  above, which is the one read there. The slope's sign can differ at that one place. `C′` does not jump,
  so the root count stands. At a crease there, `C′` jumps, and I worked through the signs: no narrower proved
  bracket holds another foot. One case of 42,000, DEMONSTRATED; the rest BY-INSPECTION.
- **n4.** At `Sym` the bounds mint nodes, so the names of later unknowns move. What `settle_foot` records was
  the same in all 696 draws.
- **n5.** CI has run no test on this head: the PR is a draft, and its test jobs read `skipped`. The body says so.

## The points asked about

1. **The argument: held inside the domain, broken past a spline's end (m1).**
   - With `g = C′·(q − C)`, the fall is `f = |C′|² − C″·(q − C)` and `f′ = 3C′·C″ − C‴·(q − C)`. So
     `|f(s) − f(t)| ≤ half·(3va + jg)` with `g ≤ |q − C(t)| + v·half`. And `f ≥ |C′|² − ag` with
     `|C′| ≥ |C′(t)| − a·half`, which needs `C′` continuous. All three bounds are right, and the signs.
   - A conic's `C‴` is `−C′`, so its speed bounds it. A line's is zero.
   - Each is an enclosure's far end over the whole box, so "one root" is of every member.
   - Run: at the widest width where `one_root` holds, 169,088 of 336,000 draws of all kinds, boxed curves and
     boxed points included, no sampled member's slope changes sign.
   - A crease in the bracket gives infinity, which falls to the slow way; so do a spiric's and a spline's `C‴`.
     A missing number is poison there, by reading.
   - Least and farthest feet stay apart: one sign of slope gives one kind of root, and the narrower bracket holds
     the same.
2. **Never another foot, never a new refusal: held but for m1 and m2.** 280,000 calls of `proved` at
   `Interval` in the domain (circles, ellipses, thin ones, spirics, closed splines, splines of degree 2 to 5 with
   corners, weights from 0.01 to 100, parameters to 1e6, sizes from 1e-6 to 1e6, boxes from 0 to 0.3 of the
   size, about centres of curvature, at knots, held and not): none lost, none another, no kind changed, 4 wider. At
   `Sym<Interval>`, 696 draws on all kinds but spirics: all the same.
   The doors: 61,200 cases at `Interval`, each through five doors, and a share of them at `DualInterval`: none differ.
3. **The wider bracket: broken as stated** (m2).
4. **Cost: reads held, time broken** (M1). In the 280,000 no search took more than 4 reads of the carrier more than
   main's. But the two took the same time in all (141 s and 144 s, optimised) for 25.4 and 15.3 million reads. Two of the body's kind of sketch, one leaf over ±1e-3, unoptimised, mine with slanted walls:

   | sketch | main's search | now |
   |---|---|---|
   | half ellipse, floor moves | 6.5 s | 0.34 s |
   | the same, its height moves | 7.0 s | 0.24 s |
   | a spike under an elliptic roof | 18.2 s | 0.83 s |

   All certified in one leaf, both ways. The body's figures are of this size.
5. **The record: held.** `settle_foot`, `seek_foot`, `foot`, `foot_within` and `on_carrier` have the same verdicts and
   as many escalations wherever the answer is the same. It parts only with the answer, in m2. I ran no
   guided replay of a document. F55 is stale (m4).
6. **The rows can go red: mostly.** Of 16 mutants, 13 are red: the change's sign turned, the third derivative
   dropped, `one_root` always true, a held end taken unasked, the slowest speed, the offset's growth, the 3,
   a spline's `C‴` read as zero, the rise's sign, no walk down, no second pass, half the rates' run, the sign of `ag`.
   Green: 9 (m3), 14 and 15 (n1).
7. **The findings of the reports.** Answered: R1 M1, M2, m1, m2, m3, n2, n3; R2 M1, m1, m2, m3, n4, n5's
   code. Answered by being filed: the decided held end. **Not answered, and not named in the body**: F55's text
   (R2 n5, m4 here) and the widths spelled three times (both reports' Style).
   The body's account is true but for m2's "up to four times" and m5.

## Style

Exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7; Q8 over `one_foot.rs` and its rows. The first two matter most.

- **A bound is asked of a carrier where it has none, and the callee says so** (`one_foot.rs:646`,
  `places.rs:287`; Q5, sure). `rates_hi`'s doc promises "infinite or NaN where there is none". Past an end there is
  none, and it answers a number. I would look at the other readers of the `_over` bounds too.
- **The measure is not of what the change adds** (`rows.rs:577`; Q3, Q6, sure). `proved_over` counts `jet` and
  copies `rates_hi` through uncounted, so "found at once" holds however dear a width's question is.
- **The doubling widths are still written three times** (`one_foot.rs:660`, `:840`, `:884`; Q1, sure). Both reports
  said so. `half_width` is the home and the two loops of `posed` do not use it.
- **The module header says more than holds** (`one_foot.rs:20`; Q4, sure). "No foot is refused before every width
  is tried" leaves out the held end, which `BRACKET_TRIES` and the code both except. The next lines are not wrapped
  as the rest is.
- **The reason for skipping is told in five places** (Q2, likely): the header, `BRACKET_TRIES`, `bracket_about`,
  `one_root`, `first_widening`. The comment on `bracket_about` packs both ways into one sentence of 50 words.
- **`bracket_about` is a loop with two exits, a chained rest and a nested walk** (`:561-584`; Q7, likely). Which
  widths have been asked lives in `first` and `next` and has to be worked out to see that none is asked twice.
- **Three bounds in an array told apart by place** (`:634`; Q7, unsure). `[v, a, j]` and the three answers are
  positional at every reader, the rows included.
- **A row's limit is its fixture's** (`rows.rs:738`; Q3, likely). Its doc says "no more than four times as wide"
  as if it were a property. The search has no such bound (m2).

## What I ran, and did not

- All of the above, with main's `proved` (f4e1aa9ab2) copied beside the new one (`d8_old.rs`) in one build.
- `geom`'s library tests on this head with the probes in: 587 pass.
- The tracker's lint passes.
- **Cut short**: the hunt for wider brackets stopped after circles and ellipses. The larger doors run stopped
  before the splines; a smaller one reached plane splines, and no space splines. The symbolic run of 600 draws
  has no space splines; an earlier one of 96 has.
- **Not run**: `geom-brep`, `profile`, `sweep`, `topo` and `editor-core` suites, slow rows, clippy and the gates, a
  guided replay, spirics at `Sym`, a document with a long spline over a box. I did not re-run the two reviewers'
  populations, nor the body's 7,388 brackets.

The source on this branch carries probes and mutant switches (`D8_M`, `D8_OLD`). It is not for merge.
