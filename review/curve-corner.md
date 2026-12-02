# Review A — PR 8028, curve-corner (frozen head `8fd9ded998`)

**Verdict: APPROVE-WITH-FIXES.** The head is sound against everything I
could construct. But the check that makes it sound against a next edge
that leaves the vertex the wrong way and then turns back is covered by no
row. Drop that check and the PR's suite stays green, while a brute-force
probe finds 20 unsound presentations (MAJOR-1). The fix is a row, not a
code change.

## What I executed

Probes and mutants are on this branch (`crates/topo/src/injective.rs`,
the `review_*` items; never merge). Each mutant is switched by an env var
(`CC_MUT=<name>`) on one release build of `cargo test -p topo --lib`.

- **Soundness probe** (`review_probe_sweep`). The face is bounded by the
  upper unit circle E (`V1=(1,0)`), a random conic arc O from `V1`, and a
  closing segment. O is a circle or an ellipse, of either sense, any
  axis, sweep 0.3 to 2π−0.05; non-simple loops are dropped. Cells are
  random around `V1` (0.01–0.5), with either edge shared.
- For every run presentation, I sample 120×120 points of the presented
  `R`. Each point's winding number is compared with the side named at
  the run's point in its column.
- I validated the probe on the `APART` mutant: it flags `comes_back`'s
  cell, with 115 points on the wrong side.
- **Targeted probe** (`review_probe_targeted`, 894 cases):
  - the bulb's small circle (r 0.1, 0.2, 0.35) turning exactly on a
    column end, and ±1e-15, ±1e-12 and ±1e-6 off it, with its return
    through the columns at a column end;
  - ellipses 1e-3 to 0.08 rad short of closing.
- **CI**: job list and the `lint` and `test (kernel)` logs of run
  46907032345.

## Claims

1. **Sound — HOLDS (by execution, within the family).** At the head, 4
   seeds gave 484 run presentations, 0 unsound. In the targeted probe
   every case was refused (`Local`) or was an invalid loop; 0 unsound. By
   inspection:
   - `meets_range` is closed, so every point of O in the columns lies in
     some run;
   - the vertex run is strictly monotone piece by piece;
   - the points past `out` lie beyond `a1`;
   - the other runs are held `apart` from the final `R`.

   On rounding, see NOTE-1.
2. **`lies_back` / `away_product` — HOLDS.**
   - `continues` is unchanged: the same destructure, the same `away`,
     the same `(p·−1).lo()>0`.
   - `lies_back` is `one_conic` plus a positive product: the same conic,
     leaving the same way.
   - Mutant `LIESBACK` goes red on `an_arc_of_one_circle…`, but only on
     typing (`Local` against `Structural`); see S6.
3. **Scope guards — HOLDS.**
   - `PER_READ` (the `reading` gate dropped) goes red as `Local`.
   - `PER_BOTH` (also dropped in `curve_onward`) goes red as
     `Of((-0.1,1),(0.4,0.652))`.
   - `graph_run`'s closed check cannot be reached: `corner_of` returns
     `None` for a closed edge, and every `RunOn` comes from a `Corner`.
     `CLOSED` survives.
4. **Acceptance and mutants — partly FALSIFIED.**
   - `APART` goes red on `comes_back`, with `R=(0.66,1.04)×(−0.18,0.1)`
     presented. The positive and periodic rows stay green. Reproduced.
   - All 260 `injective::` rows pass at the head.
   - **`MONO`** (the monotone loop skipped) **survives**: every `topo`
     lib row stays green. Under it the probe finds **20 of 111 runs
     unsound**. Example: O a circle centred `(0.7255,−0.2626)`, r 0.380,
     ccw, sweep 3.077, in the cell `(0.9932,1.0094)×(−0.1121,0.1769)`. It
     is presented `XLo` on `R=(0.359,1.009)×…`, and `(0.4538,0.0023)`, a
     face point, is named not-face. O leaves `V1` against the run, turns
     at `v≈0.117` inside the columns, then passes the far end.
     **MAJOR-1.**
   - `MONO_REST` (piece 0 only) survives and is sound in the probe: over
     less than a turn, a conic's column coordinate cannot run on, back,
     then on again past `a1`. So piece 0 is the load-bearing part.
   - **`PAST`** (the far-end test dropped), **`REACH`** (the reach cut to
     its first eighth) and **`STRUCT`** (the piece-0 `Structural` typed
     `Local`) all survive. `PAST` and `REACH` are sound in the probe.
     MINOR-1.
5. **Nothing certifies that should not — HOLDS for what I could run;
   UNSURE on the measurements.**
   - The probe found no unsound run at the head.
   - CI's kernel suite, its negatives among it, is green at the head.
   - I did not re-run the census door or the tour, and they predate the
     base merge (NOTE-2).
6. **The barrel's `Interval` exit belongs to the other row — HOLDS (by
   inspection).**
   - The exit pair is cylinder × cylinder. A cylinder's chart has a
     periodic axis, so neither the new `reading` arm nor `curve_onward`
     applies.
   - `graph_run`'s new check cannot be reached.
   - Before the change, the door stopped first at plane × torus, which
     hid the walls' exit rather than caused it.
   - Not executed: the walls' pair asked alone on the base.
