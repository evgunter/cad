# Report A: the name of a point where two surfaces touch

## Recommendation
**Two decisions. The second is severable.**
1. **Name a touch by where it lies on each part, and not by the seams that run through it.** On each part, the point is
   on one of the part's own edges or inside one of its own faces. N2 already names edge with edge (`EdgeCrossing`) and
   edge with face (`Crossing`). Face with face is missing, and its place is taken by a list of the result's seams. Add
   it as `Touch { faces, side }`. `faces` are the two operand faces that hold the point, each by the name it has in its
   operand. `side` says whether the two bodies lie on the same side of the common tangent plane there, or on opposite
   sides. *Likely.*
2. **A tie stays a tie when a later cut takes the other candidate away.** The name still says no more than "one of the
   two", so a reference to it is `Ambiguous` and says that the other was removed. Today it resolves to whichever is
   left, which is the silent move in the brief's point 2. *Likely on the rule; sure that it is the cause.*

*Principle:* `[intrinsic]` and N0 (a name is decided by what matters to the entity). A seam is what the operation left
around the point. Where the point lies on each part is about the point itself. Decision 2 is `[loud-failure]` and N1
("a name passed on denotes the same entity").

## Corrections to the brief
- **Point 1 is out of date.** PR 12230 as it stands (body and diff read on 12-29) does not tie the points in the default
  pose. It takes a rod's own edge that touches the other rod there as a line of the point, so 0,0; 0,45; 0,90; 180,0;
  1,0; 45,0; 89,0 and 90,0 each give two names. It ties only 90,90; 45,45; 90,45 and 20,70, where no edge runs through
  the points. The user can select in the plainest pose. What is left is the tie elsewhere, and the silent move.
- **"N2 says the same of both" is true of the names built, not of the facts.** At 45,45 one point is inside the wall drawn
  by one half of the circle, and the other is inside the other half's wall. The operand's table has two names for these.
  They are lost because each wall of the result is named `Merged` of both halves (by reading). So the tie breaks NS4:
  something covariant does tell the two apart.
- **The ring.** Its two points differ by `side`. Checked by calculation: with ring radius 3 and tube radius 1, the ring's
  outward normal agrees with the plane's at one touch and opposes it at the other. The kernel does not build this
  section yet: `geom-brep/src/intersect.rs` refuses the bitangent plane, typed. So it tests the design and is no bug.

## What the issue is evidence of
- **N2's vertex rules have no case for two faces.** Two faces share an isolated point only where they touch, so the case
  is rare, and the emitter's fallback (`name_boolean_vertices`, "A seam JUNCTION") covers it with the names of the seams.
  Between two surfaces, seams cross at every touch, so that list says which surfaces meet and never where.
- **Two open rows have this cause.** `a-rod-drawn-in-three-or-four-arcs-…` refuses because two finished faces of one rod
  reach the point and `Crossing` wants one: it asks which. The answer is neither. It is the operand's face that holds
  the point. `a-rod-united-from-two-halves-…` ties because two joints at opposite sides of a rod are read as one line,
  since both lie between the same two walls. N2 already rules on that: what a name cites bare, its entity has alone, and
  otherwise the name says which stretch. So the vertex cites that joint with its ends, and a cut at an end renames it.
- **N4 blesses the silent move.** "An edit that moves the discriminator to another candidate moves the names with their
  roles." The table knows better, since a survivor keeps its candidate number (`Candidate::Of(k)`), and no reader asks.

## The design
**Which cells.** For each operand: an operand vertex at the point names it alone, as now; else the operand edge through
it, with its sense; else the operand face that holds it. The pair is a set, so the members' order says nothing.

**Where it applies.** Where all the faces round the vertex lie on two surfaces, which is 12230's test, and which covers
its edge rule too: the edge rule and `Touch` are one rule. At a point of three surfaces nothing changes.

**Why the operand's face, though N3 says never to cite a retired constituent.** N3's reason is that a seam should keep
its name along a merged face. A seam lies in one finished face on each side. A touch does not: each wall reaches it as
two finished faces and no finished face holds it inside, so the finished body has no single parent to cite.

**What the kernel owes** (NS5). A birth record at each touch: the operand cell that holds it on each side, and the side.
The names must not find it again by a point-in-face test. A touch within the band of an edge refuses, as an edge's
class does today. The side needs no new threshold, since the normals are parallel at a touch.

**Decision 2, exactly.** A name that a table has tied denotes none of its candidates in any table made from it. This holds
for the removal inside one n-ary intersect too, where it is read from the meeting of the *pair* of members and never
from a fold step, or the members' order would decide. A cell that covers every candidate is still one entity, as now.

## What a selection of one touch does
"Drawn" is a rod extruded from `circle`, which has two walls. "Turned" is a rod revolved whole, which has one.

| Case | With both decisions |
|---|---|
| Both orders; in one intersect or one after the other | same name in both orders; told apart in both recipes, which spell the names differently |
| Drawn rod turned | 45 → 46° holds; 0 → 1°: the edge leaves the point, so another name, and the selection fails and says so |
| Drawn rod turned, 45 → 225° in one edit | follows the wall that was picked, to the other side of the space |
| Two unequal arcs, at 0° | one point is on an edge and the other inside a wall: two names |
| Two unequal arcs, at 80° | told apart unless one arc holds both points; then the other rod tells them; a tie if neither does |
| Rod of two halves | walls tell them at 45,45; the joints with their ends tell them at 0,45 |
| Three or four equal arcs | always told apart, since no arc holds two opposite points; the refusal goes |
| Tilt | holds while the axes cross; where they part, the touches are gone: `Vanished`, and in the band a refusal |
| Drawn the other way | extruded backwards, holds; sketch plane reversed, a point on an edge holds and one inside a wall follows the wall |
| Radii unequal, then equal | `Vanished`, then it resolves again |
| Block on one side, moved, taken away | the point that it covers is `Vanished`, and the other keeps its own name |
| Two turned rods, or two whole cones | a tie, where no wall edge runs through a point |
| … and a block over one of them | still refuses, on either side (today: silently moves) |
| A cone and a drawn rod | the rod's two walls tell them apart |
| The ring and the plane | told apart by `side`, always |

