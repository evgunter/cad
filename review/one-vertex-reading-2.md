# Review b, second round: the one vertex reading (PR 8191, frozen head `0d8f3fc5cd`)

**Verdict: NOT-MERGEABLE-AS-IS.** The same-side case still certifies two crossing faces, with the
guard and the fold both in force (MAJOR-1, DEMONSTRATED). The η argument bounds a face's error only
in the slices its own tied side spans, and off square to the ray a face's lines leave that range.
The rest holds, or is minor or a text fix.

Probes: `embedcorner/review-one-vertex-reading-2-b`, at the end of `mod crease_rows` in
`crates/topo/src/injective.rs` (`probe_b2_*`). The branch also holds:
- `review/armend.py`, the geometry check;
- `review/mutants.patch`, the lane's patch (its last hunk, `tmp_mut`, goes at the file's end by hand);
- `review/mutants-single.txt`, the single-mutant runs;
- `review/final.py`, the census comparison.

Line numbers are the head's. Dev profile, private target.

## MAJOR-1 (DEMONSTRATED): a crossing the guard admits, at the arm's end

- **The gap.** The doc (`:1762-1773`) bounds a point's place error by `η·L·max|g′|`, with `g′` "the
  side's slope over its arms". That is the mean value theorem on `[s₀, s]`, so it needs the tied
  side's `g` there.
  - With `f·r̂ ≠ 0`, a line out of the last tied point runs `η·L` past the side's last slice, or
    behind the vertex. There is no `g(s)` there, and the partner's tied side can fall away over that
    run. `steep` (`:2051`), taken over the face's own arms, never sees it.
  - "A face reaches no slice its tied side does not" (`:1747`) is stated only for `f·r̂ = 0`, but the
    case reads wherever `|f·r̂|·arm ≤ ε` (`:1866`). So `η` reaches `ε/arm`, while the escape scales
    with the line's length `L`.
- **`probe_b2_arm_end_crossing_is_refused`: `tied_parted` returns `true`.** Tie: ray `+x`, parting
  `+y`, arm `1e-6`. So the guard admits `η ≤ 1e-3`, and the excess must pass `K·ε/arm = 1e-2`.
  - **X** is the circle of radius `1e-5` in `z = 0`, tangent to `+x`, bending toward `−y` (bend
    `−1e5`), read over a `±1e-7` m arc. Its face is the cylinder over that arc ruled along
    `d_X = (k, −0.006, −0.99998)/|·|`, with `k = 0.9e-3`: `off = 9.0e-4`, `off·arm = 9e-10 ≤ ε`,
    and the fold `≈ 9e-6`.
  - **Y** is the ellipse with semi-axes `4.5e-3` (x) and `0.2` (y), tangent to `+x`, bending toward
    `−y` (bends `[−2.6e4, −6.3e3]` on both arms), over `t ∈ ±asin 0.6`. It is ruled along
    `d_Y = (0, 0.006, −0.99998)`, square to the ray.
  - **Every premise holds:** one side of `ψ`, slopes level, bends decided toward `+y` at the arm,
    `square` on both faces, and an excess of `0.01199` past the fold and the band.
- **The faces cross transversally** at `(2.477e-3, −1.651e-2, −2.752)`, with normals 88° apart.
  - The point is X's `(t = 0, L = 2.752)` and Y's `(t′ = 0.583 < 0.644, μ = 2.752)`. The rectangles
    are 3 m long, so it is inside both cells.
  - X's lines leave its `±1e-7` arc and reach the slice `2.48e-3`, where Y's ellipse lies `0.017`
    below X's arc.
- **Control:** at `k = 0` the same pair reads, rightly; X's face then stays strictly inside Y's
  cylinder (`max F = −1.2e-4`, `armend.py`).
- **The inputs are the true faces' own,** as in A's P1: the rulings are constant (`f = d` exactly)
  and the images are the exact conics.
- **Reach (likely, by scaling).** The slice shift is at most `η·L ≤ ε·L/arm`, and it must outrun the
  face's own tied side. So the arm must be far shorter than the face's lines: here `1e-6` against
  `3`. With the arm comparable to the cell, the escape stays within `ε`. Not built at body level.
  Whether a body presents an arm this short against cells this long is unsure.
- **No row covers it:** it is red under every mutant.

## Claims

