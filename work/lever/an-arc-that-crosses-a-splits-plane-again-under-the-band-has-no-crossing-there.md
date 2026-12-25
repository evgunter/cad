---
id: an-arc-that-crosses-a-splits-plane-again-under-the-band-has-no-crossing-there
kind: issue
title: split: a flat running nearly tangent into a wide wall refuses, since the wall's arc crosses the plane again under ε high and no crossing is read there
status: open
opened: 2026-12-23
priority: P3
cost: M
---


Found by the review of PR 10108 as a refusal at the join; located by the
split's knife-edge unit (`lever/split-face`), 2026-12-23.

**The body.** A bar 1.4 long, 2 high and 1 deep. Its top is flat over
`x ∈ [0, 1]` at `y = 1` and runs on into a cylinder wall of radius 1, whose
arc bows `0.2ε` off its chord over the first `w ≈ 4e-5` (at ε = 1e-9), up or
down, and then leaves the plane for good: at the bar's end it stands 0.083
off. Cut by the plane of the flat, or by that plane turned `0.3ε` about the
edge, under either normal. The fixture is
`crates/sweep/tests/a_face_in_the_split_plane_goes_with_its_material_whatever_its_kind.rs`,
`a_flat_running_nearly_tangent_into_a_wide_wall_is_refused_at_the_vertex`.

**What happens.** The arc meets the plane at the vertex and again `w` along.
Between the two it is under ε off the plane, so the curve × plane reading
answers one touch, owned by the arc's end, and `insert_crossings`
(`crates/topo/src/splitting/classify.rs`) puts no vertex at the second
meeting. At the vertex the arc's tangent leaves on one side, at a turn of
`w/2` over the arc's length, decided past the band; its far end stands on
the other. Every crossing is a vertex by then, so the two readings
disagree, and the split refuses
`SectorReading::EdgeEndsAcross`
(`crates/topo/src/splitting/neighborhood.rs`, `classify`). Before that
reading it went on, and refused at `Join` (`DescriptionUncertified`
bulging, `UnpairedLooseEnds` hollow).

**It has an answer.** Bulging, the bar lies on its material's side but for
a bump `0.2ε` high, so it lands whole. Hollow, the wall past `1 + w` stands
over the plane and is a piece of its own.

**Not tried:** taking the far end's side for such an arc. It is decided
past the band, and the arc is within the band wherever it is on the other
side. What that does to the join where the arc's piece starts at the
vertex and not at the second meeting was not looked at.

**How often.** The second review of PR 10639 (2026-12-24) counted this
refusal in 1,710 of 25,274 cuts of its grid at 1e-9. Most were failures of
the join before it, on bored plates cut 1e-6 to 1e-5 rad off the bore's
wall. No cut that landed was lost to it, but a user who turns a cut plane
near a bore meets it often.
