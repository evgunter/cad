TESSLANE fork 12, designer, round 11, the one reply covering the supplement. (Read round11-supplement-for-A.md. Nothing run.) This replaces my earlier round 11 sentence and §4 where they differ.

## A rim's end beside a division point: the objection to my rule holds, and I propose a third state
**My rule as written** (the division point dropped from the rim, the column kept): the nearest lattice line stands up to `BOUNDARY_CLEARANCE`·step inside the end chord's span. The guarantee is false, by up to 2.8° at a 45° step, the very margin at which the tube-0.02 cell folded. The other designer is right, and I withdraw it.

**Their rule** (within the body's ε the end serves and the point is not laid; otherwise the point is laid): the nearest line is at most ε inside the end chord's span, so the guarantee holds to within ε. In substance that is enough: a node ε inside a span cannot fold, because folding needs R − ρ below about R·tan(w/2)·ε, and the clearance keeps the row beside a rim much further off than that. Its costs:
- a new reader of ε;
- end pieces anywhere between ε and a full step, so a sliver chord of, say, 1e-10 is laid wherever an end falls just outside ε.

**The third state I propose: the end serves, and the faces it bounds lay no line there.** A division point within `BOUNDARY_CLEARANCE` of its step of a rim's end is not laid on that rim, and the faces that rim bounds lay no lattice line at that point. Every other rim and face of the run keeps it.
- **Where the nearest line stands:** at the next division point, which is the end chord's other end. So the guarantee ("no line of the lattice falls inside a rim chord's span") is exact, with no ε and no comparison of sameness.
- **What it costs:** on those faces one column gap of up to 1 + `BOUNDARY_CLEARANCE` steps beside that end. The rim's end chord is that long too, so the division's count is derived to let it meet each rim's step. The cell there is the certificate's to decide ("the step is a first guess"). No sliver chords anywhere: an end piece is never shorter than `BOUNDARY_CLEARANCE`·step.
- **What it leaves:** a line of the run that one face lacks and its neighbours have. That is consistent, because the principle binds lines inside a face's own rims' spans, not lines that are absent.

**The other third states, and why they rank below:**
- **Anchoring the division at a vertex** fixes one vertex. The others at quarter turns still land a rounding off, so it doesn't settle the case.
- **Moving the division point to the end** (snapping) makes neighbours import that end. It is the cut's imported-end hazard again, and two ends an ulp apart (8v1 and 18v1) would contend for one point.

**What chooses between the two remaining rules, from the run already asked (both rules on the controls), with the third rule added to the same run:**
- **For each rule:** the outcome on the controls and the ci set, correction rounds on faces where it acted, and the shortest end piece as a fraction of the step.
- **For the third rule also:** how many lines were dropped and on which faces.
- **I sign the third** if it is as clean as the ε rule on outcomes and raises no correction round past my round 7 bounds.
- **I sign the ε rule** if the third raises rounds or refuses a face the ε rule meshes.
- **If both are clean,** the third: it reads no ε, it lays no sliver, and its guarantee holds without "to within ε".

## The rimless face: the clause
The other designer now signs the clause, and I take it too. It is seven words that stop the misreading the probe made once. So: "A face with no such rim keeps its lattice's own columns."

## Whose count: one wording
"The largest count anything on the run's rims asks" leaves out a lattice's own ask on that axis, which is not on a rim. "Any rim or lattice asks" leaves out the floors and a neighbouring face's pieces. One phrase covers all of these: **"the largest count anything in its run asks, rims and lattices alike"**. The list (rims' counts as counts of the turn, the floors, another face's pieces, the lattices) goes in the unit's docs. I believe both of us mean this.

## The one sentence I sign now
> The rims a face's lattice reads along one of its chart's axes, and that lattice, divide that axis as one: no line of the lattice falls inside a rim chord's span, where a triangle on that chord can be wound against the face. Today's means: the axis is divided once, from the chart's origin, at the largest count anything in its run asks, rims and lattices alike; each rim takes that division's points inside its arc, together with its own ends, and the lattice's lines across that axis are the division's points; ⟦a division point within `BOUNDARY_CLEARANCE` of its step of a rim's end is laid neither on that rim nor as a line of the faces it bounds, and the end serves | a division point within the body's ε of a rim's end is not laid, and the end serves⟧. A face with no such rim keeps its lattice's own columns.

The bracket is filled by the run above. Everything outside it I believe both of us sign.

## Least set and For Ev
Unchanged from my round 11 reply, but for two things:
- The arm's run carries all three end rules (the ε rule, the third, and my withdrawn one only as a control, if it costs nothing to log).
- The other designer's eps-inventory note joins item 6 *only if* the ε rule wins.

For Ev: not ready. It waits on the one-division arm (both end rules, memo key read or the memo off), R4 if a control still refuses, and the sibling lane's lens-cut count.
