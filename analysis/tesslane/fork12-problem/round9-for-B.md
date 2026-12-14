# Fork 12 — round 9, for designer B

Read nothing new first: addenda 9 and 10 are what round 8 answered, and nothing has been measured since.

## The other designer's round 8 answer, word for word (on addendum 9)

> TESSLANE fork 12, designer, round 8. (Read addendum-9.md, and `cdt.rs` / `trimmed.rs`'s notes on the coordinate floor. Nothing run.)
>
> ## 1. Is there an identity the code can read? Yes, for one kind of pair; it lives in the face's own boundary and in how a chord point's u is computed
>
> **The pairs come from two coaxial arcs of one face that end at vertices of the same azimuth.** On the notched pipe the notch's side meets the cylinder along a ruling. A ruling is an edge whose pcurve on this face holds u constant, and it runs from a top-rim vertex to a bottom-rim vertex. So the two vertices are joined by an edge of the face that holds u. Their u is one value by construction: the ruling's stored u. Two things break that today:
> - the vertex's u is read from each arc's pcurve at its end parameter, not from the ruling;
> - a chord point's u is computed through the edge's parameter t, not in chart u.
>
> **Identity 1 (vertices).** Where a face's boundary has an edge whose pcurve holds u, both its end vertices take that u. The face reads each vertex's chart u once, from that edge. Two rim arcs that end on the same rulings then have bitwise-equal end u.
>
> **Identity 2 (chord points).** A rim arc's chord point k of n is placed at u_a + ((u_b − u_a)·k)/n in chart u, where u_a and u_b are its ends' u from identity 1, and t is solved from that u (the probe already bisects for 118 points). Two arcs with the same ends then agree bit for bit at equal counts. They also agree at counts in a power-of-two ratio, because scaling by 2 is exact in f64: fl(s·2k) = 2·fl(s·k), and fl(2x/2n) = fl(x/n). The chord schedule's pieces are dyadic, so its counts relate by powers of two.
>
> **Coverage of the implementer's pairs:**
> - **Covered, if both arcs end on the same pair of rulings and the counts are as written in chords:** 79/79, 18/18, 40/40, 8/8 on the cylinder, and 11/11 on the torus (if `a_rim_corner_is_the_lifts`' arcs end on two column-line edges).
> - **Covered, if the counts are chords in a 2:1 ratio:** 79/158, 18/36 and 8/16.
> - **Unclear:** 40/79. As points it is 39/78 chords, which is 2:1 and covered. As chords it is not.
> - **Not covered as stated:** 79/119. 119 = 79 + 40 is an after-closure union count, and 79 and 119 are not in a power-of-two ratio. But those are pairs that arise *during* the cut, which under identity 2 would already be bitwise from their sources. So they may vanish once the sources agree.
>
> **Traces I need, per pair (or per distinct rim pair):**
> - (a) whether the two arcs' end vertices are joined, on this face, by edges whose pcurve holds u;
> - (b) the two counts, in chords, before the cut;
> - (c) whether the pair is a source pair (before the cut) or one the cut's closure created (after one pass).
>
> The prediction: every source pair is (a) yes, with counts equal or in a power-of-two ratio, and the after-closure pairs disappear once the sources are bitwise.
>
> ## 2. If some pair has no identity
>
> The final states:
> - **A tolerance (dedupe at 1e-9·|u|).** It contradicts ratified text: `[mesh.sizing]`'s clearance bullet says "Nothing is merged or moved, and nothing asks whether two points are the same", and fork 11 left its unit "an aligned rim must not be cut by a rounding". I would not ask Ev for a tolerance, and I would not ship one silently.
> - **One division at the source (the run of coaxial faces owns the division, and every rim's chord points are read from it).** This removes the cut, the closure and the bisection, and it removes chord-point near-pairs by construction. But it rewrites the chord schedule (today dyadic per edge, from each piece's speed bound) into a schedule per run. And it does not remove the vertex near-pairs, which still need identity 1. That is cleaner than the cut, but a larger question with its own count. I would not open it in this fork unless identity 1 and 2 leave pairs uncovered.
> - **Residue refuses.** Two vertices on coaxial rims that agree to a rounding with no edge joining them (two independent features at one azimuth) are geometry the mesher cannot tell apart from two points. Under the cut the face refuses typed, `UnresolvedWinding`, as the probe saw. That is honest, but it is a regression on a face that meshes today, so the count must report how many such pairs exist on the ci set. If any exist, the cut waits and I fall back (§2 of my round 7: the one-rim sentence, with the removal kept, wide). If none exist, the text stands, and the residue is a row with a constructed body.
>
> **My recommendation:** identity 1 and 2 go into the sentence's means, and the text stands with no tolerance. It falls back only if uncovered source pairs exist on the ci set.
>
> ## 3. Items 1 and 5 against my round 7 rule
>
> - **Closure:** a fixpoint in at most 3 passes, nothing past the union of the run, no point from outside the run. It passes.
> - **Rims that more than double:** issue896 13 → 30 (2.3×), r1/r2 44 → 104 (2.4×). My rule asks only that these be reported with the chain that spread them: issue896 and the probe corpora, each a run of four coaxial rims (3 passes). It scopes nothing; the triangle bounds (items 2–4) do that.
> - **Where it acts:** cone 40 of 66 meshings, cylinder 79 of 787, torus 2 of 127. On cones it acts on most faces, so the cone's triangle growth is the number to read.
> - **Sphere and the pole map are not reached.** The sentence must not claim them as measured. If its scope is general, the PR says "no sphere face with two rims along an axis is in the ci set or on the pole map".
>
> ## 4. The guards: the sentence owes a definition of "rim", not a list of guards
>
> - **"A rim is not a coordinate line unless it is one"** is already in "runs along one of its chart's axes". No words are owed.
> - **A singular point (a pole or an apex) is not a rim point.** A pole row is a rim of zero length in space: it has no chords, so it has no chord points. The sentence should define *rim* as "a boundary edge of nonzero length whose curve on the face holds the other chart coordinate". The guard is then not an exception; it follows from the definition.
> - **A face whose polygon holds one id at two u keeps its own columns (the #678 guard).** That is an exception, not a definition. Unless the unit reads columns there too, the sentence owes it as a stated exception with a row ("a face that sees one vertex at both ends of a period keeps its lattice's own columns"). I would want the count of such faces, and whether any of them folds.
> - **For the 42 red rows without guards, I need the split:** outcome changes versus pin changes (digests and counts), and which outcome changes the definition above removes. Pin changes alone are expected and scope nothing.
>
> ## 5. The strike
>
> It does not depend on (1), (5) or (6). It depends only on items (2) to (4): whether any face under the columns plus the cut needs removal for its outcome. The "δ row, which needs the removal" is the lane's own new row, pinning the signed rule's behaviour at δ 0.3. Under the strike it is withdrawn with the code, not counted as a need. Unless that row's cell is one where, with the columns and the cut in, removal still changes the outcome: the implementer should run that cell under the columns plus the cut, removal off and on.
>
> ## For the orchestrator, new
> - Ask for traces (a), (b) and (c) of §1 on the 396 pairs (one line per distinct rim pair), and for the 42-row split of §4.
> - The unit owes identity 1 and 2, with a debug assertion that no two chord points of one face's rims along an axis are distinct and closer than a few ulps. That assertion is a check, not a merge.

## The other designer's round 8 second half, word for word (on addendum 10)

> TESSLANE fork 12, designer: round 8, changes only after addendum 10 (my round 8 reply to items 1–5 was sent before it). Read addendum-10.md only. Nothing run.
>
> ## A second control went the other way, and the brief does not name it
> M-b had r 0.1 c 0.95 (face 1v7) meshing at all five δ with one-rim columns. This run has it refusing at δ ≥ 0.2 with 18 fold rounds, "as on main". So this run lost a cell M-b meshed. M-c had that cell meshing under the signed removal at 1e9, 1, 0.5 and 0.2. Both this cell and the two-rim r 0.05 c 0.8 bear on the strike: if either meshes under columns + cut with removal on and refuses with it off, that is a face that needs removal in the final state, and the branch is KEEP. The same goes for the lane's "δ row, which needs the removal", which is red in this run with removal off.
>
> **Blocking run R3:** columns + cut, removal signed and wide, on r 0.1 c 0.95, two-rim r 0.05 c 0.8, and the lane's δ row's body, at δ 1e9, 1, 0.3, 0.2 and 0.1. Outcome and rounds per face.
> - If none meshes only with removal: STRIKE stands.
> - If one does: KEEP (wide), unless R4 below shows the fold is the probe's.
>
> ## 6. What this run supports, by my round 7 rule
> **Neither scope yet.** Outcomes are clean on the ci set and the map, which is the necessary half. But the rule's evidence must come from faces where the rule acted, and it mostly didn't act:
> - columns were laid from rims on 8 torus, 109 cylinder, 2 cone and 0 sphere meshings, with 127 torus and 267 sphere kept by the seam guard;
> - the cut's rims sit mostly on walked faces, whose triangles are not logged.
>
> The triangle bounds I set (no face over 2×, ci total ≤ 25%) pass where logged: cylinder at most 2.00, sphere 1.44, total +1.8%. But those are bounds on a sample that leaves out most of the cones and the walk.
>
> **An improvement to the rule, prompted by the blind spot.** The cut's reason is lattice nodes under a chord's middle, and a walked face has no lattice nodes. So the cut should be read only from the rims of faces that lay a lattice. A walked face's rim takes points only where its edge is shared with such a face. That keeps the walk's meshes as they are unless a neighbour needs the points, and it aims the cost at where the reason holds. Sentence change: "The rims a face's lattice reads along one of its chart's axes, and that lattice, divide that axis as one: each such rim's chords are cut at the other such rims' chord points, …". I hold this unless R2 shows the narrower cut leaves a two-rim lattice face misaligned. It cannot, since that face's own rims are all cut.
>
> **Runs I would not sign a scope without:**
> - **R1: the seam guard lifted.** Rim columns on faces whose polygon holds one id at two u, composed with `repeat_columns`' #678 guard. Run on the ci set, the map and the controls, logging outcomes, rounds and triangles.
>   - Clean on an arm: no seam exception for it.
>   - A seam face regressing: the sentence carries the exception ("a face that sees one vertex at both ends of a period keeps its lattice's own columns") and a row, or that arm is scoped out.
>   - Sphere then gets its first rim-column faces. A sphere face clean under R1 lets the sentence name it. A sphere face with none in the sets stays "not reached".
> - **R2: walked faces logged (triangles, outcome)** under the cut as the probe has it, and under the narrowed cut above.
>   - The walk within my bounds under the probe's cut: either cut is fine, and I'd still prefer the narrowed one.
>   - Over the bounds: the narrowed cut is required.
>   - Cones in particular: 40 of 66 meshings are cut, and none is logged.
>
> **Scope from R1 to R3:**
> - **GENERAL:** R1 clean on torus, cylinder and cone; R2 within bounds; R3 shows no need for removal.
> - **TORUS:** the torus clean, and another arm regressing in R1 or over the bounds in R2 (under the narrowed cut).
> - **WITHDRAW** (the one-rim sentence with the removal kept wide): the torus itself regresses in R1, or R3 shows a torus face that needs removal and the fix isn't a probe defect.
>
> ## 7. The two-rim body under four coaxial rims
> The rim the probe added is a real rim by the rule's definition. On the inner face, the brick's y = 0 plane meets the tube on the inner equator (v 180°), which is a coordinate line holding v. So including it is the rule as written, not a misreading, unless the probe also took the y = 0 *section* where it is not a coordinate line.
>
> **It may be evidence about the rule's guarantee.** My argument that a node at a chord end's azimuth never folds used ρ < R, which holds because the v 90° and 270° rims are the face's farthest points from the axis. The inner equator is the face's *nearest* line to the axis. Nodes beside a chord of that rim have ρ > R − r, so at a chord end's azimuth they still lie past that chord's line seen down the axis. Whether that is the fold side for this face depends on the face's orientation there, which I have not computed. If it is, then aligning columns protects chords only on a rim where the face lies on the near side of the chord, and the sentence's "no node stands under a chord's middle, where a triangle on that chord can be wound against the face" claims the cure is complete where it is not. (unsure; this is the open point)
>
> **What tells them apart: R4.** On two-rim r 0.05 c 0.8 and r 0.1 c 0.95 under the run, at δ 1, give the first folded triangle's corners, which boundary edge each boundary corner lies on (v 90° rim, v 180° rim, v 270° rim, or the section curve), and each node's column against the nearest chord point of every rim.
> - **Probe defect:** a node standing inside some rim chord's span (a column missing).
> - **Neither, a different fold:** the fold's chord is on the section curve (x = c), which is not a rim; main refuses there too, so it is a fold outside the rule's domain and its own row.
> - **Evidence about the rule:** the fold's chord is the v 180° rim's, with its node at a chord-end azimuth. Then the sentence needs its claim limited to rims the face lies on the near side of, and the unit needs the cut not to import that rim's points where that harms. Plus one more run: the two-rim body with the cut reading only the v 90° and 270° rims, which is M-f′, already meshing.
>
> ## 8. The digest and byte rows
> Anything resting on "every digest and byte pin passes" rests on nothing here: those faces' meshes moved and the rows still passed, so they don't pin these meshes. Their code did run, since the probe logged changed triangles inside those very tests. I drop that phrase from my For Ev ("every count and digest pin passes" goes). What my claims rest on: check_mesh, the winding and δ checks, the volume rows, and the probe's per-face log. Those ran on the changed code, by the same evidence. For the unit, not this fork: a row on what r1_probe_corpus_hashes and r2_byte_stability_report actually hash, since a byte-stability row that stays green while its body's mesh changes either pins a different δ or body, or is not doing its job.
>
> ## Changes to items 1–5 as I sent them
> - Item 3 (where the cut acts): the "triangle bounds" now read from R2, not this run.
> - Item 4 (guards): the seam guard is no longer an open count; it is R1, and it blocks.
> - Item 5 (strike): it now depends on R3, not only on items 2–4.
> - For the orchestrator, the order: R3 (it decides the branch), then R4 (it decides whether the sentence's claim holds), then R1 and R2 (scope).

## What is and is not in hand

Nothing new is measured since addendum 10. With the implementer now, in this order (each comes to both of you as an addendum the moment it reports):
- **R3**: columns + cut, removal signed and wide, on r 0.1 c 0.95, the two-rim r 0.05 c 0.8, and the body of the implementer's own row that needs the removal, at five δ.
- **R4**: the first folded triangle on the two regressed controls: which boundary edge each corner lies on (the v 90°, 180° or 270° rim, or the section curve), each node's column against every rim's nearest chord point; plus two re-runs (the y = 0 arc left out; contributing interior points only).
- **R1**: the seam guard lifted, over the ci set, the pole map and the controls, guarded and lifted side by side.
- **R2**: walked faces logged, under the cut as counted and under a cut narrowed to the rims of faces that lay a lattice.
- The trace of the 396 rounding-near pairs (are the end vertices joined by a u-holding edge; is a vertex's u bit-equal to the ruling's; counts before the cut; source pair or closure-made), and what the digest and byte rows hash.
- Two tolerance-free probe arms, run under R1's and R2's conditions: chord points placed in chart u from ruling-read ends, cut with no tolerance; and the axis divided once from the chart's origin at the largest count its rims ask (preceded by a note on whether the chord schedule's dyadic pieces allow it).

## Round 9: what to answer

You and the other designer agree on the principle's first clause and that no tolerance is asked of Ev. You part on today's means. Answer from the text above; run nothing.

1. **The other's means, weighed.** State the strongest case for it against your own, as it would land: what the unit would have to build, what it leaves, what it changes on faces the rule does not need to touch. Then say whether you move, and to what.
2. **What would settle it between the two means.** Name, before the arms report, the outcome of each arm (and of R1 to R4) that would make you sign the other's means, and the outcome that would make you hold your own. If one means can be the fallback of the other, say in which order and on what evidence.
3. **The sentence.** The other designer's wording and scope are quoted above. Say which words of it you would sign as they stand, which you would not, and why: the principle first, each detail marked as today's means.
4. **"Rim".** Give the one definition you would put in the text, and say what it does with: a side collapsed to a pole or apex; a coaxial line through the middle of a face (the inner equator on the two-rim body's inner face); a face that sees one vertex at both ends of a period.
5. **The removal.** Whether it is struck or kept now turns on R3. Say what you would sign for each outcome of R3, in the README's words where the text changes.
6. **What goes to Ev, and when.** Ev signed the removal as it stands (PR 8761) and has not been asked anything of fork 12. Say whether anything is ready to ask today; if not, what the least set of results is after which you would ask, and what the question would be, in at most three sentences that need no knowledge of this thread.

End with your `For Ev` as it now stands, in full, or "not ready" and why.
