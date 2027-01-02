# Report: what an offset is measured from, when that is an edge or a vertex

## Recommendation (confidence: likely)

**An edge is a curve and a vertex is a point. A measure from one reads that and nothing around it. A contact of two such cells is stated as "they meet", and no length states more.**

1. **`offset(b, from edge)` is the distance of `b`'s points from the edge's own curve carried on**: a line edge's whole line, a circular edge's whole circle. It has no sign, as from an axis. The faces beside the edge play no part, so convex, concave, tangent-faced and curved-faced edges all read alike. An edge whose curve has no whole (a spline, a section curve) refuses, and offers `distance`.
2. **Nothing is measured `from` a vertex.** A point carries on to nothing, so `offset(b, from vertex)` would be the same set as `distance(vertex, b)`; `[one-way]` leaves `distance`. A vertex may still be the `b` of an offset.
3. **A contact of two edges, or of a vertex and an edge, is `min distance(a, b) = 0`, and of two vertices `distance(a, b) = 0`**, the cells as they end. Whether the materials rest or overlap there is the finding's kind, which the census decides. An overlap is an interference finding that this assertion never quiets.
4. The measure's link arms (`link_reads` in `eval/measure.rs`) go. `topo::link` stays the census's.

Why: the number an author gets from picking an edge should be about the edge. And I can show that no length between two edges can tell a rest from an overlap (the turn, below), so a sign there would promise what it cannot keep.

## Premise check

- **"No text says what an edge is carried on to" is not quite so: three texts say three things.**
  - E3's sign rule ("unsigned where `a` has no side") and its list read an edge as a line with no sign.
  - `crates/topo/README.md` C5 says a vertex or an edge "has a gap too: how far it stands out of the other's material".
  - The code measures from the *link*: the cone of material that the cell's faces bound, carried on (`topo::Link::offset`, `lowest_on`).
- **E3's last bullet ("an offset of 0 says that they touch and do not enter") is only true of `b`'s points against `a`'s material.** It says nothing of `b`'s material, even for faces: two boxes that overlap with their tops flush have `offset(top b, from top a) = 0`. What tells a contact from a flush pair or an overlap is already the row's kind and the faces' facing (`saying` and `opposed` in `checks/at_rest.rs`). So my answer does not weaken the rule at edges. It says at edges what is already the case at faces.
- **The problem is one level up from "which sign".** Whether two materials rest at a point is a relation of two cones. For a face, the cone is a half-space and the relation reduces to the sign of one number. For two edges or vertices it does not reduce to any number of the two cells.

## The numbers (checked by a program of my own; units are arbitrary)

*Link* is today's code. *Line* is my answer. *Plane* is option S below.

**Two edges crossing at a right angle, `b` at height `h` over `a`.** `a` is a box edge; `b` is a downward ridge that rests on it at `h = 0`.

| `h` | link, `b` from `a` | link, `a` from `b` | line, and `min distance` | plane |
|---|---|---|---|---|
| +0.010 | +0.01000 | +0.01000 | 0.01000 | +0.01000 |
| +0.005 | +0.00500 | +0.00500 | 0.00500 | +0.00500 |
| 0 | 0 | 0 | 0 | 0 |
| −0.005 | −0.00500 | −0.00354 | 0.00500 | −0.00500 |
| −0.010 | −0.01000 | −0.00707 | 0.01000 | −0.01000 |

The link gives two answers to one pose by the order written, and below zero it reads a depth to a face, not a height.

**Materials that overlap beside the crossing.** Two roof ridges at one height, both with their material below (a cross-gable): link reads 0 in both orders, and `min distance` reads 0. At ±0.01 the link reads +0.01 one way and −0.00707 the other.

**The turn (the least comfortable pose, for every answer).** Two ridges rest at `h = 0`. Part `b` is then turned about its own edge, so the edge does not move.