**What it leaves.** Two rods that are each one wall tie, away from the wall's own edge. A symmetry that swaps the points
(the mirror in the plane of the two axes) keeps everything that either rod says, so the tie is true. The way through is
in the recipe: draw one circle in two arcs, or turn the wall's edge to the point. The refusal should say so.

## Which other surfaces, and three at once
- **Two isolated touches or more:** cylinder, cone, or one of each, about one common sphere (`side` alike at both); plane
  and torus (`side` differs); sphere and torus (`side` differs in the pose that I worked out); torus with cylinder, cone or
  torus, by symmetry, up to four or more; any spline or loft wall with anything. **At most one:** plane or sphere with plane,
  sphere, cylinder or cone; cylinders of unequal radius. *Likely:* worked by hand from common normals.
- **Three surfaces do it too**, with no touch: a block's face can cut the one seam of two crossing rods at four points. The
  seam's sense (`Enters`, `Leaves`) halves them into two ties of two, and a further cut leaves one in silence. Decision
  2 covers this and every other tie, which is why it should not be a rule about touches. I do not extend decision 1:
  each finished face holds such a point once, so N3's reason stands.

## The other final states
- **The seams' names and a tie (12230 without its edge rule).** Simplest. It ties where the operands tell the points
  apart, against NS4.
- **12230 as it stands: edges only.** It is half of the rule. Whether a point can be selected depends on whether the wall's
  edge happens to run through it, and the arcs' refusal needs its own patch.
- **Say which hand** (going round the vertex from outside, does the first rod's direction turn left or right to the
  second's?). It is the only thing that parts two turned rods. It lost because DESIGN `[determinism.equivariance]` says that
  "a designed rule has no left hand"; because it needs a direction on every surface, which a spline does not have; and
  because drawing a rod the other way would move the selection silently. It can be added later without renaming a
  strict name. Numbering the points is ruled out by `[simple.uniform]`, "nothing is ranked". (A seam's `Through` sense reads loop direction, so it may already be handed. Not checked.)
- **Say what the seams run to** (the block's wall). Loud when the block moves, but a cut far from the point renames it
  (NS3), and two uncut points still tie.
- **For decision 2, let the survivor resolve (today).** *For:* the user can pick the one point in view, and "a tie is
  repaired by a feature that tells the candidates apart". *Against:* removing one does not tell them apart; the name is
  as true of the other, and the next edit shows it. If Ev prefers this, decision 1 still makes drawn rods loud.
- **For decision 2, give the survivor a new name that cites the cut.** The same tool on the other side gives the same
  name, so it is silent again.
*Reversible?* Decision 1 renames touch vertices if undone. Decision 2 changes no name, and can be relaxed freely.

## Ratified text
Changes to N2, N3 and N4 of the names README, and NS2's list of *Met* forms. N4's line on roles came with candidate
identity (PR 3366, "sounds good!"), whose question was how to gather halves of a split, not silent moves. N1's rule
that a name denotes the same entity is the principle to keep. As the sentences would stand:

- **N2, Vertices:** "**A vertex where two surfaces touch is named by the cell of each operand that holds it**, since every
  seam between the two runs through every such point and so tells none from another. Two edges are an `EdgeCrossing`, an
  edge and a face a `Crossing`, and two faces a `Touch`, which also says whether the bodies lie on one side of the
  common tangent plane or on opposite sides. The face is the operand's own, also where the result merged it with others."
- **N3, after "never a retired constituent":** "A touch is no seam: no finished face holds it inside, so it cites the
  operand's face (N2)."
- **N4, in place of "So an edit that moves the discriminator … their roles":** "**A tie outlives its candidates.** Its name
  fits each of them equally, so where a later operation leaves one, a reference to it is still `Ambiguous`, and says that
  the others were removed. What repairs a tie is a feature that gives the candidates names of their own."

## For the orchestrator
- **Can 12230 land?** Yes. Its strict names stay as they are under this design, except where a `Crossing`'s face
  becomes the operand's own (1,0 and the like), and its ties become names. Its README sentence would be replaced.
- **To measure:** the block at 45,45 and with two turned rods; how many existing tests resolve a narrowed tie (decision 2
  breaks each); whether the kernel holds at a touch the operand faces from before the merge.
- **Assumed:** a rod revolved whole is one wall with one edge along it (`crates/sweep/README.md`, "Walls"). I ran no build.
- **Related, not decided here:** `a-boolean-ties-the-two-vertices-of-a-pinch-…` is one point held as two vertices. `Touch`
  does not separate those, and decision 2 applies to them.

## Closing lines
- **Answer:** name a touch by the operand cell that holds it on each part (edge or face) and the side the bodies lie on, and
  keep a tie a tie when a cut removes the other candidate.
- **Argument:** every seam runs through every touch, so seams cannot tell touches apart, while each part's own cells
  usually do; and removing one candidate adds nothing to a name that fits both.
- **Confidence:** likely on both; sure on the two causes.
- **Framing rejected:** in part. The default pose is already selectable under 12230, and the silent move belongs to
  every tie, not to touches.
- **Ratified text changed:** yes, N2, N3 and N4 (sentences above).
