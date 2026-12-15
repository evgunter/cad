# PR 9329 review — addendum (your two follow-ups, read after my report was sent)

Verdict unchanged: APPROVE-WITH-FIXES, no MAJOR. I read the author's report and its addendum as claims. Probe tweak pushed (ad hoc, `tesslane/review-one-exact-dyadic`, tip after bbdc7261c).

**1. `gap` (geom-brep `implicit.rs:2320`) — sound in both directions. BY-INSPECTION.**
- Readers (grep): two assertions, `off <= two.noise()` (`:2388`) and `off <= got.error` (`:2478`), plus its own new row. All test-only.
- Old value: the top 64 bits truncated toward zero, times `(1 + 1e-12)`. New value: `max(|lo|, |hi|)` of `bounds()`, an upper bound within one step in the normal range.
- So above the subnormals the new `gap` is smaller than the old for every input, by about 1e-12 relative. Both are at or above the true gap, so `true gap ≤ off ≤ bound` still proves what the row claims. The rows are 1e-12 less strict than before, not unsound. No reader leaned on the margin: both compare against the code's own error bound.
- In the subnormals the old value was up to 16× too large (the −1070 clamp); the author's row pins that.

**2. `line_side`'s wider change — the author's account matches main's code. BY-INSPECTION.**
- Main's zero test ran before any finiteness check, so a non-finite point could answer `Some(Equal)`: `dir = [1,0,0]`, `o = 0`, `p = [NaN,0,0]`, `q = [5,0,0]` makes every term's zero factor true.
- In `pick.rs` that input never reached `side_of`: `crossed` refuses first when the triangle normal's square is not finite and positive (`:2469-2472`).
- The wrong sign below 2^-300 is demonstrated by the author's own row and by mutant M4 in my report (gate removed: two rows red).
- So "the one intended change" is three changes: overflow, underflow, and non-finite `Some(Equal)` becoming `None`. I found no fourth.

**3. Kept copies and mesh's `pow2`.**
- Mesh's old `pow2(i64)` was called with `t` in −1022..=1023, `t + 1074 ≥ −1`, and `−1074`: all in range. "No caller reached that" holds. BY-INSPECTION.
- quantity's decode and `ldexp`: a discharge by comment only, no item (style 7 in my report). `to_f64_report`: kept by choice, no item (style 6). The 14 test decodes: a work order, filed.

**Author's doubt 2, interval multiplication commuting — the sameness does not rest on it.** `Iv` has no reader in mesh outside `sign!` (grep over `bounds.rs`, `pred.rs`, `solid.rs`: no `.lo()`, `.hi()`, `.iv` or `enclosed_sign`). `decide` returns the exact sign whichever tier decides, so operand order in `orient` can change only which tier answers, which is cost. I did not check `DInterval`'s multiply for symmetry.

**Author's doubt 1, the 2^±300 cut — holds, with one sentence in the doc literally false. NOTE, BY-INSPECTION plus my 386k in-gate draws.**
- The determinant's own products stay normal: every rounded product of two differences is a multiple of 2^-704, so a nonzero cross component is at least 2^-704 and its product with `dir` at least 2^-1004.
- The bound's product does leave the normal range: `permanent * half_ulp` is subnormal when the permanent is under 2^-969, and can round down by up to 2^-18 relative. `exact.rs:571-573` says no product leaves the range.
- It is harmless: a permanent that small forces, in every term, at least one difference of nearby operands, which is exact, so the real error is at most 6u of the permanent against a bound of 7u.

**Author's doubt 3, normal-range width — the doc is true but loose. DEMONSTRATED.** Of 446,824 inexact values with both ends normal (structured edges and random), none was two steps wide; all were one. The argument gives one as well: `lower` is the floor of the top 64 bits and `upper(t + 1)` is the next double. "At most two steps in the normal range" (`dyadic.rs:190`) could say one.

**Author's doubt 4** is style 12 in my report. **Doubt 5** (the 14-site classification) I did not check site by site. **Doubt 7** (test-profile cost): my timing is in the report, noise about ±20%.

Still not run: everything listed under "Not run" in the report, and `DInterval` multiply symmetry.
