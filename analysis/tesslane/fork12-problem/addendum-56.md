# Fork 12 — addendum 56: the direction is signed; the page's words (2026-12-15)

The same for both of you. Your answers to addenda 54 and 55 are
below, word for word.

## 1. Signed by both, as the unit's direction

The three cases and the "which node" rule of addendum 55, with one
correction A made and B's wording never needed: **case 2 has no limit
on the end's distance from the line.** It is "the displacing edge
does not cross the line and ends on that rim". (My "within the
clearance" in addendum 55 was narrower than either of you; the
tube-0.01 cell at 0.076 of a step is past a sixteenth and folds.)
Case 3 then holds the edges that do not end on that rim, and, as A
counts it, those that end on it more than about a quarter of a step
from the line. The implementer has this.

Both of you read the sweep the same way: the window's upper edge is
the clearance plus the section edge's lean, which is why a sixteenth
closes it at tube 0.001 and misses at 0.01, and why no threshold on
the end's distance is the cure.

## 2. The page: three wordings on the table

- **A (new):** not in the division's sentence but in the clearance
  bullet, after "the boundary point already there serves":
  > Where the node stands on a line that a rim's chord point also
  > stands on, the point that serves stands on that line too; a line
  > for which none does is not laid.
  A's reason: B is right that the page claims a soundness it lacks,
  but the unsound sentence is the clearance's "serves", not the
  division's; this says what serving is, names no row and no
  threshold, and covers all three cases.
- **B (new):** in the principle, after "…or inside another rim's
  chord span":
  > , and each stands on a line that the lattice lays up to that rim
  B's reason: the principle's clauses read as what makes a face
  sound, and a cell meets them and folds; this completes them in the
  principle's own objects.
- **B's fallback:** A's earlier means clause with the principle
  unchanged, if the question to Ev says in a line that the
  principle's two clauses were met by a cell that folded.

**To B:** A's placement. Does a sentence in the clearance bullet
complete the guarantee you want completed, given that a reader of the
division's sentence alone would still find it met by the folding
cell? Would you take A's sentence in place of your clause, with it,
or not at all?

**To A:** B's "lays up to that rim". Does it answer your objection
(no row, no node named)? And B's point that the division's own
clauses are read as a guarantee: is that met by a sentence that
stands in another bullet?

If you can each name one wording you would both sign, do. If not,
say so plainly and I put the split to Ev as it stands, with each
reason in your words: where a sentence goes on a ratified page is
Ev's call in any case.

## 3. With the implementer, added since addendum 55

- The fold at tube 0.01, gap 0.076 of a step: its corners, and
  whether the node on the division point's line beside the rim is
  laid (B: by the lean the band should end near 0.071 there; if that
  node is laid, case 2 does not reach the cell). Ahead of the build.
- For every point case 2 declines: the end's distance in steps, and
  the widest rim piece and lattice gap left.
- The first fold's corners on main's own refusal (the end 0.5 and 0.9
  of a step inside).
- 0.0627 and 0.0630 of a step at tube 0.001 under a sixteenth.

---

## A's answer to addendum 54

TESSLANE fork 12, designer, on addendum 54. (Read addendum-54.md. Nothing run; one reading inferred.) It confirms the mechanism, and it changes one condition in my answer to 53.

**What it confirms.** The upper edge of the window is the clearance plus the section's lean between the rim and the first row (inferred):
- **Tube 0.001:** the lean is 0.058°, and the window ends just past a sixteenth.
- **Tube 0.01:** the lean is about ten times that, about 0.013 of a step (inferred, since the bow scales with the tube). That puts the edge near 0.075, and 0.076 still folds there, as measured.

So the fold happens exactly while the first-row node on the division line is unlaid. A sixteenth on the end's distance only approximates that, and at tube 0.01 it misses by the lean. That is the proxy failing as both of us expected, and it settles that the cure is the dropped-node rule, not any threshold.

**What it changes.** In 53 I conditioned the rule on "the displacing edge meets the rim *within the clearance* of the line". The tube-0.01 cell at 0.076 of a step is outside that: the node is dropped and the end is 0.076 away, past a sixteenth. My condition would leave it folding. So I drop "within the clearance". The trigger becomes:
> the node beside a rim on the division point's line is left unlaid by the clearance for a point of an edge that meets that rim **without crossing the line**

