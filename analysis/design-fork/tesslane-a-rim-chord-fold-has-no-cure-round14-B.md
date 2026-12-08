## Round 14 answers

Nothing run. "Read" means the lane's 7i reports and `crates/mesh/README.md`; "computed" means by hand.

**1. G is not true of every face the test fires on. MOVED to M.**
- The withdrawing designer's computation stands as described. I did not redo it.
- "Only just inside" fails at five pieces a turn: 9% of the lens's depth on a frustum of radii 0.9 and 1.
- "The only triangle that chord can take" needs coaxial rims and no second point as close to the chord. My own round 13 argument for it assumed that same thing ("a point nearer the chord than any other apex").
- I see no sentence of that shape that survives without restating the test, so I do not keep G.

**2. M answers the objection, and each clause is true of what was read. STANDS.**
- **The idiom.** The README states measured reasons for `MAX_FOLD_ROUNDS`, the cone's rows and `MAX_CORRECTION_ROUNDS` (read, about lines 165 to 184). Each says "measured", bounds itself to what was read, says "held by no row" where none holds it, and names where the table is. M does all four. A measured reason, bounded and marked, is not a universal claim, so the objection I raised in round 13 is answered.
- **"A point on no plane, cylinder or cone face that meshes right."** True: T2 is 0 on every such face in the ci set and on the added bodies, at both N (read).
- **"And on each one there whose chords make its mesh refuse or come out wrong."** True. T2 fires on the frustum, the flat ring, the filled hole, the D prism, the disc whose hole sits at 0.90 at five pieces a turn, and the tangent-rod disc at δ 1e9 (read). The tangent-rod disc at δ 0.01 does not fire, but the lane did not settle that its non-manifold mesh is wrong, nor that chords cause it, so that body is not one the clause names.
- **"On a torus it finds points far across the face where nothing is wrong."** The lane says "nearly all right meshes", 1,369 firings in 26 tests at five pieces a turn. The clause is true of the points it describes, and makes no claim that every firing was on a right mesh. I accept it.
- **The cylinder and cone sentence.** It restates the test and the measured band; it claims nothing more.
- **The plane sentence.** It is the crossing argument, proved.

**3. The default of M is right. STANDS.** It claims less, and every clause is read or measured. What it costs is small and stated: a right face outside what was read, if it fired, would gain a rim point, and it would neither refuse nor mesh wrong.

**4. The first addition I sign, whole: M as written, unchanged.**

"On a plane, cylinder or cone face no boundary point stands in the lens of a chord of the same face, between the chord and its arc. Where one does (read in space: the triangle of the chord and the point is wound against the face, by the one fold read; and the point of the chord's arc nearest it, its foot, is strictly inside the arc, with the point on the face's side of the arc there), the chord takes a point at such a foot, until none stands in a lens. On a plane such a point lies outside what the face's chords bound, though the face holds it: the chorded boundary crosses itself, or its loops no longer nest as the face's do, and no triangulation of that boundary is the face's. On a cylinder or cone the chord leaves the surface, and its triangle with such a point is wound against the face even where the unrolled boundary does not cross. The rule names these three surfaces on a measurement, held by no row: over `mesh`'s ci set and the bodies added to it, at eight and at five pieces a turn, the test finds a point on no plane, cylinder or cone face that meshes right, and on each one there whose chords make its mesh refuse or come out wrong; on a torus it finds points far across the face where nothing is wrong (the tables are in PR 8761's body). Every face is read against the same chords and the cuts of a round are applied together, so no order of edges is read."

## For Ev: changed parts only

I take the other designer's round 13 parts:
- "Why these", the rule 2 bullet and the "only these three surfaces" bullet;
- "Confidence", the line on what rule 2 touches outside what was counted.

My round 13 lines for "Not chosen" (the torus line, with the sphere not tried) and "Not covered" (a torus or sphere face with a lens point refuses, or the new check stops it) still stand.

## For the orchestrator

- **Converged on M.** The one wording point I raised in round 13, naming the torus rather than "does not unroll", is in M.
- **Bodies to count before rule 2 is built,** per the other designer's list, which I support:
  - a cylinder face and a cone face, each with a small hole in a chord's lens;
  - a cylinder cut by a steep oblique plane.
- **Pin the right bodies in one row:** the dovetails, the notched pipe, the plain cylinder and the plate with a hole, so that "held by no row" names that row.
- **Check before the PR goes to Ev:** that PR 8761 is the PR carrying the tables, as M names it.

