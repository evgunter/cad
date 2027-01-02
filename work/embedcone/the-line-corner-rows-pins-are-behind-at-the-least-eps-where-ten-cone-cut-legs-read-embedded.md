---
id: the-line-corner-rows-pins-are-behind-at-the-least-eps-where-ten-cone-cut-legs-read-embedded
kind: issue
title: A cone cut through its base: ten Interval legs pinned Unbuilt or Departure below 1e-11 read Embedded at ε 1.37e-12, so their row is red there
status: open
opened: 2026-12-28
priority: P3
cost: E
---

## Finding

`sweep::all self_intersection_proves_injectivity::a_cone_cut_out_through_its_base_is_embedded_by_its_line_corner_at_the_rim`
(`crates/sweep/tests/self_intersection_proves_injectivity.rs:12303`) is red at
`CAD_TOLERANCE_EPS=1.37e-12`, the least ε the kernel admits
(`.config/least-eps`), and passes at the default ε and at 1e-6. It pins what
each `Interval` leg reads finer than `1e-11`, and ten of the 24 legs now read
`Embedded` there:

| Cut | Pinned (as built, turned, far out, mirrored) | Reads |
|---|---|---|
| `BASE_CUT_NEAR_FLAT` | Unbuilt, Unbuilt, Unbuilt, Unbuilt | Embedded, Embedded, Embedded, Unbuilt |
| `BASE_CUT_NEAR_FLAT_OFF_GRID` | Embedded, Unbuilt, Embedded, Unbuilt | Embedded, Embedded, Embedded, Unbuilt |
| `BASE_CUT_BESIDE_THE_WRAP` | Departure, Unbuilt, Departure, Unbuilt | Embedded, Embedded, Embedded, Unbuilt |
| `BASE_CUT_WRAPPED` | Departure, Unbuilt, Unbuilt, Unbuilt | Embedded, Embedded, Embedded, Unbuilt |

The two upright cuts read their pins, and so does every `f64` leg. No leg went
the other way.

**The moves look right.** The bodies are valid: the same legs are pinned
`Embedded` at `1e-11` and coarser, and their `f64` twins read `Embedded` at
1.37e-12 too. What is owed is a re-pin, and the row's doc with it, which names
the legs that are unbuilt or refuse. The four mirrors stay unbuilt on their
rows' `Envelope`, which is
`work/pcert/an-interval-base-cut-of-a-cone-does-not-build-at-1e-12.md`.

**Where it was run** (2026-12-28, opt level 1): `8ca1c09249`, which is main
`405b44efc9` merged into PR 10264. The ten legs read the same with that PR's
one reading switched off, so the red is main's. It was not run on a checkout of
main alone.

**Not traced: what moved them.** The pins were taken at 1e-12, which the kernel
no longer admits, and that row of PCERT's measured legs of these cuts unbuilt
at 1e-12 on main `313224c54e` (2026-12-23). So part of the move may be the
coarser ε and not a change in the kernel.

## Beside it

Two more slow cone rows are red off the default ε, both at 1e-6, on the same
tree and with that reading switched off too. Both are held by GREEN's
`work/green/main-red-eps-sweep-rows-red-with-the-old-trig-at-1ba48c089a.md`,
and read as it says:

- `a_cone_cut_a_millionth_and_a_hundred_thousandth_past_a_graze_is_embedded`:
  the frustum does not split (`CrossingEscalated`, `BellyGraze`).
- `a_cone_cut_a_thousandth_past_a_graze_is_embedded_in_every_pose`: all ten
  poses `Refused(Budget { stop: Pairs })`, 913 s.

## Done when

The ten pins and the row's doc say `Embedded`, and the row passes at 1.37e-12.
