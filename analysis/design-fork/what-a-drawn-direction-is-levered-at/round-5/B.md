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
  a verdict on it reads the extent it is used over, as far as that runs
  along the direction. Inside the wedge of two extents that is the
  segment joining their far points, each read from below and from above,
  and not their lesser; turned outside it (a corner past half a turn),
  that same part; else the face the direction lies in, or, for a cone's
  axis, its rulings."
- What each clause decides:
  - *Inside the wedge:* for `u = α·â + β·b̂` between reaches `l_a` and
    `l_b`, the extent is `1/(α/l_a + β/l_b)`. It grows with each reach,
    and the direction is fixed before any reach is read. So reading it at
    all-below and all-above is sound, and the 11:52Z counterexample stays
    answered.
  - *Turned outside it:* a corner wider than half a turn is split at
    quarter turns, and those directions lie between no two edges. The
    base stood them at the shorter edge, and so does the head; this
    clause keeps that.
  - *Else the face:* a half or whole plane reads its face's reach.
  - *Its rulings:* a cone's axis, among rulings of length `l` at
    half-angle `α`, reads `l·cos α`.
- *Rejected: the lesser of the two parents everywhere, which the head
  built.* It is the clause (`82762ba6bc`) that `7a2fc7f949` struck after
  your question on PR 7634; "that same part" let it back in, and the
  after-text confines those words to the turned directions. On a post
  1e-3 m tall, the head read a direction along a 1.6 m wall at 0.001:
  −1.05e-9, in the band. The base read −3.16e-7, and the formula gives
  the base's extent there, 1.599147.

**Decision 2: the cap. Recommended, likely; added only if you take it.**
- *Text:* "A verdict on a direction's side of a face's plane is levered
  at the lesser of the direction's extent and the face's along it, unless
  the direction's foot on the plane lies decidedly outside the face,
  where it keeps its own."
- *Why.* Without it, one direction is read "off this face's plane" at
  1.6 and "inside this face" at 0.3: two extents for one question.
- *Rejected:*
  - No cap, which is what the base did.
  - A direction outside the face read at the nearest edge's reach: it
    refuses the first reported body.
- **It refuses, against the base (hand arithmetic, not run):**
  - *The class:* an edge or probe lying over a face, within the band of
    it along the face's whole run, and decidedly off it only past the
    face's end. Example: a 0.3 m edge running up a wall 1e-4 m tall, its
    tip under 3e-5 m off the wall.
  - *The second reported body*, at every scale of its short edge:
    - At lift 3e-8 the middle probe reads 9.7e-9 and 7.4e-9, in the
      band. The quarter-point probe reads 1.45e-8 and 1.10e-8, 10% over
      the escalate width before slack. So the reported row sits on the
      edge; one run settles it.
    - At lifts from about 1e-8 to 2.7e-8 it is refused, where the base
      decided.
- I judge these refusals honest at this band: over the part where both
  run, the gap is in the band. It is a judgement on a class the base
  decided, so it is yours.

**Built first, before you answer.**
- *A direction drawn in a wedge* gets the extent above, minted by the
  wedge together with its unit.
- *A ray of another face lying in the wedge*, as a piece's end, stands at
  the wedge's far side; its own reach does not enter.
- *A probe* is the point at its fraction of the segment joining the
  piece's two far points, its direction fixed once from far points read
  from below. The unit interpolation is rejected: beside a short edge it
  refuses a nearly coplanar face that the base decided.
- *Planes* are read as the base read them until Decision 2.

**What it refuses that the base decided.** I can name nothing beyond
these two:
- *Two battery bodies, already refused on the head.* The base claimed a
  sign on a half plane at 1.643, where its face's farthest point is 1.503:
  past the extent from below, which the approved text forbids. Left
  refused (likely).
- *The base's extrapolated point in `crosses`.* The refusal clears where
  the whole stretch on which the plane can be met misses the face. That
  should hold the 43 battery bodies affected (likely, not measured). Any
  body it does not hold is named to you before landing.

**Confidence.** Decision 1 and the build: likely; they reproduce the
base on both reported bodies. Decision 2's rule: likely. Its threshold on
the second body: by hand.

## For the orchestrator

- **I sign both of the other report's round-4 texts as they stand.**
- **What moved me:** I checked the base's `corner_fan` myself
  (`git show 2417cd6b9a:crates/topo/src/link.rs`, around line 3130). It
  has `reach = d0.norm().min(d1.norm())`, and the quarter, half and
  three-quarter rays stand at that reach. So my round-4 verbatim take of
  the round-3 text would have changed a reading; the confined "that same
  part" keeps it.
- **On the cap text:** "foot on the plane … decidedly outside" is better
  than my "decidedly off the face". It cannot be read as off the plane,
  and it caps a direction in the band of the face's edge.
- **Coverage of the after-text:** a parity arc's point and a cut both sit
  "inside the wedge of two extents" (the arc's ends, the wedge's edges),
  so the text covers them without naming them.
- **Still open, for the unit's row:** two cuts ordered against each
  other are read past short cutting rays, as the base did; and the
  trace's operand should be confirmed as the meet.
- Nothing was built or run.
