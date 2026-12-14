---
id: the-projectbox-springs-coiled-wall-spends-the-pair-budget-against-itself
kind: issue
title: The tour's six-turn round-wire spring, four swept NURBS quarter-walls, spends the gate's pair budget on adjacent cells of each wall that the monotone arm will not certify: Budget(Pairs) in 39 to 55 s
status: closed
opened: 2026-12-10
closed: 2026-12-10
priority: P1
cost: M
pr: 8913
refs: [a-narrow-sector-of-a-thin-tube-holding-both-shared-seams-is-halved-along-its-length]
---


## Finding

Measured 2026-12-09 by `budget-refusals-on-valid-bodies-at-the-merged-gate`'s
re-measure (probe run 48496956436, branch
`embedwalk/budget-remeasure-m-tour`): main `47fbdfc848` with a
log-and-pass hook in `AtRestBody::validate` that asks
`clearance::embedded` over each solid at the gate's budgets (depth 40,
65,536 pairs). The hook's commits are on
`embedwalk/budget-remeasure-instrument`, not for merge.

The tour's `projectbox` spring (`demos/tour/src/projectbox.rs`,
`spring`, `standing_spring`) is a six-face solid whose coil is one swept
NURBS wall. Every ask of it refuses
`Budget { stop: Pairs { max_cell_pairs: 65536 }, a: 5v1, b: 5v1 }`: the
wall against itself.

| test (`demo-tour::all`) | asks | seconds per ask |
|---|---:|---:|
| `projectbox::tests::the_bored_box_its_halves_and_the_spring_pass_their_tiers_and_the_above_half_is_three_solids` | 2 | 49.8, 38.8 |
| `projectbox::tests::the_round_coils_own_quadrature_is_the_pinned_oracle` | 1 | 47.0 |

On 2026-12-06 (`embedgate/gate`, the tour walk) the round-wire spring
refused the same way, `Budget(Pairs)` Nurbs/Nurbs in about 33 s per ask.
Nothing since has moved it. With the gate refusing, the tour's
`projectbox` section stops at the spring.

Not traced past the refusal. The open question is which pairs fill the
budget. Candidates are the cells of adjacent turns, which stand one wire
pitch apart, and cells along the wall's own seam, where it meets itself.
The next step is a trace at the walk's `Budget` site, giving the
refusing level's open pairs, their depths and their separation
enclosures.

## Traced (2026-12-10, lane `spring-pairs`)

**Instrument.** Branch `embedwalk/spring-pairs-probe` (not for merge) is
the budget re-measure's tour hook on main `06c0be91e9`. It traces every
cell pair of the gate's ask: depth, both cells, separation, outcome and
the certificate's notes. It also reads `injective::monotone`'s least
eigenvalue twice per hull: once off `rect_jet`'s enclosure, as the arm
does, and once off the hull of point jets on a 9×9 grid, which is close
to tight but is not a bound. Probe runs 48525298702 and 48527814072
(`the_round_coils_own_quadrature_is_the_pinned_oracle`, one ask, 51 and
55 s, `Budget(Pairs)` named on 5v1/5v1 both times).

**The body.** The round wire is `circle_split(…, 4, …)`, so the coil is
four quarter-walls (3v1 to 6v1) and two plane caps. Each wall's window
is `u ∈ [0, 1]` around a quarter of the wire (90°, 0.039 m) by
`v ∈ [0, 1]` along six turns (2160°, 5.3 m). No wall shares a seam with
itself: the shared set of every wall's self-pair is empty. One walk
holds all 20 candidates under one 65,536 budget, and the wall pairs take
almost all of it:

| face pair | tasks |
|---|---:|
| each wall against itself (3v1 to 6v1) | 23,391 / 23,473 / 14,834 / 14,648 |
| walls against other walls (neighbours across a helical edge 5,838, opposite walls 1,530) | 7,368 |
| caps against walls | 184 |

The refusal names 5v1 only because its split was the one admission
refused (`Walk::split`). Run 1 refused partway through depth 13
(17,359 of 33,920 examined): 25,274 leaves, 40,261 pairs abandoned, and
83,898 pairs classified in all.

**By class, over the whole walk** (same-face pairs unless noted):

| class | split | certified / discharged |
|---|---:|---:|
| adjacent cells (`rects_meet`), Monotone arm over their hull | **47,439** | 3,022 |
| a cell against itself, Monotone arm | 6,891 | 6,787 |
| apart cells, distance | 17 | 12,189 |
| walls against other walls, and caps | 4,278 | 3,274 |

- **Adjacent turns are not the cost.** Same-face pairs about one turn
  apart number 222: 205 discharged and 17 split. Their median separation
  lower bound is 0.017 m.
- **Nor is a seam**, since there is none.
- **The cost is the monotone arm on adjacent cells of one wall.**

**Which arm fails, and why.** `injective::monotone` (the reading, EMBED's
`injective.rs`) over the hull of two adjacent cells, measured against
the hull's width around the wire:

