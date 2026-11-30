# Round 2: what a definite sign over a face holds, one text to sign

## 1. The named test: the ring

The arithmetic holds (sure).

**Setup.**
- Ring: `p = (R cos φ, R sin φ, s)` with `R = 100` and `s ∈ [−½, ½]`.
- The other cylinder's axis is `z` turned by θ about the x-axis `L`, so `z' = (0, −sin θ, cos θ)`.
- The stand-off is `|p − (p·z')z'| − R`. Since `p·z' ≈ s − Rθ sin φ`, it comes to
  `θ s sin φ − ½Rθ² sin² φ + …`. To first order that is `θ s sin φ`, at most `θ/2`.

**Why the motion is not stand-off.** The motion is `θ (0, −s, R sin φ)`:
- its large term, `Rθ sin φ`, runs along the ruling, which is tangent to the carrier;
- only `−θ s sin φ` runs along the normal `(cos φ, sin φ, 0)`;
- yet `dist(p, L)` is up to 100.

So "a tilt moves a point by the tilt times its distance from the line" is a statement about
motion. Only the part of that motion across the other carrier is stand-off.

**When the motion is wholly across.** The motion of `p` is `θ A × (p − o)`. It runs wholly
along the other carrier's normal only in two cases:
- `p` lies on a ray out of `o` and the line is square to the two directions. Then `p`'s
  distance from the other direction's line is exactly `|p − o| sin θ`.
- `p` lies on a plane and the line lies in that plane. Then the motion is along the plane's
  normal.

**Which sentences may still lever a definite sign from a line.**
- My first report's lever sentence ("levered at that point's distance from the line the tilt
  turns about") is false as general text, and I withdraw it.
- PR 7619's approved "a definite sign of a datum that turns about a known line is levered from
  that line" is also false as general text. The ring's line can be known beforehand and the
  sign is still false.
- Its own instance survives: "a dihedral along a line edge, from the edge's line", for two
  plane faces.
- PR 7634's sentence on two directions out of one point survives, for straight edges.

The condition is the one the candidate states: the point is known to stand at that length
from the line and to move squarely across the other carrier. I sign that condition.

## 2. A direction drawn between two directions

**The test is not true of the face (sure).** Take a divider at the corner of the 100 × 1
strip, pointing into the shallow side:
- it lies inside the face for a run of about 1;
- the face's far distance from `o`, read from below, is about 50;
- tilt × 50 claims a point of the divider's ray at length 50 stands past the band, and that
  point is not on the face.

The far distance, from below, is a length of *some* direction of the face, not of this one.

**What is true instead.** A definite sign on the divider is true of the face when it is read
along the divider itself, at the run known to lie in the extent it is used over. Points along
that run are points of the face on a ray out of `o`, so by question 1 they move squarely, and
the tilt times that run is their stand-off. A Zero on the divider keeps the extent's far
distance from above. The sentence, as amended in 7, says so.

## 3. The record clause

**The choice.** Change it to hold the lever from above and, for each definite sign, the point
it was read at (likely).

**PR 7942's corner arm fits the changed clause.** It is a record for two straight edges out
of a vertex. A straight edge's reach from below is a known point's distance along a ray out of
the site, and the tilt times that distance is the point's stand-off, exactly. So holding the
reach from below holds that point, compressed to its one coordinate.

**Why keeping the clause is wrong.** Kept as it stands, the clause also licenses a face's
record to hold "its lever from below". That is today's `FaceReach`, and it is exactly the
defect.

**Unchecked.** Whether a curved edge's reach from below is still such a point. A sample of an
arc is not on the tangent ray, so its distance from the corner is not its stand-off from the
other direction. That belongs to the departure unit (PR 7942), not to this text.

## 4. Data that are not tilts

No sentence is needed (likely).
- "A definite sign says a point of it stands past the band, … read at a point known to lie on
  it, as that point's own stand-off" already excludes a centre separation, an axis offset or a
  plane offset read at the ball's centre. None of them is read at a point of the extent.
- The ladder's per-datum signs remain true of the *carriers*, which is what the ladder's own
  doc calls them.
- Adding a sentence would list past misuses, which Ev's taste rules out.

## 5. The Zero read as stand-off over the cover

This is the unit's matter, not the text's (likely).
- The candidate's "A Zero … is read over the cover" already covers both a tilt levered at the
  cover's far distance and the stand-off read over the cover. Both are bounds over the cover.
- "The least over all sites is not owed" keeps the loose one lawful.
- That the probes' bodies answer is a property of the unit that reads a plane's window along
  its normal over the cover (`Cover::range_along`), not of the text.

My first report's part 4 stays a recommendation for that unit.

## 6. Curved faces

**I withdraw my first report's "the foot on the tangent plane".** A foot is not a point of the
body, so it is no witness (sure).

**Report C's closed-form distance is right but measures the wrong thing for rule (a) (sure).**
On a cylinder grazed along a ruling, the face's own points stand off the plane by curvature.
Their stand-off would read every graze as `Oblique`.

**What rule (a) actually reads on a curved face (likely).** It reads the turn of the tangent
plane at `o`, and that verdict is used where the plane meets the wall:
- along the contact for a graze (M-1, ruled);
- at the corner for a crossing.

**Its witnesses.** They are points known to lie on that contact, which lie on the face and on
its tangent plane:
- the ruling's points for a cylinder or a cone;
- the apex for a cone;
- for a sphere or a torus, only `o`. There the reading is a corner verdict, levered by the
  corner's arm and the curvature arm `1/κ_rel`, which the bullet already lists as a source.

**The text need not say this.** "Read at a point known to lie on the extent it is used over"
carries it, once the extent is the contact (as M-1 ruled) and not the face.

## 7. The candidate

**Sign:**
- part 1 as it stands;
- part 2 as it stands, which replaces PR 7619's over-broad sentence with its condition (see 1).

**Change, in part 3, the two sentences below.** Everything else on the page stays as
`page-merged.md` has it, including "A verdict on the turn between two directions out of one
point … each read from below and from above", which part 2's condition makes sound for
straight edges.

- **The direction sentence.** From "A direction drawn between them has no extent of its own,
  and a verdict on it reads the extent it is used over: that same part, or the face the
  direction lies in." to:

  > A direction drawn between them has no extent of its own: a Zero on it is levered at the
  > far distance of the extent it is used over, that same part or the face the direction lies
  > in, and a definite sign on it at its own run known to lie in that extent.

  Reason: question 2. A far distance from below belongs to another direction of the face.

- **The record clause.** From "may hold that extent's lever, read from below and from above"
  to:

  > may hold that extent's lever from above, and for each definite sign the point it was read
  > at, which along a straight edge out of that site is its distance along the edge

  Reason: question 3. The tail keeps PR 7942's corner arm lawful as written, and nothing else
  is licensed to hold a lever from below.

## What moved me

**Changed:**
- The ring took away my lever-bullet sentence ("levered at that point's distance from the line
  the tilt turns about"). The line is necessary but not sufficient; the motion must also be
  square to the other carrier. Two reports and the candidate saw this; I did not.
- Report C's closed-form point distance, and on reflection M-1, took away my "foot on the
  tangent plane". The curved case is settled by the extent (the contact), not by a
  constructed point.
- Report A's `Cover::range_along` made me move my Zero-tightening from text to unit.

**Kept:**
- The definite sign carries its witness by type, so a far distance has no mint. All three
  reports agree.
- The narrowing that the defect needs breadth along the turn's line, so directions out of a
  point are sound. Report C agrees; the candidate's condition encodes it.

**Not answered by the others or by the candidate:**
- The divider sentence (question 2) is wrong for a definite sign in the same way, and the
  candidate leaves it standing.
- The record clause's "from below" is exactly what `FaceReach` holds today.

**One scoping note, not proposed as text.** "A definite sign says a point stands past the band"
is the claim of a coincidence verdict, which is unsigned. A *side* that a whole extent takes is
a claim about every point, read over the cover like a Zero. I found no whole-extent side verdict
levered from a point on this tree, so I add nothing. If the text is ever read as covering side
verdicts, it would need "a claim about every point is read over the cover; one about some point,
at a known point".

## Signature

I sign the candidate's parts 1 and 2 as written, with part 3's two sentences as amended above.
