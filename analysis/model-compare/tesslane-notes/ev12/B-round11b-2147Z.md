TESSLANE fork 12, designer, round 11, on the supplement. (Read round11-supplement-for-B.md; nothing run; arithmetic marked.) This adds to my round 11 reply sent a few minutes ago, which crossed with the supplement; items 1, 2, 3 and 5 of it stand, and this replaces its item 4 and the rimless clause.

**A rim's end beside a division point: the two rules as final states.**

*The clearance rule* (a division point within `BOUNDARY_CLEARANCE` of a step of an end is not laid on that rim; the column there stays).
- Where the nearest lattice line stands: at the dropped point, so **inside the end chord's span**, by up to a sixteenth of a step (2.8° at a 45° step).
- Is the guarantee clause true? No. "No line of the lattice falls inside a rim chord's span" is false at every such end, by the rule's own construction. The sentence would have to say "by more than `BOUNDARY_CLEARANCE` of a step", and then it no longer promises what the fold needs.
- Does that matter? Computed: with the end 2.8° before a division point the end chord is 47.8° wide and the node on the first row is 21.1° off its middle; it is past the chord's line when ρ > cos 23.9° / cos 21.1° = 0.980, that is for any tube under about 0.028 of the ring. At 1.4° the bound is about 0.014. The row's own odd cell (tube 0.02, a node 2.84° inside) is this case measured. So the rule reintroduces the fold on thin tubes at chosen box positions.
- Its other cost: the division counted so that an end piece of 17/16 of a step still meets every rim's step makes every run about 6% finer, everywhere, to pay for the ends.
- What it gets right, and I grant it: no ε, no identity, and it is the page's own idiom.

*The ε rule* (an end within the body's tolerance of a division point serves as that point; the point is not laid).
- Where the nearest line stands: at the division point, within ε of the end. Inside the span by at most ε.
- Is the guarantee true? To within ε, which is how every statement on the page holds. An end further off than ε gets its short chord, with a line at its far end and none inside it.
- What it costs: a new reader of ε, told to Ev; and short end pieces between ε and a small fraction of a step are laid as they are. A body can already have two vertices that close on a rim, so the mesher meets such chords today, but under this rule the division makes them where the body had none. That is the thing to measure.

*Third states I considered.*
- *Drop or move the column on that face as well.* Dropping leaves a gap two steps wide in the lattice, over the angular cap. Moving the line onto the end makes it exact for this rim and puts it up to a sixteenth of a step inside the span of any other rim of the face that holds the division point: the same defect, moved.
- *Anchor the division at a vertex.* Exact for that vertex, arbitrary for every other end in the run.
- *The end joins the division* (the division point is moved onto the end for the whole run). This is the ε rule without a threshold, and it bends the division for every face in the run; with a threshold it is the ε rule.
None is better than the two above.

*Which I hold: the ε rule,* because it keeps the one clause both of us signed true, and the clearance rule makes it false on the faces the rule exists for. I would move if the measurement below shows the short end pieces themselves breaking faces.

*The measurement that chooses,* on the one-division arm, both end rules, removal off, δ 1e9 and 0.1:
- the one-rim torus at tubes 0.02 and 0.01, box at c = 0.7396 (the rim's end at 42.3°, 2.7° before the division point at 45°) and c = 0.7242 (1.4° before). Prediction: under the clearance rule tube 0.02 folds at the first and tube 0.01 at both; under the ε rule all mesh with no round.
- the same cells with the end 1e-3°, 1e-6° and 1e-9° before the division point (ε rule only): does a very short end piece mesh, take rounds, or come back `UnresolvedWinding`. If these break, the ε rule needs a floor on the end piece and I would have to think again.
- over the ci set, from the log you have asked for: the distribution of end distances in steps and in ε. If every end is either within ε or further than a sixteenth of a step, the two rules give the same meshes on the set and only the constructed cells separate them.

**The rimless face.** We have each taken the other's earlier position. To end it: I sign the other designer's latest, "the lattice's columns are its run's division points", with no separate clause. A face with no rim has no run, so the means is empty for it, and the unit pins "unchanged". If they have meanwhile gone back to the clause, I sign that instead; the two say the same and I will not swap again.

**Whose count.** One now: "the largest count any rim asks", a rim's count being its finest piece's count turned into a count of the whole turn, read after the floors. My "anything on the run's rims" is withdrawn as saying the same less plainly.

**The sentence, with those two settled and the end rule as I hold it:**

> A face that lays a lattice, and its rims along one of its chart's axes, divide that axis as one: no line of the lattice falls inside a rim chord's span, where a triangle on that chord can be wound against the face. Today's means: the axis is divided once, from the chart's origin, at the largest count any rim asks among the lattice faces that share rims around it; each such rim takes the division's points inside its arc, and its own two ends, an end within the body's tolerance of a division point serving as that point; the lattice's columns are its run's division points.

**Item 4 of my round 11 reply, replaced.** The ulp pair: the other designer is right that under one division two rims' near-equal *ends* make no pair at all, since an end is never another rim's point and never a column. So identity 1 is not needed for it, and I drop it with them. What remains is only an end against a division point, above.

## For Ev
Not ready. To the list in my round 11 reply add one item: the constructed thin-tube cells under both end rules, which decide whether the rule reads the body's tolerance at a rim's end or drops a nearby point by distance.

## For the orchestrator
- The split, if it has to go to Ev unresolved, in two sentences: *Where a rim ends beside a division point, one answer drops the point by distance (no tolerance read, but a lattice line then stands up to a sixteenth of a step inside that chord, which folds a tube thinner than about 0.03 of its ring). The other treats an end within the body's tolerance as the point (a new reader of the existing tolerance, and the guarantee holds).* I expect the constructed cells to settle it before then.
- My thresholds (0.028 and 0.014) are from the row's inequality with the first row at v 135°; a different row placement moves them, so the run should report the first row's v.
