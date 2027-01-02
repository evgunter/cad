# Round 2, designer C

## 1. Position: I hold. `from` takes a face, a plane or an axis, and never an edge or a vertex

Confidence: **likely**. That contact is `min distance = 0`: **sure**.

**What moved me**
- **B's turn** (`b` turned about its own edge) is the best argument in the three reports. The edge's points don't move, so no offset of the edge can tell a rest from an overlap. My pose 2 was one instance of this; use B's version in the PR.
- **A's cube corner that hangs through a plate** shows that E3's last bullet fails for an edge or a vertex measured *from a face* too. My round-1 sentence missed that.
- **A's point that `= 0` needs no sweep.** One pair of points within ε proves it, since a distance is never negative.
- **B's uses are real**: a hole's edge distance, and two staggered parallel edges. Both need the edge's endless line.

**Was my argument answered? No.** B doesn't mention that `PoseDef::Axis` already reads a straight edge as its whole line. So both of B's uses can be written today: `offset(project(bore, onto axis of bore), from axis of edge)` and `offset(edge b, from axis of edge a)`.

**One part of my argument was too strong.** I rested on "one spelling per meaning". But a flat face already has two: `from f`, and `from` the plane read off `f`. So that rule alone doesn't exclude B. What decides is the next section.

## 2. The three points to weigh

**A circular edge.** `axis of edge` is the circle's axis, and for a straight edge it is the edge's own line. So under B:

| Picked | `from edge` | `from axis of edge` |
|---|---|---|
| straight edge | its line | the same line |
| circular edge | the circle | the circle's axis |

The two words agree on one kind of edge and differ on the other.

**Is a length from the circle's own curve still sayable, and is it needed?**
- **A full rim: the closest approach is sayable.** The edge *is* the whole circle, so `min distance(x, rim)` is the same number. I checked three points against a radius-5 rim; (−7, 0, 1) reads 2.236 both ways.
- **A part arc: not sayable.** From a quarter arc the same point is 8.66 away, and only B says 2.236. That is the distance to a stretch of circle that the part doesn't have. Nobody has named a use for it.
- **"The same distance all round a rim" is not sayable** as one bare number. Concentric rims are said by their axes and diameters. I know of no case that needs more.

**What an author expects who picks an edge.**
- From a straight edge: the ruler's number (`min distance`), or the spacing of two parallel edges.
- From a hole's rim: almost always its centre or axis, which B's `from edge` would not give.

The viewer can offer both by name, so nobody has to know the word "axis". For a straight edge I would label it "the edge's endless line". In Python, the refusal names the form to write.

**What B has in its favour:** it follows E3's "carried on past its edges" literally, and the common line is shorter. Its cost is that one word covers two ideas (a line, and a circle that may not be there), and that an author who wanted a signed height gets an unsigned length with no message.

## 3. The two smaller differences

**Value or requirement.** I sign A's rule, with one clause added. Whether an edge is straight isn't known when the line is written, so the words must not depend on it:

> **A `min distance` is a value where its closest points have a formula: between points, axes and straight edges, and from a point to a circular edge.** Elsewhere it is a requirement: an assertion decides it at its bound, and a formula that reads it refuses. `= 0` is decided by one pair of points within ε.

*To build:* a clearance's seats admit only a body or a face today (`SlotKind::Cleared`). I didn't check A's claim that today's clearance refuses at `f64`.

**E3's last bullet.** I would sign this in place of my round-1 text:

> **Where two parts meet, a least offset of 0 from a face says that what is measured touches that face, and that none of its points enter.** Between two faces that oppose each other, that is a touch of the materials. The material beside an edge or a vertex can still enter, and whether it does is the census's finding. Two edges, a vertex and an edge, or two vertices have no side to enter by, so their `min distance` of 0 says that they meet, and no more.

**One sentence of A's I would not sign.** Its DESIGN bullet says that two edges, or a vertex and either, cannot meet "while one runs through the other". The same claim is its reason 2. B's turn refutes it at 180°, and so does A's own row of two roofs that open downward: the edges meet and the materials overlap. The reason to give is the other one: the overlap is a separate finding, which no distance quiets. For that bullet I would sign:

> A distance has no sign, so it quiets no contact of a face, and no overlap. Where neither cell is a face, it says that the two meet, which is all that the contact finding asks its author to confirm.

## 4. Could I sign B as a final state?

**Yes, with its contact rule as written.** Contacts, overlaps and vertices are the same in both, so nothing unsafe depends on the choice. I would ask for two changes:
- **Straight edges only.** A circular edge is refused, with its axis and `min distance` offered. That drops the phantom circle, and `from edge` then always means "the edge's line".
- **The text says outright** that for a straight edge this is short for `from axis of edge`, and the quieting rule and the viewer read the two as one.

So narrowed, B is a shorthand over my answer, and can be added at any time without changing what a saved document means. Taking B now and withdrawing it later would break saved documents. That is the reason to start with the refusal, and to put the shorthand to Ev as the alternative.

