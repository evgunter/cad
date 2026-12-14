# Round 5, for designer B (2026-12-14T20:54Z)

Two things have happened since your answer on M-c and M-d.

**1. M-e and M-f are in: `addendum-5.md` and `addendum-6.md` beside this file.** M-f is the two-rim body, the last term of the strike test you both signed. As the implementer reports it: at r 0.1, c 0.85 the inner face refuses on main, refuses under the signed removal, refuses under the columns hack with removal off, and MESHES under the columns hack with the signed removal on (one removal round, two nodes). At r 0.05 nothing measured meshes it. The hack takes its columns from both rims' points, and the two rims carry 7 and 9 points. Addendum 6 ends with what I have asked the implementer for next.

**2. The other designer's answer on M-c and M-d is below, verbatim.** You agree on the branch M-d selects and on the README text; you differ on which outstanding measurements must come back before the question goes to Ev.

## What I ask of you

One message, at most 120 lines.

(a) Your signed answer did two things with a face whose two rims along one axis are chorded differently: it set the case aside as a separate row, and it named the two-rim body in the strike test. M-f makes those pull apart. What is the final state now: of the rim sentence, of the removal paragraph, and of that face? Say what moved you, and whether the argument you gave before is answered. If the measurement does not yet let you say, name exactly the result that would, among those I have asked for or one I have not.
(b) Read the other designer's list of what blocks. Where it differs from yours, say whether you now hold yours or take theirs, and why.
(c) Your `## For Ev` section again only if (a) changes it; otherwise say "unchanged but for" and give the changed passages.
(d) `## For the orchestrator`, only what is new.

Read no other `analysis/` branch. Name no lane, session or model in anything meant for Ev.

---

## The other designer's answer on M-c and M-d, verbatim

TESSLANE fork 12, designer, on M-c and M-d. (Read addendum-4.md only. Nothing run.)

## 1. M-d against the strike test

**It selects STRIKE, pending two results.** With columns aligned, no face needs a removal round for its outcome:
- ci set: no face takes a removal round at all.
- The row's cells: all 10 cells × 5 δ mesh with removal on or off, with zero rounds (M-b).
- Pole map: removal fires on 30 sphere meshings, and with it off (odoff) the map is the same 39 meshing and 9 refusing, cell for cell. That is exactly the case the signed test was written for: it fires, and no outcome needs it.

The hack being torus-only does not weaken this. The strike test asks whether any face needs removal, not whether columns are aligned on that face. The sphere faces were read with their columns *not* aligned and still don't need it, which is the harder case.

Still unmeasured, and part of the test as signed:
- (i) The two-rim body (M-f), with removal on and off.
- (ii) The other arms under aligned columns (M-h), with removal on and off. Aligning a sphere's columns changes its triangulation, so the map has to be re-read under that.
- (iii) My "what would move me": fold and correction rounds per face on the 30 map meshings with removal off against on. M-d logs only the outcome there. Removal off is main's behaviour, whose most fold rounds on a meshing face is 12 against a budget of 32, so I expect nothing near the budget. It is a log read, not a run.

## 2. What blocks the question going to Ev

**Blocking**, because one of its results changes the README text or the branch:
- **M-h, other arms, removal on and off.** It sets the sentence's scope: "a rim along a chart axis" in general, or the torus only. And if an aligned arm needs removal anywhere, the branch moves to KEEP.
- **M-f, two rims chorded differently, removal on and off.** If it meshes only with removal, the branch is KEEP. If it refuses either way, it goes to its own row and STRIKE stands. The README sentence also has to say which rim's points the columns read, which depends on M-f.
- **Thinner tubes under the hack only (r 0.02 down to 0.002, removal on and off).** If aligned columns fold at some thickness and removal mends it, that is KEEP. The main-branch half of this run is not blocking.
- **The overhang wider than one column.** It tests the sentence's clause "keeps its step past the rim's ends". A fold there changes that clause.
- **(iii) above.** It is a log read.

**Not blocking**, because no result changes the text or the branch; these follow as rows:
- The corrected offset predicate over the 130 cells. It explains the cause, and the cure is measured directly; the For Ev text states the cause as "likely".
- M-e, third corners. Explanatory.
- M-g, tubes 0.09 and 0.095. That only tests the claim that removal is fragile, and under STRIKE removal's fate is already set by M-d. Its hack half is covered by the thinner-tube run.
- The odd cell on the row's own commit.
- Thinner tubes on main.

## 3. For Ev

**Decision asked: two changes to `[mesh.sizing]`. Add one sentence that lines the lattice up with the rim, and strike the removal paragraph you signed on PR 8761 today.** (likely)

**Terms.** A face's *lattice* is the grid of points the mesher lays inside it. Its *columns* are the grid's lines across the axis a rim runs along. A *rim chord* is one straight segment of the polygon the mesh uses for a curved boundary. A *fold* is a triangle whose orientation is opposite to its face's.

**The cause.** A thin torus less a box refuses on its inner half when a lattice column stands well inside a rim chord's span, away from its ends. On the inner half, the chord's middle sits nearer the axis than the surface beside it, so a triangle from that chord to such a node is a fold. The thinner the tube, the closer to a chord's end a column must stand: about 2° at tube 0.02. Today the columns are spaced over the face's own width and the chords over the rim's. They usually differ by one in count, and even with equal counts they drift. Over 130 cells at tubes 0.1, 0.05 and 0.02, every cell with unequal counts refuses. One cell with equal counts also refuses (tube 0.02, box at 0.95), its columns drifting 4° off the chord ends. ⟦the drift-against-tolerance check over all 130 cells⟧

