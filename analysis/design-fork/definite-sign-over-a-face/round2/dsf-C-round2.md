# Round 2: one text to sign

## 1. The ring, and which sentences may still lever a definite sign from a line

The arithmetic holds (sure). Take the ring's axis as z, with radius R = 100 and height 1, and
s ∈ [−½, ½]. Turn by θ about x, a line through the centre. A point p = (R cosφ, R sinφ, s) moves
by θ(0, −s, R sinφ). The ring's radial normal is (cosφ, sinφ, 0), and the motion's part along it
is −θ·s·sinφ, so the stand-off is at most θ/2. The rest of the motion, θR sinφ along z, slides
along the rulings. The point's distance from the turn's line is √(R² sin²φ + s²), up to 100.

So "the tilt times the distance from the line" is the size of the motion. Only the part of the
motion along the other carrier's normal is stand-off. My first report proposed levering from the
turn's line wherever that line is known; on a curved carrier that is false, and I withdraw it.

A definite sign may still be levered from a line where, for the points read, the motion is known
to be along the other carrier's normal and the point's distance from the line is known from
below. Two cases on the page meet this:
- **Two straight directions out of a corner.** A point s along one straight edge stands exactly
  s·sinθ off the other direction's line, measured in their plane. This is the "two directions out
  of one point" sentence, for straight edges only.
- **PR 7619's dihedral along a line edge, between two plane faces.** A point of one face at
  distance d from the edge's line stands exactly d·sinθ off the other face's plane. Between a
  plane face and a curved one along a line edge it is not exact, because the curved face bends
  off its tangent plane. So 7619's sentence holds as "a point of a plane face against a plane".
  The candidate already words it that way.

No sentence may lever a definite sign over a face from a point. Nor may a sentence lever one from
a line that is fixed only by the two normals being decided (the hinge case).

## 2. "A direction drawn between them …"

No (sure). On a face, the far distance read from below is a distance to some known point of the
face, and that point need not lie along the direction. A definite sign on the direction is true
only of points the direction actually reaches, and only of points that move across the other
carrier. M-1 is the instance. The direction there is a ruling at the apex, and its verdict is used
along that ruling, so the face's far distance from the apex was never its arm. The sentence
becomes a statement of which extent the verdict is used over. How each sign is read then follows
from the lever bullet:

> A direction drawn between them has no extent of its own: a verdict on it is used over the part,
> or the face, it lies in, and reads that extent as the lever bullet says, a Zero over its cover
> and a definite sign at a point known to lie on it.

## 3. The record clause

The clause should keep the from-below lever, with a condition. PR 7942's corner arm is such a
record. It holds a length that levers sines read later, and no witness exists yet for a sign not
yet read, so "the witness of each definite sign" (my first report's wording) does not serve it.
The from-below lever is sound for 7942 exactly where §1 allows it, and nowhere else:
- on a straight edge out of the corner, the edge's known far point is that witness, at that
  length;
- on a curved edge, a sample of the edge does not lie on the tangent ray, so its distance from
  the corner is not its stand-off. That needs 7942's bend record beside it. I have not checked
  whether its both-bounds door uses the bend.

> … so a record whose verdicts all read from one site over one extent may hold that extent's lever
> from above, and from below where its known points stand at that length squarely across: an edge
> running straight out of the site.

## 4. Data that are not tilts

The lever bullet's sentence, "a definite sign says a point of it stands past the band, and is read
at a point known to lie on it", carries the spheres and the offset rung. It names no datum, so it
applies to every datum (likely).

The consumed-extent bullet, however, says a datum fixed by a carrier's form "is read there" (at a
centre or an apex). That invites the reading that a datum decided at its site is a sign over the
extent, which is exactly the ladder's per-datum `Apart` and the offset rung read at the ball's
centre. One clause after that sentence closes it:

> A datum's sign at its site is a sign of the carriers; over the extent only a Zero carries
> across, and a definite sign there is a known point's stand-off.

## 5. The Zero read as stand-off over the cover

This belongs to the unit, not the text (likely). "A Zero … is read over the cover" admits both
readings: a tilt levered at the cover's far distance, and the stand-off read directly over the
cover. Both are sound, and the direct reading is tighter. Which reading a site uses is a
conditioning choice, and the re-posing bullet already governs that.

The text should not imply that a Zero is always levered, though. The candidate's "A Zero's lever is
the cover's far distance" reads as if it is, so I would write "Where a Zero is levered, its lever
is …".

## 6. Curved faces in rule (a)

