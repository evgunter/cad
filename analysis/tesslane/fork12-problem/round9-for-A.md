# Fork 12 — round 9, for designer A

Read nothing new first: addenda 9 and 10 are what round 8 answered, and nothing has been measured since.

## The other designer's round 8 answer, word for word (on addendum 9)

> TESSLANE fork 12, designer, round 8. (Read addendum-9.md only; nothing run, nothing traced in code this round. The withdraw rule on rims agreeing to a rounding was mine.)
>
> **1. Is there an identity to read with no tolerance? Not in the chords as they are made today.** Each arc is chorded uniformly over its own span, from its own end vertices: point k of n at t0 + k·(t1 − t0)/n. Two coaxial arcs land the same azimuth only when their ends happen to stand in a rational relation (a whole circle from the seam and a half circle from the seam; 79 and 158; 8 and 16), and then they agree through two different float computations. Nothing upstream says they are one point: no shared vertex, no shared schedule. That covers every pair the lane lists, 11/11 on the torus included. An identity could only be *made*, by changing where chord points come from (2 below). I cannot read 79/119 or 40/79 as multiples either; a fact I need traced: for those two pairs, each rim's span, its end vertices' u, and whether the lane's figures count points or chords.
>
> **2. The final states. I change my answer: neither the cut with a tolerance nor no rule, but the division made one at its source.**
>
> - *The cut as probed, with a tolerance.* It needs "are these two chord points the same?" answered by a new constant (1e-9, twice in the probe). `[mesh.sizing]`'s clearance bullet says nothing asks that, and without the constant faces that mesh today come back `UnresolvedWinding`. I hold what I wrote: I would not ask Ev for it. It is also costly in a way I underrated (3 below).
> - *One division at the source (what I now recommend weighing).* The principle Ev would sign is unchanged: the rims a face has along a chart axis and its lattice divide that axis as one. The means changes. Today each rim divides its own arc and the cut then unions them. Instead the **axis** owns the division: the turn divided into n equal parts from the chart's own origin, and every rim along that axis takes the division's points that fall inside its arc, plus its own two ends; the columns are the same points. n is the largest count any rim of the coaxial run asks for (one number carried across shared rims, in place of a set of points). Then:
>   - two rims' interior chord points are the same value by construction (point k of n of the same turn): compared as integers, no tolerance, no cut, no closure over point sets, no bisection;
>   - nothing interleaves, so nothing doubles (3 below);
>   - the columns need no deduplication: they are the division.
>   What it leaves: an arc's **end vertex** standing within a rounding of a division point (the notched pipe's vertices are on the seam, which is the chart's origin). That is one comparison, vertex against division point, and it is the question the body's own tolerance already answers everywhere else (is this piece of edge shorter than the body's ε). Reading the existing band there is not a new constant; but it is a new reader of ε, the eps inventory is pinned, and Ev should be told so in one line.
>   Computed on the fork's bodies: the two-rim torus's rims become 8 chords (whole) and 8 (cut: 31.8° to 45°, six of 45°, 315° to 328.2°) against the cut's 14 and 12; every node then stands at a chord end of both rims. The one-rim cells keep their count. Not run.
> - *Not at all* (one-rim sentence, removal kept): the fallback if the above fails its run. It refuses the thin two-rim body and its removal wording is unsettled (addendum 8).
>
> Order on the merits: one division at the source, then the fallback, then the cut with a tolerance. The first makes the bad state (a node inside a rim chord's span; two near-equal points) unrepresentable where the cut detects and patches it.
>
> **3. The count against my round 7 rule.**
> - *Where it acts:* cylinder 79 of 787, cone 40 of 66, torus 2 of 127. It is overwhelmingly a rule about cylinders and cones, where no fold of this kind has been shown, and barely touches the surface it was found on. Sphere and pole map not reached: nothing is measured there and the sentence cannot claim them.
> - *Closure:* passes my test (at most 3 passes, no rim past the union of its run).
> - *Doubling:* this is the cut failing in spirit though not by my letter. 13, 13, 8, 11 → 30 each; 44, 44, 25, 37 → 104 each; 63 + 66 → 126 + 130. Every rim of a run ends at about the sum of the run, because two uniform divisions of different phase share almost no point. My triangle test (no non-torus face more than doubles; 10% in total) will, I expect, fail on these when (2) to (4) land. Under one division the same runs end at about the largest count (44, not 104).
> - *Rims agreeing to a rounding:* 396 pairs with no identity. By my rule, withdraw the cut **as probed**. I do, in favour of the form above.
>
> **4. The guards.** They are three different things:
> - *"A rim that is not a coordinate line is not a rim"* is the sentence's own definition ("along one of its chart's axes"). No new words.
> - *"No singular point as a rim point"*: a pole or an apex is a point, not a rim, but the 42 red rows say the code had to be told. The sentence owes a clause: a rim here is an edge whose image is a coordinate line of the chart; a side collapsed to a pole or apex is not one.
> - *"A face whose polygon holds one id at two u keeps its own columns"* is an exception to the rule, not a reading of it: such a face is left where a node can stand inside a chord's span. The README should not hide it. Either the unit removes the exception (compose the division with `repeat_columns`' guard) or the text says the rule does not reach that face and a row carries it. The lane is counting those faces; I need the number, and whether any is a torus face.
> So: one sentence still, with one defining clause, and one stated limit unless the unit closes it.
>
> **5. The strike.** It depends on this in one way only. The removal is struck because, with the rims agreeing, no measured face reaches it. If the rims are made to agree by one division at the source and that meshes the two-rim body with removal off, the strike stands exactly as written. If no tolerance-free form lands, we are at the fallback, the removal stays, and its wording is reweighed. Nothing in (1), (5) or (6) bears on the removal itself.
>
> **A run that would settle 2** (the probe has every piece): chord points of every coordinate-line rim on an analytic face laid at u = origin + 2π·k/n inside the arc, plus the arc's ends, n the largest count asked in the coaxial run; a division point within the body's band of an end vertex is not laid; columns the same points. Cells: the ten one-rim cells and the four two-rim cells (removal off), then the ci set. Report: outcomes against baseline; rim counts before and after on the bodies of item (5) (I expect 44, 44, 44, 44 where the cut gave 104); the shortest chord laid on each rim as a fraction of the step (this is the new hazard: a short end piece); how many division points the band dropped; any face where the #678 guard kept its own columns.
>
> **What I am unsure of, said plainly.** I have not read how the chord schedule's dyadic pieces (`schedule.rs`, pieces between crease joints at n/m of the edge's n) would sit on an anchored division; if an edge's pieces must each be uniform on their own span, this is a deeper change to the chord pass than a cut, and that is a feasibility fact, not a ranking one. I have also not read DESIGN's rules for a new reader of ε. Both want a look before text goes to Ev, and a short end chord beside a thin face is a new shape whose effect on the fold I have only reasoned about (a node at the chord's other end does not fold; the vertex end has no column).
>
> ## For the orchestrator
> - Trace wanted: the 79/119 and 40/79 pairs (spans, end u, points or chords).
> - Count wanted: faces left on their own columns by the #678 guard, by surface kind.
> - If the other designer holds "the text stands, the unit owes a rule", the split is now about the means, not the principle: both of us keep the sentence's first clause. The second clause ("each such rim's chords are cut at the other rims' chord points") is the part I would no longer sign; I would sign "today's means: the axis is divided once, from the chart's origin, at the largest count its rims ask, and rims and columns alike take that division's points".
> - Tell the chord-lens-cut lane nothing has changed for it yet.

## The other designer's round 8 second half, word for word (on addendum 10)

> TESSLANE fork 12, designer, round 8, second half: changes only, on addendum-10.md. (Nothing run. My round 8 answer on 1 to 5 stands: the cut as probed is withdrawn in favour of one division at its source, pending its own run.)
>
> **6. What this run supports, by my round 7 rule: neither scope yet.**
> - *By the letter, on what was logged, it passes "every arm":* no outcome worse, no rounds risen, non-torus triangles +1.8% (under my 10%), largest single face 2.00 (at my limit, not over it), closure at most 3 passes.
> - *But it did not measure the state the sentence describes.* Rim columns were laid on 8 torus, 109 cylinder, 2 cone and 0 sphere face meshings. The seam guard kept the built columns on 127 torus and 267 sphere meshings, which is nearly every torus and sphere face in the set. Most of the rims the cut touched are on walked faces the probe does not log. So what is measured is "the cut is harmless to faces that mostly kept their old lattice", which is not the rule.
> - *And the guard is not neutral.* Tube 0.1, c 0.95 meshed at every δ under the unguarded torus hack (addendum 3: 172 to 236 triangles) and refuses at δ ≥ 0.2 under this run, 18 fold rounds, as on main. I infer (not traced) that its face 1v7 runs a whole turn, holds its seam vertex at two u, and was left on its own columns by the guard. If so, the guard's exception costs a cell of the tracker row, and it is the limit I said in 4 the README must not hide.
> - *The run without which I would not sign a scope:* the same run with the seam guard lifted on torus faces at least (or composed: rim columns laid, and `repeat_columns`' count rule applied to that list), with walked faces' triangle counts logged, and tube 0.1, c 0.95 in the controls. Results: no outcome worse and rounds as my table → the scope the table gives, torus included. Torus faces behind the guard turn red when it is lifted (as the 42 unguarded rows did) → the rule does not hold on a face with a seam as stated, and the sentence is scoped to faces without one, with a row; that would be a thin result and I would say so to Ev. The slow set is owed before landing, not before asking, unless the lifted run changes an outcome.
> - This applies to whichever means is run. If the one-division form (my answer to 2) is tried, it should be this run, not a third.
>
> **7. The control that went the other way: neither a probe defect nor yet evidence about the rule; it is evidence that "rim" is not defined, and I cannot tell the two readings apart from what is reported.**
> - The y = 0 cut on the inner face lies on the inner equator, v = 180°: a coordinate line holding v, coaxial with the two circles. By the sentence's words it *is* a rim along that axis, so the probe read it correctly. But it sits in the middle of the face's v window, not at its edge, and its end vertices (about ±32.6° at this cell, by my arithmetic) stand a few degrees from the cut rim's end vertices (±36.87°). Cutting every rim at every other rim's points, ends included, then lays chord points and columns 4° apart beside 45° ones.
> - Three explanations, each with what would show it:
>   1. *The short pieces.* The fold's corners include a point at one of those near-paired azimuths. Then it is the hazard of cutting at other rims' **end vertices**, and the rule should share interior chord points only (which one division at the source does by construction: ends belong to their own rim).
>   2. *The guard.* 1v7 has a whole-turn window, so its columns were kept as built while its rims were cut to 18 and 14. Then the face was meshed with rims and lattice on different divisions: the cause this fork is about, made by the probe. Shown by: the log line saying whether 1v7's columns came from rims.
>   3. *An interior rim really is different.* A coaxial line at mid-window has lattice rows on both sides and constrains them differently from a rim at the window's edge. Shown by: the same run with the y = 0 arc left out of the cut (it should then reproduce addendum 7), and then with it in but contributing interior points only.
> - Wanted from the lane for this one cell (tube 0.05, c 0.8, δ 1e9): the first folded triangle's corners in chart coordinates; each of the four rims' chord u before and after; where 1v7's columns came from.
> - Whatever the reading, the sentence owes its definition of a rim to settle whether an interior coaxial line is one. That adds to the clause I asked for in 4.
>
> **8. The digest and byte rows.** Two things I wrote rest on them and I withdraw both as evidence:
> - in my round 7 `For Ev`, and in my reading of addendum 4, "every count and digest pin passes" was offered as showing the change costs nothing. Addendum 4 already had a face going 46 → 52 with those pins green; I should have asked then. Rows that stay green while the meshes they name move show nothing about the change.
> - what stands in their place is the per-face log (outcome, rounds, triangles), with its blind spots as stated in 6.
> Not for this fork to fix, but it should be a tracker row: `r1_probe_corpus_hashes`, `r2_byte_stability_report` and the mesh digests pass while faces in their bodies change triangle counts, cause unread. If those rows are meant to pin the mesh, they do not.
>
> **Changes to my earlier round 8 answer.**
> - In 3, "my triangle test will, I expect, fail": it did not on the logged faces (+1.8%; 2.00 at worst). The doubling of rim counts is real but lands mostly on walked faces, which are unlogged. I still rank one division at the source above the cut, on the tolerance (396 pairs, two constants) and on 7's first explanation, no longer on a triangle figure I do not have.
> - In 4, add: the definition of a rim must say whether a coaxial line inside the face's window is one; and the seam guard is now shown to matter on a row cell, so "one stated limit unless the unit closes it" becomes "the unit closes it, or the tracker row stays open for c 0.95".
> - In 5, unchanged: the strike depends only on the rims being made to agree by a form that needs no new tolerance and meshes the two-rim body with removal off. Addendum 10 weakens the evidence that such a form is in hand: under the general cut one two-rim cell refuses again. Until 7 is traced I would not tell Ev the two-rim face is cured.
>
> ## For the orchestrator
> - Where this leaves the question for Ev, plainly: the one-rim column sentence is measured and solid on the row's cells (ten of them, five δ, no round), except c 0.95 when a seam guard is in the way. The rims-agree half is not ready: its probed form needs a tolerance, its scope run sat mostly behind a guard, and its control regressed. If you need something to go to Ev today, it is the one-rim sentence scoped to the torus with the removal left as signed and the two-rim face a row; I would rather wait for the lifted-guard run and the trace in 7.
> - Rows to file from this addendum: the digest rows that do not pin; tube 0.1, c 0.95 against the seam guard.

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
