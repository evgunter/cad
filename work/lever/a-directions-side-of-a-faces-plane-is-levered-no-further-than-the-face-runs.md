---
id: a-directions-side-of-a-faces-plane-is-levered-no-further-than-the-face-runs
kind: unit
title: A direction's side of a face's plane is levered at the lesser of its extent and the face's along it, unless its foot lies decidedly outside the face (PR 8972's decision 2)
status: open
opened: 2026-12-16
priority: P2
cost: M
refs: [8972, 8333, what-a-direction-drawn-inside-a-sector-is-levered-at]
---

**Approved by Ev on PR 8972** (decision 2): "sounds good also (assuming that you're proposing this because the current state is unsound?)" on 2026-12-12, then "looks good!" on 2026-12-16, after the orchestrator answered that the code is unsound here in the sense the band is for.

**The sentence it adds** to `crates/geom-core/README.md`'s "Float rounding", beside the consumed extent's sub-points (it lands with this unit's code, not before): "A verdict on a direction's side of a face's plane is levered at the lesser of the direction's extent and the face's along it, unless the direction's foot on the plane lies decidedly outside the face, where it keeps its own."

**Why.** Today one direction against one face can be read "off this face's plane" at the direction's own extent (1.6 m) and "inside this face" at 0.3 m: two extents for one question, and a crossing counted on a reading taken past the face's end. The approved text says a lever is "no longer than the site's own measure of it". A face moved by less than the band at its far end can hold the direction. Geometrically, only the wall fixes its own plane.

**What it newly refuses, to be counted, not assumed:** an edge lying over a face, within the band of it along the face's whole run, and off its plane only past the face's end. The example is a 0.3 m edge running up a wall 0.1 mm tall, its tip under 30 µm off the wall. One reviewer's hand arithmetic puts the refused lifts at about 1e-8 to 2.7e-8 m on its body. Nothing is built. The unit counts base against head at the default ε, 1e-12 and 1e-6. Any class it would refuse that someone is likely to write naturally goes back to Ev before it lands (Ev, PR 8299).

**Waits on PR 8333** (`the-links-cone-takes-the-departure-record`), which rewrites the same verdicts on a drawn direction and is in review. The designers' sections on PR 8972 and its ruling row `what-a-direction-drawn-inside-a-sector-is-levered-at` hold the rounds.

- 2026-12-22: moved from ONEROUND (`work/oneround/`) to LEVER by `git mv`, id unchanged, when ONEROUND split along its question (Ev, in chat, 2026-12-22).

**A body it would answer** (U2a, 2026-12-19): the strip 100 × 1 hinged on its long side through a vertex bent in by 0.01, the split plane turned `±0.05ε` per unit of depth (`crates/topo/tests/a_definite_sign_over_a_face_is_levered_past_its_displacement_arm.rs`, `a_strip_within_the_band_of_the_plane_over_its_whole_top_splits_in_the_plane`). Since U2a the top reads in the plane (an `AllZero` over its region), and the split refuses `SliverSector` at `enters_material`: the divider the star cuts the top's wide corner at is read off the plane at the corner's arm (`0.05ε × 50`), where the top runs 1 along it. At ε 1e-9, 1e-12 and 1e-6.
- 2026-12-22, evidence from `a-gathered-cones-tie-is-charged-per-pair-and-a-reach-re-read-at-another-apex-widens`: **the same lever on the Boolean's gathered cone, counted.** Random orthogonal corners, one or two standing up to 3e-7 m off the vertex's point, their edges and the probe 1e-6 m to 10 m long (log-uniform), the probe within a few ties of a face or an edge, `K = 1.4`, slack twice the tie (60,000 draws a row). Every class the cone decided was the true one at the probe's own far end. At the end of the shortest ray of all, where the probe and every face still run, 2,842 of 51,178 decided classes (one corner) and 3,836 of 51,122 (two) were not, each by a point at most one tie deep. The Boolean's ties are within the band's `zero`, so there such a class is off by less than the band and never decidedly opposite. No slack removes it: a side is read at the probe's own extent however short the face. `vtxfac::tests::two_cubes_an_edge_off_a_long_edge_is_read_beside_a_short_one` pins today's lever.

**The split answers that body by another door** (2026-12-23): a bound beside a face proved in the plane is on it by the face's claim, asked ahead of the bound's own side, so the strip lands whole below at `±0.05ε` too. The unit's own question stands for a direction against a face no such claim holds of.
