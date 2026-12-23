# Fix list: PR 9957, after its review of `c7e0391442d`

The verdict is APPROVE-WITH-FIXES, with no MAJOR. The speedup is reproduced, and nothing unsafe was found. The reviewer's rows are on `scalar/review-foot-scale` @ `23b072b78`; take those that fit.

1. **Hold the cover's scale, not the net's.** The net's scale charges a light, far control point that the rounding does not scale with. On your own sharp-bend fixture (a point 1000 m out, weight 1e-4) the measured rounding is 0.6 to 2.9 units of the *cover's* 11 m, and a foot that was `Steep` with a reach of 1.3e-15 m turns `Shallow` with 8.9e-8 m. So "no answer moved" holds on the suites and not in general. `composite/walk.rs`'s `lever_length` reads a cover for the same question, as well.
   - The number is the one main reads: the largest coordinate of the cover over the whole domain or period. What changes is only when it is read: at the first posed bracket, and once per curve value. Hold it where you hold the net's now.
   - No answer can then move, by construction. Say that in place of the comparison table; the throwaway build is not needed again.
   - It costs one cover per curve that is ever posed. Time the drum pair and the cone bite again. **If either is more than 5% slower than your present head, stop and report the numbers** before choosing.
   - At a dual the value view is a fresh copy per foot, so a dual still covers per foot. Add that to the row you filed.
2. **The hold is pinned.** With item 1 the counting row does it: without the hold, eight feet take eight covers. Show that mutant red, for the clamped and the periodic curve.
3. **The bounding row** becomes: the scale is, bit for bit, the largest coordinate of the carrier's cover over its domain, for your four fixtures. Take the reviewer's row that a light, far control point keeps its feet posed steep, turned to assert `Steep`.
4. **Other carriers** (a conic, a line): one cover per `with_reads` at most, and only where a bracket is posed. Today it is up to three.
5. **One spelling** of a box's largest coordinate: `geom_brep::box_reach` calls itself that, and `net::largest_coordinate` is a second. Put one in `geom` and have both callers use it. `lever_length`'s fold also takes in the chart's origin, so leave it.
6. **File a row** in `work/scalar/` (P2): `steep`'s lever does not cover `C'`'s own rounding, under either scale. The reviewer's figures: a 1 mm wiggle 900 m out, `q` 1 m off, reads 1279 to 1675 units where the doc says "a few", 1.9e-11 m at a foot posed steep; plain curves read 0.7 to 4. The probe is `probe_residual_rounding_against_the_lever`.
7. **Docs:** `steep`'s `L` and `Reads::far` say what the code does after item 1.
8. **Body:** the new design, the timings, what the review changed, and the two answers I asked for (the cone bite's bisect, and that PR 9203 did cause the dual's speed bound, which the reviewer confirms from `78165e506`).

**Then:** merge main once (PR 9245 is in, and main's rustdoc is fixed since 07:44Z). Run the gate's list from `docs/prompts/implementer-discipline.md` on what you touch, `scripts/doc-gate.sh --workspace-pass --skip-viewer-toolkit` included. The PR is ready for review, so the hosted gate runs too; do not wait for it. There is no second review: I read your delta. Report at the push.
