---
id: a-whole-conics-support-row-fails-on-a-seed-where-f64-reads-a-few-ulps-under-the-enclosure
kind: issue
title: The row on a whole conic's support fails on some seeds, where f64 reads a few ulps under the member's enclosure and the row allows fewer
status: closed
opened: 2026-12-23
priority: P4
cost: C
closed: 2026-12-23
---


Met in a run of `geom`'s `ci` profile on EMBED's `embed/head-on-any-carrier`, which does not touch the cover (the row came to main with PR 9982).

**What happens.** `cover::tests::whole_span_rows::a_whole_conics_support_holds_every_member` (`crates/geom/src/cover/tests/whole_span_rows.rs`) varies its seed, and fails with `CAD_FUZZ_SEED=0xcd83cc5f1cb2047e`:

> #9 tilt 1.8682246106032392e0: f64 reads 1.2986677386688705, the member Interval { lo: 1.2986677386688679, hi: 1.2986677386688728 }

**The cause.** The `f64` value is inside the member's enclosure. The row asks it to be within `4·ε₀·scale` of the enclosure's far end (`ε₀` the rounding unit it writes `f64::EPSILON`), and the enclosure is itself 4.9e-15 wide there, wider than that. So the row's allowance is short, and no support is shown wrong.

**What would mend it.** Ask that the `f64` value lie within the slack of the enclosure (`at_f64 >= exact.lo() - slack` and `at_f64 <= exact.hi() + slack`), and pin the seed's case.

## Closed

The row now asks that the `f64` support lie in the member's enclosure, with
no slack, since the two lanes take the same sums, products, squares and roots
and the enclosure rounds each outward. It asks beside it that the enclosure
be at most 16 ulps of the conic's scale wide (measured: 9.2 at most, over
4.3 million members), so that a looser enclosure still turns it red. The
seeds on this row and on GREEN's
`a-whole-conics-support-fuzz-reds-on-a-seed-at-a-few-ulps` pass. No seed is
pinned: the bar was at fault, and no support.
