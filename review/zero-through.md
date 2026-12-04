# Review A: PR 8190, zero-through, frozen head `54ad57000c`

**Verdict: APPROVE-WITH-FIXES.** No false certificate on any body. The reading is sound as
written: Taylor's argument holds on each arm, and each arm is enclosed alone. One disclosed
pair-coverage is false (MAJOR-1, DEMONSTRATED). `throughon` reds alone on a fixture built to
test it: a side through `q` but tilted out of `ψ`, which truly crosses the rim. The fix owed is
a row and three comment sites. No code changes.

**Probes** (this branch): the lane's `TMP_MUT` harness on the head, four `tied_rows::probe_*` rows,
my mutants `onebefore`/`hullboth`, results in `review/zero-through-mutants.txt`.

## Per claim
1. **Taylor on each half: HOLDS (sure).**
   - The vertex is on the separator: `place` checks `|γ(t)−q|` at the band.
   - The rate is zero: the slope is read at the place, levered at `tie.arm`.
   - The bend is enclosed per arm. `y″` is invariant under reversing the arm, so the arm before
     reads the same formula. A run through zero is not decided: probe 4 gives `[−1e-9, 1]` and
     `[0, 1]` runs, both undecided.
   - The lever is the tie's arm (`vlever` reds both rows). The concession just past K·ε: the
     near-miss row (2× and ½×, every arm shape).
2. **Both halves: HOLDS (likely).**
   - The S-curve is unpresentable. `zero_of` names `Through` only where `a.whole` holds, so on an
     analytic chart line, which is a line or a circle. Every iso-line of a plane, cylinder,
     cone, sphere or torus is one of those. No inflection or knot can sit at `v`.
   - Circle against line: the control and probe 2 (r = 0.5, 0.9). "Parts on one half, in band on
     the other" is impossible on a circle; one-arm extents are in the near-miss row and probe 3.
3. **No hull across the vertex: HOLDS (sure).** The code takes `(lo, place)` and `(place, hi)`
   separately.
   - The brief's premise is corrected here: a hull that decides cannot disagree with the true
     halves. Enclosures are valid, and the hull contains both.
   - `hullboth` (hull beside the arms) reds only the completeness control, as `hull` does.
4. **Direction from the fact: HOLDS (likely).**
   - Probe 2 mirrors across `y = 0` (bore(−x), parting −y), swaps A/B with the fact flipped,
     and reverses the plane's chart. All combinations, over a control, the hull control and
     the no-graph negative: the verdict never changes, and it is never read against the fact.
   - `Tier3Facts::moved` (`rest_facts.rs:276`) is presentation-blind: a tie holds no
     `Zero`, and `Through` is re-derived on the moved body. I did not move a body holding a
     through tie (BY-INSPECTION). The witness's poses are placements, not `moved_by`. 8142's
     delta review checked moved ties field by field.
5. **Pitfalls 3 and 4: HOLDS (sure).** An undecided arm makes `all` false, and the pair splits.
   `place` returns `None` on a non-finite end, and the pair splits. Nothing reads "in band"
   from a lower bound: every in-band reading is `is_zero` on an enclosure.
6. **Guards and mutants: FALSIFIED in one disclosure (MAJOR-1).**
   - Re-run singly: `place`, `onehalf`, `hull`, `toward`, `lotoward` and `anylo` match
     `mutants.txt`.
   - `throughon` alone reds `probe_a_side_through_the_vertex_tilted_off_the_plane_passes_q`.
   - My mutants: `onebefore` (the arm before alone) reds **no PR row**, only my mirrored probe
     (MINOR-1). `hullboth` behaves as above.
7. **Composition: HOLDS (likely).**
   - 8142's exit is untouched: no tie is built or filtered, and `departure`'s `tied` is unchanged
     in the diff.
   - `lens-second-order` (`92e9a84a`) merges with one conflict, in the module doc's concession
     paragraph (`injective.rs:~150`), in prose only. The lens reads in presentation
     (`lens_or_on`). It does not touch `tied_side` or `tied_parted`.
8. **Nothing certifies that should not: HOLDS (likely).**
   - From the lane's own logs: 3171 door lines each way. `Crosses` 97 = 97, line for line.
   - The refusal multiset differs only in the witness. Every non-witness line is identical.
   - Witness, re-run here (one binary, `nothrough` against `none`): **1304 E / 96 C / 56 R → 1360 E / 96 C / 0 R**, `Crosses` lines identical. All 56 move, as claimed.
   - The tour walk: not re-run. I rely on the lane's `walk-*.txt` (byte-identical).