On a curved face the witness is a point of the contact the verdict is used over: for the
cylinders and cones that rule (a) admits, the ruling through o. Such a point lies on the face and
on its tangent plane at o, and its stand-off from the split plane is closed form (likely). My first
report's "the face's own points" is wrong. A cylinder tangent to the plane along a ruling has face
points definitely off the plane through curvature alone, so they would read a false `Oblique`.
Report B's foot on the tangent plane is also wrong, in the review's "about" pose. There the plane
holds the ruling and is turned by θ about it. The feet across the face read θ × width, a false
`Oblique`, while the face truly stands at most θ²/2κ off, which M-1 measured as a graze and the
join confirms. Ruling points read 0, so the outcome is a Zero and a graze.

The text needs no sentence for curved faces. "A verdict used over more or less reads the extent it
is used over", together with §2's rewrite, already fixes the contact as the extent. The unit must
say it in `face_alignment`'s documentation.

## 7. The candidate

I sign §1 (the lever bullet) as it stands. In §2 I amend one phrase and keep the rest; I would
also change §3's three sentences and add one clause. Every sentence not listed stays as
`page-merged.md` has it.
- **§2, first sentence.** Replace "A Zero's lever is the cover's far distance from the site its
  datum is read at; the least over all sites is not owed." with "Where a Zero is levered, its lever
  is the cover's far distance from the site its datum is read at; the least over all sites is not
  owed." Reason: §5.
- **§2, last sentence.** Keep it. "Move squarely across the other carrier" is exactly §1's
  condition. If it needs a gloss, add "along its normal".
- **The two-directions sentence.** Change "each read from below and from above" to "each read from
  above, and from below along an edge that runs straight out of that point". Reason: as written it
  claims a from-below lever on curved edges, which §1 excludes, and it would contradict the
  candidate's own last sentence.
- **The direction sentence.** Replace it with §2's text above.
- **The record clause.** Replace it with §3's text above.
- **After "a datum fixed by a carrier's form (an apex, a centre) is read there, …"**, add §4's
  clause.

## What moved me

- **The ring moved me off "lever a definite sign from the turn's line".** The line's distance gives
  the size of the motion, not the stand-off. I had generalised PR 7619's case from planes. It holds
  only where the motion runs along the other carrier's normal.
- **The curved-face witness.** I had said "the face's points". They fail by curvature. Report B's
  foot fails in the "about" pose. The contact's points are right, and they agree with M-1's ruling.
- **The record clause.** I had proposed witnesses. PR 7942 needs a lever it can use for sines not
  yet read, so the clause keeps the from-below lever, restricted to straight edges.
- **Unanswered from my side:**
  - The two-directions sentence's "each read from below" is unsound on a curved edge. Neither other
    report changes it, and report A flagged it unchecked.
  - The datum-at-its-site sentence (§4) is where the ladder's per-datum `Apart` gets its licence.
    No candidate sentence revokes that licence.

## Amended text in full (the two bullets' changed sentences)

Lever bullet: the candidate's §1, unchanged.

Consumed-extent bullet, in page order:

> … a datum fixed by a carrier's form (an apex, a centre) is read there, and a datum free along an
> axis is read at the middle of the extent's window along it. A datum's sign at its site is a sign
> of the carriers; over the extent only a Zero carries across, and a definite sign there is a known
> point's stand-off. Where a Zero is levered, its lever is the cover's far distance from the site
> its datum is read at; the least over all sites is not owed. A tilt moves a point of the extent by
> the tilt times that point's distance from the line it turns about, which is never more than its
> distance from any point of that line, and only the part of that motion across the other carrier
> is stand-off. So a tilt levered from a site bounds every point's stand-off from above: it proves
> a Zero and no definite sign. A point's stand-off is the tilt times a length only where the point
> is known to stand at that length from the line and to move squarely across the other carrier: a
> point of an edge running straight out of a corner, from the corner; a point of a plane face
> against a plane, from the line of a line edge the two turn about. A verdict on the turn between
> two directions out of one point, each with its own extent, when used over the part where both
> run, is levered at the lesser of the two extents' far distances from that point, each read from
> above, and from below along an edge that runs straight out of that point. A verdict used over
> more or less reads the extent it is used over. A direction drawn between them has no extent of
> its own: a verdict on it is used over the part, or the face, it lies in, and reads that extent as
> the lever bullet says, a Zero over its cover and a definite sign at a point known to lie on it.
> That site is the origin of a tilt bound, not a claim about the entity: any site is sound provided
> the datum and its lever are read at the same one, so a record whose verdicts all read from one
> site over one extent may hold that extent's lever from above, and from below where its known
> points stand at that length squarely across: an edge running straight out of the site; and a
> record whose verdicts read from different sites, or are used over different extents, holds its
> region, not a lever.
