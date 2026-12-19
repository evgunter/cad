Designer A, corner fork, round 9 (brief ad936775ac1)

Nothing new was run this round. Everything below reads from the lane's four messages and from my own round-7 logs on `069093baf`.

## Upshot

Question 2 is the crux, and I think its answer makes the line cut unnecessary.
- Round 5 made every corner's end the joint's one enclosure. But a corner on a held line has no uncertainty along the held axis: it lies on the line, and the line's stored value is exact at `f64`.
- Taking the joint's outer bound along that axis widens the face's window past a line the face does not cross.
- That widening is what makes the sliver at 10v5, the bore wall's (−5.77e-15, 1.100000000000001), and very likely the notched donut's lopsided window.

## 1. What should land now

**Not D** (sure).
- **Cone wedge −4.72 moved, every ε:** this is natural geometry at the default ε. Under PR 8299, that alone disqualifies D as it stands.
- **Vertex-on-face mirrored at 1e-12 and 2e-13:** this is a natural body at tolerances near the floor.
- **Whose fault (likely):** both are faults D exposes, not D's own. They are the same family as the cut rod under B. A cut puts a line, or a corner's line, on a cell's side, and the presentation of a corner whose line lies on the side (`graph_read`, `present_corner`) has no reading.
  - D's narrowness cannot keep that from happening; it only makes it rarer.
  - I have not traced either refusal (unsure which reading fails).

**Not B, and not B with the side extension** (sure). Both cost the cut rod turned, at the default ε.

**Not (c)** (sure). It keeps a slack and does not take the seam.

**My recommendation:** round 5 corrected as in question 2, with no line cut (likely, pending measurement 1).
- If measurement 1 does not close the notched donut, land round 5 alone with the notched T−P mirrored and the seam B−A mirrored pinned as known refusals at 1e-12 and 2e-13. That is my round-8 choice (a), and it is still the fallback (sure that it beats B and D on natural geometry).

## 2. Round 5's window past a held line

**Yes: stop at the line's stored value.** My reading is that this is round 5's principle read correctly, with its current means changed, and PR 9588's body should say so (likely).
- **The principle:** a corner is one value, read as one enclosure, so that every reader agrees.
- **What breaks it:** along a held axis, the readings agree on more than the hull. The line holds that coordinate exactly, and the joint's enclosure contains it. Taking the outer bound there reads the corner wider than any reader needs, and lets the window cross a line the face lies wholly on one side of.
- **This is not the meet we withdrew.** That meet intersected two readings that might not overlap. Here the coordinate is topological: a vertex that ends an edge on a held line has the line's coordinate.
- **The rule:** along the held axis of a held line, the corner's end, the extent's end and the window's end are the line's stored value. Along the moving axis they stay the joint's one enclosure, as round 5 has it. The bullet is unchanged.

**What it should remove:**
- **The sliver at 10v5** (likely): the window starts at v = 0, not −2.28e-15, so no sliver past the line exists to be presented.
- **The bore wall** (likely): the rims are held lines at 0 and 1.1, so the extent reads (0, 1.1) again.
- **The seam window's 3.01e-15** (unsure): 3.01e-15 is wider than the joint's 7.0e-17, so something else widens it, perhaps a turn's enclosure. If the window ends at the seam's stored 2.78e-17, the strip (2.78e-17, 7.0e-17] falls outside it, and the cover reads "holds" at 11v1.
- **The notched donut** (likely, and the important one): its window (−1.5707963267949066, 1.5707963267949072) is ±π/2 widened about 1e-14, unevenly, which is joint widening.
  - If the face's v ends are held lines stored at ±1.5707963267948966, the window is symmetric to the bit and halves to exactly 0. The cut then lands on the line v = 0 with no line cut at all.
  - That is a symmetry here, not a general guarantee. The general point is weaker but sure: a window built from stored values places no cell side within a rounding of a line by accident of a hull.

**The two slow-set rows** (the cone top against the box edge, the wedge through the collar) also failed before round 5.
- If the bisection lands them on a window or extent widened past a held line, I expect this correction to take them (likely).
- If it lands them on the bullet itself, meaning the three-way reading with no slack refuses natural geometry at the default ε, my answer changes. That is a question for Ev about the bullet, and it would block the unit until answered.

## 3. Deciding measurements

1. **Build the corrected round 5 (held axis = the line's stored value; no line cut). Run the eight bodies at all four ε, plus the slow set.**
   - First, print 4v1's v window ends on the notched T−P mirrored at 1e-12. Expect ±1.5707963267948966 exactly, and a first V midpoint of 0.
   - This settles question 2, and whether any line cut is needed.
2. **For D's cone wedge −4.72 moved:** print the failing cell's presentation, the lines and corners on its sides, and which reading returns Local or fails the departure.
   - A corner whose line lies on a cell side means the fault is exposed (the corner presentation's gap). Anything else means it is D's own.
3. **The bisection of the two slow-set rows, rerun on the build from measurement 1.**
   - If they pass there, the window widening caused them.
   - If they still fail, take the failing value's provenance: a stored line, a joint bound, or a hull of many.

Confidence overall: likely on question 2's mechanism, and unsure on the seam's 3.01e-15 until measurement 1 shows it.
