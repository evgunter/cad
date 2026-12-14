# Round 2 (2026-12-14): the other designer's round 1 answer

Both round 1 answers are in. You have each moved, and toward each other: both now hold that the lattice's lines should pass through the rim's chord points. What still differs is what becomes of the removal Ev signed: whether its trigger is widened now, kept as signed, or struck, and on what evidence. The other designer's round 1 answer is below, whole.

The implementer's probe is running, in this order: (a) the count predicate on every swept cell; (b) the columns hack on the refusing cells, δ 1e9 to 0.1, signed removal on and off; (g) tubes 0.09 and 0.095 at c 0.56 and 0.85 under main, signed, any-node removal, the hack, the hack with removal; (c) any-node removal over the ci set, the pole map and the cells; (d) the columns hack over the ci set and the pole map, and whether any face still takes a removal round; (e) third corners; (f) two rims chorded differently. Added from round 1: the hack on every arm with a rim along a chart axis (cylinder, cone, sphere latitude rims), not the torus alone; the outer half, per face, under the hack; two cells either side of a count boundary. No result has landed yet; each goes to both of you as it does.

Answer by `send_message`:
1. **What in it moves you and what does not**, with the argument or fact.
2. **One final state, written so it does not wait on the measurements**: the README text you would have Ev sign, and for the removal a rule of the form "if measurement X shows Y then this text, else that text", each branch written out. If you and the other designer can sign the same conditional, that is agreement; say exactly which words you would not sign.
3. **Anything the measurements could show that neither branch covers.**

Keep the `## For Ev` section current and the `## For the orchestrator` section.

---

TESSLANE fork 12, designer, round 1 answer. (Read round1-for-A.md only; checked its count table by hand on four cells; nothing run.)

## 1. What moves me, and what does not

**Moves me: the count predicate.** Rim arc = 360° − 2·acos(c/R), face window = 360° − 2·acos(c/(R−r)), each cut into ceil(span / 50.625°) pieces. I checked it by hand. At r 0.1, c 0.56 it gives 248.1° → 5 chords against 257.0° → 6 columns: differ, refuses. At r 0.1, c 0.5 it gives 240.0° → 5 against 247.5° → 5: equal, meshes. At r 0.05, c 0.85 it gives 296.4° → 6 against 307.0° → 7: differ, refuses. At r 0.02, c 0.85 it gives 296.4° → 6 against 300.3° → 6: equal, meshes. That last cell is the case my report could not explain (r 0.02 meshing everywhere though the chord's middle is inside the hole), and the predicate explains it. A cause that predicts every tabled cell both ways, and explains the one my reading left open, outranks a cure that meshes some cells by deleting most of the lattice. It also acts where the defect starts. The rim-chord rule's own reason ("a rim chord point that the grid did not place creates triangles the cell bound does not cover") is not met by an equal step with a different count. That is a means that misses its principle, which is exactly what the PR 9181 rule says to fix. (sure on the arithmetic; likely on the cause, until measurement (a))

**Moves me: the δ 0.3 point.** I had read that line of the lane's report as "no regression" and missed what it means. At δ 0.3, after removal, a correction point lands where the node was, and the δ correction refuses or folds there. So removal fights the correction on the very cells it is meant to cure. A cure that keeps the lattice and aligns it does not have that fight. (likely)

**Does not move me: "keep the signed sentence as it is", stated without qualification.** The signed text's last sentence, "every other fold … keeps the cure at its centre", still sends a fold that has a lattice node to a cure the trace (7e) shows cycling. Under A no measured cell reaches such a fold, so nothing calls for widening. My answer is therefore conditional, below, and not a disagreement on the main point.

## 2. Is my earlier argument answered?

- **Widening the trigger (B):** answered as a cure. Under the column alignment the folds my widening was for are never made, so its evidence goes. Not answered as a matter of text: the signed trigger is still narrower than its reason. The other designer concedes the wording I proposed ("any lattice node of a fold") if removal is ever widened. What is left is one conditional, settled by measurement (d).
- **The r 0.05 claim:** both reports agree that "no third corner clears it" is wrong. The other report adds why: with 7 columns against 6 chords, every column is near a chord's middle. That replaces my unanswered measurement 2 with a predicate. My rim-to-rim point still stands: a triangle with a corner on each rim always folds. That is why removal fails there.

## 3. Recommendation now: I hold the other's answer (A)

**Final state.** On a face where a rim runs along a chart axis, the lattice's lines across that axis pass through the rim's chord points. Beyond the rim's ends the lattice keeps the face's step. Columns become a list, as rows already are. The signed removal stays as signed for now. It is struck if measurement (d) shows no face takes a removal round under A, and widened to "a fold's lattice nodes" only if (d) shows a removal leaving a fold of lattice nodes that then cycles. README text: one principle sentence in the rim-chord rule, with its current means marked as such:

> A rim's chord points and the lattice's lines across the axis the rim runs along are one division: the lattice lays a line through each chord point of such a rim, and continues at its step past the rim's ends (the current means: columns read from the rim's chord points).

