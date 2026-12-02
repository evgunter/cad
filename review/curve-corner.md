# Review A — PR 8028, curve-corner (frozen head `8fd9ded998`)

**Verdict: APPROVE-WITH-FIXES.** The head is sound against everything I
could construct. But the check that makes it sound against a next edge
that leaves the vertex the wrong way and then turns back is covered by no
row. Drop that check and the PR's suite stays green, while a brute-force
probe finds 20 unsound presentations (MAJOR-1). The fix is a row, not a
code change.

## What I executed

Probes and env-switched mutants (`CC_MUT=<name>`, the `review_*` items in
`crates/topo/src/injective.rs`, never merge) on one release `topo` build.

- **Soundness probe** (`review_probe_sweep`): face bounded by the upper
  unit circle E (`V1=(1,0)`), a random conic arc O from `V1` (circle or
  ellipse, either sense, any axis, sweep 0.3–2π−0.05) and a closing
  segment; non-simple loops dropped; random cells about `V1` (0.01–0.5),
  either edge shared. Each run presentation: 120×120 points of `R`, each
  point's winding number against the side named at the run's point in
  its column. Validated on `APART`: it flags `comes_back` (115 points).
- **Targeted probe** (`review_probe_targeted`, 894 cases): the bulb's
  small circle (r 0.1, 0.2, 0.35) turning on a column end and ±1e-15,
  ±1e-12, ±1e-6 off it, returning at a column end; ellipses 1e-3 to
  0.08 rad short of closing.
- **CI**: job list and the `lint` / `test (kernel)` logs of 46907032345.

## Claims

1. **Sound — HOLDS (by execution, within the family).** At the head, 4
   seeds gave 484 run presentations, 0 unsound. In the targeted probe
   every case was refused (`Local`) or an invalid loop. By inspection:
   `meets_range` is closed, so every point of O in the columns is in some
   run; the vertex run is strictly monotone; points past `out` lie beyond
   `a1`; other runs are held `apart` from the final `R`. Rounding: NOTE-1.
2. **`lies_back` / `away_product` — HOLDS.** `continues` is unchanged (same destructure, `away`, `(p·−1).lo()>0`);
   `lies_back` is `one_conic` plus a positive product. `LIESBACK` goes red
   on `an_arc_of_one_circle…`, but only on typing (`Local`, not
   `Structural`); see S6.
3. **Scope guards — HOLDS.** `PER_READ` (gate dropped in `reading`) goes red as `Local`; `PER_BOTH`
   (also in `curve_onward`) as `Of((-0.1,1),(0.4,0.652))`. `graph_run`'s
   closed check is unreachable (`corner_of` returns `None` for a closed
   edge; every `RunOn` comes from a `Corner`); `CLOSED` survives.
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
   - `MONO_REST` (piece 0 only) survives, sound in the probe: under a
     turn a conic's column coordinate cannot go on, back, on past `a1`.
   - **`PAST`** (the far-end test dropped), **`REACH`** (the reach cut to
     its first eighth) and **`STRUCT`** (the piece-0 `Structural` typed
     `Local`) all survive. `PAST` and `REACH` are sound in the probe.
     MINOR-1.
5. **Nothing certifies that should not — HOLDS for what I could run;
   UNSURE on the measurements.**
   No unsound run at the head; CI's kernel suite (its negatives among
   it) green there. Census door and tour not re-run, and they predate the
   base merge (NOTE-2).
6. **The barrel's `Interval` exit belongs to the other row — HOLDS (by
   inspection).**
   The pair is cylinder × cylinder: periodic charts, which neither the new
   `reading` arm nor `curve_onward` reads, and `graph_run`'s new check is
   unreachable. Before, the door stopped first at plane × torus, hiding
   the walls' exit. Not executed: the walls' pair asked alone on the base.
7. **Rows — HOLDS.**
   4 poses, on and off the grid, at both scalars; at `Interval` the named
   exits are pinned and the 8 caps asked alone. In the slow set
   (`.config/nextest.toml:876`); CI selected it: 118.7 s, not 84 s (NOTE-3).
8. **CI — HOLDS.** Run 46907032345 on `8fd9ded998…`: kernel, app and
   corrupt input green; `lint` red from `bit-identity-consumer.sh` alone
   (`geom-brep/src/extent.rs:2745,2746,2795`, `geom/src/cover/tests.rs:2715`);
   mesh-budget still running, not gating.

## Findings

- **MAJOR-1 (DEMONSTRATED): `curve_onward`'s monotone test at the vertex
  is load-bearing and no row sees it.**
  `curve_onward`'s loop `for (i, member) in run.iter().enumerate()` alone
  refuses a next edge that leaves against the run and comes round past the
  far end: an ordinary shape (a 44° corner above), the class this dual
  review exists for. Fix: a row with such an edge, pinned unread, red
  under the mutant; the fixture above serves.
- **MINOR-1 (DEMONSTRATED): the far-end test, the reach and the
  `Structural` typing are unpinned.**
  The PR body names "leaves past the far end" as a leg of soundness; on
  conic charts it is redundant (an O stopping inside the columns has its
  far vertex in `R`: `alone` refuses it, or, if it is E's other end, E's
  `monotone_run` end test does). `monotone_run` says so of itself;
  `curve_onward` says nothing. Pin these or say so at the site.
- **NOTE-1:** `slice(REACH)=tv+(out−tv)·8/8` can fall an ulp short of
  `out` (as `graph_read`'s already can). Negligible.
- **NOTE-2:** the PR's "Measured" table and the tour were taken on
  `2b4656ba1e` over base `bc0b84677f`. The head merges base `2c713e9227`,
  which changes 163 lines of `injective.rs`. The table was not re-taken,
  and the PR body does not say so.
- **NOTE-3:** the slow row ran 118.7 s on CI; no timing line for it.

## Style

Questions exercised: Q1–Q7. Q8 was partial: I read the corner and graph
readers of `injective.rs` (≈5200–5420, 5860–6800, 7420–8030, 8530–8680,
9560–9860), not the whole file.

- **S1 (Q1, sure).** `curve_onward` copies rather than reuses:
  `monotone_run`'s per-piece sign (`rate·width·lever → interval_sign_as`),
  `narrowed`'s halving (`mid_param`, `NARROW`), `graph_read`'s `REACH`
  slicing (two `const REACH: u32 = 8` now) and its `reaches` hull (as
  `others`). The issue asked for "`runs`, `monotone_run`, `apart` … not a
  second, shorter ladder"; the PR body says "read by the code that reads
  the first". Only `runs` and `apart` are reused; the copy is undisclosed.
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
- **S7 (Q7, unsure).** `Onward` carries `share: 1.0` for a curve (read
  only on the line's `corner.run` arm) and `others: Vec::new()` for a line.
- **S8 (Q4, likely).** `graph_read`'s comment "A second run held by the
  cell is refused by `apart` below, which is the load-bearing guard" is
  now one of two load-bearing `apart` calls, and does not name the
  second (`on.others`).
- **S9 (Q7, unsure).** `println!("[curve-corner] …")`: a lane name in a
  permanent row's output (`[tangent]` is precedent).
- **S10 (Q6, likely).** Defences that are unreachable or redundant are
  added with no "not load-bearing" note at their site: `graph_run`'s
  closed check (`CLOSED` survives) and `curve_onward`'s periodic refusal,
  which `reading` already gates. The same shape as MINOR-1.