1. **The `f·r̂ = 0` argument: HOLDS (likely).**
   - "Each face is its lines out of its tied side" holds for each kind of side:
     - a corner's side is the rectangle's whole side (`p.span`);
     - a through side is both arms over `p.span`;
     - a curve's run passes both ends of its columns (`present_curved`'s step 1, `:7420-7425`), and
       its arms cover `c.t`.
   - `p.leaving` is the chart's jet over the whole rectangle (`:2931`).
   - At the arm's end with `f·r̂ = 0`, no line leaves its slice, so the face reaches no slice past
     its side. The cell built is the control above. With `η ≠ 0` it fails: MAJOR-1.
2. **The η residual: HOLDS within the side's slices; FALSIFIED at the arm's end (sure).**
   - Where `s` and `s₀` both lie in the side's range, each term holds: the shift is at most `η·L`,
     the place error at most `steep·η·L`, the depth at least `σ·L`, and `/σ` makes it per unit
     depth.
   - `steep` is enclosed over every arm; `off` and `sine` over the whole rectangle.
   - **The fold pair** (`probe_b2_fold_pair`, the lane's fixture, fold `= 4` thresholds): an excess
     `±0.5` thresholds about the fold refuses; `0.95` past it refuses; `1.05` past it reads. `mfold`
     reds it.
   - With `η ≠ 0` the arm-end question gets worse: MAJOR-1.
3. **The guard: an enclosure, yes; sufficient, no (sure).**
   - `square` encloses `off·arm` over the whole rectangle on both faces. For a curve, `f` is the
     column axis's derivative over the columns times the hull (`R`).
   - P1 and B's skewed crossing refuse on the head. `mfr` reds the skewed row, and `mfr,mfold` reds
     P1 too.
   - The other admitted crossing is MAJOR-1.
4. **The opposite-side form: HOLDS (sure).**
   - `parts([x.sine + y.sine])` is the base's `parts([x.sine, y.sine])` sum.
   - `tied_read`'s departure, slope and bends for a corner or a through side are the base's
     `tied_side`, line for line.
5. **B's rows: HOLDS; the `mraw` disclosure is false (DEMONSTRATED, MINOR-1).**
   - All 19 mutants were checked at their use sites, hunk by hunk. Singly, each reds its table's rows.
     All 171 pairs red a lane row (`probe_b2_*` excluded). The new `mhull` text (`:45729-36`) is
     true.
   - **`mraw` reds with the guard intact:** `probe_b2_mraw_reds_at_the_bands_threshold`.
     - X is a corner whose side is the ray (no fold), skewed `0.9e-6`, at an arm of `1e-3`.
     - Its raw cosine is lower than the projected lean by `2e-13`. The enclosures are about `1e-16`
       wide, so "under any enclosure's width" holds only for an arm over about `0.1` m.
     - An excess `1e-13` under `K·ε/arm` refuses on the projection, and `mraw` reads it.
   - It is a band-edge row, not a crossing. A crossing cannot flip: it would need a raw excess of at
     least `K·ε/arm ≥ K·η` over a projected one of at most 0, and the two differ by at most `η²/2`.
6. **The join: the lane checks it; HOLDS (likely).**
   - `join_of` requires a `Circle` or `Ellipse` carrier (`:8852`, `mjconic`).
   - `through_of`'s span, `t₀ ± TURN·(½ + 1/64)` (`:7313`), holds `t₀` and not `t₀ ± TURN`.
   - So the run meets the vertex once, as `past_read` (`:13893`) needs.
7. **The re-base: HOLDS (likely).**
   - The join is `OnShared::Alone`, `lens: false`, `read == other`.
   - No `Kind::Alone`, `tied_for` or carrier text remains.
   - The removed base lines are 8190's doc and the `Err(Local)` the join replaces. One literal is
     doubled (Style).
8. **Nothing certifies that should not: HOLDS (sure for 78 tests, likely for all 90).**
   - **My re-run:** base and head each with `final-gate.patch` and `TMP_GATE=1`. On 78 of the 90
     tests (932 asks), the base equals the head, and both equal the lane's `final-census-*` ask for
     ask: 861/18/52 Embedded/Edge/Vertex, 1 Crosses, byte-identical. The reds are the same on both
     (the plate and `a_plane_tangent_to_a_hole_answers_every_op`).
   - **The other 12 come from the lane's files** (2227 asks, 96 of the 97 Crosses): the three
     slowest, plus nine `parallel_cylinder_join` tests at 10–20 min each under the gate. **That is
     nine more than the brief allows to reuse.**
   - **The lane's files whole:** 2926/97/2/70/64 on both sides, with the Crosses byte-identical.
   - **The alone row:** the lane's `merged-alone-*` are 8 Budget + 4 `Vertex 2v1` + 4 `Vertex 6v3`
     before, and 16 Embedded after. CI ran it at the head (PASS).
   - **The tour walk:** the files are byte-identical.
9. **The texts: FALSIFIED in part (sure):** MAJOR-1, MINOR-2 to MINOR-4. The body does name the
   narrowing against `h_A`/`h_B`, and its cost.
10. **CI: HOLDS (sure).** Run 47621350797: kernel is red only on the plate row. App is green, with no
    seat8 red. Lint, corrupt input and mesh budget are green.

## MINOR / NOTE

- **MINOR-1 (DEMONSTRATED):** the `mraw` "uncoverable" disclosure is false, as `mhull`'s was. Owed:
  the row, or a true reason.
- **MINOR-2 (sure):** the P3 `a-crease-whose-face-leaves-…-by-no-bound` names the drift and the slice
  offset, not the escape past the side's slices, which a cold lane must close too. Its `opening
  :1847` is `:1853`, and its `tied_read :2028` is `:2030`.
- **MINOR-3 (sure):** the fork row's `one_conic :9418`, `one_conic_read :9430`, `continues :9536` and
  `lies_back :9619` are `:9509`, `:9521`, `:9627` and `:9710`. The closed through-side row's `:1902`
  is `:1970`.
- **MINOR-4 (sure):** the body says the alone row "is in the slow set, so the kernel CI job does not
  run it". It ran (`slow_set.py` selects tests in edited files) and passed.
- **NOTE-1 (likely):** `:1762`'s "`f·r̂` … within the band" reads as `η ≤ ε`; the guard admits
  `η ≤ ε/arm`.

## Style

Questions exercised: Q1 to Q7. Q8 was partial: I read whole `tied_apart` through `side_on`,
`through_of`, `join_of` and `join_smooth`, and `mod crease_rows`, not the 46k-line file.

- **Q1, `:7313` and `:7339` (sure).** `TURN * (0.5 + 1.0 / 64.0)` is written twice in `through_of`.
  The join branch is an early-return copy of the conic/turn span, with the same `whole_turn` test.
  That gives two homes for the span `past_read` cites.
- **Q1, `:2051-2061` (likely).** `tied_read` reads the side's slope twice, in two scalings (`slope`
  as `c1·a/c1·r`, `steep` normalised by `|r|/|a|`). `off` normalises by `|r|` while `lean` goes
  through `square_to`. There is no one unit convention for the frame `(r, a)`.
- **Q1 (sure, carried):** `Trig::place` still re-types `Presented::place` (`:6688`).
- **Q2, `:1762-1780` (likely).** The η paragraph is longer than the two lines it defends
  (`:1866`, `:1870`). It postdates them as a fix, and it assumes a premise nothing enforces: that a
  point's slice holds a tied point.
- **Q3 (sure, run).** No row pins the guard's threshold. I ran the guard levered at `arm·1e-3` (`η`
  a thousand times larger). All 471 `injective::` rows stay green, and only MAJOR-1's probe is red,
  as on the head. So no row says what the guard buys that the fold does not.
- **Q5, `:175-182` (likely).** The module concession lists `tied_parted` among the readings that
  concede the Taylor terms on a separator. The same-side case reads no separator, and its slice
  argument and fold are a concession it does not name.
- **Q7, `:1866` (likely).** The guard levers `off` at the tie's arm, but what `off` moves is a
  point's slice, by `off·L`, with `L` the line in the cell. MAJOR-1 lives in that mismatch of
  scales.
- **Q6 (likely).** The fix for A's MAJOR-1 mints the class again: an argument true at `f·r̂ = 0`,
  extended to `η` by a bound that holds only where its reference `g(s)` exists.
- **Q4 (unsure).** `join_smooth`'s doc cites "the body's own check that an edge's curve ends at its
  vertices" for C0. I did not find that check, or whether it runs before this reading at every door.
