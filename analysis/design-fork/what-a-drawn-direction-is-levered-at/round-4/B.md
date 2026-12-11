## For Ev

**Two decisions are yours:** an edit to one approved sentence, and a
separate sentence you add only if you take it (the cap). The fix itself
is built before you answer. What it refuses against the base is listed
under "Built first".

**Terms.**
- *Extent*: the length a quantity of unit vectors is multiplied by
  before it meets the band (zero 1e-9, escalate 1e-8). It is read from
  below to claim a sign, and from above to act on a Zero.
- *Far point*: the point at an edge's reach along its direction.
- *Wedge*: two edges of one face at a vertex, under half a turn.
- *Piece*: the part of a wedge between rays of other faces lying in it.
- *Probe*: a direction drawn strictly inside a piece and read against
  the other faces.
- *Base*: the build before this unit, which held points.
- *Head*: this unit's build, which holds directions.

**Decision 1: the sentence** (`crates/geom-core/README.md`, "The
consumed extent").
- Before: "A direction drawn between them has no extent of its own, and
  a verdict on it reads the extent it is used over: that same part, or
  the face the direction lies in."
- After: "A direction drawn between them has no extent of its own, and
  a verdict on it reads the extent it is used over: the face the
  direction lies in, as far as that face runs along it (in a wedge of
  two edges, to the segment joining their far points); or, in no face (a
  cone's axis among its rulings), to the hull of the far points it is
  drawn among. Each is read from below and from above; it is not the
  lesser of the directions it is drawn between."
- *The formula.* For `u = α·â + β·b̂` in a wedge with reaches `l_a` and
  `l_b`, the extent is `1/(α/l_a + β/l_b)`. It grows with each reach, and
  the direction is fixed before any reach is read. So reading it at
  all-below and all-above is sound, and the 11:52Z counterexample stays
  answered. A cone's axis, among rulings of length `l` at half-angle
  `α`, reads `l·cos α`.
- *Rejected: the lesser of the two parents, which the head built.* It is
  the clause "takes that lever" (`82762ba6bc`) that `7a2fc7f949` struck
  after your question on PR 7634. "That same part" let it back in, so the
  edit drops those words, and the last clause says so outright. On a post
  1e-3 m tall, the head read a direction lying along a 1.6 m wall at
  0.001: −1.05e-9, in the band. The base read −3.16e-7, and the formula
  gives the base's extent there, 1.599147.

**Decision 2: the cap. Recommended, likely; added only if you take it.**
- *Text:* "A verdict on a direction's side of a face's plane, where the
  direction lies over that face, is levered at the lesser of the
  direction's extent and the face's along it; decidedly off the face, at
  the direction's own."
- *Why.* Without it, one direction is read "off this face's plane" at
  1.6 and "inside this face" at 0.3. That is two extents for one
  question, and a crossing counted on a reading taken past the face's
  end.
- *Rejected:*
  - No cap, which is what the base did.
  - A direction outside the face read at the nearest edge's reach: it
    refuses the first reported body.
- **It refuses, against the base (hand arithmetic, not run):**
  - *The class:* an edge or probe lying over a face, within the band of
    it along the face's whole run, and decidedly off it only past the
    face's end. Example: a 0.3 m edge running up a wall 1e-4 m tall, its
    tip under 3e-5 m off the wall.
  - *The second reported body*, between the two cases:
    - Under the cap, its sliver probes are read at the box faces' 0.3.
      At lift 3e-8 the middle probe reads 9.7e-9 and 7.4e-9, in the band.
      The quarter-point probe reads 1.45e-8 and 1.10e-8, decided 10% over
      the escalate width before any slack. So the reported row sits on
      the edge.
    - The same body at lifts from about 1e-8 to 2.7e-8 is refused, where
      the base decided.
- I judge these refusals honest at this band: over the part where both
  the direction and the face exist, the gap is in the band, and a tighter
  band decides them. It is a judgement on a class the base decided, so it
  is yours.

**Built first, before you answer.**
- *A direction drawn in a wedge* gets the extent above, minted by the
  wedge together with its unit.
- *A ray of another face lying in the wedge*, as a piece's end, stands at
  the wedge's far side; its own reach does not enter.
- *A half or whole plane* is read at its face's reach.
- *A probe* is the point at its fraction of the segment joining the
  piece's two far points, its direction fixed once from far points read
  from below. The unit interpolation is rejected: beside a short edge it
  refuses a nearly coplanar face that the base decided.
- *A parity arc's point on a face's plane* is drawn among the arc's two
  ends, as the base drew it.
- *Planes* are read as the base read them until Decision 2.

**What it refuses that the base decided.** I can name nothing beyond
these two:
- *Two battery bodies, already refused on the head.* The base read a
  half plane at 1.643, where its face's farthest point is 1.503: a sign
  claimed past the extent from below, which the approved text forbids. I
  would leave them refused (likely).
- *A point the base extrapolated:* where a piece's line meets a face's
  plane beside an end in the band. The base's claim is kept and the point
  dropped: the refusal clears where the whole stretch on which the plane
  can be met misses the face. That should hold all 43 battery bodies
  affected (likely, not measured). Any body it does not hold is named to
  you before landing.

**Confidence.** Decision 1 and the build: likely; sure that it
reproduces the base on the first body. Decision 2's rule: likely. Its
threshold on the second body: by hand, unsure to within the slack.

## For the orchestrator

- **(1) The sentence: I take the other report's text verbatim.**
  - *Turned rays past half a turn:* `corner_fan`'s rays lie in their face
    but in no wedge of two edges, so "the face the direction lies in, as
    far as that face runs along it" covers them. Dropping "that same
    part" loses nothing.
  - *What value they take there:* the build's corner lesser, which the
    sentence admits only as a reading of how far the face runs. That is
    still unchecked against the base; it goes on the unit's row.
  - *What rules out the parents' lesser:* the parenthesis gives the
    wedge's formula, and the last clause says it outright.
  - *What moved me:* I kept "that same part" for the turned rays, but the
    face clause already covers them, and "that same part" is exactly how
    the struck clause came back.
- **(2) The cap's sentence: the other report's text, with the outside
  case.** It matches what we both hold.
- **(3) The 3e-8 row: I now hold that it sits on the edge, not that it
  stays refused.** My round 3 took round-2 arithmetic that worked the
  middle probe only. The ladder ties a pair at any rung where it reads,
  so the quarter point counts. I hold that lifts from about 1e-8 to 2.7e-8
  are refused where the base decided: likely in shape, unsure in the
  exact threshold (the arc clearance and the slack are unchecked). One
  run settles it.
- **(4) The `crosses` stretch test: I agree, including the interim (the
  extrapolated point kept for the note only until the 43 are measured).**
  - I accept the correction that the base's `cut` is `ray_meets`, so both
    of its sliver ends stood about 1.6 out.
  - My round-3 open items stand: two cuts ordered against each other are
    read at the wedge's far side past short cutting rays, as the base
    did, which is an over-read; and the trace's operand should be
    confirmed as the meet.
- Nothing was built or run.