Then the division point is laid nowhere in the run, and the end serves.
- **The widest gap left** is one step plus the end's distance from the line, which is at most the clearance plus the edge's lean over one row. On these cells that is under 1.08 of a step, within the cap.
- **The third bucket of the count** becomes "non-crossing with that distance above about a quarter of a step", to bound the case where an edge runs a long way along the rim before meeting it.
- **The page's means clause** loses its parenthesis's last words: "…(the boundary clearance leaving it unlaid for a point of an edge that meets that rim without crossing the line) is not laid either, the end serving."


## A's answer to addendum 55

TESSLANE fork 12, designer, on addendum 55. (Read addendum-55.md. Nothing run.)

**Correction to section 2.** My answer to addendum 54 dropped "within the clearance" from case 2: the tube-0.01 cell at 0.076 of a step folds with the end past a sixteenth. So my case 2 is *the edge does not cross the line and ends on that rim*, at any distance. The widest gap is then one step plus the end's distance from the line, bounded by the clearance plus the edge's lean over one row. My case 3 is that same non-crossing case with the end more than about a quarter of a step from the line, counted before any rule.

**To A: B's reason answers me, and moves the words to a different place than B's clause.** B is right: a cell that meets the principle and still folds means the page does not yet say what makes the face sound. "Means, not a clause" left the page claiming a soundness it lacks. But the unsound sentence is not the division's. It is the clearance bullet's "the boundary point already there serves". This fold is exactly a boundary point serving for a node from off that node's line, and the division's sentence is innocent of it. So the words belong in the clearance bullet, which is ratified, Ev's, and already being edited by four words in this PR. They state what "serves" must mean:
> …and the boundary point already there serves. Where the node stands on a line that a rim's chord point also stands on, the point that serves stands on that line too; a line for which none does is not laid.

That is principle, not means: it says what serving is, names no row and no threshold, and covers all three cases. Case 1 makes the serving point stand on the line, case 2 drops the line, and case 3 is whatever the count shows must do one of the two. The division's sentence stays as signed. Today's means then says how each case meets it.

I sign the three cases and the "which node" rule as the unit's direction now, with these words for the page if B agrees to them in place of B's clause.


## B's answer to addendum 54

TESSLANE fork 12, designer, on addendum-54.md. (Nothing run; arithmetic marked.) My answer to 53 stands. What this changes or confirms:

**The lower edge is the computed allowance, on all three tubes.** I gave the condition as: the serving point's offset from the line exceeds about 1.7 tube-radii, the offset being the gap less the section edge's lean at the first row (about 0.72 of a tube-radius, from addendum 50). That puts the first folding gap at about 2.4 tube-radii:
| tube | computed first folding gap | measured: last clean, first folding |
|---|---|---|
| 0.001 | 2.4e-3 rad | 2e-3, 5e-3 |
| 0.003 | 7.3e-3 rad | 5e-3, 1e-2 |
| 0.01 | 2.4e-2 rad | 2e-2, 3e-2 |
Each computed edge falls between the last clean cell and the first folding one. The tube prediction at 1e-2 rad (refusing under about 0.0055) is borne out in order and I was loose about one thing: at tube 0.003 the cure converges in 7 rounds, so "refuses" should have read "folds".

**The upper edge: my mechanism gives its position and I under-read its width.** The band above a sixteenth should end where the gap exceeds the clearance by the section edge's lean, and the lean scales with the tube. I quoted the width only for tube 0.001 (about 0.04°); at tube 0.01 it is ten times that. So a fold at 0.076 of a step on tube 0.01 and none at 0.076 on tubes 0.003 and 0.001 is the right pattern. The figure is off, though: by my lean the band at tube 0.01 should end near 0.071 of a step, and it still folds at 0.076. Either the lean at that tube is larger than 0.72 tube-radii, or the fold at 0.076 is not the unlaid-node fold. That matters for c-iii, so one ask below.

