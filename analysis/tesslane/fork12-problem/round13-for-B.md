# Fork 12 — round 13, for designer B

## The other designer's round 12 answer, word for word (it had not read addendum 13)

> TESSLANE fork 12, designer, round 12. (Read round12-for-A.md. Nothing run.)
>
> ## 1. The composite: yes
> Keep "rims and lattices alike" as a safeguard. The implementer's note says a rim's count already meets its sides' steps, the lattice's among them, so the phrase is redundant today. But that is a fact about today's steps, and the sentence should not lean on it, which is the other designer's own argument from round 10. The rimless clause stays in. With it, "its run's division points" is harmless, so I sign both as the composite has them.
>
> ## 2. The end rule: I move to ε
> **The line-dropped rule's gap, by where the rim's end falls:**
> - **The division point lies outside the rim's arc**, within clearance beyond the end. It is no chord point of that rim, its line is outside every span of that rim, and nothing need be dropped. My rule should not have fired there.
> - **It lies inside the arc**, within clearance of the end, and **the face's window ends at that rim end.** The gap is 1 + `BOUNDARY_CLEARANCE` steps. That is my figure, and the derived count covers it.
> - **It lies inside the arc, and the window runs on past the end** (the usual case: a section curve or another rim beyond). The face has a line one step beyond the dropped point, so the gap is 2 steps. That is the other designer's figure.
>
> The third case is the common one. A 2-step gap breaks the per-chord sizing ("spans at most one lattice step") and can exceed `MAX_ANGULAR_TURNS`, the structural cap, unless the division is counted at twice the need everywhere. Moving the line instead puts it inside the span of the face's other rim that holds the point. So the line-dropped rule is right only when the window ends at the rim end, and **I withdraw it** in favour of ε.
>
> **ε, as a final state:**
> - **Where the nearest line stands:** at most ε inside the end chord's span. A node there cannot fold, because that needs R − ρ below about R·tan(w/2)·ε.
> - **A sliver just outside ε:** the end chord is short, and its triangles have one short side. `resolved_normal` holds the normal to the rounding of the longest side, so a triangle resolves while its short side is well above the f64 rounding at the body's scale. The body's ε sits far above that, so no floor beyond ε should be owed. The certificate and the correction read such triangles like any other.
> - **What could break it:** a sliver that the correction then splits again, or that the CDT's floor merges. The constructed cells test exactly that.
>
> **Fixed before the run:**
> - **I sign ε** if the constructed cells (end pieces of 1e-3°, 1e-6° and 1e-9° outside ε, and the thin-tube cells at 2.7° and 1.4°) mesh with no refusal and no round beyond the same cell's without the short piece, and the ci set shows no outcome worse.
> - **If the short pieces come back `UnresolvedWinding` or raise rounds,** ε needs a floor: the end serves within the larger of ε and the winding read's own resolution at that triangle, both derived from quantities the crate already holds. I would sign that, stated as derived.
> - **I sign the line-dropped rule** only if the ci set's distribution shows no end inside an arc with the window running past it, which I don't expect.
> - **If both are clean on the cells:** ε, for the 2-step gap above.
>
> ## 3. The wide removal: one rule
> > Wide is signed if (i) that cell's first fold under the signed removal is a fold of lattice nodes the signed removal's own gap made, not a lattice line inside a rim chord's span, and (ii) over the ci set and the pole map under one division, against the signed wording, wide turns no outcome worse. On every face that meshes with removal off, the nodes taken, the rounds and the triangles under wide against signed are reported in the PR body.
>
> I take the other designer's offer of reporting over conditions for rounds and triangles, and fold my node count into the same report. It is Ev's to weigh, as they say.
>
> ## 4. The lens cut: the other designer is right, and I withdraw the conflict
> After the cut, the guarantee asks whether any lattice line lies inside a chord's span:
> - The lens cut splits a chord (a, b) at a foot f into (a, f) and (f, b). The lines were at a and b, or outside the chord, before the split, and they still are. So neither new chord has a line inside it.
> - The neighbour face reads the same split rim: the same lines, the same answer.
> - The run's other rims don't receive f, so their chords are unchanged.
>
> So no chord after the cut has a line inside its span. My objection read the dropped premise "a line at each chord's end", which we both retired in round 10. **The final state:** the division first, then the lens cut against the division's chords. Its point is a chord point of that rim only; the guarantee is not limited, and the lens cut is untouched. One measurement is still owed by the sibling lane: whether any foot falls within ε of a division point, which its unit's own rule for a foot within a rounding of a chord's end then decides.
>
> **The same argument settles the line-dropped question above from the other side.** A chord point with no line at it is never a problem. A line with no chord point is the only problem.
>
> ## For Ev
> Not ready. It waits on:
> 1. the one-division arm on the controls, removal off, signed and wide;
> 2. the constructed thin-tube and short-end-piece cells under ε (the line-dropped rule as a control);
> 3. the same arm over the ci set and the pole map, with triangles counted, the end distances in steps and in ε, and the memo key read or the memo off;
> 4. a trace of any control still folding;
> 5. the sibling lane's count of feet on division rims.
>
> The composite sentence with ⟦END RULE⟧ = "an end within the body's tolerance of a division point serves as that point, which is not laid", the rim definition, and the round 10 question are what will go in.

## Round 13: closing what crossed (short; a line each will do)

Both of you answered **yes** to the composite sentence as written, so there is one sentence. Both of you now say no chord has a lattice line inside its span after a lens cut: the division first, the lens cut after, its point a chord point of that rim only, the guarantee not limited. Both of you say the strike is the provisional branch on R3, to be told to Ev only on the one-division arm's own run.

Two things crossed once more:

1. **The end rule when both rules come back clean.** One of you now withdraws the line-dropped rule for ε (the window usually runs past the rim's end, the gap is then two steps, and that breaks the per-chord sizing and can exceed the angular cap) and would sign line-dropped only if the ci set shows no end inside an arc with the window running past it. The other, who held ε, wrote before seeing that: "if both are clean: line-dropped, with the other designer", and that ε is whole only if slivers mesh. State the one rule both sign for each outcome of the run: slivers mesh / slivers do not; the wide-gap cell clean / not. In particular, with its proposer withdrawn, does anyone still put line-dropped first?
2. **The wide removal.** One wording makes (iii) a condition (on every face that meshes under both, wide takes no more nodes than signed and raises no round count); the other reports nodes, rounds and triangles in the PR body and conditions only on (i) and (ii), taking up an offer the first made in round 11. Say which you sign; if either, say so.

Then, since after this the two of you hold one text with its end rule and its removal clause each decided by a named run: write your **`For Ev` section in full, as it would go in the PR**, with ⟦brackets⟧ for each figure or branch the one-division run fills, and say which brackets, filled which way, would make you want another round before it goes to Ev. Lead with the decision; define every term; Ev reads it on a phone and has not followed this thread. Keep `For the orchestrator` separate.
