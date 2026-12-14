# Round 3 (2026-12-14): the other designer's round 2 answer

Both round 2 answers are in and they are nearly one. As I read them (correct me where I misread):

**Agreed by both:**
- the cause (rim chord count against column count), and that tube 0.05 belongs to this fork;
- the sentence for "Rim chords use the face's grid step", scoped to the arms the measurement shows clean;
- if the removal stays, its trigger is every lattice node of a fold (the signed reason covers them all), with the signed spelling only if the any-node spelling is measured to cost an outcome; the round budget then goes;
- what is each its own row and not this fork: a correction point past a chord at δ 0.3 and below; two rims chorded differently.

**The one clause still open: when the removal paragraph is struck.**
- One of you strikes it when, with columns aligned, **no face takes a removal round**.
- The other strikes it when, with columns aligned, **no face needs removal for its outcome** (it may still fire, on the sphere pole map for instance, with every outcome the same as without it).

These differ exactly where removal fires and changes no outcome. The other designer's round 2 answer is below, whole.

Answer by `send_message`, briefly:
1. Is my reading of the agreement right? Name any item you do not sign.
2. On the open clause: which test, and the argument. If you can sign the other's, say so. If neither moves, write the split as the two-line choice you would put to Ev, each line with its one reason.
3. The final `## For Ev` section as it would go in the PR if this is the last round, with the conditional branches written out in full text. (It will be completed with the measurements when they land; write it so the measurements fill named blanks.)

Added to the probe's list from round 2: any-node removal with the columns hack on, over the ci set and the pole map; and per-face outcomes with removal on and off under the hack ("meshes with, refuses without", listed even if empty).

---

TESSLANE fork 12, designer, round 2 answer. (Read round2-for-A.md only. Nothing run.)

## 1. What moves me, and what does not

- **Moves me: tube 0.05 is the same cause and belongs to this fork.** I already conceded this in round 1, so it is no longer a difference between us. One question, one cause: rim count ≠ column count.
- **Moves me: removal's reach on the torus is an accident of thickness.** The inner equator clears the widest chord by 0.004 at tube 0.1 and not at all below 0.096. The fact is arithmetic I can check: cos 25.3125° = 0.9040 against 1 − 0.1 = 0.900. So removal is no cure for the torus at any thickness worth relying on. Tube 0.09 is the right measurement, and I adopt the other designer's prediction for it: removal refuses, aligned columns mesh.
- **Does not move me: widening the removal now, unconditionally.** The argument given is that removal also fires on 30 of 96 sphere-face meshings of the pole map, which aligned columns do not touch. But firing is not being needed. The lane measured outcomes on the map cell for cell, and they are the same as main under the signed rule and under W (39 mesh, 9 refuse, the same cells): the centre cure mends those folds without removal. So no measured face anywhere needs removal for its outcome once the torus is cured at its cause. A mechanism no outcome needs is a flaw by our own standard ("does every special case earn its place"). I agree completely that *if* removal stays, its trigger must match its reason ("any lattice node of a fold"). That is no longer in dispute between us. Whether it stays is what (d) and (f) decide, so I write it as a conditional below. The words I would not sign are "every lattice node of a fold is taken out" as an unconditional item 2.

## 2. One final state, conditional on the measurements

**Always (both branches)**, added to "Rim chords use the face's grid step", after its first paragraph:

> A rim and the lattice divide the axis the rim runs along as one: the lattice lays a line through each chord point of such a rim, and keeps its step past the rim's ends. Today's means: a face's columns are read from its rims' chord points. With a column at each chord's end, no node stands under a chord's middle, where a triangle on that chord is wound against the face.

Scope of "a rim along an axis": every arm the hack measured neutral on in (g). If (g) shows a change for the worse on cylinder, cone or sphere, the sentence names "a torus face" instead, and the other arms go to a row.

**Branch KEEP**, if (d) or (f) shows any face whose outcome under aligned columns needs removal (it meshes with removal and refuses without, at δ 1e9 or 1). The second paragraph of "The lattice keeps clear of the boundary" becomes:

> A lattice node that is a corner of a triangle wound against its face (a fold) is taken out for good, and the face is triangulated again; no point is added for such a fold. A boundary point is fixed by the chords both faces share, and a point the fold's cure or the δ correction added comes back when it is taken out, so the lattice node is the one corner the lane can give up. A node taken out stays out, so taking out ends. A fold with no lattice node, one of boundary points alone included, keeps the cure at its centre.

Code: `MAX_REMOVAL_ROUNDS` goes, because rounds ≤ the face's node count.

**Branch STRIKE**, if under aligned columns no face in (d) or (f) needs removal for its outcome (removal may still fire, but it changes no outcome). The second paragraph of "The lattice keeps clear of the boundary" is removed whole, and the code's removal path with it. Folds keep the centre cure and its typed refusal, as before PR 8761. The rim sentence above carries the reason that used to sit there.

Between the two I lean STRIKE, on the evidence in hand (likely). I would sign KEEP as written without objection if the branch condition fires. I believe the other designer can sign this conditional: it contains their any-node wording verbatim in substance, and differs only on whether "fires on the pole map" counts as need. (I say it does not, since no outcome changes.)

## 3. What neither branch covers

- (a) finds a cell where count mismatch and refusal disagree. Then the cause is wrong and both branches are void; reopen.
- (b) shows aligned columns meshing at δ 1e9 and 1 but folding at δ ≤ 0.3 through a correction point past a chord. That is a correction-point question: its own row, not a branch here. A removal that keeps the node out does not cure it either, since the correction puts the point back.
- (f) refuses under aligned columns, with or without removal (two rims chorded differently). That is its own row, and its natural cure is the chord cut, not removal.
- (c) shows any-node removal worsening an outcome on the ci set or the map while (d) shows removal needed. Then KEEP takes the signed spelling ("joins to two boundary points"), and the "narrower than its reason" defect goes to a row.
- The count boundary (i): aligned columns read chord points directly, so they don't depend on the rounded window. If (i) shows the hack itself flipping a cell by rounding, that is a defect in the hack, not in either branch.

## For Ev

**Recommendation (likely): fix the count, then let a measurement decide whether the removal you signed today stays.**

1. **The lattice's lines pass through the rim's chord points**, where a rim runs along a chart axis. Every refusing cell in the row has its rim cut into one fewer chord than the face has columns, and every meshing cell has them equal. That fits all the cells checked, at tubes 0.1, 0.05 and 0.02. With equal counts every node stands at a chord's end and nothing folds, at any thickness. One sentence goes in "Rim chords use the face's grid step": the principle (rim and lattice divide that axis as one), then its current means. (cause: likely, being measured; cure: likely)
2. **The removal (PR 8761's second addition)** cured the thin torus only by deleting most of its lattice. It would fail on a tube a little thinner than 0.1, and it fights the δ correction. With the count fixed, the only other place it fires is the sphere pole map, where it changes no outcome. So, depending on the measurement:
   - If no face then needs it, strike it, and folds keep the centre cure and its typed refusal, as before.
   - If some face does need it, keep it but widen the trigger to every lattice node of a fold. Its own reason, "the lattice node is the one corner the lane can give up", covers all of them, and the narrow trigger leaves the folds its own removals create to a cure known to cycle.

   I lean towards striking it. (likely)

Left possible: a face whose two rims along one axis are chorded at different points. One is being built; if it refuses, it is its own row. Every change here is reversible. The text being changed is agent-written and was approved by you in PR 8761 ("this plan sounds good").

## For the orchestrator

- The remaining difference is one: whether removal's firing on the pole map, with no outcome change, is a reason to keep it. Everything else matches, including the any-node wording if kept, the `MAX_REMOVAL_ROUNDS` drop if kept, tube 0.05 in this fork, and tube 0.09 as the sharpest test.
- For branch decisions, (d) must log per-face outcome under aligned columns with removal on and off, not only whether a removal round fires. Branch KEEP turns on "meshes with, refuses without".
