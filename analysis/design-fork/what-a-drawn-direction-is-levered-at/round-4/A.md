## For Ev

Two decisions are yours: a one-sentence edit to approved text, and a separate added sentence (the cap). The fix itself is built before you answer; what it refuses against the base is listed under "Built first".

**Terms.**
- *Extent*: the length a quantity of unit vectors is multiplied by before it meets the band (zero 1e-9, escalate 1e-8). It is read from below to claim a sign.
- *Far point* of an edge's direction: the point at the edge's reach along it.
- *Wedge*: two edges of one face at a vertex, under half a turn.
- *Piece*: the part of a wedge between two rays of other faces lying in it. *Probe*: a direction drawn strictly inside a piece and read against the other faces.
- *Base*: the build before this unit, which held points. *Head*: this unit's build, which holds directions.

**Decision 1: the sentence** (`crates/geom-core/README.md`, "The consumed extent"; on main since `7a2fc7f949`).

- Before: "A direction drawn between them has no extent of its own, and a verdict on it reads the extent it is used over: that same part, or the face the direction lies in."
- After: "A direction drawn between them has no extent of its own, and a verdict on it reads the extent it is used over, as far as that runs along the direction. Inside the wedge of two extents that is the segment joining their far points, each read from below and from above, and not their lesser; turned outside it (a corner past half a turn), that same part; else the face the direction lies in, or, for a cone's axis, its rulings."
- What each clause decides:
  - *"Inside the wedge … the segment joining their far points … not their lesser."* For `u = α·â + β·b̂` between reaches `l_a`, `l_b`, the extent is `1/(α/l_a + β/l_b)`. It grows with each reach, and the direction is fixed before any reach is read, so reading it at all-below and all-above is sound and the 11:52Z counterexample stays answered.
  - *"Turned outside it … that same part."* A corner wider than half a turn is split at directions a quarter, a half and three quarters of a turn from its first edge. They do not lie between the two edges, so no segment exists for them. The base stood them at the shorter edge, and so does the head. This clause keeps that, unchanged.
  - *"Else the face"*: a half or whole plane is read at its face's reach. *"Its rulings"*: a cone's axis among rulings of length `l` at half-angle `α` reads `l·cos α`.
- Rejected: the lesser of the two parents everywhere, which the head built. It is the clause "takes that lever" (`82762ba6bc`) that `7a2fc7f949` struck after your question on PR 7634. The standing words "that same part" let it back in; the after-text confines them to the turned directions. On a post 1e-3 m tall the head read a direction lying along a 1.6 m wall at 0.001: −1.05e-9, in the band, where the base read −3.16e-7. The formula gives the base's 1.599147 for that direction.
- Confidence: sure that it reproduces the base on both reported bodies (the lane has measured both tables resting as the base); likely on the wording.

**Decision 2: the cap** (a new sentence, added only if you take it).

- Text: "A verdict on a direction's side of a face's plane is levered at the lesser of the direction's extent and the face's along it, unless the direction's foot on the plane lies decidedly outside the face, where it keeps its own."
- Why (likely). Without it one direction is read "off this face's plane" at 1.6 and "inside this face" at 0.3: two extents for one question, and a crossing counted on a reading taken past the face's end.
- Rejected: no cap (the base: a plane is read at any distance). Also rejected: reading a direction outside the face at the nearest edge's reach, which by my arithmetic refuses the first table's own bodies.
- It refuses bodies the base decided (hand arithmetic, not run):
  - *The class.* An edge or probe lying over a face, in the band of it along the face's whole run, and decidedly off only past the face's end. Example: a 0.3 m edge running up a wall 1e-4 m tall, its tip under 3e-5 m off the wall.
  - *The second reported body* (a box edge 0.3 long lying on the post's bottom face, a lift inside the post's 1.6 m edge). The probes of the sliver between the two edges lie over both box faces, so the cap reads them at the box faces' 0.3.
    - At lift 3e-8 the middle probe reads 9.7e-9 and 7.4e-9: in the band, as on the head.
    - The quarter-point probe reads 1.45e-8 and 1.10e-8: decided, 10% over the escalate width, before any slack.
    - So the reported row sits on the edge under the cap, at every scale of its short edge. Whether it rests needs one run; I cannot say which side it falls (unsure).
    - The same body at lifts from 1e-8 to about 2.7e-8 is refused where the base decided (likely).
- My judgement is that these refusals are honest at this band: over the part where both the direction and the face run, the gap is in the band, and a tighter band decides them. That is a judgement on a class the base decided, so it is yours.

