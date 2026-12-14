---
id: the-holed-plates-plane-against-its-strip-is-decided-at-the-depth-floor
kind: issue
title: The holed plate's top plane against its strip's fillet cylinder is decided at depth 39 and 40 of 40 at f64, and runs out of depth at Interval turned: the pair's depth is both cells' halvings together
status: closed
closed: 2026-12-13
opened: 2026-12-03
priority: P2
cost: M
pr: 8900
---


Found by EMBEDSMOOTH lane split-arm (PR 8054) while chasing a hosted
red on its own row.

**The body.** `holed_plate((0.849, 0.25), 0.05)` with every edge
filleted at `0.05`, pinned in
`crates/sweep/tests/self_intersection_proves_injectivity.rs`
(`a_hole_a_millimetre_from_a_fillet_strip_is_embedded_in_every_pose`).
The top plane `1v1` meets the outline's fillet cylinder `33v1` along
the line `69v1` (`x = 0.95`); the plane's trim circle about the hole
reaches `x = 0.949`, `1e-3` short of it.

**What holds, and how deep.** On `embedsmooth/split-arm` (the split
follows the plane while its cell holds the arc,
`the-clearance-split-is-not-told-which-certificate-arm-failed`), at the
default ε, release, traced with temporary prints (removed):

| pose | verdict, `discharged / splits` | deepest `1v1 × 33v1` visit |
|---|---|---|
| `f64` as built, non-dyadic | `Embedded`, 6,549 / 6,406 | certified at depth 39 |
| `f64` turned, turned and 100 out | `Embedded`, 9,931 / 9,746 | certified at depth 40 |
| `Interval` as built, non-dyadic | `Embedded`, 8,641 / 8,498 | certified at depth 39 |
| `Interval` turned, turned and 100 out | `Budget(Depth)` on `1v1 × 33v1`, 11,755 / 11,854 | split at 39, the floor |

At `1e-6` the `Interval` as-built legs also reach the floor on that pair
(8,617 / 8,530). So the `f64` holds have zero or one level of slack.

**Why.** A pair's depth counts both cells' halvings. The plane cell has
to come down from the plate to about `4.6e-4` by `5.4e-4` before its
ball loses the arc (`u ∈ (0.949536, 0.95)`); the cylinder certifies
against it at about `4.9e-2` rad by `2.3e-3`. That is roughly 22
halvings of the plane and 16 of the cylinder, against a floor of 40.
The plane is halved on both axes (Metric, the larger extent in metres),
though only its `u` extent, across the gap between line and arc, moves
it off the arc.

**What was tried, inside the split rule.** The lean bound (`LEAN` in
`clearance::split_by`) at 2, 4 and unbounded: 4 moves nothing; unbounded
starves the cylinder and turns the `f64` turned legs red as well
(15,785 / 15,716, `Budget(Depth)`). So it is not the lean.
Last-bit sensitivity: the row's verdicts and receipts are unchanged with
every system-libm `hypot` or `sincos` result nudged one ulp either way
(an `LD_PRELOAD` shim); one ulp on `atan2` or `tan` moves the `f64`
as-built receipt (6,521 / 6,378), not a verdict.

**Which split takes the last levels (review of PR 8054).** The turned
`Interval` refusal is `Budget(Depth)`, not `Uncertified`: the depth
stop came from a split on the distance lane (`clearance::split`,
`split_by(.., Axes::Relative, None)`), whose rule is the larger box. A
touching split that reaches the floor refuses `Uncertified` with its
arm instead. So the pair's last halvings near the line go to whichever
cell's box is larger, the cylinder's, and not to the plane the touching
lane leaned toward.

**Candidates, none tried:** the distance lane's split choice where the
pair was last split leaning to one side (it reads both boxes and has no
failed side of its own, but the touching lane's last `refine` names
the cell that still holds the arc); the axis a one-sided split halves taken from
what the failed reading needs (the gap between the shared edge and the
wall beside it lies across one chart axis), the item's other half that
this unit left; a depth floor per cell rather than per pair; or a reading
of the plane's cell at the line with the arc in reach (EMBEDCORNER's
converging walls read it now, but by the arc, naming no zero).

## 2026-12-03: held at both scalars with the cylinder window (EMBEDSMOOTH lane cylinder-window)

Branch `embedsmooth/cylinder-window` against main `c28e51f7c3`,
release. The strip's cylinder `33v1` now starts the walk at the
azimuth its boundary spans, a quarter turn, rather than the whole turn
(`clearance::window_of`, `cover::bounded_chart_window`), so it
needs about two fewer halvings in `u` before it certifies against the
plane. `discharged / splits`, main → here:

