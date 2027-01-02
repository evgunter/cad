---
id: a-face-hinged-on-the-plane-along-a-side-refuses-on-consecutive-on-sectors
kind: issue
title: A body lying wholly below the split plane and touching it along a side of a face tilted off it refuses on ConsecutiveOnSectors, where the level pose answers whole below
status: closed
opened: 2026-11-30
closed: 2026-12-28
pr: 11970
priority: P2
cost: M
---


Found by the first review of PR 7931 (ONEROUND's `a-whole-face-verdict-is-minted-only-from-the-face`), finding m-6, on its probe `probe_hinged_slabs`; pinned by `crates/topo/tests/a_definite_sign_over_a_face_is_levered_past_its_displacement_arm.rs`, `a_strip_within_the_band_of_the_plane_over_its_whole_top_is_whole` (the "slab 2 × 100" pose). Base and head read alike.

A slab whose top face (`z = 1`) is 2 along a side and 100 deep, with a vertex in the middle of that side (the side bent in 1/100 there, so the corner is cut at a divider). The split plane is hinged on the side through that vertex and turned `k·ε` per unit of depth.

- `k = 0`: `Ok(above Empty, below Body)`. The top lies in the plane and the body is whole below.
- `k = ±0.5`: `Reduce(ConsecutiveOnSectors)` at the middle vertex. The face stands `50ε` off the plane at depth 100, so rule (a) reads it oblique and reclassifies nothing; the side's two edges and the divider all read On (the divider's rise is `0.5ε` at its reach of 1), and `rules::apply_rule_b` refuses two consecutive On entries.

For one sign of `k` the body lies wholly below the plane and touches it along the side line alone: the answer is the level pose's, "whole below". For the other the plane cuts a wedge `50ε` thick at its far end off the top. Either has an answer; the split gives neither.

The cause is in rule (b)'s reading of the star, not in rule (a)'s verdict (which is right here: the face is not in the plane): a divider On at its own reach between two On edges of a face that is definitely clear of the plane has nowhere to go in the table (`splitting/rules.rs`, module docs, "no consecutive ONs"). The walk reads the divider at the corner's arm; the face's side past that arm is what would class it.

On a strip 100 along the side and 1 deep the same refusal appears at `k = ±0.5` with every point of the face within `0.5ε` of the plane, where rule (a)'s oblique is itself wrong: that half is `work/lever/a-definite-sign-over-a-face-is-levered-past-its-displacement-arm.md`.

**Half answered (2026-12-29).** The split now answers a body that is nowhere past the plane before it reads a star, so the slab under a plane that rises off it, and the strip under either turn, are whole below. What is left is the other sign on the slab: the plane cuts a wedge `50ε` thick at its far end off the top, and the split refuses `ConsecutiveOnSectors` at the middle vertex.

**Answered (2027-01-02, PR 11970).** The split cuts no corner: a corner whose edges both leave along a plane that
its face is read clear of is read across, at the face's reach. The split then refused in the join, which asked
whether the top face crosses the plane by the tilt over the 2 between the section's ends there, and paired none. It
asks it over the face now, as rule (a) does. The plane cuts off a wedge of `θ·100²·2/2` in volume, and both sides have theirs.
