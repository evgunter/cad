---
id: a-narrow-sector-of-a-thin-tube-holding-both-shared-seams-is-halved-along-its-length
kind: issue
title: A narrow sector of a thin tube holding both shared seams was halved along its length to the pair budget; the 20°, 100° and 170° sectors are now Embedded in every pose at the default ε
status: closed
opened: 2026-12-07
closed: 2026-12-10
priority: P1
cost: H
refs: [a-thin-torus-whose-halves-share-both-seams-splits-along-its-major-circle-to-the-pair-budget, 8643]
pr: 8939
branch: embedwalk/narrow-sector-close
---


## Finding

Measured 2026-12-07 on the hosted probe of the thin-torus fix
(`embedwalk/thin-torus-probe`, run 47856094390). The probe asked
`topo::clearance::embedded` of an extruded rod, length 1, whose circle
profile is two arcs split unevenly: a 20° sector and its 340°
complement, as two cylinder faces sharing both seam lines.

| radius | discharged | splits | certified |
|---|---|---|---|
| `1e-1` | 250 | 241 | 96 |
| `1e-3` | 24,488 | 24,479 | 7,168 |

The rod split evenly into two half cylinders costs 16 pairs at `1e-3`
and at `1e-6`. The `1e-6` sector does not build as a circle profile:
it refuses `ArcDiameterClearance`.

**A valid body refused.** The #8722 review (Fable) built the 20° sector
by `prism_at`. At `r = 1e-4` and `r = 1e-5` it refuses
`Budget(Pairs { max_cell_pairs: 65536 })`, receipt 27,248 discharged /
65,527 splits. The 100° and 170° sectors fall in the same class, with
their seams less than the turn floor apart across, or not a half turn
apart:
- seams 170°/190° apart at `1e-3` cost 11,958 splits;
- seams 100°/260° apart at `1e-6` refuse `Budget(Pairs)`.

The cost grows like length over radius, which was the half tube's
signature before #8722.

**Cause (read, not traced for this body).** A cell of the 20° face holds
both seams as opposite sides of its chart rectangle. `injective`'s
`zero_of` presents one zero side or two adjacent ones, and answers
`Err(Unpresented::Local)` for two opposite ones. That was demonstrated
for the half torus by `[trace2]` on the same branch: 5,410 two-edge
pairs, both faces `Err(Local)`. The turn floor in
`clearance.rs`'s `split_axis` (`TURN_FLOOR`, 0.9 of a quarter turn) cuts
such a cell between its seams only where that axis alone turns that
much or more. 20° does
not reach that, so `Axes::Metric` halves the cell along its length until
it is about as long as the sector is wide.

**Where a fix would go.** The arm knows which axis a smaller cell needs:
the axis between the two opposite shared clips. `Outcome::Split` could
carry that axis beside `refine`, as `Unpresented::Local` could, and
`split_by` would honour it before metres. That changes the arm's
protocol in `injective.rs` (EMBED's ground, by announced seam). Pin it
with the 20° rod at `1e-3`, and at a radius that would otherwise run
out the budget.

## Traced (2026-12-10, `embedwalk/sector-trace` `5c9ccd1652`, main `47fbdfc848`)

Hosted probes 48494798705 and 48497253008 (sweep, f64, default ε and
budget; rods by `prism_at`, as the #8722 review built them). The
instrument splits `zero_of`'s fall-through arm: `Local@6448` is two zero
clips on one axis (opposite sides).

| case | verdict | splits | of which `Local@6448` cut along the length |
|---|---|---|---|
| 20° at `1e-3` | Embedded | 14,249 | 14,242 |
| 20° at `1e-4` | `Budget(Pairs)` | 65,527 | 65,520 |
| 100°/260° at `1e-6` | `Budget(Pairs)` | 65,527 | 65,522 |
| 170°/190° at `1e-3` | Embedded | 7 | 0 (all turn cuts across) |

- **The cause is confirmed for 20° and 100°**: the sector face reads two
  opposite zero clips, its partner is presented, and the walk's metric
  rule halves both cells along their length (`LEAN` = 2 sends about half
  the cuts to the partner). No presented-but-uncertified split and no
  distance split appears.
- **The 170°/190° line above is stale**: its 11,958 was taken under the
  90° floor of the review head; under `TURN_FLOOR` (81°) the 85° cells
  are cut again and certify, at 7 splits like the even rod.
- **One cut across is not enough.** `present`'s line loop keeps a line
  the cell stops short of as a clip when the gap is no wider than the
  cell (`clips_it`, `reach = hi − lo`, a non-strict comparison), so a
  cell halved once between two seams still reads both. A face of width
  θ certifies cheaply under today's rule only if θ/2 ≥ `TURN_FLOOR`
  (about 162°); 85°, 50° and 10° cells all still read `Local@6448`, and
  cells at a quarter of the face width certify.
- **Mutant**: `TURN_FLOOR` at 8° takes all three expensive cases to 7
  splits, Embedded.
- Not measured: Interval, ε 1e-6 and 1e-12; why the 20° rod at `1e-3`
  fell from 24,479 splits (review head) to 14,249.

**Design (2026-12-10, log):** two designers agree that the reading
names the cut its failure needs, per cell, and the walk schedules it;
a cell that still reads two opposite clips after one cut names the same
cut again, so the repeated cut across needs no rule of its own. Whether
`clips_it`'s one-width reach is right is a question for the build (it
is the reading's, EMBED's ground). The build waits on PRs 8643 and 8769.

**A second instance (2026-12-10):** the tour spring's walls
(`the-projectbox-springs-coiled-wall-spends-the-pair-budget-against-itself`,
`## Traced`): a failed Monotone pair is halved on its metric axis
(along the helix), which never narrows the 45° hull that fails, so the
build should pin the spring's adjacent-cell class beside the sectors.

## Evidence from EMBEDCONE (2026-12-10, PR 8901)

The fix this row proposes is built: `Outcome::Split` carries
`injective::Refine { side, axis }`, `zero_of`'s last arm names the axis
between two opposite zero sides, and `clearance::split_by` halves it first.

The 20° sector rod (`sector_rod` in `self_intersection_proves_injectivity`,
by `prism_at`) at 1e-3, as built, a hundred units out and off the grid, at
f64 and `Interval`: 14,249 → 7 splits. At 1e-4: `Budget(Pairs)` →
`Embedded`, 7–9 splits.

Turned about a generic axis, or mirrored with its rows completed:
- at 1e-3: 42,909 → 37,776 splits, `Embedded`;
- at 1e-4: still `Budget(Pairs)` at 65,527 splits between the two walls.
That is the turned rod of
`a-thin-torus-whose-halves-share-both-seams-splits-along-its-major-circle-to-the-pair-budget`,
not traced here.

Pinned by `a_narrow_sector_of_a_thin_rod_holds_cheaply_as_built_and_refuses_turned_at_the_pair_budget`. Hosted
`probe.yml`: before 48529327363, after 48529624042. The 100° and 170°
sectors were not re-measured.

## Not moved by a rate-named axis (2026-12-10, embedcone/rate-axis, a candidate not merged)

`a_narrow_sector_of_a_thin_rod_holds_cheaply_as_built_and_refuses_turned_at_the_pair_budget`
reads the same verdicts and exactly the same split counts with a
straddling departure naming its axis (gate harness on main's tree,
before 48558073648, after 48569026704: door 206,652 splits, 2 refused,
f64 and Interval; gate 103,465 f64 / 103,391 Interval, 1 refused).

## Taken over from the thin-torus row

2026-12-07: the 170°/190° and 100°/260° seam receipts were also listed
on
`a-thin-torus-whose-halves-share-both-seams-splits-along-its-major-circle-to-the-pair-budget`,
closed by PR 8769 for the turned pose. That PR's fixes (a cell's
support gap also read along its carrier's axis; a plane through two
seams alike to the band) do not reach this cause, a cell holding two
shared sides opposite each other that `zero_of` does not present, so
the uneven seams are this row's alone.

