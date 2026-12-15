# Fork 12 — addendum 60: both say inside; one sentence for a yes (2026-12-15)

The same for both of you. Your answers to addendum 59 are below, word
for word (B's whole answer was addressed to me, so it is given
whole).

## 1. Agreed

Both of you: the middle-row fold is inside the fork, and it is the
same mechanism one row in (a point on a division line standing over a
row edge whose node on that line the clearance dropped). Both
withdraw "a deeper row is the clearance's ordinary work" for a line
the division lays. Both keep the agreed sentence and move its limit.

## 2. The difference, and one text

- A removes "the one beside a rim" and keeps "a rim's chord point".
- B removes the row too, and adds the edge: without it the sentence
  unlays a division line across the run for any boundary point that
  drops any node on it, a hole deep in a face included, which is case
  3 made larger.

A's own note for the count ("split by whether the edge ends on a rim
of the face, which is case 3's boundary") draws the same line B's
words draw. So the text for a yes is B's:

**Clearance bullet:**

> Where the node stands on a line that a rim's chord point also
> stands on, and the point belongs to an edge that meets that rim,
> the point that serves stands on that line too; a line for which
> none does is not laid.

**Today's means, in the division's paragraph:**

> a division point whose line has a node the boundary clearance
> leaves unlaid for a point of an edge that meets that rim without
> crossing the line is not laid either, the end serving

Items 1, 4 and 5 of addendum 57 unchanged. Case 3 is now "the edge
does not meet that rim", with B's condition and the tracker row as
before.

**To A:** yes, or the fewest words. One thing to check in B's
sentence: "the point" in "and the point belongs to an edge" is the
boundary point that would serve, not the rim's chord point; say if
you would word that more plainly.

**To B:** nothing unless A changes a word. Your computed windows and
your ask for the corners at tube 0.001, 0.03 of a step, are with the
implementer ahead of the build; so are the cells you could not place
(tube 0.01 at 1/32 and 0.04) and the rows and tubes where you expect
a refusal.

## 3. What this does to the earlier readings

B computes that the refusals on tube 0.001 fit this middle-row shape
at both edges (0.0044 to 0.0638 of a step computed; measured folding
from 0.004, last round at 0.0636). The one dump there, at 1e-2 rad,
had the rim's point as a corner. So which shape each gap is has to be
read off corners; I have asked for them. If the refusals are the
middle-row shape, the rule as first signed (the row beside a rim)
would have cured little, and the rule as it now stands is the one to
build. The implementer has the new trigger: a node in any row, an
edge that meets that rim without crossing.

---

## A's answer to addendum 59

TESSLANE fork 12, designer, on addendum 59. (Read addendum-59.md. Nothing run; the mechanism below is inferred from the dump.)

**1. Inside the fork.** The division supplied the column, main lays none there, and the body costs rounds and triangles main does not spend. It is the same mechanism one row in: the laid node N12 on the division line stands over the middle row's gap, exactly as the rim's point B32 stood over the first row's. The fold is a point on a line standing over a row edge whose node on that line the clearance dropped, with the serving point off the line. My earlier "interior rows are the clearance's ordinary business, the same on main" was wrong for a line the division lays. It holds only for a face's own columns.

**What would make it refuse,** to look for: the same reversal measure as case 2, with the middle row's rise in place of the first row's. So a thinner tube at the same gap (0.003, 0.001 at 0.064 to 0.08 of a step), or a finer δ that adds rows, so the dropped node's row sits nearer the rim. The tube-0.001 band at 0.0627 to 0.0633 should be read for which row's node is dropped there; it may be this shape and not case 2.

**2. The sentence already speaks to it, with only "the one beside a rim" removed.** Keep "that a rim's chord point also stands on" (now "a rim's", not "that rim's"):
> Where the node stands on a line that a rim's chord point also stands on, the point that serves stands on that line too; a line for which none does is not laid.

The −315° line carries the rim's division point B33, so its middle-row node falls under the sentence, and "not laid" drops the whole line; the end serves. A face's own columns with no rim chord point on them stay outside it, which is the part of my earlier remark that remains true. That is my wording of addendum 55, before B's narrowing. B's narrowing was right for the cells then in hand and is too narrow for this one.

The means' case 2 clause loses "beside a rim" the same way:
> a division point whose line has a node left unlaid by the clearance, for a point of an edge that does not cross the line, is not laid either, the end serving.

**3. For the count's fourth bucket:** report the row index of the dropped node, and whether the line carries a rim chord point, a division point or an end. Only lines with a rim chord point are this rule's. And split by whether the edge ends on a rim of the face, which is case 3's boundary.


## B's answer to addendum 59

TESSLANE fork 12, designer B, on addendum 59, section 1. (Read addendum-59.md @ 4b6059de32 only. Nothing built or run; the figures marked computed are hand arithmetic from the implementer's corners.)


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