| pose | main | here |
|---|---|---|
| `f64` as built | `Embedded` 6,549 / 6,406 | `Embedded` 5,802 / 5,670 |
| `f64` turned, and 100 out | `Embedded` 9,931 / 9,746 | `Embedded` 6,163 / 5,994 |
| `Interval` as built | `Embedded` 8,641 / 8,498 | `Embedded` 6,454 / 6,322 |
| `Interval` turned, and 100 out | `Budget(Depth)` `1v1 × 33v1`, 11,755 / 11,854 | `Embedded` 6,163 / 5,994 |

At `1e-6` every `Interval` pose holds too (6,462 / 6,330 as built,
6,171 / 6,002 turned), where main reached the floor as built; at
`1e-12` every pose holds on both. The suite row no longer pins a
refusal and asserts `Embedded` in the four rigid poses at both scalars.

The depth, measured by the review on this branch (an `eprintln` of
`deepest` at `Sweep::run`'s `walk(..)` call; the pair is not
isolated, so this is the deepest visit of the whole query, out of a
floor of 40):

| pose | main | here |
|---|---|---|
| as built and non-dyadic | 39 | 37 |
| turned, and turned and 100 out | 40 | 38 |

The figures are the same at `f64` and `Interval`. The mechanism this
row names (a pair's depth counts both cells' halvings, and the plane
needs about 22) is unchanged. What moved is the cylinder's share, and
the window saves the two levels the table shows.

## 2026-12-03: re-banded P2 (EMBEDSMOOTH orchestrator)

With PR 8114 (a cylinder's window ends where the face does) the holed plate holds in every rigid pose at both scalars at the default ε, deciding at depth 37–38 of 40 (the table above). No body refuses here now; what is left is a 2–3-level margin on the same mechanism, so the row is no longer a valid body refused (P0) but a fragility of the walk's depth accounting.

## 2026-12-10: the pair is a tangent seam; parked on the P0 (EMBEDSMOOTH lane holed-plate)

This was read from the code, without a trace. The test fillets every edge at 0.05. The top edge's fillet is a cylinder of radius 0.05 with its axis at x = 0.95, z = 0.45. It is tangent to the top plane z = 0.5 along x = 0.95: the shared edge `69v1` between the plane `1v1` and the cylinder `33v1`. So this pair has the shape of `no-first-order-separator-parts-a-tangent-seam-ruling-at-any-depth`.

It differs from that row's witnesses in one way: it never refuses. It is Embedded in every rigid pose at both scalars, at depth 37–38 of 40. Its depth has two parts:
- The plane's cell halves about 22 times before its ball loses the hole's fillet arc, which ends 1e-3 short of the seam.
- The cylinder's cell halves 14–16 times.

**Owed once the P0 lands:** measure this pair's deepest visit with the seam reading and without it.
- If the depth drops, this row closes with the P0.
- If it stays at 37–38, the depth accounting is a second mechanism, and this row is unparked as separate work.

## 2026-12-10 — re-measured under the per-cell depth floor (EMBEDCONE, PR 8930)

Evidence only; the status is EMBEDSMOOTH's. PR 8930 reads the walk's
depth floor per cell, on area (`clearance::below_floor`: a split is
refused once one cell would fall below `2^-40` of its window). The
plane cell's roughly 22 halvings and the cylinder's roughly 16 no
longer share one count of 40: each has 40 of its own.

`a_hole_a_millimetre_from_a_fillet_strip_is_embedded_in_every_pose` was
run with the gate-log harness, main `e64620a035` against PR 8930's head
(runs 48668932346 and 48668721177). At the default ε it reads
`Embedded` in every pose at both scalars, and its receipts are
identical on both trees: gate asks 14,116 splits at `f64` and 14,981 at
`Interval`, door asks 13,946 and 14,910.

At ε `1e-6` it also passes:
- main with `LEAN` 2 (run 48661072721) and with `LEAN` 1.5 (48660951003);
- the head with `LEAN` 2 (48669027520), 1.5 (48668984609) and 1.0
  (48671303146).

The depth floor this row names no longer binds the pair.

## 2026-12-10: decided at depth 14 to 17 with the seam read at second order (EMBEDSMOOTH lane tangent-seam)

The line `69v1` is a tangent seam. On `embedsmooth/tangent-seam` (PR
8900), main `208b70aec4` merged, release, the pair's deepest visit with
the seam reading off is 37 (as built, non-dyadic) and 38 (turned,
turned and 100 out) at both scalars; with it on, 14 and 17. Receipts
and the table are in
`no-first-order-separator-parts-a-tangent-seam-ruling-at-any-depth`'s
2026-12-10 section. Every pose is Embedded either way.

