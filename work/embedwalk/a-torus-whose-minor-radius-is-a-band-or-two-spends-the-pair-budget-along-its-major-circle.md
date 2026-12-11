---
id: a-torus-whose-minor-radius-is-a-band-or-two-spends-the-pair-budget-along-its-major-circle
kind: issue
title: A torus whose minor radius is a band or two (the tube wall's thinnest bore) spends the pair budget: cells of its two halves across the tube, each presented by a seam side, are halved along the major circle and no separator parts them
status: open
opened: 2026-12-10
priority: P1
---


## Finding

From EMBEDWALK's second residue trace of
`budget-refusals-on-valid-bodies-at-the-merged-gate` (2026-12-11),
harness `embedwalk/umbrella-trace-2-probe` (MEASUREMENT ONLY; what it
logs is on that row's `## Traced (2026-12-11, …)`). Hosted `probe.yml`
runs 48704418242 and 48707744177 (`sweep`, slow set, default ε).

**The body.** `sweep`
`verbs_tubewall_r2_probes::r2_the_bore_has_a_nonempty_escalating_zone`
builds `tube_along_arc_hollow` (major radius 2, minor 0.5) with the
wall `0.5 − gap`, walking `gap` down through the band. Each wall that
builds leaves a bore, a torus cavity of minor radius `gap`. Two of the
test's 76 asks refuse `Budget(Pairs)` on Torus `1v5` / Torus `2v3`,
the bore's two halves (windows `v ∈ [−5e-8, π + 5e-8]` and
`[−π − 5e-8, 5e-8]`), which share both seam circles (two edges, two
vertices). Receipt: 65,526 splits, 27,575 discharged, 176 certified,
37,960 abandoned. The other 74 asks, wider bores, are `Embedded`.

**What the splits are.** 65,008 of the refusing ask's splits on
`1v5` / `2v3` are departure splits with both sides presented by a seam
side (`torus:P-side`), `refine` `None`; 179 are at `zero_of`'s arm for
two opposite zero sides (`Local(Some(V))`).

**The cell pair at the budget** (depth 27): `1v5`'s cell
`u ∈ [4.82590, 4.82897]` (3.1e-3 rad, about 6e-3 m along the major
circle), `v ∈ [3π/4, π]`; `2v3`'s cell `u ∈ [4.82437, 4.82590]`,
`v ∈ [−3π/4, −π/2]`. Both `Undecided`; each holds both seams in reach
(`Local { edges: [1, 2] }`). The carriers sampled over them come within
`1.06e-8` (the cells' points at `v = π` and `v = −3π/4`, 45° apart
around the tube: a minor radius of about `1.4e-8`). The cells' carrier
hulls part by `+9.8e-9` along the best of the five directions, inside
the band, so the distance test does not discharge them either.

## Reading

The cells are about 6e-3 m long and the tube is about 3e-8 across. Every
cell of one half lies within the tube's width of the other half's
cells at the same azimuth, and no departure separator parts two cells that each hold
an arc of so thin a cross-section. `split_axis`'s metric rule halves the
cell along the major circle, which is the long side in metres. The turn
along `v` in one cell is a quarter turn or less, which is under
`TURN_FLOOR` (0.9 of a quarter turn), so the tube's cross-section is
never cut. The budget runs out while the cells are still a few
millimetres long. This is the thin-tube shape of
`a-thin-torus-whose-halves-share-both-seams-splits-along-its-major-circle-to-the-pair-budget`
(closed by #8769 for a minor radius of `1e-6` in the stored pose) and of
`a-narrow-sector-of-a-thin-tube-holding-both-shared-seams-is-halved-along-its-length`
(closed by #8939), at a minor radius of a band or two. Here both sides
are presented and the walk names no axis.

## Not determined

- Whether any cell size parts these pairs, that is whether a torus
  whose minor radius is about the escalation threshold is valid by
  `[topology.tiers]`. The door builds it (the test's `build` zone).
- The bore's exact minor radius at the two refusing asks (the test
  walks `gap` by `1/1.2` and does not log it).
