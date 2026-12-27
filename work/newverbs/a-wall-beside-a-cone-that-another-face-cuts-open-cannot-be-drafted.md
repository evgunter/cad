---
id: a-wall-beside-a-cone-that-another-face-cuts-open-cannot-be-drafted
kind: issue
title: A wall that crosses a cone refuses at every angle where another face cuts that cone in a hyperbola
status: open
opened: 2026-12-27
priority: P1
cost: M
---


`topo::draft_faces` refuses a plane wall across a cone where the cone also
meets a face that holds in an open curve: a conical groove in the top that
runs out through the wall, or a conical hole through the wall that breaks
out of the top. The body is sound, and it is refused at every angle, down
to a hundredth of a degree. Two refusals come:

- **"a corner moves past the end of the curve of an edge"**, where the
  wall's corner on the open edge moves out. The boolean makes that edge an
  arc of the hyperbola over the parts' region
  (`geom_brep::ConicBranch::arc_over`), which ends about where the old
  corner was, so the corner has nowhere to go. It offers drafting first,
  which works;
- **`InterferenceUncertified`** between the cone and the face that cuts it,
  two faces that both hold. `stood_apart` (`crates/topo/src/draft.rs`)
  shows a pair clear of the turn by its one closed conic, or by a flat
  face's outline. This curve is not closed, and the outline of the top
  touches the wall, so the clearance engine is asked, and does not decide
  two faces that meet along an edge at a shallow angle. **The advice is
  wrong**: it offers an angle nearer to zero, and that fails too.

The way through today is to draft first and to cut the cone afterwards.

What it needs is the longer arc for the first, and for the second a
reading of the open curve in `stood_apart`: the pair meets in one branch,
or two, and where the walls' planes are clear of it, or of all of it
outside the edge, neither face gained a point of the other. Until then the
second refusal should offer drafting first.

It is P1 since a countersunk or conical groove in a top face that a drafted
side cuts is an ordinary part, and since the advice does not work. The
reading of PR 11527 found it: 30 conical grooves of 420 random parts, all
refused. The wall's own open cut of a cone is
`work/newverbs/a-drafted-wall-cannot-cut-a-cone-in-an-open-curve.md`.