**Change 1 (add to "Rim chords use the face's grid step"):**
> A rim and the lattice divide the axis the rim runs along as one: the lattice lays a line through each chord point of such a rim, and keeps its step past the rim's ends. Today's means: a face's columns are read from its rims' chord points. With a column at each chord's end, no node stands under a chord's middle, where a triangle on that chord can be wound against the face.

⟦Scope, from the run on cylinder, cone and sphere faces: unchanged if those are clean; otherwise headed "On a torus face", with what was measured on the others stated as a measurement.⟧

Measured with columns on the chord points, torus faces only:
- **The thin-torus cells:** all 10 refusing cells mesh at δ 1e9, 1, 0.3, 0.2 and 0.1, with no fold, removal or correction round. That includes the tube-0.05 cells and the 0.3-δ cells that refused even under the removal rule.
- **The ci set:** one torus face changes, and still meshes, with 52 and 60 triangles in place of 46 and 48. Every other face is unchanged.
- **The tubes:** a thinner tube ⟦meshes down to 0.002⟧. A window running more than a column past the rim's ends ⟦meshes⟧.

**Change 2: strike the removal paragraph** ("A lattice node that a triangle wound against its face joins to two boundary points is taken out for good…", through "…keeps the cure at its centre."). This strikes a rule you signed a few hours ago. It was signed to cure these thin-torus faces, and it cured only 2 of the 8 cells it was meant for (plus one outside the list). Change 1 cures all of them without it. Once the columns are lined up, removal changes no outcome anywhere it was measured:
- On the ci set it never fires.
- On the thin-torus cells it fires nowhere.
- On the sphere pole map it fires on 30 face meshings, and turning it off leaves the same 39 cells meshing and the same 9 refusing.

A mechanism that changes no outcome is one nothing needs. It also costs something: it takes out lattice nodes, and at δ 0.3 the δ correction put points back where they had been, and those folded. After the strike, every fold keeps the cure it had before PR 8761: a point added at its centre, and a typed refusal when the round budget ends. The removal's code goes with it, including its own round budget. ⟦Holds if: the two-rim body, other arms and thin tubes need no removal for their outcome⟧

**If that condition fails** (a face that meshes only with removal), the paragraph is kept, but its trigger becomes every lattice node of a fold, which is what its own reason, "the lattice node is the one corner the lane can give up", covers:
> A lattice node that is a corner of a triangle wound against its face (a fold) is taken out for good, and the face is triangulated again; no point is added for such a fold. A boundary point is fixed by the chords both faces share, and a point the fold's cure or the δ correction added comes back when it is taken out, so the lattice node is the one corner the lane can give up. A node taken out stays out, so taking out ends. A fold with no lattice node, one of boundary points alone included, keeps the cure at its centre.

That wording measured the same as the signed one on the ci set and the pole map, and meshes four cells the signed one does not.

**Left open, as separate items:** a face whose two rims along one axis are chorded at different points ⟦the two-rim body's result⟧.

**Provenance.** Both paragraphs being changed are agent-written text you approved ("this plan sounds good", PR 8761). Both changes can be reversed.

**Confidence.**
- Cause: likely.
- Change 1 cures the row: sure, measured.
- Change 1 costs nothing elsewhere: likely; measured on ci and the map, ⟦other arms⟧.
- Change 2: likely.

## 4. For the orchestrator

What the unit must do that the hack does not:
- **Read the rim's chord points from the chords themselves, not from polygon points with v == v0.** M-a saw one rim show a point fewer when an end vertex lands a rounding off v1. Columns then come from identity, with no 1e-9 dedupe tolerance.
- **Give each column gap its own cell bound.** The hack uses the smallest gap everywhere, which shrinks the bound for every cell. Columns become a list, like rows.
- **Continue at the step past the rim's ends.** The hack lays no column there, because no overhang in the sweep reached a step.
- **Say which rim's points the columns read when the two rims differ** (from M-f), and compose with `repeat_columns`' pole guard.
- **Reach every arm M-h shows clean**, and scope the sentence to those.
- **If STRIKE:** remove `Candidates::take_out`, the barred places, `correction::point`'s barred-side skip, `MAX_REMOVAL_ROUNDS` and `removal_budget`, the "Taking a lattice node out" module docs, and FoldedTriangle's cure clause. The README's second signed paragraph goes, and the bullet ends at "…a function of that reach." The lane's branch `tesslane/lattice-node-out` then carries code with no README behind it, which is sequencing.
- **Rows:** pin the 10 cells meshing at the five δ, and pin r 0.02 c 0.95. Close the thin-torus row on landing.

Rows to file:
- **The boolean panics** at r 0.1 c 0.9 and r 0.05 c 0.95 (`topo::boolean::subtract` or its body, unread). Likely a topo defect, not this fork's.
- **Whether the torus row's table of r 0.02 ("none" refuses) was read on a different main.** Only if the odd-cell-on-the-row's-commit run says main moved.