| hull around the wire | split (interval least ≤ 0) | of those, sampled least > 0 | certified |
|---|---:|---:|---:|
| 90° | 2,048 | 6 | 0 |
| 45° | 39,418 | 34,463 (87%) | 99 |
| 33.75° | 987 | 987 | 114 |
| 22.5° | 4,929 | 4,853 | 2,718 |

A cell against itself shows the same edge. At 45° it splits 6,195 times
and certifies 91 times, and 5,226 of the 6,195 read positive sampled.
At 22.5° it certifies 6,576 times. So the arm takes a hull no wider than
about 22.5° of the wire (0.0098 m against its 0.025 m radius), while the
sampled partials show 45° hulls monotone in 87% of the failures.

The slack is in `rect_jet` (`crates/geom/src/surfaces/nurbs.rs`, the
rational quotient over a hulled homogeneous net). Over these hulls its
`S_u` enclosure is about 1.8× wider than the sampled range of `S_u`, and
its `S_v` enclosure about 4× wider (medians). This is the residual slack
CLEAR's closed P0 `rect-jet-forms-the-rational-derivative-in-the-absolute-frame`
left after recentring ("below 3.7×"), on a rational wall: the quarter
arcs are rational. The fix lies in the reading or in its enclosure, not
in the walk.

**A walk-side multiplier, a design choice.** A failed Monotone pair is
split by `split_by(…, Axes::Metric, None)`, which halves the larger cell
on that cell's own metric axis. For two 22.5° cells meeting across `u`,
that axis is `v`, along the helix. Halving `v` never narrows the hull's
45° width, and until the partner is halved too it leaves the hull
unchanged. So the 45° hulls go on failing, and they thin as the walk
goes down:

| depth | hull along the helix | pairs |
|---:|---|---:|
| 9 | 16.9° | 998 |
| 10 | 8.4° | 1,957 |
| 11 | 4.2° | 2,198 |
| 13 | 2.1° | 2,850 |

At 45° × 2.1°, 1,606 of the 2,850 hulls read negative even sampled: the
arm's cross term grows with the hull's aspect ratio.

The same trace shows 28,841 of the 47,439 adjacent-pair splits (61%)
re-test a hull identical to one that failed the level above. This is
the class in CLEAR's P3 `monotone-halves-retest-the-hull-that-just-failed`,
and its evidence is added there. It costs time, not leaves.

Which cut a failed reading needs is the design EMBEDWALK's narrow-sector
designers agreed on (the reading names its cut; draws on
`analysis/design-fork/split-carries-axis`): Monotone over a hull too
wide around the wire would name `u`. So this row rides on that design
and on the enclosure, and no walk-only fix is taken here.

**Rough sizing, an estimate and not a measurement.** At the 22.5°
reading each wall needs about 4 × 512 cells, with about four adjacent
pairs per cell. Over four walls that is some 40k to 45k certified
leaves before the distance and neighbouring-wall leaves, which is about
the budget. Cells of 45° around the wire would need about a quarter of
that.


## Routed (2026-12-10, orchestrator)

Parked on its two halves: the enclosure, filed on NURBS's slate as
`rect-jets-rational-quotient-reads-a-swept-circle-walls-partials-two-to-four-times-wide`;
and the walk's multiplier (a failed Monotone pair halved on its metric
axis, which never narrows the 45° hull), which is the narrow-sector
row's agreed design: the reading names the cut its failure needs.

## Re-measured on the enclosure's fix (2026-12-10, EMBEDWALK for NURBS)

The enclosure half has closed (NURBS's
`rect-jets-rational-quotient-reads-a-swept-circle-walls-partials-two-to-four-times-wide`,
branch `nurbs/rect-jet-quotient`). On the instrument with that branch,
probe run 48609443697, the spring's ask reads **Embedded** in 73 s,
using 45,680 tasks of the 65,536 budget. Before, on run 48609393230,
it refused `Budget(Pairs)` at 53 s. The adjacent-cell Monotone pairs
split 16,708 times and certify 4,763. Their 45° failures are now
failures of the sampled reading too (4,312 against 4,301). So the
narrow-sector cut is no longer needed for the spring to pass. It would
still cut the work the thin 45° hulls cost.

## Closed (2026-12-10, PR 8913)

On PR 8913's final code (instrument probe run 48656614706, branch
`embedwalk/rect-jet-probe`), the spring's ask reads **Embedded** in
56.7 s of gate time. It used 45,680 tasks under the 65,536 budget, with
16,708 adjacent-cell splits against 4,763 certified. The enclosure was
what this row waited on.

The narrow-sector cut
(`a-narrow-sector-of-a-thin-tube-holding-both-shared-seams-is-halved-along-its-length`)
would still reduce the work here. The 45° hulls that fail now fail on
the sampled reading too (4,312 against 4,301), and halving them along
the helix leaves them 45° wide. They no longer cost the spring its
budget, though.

No assertion pins the spring's Embedded. On main the tour reaches
`clearance::embedded` only through the measurement instrument's hook
in `AtRestBody` (`embedwalk/spring-pairs-probe`). `clearance::embedded`
is crate-private to `topo`, and the spring is built by the demo (sweep
and pncad), which `topo` cannot depend on. A pin needs the at-rest
gate to ask that question on the public path, and that is the gate's
own landing.