| Turn | link, `b` from `a` | link, `a` from `b` | `min distance` | Materials overlap |
|---|---|---|---|---|
| 0°, 30°, 44° | 0 | 0 | 0 | no |
| 46° | 0 | −0.0175 | 0 | yes |
| 60° | 0 | −0.2588 | 0 | yes |
| 180° | 0 | 0 | 0 | yes |

Nothing that reads `b`'s edge as points can change under this turn, because those points do not move. So no offset of the form E3 gives can say "does not enter" here. The link in both orders catches 60° and misses 180°.

**A box's corner `q` beside another box's edge** (edge along x, spanning −1..1; material under the top face and behind the side face):

| `q` | link | line | to the edge as it ends |
|---|---|---|---|
| off to the side of both faces, 0.3 and 0.4 out | +0.5 | 0.5 | 0.5 |
| over the top face, 2 in from the edge, 0.3 up | +0.3 | 2.0224 | 2.0224 |
| on the top face, 2 in from the edge | **0** | 2.0 | 2.0 |
| 0.1 under the top face, 2 in | −0.1 | 2.0025 | 2.0025 |
| off to the side, 2 past the edge's end | +0.5 | 0.5 | 2.0616 |

With the link, a corner 2 away from the picked edge reads "offset 0 from the edge". That number is the offset from the face, which the author can already get by picking the face. Over a face or inside the material, the link equals a face offset; off to the side of both, it equals the line. So dropping it loses no number.

## The answers as final states

**A. The curve, unsigned; contacts as meetings (recommended).**
- *Makes true:* `offset(…, from edge)` is always a length from that edge. Two staggered parallel edges have a bare offset, which needs the line carried on. A hole's edge distance is `offset(project(bore, onto axis of bore), from edge)`. Every lower-cell contact has one statement with no refusing operand: curved edges, curved faces, and vertices with any number of faces.
- *Leaves possible:* the assertion holds through the turn above. What is then loud is the new interference finding alone. Also, a vertex past the edge's end reads its distance from the line (last row above); nearness is `distance`.
- *Cost:* a stack through a crossing contact reads `|h|`, with a rate on each side at 0 (E4 already reports both).
- *Reversible:* yes. S can be added later; it changes numbers only in poses where `b` has entered.

**S. As A, plus a sign between two crossing line edges.** The number is `b`'s height over the plane through `a`'s line along `b`'s direction, positive away from `a`'s material. It is unsigned where `a`'s material lies on both sides of that plane (every concave edge).
- *Makes true:* the number is `h` on both sides of zero, smooth, and the same in both orders. Two convex edges rest exactly when that plane parts them, which the turn table confirms (parts at 0–44°, not at 46°, 60°, 180°).
- *Why it lost:* at `= 0` the sign adds nothing. What excludes the overlap is the facing test, which is the census's verdict restated. `⟨a⟩` would depend on `b`. And a vertex with an edge, or two vertices, have no such plane, so three of the four lower contacts stay unsigned anyway. I found no use that needs it.

