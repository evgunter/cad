---
id: the-rod-near-a-cones-generator-desyncs-its-join-at-the-least-eps-since-the-leaned-wall
kind: issue
title: The rod near a cone's generator desyncs its join at the least ε since PR 10976
status: parked
opened: 2026-12-30
priority: P2
cost: M
blocked_on: [a-settles-new-target-moves-seven-geom-brep-slow-rows-since-pr-11605]
---


`crates/sweep/tests/a_rod_crossing_a_cones_side_at_a_tangency.rs`,
`a_rod_near_the_generator_builds_in_every_order`, passed at the least ε before
**LATHE PR 10976** (merge `97ff94cf10c`) and fails from it. Bisected over main's
first-parent merges between the 12-28 and 12-29 nightlies, in a release build:
the commit just before the merge passes and the merge fails. On main
`6355d31ecc2` (2026-12-29) it fails the same way:

```
the rod at 60°, K first, ∪: a defect: JoinDesync { what: "a marched arc's end names another ray than its tube's last box's sector" }
```

The row's own doc expects its section to escalate a ruling's cut at the least ε.
It now stops on a defect in the join instead, which is not an escalation. It
passes at 1e-6 and 1e-9.

GREEN (lane C, round 16) pinned it at the least ε on `JoinDesync` and those words.

## Done when

The rod builds or escalates as its doc says at the least ε, with no defect in the
join, and the pin comes off.

## The cause (2027-01-02)

PR 10976 uncovered the defect and did not make it. It reads a ruling's discriminant
off the ruling's distance from the rod's axis too (`RuledCone::quadratic`). Without
that line the section escalates its cut, over [-4.4e-11, 3.5e-11]; with it the cut is
decided, the section builds, and the march runs at this pose for the first time. Over a
region of reach 1.9 or 2.5 in place of 1.5, the section builds without that line as
well, and its carry desyncs in the same words.

The desync is the march's, since ONEROUND's PR 11605: the samples that it settles
inside a node's cube are turned off their arc by rounding (`ssi::march::NodeExit::enter`),
so the arc leaves its node along another ray
(`work/oneround/a-settles-new-target-moves-seven-geom-brep-slow-rows-since-pr-11605.md`).
SECTARMS has the cure (`work/sectarms/log.md`, 2026-12-30 03:06Z): the samples end at
the first whose turn from the last is greater than the one before. Tried here in a
probe, it carries the rod's section at all three reaches. The boolean was not run with
it.

So this row waits for that rule. With it the rod should build at the least ε, and not
escalate, so `escalates_at_the_finest` goes with the pin.
`work/sect/the-rod-by-a-cones-base-rim-desyncs-its-join-at-the-least-eps-since-fitted-spans.md`
reads the same words, and was not tried.
