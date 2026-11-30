# Round 2: the text

## 1. The ring, and which sentences may lever a definite sign from a line

The arithmetic holds. I checked it in 60-digit decimals over the ring (radius 100, height 1, θ = 5e-10, turn about a line through the centre): the greatest stand-off is θ/2, the exact distance differs from `θ · s · sin φ` by at most `r θ²/2` = 1.25e-17, and the far distance from the turn's line is 100.001. A point at φ = 90° moves by 100 θ, almost all of it along its ruling.

So "a tilt moves a point by the tilt times its distance from the line" is about motion. A point's stand-off is the part of that motion across the other carrier. The lever of a point is therefore the moment arm of the other carrier's normal about the line, and it equals the distance from the line only where the point moves squarely across the other carrier. Two cases meet that, and in both the product is exact, not first order:

- a point straight out from a corner along one direction, against the line of another direction out of that corner (the turn's line is square to both): `s · sin θ`;
- a point of a plane against a plane, from the line the two planes meet along: `dist(p, line) · sin θ`.

Sentences that do not pass the ring as written:

- PR 7619's approved "a definite sign of a datum that turns about a known line is levered from that line". Knowing the line is not the condition. Its instance, "a dihedral along a line edge, from the edge's line", is true where both faces are plane. For a cylinder face along its ruling, a point at arc φ is `2r sin(φ/2)` from the line, moves `r sin φ · θ` across the tangent plane, and stands off that plane by its bend besides.
- Report B's "levered at that point's distance from the line the tilt turns about" and "where the line is known before the reading … this is the tilt levered at the point's distance from it".
- Report C's "a lever is a distance from that line … only the line itself reads it from below".
- My own first text: "only where the point is known to stand at that length from the line". I had the ring in the same report and did not carry it into the sentence.

The candidate's "and to move squarely across the other carrier" is the missing condition. I keep it.

## 2. A direction drawn between two bounds

No. The strip again: 100 along the hinge, 1 deep, a direction drawn square to the hinge into the face, the plane turned 0.5ε per unit of depth. The face's far distance from the corner, read from below, is 50 to 100, reached along the hinge. No point of the face stands that far along the drawn direction; the face runs 1 along it. The definite sign reads 25ε to 50ε and the truth is 0.5ε.

A known point of the face elsewhere does not repair it either, because it does not carry the direction's sign: where the plane crosses the face, the far vertex can stand Above while the direction leaves Below. The sign of a direction is true only as far along the direction as the extent is known to run. The sentence gains one more:

> A direction drawn between them has no extent of its own, and a verdict on it reads the extent it is used over: that same part, or the face the direction lies in. A definite sign on it is the stand-off of a point of that extent known to lie along the direction.

Over "that same part" this gives what PR 7942 builds (a divider carries the arm of the corner it divides): a point at the corner's arm along the divider is a point of the part where both run, straight out from the corner. Over the face it gives a definite sign only where a point of the face is known on that ray.

## 3. The record clause

Neither as it stands nor as the two reports change it. As it stands it licenses a face's record to hold a lever from below, which is this defect. "The lever from above and the witness of each definite sign" forbids the lever from below everywhere, yet every report keeps the sentence on two directions out of one point "each read from below and from above", and PR 7942's corner arm is exactly that record: for two line edges out of a vertex it is question 1's first case, a true lever from both sides. A witness also belongs to the definite sign that was read at it, not to a record that holds a lever in place of a region. So the clause keeps the lever from below under the condition that makes it one:

> … so a record whose verdicts all read from one site over one extent may hold that extent's lever, read from above, and from below where its definite signs are levered from that site, and a record whose verdicts read from different sites, or are used over different extents, holds its region, not a lever.

A record whose definite signs are read at points then holds its region, which the clause's last part already says.

## 4. Data that are not tilts

One sentence is needed. Report B's spheres are right: a point of one sphere stands off the other by about `d · cos ψ`, with ψ its angle from the line of centres, so a small cap near ψ = 90° agrees within the band while the centres are definitely apart. "A definite sign is a known point's stand-off" does carry it in principle. But the page's own sentence, "a length that is the reading itself (a residual, an offset, a stand-off) is the margin", lets a carrier-to-carrier offset pass for the stand-off, because it takes no lever and so never meets the lever rule. That is how the plane ladder's rungs and `data_rungs` read today, and the ladder's own doc already says what the sentence should: "the data bound the carriers' separation from below, not the displacement over the extent". The sentence also needs "stand-off" defined as a point's, which the candidate uses without saying what the point stands off from. Both are in my text below.

## 5. The Zero read as stand-off over the cover

The reading is the unit's; what a Zero's reading is belongs to the text, and a clause carries it. The candidate's "is read over the cover" is neutral, but its next bullet opens "A Zero's lever is …", and a reader would take every Zero to be levered. A unit that reads the cover's window along a plane's normal would then be off the page. I add: "the cover's stand-off, or a bound on it from above". That licenses both readings and ranks neither. Which carriers get the direct read, and that the probes answer only with it, stay with the unit.

One precision in the same place. "A tilt levered from a site bounds every point's stand-off from above" is true of the tilt's share only. The datum's own reading at the site adds to it, and the two are decided as a sum (`extent.rs`'s module doc; `coincident_over_extent`). Rule (a) today decides them apart and can pass 2ε (by reading its module doc, not run). The candidate should not ratify the half bound, so I add "added to what the datum reads there".

## 6. Curved faces

For a plane face the two reports agree: a known point of the face, read against the split plane.

For a curved face neither is the witness. A curved wall's points stand off the split plane by its bend whether the plane grazes it or not, so a face point's distance from the plane (report C) is past the band on every wall of any size and cannot tell a clear wall from a grazed one. The foot on the tangent plane (report B) is not a point of the extent, and reading it is the tilt levered from the meet line of two planes on a face that is not plane: question 1's condition fails for it. What rule (a) decides on a curved wall is the contact, and the review's M-1 ruling says a graze is used along it. So the extent is the contact, and the witness is a point of the contact known to lie on the face (a ruling's far end where the ruling is an edge or meets a rim), read as its distance from the split plane, which is closed form as report C says. A turn about the ruling moves no point of the contact. What it changes is second order (the second section ruling stands `2r · sin δ` away), and that is the bend rows' reading at the curvature arm, not a levered tilt over the face.

The text does not have to say any of this. It says "extent" and never "face", and which extent a graze is used over belongs on the split's own page.

## 7. The candidate

I sign its structure and most of its words. Five changes, each above:

1. Lever bullet: define a point's stand-off (question 4).
2. Lever bullet: "is read over the cover: the cover's stand-off, or a bound on it from above" (question 5).
3. Lever bullet: one sentence on a datum of two carriers (question 4).
4. Consumed-extent bullet: "added to what the datum reads there" (question 5); the first example reworded so that it names the other direction and covers a drawn direction, which is not an edge (question 2); the second so that it names the plane; and a last sentence that keeps PR 7619's approved decision rule for a lever known from both sides. The candidate deletes that rule ("a definite sign at the bound from below and a Zero at the bound from above") with the sentence it replaces, and the corner's arm and PR 7619's both-bounds door rest on it.
5. The direction sentence and the record clause, as in questions 2 and 3.

The sentence on two directions out of one point stays as the page has it. One thing about it for the orchestrator, not for the text: on a curved edge the direction is the tangent, and the edge's points do not stand straight out along it. Two arcs that leave a vertex at angle θ and bend toward each other with relative curvature κ stand `sθ − κs²/2` apart, at most `θ²/2κ`. A valid face ends them before they cross at `s = 2θ/κ`, so the lever `θ · s` over-reads by a bounded factor (about 4 at worst), not by an aspect ratio. Whether PR 7942's door covers this through the bend it keeps beside the reach I did not read.

## What moved me

Changed:

- The condition for levering from a line. My sentence failed my own ring; the candidate's "squarely across" fixes it.
- The record clause. I kept it whole. The other two are right that as written it licenses a face's lever from below. I now condition it rather than keep or replace it.
- Data that are not tilts. I explained only tilts. Report B's spheres show the rule needs saying for every datum.
- The drawn direction. I said that sentence survives as it is. Its face half does not.

Not answered by the others:

- Both other texts lever a definite sign from the turn's line with no condition, which the ring refutes.
- Neither witness offered for a curved face is one (question 6).
- The sum of the datum's reading and the tilt (question 5).
- Report B calls the merge's outcome on a false `Distinct` "a valid, unmerged body". It is not a wrong body, but two readers then disagree about one edge: the merge holds two carriers, and a dihedral levered from the edge's line reads smooth. Rule (b)'s `Clear → side.opposite()` neither report traced.

## The text I sign

Changes to `round2/page-merged.md`. Every sentence not shown stays.

**Lever bullet, its last sentences:**

> A lever is never shorter than the region its verdict governs and no longer than the site's own measure of it. An extent is known from two sides: from outside as its cover, and from inside off points known to lie on it. A point's stand-off is its distance from the other carrier, the plane, surface or line the verdict holds the extent against. A Zero over an extent says every point of it stands within the band, and is read over the cover: the cover's stand-off, or a bound on it from above. A definite sign says a point of it stands past the band, and is read at a point known to lie on it, as that point's own stand-off: a margin, with no arm. A datum of two carriers past the band (a tilt at an arm, an offset, a centre's separation) says the carriers part somewhere, not that the extent holds a point where they do. A verdict that acts on every sign reads both, and where neither holds the reading is in band and is refused as one.

**Consumed-extent bullet, the lever sentences:**

> A Zero's lever is the cover's far distance from the site its datum is read at; the least over all sites is not owed. A tilt moves a point of the extent by the tilt times that point's distance from the line it turns about, which is never more than its distance from any point of that line, and only the part of that motion across the other carrier is stand-off. So a tilt levered from a site, added to what the datum reads there, bounds every point's stand-off from above: it proves a Zero and no definite sign. A point's stand-off is the tilt times a length only where the point is known to stand at that length from the line and to move squarely across the other carrier: a point straight out from a corner along one direction, against the line of another direction out of that corner, from the corner; a point of a plane face against a plane that meets the face's plane along a line edge, from that edge's line. There the lever is known from both sides, and a reading multiplied by it decides a definite sign at the bound from below and a Zero at the bound from above.

**Same bullet, the direction sentence** (one sentence added):

> A direction drawn between them has no extent of its own, and a verdict on it reads the extent it is used over: that same part, or the face the direction lies in. A definite sign on it is the stand-off of a point of that extent known to lie along the direction.

**Same bullet, the record clause:**

> … so a record whose verdicts all read from one site over one extent may hold that extent's lever, read from above, and from below where its definite signs are levered from that site, and a record whose verdicts read from different sites, or are used over different extents, holds its region, not a lever.

**Unchanged:** "A verdict on the turn between two directions out of one point, each with its own extent, when used over the part where both run, is levered at the lesser of the two extents' far distances from that point, each read from below and from above."
