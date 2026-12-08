## Round 9 answers

**1. Text P.** Its reason, that the two boundary points are fixed so the lane's point is the one corner the lane can change, is true of every such fold. Text Q's lens of a longer side was computed on one cell only.

**2. I sign (ii).**
- In meaning, (ii) differs from (i) in one place: "one lies outside the loop that holds it" names which loop, a ring outside its outer loop. (i)'s "one lies outside another" does not.
- "No triangulation of that boundary is the face's" says the same thing as (i)'s "is the face wound outward", but claims no more than is needed.

**3. HOLD: the refusal goes in the classification, now. The chord pass's test comes with the cut, after Ev.**
- **The classification check.** A ring's points must lie inside its outer loop's chorded polygon, and the loops must not cross; otherwise the face refuses. It goes in the planar lane and wherever else a ring's polygon is classified.
  - It refuses only a face whose mesh would be wrong (sure). A ring outside its outer polygon is filled by the even-odd rule, and crossing loops already refuse as `Triangulation`.
  - It cannot refuse a body that meshes right today.
  - It decides nothing new. Fail-loud is already ratified, and a filled hole is a wrong mesh. So it does not wait on PR 8761.
  - It stays useful after the cut lands, as a check on every surface. The cut covers only plane, cylinder and cone.
- **The chord pass's test.** It is the rule PR 8761 asks Ev to approve, so building it now presupposes his answer.
  - Equating "a point past a chord with its foot inside" with "the loops do not bound the face" is sure on a plane, but only likely on a cone. A cone face that meshes right today could, in principle, be refused.
  - Detection and the cut in one place is the right end state. The fix owed now is the one that needs no ruling and can refuse nothing correct.
- **The refusal's name:** the same variant as item 3, "this face's chords do not bound it at this δ; δ is the lever". 7a's `Triangulation` on a crossing ring should refuse the same way.

**4.** Parked, as asked.

**5. I object to leaving the number of cuts to the code: the sentence as signed decides it.** "Where one does … the chord takes a point at that foot", read for every point past the chord, with "the cuts are applied together", means every offender's foot is cut in one round. That is the seven cuts on 7g's hole. To leave the count to the code, the sentence should read: "the chord takes points at the feet of such points until none stands past it". The suites' cut count is then the measure.

## Changed lines of `## For Ev`

- **Item 1:** text P's wording (the two boundary points are fixed for both faces, so the mesher's point is the one corner it can change; a point in a chord's lens is the plainest case).
- **Item 2's reason:** version (ii).
- **Add, after "What to do":** "Sooner, and not waiting on this decision: the mesher refuses a face whose hole lies outside its outer boundary's chords, or whose boundary chords cross, under item 3's name. Today such a face is meshed with the hole filled, and nothing refuses (measured). This refusal can only stop wrong meshes. The chord rule's cut then mends those faces."
- **The first text addition** says "the chord takes points at the feet of such points, until none stands past it", so that how many cuts a round makes is left to the code.
