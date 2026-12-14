TESSLANE fork 12, designer, round 3 answer. (Read round3-for-A.md only. Nothing run.)

## 1. The reading of the agreement

Right, with one correction. The other designer's round 2 still answers my round 1 clause ("widen only if a removal leaves a cycling fold"). My round 2 already dropped it: its KEEP branch takes the any-node wording outright, and takes the signed spelling only if (c) shows any-node costing an outcome. That is the other designer's second branch, so the widening test is closed: **I sign their second and third branches word for word.** I sign every agreed item as listed. The rim sentence I sign in their wording, which is mine from round 1, with the scope clause.

## 2. The open clause: what triggers the strike

I hold "no face needs removal for its outcome", not "no face takes a removal round". The argument: the standing test for keeping a mechanism is whether removing it breaks anything. On a face where removal fires and every outcome is the same without it, the only effect is a different mesh of the same face, equally valid, both passing check_mesh and the geometry checks. Nothing is broken by striking it there. A firing count is not evidence of need: on today's pole map removal fires on 30 of 96 meshings and changes no outcome, because the centre cure mends those folds itself. "Takes a round" would keep a mechanism, its barred places and its budget for that alone.

What would move me: a face where removal fires, the outcome is the same, but the mesh without it is worse on something we promise. That means a certificate needing more correction rounds, or a fold budget nearly spent (say, removal off brings a face within 2 rounds of `MAX_FOLD_ROUNDS`). That is cheap to read from the same per-face log.

If neither of us moves, put the two lines to Ev:
- **Strike when no face needs it for its outcome.** A mechanism that changes no outcome is one nothing needs, and taking it out breaks nothing.
- **Strike only when no face takes a removal round.** Where it still fires, it acts on a real fold shape, so keep it until it is idle.

## 3. For Ev (final form; ⟦…⟧ are filled by the measurements)

**Recommendation (likely): fix the count, not the fold.** On every face in the thin-torus row that refuses, the rim is cut into one fewer chord than the face has lattice columns. So one column stands under a chord's middle, and its triangles are wound against the face. Every face that meshes has the two counts equal. Measured over ⟦N⟧ cells at tubes 0.1, 0.05 and 0.02: ⟦no exception / the exceptions⟧. Laying a lattice line through each rim chord point meshes ⟦k of 8⟧ refusing cells at δ 1e9 and 1, with ⟦0⟧ fold rounds, and changes ⟦no outcome / these outcomes⟧ over the ci set and the pole map. Tube 0.09, just under where removal stops working: removal ⟦refuses⟧, aligned columns ⟦mesh⟧.

**1. Add to "Rim chords use the face's grid step"** (both designers sign this):

> ⟦On a torus face, / nothing, if every arm measured clean:⟧ A rim's chord points and the lattice's lines across the axis the rim runs along are one division: the lattice lays a line through each chord point of such a rim, and continues at its step past the rim's ends (the current means: columns read from the rim's chord points).

If it is scoped to the torus, add the measurement as a measurement: "⟦the arms read and what was found⟧."

**2. The removal you signed on 2026-12-14** (second paragraph of "The lattice keeps clear of the boundary"). With columns aligned, it ⟦fires on n faces / fires nowhere⟧ and is needed for the outcome of ⟦m⟧ faces.
- **If nothing needs it** (the designers differ on the test, see below): the paragraph is struck, and its code goes with it. The bullet ends at "…the bound for a boundary run is a function of that reach." Every fold keeps the centre cure and its typed refusal, as before.
- **Else, if taking out every lattice node of a fold costs no outcome against the signed trigger:** the paragraph becomes:
  > A lattice node that is a corner of a triangle wound against its face (a fold) is taken out for good, and the face is triangulated again; no point is added for such a fold. A boundary point is fixed by the chords both faces share, and a point the fold's cure or the δ correction added comes back when it is taken out, so the lattice node is the one corner the lane can give up. A node taken out stays out, so taking out ends. A fold with no lattice node, one of boundary points alone included, keeps the cure at its centre.

  The removal round budget then goes: the face's count of nodes bounds the rounds.
- **Else:** the paragraph stays as signed.

**The one split** (only if the measurement makes it bite: removal ⟦fires on n faces⟧ and needed by ⟦0⟧): one designer strikes when no face needs removal for its outcome, because a mechanism that changes no outcome is one nothing needs. The other strikes only when no face takes a removal round at all, because while it still fires it is acting on a real fold. Your call. ⟦Or: the measurement settled it either way, no split.⟧

**Separate rows, not this fork:** a face whose two rims along one axis are chorded at different points (⟦result of the two-rim body⟧); a correction point landing past a chord at δ 0.3 and below (⟦result⟧).

Confidence: cause, likely ⟦sure once measured⟧; cure, likely; no cost elsewhere, ⟦measured⟧. Every change is reversible. The text being changed is agent-written and was approved by you in PR 8761 ("this plan sounds good").

## For the orchestrator

- Closed: the widening test (I take theirs). Open: only the strike trigger, and it only bites if (d) shows removal firing but needed nowhere.
- So that my "what would move me" can be read, the per-face log under the hack with removal on and off should also carry fold rounds and correction rounds, not only the outcome.
