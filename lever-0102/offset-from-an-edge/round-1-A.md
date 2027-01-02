# What an offset is measured from, when that is an edge or a vertex

## Recommendation

**Nothing is measured from an edge or a vertex. What follows `from` is a face, an axis, or a plane. How far an edge or a vertex is from another edge or vertex is a `distance`, between the two as they end, with no sign.** (sure)

| Cells | What says that they touch | The length |
|---|---|---|
| one is a face `f` | `offset(x, from f) = 0`, with `min` or `max` as E3 has it. `x`, the edge or vertex, is always what is measured | `offset(x, from f)` |
| edge, edge | `min distance(e1, e2) = 0` | `min distance(e1, e2)` |
| vertex, edge | `min distance(v, e) = 0` | `min distance(v, e)` |
| vertex, vertex | `distance(v, w) = 0` | `distance(v, w)` |

Three reasons, strongest first:

1. **An edge carried on has no side.** A face carried on divides space, so a height off it has a sign. An edge does not, and its faces only lend it a side where they are flat and meet at a real angle.
2. **Meeting is already the exact statement.** An edge can run through a face, so "they meet" does not tell a touch from a pierce, and the sign is needed. Two edges, or a vertex and either, cannot be pushed through each other while they still meet. Any move off the touch, in or out, makes the distance positive.
3. **Which side the materials lie on is the census's to decide.** topo README C2: "A record licenses a coincidence, and never a side." The author confirms an `unproven-coincidence`, so the assertion should state the coincidence. If the materials overlap at the crossing, the census reports an interference, which this assertion does not quiet.

## Corrections to the premise

- **The question assumes that an edge needs a meaning after `from`.** The PR form gives none (`⟨a⟩` is a "whole plane, axis, cylinder or sphere"). The contact row of `[assertions.quiet]` needs one only because "gap" was replaced by "offset" in it. That row is the error, and E3's definition is right.
- **Today's code does have a meaning: the cell's wedge.** `gap` reads `topo::Link`, the cone that the cell's faces bound, carried on without end (`link_reads`, `Link::offset`, `Link::lowest_on`). It is the main alternative below.
- **E3's last bullet is false for an edge or a vertex.** "An offset of 0 says that they touch and do not enter" is a claim about `b`'s own points. A cube's corner on a plate's top, with the cube hanging down through the plate, has offset 0. Two roofs that both open downward and cross ridge over ridge read 0 from the wedge both ways, and overlap (16% of a cube about the crossing). So the wedge's sign does not buy what it was kept for.

## The numbers

My own programs, in metres. "b from a" is the least signed offset of edge `b` from `a`'s wedge, which is today's `gap`.

**Two edges crossing at a right angle, `h` from +0.01 to −0.01:**

| Pose | h | `min distance` | b from a | a from b |
|---|---|---|---|---|
| box edges, flat faces horizontal | +0.01 / 0 / −0.01 | 0.01 / 0 / 0.01 | +0.01 / 0 / −0.01 | the same |
| 90° ridges, one up and one down | +0.01 / 0 / −0.01 | 0.01 / 0 / 0.01 | +0.01 / 0 / −0.00707 | the same |
| 30° knife under a 90° ridge | −0.01 | 0.01 | **−0.00259** | **−0.00707** |
| both roofs opening downward | +0.01 | 0.01 | **+0.01** | **−0.00707** |
| both roofs opening downward | 0 | 0 | 0 | 0 (they overlap) |

- Below 0 the wedge's number is no depth of the crossing. It depends on the edges' angles and on which one is named first, and its rate jumps at 0, the nominal value of every contact.
- With flat box faces the finding at `h = 0` is the face pair, which share an area, and `offset(bottom, from top) = 0` says it. An edge pair is a finding of its own only where no face pair holds the touch, as for ridges or a tilted beam.

**A corner beside a box edge** (material `y ≤ 0, z ≤ 0`, corner at `(y, z)` in mm):

