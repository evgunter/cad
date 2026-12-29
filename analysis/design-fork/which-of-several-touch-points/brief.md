# Design question: the name of a point where two surfaces touch, when they touch at more than one

You are one of several designers weighing this independently. Read `docs/prompts/designer.md` in full first: it is binding. Then `CLAUDE.md`, `docs/DESIGN.md`, `docs/prompts/ev-pr.md`, and `crates/editor-core/src/names/README.md` (N1, N2 and what follows).

You have a read-only job. Read the tree at `/root/.local/share/cad-work/orch` (main of today; do not change it, build in it or switch its branch). Don't run builds: this machine is short of memory. Read code by `grep` on the paths you need, never repository-wide history searches without a path. Post nothing on GitHub and push nothing. If you happen on another designer's report, don't open it.

## The setting

A selection in a document is kept as a *name*: a statement about the features that made the thing, not an index or a coordinate. After an edit, the name is looked up in the new body. The project's aim is that a selection either still means the thing that the user picked, or says loudly that it doesn't. N2 gives the names of vertices: an operand's own vertex keeps its name; one line meeting one face is a `Crossing` with its sense; two or more lines meeting is an `EdgeCrossing`.

## The problem

Two round rods of equal radius whose axes cross at a right angle, intersected. The two walls touch at two points, one on each side along the common normal of the axes. Each of the four seams of the result runs through both points. So N2 says the same thing of both: "where these seams of these two walls meet".

What happens (rods of radius 0.6, turned about their own axes by the angles given; a round wall is stored with edges along it, and the turn says where they lie):

- On main of 2026-12-29 the intersect refuses as a kernel bug in the pose that a document has when nobody turns anything (0,0), and in 0,45; 0,90; 180,0; 90,90. In 1,0; 45,0; 89,0; 90,0; 45,45; 90,45; 20,70 it builds.
- A PR on its way (12230) ends the refusal: both points carry the one name and *tie*, which is what the kernel does for any two vertices with one name. Whoever selects one is told that it is one of two. Take that as landed.

What is left open:

1. A user can't select one of the two points at all, in the plainest pose of two plain parts.
2. By reading (being measured on main now): a third member, a block, cuts one of the points off. The name of the one that is left is then carried by one vertex, so it is untied, and a selection of it holds. Move the block to the other side: the other point is left, with the same name. The selection has moved to another point and nothing said so.

The same happens wherever two surfaces touch at several points: equal cones or a cone and a rod with crossing axes; a ring (torus) cut by the plane that touches it at two points. Say which other pairs of the kernel's surfaces can do it, and whether three surfaces can meet at several points with the same fault.

## The question

What should the name of such a point say, and what should happen where it can't tell one point from another? Look beyond the rods: the part of the code or of the naming rules that this is evidence of is yours to find.

Work each candidate through these, saying what a selection of one point does in each:
- both orders of the members; the two rods in one intersect, and one after the other;
- one rod turned about its own axis; one whose circle is drawn in two unequal arcs (so that one point has an edge of the wall through it and the other has none), at 0° and turned by 80°; a rod united from two halves; a rod drawn in three or four arcs;
- one rod's axis tilted a little; one drawn along the opposite direction; the radii made unequal and equal again;
- the block on one side, moved to the other, taken away;
- the ring and the plane; two cones.

## The report

By section 5 of `docs/prompts/designer.md`, at most 150 lines, written to the file named in your instructions. Close with: your answer in one line, one line of argument, your confidence, whether you reject the framing, and whether you propose to change ratified text (then the sentence as it would stand in the names README).
