---
id: main-red-the-ray-wall-twins-read-a-parallels-distance-less-the-band
kind: issue
title: Main red (nightly): the ray-wall twins read a parallel's distance less the band, which does not scale with the model
status: closed
opened: 2026-12-24
closed: 2026-12-24
priority: P3
cost: E
pr: 10831
---

`crates/sweep/tests/ray_wall_margin_twins.rs`,
`the_wall_arms_margins_scale_linearly_with_the_model`, on main at `f5e0377ae8e`
(2026-12-24), ε 1e-9:

```
predicates whose margins do not scale with the model:
["topo::RuledRegionRead::Component: 48 pairs off, e.g. 1.332e-5"]
```

    cargo test -p sweep --features probe --test all -- ray_wall_margin_twins

Only `k-lint (dev-probe)` and the `--all-features` suite build it. It passed in the
nightly of 2026-12-24 05:23Z (`b5f71c32d3e`).

**What it looks like, by reading.** PR 10580 (`077fd09b204`, on main the same day at
13:02Z) records on this row a parallel's distance from a parallel leg *less the band*
(`Course::clear_of`; the head of `crates/topo/src/ruled_region.rs` says so). ε does not
scale with the model, so such a margin is a thousand times larger in the metre twin only
up to about ε over the millimetre one: a hundred-thousandth, where the distance is a
tenth of a millimetre. The verdicts agree, and nothing in the kernel is wrong.
Nobody has bisected it.

**Two ways out.** Record the distance itself against the band, or a decision held
against no tolerance on `Band::enclosure_sign()`: since PR 10769 the twins compare such a
sample by its verdict alone (`MarginSample::reads_sign_only`).

## Closed (2026-12-24)

**The cause, as printed.** At ε 1e-9 the 48 margins at each scale are the pipe's
rims read against the probes' parallels, each the distance less 1e-8, the band's
top. The first pair is 0.75 mm, recorded as 0.00074999, and 0.75 m, recorded as
0.74999999: 1.33e-5 off a thousand to one. The distances themselves are
0.00075 and 0.75.

**The fix.** `Round::clear_of` decides the distance itself, on the band padded by
its own top (`Band::padded`), so the margin is a length of the model. Clear
still means a distance of twice the band or more. A sign on
`Band::enclosure_sign()` was not taken: this is a length held against a
tolerance, and at twice the band exactly the sign would have read no longer
clear.

**No verdict moved.** With the old reading asserted equal to the new one inside
`clear_of`, topo's `ci` set and every row of its named `region` passed. The two
also agreed, at `f64` and at `Interval`, on a million distances about twice the
band at five bands, the five thousand nearest floats on either side among them.