| (y, z) | `min distance` | offset from the wedge |
|---|---|---|
| (5, 5), off both faces | 7.07 | 7.07 |
| (0, 1) | 1 | 1 |
| (−2, 1), over the top | 2.24 | 1, the height over the top |
| **(−5, 0), on the top, 5 mm in** | **5** | **0** |
| on the edge's line, 500 mm past its end | 500 | **0** |

The last two rows are decisive: "offset 0 from the edge" holds where the corner is nowhere near the edge.

**My least comfortable pose: a ridge 10 mm *below* the ridge that it should clear.** `min distance(e1, e2) ≥ 5 mm` holds there, since 10 ≥ 5. The edges have passed through each other, and no measure of two edges says so.
- It is true of the edges, as E3 already has it for faces ("a body its material, a face itself"). The census reports the overlap, and `min distance` between the two *parts* is violated.
- An author who needs a signed number for the tolerance report names the direction. The offsets of the two edges from one plane, subtracted in a definition, give +10, 0 and −10 mm with one rate throughout.
- At nominal contact, `min distance` has a rate on each side (±1), and the report shows both.

**Near-parallel edges are well behaved.** Moving each end by δ moves the least distance by at most 2δ (1.994δ was the worst of 20,000 near-parallel pairs). Two 20 mm edges that are 10 mm apart and lean 1e-6 rad read 9.99999 mm. The endless lines would read 0.

## Every operand that an author can pick

