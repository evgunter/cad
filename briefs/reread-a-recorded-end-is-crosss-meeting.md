# Re-read brief: PR 9771's second fix pass

You reviewed `6fd14e1f000`. The fixes are at `3e753eb621352ae0f95729f0c6d299854fbecbc9`: `git diff 6fd14e1f000 3e753eb6213` (two commits, 11 files). Read that change, not the whole unit again. `reviewer-common.md` still holds: no post on GitHub, no model named.

The author is still running the wider suites, and the PR body still describes the head you reviewed, so do not report the body as stale. If a run makes the code change, I will tell you.

## What was asked for

All of your findings were taken:
1. The outward bound stops only where the other side is shown past the form's own rounding, or refuses `Tangency`.
2. `past_the_end_reach` goes; every end arm uses that one bound.
3. Your row `an_end_decided_off_the_surface_is_no_meeting` is taken.
4. The weight-positivity guard is pinned.
5. The topo mode in `splitting/classify.rs` is tightened or explained.
6. The "No row reaches it" comments are true.
7. `outward`'s doc says what the continuation is at a knot.
8. The fixtures are folded into one.

## Falsify

1. **The bound is sound.** `outward` doubles continuations from 2⁻²⁰ of the piece's width up to the whole, and then halves the reach while the point still reads on the other side. It claims a crossing lies between any such point and the piece's far end, monotone or not. Check that the reach returned is never short of the exact crossing: your four populations (22 of 652 were short), ε 1e-12, and the 1 km cylinder.
2. **The rounding it charges is enough.** The growth is `(1 + 2x)ⁿ`, `n` the residual row's degree, and the side is read only where `ADMISSION_FLOOR · L · growth` stays under the distance (`continued_lever`, `posed`). Is that a bound on the rounding of `value_at` outside `[0, 1]`, of the `split_row` behind it, and of the division into metres? Try a high degree, a far-off origin, and uneven weights.
3. **Positivity.** The explicit check on the weight row is gone from `outward`. Does `sup_speed` refuse every continuation whose weight can reach zero, and is there a row that says so?
4. **`Interval`.** The two arms that used `past_the_end_reach` (1.0e-8 m against 2.19e-2 m in your measurement) now hold the crossing or refuse. Does any body that built at `Interval` now refuse?
5. **What newly refuses at `f64`.** The stricter stop turns some answers into `Tangency`. Are any of them ends an ordinary model has? Compare the refusal counts over your populations at `6fd14e1f000` and here.
6. **The rows go red** for: the growth set to one; the floor dropped; the halving skipped; either former `past_the_end_reach` arm given a zero reach.

## Report

At most 60 lines, sent as before: a verdict for the unit on this head; each of your earlier findings as closed, open or changed; new findings with the same severity and evidence tags; and what you ran. Aim for about 60 minutes. The hosted queue is long, so do not wait for it.
