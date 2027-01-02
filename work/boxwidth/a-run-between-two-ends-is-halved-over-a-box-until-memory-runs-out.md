---
id: a-run-between-two-ends-is-halved-over-a-box-until-memory-runs-out
kind: issue
title: A run between two ends, neither read off, is halved over a box until memory runs out, where giving the leaf up would do
status: open
opened: 2026-12-27
priority: P1
cost: M
---

Two bisections over a box build an exact form for every piece they read and keep it, and halve on where the box is
what is wide and not the piece. A leaf that such a reading cannot settle is better refused at once and split.

**Measured** at ε 1e-9, `Sym<Interval>`, release, a drive of one leaf, under a limit of 4.6 GB on the address space. The ball
has radius 1, its centre at the origin. What passes through it lies along x, 3 long, its axis 0.3 above the centre.

| pose | on | box | ends |
|---|---|---|---|
| the ball and a square tube, 0.4 outside, the half side of its bore boxed about 0.1; −, ∩ and ∪ | main `6526a75adc7` | ±1e-3 | refused in 1.9 s, `SectionSiteRead::SiteFootAlong` |
| the same | that main with the closed forms of an arcsine | ±1e-3 | out of memory after 94 to 98 s |
| the ball and a rod of radius 0.25, its height boxed about 0.3; −, ∩ and ∪ | main `6526a75adc7` | ±1e-3 | out of memory after 36 s |
| the same | with the closed forms | ±1e-3 | out of memory after 37 to 38 s |

**At ±1e-6 the tube's walk is most of what main spends** (the same main and limits, 120 s allowed a case). Six families, the tube's axis at 0.3
off the ball's seam, through its middle, and 0.3 over it, the height boxed or the bore; −, ∩ and ∪ alike, and all refused on main:

| | off seam, height | off seam, bore | mid, height | mid, bore | high, height | high, bore |
|---|---|---|---|---|---|---|
| main, one drive | 27 s | 58 s | 96 s | 38 s | 57 s | 58 s |
| with the closed forms | past 120 s | past 120 s | past 120 s | past 120 s | past 120 s | past 120 s |

Samples of five of the six on each side (not the bore off the seam), 3 to 7 a run, are in `cross::place_by_runs` under the island reading, all but one, most
of them in `between_ends`. With the closed forms the same steps carry longer forms, and the samples stand in the ring's `gcd` and in the
minting of roots.

**Where each goes**, by stack samples, five of the tube's and three of the rod's:

- **The tube, all five**: `ChordJoiner::rehome_rings` → `side_by_paths` → `IslandReading::read` → `path_parity` → `plane_roots` →
  `cross::place_by_runs` → `carrier_distance::reading` → `between_ends` → `bisect::walk`, each time inside one symbolic discharge. It grew by
  about 45 MB a second.
- **The rod, two of three** (the first fell before it, in the `f64` build): `read_vertex_on_face` → `departure_code` →
  `carrier_distance::departure` → `cross` → `conic_quadric_method` → `conic_distance::walk` → `certified_subdivision_past` → `bisect::bisect`,
  inside the read door.

**Two balls that overlap do it too** (seed 9 of the draw in `four-drawn-booleans-leaves-part-from-their-nominals-with-nothing-open`:
radius a half each, one slid along x, ∩, one leaf at 39e22452236, `Sym<Interval>`): not ended after 40 min at ±1.6e-6, nor after 40 s at ±1e-7 and
at ±1e-9, and at ±1e-5 refused in 1 s with 132 readings open. It held about 1 GB. Six stack samples of six are in `sectors::departure_side` →
`carrier_distance::departure` → `clear_first` → `first_harmonic` → `graze_window` → `reaches`, in `place_root_by` or `between_ends`.
With the run read at its crests (main `40e75d6d41c`) it had not ended after 25 min at ±1.6e-6 either, at 1 GB. Four samples of four were in
`departure` → `clear_first` → `first_harmonic` → `roots::rounded_readings`, and none in `graze_window`.

**What else the closed forms cost**, so that it is registered in one place (one leaf, release, main `883445cd422` against `da553cfe61`; the review's are its
own, at opt-level 1 on `5a7becb0bc`): the flared rod where main certifies it 16.2 → 18.2 s (`the-wide-ring-attempt-asks-again-what-no-fold-of-an-arcsine-proves`);
a plate with a filleted corner less a bar, ±1e-6, 1.19 → 1.32 s (the review's); `hollow_tube_elbow` 3.14 → 3.21 s, `hollow_tube_ring` 2.22 → 2.27 s; and the
other way `die_composed` 14.8 → 9.3 s, `die_fillet` 14.1 → 11.0 s.

**Read, and not counted.** `carrier_distance::walk_pieces` cuts every piece it does not settle, level by level, and stops only where its
count is spent. A piece's distance is as wide as the box makes it at its middle, however short the piece. That the closed forms take the
tube past `SiteFootAlong` to a walk main never starts is inferred from the two ends. What the tube costs past this walk
has its own row, `a-square-tube-through-a-ball-is-refused-minutes-later-with-the-closed-forms`.

**The tube's half is done** (2026-12-27): a conic's run on a plane is read at its highest and lowest points
(`carrier_distance::at_the_crests`) and not in pieces. Measured on the folds' head before its review (`5a7becb0bc`), −, under 4.6 GB,
seconds of one of the drive's two builds:

| pose | main `883445cd422` | the folds | the folds and the crests, as differences | and without a difference |
|---|---|---|---|---|
| off seam, bore ±1e-3 | refused, 0.7 | out of memory, 94 to 98 of the run | refused, 79 | refused, 81 |
| off seam, height ±1e-6 | refused, 41 | refused, 416 | refused, 168 | refused, 192 |
| mid, bore ±1e-6 | refused, 64 | refused, 522 | refused, 131 | refused, 142 |

What is left of the tube's time is in no one walk, and is `a-square-tube-through-a-ball-is-refused-minutes-later-with-the-closed-forms`.
What the crests lose to the walk of the pieces, over a box alone, is `a-conics-run-off-a-plane-that-tilts-through-level-is-left-open`.
**The rod's half is open**: `conic_distance::walk` is not touched.

**What such a walk wants**: to stop where halving cannot help, a piece whose own reach is already less than the width that its middle reads
over the box; and to drop a piece's forms with the piece. The first has been done for two others
(`a-search-past-a-shared-end-cuts-one-piece-thousands-of-times-over-a-box`, `an-edge-refused-on-its-spline-wall-is-then-walked-for-gigabytes-over-a-box`).

**Done** when the ball and the rod end at ±1e-3, and the two balls at ±1.6e-6, in seconds within 1 GB, refused or not, and no pair that the walk settles today is lost.