Confidence: A over removal, likely. A meshes the eight cells at δ 1e9 and 1, likely (computed only). A is neutral elsewhere, unsure.

**What would move me back:** measurement (a) finds a cell where the counts differ and it meshes, or agree and it refuses. Or (b) shows A leaving folds at δ 1e9 or 1. Or (d) shows A changing outcomes for the worse on the ci set or the pole map.

## 4. The measurements

The decisive ones are (a), (b) and (d). (a) tests the cause. (b) tests that A cures at the cells. (d) tests that A is neutral elsewhere, and whether the removal still earns its place. (c) only decides the conditional text. (e) is now mostly answered by the predicate; it confirms it. (f) is the case A leaves.

Missing from the list:
- **(g) A on every arm with a rim along an axis, not only the torus.** The sentence above would bind every face where a rim runs along a chart axis, so it should be measured on all of them before it is written that way. That means cylinder and cone faces (rims at constant v), and sphere latitude rims. If the hack in (d) is torus-only, the README sentence must name only the torus, or (d) must run on all of them.
- **(h) The opposite inequality on the outer half.** There the window is narrower than the rim (c/(R+r)), so the counts can differ the other way. The fold read says the outer half's chord triangles are on the correct side, but under A its columns move too. Count how many outer-half faces change outcome under A; (d) covers this if it logs per face.
- **(i) Cells within 1% of a count boundary** (r 0.1, c 0.54 is at 5.012). The window is read from polygon points, so the predicate's edge depends on rounding, not geometry. Pick two cells either side of a boundary.

What would move me in each:
- (a): one exception both ways reopens the cause.
- (b): a fold at δ 1e9 or 1 under A moves me back toward removal as a fallback. Folds only at δ ≤ 0.3 make that a correction-point question, another row.
- (c): matters only under the conditional.
- (d): removals 0 everywhere under A means strike the signed removal; any outcome worsening means A needs rework.
- (f) and (g): a refusal under A becomes its own row (the chord cut, or N), not this fork.

## For Ev
**Recommendation (likely): fix the count, not the fold.** Every face in the row that refuses has a rim cut into one fewer chord than the lattice has columns over the face. Some column then stands under a chord's middle, past the chord, and every triangle there is wound wrong. Lay the lattice's lines through the rim's chord points: rim and lattice become one division. Then no node stands under a chord's middle and nothing needs removing. The predicate (rim chords ≠ face columns ⇔ refuses) fits every tabled cell, including the thinnest tube, which never differs and never refuses. Removal, the other answer, meshes only the tube-0.1 cells, by deleting most of the lattice, and fights the δ correction at δ 0.3. Add one sentence to "Rim chords use the face's grid step": the principle (rim points and lattice lines across that axis are one division), then its current means. The removal you signed today stays for now; if, once the lattice is aligned, no face anywhere takes a removal round, I would propose striking it as a mechanism nothing needs. Confidence: cause, likely (computed, measurement under way); cure, likely; neutral elsewhere, unsure until measured.

## For the orchestrator
I now hold the other designer's answer. My wider-trigger answer is withdrawn as a cure. It survives only as text conditional on (d), with the wording both of us already agree on. Add (g), (h) and (i) to the probe's list, and (g) in particular before any README sentence says "a rim along an axis" in general.
