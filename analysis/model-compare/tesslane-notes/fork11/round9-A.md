# Round 9 reply (fork 11: the rim-chord fold)

Nothing run. "Read" is the reading checkout; "computed" is by hand; "assumed" is marked. Question 4 is not answered, as asked.

**1. The second bullet's text: P.**
- P's reasons are each read or measured. Q's middle sentence is false of a side that runs straight across a face: what it cuts off is half the face, and a triangle to a point there is wound outward (computed). Q's "longer side has a lens" rests on one cell.
- HOLD, on the merits. The sharper account of the four folds is evidence for the PR body, not a reason the README can state for every face.

**2. The first bullet's reason sentence: neither as written; they differ in three places.**
- **"the loops cross" / "two loops cross".** The frustum's face has one loop: the walk takes only faces with no ring (read, `trimmed.rs::walkable`). There one loop crosses itself, so "two loops" is false of the body that opened this fork.
- **"one lies outside another"** (i) is true of any two holes in a plate, which is no defect. (ii)'s "outside the loop that holds it" is right, but misses a hole that lands inside another hole's chords (computed: a small hole beside a crescent-shaped one).
- **"is the face wound outward"** (i). In the filled hole every triangle is wound outward; what fails is that they cover the hole. (ii)'s ending is the true one.
- (i)'s "though the face holds it" is worth keeping: it is what makes "outside" a contradiction.
- **Merged:** "Such a face unrolls flat, so a point past a chord there lies outside what the face's chords bound, though the face holds it: the chorded boundary crosses itself, or its loops no longer nest as the face's do, and no triangulation of that boundary is the face's."

**3. The refusal owed now: the other designer's place, not mine. MOVED, because I found a defect in mine.**
- **The defect.** My test was "any boundary point past a chord of the same face, foot strictly inside". The signed sentence does not say what the foot is. Read as the perpendicular foot on the straight chord, it fires on points across the face (computed):
  - On a plain cylinder with an odd chord count, the rim point opposite a chord makes a triangle with it that the fold read calls folded, and its foot is the chord's middle. Every rim chord would be cut, or refused. At an even count the feet land exactly on chord ends, and rounding decides.
  - On a plate with a hole, the rim points beyond the hole stand past the hole's far chords.
  - So my refusal could refuse bodies that mesh right today. It also builds the cure's test before Ev has answered.
- **The repair to the rule** (it stands for the cut either way): the foot is the point of the chord's own curve nearest the boundary point, and it must lie strictly inside the chord's span. For rims about one axis that is the point's azimuth, which is what my 7g trace and the lane's 7f hand-split both used. With it the opposite point and the far-side point drop out, and a hole's chords never fire (computed). Written out under 5.
- **The other's check, on the merits.** It tests what the fill assumes, in the lane that fills. On a plane it cannot refuse a right mesh: a hole's point outside the outer polygon means the loops cross or the hole is filled (computed).
- **Two things I would change in it.**
  - **One home.** `region.rs` is where both the planar and the chart lane classify, and it already holds the sibling refusal `require_a_region` (read). The check goes there, not in each lane.
  - **A form that needs no point-in-polygon.** After the fill, every boundary side crossed an odd number of times has a kept triangle on its face's side and none on the other. The filled hole fails it: its sides have the fill on the hole's side. So does a hole inside another hole's chords, which "each ring inside the outer loop" misses. Assumed, not read: the loop's direction is still known where the fill runs.
- **Does it wait on PR 8761?** No (I have not read that PR; I assume it carries this fork). No ratified sentence permits `Ok` with a mesh `check_mesh` rejects, and the check decides nothing Ev is asked. Only the variant's name follows item 3; it is renamed if Ev's answer changes that.
- **The walk** needs nothing now: it has no rings and no fill, and its fold already refuses, under the wrong name.

**5. How many cuts: I object, the sentence as signed decides it.**
- "Takes a point at that foot" reads as one cut for every such point, and "the cuts are applied together" as all of them at once. To leave it to the code the sentence must say "a foot".
- The first addition, in full, with the foot and the merged reason:

"On a plane, cylinder or cone face no boundary point stands past a chord of the same face. Where one does (the triangle of the chord and the point is wound against the face, by the one fold read, and the point of the chord's curve nearest it, its foot, is strictly inside the chord's span), the chord takes a point at such a foot, until none stands past. Such a face unrolls flat, so a point past a chord there lies outside what the face's chords bound, though the face holds it: the chorded boundary crosses itself, or its loops no longer nest as the face's do, and no triangulation of that boundary is the face's. Every face is read against the same chords and the cuts of a round are applied together, so no order of edges is read."

- One cut per chord at the foot nearest the middle needs a rule for two feet equally near. That is the builder's.

**Changed lines in my `## For Ev`.**

- **Item 2 becomes:** "A boundary point past a chord of its own face, on a plane, cylinder or cone face: the chord takes a point at that point's foot, the nearest point of the chord's own curve. The foot has to be defined this way; measured straight onto the chord, the rule would cut every rim of a plain cylinder at an odd chord count (computed)."
- **Item 2's reason becomes:** "These surfaces unroll flat. There such a point lies outside what the chords bound, though the face holds it: the boundary crosses itself, or a hole lands on the wrong side of another loop. No lane can mesh that boundary, and one case meshes it wrong."
- **"Sooner than the cure" becomes:** "The filled hole is stopped first, by a check where the fill is decided: every boundary side must have mesh on its face's side and none on the other. It cannot refuse a face that meshes right today, and it does not wait on this decision. The cut follows; the check stays as a backstop."
- **"The text"**: the first addition is the sentence under 5; the second is text P.
- **Confidence, add:** "The foot as now defined leaves plain cylinders and plates with holes alone: `likely`, computed, not run."

## For the orchestrator

- **The foot is the one new finding of this round, and it is against a sentence both designers signed.** Put it to the other designer before the text goes to Ev. The lane can settle it without building the cut: count, over the suites, the boundary points past a chord under each reading of the foot. Under the nearest-point reading the count should be zero on every face that meshes today.
- **A narrow band I cannot rule out.** On a walked cone the fold read is taken in space and the crossing is in the unrolling, and the two need not agree at a tie. A face the walk meshes today could carry a point the rule calls past. The same count answers it.
- **The side check in `region.rs`** is offered as a form, not computed against the code's data. If the loop's direction is not at hand there, the other designer's point-in-polygon check does the same for the outer loop and needs a second test for a hole inside a hole.