**Built first, before you answer.**

- A direction drawn in a wedge gets the extent above, made together with its unit by the wedge.
- A ray of another face lying in the wedge, taken as a piece's end, stands at the wedge's far side along it; its own reach does not enter.
- A probe is the point at its fraction of the segment joining the piece's two far points, as the base drew it. Its direction is fixed once, from far points read from below. Rejected: the unit interpolation of the piece's two ends. Beside a short edge it hugs the short end, and a face nearly coplanar across that edge is refused where the base decided (my hand argument; with the segment's point the lane measured that row reading as the base).
- Each decision is still levered at the lesser of its two operands. Planes are read as the base read them until Decision 2.
- Against the base, I can name nothing this refuses that the base decided, with two exceptions to report:
  - *Two battery bodies, already refused on the head.* The base read a half plane at 1.643 where its face's farthest point is at 1.503. A sign claimed at 1.643 reads the extent from above, which the approved text forbids ("a verdict that claims a definite sign reads the extent from below"). I would leave them refused (likely).
  - *A point the base extrapolated.* Where a piece's end is in the band of another face's plane, the base still computed where the line through the piece's ends meets that plane, and did not refuse where that point fell decidedly outside the face. Refusing the point outright moves 43 of 3,812 battery bodies and two suite rows from Rest to refused.
    - What the base's reading claims: "wherever this piece meets that plane, it is outside the face, so the unread side does not matter."
    - That is sound where the piece's other end is decidedly off the plane: the point then sits within a hair of the in-band end. It is noise where both ends are in the band: a quotient of two unread numbers.
    - I would keep the claim and drop the point: clear the refusal only where the whole stretch of the piece on which the plane can be met decidedly misses the face, the test the winding count already uses. That should hold the 43 (likely, not measured). Any body it does not hold was decided by the base on noise and would be named to you before landing.
    - Until that is measured, the lane's form (the extrapolated point kept for this one note only) holds the base.

**Confidence.** Decision 1 and the build: likely to sure, as marked. Decision 2: likely on the rule; its arithmetic on the second body is by hand.

## For the orchestrator

1. **Decision 1's text: I moved to the other report's skeleton and to keeping "that same part".** I checked what my round 3 left unchecked: the base's `corner_fan` (`git show 2417cd6b9a:crates/topo/src/link.rs`, line 3105) stands the turned rays "scaled to the shorter departure", and the head's draws them at the lesser of the two arms. So dropping the words would have changed a reading no report examined. In the one text: (i) "turned outside it (a corner past half a turn), that same part" covers them, as the base's lesser; (ii) "inside the wedge of two extents that is the segment joining their far points … and not their lesser" rules out the lesser of the parents. The other report's text left (ii) to "between two extents that is the segment", with "that same part" still unconfined in the list before it; naming where each applies closes that. The axis sits in the main clause, as the other report has it.
2. **The cap's text: one rule with its exception.** The other report's Ev section already says "a direction decidedly outside the face keeps its own extent" as prose; the text should carry it, because it is what excludes the nearest-edge form both reports withdrew, and it settles a direction in the band of the face's edge (not decidedly outside, so capped). "Foot on the plane" replaces "off the face", which could be read as off the plane.
3. **The 3e-8 row under the cap: I hold my round 3, not my round 2.** The other report's "stays refused at every scale" took my round-2 arithmetic, which worked the middle probe only. The ladder is five points (`link.rs:5943`), and the trace's units 6e-9 to 9.4e-8 are those five on a 1e-7 sliver. Plane readings at `t = 0.25`: 1.45e-8 and 1.10e-8 against the box faces at 0.3, 4e-8 against the post's chord face at 1.6. Likely on that arithmetic and on the 1e-8 to 2.7e-8 window; unsure on the row's verdict, which hangs on a 10% margin, the slack, and the arc clearance of the pair `Cone::winds` reads. "At every scale" is right: neither box face's normal nor its 0.3 along the probe depends on the short edge's length.
4. **The other report's "Open, for the unit's row".** I agree with the first two items (the trace's operand, likely the meet; two cuts ordered against each other, an over-read the base shares). The third, "`crosses` calls `meet` on same-signed offsets", is overtaken by the lane's measurement: refusing it outright moves 43 bodies, and the stretch test above is my answer. Its "refuses nothing the base decided, as far as we can name" also needs the two exceptions in my "Built first" (the half plane at 1.503, and the `crosses` note); I take it to have been written before those facts arrived. Nothing else there I disagree with.

Nothing was built or run. The one new reading this round is the base's `corner_fan`.
