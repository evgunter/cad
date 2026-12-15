# Delta read — PR 9329 fix pass at 0acb547aac (read as `git diff 47bd9e6890 0acb547aac`)

**Verdict: APPROVE-WITH-FIXES.** No MAJOR. Two asked fixes are not done (F16, F17), and the pass minted two small copies. Hosted CI on this head: not checked by me. The pending main merge in `cert.rs`: not read.

1. **F2 — HELD, sure (read).** `det3 = dot(a, cross(b, c))` expands to `a0·(b1c2 − b2c1) + a1·(b2c0 − b0c2) + a2·(b0c1 − b1c0)`, term for term the closure body it replaced and mesh's deleted `dot`/`cross`/`sub`. The interval order is unchanged from 9490e5fa58. Every other site is at `Dyadic`, where order cannot change a value. I did not rebuild mesh's bounds rows on this head.
   - Vector layer still outside the home (likely, grep): `geom-core/src/test_support.rs:498` `stored_belly::dot` and its `cross` closure at `:508`; `implicit.rs:2245` a `dot` closure; mesh `arith.rs:87,91` `scale` and `negv`; conic `polynomial_rows.rs:492` `qscale`. The author's "no site left" is off by these.
2. **F3 — HELD, sure (run).** The re-posed rows pin more than before: `triple_product` against `det3::<Dyadic>` rather than against a second expansion. Mutant "second term not negated" in `triple_product`: 4 rows red. Nothing left that only the removed instance made meaningful.
3. **F1 and the sweep — HELD.**
   - `binade`: same value on every class by reading (zero and subnormals give the least normal, non-finite gives +∞, sign ignored); its row is green at effort 300 (600k random bit patterns). sure.
   - `in_range` and `weight_scale`: same values by reading (`−1011 − lz` is the subnormal exponent; a zero largest only when there is no weight). sure.
   - The `binade` oracle is the old one-line mask written again. It is a different computation from `exponent` + `pow2`, so it works as an oracle, but it is one more test-only f64 read of the class the filed item lists, and it is not on that list. likely.
   - The four "not a decode" calls: I agree with each. Aside: `props/quad/run.rs:631` and `mesh/trimmed.rs:2419` are one mantissa-truncation written twice, a pair of another class. unsure whether it matters.
   - Blind to: `crates/*/tests`, `tools/`, `demos/`. I grepped `src` and `tools` for f32 decodes (`>> 23`, the f32 mask) and `log2` floors: none.
4. **F4 — HELD, sure.** Inside the gate each of the 18 products is at most 2^900, so the sum is finite; the comment at the gate says so.
5. **F5, F7 — HELD.** Mutant "the dyadic arm forgets the origin on q": the fuzz row red, and only that row; the fixtures alone would not catch it. `exact_side` is now the dyadic arm's expression written a second time; shared `det3`/`sub` errors are caught by the ring rows instead. sure. The conic rows' exact comparisons are stricter than the approximations they replaced; I read them, did not run geom's suite.
6. **F8 done; F17 and F16 NOT done.**
   - F8, sure (run): the doc matches the code in every range below normal; `3·2^-1076` and its ratio twin are pinned; the width check is by `|v|`'s range.
   - F17, sure (run): the doc (`dyadic.rs:194`) and the row still say two steps in the normal range. With the check set to one step for `|v| ≥ 2^-1022`, 706,036 inexact values (structured and random) all pass. One step is right; the code reading agrees. MINOR, as before.
   - F16, sure (read): `exact.rs:581-583` still says the filter's bound holds "while no product leaves the normal range", and the gate comment repeats it. The bound's own `permanent · u` goes subnormal under 2^-969. Harmless, as argued in my addendum; the sentence is still false. NOTE.
7. **F9–F15 — fine.** bvh's own helper and `polygon_orientation`'s wrapper are small and stated; neither is a debt worth an item. likely.
8. **Minted by the pass.**
   - `polynomial_rows.rs` `mag` (the greater of `|lo|`, `|hi|`) is the same read as `implicit.rs` `gap`'s body: two copies of "upper bound on `|x|`". sure.
   - `exact_side` duplicating the arm (point 5). sure.
   - The new `binade` oracle (point 3). likely.

Not-taken findings: S9, S14, S15 look no worse after the pass.

Ran at this head: geom-core `exact::` rows at effort 50 with my probes adapted (2M `line_side` draws, bounds and ratio probes), two mutants, mesh's `binade` row at effort 300. Not run: mesh bounds rows or timing on this head, geom / geom-brep / topo / step-import suites, hosted check runs.
