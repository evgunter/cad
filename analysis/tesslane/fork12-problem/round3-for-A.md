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

TESSLANE fork 12, designer, round 2 answer. (Read `round2-for-B.md` only; nothing run.)

**1. What moves me, and what does not.**

- *Moves me: strike before widen.* The other designer's order is right: the first question about the removal is whether anything needs it once columns are aligned, and only then how it is worded. I said in my first report that I would propose striking it if nothing needs it; in round 1 I skipped past that to the wording. The sphere pole circles, where removal fires today (30 of 96 meshings), are latitude rims, so aligned columns may take those away too. I withdraw "widen now".
- *Moves me: the sentence must not say more than was measured.* If the columns hack runs on the torus only, or helps the torus and hurts another arm, the README sentence names the arms it was measured on, as fork 11's chord cut names its three surfaces.
- *Does not move me: the test for widening, if removal survives.* The other designer would widen "only if (d) shows a removal leaving a fold of lattice nodes that then cycles". I would widen unless a measurement shows the wider trigger costs an outcome. The argument: "joins to two boundary points" is a condition with no reason behind it (the signed reason does not mention the boundary; the other designer made this argument first). A condition that removing breaks nothing is one the text should not carry, whether or not a cycling body is in hand. And we already have one: c 0.56 under the signed rule on today's columns is exactly a removal leaving a lattice-node fold that cycles. Under aligned columns that cell no longer reaches it, but the rule's shape is the same on whatever face still removes.

**2. One final state, conditional on the measurements.**

*Unconditional (both of us):* in "Rim chords use the face's grid step", I sign the other designer's sentence word for word:

> A rim's chord points and the lattice's lines across the axis the rim runs along are one division: the lattice lays a line through each chord point of such a rim, and continues at its step past the rim's ends (the current means: columns read from the rim's chord points).

with one scope clause if the hack's run over the other arms shows a worsened outcome on any: "On a torus face" (or the arms measured clean) at its head, and the measurement said as a measurement.

*The removal, second paragraph of "The lattice keeps clear of the boundary":*

- **If, with columns aligned, no face of the ci set, the pole map or the cells takes a removal round (measurement d):** the paragraph is struck, and with it `Candidates::take_out`, the barred places and `MAX_REMOVAL_ROUNDS`. The bullet ends at "…the bound for a boundary run is a function of that reach." Every fold keeps the centre cure, as before PR 8761. The chord pass's addition (the other signed sentence) is untouched.
- **Else, if any-node removal, run with columns aligned, changes no outcome for the worse against the signed trigger on the same sets:** the other designer's round 1 text, which I sign word for word ("A lattice node that is a corner of a triangle wound against its face (a fold) is taken out for good … A fold with no lattice node, one of boundary points alone included, keeps the cure at its centre."), and the round budget goes.
- **Else:** the paragraph as signed on 2026-12-14.

*The words I would not sign* in the other designer's conditional: "widened … only if (d) shows a removal leaving a fold of lattice nodes that then cycles". I would sign it with that clause replaced by the second branch above. This differs from theirs only where removal survives and no cycle is seen with aligned columns: they keep the signed wording, I take the general one. It is small, and if we do not close it, it is a two-line choice Ev can make.

This needs one run not on the list as I read it: **any-node removal with the columns hack on**, over the ci set and the pole map (measurement c is any-node on today's columns).

**3. What the measurements could show that neither branch covers.**

- *The predicate fails only at a count boundary* (the two cells either side of one). Then the cause stands but the window read from polygon points is itself fragile, and aligned columns remove that dependence; it supports the change, not weakens it. A failure away from a boundary reopens everything.
- *The hack meshes the cells only with removal on.* Then aligned columns are not sufficient alone, and I would want the folds' corners before writing any text.
- *The hack changes pole-map outcomes either way* (some of the 9 refusals mesh, or some of the 39 refuse). Mended refusals are a finding to state; a new refusal means sphere latitude rims are scoped out until explained.
- *A window that runs more than one step past the rim's ends*, or a rim that covers a small part of the window. "Continues at its step past the rim's ends" covers it in words; no swept cell tests it (the widest overhang here is about 13°). Worth one body.
- *Tube 0.09 meshes under removal.* Only my fragility argument falls; nothing in the final state changes.
- *Two rims chorded differently refuse under the hack.* Its own row (cure: the chord pass), and the README sentence should then say which rim the columns read; today "such a rim" is silent on two.
- *δ 0.3 to 0.1 fold under the hack by a correction point past a chord.* A separate row on where the correction places its point; not this fork.

## For Ev

**Recommendation (likely): fix the count, not the fold.** Every refusing face has its rim cut into one fewer chord than the face has lattice columns, so a column stands under a chord's middle and its triangles are wound wrong; every meshing face has the counts equal (computed, about 30 cells a tube, no exception; being measured). Add one sentence to "Rim chords use the face's grid step": a rim's chord points and the lattice's lines across that axis are one division, with its current means (columns read from the rim's chord points). Both designers sign the same sentence.

**The removal you signed on 2026-12-14** is decided by one measurement, with the lattice aligned:
- if no face anywhere takes a removal round, strike it: nothing needs it;
- if some face does, and taking out every lattice node of a fold costs no outcome, word it that way (the signed reason, "the one corner the lane can give up", covers every fold with a lattice node, and the narrower trigger leaves folds its own removal makes to a cure that cycles);
- otherwise keep it as signed.

The designers agree on the first branch and differ slightly on the second (the other would widen only on an observed cycle).

Left possible: a face whose two rims on one axis are chorded at different points; a body is being built. Confidence: cause, likely; cure, likely (computed); no cost elsewhere, unsure until measured. All reversible.

## For the orchestrator

- Agreed with the other designer: the cause, the rim-chord sentence word for word, strike-if-unused, the any-node wording if widened, scoping the sentence to the arms measured, that tube 0.05 is this fork's and not a later one.
- Open between us: one clause, the test for widening when removal survives (above).
- Added run: any-node removal with the columns hack on, ci set and pole map.
- If the paragraph is struck, the lane's branch `tesslane/lattice-node-out` carries code with no README sentence behind it; that is sequencing for you, not a design point.
