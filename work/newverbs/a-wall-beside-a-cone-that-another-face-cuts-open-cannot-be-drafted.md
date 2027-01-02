---
id: a-wall-beside-a-cone-that-another-face-cuts-open-cannot-be-drafted
kind: issue
title: A wall that crosses a cone refuses to draft outward where another face cuts that cone in a hyperbola
status: open
opened: 2026-12-27
priority: P1
cost: M
---


`topo::draft_faces` drafts a plane wall across a cone that also meets, in an
open curve, a face that holds: a conical groove in the top that runs out
through the wall, or a conical hole that breaks out of the top. It does so
where the wall moves in at the groove. Where it moves out the draft refuses,
at any angle: the edge on the top is an arc of the hyperbola over the parts'
region (`geom_brep::ConicBranch::arc_over`), which ends about where the old
corner was, so the corner has nowhere to go ("a corner moves past the end of
the curve of an edge"). The refusal offers drafting first, which works.

What it needs is the longer arc: the edge on the face that holds read again,
over a region that holds the new corner. An offset of such a wall outward
refuses alike (`ReplaceFaceError::ReanchorPastCarrierEnd`).

**The other refusal that this row held was not met again.** The reading of PR
11527 found 30 conical grooves of 420 random parts all refused, some as
`InterferenceUncertified` between the cone and the face that cuts it, with
advice that did not work. That was before the merge that brought the shared
reading of an open conic. In 54 poses of three grooves since, 36 draft to the
part that cutting after gives, and 18 refuse as above
(`draft_curved_neighbours::a_conical_groove_drafts_where_its_arc_gets_shorter`).
The random parts have not been run again.

It is P1 since a countersunk or conical groove in a top face that a drafted
side cuts is an ordinary part, and an outward draft is half of them. The
wall's own open cut of a cone is
`work/newverbs/a-drafted-wall-cannot-cut-a-cone-in-an-open-curve.md`.
