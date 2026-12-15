# Delta read — PR 9329, the fix pass

Reviewed head: `9490e5fa58`. Fix-pass head: **`0acb547aac`** (frozen as to the fix pass's content).
The fix pass is two commits, `9489126b63` (F1–F7) and `0acb547aac` (F8–F15), over a merge of main
(`47bd9e6890`). Read it as `git diff 47bd9e6890 0acb547aac` (23 files, +346 −457 by my count).
The author's account is `briefs/PR-9329-fix-pass-report.md` on this branch: its claims, not findings.

One thing will still move: `0acb547aac` conflicts with main as it is now (main rewrote
`crates/mesh/src/cert.rs`; the fix pass's new `binade` row and main's new rows were added at one
place in `mod tests`). The author will push a merge of main that keeps both. That merge is not this
read's, unless you want to look at what main's rewrite does to `binade`'s callers.

This is a short read, not a second review: an hour at most, a report of thirty lines or fewer, the
same verdict ladder and `sure` / `likely` / `unsure`. Execute where a claim can be run.

## What to confirm or break

1. **F2 moved mesh's production arithmetic.** `exact::{sub, dot, cross}` over `ExactRing` in
   `ring.rs` now serve mesh's `bounds/arith.rs` (its own three deleted) and `det3 = dot(a, cross(b, c))`.
   The author says operand and summation order are unchanged and that mesh's instrumented interval
   and exact counts and sequence hashes equal main's in six cells. Is the order the same as the
   deleted bodies', term for term, for the interval instance (where order changes the enclosure) and
   for every site listed (geom-brep `exact_dyadic::cross`, the `implicit.rs` tests, topo quad_lane's
   rows, the conic rows' `qdot`, `exact_side`, `line_side`'s dyadic arm)? Did any site differ and get
   moved anyway? Does a vector layer survive anywhere outside the one home?
2. **F3.** `impl ExactRing for Expansion` is gone. Do the re-posed rows
   (`triple_product_is_det3s_exact_value_within_its_range`, the instances-agree row's expansion leg)
   still pin what the removed rows pinned, and can they go red? Is anything left that only the
   removed instance made meaningful?
3. **F1 and the sweep.** step-import `in_range` and mesh `cert::binade` read `exact::exponent`. Is
   each the same value as before on every class of f64 (subnormals, zero, non-finite, the least
   normal)? The `binade` row's oracle is the old masked body written out again: is that an
   independent read or the copy the unit exists to remove (your class S1)? The hit list in the
   report names what the sweep judged "not a decode" (`running.rs:392`, `props/quad/run.rs:631`,
   `trimmed.rs:2419`, `nurbs_cert.rs:758`): do you agree with each, and what could the sweep's
   patterns still not match?
4. **F4.** The dead arm in `line_side` is deleted on the argument that inside the gate every
   product is at most 2^900. Is the argument right, and does the comment at the gate carry it?
5. **F5, F7.** `old_line_side` and the `held` comparison are gone; the conic rows compare exactly
   and `Reading` is deleted. Did any row lose its ability to go red, or its subject?
6. **F8, F16, F17.** `bounds()`'s doc per range against the code, and the rows: `3·2^-1076` pinned,
   the width check by range, mutant M10. The author's doc says the normal range is *two* steps; your
   addendum measured one step in 446,824 draws and F17 asked for the doc and row to say one step if
   the code reading agrees, else to pin a two-step case. Which did it do, and is it right? F16 (the
   `exact.rs` sentence about products staying in range) is not named in the report: is it fixed?
7. **F9–F15**: read only as far as doubt takes you. F14 left `bvh/tests/ray.rs` with its own
   helper; F15 left `polygon_orientation` its wrapper. Debts or fine?
8. **Anything the fix pass minted.** A fix pass for duplication findings is where the next copy
   comes from.

Your earlier findings not on this list were either taken as written or not taken (S9, S14, S15);
say if a not-taken one looks worse after the fix pass.