9. **CI: HOLDS (sure).** Run 47316735526 kernel reds only the cone-legs row (×3 ε, also red on
   `embedcorner/arc-overlap-tie`, 47305949836) and the timing bar on `a_cylinder_resting…`
   (1.019 s; 1.040 s on 47308948004). Main's push CI runs no kernel job: shown on siblings.

## Findings
- **MAJOR-1 (DEMONSTRATED): a wrongly disclosed pair-coverage. `throughon` is a single
  soundness guard with no red row.**
  - The comment at `injective.rs:1678-1681` says: "`on(s)` and the place's check cover each
    other: a side off `ψ` does not pass `q`, so either refuses it alone". That is false. A side
    can pass `q` and still be off `ψ`, tilted out of it through the vertex.
  - Probe 1 uses the plane spanned by `(1,0,1)/√2` and `(−1,1,1)/√3`, its side `v = 0`
    through the origin, against the rim.
  - `place` finds the vertex. The slope and bend read only the parting component, 0 and 0.
    The faces cross: the rim at θ = −0.3 lies on the plane's piece (u = −0.355, v = 0.077,
    z = −0.206).
  - Under `TMP_MUT=throughon` alone, `tied_parted` certifies it.
  - The same false claim is in the off-plane row's doc (`:39522`), in the PR body's mutant
    table ("nothing alone"), and in the 8159 disclosure.
  - Owed: a row of this shape that reds `throughon` singly, and corrected text at all three sites.

  Fixture-only, like the lane's other negatives: tier 3 would not tie an edge leaving off the
  ray. Nothing false certifies at this head.
- **MINOR-1 (DEMONSTRATED): the both-arms guard is pinned one way only.** `onehalf` (arm after
  only) reds its row. `onebefore` (arm before only) reds no PR row. The no-graph negative has
  only its arm *before* past a quarter turn. A mirrored negative (arm after past it,
  `rim_through(.., (-0.5, 1.8))`) would pin the other direction. Probe 2 does.
- **NOTE-1: "No line or circle crosses a line or circle tangent to it"** (PR body, `tied_rows`
  module doc) is true only in exact tangency.
  - At the band's slope δ, a line meets a circle again at `s = 2Rδ`, on one arm alone.
  - The read requires `Δκ·arm²/2 ≳ band` and `δ·arm ≤ band`, so that meeting lies within the
    tie's arm. It is inside the conceded first-order terms on either arm.
  - The conclusion (claim 3 of the dispatch) is sound. The sentence should say "within the
    concession".
- **NOTE-2: the `anylo` argument holds and is broader than stated.** Both arms' enclosures
  contain `y″(v)` for any C² side. Line or circle is not needed, only `a.whole`'s analytic
  chart. Re-run: `anylo` reds nothing, with my probes included.

## Style
Exercised: Q1, Q2, Q3, Q4, Q6, Q7. Q8 partly: I read `tied_apart` → `side_on`
(`1516-1775`) and `Presented::span/along_side/place` end to end, not the 39.6k-line file.
Q5: the module doc's concession paragraph only.
- `injective.rs:1720`, `:2578`, `place`'s `image` closure (`:2593`), and `span`: four
  spellings of "side `s` of the rectangle as a parameter box". `side_on` keeps its own `match
  s.axis()` beside the new `along_side`. **likely.** Class: grep `Axis::U => ((b, b)` crate-wide.
- `place` (`:2591`) re-derives `v`'s parameter on the side by an f64 bisection, while the
  presentation already names the edge `v` ends (`Along.edges`, `Along::over`).
  - It is a near-parallel role to the carrier parameters `Along` carries. Check is the guard,
    so this is not soundness.
  - **unsure** whether `Along::over` reaches a `Through` side.
- `tied_side`'s pair-coverage comment (`:1678`) is a justification standing in for a row
  (Q2/Q3). It also turned out false (MAJOR-1). **sure.**
- `TiedSide.bends: Vec<Interval>` (`:1639`) holds one or two arms, and the type dropped `Copy`
  for it. An array or an enum (`Corner(b) | Through(b_before, b_after)`) would type the arm
  count that the argument's step 3 depends on. **unsure** (taste).