7. **Rows — HOLDS.**
   - The new row asks 4 poses, on and off the grid, at both scalars.
   - At `Interval` it pins the named exits (the walls, or
     `Budget(Depth)` off the grid) and asks the 8 caps alone.
   - The row is in the slow-set expression (`.config/nextest.toml:876`),
     and CI selected it.
   - It took 118.7 s there, not 84 s (NOTE-3).
8. **CI — HOLDS.** Run 46907032345 is on head sha `8fd9ded998…`.
   - Green: `test (kernel)`, `test (app)`, `corrupt input`.
   - Red: `lint`, from `bit-identity-consumer.sh` alone, with hits only
     in `geom-brep/src/extent.rs:2745,2746,2795` and
     `geom/src/cover/tests.rs:2715`.
   - Mesh-budget is still running; it does not gate.

## Findings

- **MAJOR-1 (DEMONSTRATED): `curve_onward`'s monotone test at the vertex
  is load-bearing and no row sees it.**
  - Where: `injective.rs`, `curve_onward`, the loop
    `for (i, member) in run.iter().enumerate()`.
  - It alone refuses a next edge that leaves the vertex against the run
    and comes round past the far end. That is an ordinary shape (a 44°
    corner above), and exactly the class this dual review exists for.
  - Fix: a row with a curved next edge whose first piece runs back
    across the columns, pinned unread, which goes red under the mutant.
    The fixture above serves.
- **MINOR-1 (DEMONSTRATED): the far-end test, the reach and the
  `Structural` typing are unpinned.**
  - The PR body names "leaves past the far end" as a leg of soundness. On
    conic charts it is redundant: an O that stops inside the columns has
    its far vertex in `R`. `alone` refuses that vertex unless it is E's
    other end, and then E's own `monotone_run` end test refuses.
  - `monotone_run` says of itself that it is not load-bearing;
    `curve_onward` says nothing.
  - Pin these, or say at the site that they are not load-bearing.
- **NOTE-1:** `slice(REACH)=tv+(out−tv)·8/8` can fall an ulp short of
  `out`. `graph_read`'s slicing has the same gap already. Negligible.
- **NOTE-2:** the PR's "Measured" table and the tour were taken on
  `2b4656ba1e` over base `bc0b84677f`. The head merges base `2c713e9227`,
  which changes 163 lines of `injective.rs`. The table was not re-taken,
  and the PR body does not say so.
- **NOTE-3:** the slow row ran 118.7 s on CI, and `nextest.toml` records
  no timing line for it.

## Style

Questions exercised: Q1–Q7. Q8 was partial: I read the corner and graph
readers of `injective.rs` (≈5200–5420, 5860–6800, 7420–8030, 8530–8680,
9560–9860), not the whole file.

- **S1 (Q1, sure).** `curve_onward` is a second ladder beside the one it
  replaces, its parts copied rather than reused:
  - `monotone_run`'s per-piece sign
    (`rate·width·lever → interval_sign_as(SELF_INTERSECTION_COLUMN)`);
  - `narrowed`'s halving (`mid_param`, `NARROW`);
  - `graph_read`'s `REACH` slicing (the file now has two
    `const REACH: u32 = 8`);
  - `graph_read`'s `reaches` hull, as `others`.

  The issue row asked for "`runs`, `monotone_run`, `apart` … not a
  second, shorter ladder", and the PR body says the next edge is "read by
  the code that reads the first". It reuses only `runs` and `apart`, and
  the copy is not disclosed.
- **S2 (Q1, likely).** "Which end is the vertex, and its away sign" is
  spelled again in `curve_onward`, `away_product`, `graph_run`,
  `straight`, `present_vertex_corner` (≈7125) and `leaves_line` (≈7337).
  All of them key on `ends[0]==v`. A class.
- **S3 (Q3, sure).** No row pins `curve_onward`'s
  `Some(_) if i == 0 => Structural` (`STRUCT` survives). Nothing sees
  whether such a corner is final or subdivided again.
- **S4 (Q3, likely).** The barrel row's `ask` returns silently on a
  `None` body, and `rounded` returns `None` (printing SKIPPED) whenever
  the fillet refuses at `Interval`. The four pinned `Interval` exits and
  the 8-caps check would then go vacuous and stay green. `door_reads` has
  the same shape already: a class.
- **S5 (Q5, likely).** `a_four_arc_barrel_is_embedded_at_its_tangent_joints_in_every_pose`
  promises more than it pins: at `Interval` the body refuses in six of
  eight poses.
- **S6 (Q2, likely).** `lies_back`'s justification ("puts the face on
  both its sides") reads as a soundness guard. Executed, it only types
  that corner `Structural` instead of `Local`: `curve_onward` already
  refuses it.
- **S7 (Q7, unsure).** `Onward` carries `share: 1.0` for a curve, which
  is read only on the line's `corner.run` arm, and `others: Vec::new()`
  for a line. Each arm fills a field that means something only to the
  other.
- **S8 (Q4, likely).** `graph_read`'s comment "A second run held by the
  cell is refused by `apart` below, which is the load-bearing guard" is
  now one of two load-bearing `apart` calls, and does not name the
  second (`on.others`).
- **S9 (Q7, unsure).** `println!("[curve-corner] …")` puts a lane name in
  a permanent row's output (`[tangent]` is precedent).
- **S10 (Q6, likely).** Defences that are unreachable or redundant are
  added with no "not load-bearing" note at their site: `graph_run`'s
  closed check (`CLOSED` survives) and `curve_onward`'s periodic refusal,
  which `reading` already gates. The same shape as MINOR-1.
