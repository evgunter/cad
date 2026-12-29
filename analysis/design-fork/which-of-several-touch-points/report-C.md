# Report C: the name of a point where two surfaces touch

## Recommendation

**Name a touch point for what of each operand passes through it (its vertex, else its edge, else its
face, each by the operand's own name), and never for the lines that the result draws there.** The lines
of the result are the same at both points in every pose; the operand cells at the two points mostly are
not. Where the cells are the same too, the two points are one name: a tie while both are in the body,
and what is left of the touch when one is (N1's rule for a trimmed face and a shortened edge). I would
not make such a lone point refuse, and I would not add a handedness to the name. Confidence: likely.

*Cell*: a vertex, edge or face of an operand, by that operand's name. *Lune*: one of the result's four
faces, two on each rod's wall. *Residue*: two touch points in the same cell of each operand.

## Premise check (corrections first)

1. **The brief's "after 12230" is not what the PR's body says.** In 0,0 and in 0,45; 0,90; 180,0; 1,0;
   45,0; 89,0; 90,0 it gives each point its own name, by the rod's edge that touches there. It ties
   only 90,90; 45,45; 90,45; 20,70. So issue 1 is about turned poses. (Read, not run.)
2. **Nothing in the finished body's incidence can tell the points apart** (sure; geometry). The result
   has four lunes and four seams, and every seam runs from one point to the other, in every pose.
   Mirroring in the plane of the axes swaps the points and keeps each lune. So a name read off the
   result's lines (`RoleSeg::Seam`'s "seam junction", `Flush` in `names/emit_union.rs`) is the same at
   both. What differs is which cells of the operands a point lies in, and the handedness of the lunes.
3. **The tie at 45,45 is made by N3, not by the geometry** (likely; from the tracker row's reading of
   `Parents::cited`). There one point lies inside arc 0 of each circle and the other inside arc 1. The
   names tie because a seam's side is the *merged* lune (N3), and both lunes of a rod are
   `Merged{arc 0, arc 1}`. The operands tell the points apart, and the name discards it.
4. **Fault 2 is not about touch points.** Every tie becomes a strict row when its siblings are cut
   away (`defer::mint_into`, `insert_candidates_ref`, `NameTable::project`: "one survivor is
   `Unique`"); the candidate's number is kept and nothing reads it at resolution. N4 says the same of
   an edge as a rule: its name "denotes the one that is left", whichever stretch that is. So what a
   lone candidate does is one question for ties, edges and faces, answered once below.

**What the issue is evidence of.** N2 names a met vertex in three cases (an operand's vertex; a line
and a face; two lines) and has none for *a face and a face*. That case fell through to the junction of
the result's seams, a statement about how the result is drawn (`[intrinsic.contingent]`). PR 12230
patches one part of it (an operand edge through the point) behind a gate, "two surfaces at the vertex".

## The rule, as a final state

A vertex that arises where operands meet is named for the lowest cell of each operand through the
point:

| At the point, operand A has / B has | Name | Today |
|---|---|---|
| a vertex | the vertex's own name | same |
| an edge / a face | `Crossing(edge, face, sense)`, sense `Outside` at a touch | same where the edge survives; PR 12230 where it does not, gated |
| an edge / an edge | `EdgeCrossing` | same |
| a face / a face | the two faces, as a set (the vertex form of `Seam {a, b}`, which `role.rs` already documents as "A vertex is face × face") | the run of result seams |

- **Each cell is cited by the operand's own name**, an arc's wall and not the merged lune. A point
  lies in one constituent; a seam runs along several, which is N3's reason and does not reach a point.
- **It is stated always**, whether or not the faces touch elsewhere, so a twin that comes or goes
  renames nothing (NS3; the borders log's decision of 12-29 for the edge form, extended).
- The face a `Crossing` cites at a touch is likewise the other operand's cell at the point. That
  answers both rows PR 12230 files: the three-arc refusal ("one edge line meeting several faces": it
  cites the one constituent at the point, not a lune) and the rod of two halves (below).
- No sense, direction, order or count is read: only descent. The kernel must say which faces a touch
  vertex was born on (NS5); I did not check that its record does (unsure).

**What a selection of one point does** (rods A along z, B along y; P and Q the two points):

| Case | Result |
|---|---|
| Both member orders; one intersect or one after the other; a third member in any fold order | Same name: a set of operand cells, passed on (N1). |
| A circle in two equal arcs, any turn of either rod | Always two names: antipodal points are in different arcs, or on the two cuts. No tie in any pose of two plain rods. |
| A rod turned about its own axis | The name holds between cuts. When a cut passes the point it changes form and the selection is `Vanished`, with the new name offered. Turned half a turn against a one-face partner, the name is at the other side: it went round with the arc it cites, which is covariant and right. |
| Two unequal arcs, one point on a cut | `Crossing(cut, face)` and `{big arc, face}`: two names. Turned so both lie inside the big arc: residue if B's cells agree too, else two names. |
| A rod united from two halves | The joints are one line, so the edge does not tell; B's cell at each point does, at 0,45 and 0,0. Against a one-face partner: residue. |
| Three or four arcs | Three: always different cells. Four: different arcs or different cuts. No refusal: the name cites no lune. |
| Axis tilted, axes still crossing | Same cells, same names. Axes made skew: the touch is gone, `Vanished`. |
| Drawn along the opposite direction | Unchanged; no direction is read. |
| Radii unequal, then equal | `Vanished`, then the same names at the same points. |
| Block on one side; moved; taken away | P keeps its name. Moved: the body holds Q under Q's name, and P's selection is `Vanished` with Q offered. Away: both, each named. |
| Ring and plane; two cones | A ring revolved from a two-arc circle: the points are in different bands, two names. A one-face torus or cone wall: residue. |

## The residue: same cell of each operand

It is reachable: a wall of one arc (`ellipse`, a full revolve), a 280° arc holding both points, a
one-face torus against a plane. There the name is `{face, face}` at both points. **Kept as today**:
both present tie and a selection is `Ambiguous`; one present resolves, and follows a moved block.

That is right and no silent fault (likely). The name says "where this face touches that one", and it
is true of the point that is there. With one-face walls, the document with the block on the far side
is the mirror image of the first, and the selection lands on the mirror image of the point, which is
what covariance asks. It is N1's promise, "what is left of it in one piece". The user never picked
"P and not Q", since no feature says which is which. A slow drag of the block passes through a body
with both points (`Ambiguous`) or neither (`Vanished`); only a jump is silent, as for an edge.

## Alternatives, and why each lost

- **A. PR 12230 as it stands** (edge through the point, else tie by the result's seams). Loses the
  constituent, so plain rods tie in turned poses, and a lone point there follows the block between two
  points that the operands do tell apart. Its two-surface gate guards a test suite and is no rule.
- **B. Once a tie, always a tie**: a lone candidate stays `Ambiguous`. Loud, but it refuses every
  selection of a point that is alone in its body and has one meaning. In one n-ary intersect the twin
  is in no body, so the tie would be read from the members' pairwise meet. It contradicts N4's "denotes
  the one that is left" unless edges and faces change with it. Coherent, ranked second; if Ev wants it,
  it is a ruling on N1/N4 as a whole. Easy to move to later: it only turns answers into refusals.
- **C. Handedness**: the order of the four lunes round the point, seen from outside, differs in every
  pose. It needs both rods' lunes to have different names, and lunes tie exactly in the residue, so it
  adds almost nothing. A handedness from stored directions needs an order of two set members, means
  nothing on a sphere or a spline wall, and flips in silence when a rod is drawn the other way.
- **D. A candidate's number, or a picked coordinate, in the selection**: storage order and a float.

## Which surfaces can do it

Two surfaces at several isolated points (likely; geometry, not the kernel's doors): cylinder–cylinder
of equal radii with crossing axes at any angle; cylinder–cone and cone–cone that share an inscribed
sphere; plane–torus (the bitangent plane); sphere–torus; cylinder–torus, cone–torus, torus–torus;
any against a spline wall. Not a plane or a sphere against a plane, sphere, cylinder or cone.

Three surfaces: yes, with the same narrowing (likely; by reading). Three equal rods on three axes meet
at eight points. With one-face walls all eight are one `EdgeCrossing` run and tie, and a block that
leaves one unties it; with two-arc walls the cell rule tells all eight. No rule of their own is needed.

## Ratified text

N2, Vertices: one bullet, replacing PR 12230's three sentences. N3's sentence on a seam's side stands;
I read its reason as not reaching a point, and did not check its provenance. As it would stand:

> - **Where a face of one operand touches a face of another at a point, the vertex is those two
>   faces**, each by the name that its own operand gives it, and not by a merged face of the result: a
>   point lies in one face of each, whatever the result draws through it. Where an edge of either
>   operand runs through the point, the edge is cited in the face's place, as a `Crossing` or an
>   `EdgeCrossing`, though no edge of the result runs along it. The name is the same whether or not
>   the two touch elsewhere. Points that it does not tell apart tie, and one that is alone in the body
>   is what is left of the touch (N1).

## For the orchestrator

- **Unchecked**: that the kernel's birth record gives a touch vertex its two operand faces; that a
  narrowed tie resolves at N5 (read in `table.rs` and `defer.rs`, not `resolve/`); why lunes tie.
  **Assumed**: a `circle` sweeps to two named walls with two named cuts. Nothing was built or run.
- **Worth measuring before the PR to Ev**: fault 2 on a turned pose (45,45 with a block), and the same
  edit on a shortened edge, so that Ev sees the two side by side.
- Off the question, unchecked: if drawing a rod the other way reverses its stored edges, `Enters` and
  `Leaves` swap between an edge's two crossings of one face, in silence. BORDERS's if so.

## Closing

- **Answer**: name the point for the operand cells through it (vertex, else edge, else face, by the
  operand's own names); what that does not tell apart ties, and a lone one resolves as what is left.
- **Argument**: the result's lines are identical at both points by symmetry, so only the operands can
  tell them, and they do in every pose of two plain rods.
- **Confidence**: likely (sure on the geometry, unsure on the kernel's record).
- **Framing**: rejected in part. Fault 2 is the rule for any narrowed tie and any shortened edge, and
  the tie in turned poses comes from citing merged faces.
- **Ratified text**: changed, N2 Vertices, the bullet above.
