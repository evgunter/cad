---
id: main-red-a-seam-split-a-hair-off-tangency-builds-13-of-21-poses-since-the-quarter-turn-trig
kind: issue
title: Main red: a seam split a hair off tangency builds 13 of its 21 poses at 1e-9 (it pins at least 18) since PR 8835's quarter-turn trig_at
status: open
opened: 2026-12-13
priority: P1
cost: M
---


Filed by EMBEDSMOOTH's orchestrator (2026-12-13) while checking a slow-set
red that turned up in the dual review of PR 9132.

## What

`crates/sweep/tests/an_aimed_ray_from_far_reads_a_split_side_right.rs:190`
(`a_seam_split_a_hair_off_tangency_reads_no_side_inside_out`, slow set) fails
on main at its assertion at `:234`:

```
at ε 1e-9 at least 18 build: [CarrierRefused, CarrierRefused, CarrierRefused,
CarrierRefused, Built ×12, CarrierRefused, CarrierRefused, CarrierRefused,
Built, CarrierRefused]
```

That is 13 built of 21, against a pin of 18. It is not on the 2026-12-12 nightly's
red list (0ffc16afea).

## Bisect

`git bisect --first-parent` over main from 0ffc16afea to 3a2b54037b, running
that one row, gives **b856cf71d2, the merge of PR 8835**
(`tesslie/prism-corner-eps`: "trig_at reduces by quarter turns and sums the
series on the remainder"). Its parent 32b095c649 is green. The crate change is
`crates/geom-brep/src/props/trig.rs` (+ `props/quad/rotational.rs`). The failures
are `CarrierRefused`, so the changed trig enclosure is likely read by
the seam split's carrier (the section ellipse near tangency, semi-major
`1/sin ψ`).

## Next

Read which carrier read refuses at a failing pose, then decide whether the new
enclosure is wider than the old one there (a regression to fix in `trig_at`) or
whether the old pin relied on an unsound reading (re-pin with the reason).