**L. The link (today's code).** `⟨a⟩` is the material at the cell, carried on.
- *Makes true:* one sentence covers faces, edges and vertices, with a sign.
- *Why it lost:* the number is not about the edge (corner table). It depends on the order written. It reads 0 on the cross-gable. It refuses beside a curved face. Every value it gives is a face offset or the line distance.

**R. A requirement "a rests on b", decided by the census.**
- *Makes true:* it says exactly what the finding says, at every dimension.
- *Why it lost:* it is the finding restated with no content of its own. It is also a second way to state a face contact, unless it is limited to lower cells, which is a special case.
- It is the one to take if Ev holds that the assertion alone must exclude the overlap. I lean A over R; both are defensible.

## What an author gets (A)

| Picked | Written | Number |
|---|---|---|
| edge and a parallel edge | `offset(edge b, from edge a)` | distance between the lines |
| edge and a crossing or skew edge | `min offset(edge b, from edge a)`, or `min distance(a, b)` | `b`'s closest approach to `a`'s line, or to `a` as it ends |
| edge and a vertex | `offset(vertex, from edge)` | square distance to the line; `distance(vertex, edge)` for nearness |
| edge and a face | `offset(edge, from face)`, the face always `from` | signed height, as today |
| edge and a bore | `offset(project(bore, onto axis of bore), from edge)` | the hole's edge distance |
| two vertices | `distance(a, b)` | as today |

Python should spell the same words. I found no `offset` binding in `crates/pncad-py` yet, so there is nothing to rename.

## Ratified text

**Provenance.** The contact row's "or an edge or a vertex", and "A distance between parts has no sign, so it quiets no contact", were written by commit bb153058f59 (2026-12-26), the agent's E3 rewrite. Ev's own words on PR 11282 cover `min`/`max`, `offset`/`distance` and the projection. They do not cover edges or vertices, and the PR's body leaves exactly this open ("One thing is still to be checked in the build…"). The topo README C5 line came in an agent's README rewrite (1cb7dc88430). So none of this is Ev's own ruling; weigh it as approved in passing.

**Kept:** all of E3's form; the face rows of `[assertions.quiet]`; interference quieted over opposed faces only.

**Changed.** Text I would write:

- E3, the definition: "Write `⟨a⟩` for `a` carried on past its edges or ends: its whole plane, cylinder or sphere; an axis; an edge's whole line or circle."
- E3, the table's sign: "…unsigned where `a` has no side: an axis or an edge."
- E3, a new bullet: "**An edge is measured from as its curve**, whatever faces meet at it. An edge whose curve has no whole has no offset from it. Nothing is measured from a vertex: a length from a point is a `distance`."
- E3, the last bullet: "**Where a part meets a face, an offset of 0 from that face says that the part's points touch it and do not enter.** Which way the two materials face is read beside it (`[assertions.quiet]`)."
- E3, clearance: "Each side selects a set of points: a body its material; a face, an edge or a vertex itself."
- `[assertions.quiet]`, the contact row: "between the finding's two cells as its record carries them. Where one is a face, an offset from it: `offset = 0` over two flat faces, `min offset = 0` where the other is round, an edge or a vertex (`max`, …). Where neither is a face, `min distance = 0` between the two, or `distance = 0` between two vertices."
- `[assertions.quiet]`, the first bullet, in place of its last sentence: "A distance has no sign, so it quiets no contact that an offset states. Two edges, a vertex and an edge, and two vertices have no side between them: their contact is said as a meeting of two axes is, and an overlap there is an interference, which it does not quiet."
- `crates/topo/README.md` C5: "**A vertex or an edge** has an offset from a face: how far it stands out of that face's material."

## What the orchestrator needs

- **Unchecked:** I did not build or run the kernel. I did not confirm that the E7 sweep takes an edge or a vertex as a side of `min distance`. If it does not, that is the build's work, or the `offset` form can stand in where `a`'s line carries on. I took from DESIGN's census table, not from a run, that the cross-gable and the turned pose are recorded as interference and not as a contact of the two edges. The argument for A rests on that, so it is worth one census row each.
- **Unchecked:** history older than the commits above. The checkout reads shallow there.
- **Rule 2 (nothing `from` a vertex) is separable** and easy to reverse; confidence unsure. PR 11282's body says an offset "has no sign where `a` is an axis or a point", so `from` a point pose is written today. If it stays, a vertex reads as its point, unsigned.
- **Off the question:** the module doc of `eval/measure.rs` cites "CONTACT-DESIGN C5", and `docs/CONTACT-DESIGN.md` does not exist; the clause is in `crates/topo/README.md`. It belongs with the lever row that rebuilds the measures.
- My scratch program is `/tmp/claude-0/s/322391445694/scratchpad/designers/b/chk.py`.
- Confidence on the load-bearing claims:
  - No measure of the cells' points tells rest from overlap: sure (the turn).
  - The link's numbers are face offsets or line distances: sure for planar faces.
  - Two convex edges rest exactly when the plane of their directions parts them: sure for crossing line edges with flat faces, and checked only at the poses in the turn table.

