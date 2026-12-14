TESSLANE fork 12, designer, round 7. (Read addendum-7.md and round7-for-A.md only. Nothing run.)

## 1. The reading
Right. The final state is the same: rims and lattice on one division, each rim's chords cut at the face's other rims' chord points, the lattice through all of them, the removal paragraph struck with its code. Ev is asked once, after the count. Addendum 7 confirms the prediction on all 24 runs, and adds one fact I count as a gain: the outer face 2v5 took 4 fold rounds in every spelling before the cut and takes none after it. From the other designer I take two points I had not made. First, rims of one face chorded at different points are ordinary: any rim split by a vertex is chorded per arc. Second, this revisits fork 11's recorded "one chord count for both rims, not chosen", so the PR must say so. Neither changes the final state; both go in the text for Ev.

## 2. What the count must show, fixed now
"Arm" means a surface kind: torus, cylinder, cone, sphere. Each threshold below is read per arm. Three outcomes: GENERAL (the sentence binds every arm with a rim along a chart axis), TORUS (it opens "On a torus face," and the other arms' results are stated as a measurement), and WITHDRAW (the one-rim sentence, with the removal kept in the every-lattice-node wording, and the two-rim face as a row).

- **Faces with two or more rims along an axis whose chord points differ, by kind.** This only tells us where the rule acts. An arm with none is not evidence against GENERAL, but the sentence must not claim the arm was measured; say it was not reached.
- **Outcomes.**
  - Any ci or pole-map face that meshes today and refuses under the cut scopes its arm out (TORUS, if the arm is not the torus).
  - The same on a torus face means WITHDRAW, unless the refusal is a rounding defect (last bullet).
  - A face that refuses today and meshes under the cut is a gain, and is listed.
- **Fold and correction rounds.**
  - Fold rounds may only fall.
  - If correction rounds rise on any face to 4 or more (the budget is 6), or by 2 or more on a face, that arm is scoped out.
  - On the torus, the same means WITHDRAW, because the cut would be trading a fold for a certificate it can barely meet.
- **Chord points added, after closure.** Closure is the cut propagating: cutting a shared rim gives its points to the edge's other face, whose other rims then take them too.
  - It must reach a fixpoint. Non-termination is a defect and means WITHDRAW until fixed.
  - It should add only points that are chord azimuths of rims along the same axis in the same connected run of coaxial faces.
  - If any face gains points from a rim it shares no coaxial chain with, the closure is wrong. That is a unit defect, not a scope result.
  - Size: per arm, report the most points any rim gains, against the rim's own count. If a rim on an arm more than doubles (that is, beyond the union of two schedules), report which chain spread it.
- **Triangle counts, before and after.** `[mesh.sizing]` allows a mesh finer than δ needs where exactness costs more work, but Ev must see the number.
  - GENERAL if, on every arm, no face grows more than 2× and the ci set's total grows by at most 25%.
  - An arm over either bound is scoped out (TORUS).
  - On the torus, growth over 2× on a face is still acceptable only if that face folded before the cut.
  - These thresholds are my choice; I'd take the other designer's if they state different ones now.
- **Rims that agree to a rounding but not bit for bit.**
  - Any cut that lands a point within rounding of an existing one is a defect of the hack and of the unit's identity rule. It is not a scope result, and the count must list each one.
  - If identity cannot decide between two points (two schedules whose points agree by geometry, not by construction), the unit owes a rule for it before landing, and the text stays as written.
  - If such a near-pair is the only reason a face refuses or grows past the bounds, that result does not scope the arm out.

## 3. What else could change the text
- **M-h (the columns change on the other arms) is still required.** The sentence binds the lattice as well as the rims, so its scope reads M-h and the count together: GENERAL needs both clean on an arm.
- **Not needed before Ev:** the thinner tubes, the single-rim runs, M-g, the corrected predicate, the odd cell. None of their results changes the sentence or the strike under this final state.

## 4. For Ev
**Decision: two changes to `[mesh.sizing]`.** Make a face's rims and its lattice share one set of division points along the axis the rims run along. Strike the removal rule you signed on PR 8761 today, because nothing measured needs it once they share. (likely)

**Terms.**
- A *rim* is a curved edge of a face that runs along one axis of the face's chart, as a circle of a torus or cylinder runs along its angle.
- The mesh draws a rim as straight *chords* between *chord points*.
- The *lattice* is the grid of points laid inside a face, and its *columns* are its lines across that axis.
- A *fold* is a triangle wound against its face.

**Why.** A thin torus less a box refused because a lattice column stood inside a rim chord's span, away from its ends. On the inner half of a thin tube, a node there lies past the chord's straight line, and every triangle from that chord to it folds. The removal rule you signed meshed two of the eight such cells it was meant for. Measured instead, with columns laid through the chord points:
- all ten refusing cells mesh, at five tolerances from unbounded down to 0.1, with no fold, no correction round and no removal;
- over the ci set, one face changes, and still meshes (46 → 52 triangles).

A face whose two rims are chorded at different points still folded, because no set of columns stands at both rims' chord ends. Cutting each rim at the other's chord points fixed it: every run meshed at both tube sizes, with the removal off, and with no rounds on either face.

**Change 1.** Add to "Rim chords use the face's grid step":
> ⟦scope: nothing, or "On a torus face,"⟧ The rims a face has along one of its chart's axes, and its lattice, divide that axis as one: each such rim's chords are cut at the other rims' chord points, and the lattice lays a line through each of them, keeping its step past the rims' ends. Today's means: a face's columns are read from its rims' chord points, and a rim's chords from the other rims of the faces it bounds along that axis. With a column at each chord's end, no node stands under a chord's middle, where a triangle on that chord can be wound against the face.

**What it costs.**
- A rim's chords are shared by both faces of its edge, so the cut passes along a run of faces around one axis until every rim of the run agrees.
- Over the ci set it adds ⟦n⟧ chord points on ⟦k⟧ faces (⟦by surface kind⟧). Total triangles grow by ⟦p⟧%, and no face grows by more than ⟦×⟧.
- ⟦outcomes changed: none / the list⟧.
- This revisits a line fork 11 recorded as not chosen, "one chord count for both rims". The cut shares points, not a count.

**Change 2: strike the removal paragraph** ("A lattice node that a triangle wound against its face joins to two boundary points is taken out for good…"), with its code. With the rims and lattice on one division, no measured face needs it:
- on the ci set it never fires;
- on the thin-torus cells and the two-rim body it fires nowhere;
- on the sphere pole map it fires on 30 face meshings, and the outcome is the same with it off (39 mesh, 9 refuse, the same cells).

After the strike every fold keeps the cure it had before PR 8761: a point added at its centre, and a typed refusal when the round budget ends. If a future face needs a lattice node taken out, it will refuse under that name and come back as a question with its body in hand.

**Confidence.**
- That Change 1 cures the row: sure (measured).
- That it costs what is stated: ⟦sure once counted⟧.
- That the strike is safe: likely.

Both changes are reversible. The text being changed is agent-written, approved by you in PR 8761 ("this plan sounds good").

## 5. For the orchestrator
The unit owes:
- **The cut by identity, never by tolerance.** A point is added unless the rim already has a chord point that is the same vertex or the same schedule parameter. Two schedules that agree only by geometry need a stated rule before landing (§2).
- **Where it sits.** In `chords::tighten`'s pass, beside fork 11's lens cut, applied over all faces together ("the cuts of a round are applied together"). Each rim's added parameters are minted on its own carrier, as the hack did.
- **Closure across shared rims to a fixpoint.** It is bounded by the coaxial chain, with a debug assertion that every added point is some chain rim's chord azimuth.
- **Columns read from the rims' chords as a list.** Each gap gets its own cell bound and its own clearance box. Columns continue at the face's step past the rims' ends, compose with `repeat_columns`, and stop using `nu = cols+1` as the metric's meaning.
- **What is removed:** `Candidates::take_out`, the barred places, `correction::point`'s barred-side skip, `MAX_REMOVAL_ROUNDS` and `removal_budget`, the "Taking a lattice node out" docs, and FoldedTriangle's cure clause. Re-bless the count pins.

Rows to file:
- the boolean panics at r 0.1 c 0.9 and r 0.05 c 0.95 (topo);
- the two-rim body pinned meshing, as a row of the unit;
- the torus row's table corrected for r 0.02 c 0.95.

Tell the chord-lens-cut lane that a second cut in the same pass is now the recommendation, pending the count.
