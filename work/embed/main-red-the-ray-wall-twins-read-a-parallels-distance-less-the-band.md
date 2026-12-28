---
id: main-red-the-ray-wall-twins-read-a-parallels-distance-less-the-band
kind: issue
title: Main red (nightly): the ray-wall twins read a parallel's distance less the band, which does not scale with the model
status: open
opened: 2026-12-24
priority: P3
cost: E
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
