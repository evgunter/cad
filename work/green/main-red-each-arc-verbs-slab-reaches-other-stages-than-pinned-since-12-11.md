---
id: main-red-each-arc-verbs-slab-reaches-other-stages-than-pinned-since-12-11
kind: issue
title: Main red since the 12-12 nightly: sweep's each_arc_verbs_slab_over_a_box_reaches_its_pinned_stage reads three stages other than its pins, none of them worse
status: open
opened: 2026-12-13
priority: P3
cost: E
---


Filed by BOXFINISH's line-pair lane (2026-12-13), which met it in its
slow set because that PR edits the test's file.

## Finding

`sweep` `a_sweep_keeps_the_frame_it_is_handed::each_arc_verbs_slab_over_a_box_reaches_its_pinned_stage`
(`VERB_SLABS`) is red on a clean checkout of `origin/main` at
`4521566e0a` (and at `751c8bd47b`). Three of its pins read other
stages; every other verb reads its pin.

| verb, box | pinned | reads now |
|---|---|---|
| `bulge cw`, ±1.5625e-11 (the narrow box) | `door`, `MappedSource` | `finished` |
| `split circle`, ±1e-6 (the wide box) | `door`, `MappedSource` | `door`: `DescriptionUncertified { edge 5, Escalated { check: ChartResidual, sample: 0 } }` |
| `fillet`, ±1e-6 | `validation`, `gate: CarrierLineCircle` | `validation`: `Escalated { SegmentPair(0, 1), gate: LineSpan }` |

None moved to a worse stage: the bulge now finishes, and the other two
still stop at the same stage, on a different word. The pins are stale.
Banded P3.

## When

The nightly at `9007f10902` (2026-12-11, run 48720878225) passed it;
the nightly at `0ffc16afea` (2026-12-12, run 48936269506) reads all
three moves. 63 PRs merged between. The ones touching the symbolic tier
or the doors this row reads are #8960 (`sym/lowterms`), #8985
(`sym/rootsub`), #8995, #8980, #8987, #8935 and #8940. Not bisected.
`git log -S` on the pin strings names nothing in a shallow checkout.

## What would close it

Each move judged, the narrow bulge's finish first (a row that held it
refusing now holds it finished), and the pins re-cut with what moved
them.
