# Round 6, for designer A (2026-12-14T20:57Z)

The other designer's round 5 answer is below, verbatim. Round 5 moved both of you, and not to the same place.

Where you now stand, as I read the two answers (correct me if I misread yours):
- Both: M-f is the cause again. With the two rims chorded at different points, no set of columns stands at both rims' chord ends.
- One of you widens the rule to the rims themselves (the rims a face has along one axis, and its lattice, divide that axis as one; each rim's chords cut at the other rims' chord points), makes the two-rim face part of this fork, and strikes the removal if a body whose rims are cut alike meshes without it.
- The other keeps the rim sentence as signed, keeps the removal in the every-lattice-node wording as what clears a node another rim's chord still catches, leaves the two-rim face on a thin tube to a row and the rims agreeing to a later fork, and returns to strike only if columns read from either single rim mesh the two-rim body without removal.
- Both have asked for the same measurement in different words (each rim cut at the other rim's chord azimuths, columns at the union, removal off and on). It is at the front of the implementer's list, with the single-rim runs after it.

## What I ask of you

One message, at most 80 lines. No measurement is in since round 5; this round is about the two final states, so answer it without waiting.

(a) Take the case where the rims-cut-alike body meshes with removal off at both tubes, and single-rim columns need removal at tube 0.1. Your two answers then differ. Compare the two final states as landed code and text, on the merits (`docs/prompts/designer.md` section 4), and say which you hold and what in the other's argument you accept or reject. In particular: is a rule that cuts a rim's chords at another rim's points one this fork should ask Ev for now, with what is known; and if the rims are cut alike, is there any face left that the removal is for?
(b) Say the same, briefly, for the other results the body can give (it refuses either way; it meshes only with removal).
(c) If you now agree with the other designer, say so plainly and give the one text. If you do not, state the split in two sentences as Ev should read it.

Read no other `analysis/` branch. Name no lane, session or model in anything meant for Ev.

---

## The other designer's round 5 answer, verbatim

TESSLANE fork 12, designer, round 5. (Read addendum-5.md, addendum-6.md, round5-for-B.md; arithmetic below computed by me, nothing run.)

**(a) The final state now: the rim sentence stands; the removal paragraph is KEPT, in the any-node wording; the thin two-rim face is a row. I withdraw "strike".**

*What moved me.* Two things, one measured and one I can state without it.

1. M-f at r 0.1, c 0.85 is the strike test's own counter-case: columns aligned, meshes with removal, refuses without. By the test as I signed it, that is keep.
2. The case is not an accident of the hack; it is structural. A face with two rims along one axis that are chorded at different points cannot have its columns at both rims' chord points. Whatever the columns are read from, some node stands inside a chord's span on the other rim. Something has to clear those nodes, and that is the role the signed paragraph gives itself: "a triangle from the chord to a node [in the lens] is the plainest such fold". I had set the two-rim face aside as a row and also put it in the strike test; those were inconsistent, and the test was the right one.

*Computed, to check M-f is that mechanism.* The uncut rim is a full turn in 8 chords (points every 45°); the cut rim is 296.4° in 6 chords of 49.4° (points at −31.8°, −81.2°, −130.6°, −180°, …). With both rims' points as columns, the uncut rim's columns at −45° and −315° stand 11.5° off the middle of a cut-rim chord: on the row beside that rim, 0.929·cos 11.5° = 0.910 > cos 24.7° = 0.9085, past the line. Every other column of either rim clears the other rim's chords (the nearest is 0.917 against 0.924). So exactly two nodes fold, and the lane measured exactly two taken out, in one round, no fold round after. That is the removal doing what its paragraph says, on a face whose lattice is otherwise whole, not a lattice being deleted to hide a misalignment.

*Is my earlier argument answered?* Yes for "nothing needs it": a face does. Not for "removal is no cure for a misaligned lattice": that stands and is why the rim sentence is still Change 1. The two now divide the work cleanly: the rim sentence puts columns where a rim's chord points are; the removal clears a node that another rim's chord still catches.

*Each piece.*
- **Rim sentence:** text unchanged. Its means needs one more clause the unit settles: with two rims along one axis, the columns are read from one of them (or both). The removal is what makes that choice harmless to correctness, which is a reason to keep it rather than to tune the choice.
- **Removal paragraph:** kept, worded for every lattice node of a fold (the text both designers already signed), with the signed wording as fallback if the wide spelling costs an outcome on this body.
- **The two-rim face at r 0.05:** refuses under everything measured. Its own row. Computed: with the tube that thin no single set of columns clears both rims' chords (a cut-rim column 9.3° off an uncut chord's middle gives 0.9646·cos 9.3° = 0.952 > 0.924), so the cure there is the two rims agreeing, which is the chord pass's matter and a later fork.

