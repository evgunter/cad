TESSLANE fork 12, designer, round 8. (Read addendum-9.md, and `cdt.rs` / `trimmed.rs`'s notes on the coordinate floor. Nothing run.)

## 1. Is there an identity the code can read? Yes, for one kind of pair; it lives in the face's own boundary and in how a chord point's u is computed

**The pairs come from two coaxial arcs of one face that end at vertices of the same azimuth.** On the notched pipe the notch's side meets the cylinder along a ruling. A ruling is an edge whose pcurve on this face holds u constant, and it runs from a top-rim vertex to a bottom-rim vertex. So the two vertices are joined by an edge of the face that holds u. Their u is one value by construction: the ruling's stored u. Two things break that today:
- the vertex's u is read from each arc's pcurve at its end parameter, not from the ruling;
- a chord point's u is computed through the edge's parameter t, not in chart u.

**Identity 1 (vertices).** Where a face's boundary has an edge whose pcurve holds u, both its end vertices take that u. The face reads each vertex's chart u once, from that edge. Two rim arcs that end on the same rulings then have bitwise-equal end u.

**Identity 2 (chord points).** A rim arc's chord point k of n is placed at u_a + ((u_b − u_a)·k)/n in chart u, where u_a and u_b are its ends' u from identity 1, and t is solved from that u (the probe already bisects for 118 points). Two arcs with the same ends then agree bit for bit at equal counts. They also agree at counts in a power-of-two ratio, because scaling by 2 is exact in f64: fl(s·2k) = 2·fl(s·k), and fl(2x/2n) = fl(x/n). The chord schedule's pieces are dyadic, so its counts relate by powers of two.

**Coverage of the implementer's pairs:**
- **Covered, if both arcs end on the same pair of rulings and the counts are as written in chords:** 79/79, 18/18, 40/40, 8/8 on the cylinder, and 11/11 on the torus (if `a_rim_corner_is_the_lifts`' arcs end on two column-line edges).
- **Covered, if the counts are chords in a 2:1 ratio:** 79/158, 18/36 and 8/16.
- **Unclear:** 40/79. As points it is 39/78 chords, which is 2:1 and covered. As chords it is not.
- **Not covered as stated:** 79/119. 119 = 79 + 40 is an after-closure union count, and 79 and 119 are not in a power-of-two ratio. But those are pairs that arise *during* the cut, which under identity 2 would already be bitwise from their sources. So they may vanish once the sources agree.

**Traces I need, per pair (or per distinct rim pair):**
- (a) whether the two arcs' end vertices are joined, on this face, by edges whose pcurve holds u;
- (b) the two counts, in chords, before the cut;
- (c) whether the pair is a source pair (before the cut) or one the cut's closure created (after one pass).

The prediction: every source pair is (a) yes, with counts equal or in a power-of-two ratio, and the after-closure pairs disappear once the sources are bitwise.

## 2. If some pair has no identity

The final states:
- **A tolerance (dedupe at 1e-9·|u|).** It contradicts ratified text: `[mesh.sizing]`'s clearance bullet says "Nothing is merged or moved, and nothing asks whether two points are the same", and fork 11 left its unit "an aligned rim must not be cut by a rounding". I would not ask Ev for a tolerance, and I would not ship one silently.
- **One division at the source (the run of coaxial faces owns the division, and every rim's chord points are read from it).** This removes the cut, the closure and the bisection, and it removes chord-point near-pairs by construction. But it rewrites the chord schedule (today dyadic per edge, from each piece's speed bound) into a schedule per run. And it does not remove the vertex near-pairs, which still need identity 1. That is cleaner than the cut, but a larger question with its own count. I would not open it in this fork unless identity 1 and 2 leave pairs uncovered.
- **Residue refuses.** Two vertices on coaxial rims that agree to a rounding with no edge joining them (two independent features at one azimuth) are geometry the mesher cannot tell apart from two points. Under the cut the face refuses typed, `UnresolvedWinding`, as the probe saw. That is honest, but it is a regression on a face that meshes today, so the count must report how many such pairs exist on the ci set. If any exist, the cut waits and I fall back (§2 of my round 7: the one-rim sentence, with the removal kept, wide). If none exist, the text stands, and the residue is a row with a constructed body.

**My recommendation:** identity 1 and 2 go into the sentence's means, and the text stands with no tolerance. It falls back only if uncovered source pairs exist on the ci set.

## 3. Items 1 and 5 against my round 7 rule

- **Closure:** a fixpoint in at most 3 passes, nothing past the union of the run, no point from outside the run. It passes.
- **Rims that more than double:** issue896 13 → 30 (2.3×), r1/r2 44 → 104 (2.4×). My rule asks only that these be reported with the chain that spread them: issue896 and the probe corpora, each a run of four coaxial rims (3 passes). It scopes nothing; the triangle bounds (items 2–4) do that.
- **Where it acts:** cone 40 of 66 meshings, cylinder 79 of 787, torus 2 of 127. On cones it acts on most faces, so the cone's triangle growth is the number to read.
- **Sphere and the pole map are not reached.** The sentence must not claim them as measured. If its scope is general, the PR says "no sphere face with two rims along an axis is in the ci set or on the pole map".

## 4. The guards: the sentence owes a definition of "rim", not a list of guards

- **"A rim is not a coordinate line unless it is one"** is already in "runs along one of its chart's axes". No words are owed.
- **A singular point (a pole or an apex) is not a rim point.** A pole row is a rim of zero length in space: it has no chords, so it has no chord points. The sentence should define *rim* as "a boundary edge of nonzero length whose curve on the face holds the other chart coordinate". The guard is then not an exception; it follows from the definition.
- **A face whose polygon holds one id at two u keeps its own columns (the #678 guard).** That is an exception, not a definition. Unless the unit reads columns there too, the sentence owes it as a stated exception with a row ("a face that sees one vertex at both ends of a period keeps its lattice's own columns"). I would want the count of such faces, and whether any of them folds.
- **For the 42 red rows without guards, I need the split:** outcome changes versus pin changes (digests and counts), and which outcome changes the definition above removes. Pin changes alone are expected and scope nothing.

## 5. The strike

It does not depend on (1), (5) or (6). It depends only on items (2) to (4): whether any face under the columns plus the cut needs removal for its outcome. The "δ row, which needs the removal" is the lane's own new row, pinning the signed rule's behaviour at δ 0.3. Under the strike it is withdrawn with the code, not counted as a need. Unless that row's cell is one where, with the columns and the cut in, removal still changes the outcome: the implementer should run that cell under the columns plus the cut, removal off and on.

## For the orchestrator, new
- Ask for traces (a), (b) and (c) of §1 on the 396 pairs (one line per distinct rim pair), and for the 42-row split of §4.
- The unit owes identity 1 and 2, with a debug assertion that no two chord points of one face's rims along an axis are distinct and closer than a few ulps. That assertion is a check, not a merge.
