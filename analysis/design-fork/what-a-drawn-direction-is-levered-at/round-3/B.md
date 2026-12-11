## For Ev

**Two decisions are yours.** Everything else is built now.

**Terms.**
- *Extent*: the length a quantity of unit vectors is multiplied by
  before it meets the band (zero 1e-9, escalate 1e-8). It is read from
  below to claim a sign, and from above to act on a Zero.
- *Bound*: a ray along an edge; its extent is the edge's reach.
- *Wedge*: two rays of one face's sector, under half a turn.
- *Far side* of a wedge along a direction inside it: the distance to the
  segment joining the two rays' far points.
- *Piece*: part of a wedge between rays of other faces lying in it.
- *Probe*: the direction a piece is sampled at.

**Decision 1: the sentence's edit** (`crates/geom-core/README.md`, "The
consumed extent").
- *Why it is needed.* The build reads a drawn direction at the lesser of
  the two extents it was drawn between. That is the clause your question
  on PR 7634 struck (`82762ba6bc` → `7a2fc7f949`), later put back in a
  ruling that recorded it as changing no approved text. The standing
  sentence still admits that reading through "that same part". The edit
  rules it out. Since it narrows approved text, it is yours.
- Before: "A direction drawn between them has no extent of its own, and
  a verdict on it reads the extent it is used over: that same part, or
  the face the direction lies in."
- After: "A direction drawn between them has no extent of its own, and
  a verdict on it reads the extent it is used over, as far as that runs
  along the direction: that same part, or the face the direction lies
  in, or, for a cone's axis, its rulings. Between two extents that is the
  segment joining their far points, each read from below and from above."
- *Rejected alternative:* keep the lesser of the parents. It refuses
  both reported bodies, with a window that grows without bound as the
  short edge shrinks.

**Decision 2: the cap. Recommended, likely; added only if you take it.**
- *The clause:* "A verdict between a direction and a face's plane, where
  the direction lies over that face, is levered at the lesser of the
  direction's extent and the face's, read along it."
- *Today:* a direction's side of a face's plane is read at the
  direction's own extent, as the base read it. The same direction's place
  in that face is read at the lesser of the two extents. So one direction
  against one face can read "off the plane" and "inside the face" at
  once: a reviewer's probe reads `Out` at extent 1e3 against a face 1
  deep, while lying inside it.
- *With the cap:* one extent serves both readings. A direction decidedly
  outside the face keeps its own extent.
- *Rejected alternative:* leave the side at the direction's own extent.
  That is coherent, and moves nothing against the base, but it keeps the
  split.
- **It newly refuses, against the base:** an edge or probe lying over a
  face, within the band of it along the face's whole extent, and
  decidedly off its plane only past the face. Example: a 0.3 m edge
  running up a wall 1e-4 m tall, its tip under 3e-5 m off the wall. The
  gap over the part where both exist is under 1e-8.
- **It leaves one reported body refused:** the second review's corner,
  at lift 3e-8, at every scale of its short edge.
  - Its probe lies over both box faces, and those faces run 0.3 along
    it. Read there, the probe stands 9.7e-9 and 7.4e-9 off them: in the
    band.
  - The base decided this row only by reading 1.6 m out, past the box
    face's end.
  - The rows at 1e-7 and 3e-7 still rest.
- I hold these refusals to be honest at this band, and a tighter band
  decides them.

**Built before you answer (likely). It refuses nothing the base decided,
as far as we can name.**
- *A direction drawn inside a wedge* (a middle, a probe, where a piece
  meets a plane, a reference) is minted by the wedge, which computes its
  unit and its far-side extent together.
- *A ray of another face lying in the wedge*, as the end of a piece,
  stands at the wedge's far side; its own reach does not enter.
- *A half or whole plane's* far side is its face's reach.
- *A probe* is the point at its fraction along the segment between the
  piece's two far points, with its direction fixed once from far sides
  read from below. It is not the unit interpolation of the piece's two
  ends.
- *A cone's axis* is read at `l·cos α`, where its rulings' far points
  close.
- *A parity arc's point on another face's plane* is read as the base read
  it.
- Each decision stays at the lesser of its two operands' extents.

Two checks on soundness:
- The extent grows with every reach, and no reach moves the direction,
  so the 11:52Z counterexample (a midpoint whose sign flipped with the
  lengths) stays answered.
- With exact reaches, every drawn direction is the base's own point at
  the base's lever. In the first body the far side is 1.599147, the
  base's number to seven digits. That body rests at every post height in
  the table. The second body's 3e-8 row reads 5.2e-8 and 3.9e-8, as the
  base did.

The constructor replaces `Dir::drawn`, whose signature admits any unit at
any arm.

## For the orchestrator

- **Point 1, the probe's direction: I now hold it required, not
  optional.** I was moved by the other report's wedge of reaches 1.6 and
  `h`. Take a face hinged on the short ray at tilt `δ`. Unit-interpolated
  probes see about `15·h·δ`; chord points see `0.8·δ` to `1.5·δ`. So
  unit probes bring the reported class back one step over. The sign
  cannot move, because the direction is fixed from the below-read far
  sides before its extent is read.
- **Point 2, the cap on the 3e-8 row: I accept the other report's
  arithmetic (the foot is inside both box faces), not re-derived.** My
  round 2 worked that row without the cap only; Ev's section now carries
  the cap's effect.
  - I also withdraw my outside-the-sector form ("foot outside: the
    nearest bound's reach"). It refuses the first table at lifts 1.7e-8
    and 3.0e-8.
  - If the cap is built, `rest::first_order` and `Cone::against_on` must
    read `place` before the side.
- **Point 3, a parity arc's point: I move to the base's reading.** That
  is among the arc's two ends, with the far end carried to the near end's
  extent. The arc lives only in the space of directions, at the probe's
  scale; my "that sector's far side" can read past or short of where the
  base read, in either direction, with no geometric gain. The lane's
  differential should confirm it is a non-move.
- **Point 4, the sentence: the after-text above is shorter than both
  round-2 texts.** It names the axis inside the main clause rather than
  as a second sentence. It keeps "that same part" so that a corner's
  turned rays past half a turn are still covered. If the other report
  prefers its separate axis sentence, I would sign that too; the
  substance is the same.
- **Open, for the unit's row:**
  - The trace's refused operand `(0, 1, 3.333e-7)` matches no bound's
    unit on the frozen head. It is likely the meet; ask the lane. Under
    wedge-minting it does not matter.
  - Two cuts ordered against each other are read at the wedge's far
    side, past short cutting rays. The base did the same, so this is an
    over-read left standing.
  - `crosses` calls `meet` on same-signed offsets.
- **Not checked:** nothing was built or run. The hinged-face body behind
  point 1 is in no battery and should become a row.