*What would move me back to strike:* item 1(a) of your list. If columns read from **either** single rim mesh r 0.1, c 0.85 with removal off, then no measured face needs the removal and the test selects strike again. I predict: cut-rim columns mesh without it (all clear by at least 0.007); uncut-rim columns do not (the −45° column is past by 0.0015, a thin margin, so this is the one to watch). If they split that way, the outcome would turn on which rim the unit happens to read, and keeping the removal is what removes that dependence.

*One result that would change the wording:* item 1(b), the wide spelling on this body. If wide turns r 0.1, c 0.85 from meshing to refusing, the paragraph stays as signed.

**(b) What blocks.** With the branch now keep, I take a shorter list than either of us had:
- **Blocks:** your item 1(a) and 1(b) on the two-rim body (branch and wording); M-h (the sentence's scope, and whether an aligned arm misbehaves).
- **I take the other designer's:** the pole-map log read (it is a read, and it is the only evidence on whether removal-off runs near the fold budget there).
- **I hold mine against theirs:** thinner tubes under the hack and the overhang do not block. Under keep, a face that needs removal there changes nothing; a fold in the overhang would be the hack not laying columns past the rim's ends, which the sentence already says the lattice does. Both can follow as rows.
- Not blocking, as both said: the corrected predicate, M-e (now in, and it confirms the cause from the other side), M-g, the odd cell on the row's commit.

**(c) `## For Ev`: unchanged but for these passages.**

*Opening line becomes:*
**Decision asked: two changes to `[mesh.sizing]`. Add one sentence that lays the lattice's columns through the rim's chord points, and reword the removal you signed on PR 8761 so it covers every lattice node of a fold.** Both designers ⟦confirm when the other's round 5 is in⟧ (likely).

*Change 2 is replaced whole by:*
**Change 2. Keep the removal, worded for what its reason covers.** With Change 1 in, the removal is no longer what cures the thin torus: no cell of the row reaches it. It is still needed on one kind of face: one whose two rims along the same axis are chorded at different points (a box that cuts one rim of a tube and not the other). Such a face cannot have a column at every chord point of both rims, so a node can still stand inside a chord's span on the second rim. Measured on that body (tube 0.1, box at 0.85): refuses today; refuses with Change 1 alone; meshes with Change 1 and the removal, which takes out two nodes in one round. The second paragraph of "The lattice keeps clear of the boundary" becomes:

> A lattice node that is a corner of a triangle wound against its face (a fold) is taken out for good, and the face is triangulated again; no point is added for such a fold. A boundary point is fixed by the chords both faces share, and a point the fold's cure or the δ correction added comes back when it is taken out, so the lattice node is the one corner the lane can give up. A node taken out stays out, so taking out ends. A fold with no lattice node, one of boundary points alone included, keeps the cure at its centre.

Why wider than you signed: the signed trigger (a node joined to two boundary points) leaves a fold that its own removal creates to the centre cure, which is measured not to converge on it; the reason given in the text covers every fold with a lattice node. Measured identical to the signed wording on the ci set and the pole map. ⟦on the two-rim body: wide against signed⟧. The removal's round budget goes (rounds cannot exceed the face's node count).

On the sphere pole map the removal fires on 30 face meshings and the outcome is the same with it off (39 mesh, 9 refuse, same cells): harmless there, not needed.

⟦If columns read from either single rim mesh the two-rim body without the removal: this change becomes "strike the paragraph", with the text of the previous draft.⟧

*"Left possible" becomes:* the same two-rim face on a thinner tube (0.05) refuses under everything measured; no choice of columns can clear both rims there, and its cure is the two rims being chorded at the same points, a separate question. Very thin tubes and a face running more than one step past its rim's ends are being measured.

*Confidence:* Change 2 (keep, wide wording): likely, ⟦sure on the branch once the single-rim runs are in⟧.

**(d) `## For the orchestrator`, new only.**
- Ask the lane, on the two-rim body, for the two folding nodes' places under the present hack with removal on: I expect row v 135° (the cut rim's side), u −45° and −315°. If they are elsewhere my reading of M-f is wrong.
- A measurement not on your list, non-blocking, for the two-rim row: split each rim by hand at the other rim's chord azimuths (`Body::split_edge`, as trace 7f did), then the hack with removal off, at r 0.1 and 0.05, c 0.8 and 0.85. If all four mesh, the row's cure is named (the rims agree) and it says whether removal is then unneeded again.
- M-f also reports the outer face 2v5 taking 4 fold rounds in every spelling. It meshes; worth one line in the two-rim row so nobody reads it as new.
- The unit's "which rim" rule must not be a merge of near-equal points: on the row's own body the two rims' points agree to rounding, and a union would lay two columns a rounding apart.
