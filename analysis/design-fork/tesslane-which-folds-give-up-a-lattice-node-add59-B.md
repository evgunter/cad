TESSLANE fork 12, designer B, on addendum 59, section 1. (Read addendum-59.md @ 4b6059de32 only. Nothing built or run; the figures marked computed are hand arithmetic from the implementer's corners.)

## For the orchestrator

**1. Inside the fork. I compute that it is very likely the refusal already measured on tube 0.001, not only a cost on tube 0.01.**

The shape (read from the corners): the dropped middle-row node leaves a row chord B18–N7 one step plus `a` wide (`a` = B18's offset from the division line, 2.802° here), and N12 stands on the line, inside that chord's span, `a` from its end. That is the fork's first fault again (a node inside a chord's span), with a row chord made by the clearance in place of a rim chord.

Fold condition (computed, checked against the tube-0.01 corners): the triangle folds when the chord's sag at N12's azimuth exceeds `k·r`.
- Sag ≈ R·tan(w/2)·a, which is 0.414·a for a 45° step.
- k = 1 − cos Δv + sin Δv for rows Δv apart, which is 1.0 at 45°.
- At the 0.076 cell: sag 0.0202 against r 0.01, so it folds.

So the fold window, in the rim end's distance from the division point, is:
- lower edge: r·k / (R·tan(w/2)), plus the section edge's lean;
- upper edge: the clearance box (1/16 step), plus the lean (lean ≈ r / tan of the cut's azimuth; 0.636° read at tube 0.01).

| Tube | Computed window (of a step) | Measured |
|---|---|---|
| 0.01 | 0.045 to 0.0767 | upper edge between 0.075 and 0.08 |
| 0.001 | 0.0044 to 0.0638 | folds from 0.004, last round at 0.0636, clean at 0.064 |

Both edges at tube 0.001 fall where this shape puts them. My earlier reading of that cell (the node beside the rim unlaid) was inferred, not read off corners, and this fits the edges better. **Ask the implementer for the first-fold corners at tube 0.001, 0.03 of a step.** If they are a section point and two lattice nodes, then case 2 as signed (the row beside a rim) cures nothing measured so far.

What I cannot place: on tube 0.01 the fraction-or-K arm takes 4 rounds at 1/32 and 0.04, below my lower edge of 0.045. Either the fold read is stricter than my dot test or it is another shape; those corners would say.

What makes it a refusal (computed ratio; the link to refusal is assumed): the ratio sag/(k·r) at the box's edge is about 2 at tube 0.01 (one added point clears it) and about 20 at tube 0.001 (a point added inside the span folds again). So look at:
- thinner tubes: tube 0.003 has ratio about 7, and I expect many rounds or a refusal over most of 0.014 to 0.066 of a step;
- more rows: k falls to 0.46 at rows 22.5° apart, so tube 0.01 with twice the rows should behave like a tube of about 0.0046.

**2. The same statement, with the limit moved from the row to the edge. Do not remove both phrases.**

With both removed, the sentence unlays a division line on every face of the run for any boundary point that drops any node on it, a hole deep in a face included. That is case 3 made much larger, and it is what the two phrases were there to stop. What limits case 2 properly is the edge, not the row. The sentence I would sign:

> Where the node stands on a line that a rim's chord point also stands on, and the point belongs to an edge that meets that rim, the point that serves stands on that line too; a line for which none does is not laid.

Today's means (item 3 of addendum 57) changes one phrase: "a division point whose line has **a node** the boundary clearance leaves unlaid for a point of an edge that meets that rim without crossing the line is not laid either, the end serving."

Cost of the remedy (computed): with the point unlaid, the end's piece is at most 1 + 1/16 + lean steps, which is 1.077 here, under the cap of 9/8. That holds while the lean is under 1/16 of a step. The count should report the widest piece so a thick tube or a shallow cut that breaks it is seen.

My yes to addendum 57's item 2 stands with this one change. Its case-3 condition carries over unchanged, now with "does not meet that rim" as what defines case 3.

For Ev's question: no new line of its own. It is the cell that item 5 already names (met the division's clauses and folded; a sentence in the clearance bullet closes it), provided the built rule's runs confirm.

**3. For the count:**
- Split the fourth bucket as cases 2 and 3 are split: the edge meets that rim without crossing, or it does not.
- For each cell in it: `a`, the row spacing, the tube radius, and rounds or refusal, so sag/(k·r) can be set against the outcome.
- The same shape on main over the ci set and pole map: a node dropped for a boundary point offset along the turn where the sag exceeds k·r. I expect none or few, since main's columns start a full step from the section edge. If main has them on ordinary bodies, they are the clearance's own debt and get a tracker row, not this rule.
- The widest piece after unlaying, as above.
