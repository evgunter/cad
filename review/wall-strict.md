# Review: PR 8128, wall-strict (frozen head `bc112ee3c6`)

**Verdict: NOT-MERGEABLE-AS-IS.** There are two MAJORs, both in `beside_line`'s new zero-side test. The line corner and the plane corner are sound as claimed.
- **MAJOR-1:** at an Interval-bracketed line, `beside_line` decides "strictly off S's line" against the line's far bound, not its near one.
- **MAJOR-2:** where the cell stops short of S, it asks over the cell, but `R` reaches past the cell to S.
- Both fixes are local, and the line corner already does both right.

Probes are `presentation_rows::probe_*` on `embedcorner/review-wall-strict`. Two are red at the head (asserted); the rest print `PROBE` lines.

**What I ran** (debug):
- `cargo test -p topo --lib injective::`;
- mutants M1–M6, a plane mutant one ulp out and one ulp in, and M7 (the line corner on the line's far bound);
- `gh api` on run 47149891505 and its kernel log;
- the measure branch's diff and files.

## Claims

**1. Line corner strict wherever the cell stops: HOLDS.**
- `probe_line_corner_walls` ran over cells across `(0.95,1.05)`, at `(0.95,1.0)` and short of `(0.95,0.99)` the ruling. Each of these is `Local`:
  - a wall tangent to the continuation (`v=.47`), and one tangent to the ruling (`v=.53`);
  - a wall ending at the vertex;
  - `u=1` a turn back and a turn on.
- The controls read `Of`: one ulp short, clear by .005, and a face-side wall a turn back.
- At Interval, the ruling as `[1−1e-12, 1+1e-12]`: walls at `u=1` and `1−5e-13` are `Local`, and `1−1e-9` is `Of`.
- `wall_past` uses `line.lo()` for a face below the line, its near bound, over `hull(R, cell)`.

**2. `wall_past` is the plane's old `above`: HOLDS** (`lo > bound` on `Axis::V` is `v.0 > 0.0`, the same rect and frame).
- One ulp out at `y=0` (`Above(-5e-324)`) reds `a_planes_line_corner_whose_arc_is_short_…` ("a wall on the line's continuation").
- One ulp in (`Above(5e-324)`) reds nothing. **M3's row cannot be built on the plane.**
  - `probe_plane_corner_wall_just_above_the_line`: a wall at `y = 5e-324` is already `Local` at the head, in cells across, at and above the line. `y = 1e-320` is `Of`.
  - The affine frame's rounding (`in_frame`, `/len2`) absorbs the ulp. So a plane row that tells M3 apart does not exist, and the PR's sentence is true for a deeper reason than it gives.

**3. `beside_line`'s split: FALSIFIED at the zero side (MAJOR-1, MAJOR-2). The relaxed sides HOLD.**
- **Relaxed sides.** Where `R ⊂ cell`, `wall_within` asks only that `W` in the cell lie in `R`. A wall crossing a cell side and then entering `R` is in `R`, and `D = cell \ R` still holds no boundary, so the claim survives.
- **M5 is load-bearing: HOLDS.** Strict at the cell's sides refuses "a cell across the ruling: one ulp to the face side": the wall crosses the cell's `v` sides.
- **The zero side:** see MAJOR-1 and MAJOR-2 below.

**4. No other relaxed reader: HOLDS for comparisons, FALSIFIED for the domain pass.**
- The callers of `wall_told`, `wall_within`, `wall_past`, `walls_read`, `graph_beside`, `apart` and `beside_of` are as the PR lists them. `graph_beside` is strict (`ell.0 > l.1`) over `g.rect`.
- A grep of non-test code for the clip-then-compare shape (`max(c0)`, `r0 <=`, `r1 >=`) finds only `wall_within`.
- The domain pass's "`beside_line`: the cell, which holds R" is false. `present_chart_in` widens `R` to a line the cell stops short of by up to the cell's width (`:3340`, `clips_it`; `:3418` moves `R`'s side to `c.at`). That is MAJOR-2.
- The reader it missed is `beside_line`'s own new `wall_past` call.

**5. Mutants reproduce: HOLDS.** 344 rows with the probes.
- M1 reds the new corner row ("a cell at it: a wall on the ruling's line", `Of`). That is also the mutant that keeps `wall_within` at the line corner's zero side.
- M2 reds 4: the plane row, `a_ruling_with_a_wall_beside_it_…`, the new corner row and the third-wall row.
- M3 reds 2: the `beside_line` row and the new corner row.
- M4 reds the `beside_line` row. M5 reds the `beside_line` row.
- M6 reds 4: the new row, `…other_edge_is_short…`, the third-wall row and `a_wall_with_no_use…`.
- Every one matches the PR's table.

**6. Nothing moved: HOLDS (method checked, not re-run).**
- The measure branch's `injective.rs` differs from the head only by the `TMP_STRICT`/`TMP_RELAXED` hunks. `TMP_RELAXED` rebuilds main's `r` exactly.
- `walk-before.txt` and `walk-after.txt` are byte-identical (`cmp`).
- The census verdict files have one md5 (`5cb835c3…`): 4424 `Embedded`, 147 `Crosses`, 36 `Refused`.
- The 58 and 6 wall-set counts are not in any committed file, so I could not check them.

**7. The P3 row: true as stated, priority UNSURE.** With `Zero::None`, `R` claims nothing on S's line, and with the cell stopping at S, `D` is empty, so no claim is false.
- I could not establish that the pair across (the faces beyond S and W) or E7's injectivity walk catches W meeting S off a vertex. Its priority stands only if one of them does.
- The row's question should also name MAJOR-2's domain. A `Zero::None` cell short of S has the same widened `R`.

**8. CI: HOLDS.**
- Run 47149891505 is on head `bc112ee3c62a…`.
- `test (kernel)` has one failure at each eps: `ruled_region_rows::a_cones_circle_legs_read_no_chart_frame_at_the_escalation`, tracked in `work/green/main-red-a-cones-circle-legs-…`.
- Lint, app, corrupt input and the meter are green.

## Findings

- **MAJOR-1 (DEMONSTRATED at the presentation; BY-INSPECTION for a body). `beside_line` reads a wall inside S's own bracket.**
  - `injective.rs:4361-4366` takes `Past::Below(hi)` with `hi = R.x.1 = c.at.hi()` (the side moved "outward"), so the strict test runs against the line's far bound.
  - `probe_beside_line_bracketed_ruling`: the ruling `[1−1e-12, 1+1e-12]`, the face at `u<1`. Walls at `u = 1−5e-13`, `1` and `1+5e-13`, inside S's enclosure, read `Of((0.95, 1.000000000001), …)` in cells across, at and short of the ruling.
  - The line corner refuses the same walls, because it uses `line.lo()`.
  - Lines placed by whole turns (`placed`/`wrap`) and stored Interval lines are brackets, so a wall that coincides with S is read there.
  - In the cell across, main's `wall_within` reads it too, so the gap predates this PR. The PR's claim "asked strictly" is new.
- **MAJOR-2 (DEMONSTRATED at the presentation; BY-INSPECTION for a body). In a cell short of S, `beside_line` asks over the cell, but `R` reaches S.**
  - `probe_beside_line_cell_short_of_ruling`: the cell `(0.95,0.99)×(0.7,0.8)`, so `R = (0.95,1.0)×…`. A wall through the cell that touches the ruling at `(1, 0.75)` reads `Of((0.95,1.0),(0.7,0.8))`, and so does one crossing it to `u = 1.005`.
  - The cells at and across the ruling refuse both.
  - `wall_past(…, cell, …)` at `:4374` and `wall_within(…, cell, …)` never look at `R \ cell`, where the zero side lies. This is the "domain smaller than the claim" blind spot the PR names, and its second pass got it wrong.
- **MINOR-1. No row pins which bound of the line the strict tests use.** M7 (the line corner on `line.lo()`↔`line.hi()` swapped) is green over `injective::`. Every fixture line is `iv0`, a point.
- **NOTE-1.** The 58 and 6 counts rest on an uncommitted log.

## Style

Questions exercised: Q1, Q2, Q3, Q4, Q5, Q6. Q7 is folded into Q1. **Q8 was not done**: `injective.rs` is 35.6k lines. I read `beside_line`→`wall_told`, `present_chart_in`'s clip, and both line corners end to end.
- `injective.rs:4361`, `:8394`: **two spellings of "strictly off the line"**, one from `R`'s far side and one from the line's near bound. They are the root of MAJOR-1. The PR minted a second derivation of the bound while closing a duplication of the test (§1 trap). `sure`
- `injective.rs:4435` `Past`, `Side::into`, and `sigma: f64`: a third vocabulary for "which side of a line the face is on", with two hand conversions (`side.into() > 0.0`, `sigma > 0.0`). `likely`
- `injective.rs:4410-4414`: `wall_within`'s doc justifies the relaxed rule by its one caller's premise ("`R` lies within the cell"), which nothing enforces and which is false (MAJOR-2). It is a comment doing a type's or an assert's work. Look also at `beside_line`'s "Why" block, which says `D` is "the part across S's line". `sure`
- `injective.rs:4443-4448`: `wall_past`'s doc says "a corner reading's wall beside", but `beside_line`, not a corner reading, calls it. The doc also restates the corner's argument. `likely`
- `injective.rs:21772`: the new corner row's read assertion is `matches!(…, Read::Of(..))`, so a wrong rectangle passes (Q3). The PR's other rows pin the rectangle. `likely`
- Q4: the PR body's domain pass ("`beside_line`: the cell, which holds R") is a premise others will cite, and it is false. The doc at `:4295` repeats "wherever the cell stops". `sure`
- Q6: "No body row reaches either site with a wall beside" is a measurement with no guard and no register, so the tightening's census coverage is zero and nothing will say when that changes. `likely`
- Class: wherever a reading's `R` may be widened past its cell (`clips_it`, the corner's hull, `sheets`), any check whose domain is `cell` should be swept. I would look at `reach_holds_only` and `copy_misses` callers next. `unsure`