## Both triggers fired (2026-12-10, PR 8769)

PR 8643 merged and PR 8769 closes the thin-torus row, so the row is
open. On 8769's head (hosted `probe.yml` run 48639995206, default ε,
slow set) the 20° sector at `1e-3` and `1e-4` is `Embedded` in every
pose at both scalars, turned and mirrored in 9 splits: its two seam
lines now get a plane through them. The row there is renamed
`a_narrow_sector_of_a_thin_rod_holds_cheaply_as_built_and_holds_turned`.
At ε 1e-12 the turned and mirrored sector at `1e-4` still refuses at
`Interval`
(`a-turned-narrow-sector-of-a-thin-rod-spends-the-pair-budget-at-interval-below-1e-9`),
and at `1e-6` the fixture does not build
(`the-narrow-sector-rods-profile-does-not-validate-at-1e-6`). The 100°
and 170° sectors and the spring were not re-measured.

## Closed (2026-12-10, PR 8939)

The sectors this row left unmeasured, on main `933083f6b6` (hosted
`probe.yml`, a temporary probe test on `sector_rod`, default ε 1e-9,
run 48691251561): the 100° sector at `1e-6`, `1e-5` and `1e-4` and the
170° sector at `1e-3` and `1e-4`, as built, turned and mirrored, at f64
and `Interval`, are each `Embedded` in 7 splits (16 discharged), 20–45 ms
apiece. The 100° sector at `1e-6` builds at the default ε; the 20° one
does not (`ArcDiameterClearance`).

`a_narrow_sector_of_a_thin_rod_holds_cheaply_as_built_and_holds_turned`
now holds the 100° sector at `1e-6` and the 170° sector at `1e-3` beside
the 20° ones, in its five poses (slow set: 9.4 s at the default ε, run
48695532806; 101.7 s at ε 1e-12, run 48695541528, both green).

What the measurement found outside this row's cause, each on its own row:
- at ε 1e-12, `Interval`, the turned and mirrored 100° sector of radius
  `1e-5` and `1e-6` refuses `Budget(Pairs)` between its walls, and the
  mirrored 100° at `1e-4` and 170° at `1e-4` hold in 35,672 and 17,074
  splits (run 48691264889):
  `a-turned-narrow-sector-of-a-thin-rod-spends-the-pair-budget-at-interval-below-1e-9`;
- a rod of radius `1e-6` a hundred units out, whole or as a 100° or 170°
  sector, refuses a cap against its wall on `Departure` at the default ε
  (run 48694338016):
  `a-thin-rod-a-hundred-units-out-refuses-a-cap-against-its-wall-on-departure`;
- at ε 1e-6 the 20° sector builds at none of its radii and the 100° at
  neither `1e-5` nor `1e-6` (run 48692444040):
  `the-narrow-sector-rods-profile-does-not-validate-at-1e-6`.

The spring's wall pairs, the second instance above, are measured by PR
8913 on
`the-projectbox-springs-coiled-wall-spends-the-pair-budget-against-itself`.
