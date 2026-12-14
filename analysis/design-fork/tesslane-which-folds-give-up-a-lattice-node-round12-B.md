TESSLANE fork 12, designer, round 12. (Read round12-for-B.md only; nothing run; arithmetic marked.)

**1. The composite: yes, as written.** "Rims and lattices alike" is a safeguard, not redundant: that a rim's count already satisfies the lattice's step is a fact about today's code (the schedule note), and the sentence should not lean on it. The opening as you have it. The rimless clause in.

**2. The end rule.**

*The line-dropped rule: how wide the gap is.* Both figures are right, for different faces. Let the rim end at u_e, the dropped division point g stand d inside the arc (d under a sixteenth of a step h), and the face's window run a distance o past u_e.
- *The face ends at the rim's end* (o = 0: the rim meets a ruling, as on the notched pipe): the next line the other way would be at g − h, outside the face. The gap is from the face's edge to g + h, that is h + d: up to 1 + `BOUNDARY_CLEARANCE` steps. The other designer's figure.
- *The face runs past the rim's end* (the torus less a box: the section curve bulges past the rim's ends, o up to about half a step on the row's cells): the gap is from the window's edge, or from the line at g − h if o reaches that far, to g + h. That is h + d + o, capped at 2h. My "two steps" is the cap, reached when the face runs a full step past the end.

*Do the sizing and the cap hold across it?* The rim's end chord is h + d, so the division's count must be derived for 17/16 of a step (about 6% finer for every run, always). With that, per-chord sizing holds. The lattice gap is another matter: where o > 0 it is wider than the end chord, up to 2h, and at the cap's count that is a stretch of lattice up to 90° with no line, against an angular cap of 50.6°. The first guess is the certificate's to correct for δ, but the cap is there for winding, and nothing sizes that stretch. On the row's own cells (o about 13° to 25°) the gap would be 60° to 73°. I do not know that it folds there: the section curve's own chord points bound that stretch. That is what the run must show.

*The ε rule: what a sliver costs.* An end just outside ε gets a chord a few ε long. The triangle on it has its third corner a step away, so its normal is at rounding scale, and the fold read takes a tie as a fold. I expect such a chord to come back `UnresolvedWinding` or to take fold rounds, which is why I asked for the 1e-3°, 1e-6° and 1e-9° cells. If it does, a floor on the end piece is owed, and a floor that is a fraction of a step is the clearance rule under another name. So the ε rule is only whole if slivers mesh.

*Fixed before the run.*
- *I sign line-dropped if:* on the controls, the constructed thin-tube cells and the ci set it turns no outcome worse than the ε rule, and no face where it dropped a line takes a fold round or a correction round the ε rule does not.
- *I sign ε if:* line-dropped folds or raises rounds on a face where the gap is wider than its end chord (o > 0), **and** the three sliver cells mesh with no round under ε.
- *If both are clean:* line-dropped, with the other designer: no ε read, no sliver, the guarantee exact.
- *If line-dropped fails where o > 0 and ε fails on slivers:* neither is whole. The state I would then look at is line-dropped only on faces that end at the rim's end, and the point laid (short chord of at least a sixteenth... no: of whatever length) elsewhere; I would not sign that without seeing why each failed.

*One cell the run lacks:* an end within the clearance of a division point on a face that runs **a full step or more** past it (a thicker tube: 0.25 at c 0.70 has about 30° past the end; 0.4 at c 0.59 about 53°), box position tuned so the rim's end is 1° to 2° before a division point. That is the 2h gap, and no control or constructed cell reaches it.

**3. The wide removal: one rule.** The other designer's objection to my bar is right: "takes no node from a face that meshes without it" would strike the signed wording too. The comparable bar is wide against signed. So:

*Under one division, the wide paragraph is signed if (i) the cell's fold under the signed removal is a fold of lattice nodes that the signed removal's own gap made (not a lattice line inside a rim chord's span, which is the division's defect; not a fold on a chord that is no rim's, which is its own row); (ii) over the ci set and the pole map wide turns no outcome worse than signed; and (iii) on every face that meshes under both, wide takes no more nodes than signed and raises no round count.*

I drop the triangle condition; (iii) as the other designer wrote it, plus rounds, carries what I wanted.

**4. The lens cut: is there a chord, after the cut, with a lattice line inside its span? No.** Take the rim chord from division point g_k to g_{k+1} and a lens-cut point p between them. After the cut the chords are (g_k, p) and (p, g_{k+1}). The lattice's lines on every face of the run are the division's points, so the nearest lines are at g_k and g_{k+1}: each is an end of one of the two new chords, and neither is inside either span. The same holds read from the neighbouring face, which sees the same two chords and has the same lines.

On the other designer's argument (the point lands on a shared rim, so the neighbour's lattice is bound by it too): the guarantee binds lines, and p is not a line unless we make it one. Their join would make it one, and that is where a chord with a line inside its span appears: any *other* rim of those faces along the same axis still has the uncut chord (g_k, g_{k+1}), and a line at p falls inside it. Curing that means cutting the other rims at p as well, which is the closure over point sets both of us withdrew in round 8. So joining does not keep the guarantee exact; it breaks it one rim over.

Their version defends "a line at every chord's end", which is the premise we both dropped in round 10 for the vertex end of an end piece. A lens-cut point is the same kind of thing: a chord point with no line, which costs nothing.

On order we agree: the division first, the lens test read against the division's chords, its points added after. I would add only that a foot within the clearance of a division point is the sibling unit's own "foot within a rounding of a chord's end" question, now with a division point as that end.

## For Ev
Not ready. It waits on the one-division run with both end rules (with the patch memo's key read, or the memo off), over the controls, the constructed thin-tube cells, the wide-gap cell in 2, the test set and the pole map; a trace of any control that still folds; and the sibling lane's count of chord cuts on rims a division sizes.

## For the orchestrator
- I take the other designer's point that the arm is trusted only once the patch memo's key is read or the memo is off. It applies backwards too: addenda 3, 4, 7 and 10 were run with the memo as it is, and if the key misses the chords, some of those "meshes" may be cached. One sentence from the lane on that would do.
- After this reply, as I read it: one sentence (the composite), one rule for (d), and two open points that a run decides (the end rule) or an argument should (the lens cut's point as a line or not).