- The PR body and the module doc argue soundness at length for `anylo`, `onehalf` and
  `throughon`. Two of the three needed correcting (MAJOR-1, NOTE-1). That fits Q2's "long
  justification" signal. **likely.**
- Q6: the dropped NURBS one-arm fixture ("would have been vacuous") is a deviation without a
  schedule. It is unreachable while `a.whole` gates `Through`. Nothing pins that gate against a
  future spline `Through`. **unsure** whether a row on `zero_of` (`:5319`, `.filter(|a|
  a.whole)`) is owed.

## Delta: `54ad57000..aee66911a` (both reviews' findings)
**Verdict: LAND.** Every finding is closed by execution. No fix is still owed. Probes are on this
branch: the measure head `1be8fece` with my rows, B's `rb_*` rows and three `ra_*` rows, plus
`hullrim`. Results: `review/zero-through-delta-mutants.txt`.
1. **MAJOR-1: closed.**
   - `a_side_through_the_vertex_tilted_off_the_plane_is_not_read_apart` reds under `throughon`
     alone, as does my original probe.
   - "cover each other" is gone from the guard's comment, the off-plane row's doc (now "red only
     with both dropped", true for that row) and the PR table.
2. **B M1 and MINOR-1: closed.** `ra_parabola_rows_arm_by_arm` prints each arm.
   - Under `onehalf` the before-row parts at all of 1e-3, 0.1 and 0.5, and the after-row does not.
   - Under `beforeonly` the reverse holds, at all three.
   - Both arms are now called a soundness guard (`tied_side`'s doc, the `tied_rows` doc, the
     no-graph row, which no longer claims "not a crossing").
3. **The refactor changes no verdict.**
   - `side_box` expands, axis by axis, to exactly the three spellings it replaced: `side_on`'s
     `((b,b), y)` / `(x, (b,b))`, `place`'s point boxes, and `along_side`.
     `ra_side_box_matches_the_old_spellings` asserts equality at XLo, XHi, YLo and YHi.
   - `Arms::iter` yields the same intervals the `Vec` did.
   - Under `none`, all 35 rows pass: `tied_rows`, the near-miss row, my four probes, B's five
     `rb_*` rows, and `zero_of`.
   - Witness, re-run: `nothrough` 1304/96/56 → head 1360 E / 96 C / 0 R. Every door line is
     identical, receipts aside, to the old head's run.
4. **`place`'s liveness gap: sound, and it extends.**
   - A circle levelled only to the band leaves `v` at an angle δ off the ray. The plane square
     to the ray through `q` meets it again at the chord `2R·cos δ`, an arc of `π − 2δ` from `v`.
   - An arc holding `v` with both ends on one side must hold that point. So one arm spans
     `π − 2δ`, past the run's zero at `π/2 ± δ` whenever `δ < π/6`.
   - That arm is no graph, its bend is unbounded and undecided (probe 4), and the pair is never
     read.
   - The doc says "tangent to the ray". The tangent claim holds a fortiori: a levelled slope
     means δ ≈ band/arm. Either way the gap is completeness only, since `None` refuses.
   - NOTE: the doc could say "levelled to the ray" (**likely**).
5. **Docs and rows: HOLDS.**
   - No mutant name remains in the `tied_rows` and `end_rows` docs (grepped every mutant name the measure branch defines).
   - `nowhole` reds `zero_of_reads_a_shared_vertex_on_one_clips_side_through_it` (the spline
     chart).
   - The hull row reads both ways: `ra_hull_row_each_face` shows both orders refused under
     `hull` and under `hullrim` (hull on the rim alone), so the guard is pinned with the rim in
     either position (B S5).
6. **The declined dedupe: the reason is true.** `side_through` builds `Along::of(surface, b,
   &[e])`, which sets `params: None` (`Along::of`, `params: None`). Even when set, `Params.t`
   is the zero's range on the edge's *carrier*, not `v`'s chart parameter on the side. So it
   could not replace `place`'s chart-side search without a carrier-to-chart inversion. Declining
   is defensible (**likely**).
7. **CI run 47356862198: HOLDS.** Kernel's only failing row is the cone-legs row, at
   `default`, `1e-12` and `1e-6`. The timing bar passed this run. Lint, app, corrupt input and
   mesh budget are green.