| Operand | Under this answer |
|---|---|
| straight or curved, convex or concave edge, faces flat or curved | one meaning, since the faces are not read |
| edge where its two faces are tangent (a fillet's) | the same. A wedge fails here: 2 mm under the top and 5 mm in is solid, but lies outside the meet of the carried-on plane and cylinder, and a point of air past the edge lies inside their join |
| vertex with any number of faces, a saddle included | its point |
| two edges that lie along each other | `min distance = 0` says that they touch, not that they run together. `offset(e2, from axis of e1) = 0` says that |

**Value or requirement.** E3's principle decides: a value where the closest points have a formula, else a requirement at a bound.
- Values: vertex–vertex, vertex–straight or circular edge, straight–straight.
- Requirements: any other pair of edges.
- `= 0` needs no sweep. A distance is never negative, so one pair of points within ε proves it, and the census has found that pair. This matters because today's clearance refuses at `f64` (`needs_certifying_lane`), and an assertion that refuses quiets nothing.

## What an author gets

**Viewer.** From two picks:
- **Edge or vertex, and a face:** `offset(edge, from face)`, turned that way whichever was picked first. If the edge leans there is no one number, and the form offers `min` and `max` with both values.
- **Two edges, or an edge and a vertex:** `min distance`, the shortest line between them as drawn. This is the number that people expect.
- **Two parallel straight edges:** also offer `offset(e2, from axis of e1)`, "how far apart they run". They differ where the edges are staggered: 20 mm edges 10 mm apart, with a 20 mm space between them lengthwise, read 22.4 mm and 10 mm. The form should show both.
- **Edge and a bore:** `min distance(edge, axis of bore)`.

**Python.** The same words. `offset(x, from edge)` is refused at insert, since the kind is known there: "An offset is measured from a face, an axis or a plane. Write `min distance` of the two, or measure from the edge's axis." `PoseDef.axis` already reads a straight edge as its line and a circular one as its axis, so no new operand is needed.

## Alternatives

- **B. The edge is its wedge** (today's `gap`). It is signed, one-slope for flat box edges, and already built for planar faces. It lost because 0 does not mean touching the edge, its negative values depend on order and angle, it does not see an overlap that `b`'s material makes, and it cannot be defined for tangent or curved faces.
- **C. A signed number along the two edges' common perpendicular**, positive on the side where they would rest. This is the best number for two resting ridges: the height, symmetric, with one rate. It lost because it exists for one of the three pairs, and only while the edges cross and the materials rest. Its sign is the census's side under another name, and it has no "from". It could be added later without changing anything here. If Ev wants a signed edge-to-edge number in the tolerance report, this is the one, and not B.
- **D. `offset(b, from edge)` is measured from its endless line, unsigned.** It is coherent for a straight edge. It lost because the axis already says it, a curved edge has nothing to carry on to, and its 0 holds past the edge's end. From a vertex it is the same set as the distance from a point, so two spellings (`[one-way]`).

Reversibility: the recommendation refuses a form, so B, C or D could be admitted later. Withdrawing one from saved documents would be harder.

## Ratified text

**Kept:** E3's form and its list for `⟨a⟩`, `[one-way]`, C2, and Ev's ruling on PR 4666 ("1. this sounds good") that the finding's own two cells are named, at any dimension, "an edge on an edge, two vertices" included.

**Changed, so this needs Ev:** the measure named for those pairs. The `min offset` wording came with PR 11282, as agent text that Ev approved as a whole. I found no comment there about edges or vertices, and its body left open "that every contact the kernel reports, between edges, corners and round faces, is stated by one of these. If one is not, I bring it to you here". This is that case.

**ERROR-DESIGN E3**, after the table:
> **What an offset is measured from has a surface or a line to carry on**: a face, an axis or a plane. An edge or a vertex has neither, so it can be measured and is never measured from. How far one is from another is a `distance`, and a straight edge's own line is its axis.

E3, in "Each side selects a set of points": add "an edge or a vertex itself".

E3, "Offsets are values…": "A distance is a value where its closest points have a formula (between points, axes and straight edges, and from a point to a circle), and otherwise a requirement."

E3, last bullet:
> **An offset of 0 says that `b` touches `a`'s surface and that none of `b`'s points enter.** For a face or a part that is a touch of materials. For an edge or a vertex the material beside it can still enter, and the census says whether it does.

**DESIGN `[assertions.quiet]`**, the contact row, split in two:
> | contact, one cell a face | `offset = 0` of the other from it: bare over two flat faces or for a vertex, and `min` (or `max`, …) where one is round or an edge |
> | contact, neither a face | `min distance = 0` between the two cells (`distance` for two vertices) |

and in place of "A distance between parts has no sign, so it quiets no contact":
> An assertion states the coincidence, and the census decides the side. Cells that can meet while one runs through the other need an offset's sign. Two edges, or a vertex and either, cannot, so their distance says it. A distance between faces or parts quiets no contact.

**Follow-on wording:** C5's "A vertex or an edge has a gap too" (topo README) becomes its offset from a *face*. CHECKS.md's contact row, `gap`'s Python docstring and `work/clear/a-clearance-claim-and-a-zero-gap-value-say-one-thing-two-ways.md` ("quiets no contact") follow.

## For the orchestrator

- **Code that goes:** I found no caller of `Link::offset` and `Link::lowest_on` outside tests except `gap`'s cell arms. Both go, and `work/pointlink/a-links-least-is-asked-of-an-edge-alone.md` (P1) goes with them. The census keeps `Link`. (likely)
- **A vertex's offset is one number**, so `min`, `max` and bare say the same. I would mint the bare form. This is yours to settle.
- **Off the question:**
  - An overlap of two ridges has no opposed face pair, so nothing can quiet it, today or under any answer here. It stays loud.
  - An edge or a vertex on a cone, torus or spline face has no offset, so that contact cannot be stated. E3's list would have to grow.
  - From an axis, `min offset(b, from axis)` and `min distance(b, axis)` are one number, a double spelling that is already ratified. I did not weigh it.
- **Not checked:** I read the census's pairing rules and ran nothing in the kernel, so which finding each pose mints is by reading. I filed nothing.
- **Confidence:** no operand after `from`: sure. Distance as what quiets: sure on the geometry, likely on Ev accepting an unsigned form. Value/requirement split: likely.