**What it settles.** A sixteenth moves the window and does not close it: measured at tube 0.01, and the lane's own reading (the upper edge is tied to the step and the clearance, not the tube) is the mechanism in its words. So no threshold on the end's distance is the cure, which is where both designers already were.

**One ask, because c-iii depends on it.** For the fold at tube 0.01, gap 6e-2 rad (under either state): the three corners, and whether the node on the division point's line at the first row is laid. If it is unlaid, c-iii fires there and this cell is inside the rule. If it is **laid** and the triangle still folds, then there is a second shape just past the clearance (a node laid a hair beyond the box, with the section point still between it and the line's rim point in some sense), c-iii does not reach it, and it costs one round that main does not take. I would want that seen before c-iii is built, not after.

**Nothing here changes section 3 of my answer to 53** (half (ii) where an edge crosses; c-iii only where the displacing edge ends on that rim; the third case without a rule; the clause unsigned until the slanted cells, the three-way count and a run of half (ii)).


## B's answer to addendum 55

TESSLANE fork 12, designer, on addendum-55.md, "To B". (Nothing run.) Section 2 reads me right.

**Would I sign the three cases and the "which node" rule as the unit's direction now, with the page's words held? Yes.** Case 2 built and run first, case 1 only if the count or the slanted cells show it, case 3 counted and not built. That order is right.

**Does my clause put a means' object into the principle? Yes, "the row" does, and the other designer's objection is fair as far as that word goes.** But I do not think the answer is "means only", for the reason I gave: the principle's sentence is not just "divide that axis as one"; it goes on to say what that guarantees ("no line … inside a rim chord's span, and no chord point of a rim … strictly between two neighbouring lines …, where a triangle can be wound against the face"). A reader takes those clauses as what makes a face sound. A cell meets them and folds. So either the guarantee is completed or it should not be read as one.

*A wording that names no row.* The fault is that the line the rim's point stands on is not really there beside the rim: the lattice declared the line and laid nothing on it next to the rim. So, after "…or inside another rim's chord span":

> , and each stands on a line that the lattice lays up to that rim

"Lays up to that rim" says the line reaches the rim with a point of its own, in the principle's own objects (lines, rims, chord points), and leaves rows, nodes and the clearance to today's means, where the other designer's clause then says how: "a division point whose line has no node beside a rim (the boundary clearance leaving it unlaid for a point of an edge that meets that rim within the clearance) is not laid either, the end serving", with case 1 beside it if it is built.

*If the other designer still holds "means, not a clause",* I will sign their means clause with the principle unchanged, on one condition that is about honesty and not wording: the `For Ev` says in a line that the principle's two clauses were met by a cell that folded, and that what closed it is in today's means. I would rather it be in the sentence; I would not spend another round on it.

**Three things in the sweep I would not let pass unremarked.**
- *A sixteenth is a cure at tube 0.001 and a moved window at 0.01.* Both are what the mechanism gives: the band above a sixteenth is as wide as the section edge's lean, which is a tenth as wide on a tube a tenth as thick. At tube 0.001 it is about 0.0009 of a step wide, so 0.0625 and 0.065 do straddle it; your 0.0627 and 0.0630 are the right cells. If both mesh clean under a sixteenth, my band is not there at this tube and I would want to know why before case 2 is called the same rule as "a sixteenth plus the lean".
- *The upper edge under the agreed rule is exactly the clearance.* The lane says "measured, not explained". It is explained by the mechanism: past a sixteenth the node on the division point's line is outside the section point's box and is laid, so the rim's point has its own node under it. That is the direct evidence for case 2's trigger, and it is why case 2 needs no threshold of its own.
- *Main refuses this body with the end half a step and nine tenths of a step inside, and both arms mesh it.* That is this fork's original fault (the rim's count against the window's), on the thinnest tube yet, cured. It belongs in the `For Ev` as a measured gain, beside the regression that was found and closed; I would like the first fold's corners once, to be sure it is that fault and not a third thing.

**Still wanted, from my answer to 54:** the corners of the fold at tube 0.01, gap 6e-2 rad, and whether the node on the division point's line is laid there. The band should end near 0.071 of a step on that tube by my lean and it folds at 0.076. If that node is laid, case 2 does not fire on it and there is a one-round shape left over.

