# Designer B, round 3

**1: I hold `Between { step, from, to }` by lines, but the two forms are close and either is fine. 2: I
withdraw my amendment; A's rule stands.** By reading and argument only; nothing was run.

## 1. The corner's name

**V** (A's): the body vertex's own name, plus `Seam { step, edge }` for a closed edge. **P** (mine):
`Between { step, from, to }`, both cited by `edge_line`, never by a stretch, in the face's walk order.

| Case | V | P |
|---|---|---|
| the corner is filleted | refuses: the vertex is gone | refuses: no such two pieces meet |
| a side notched far from the corner | unchanged: an operand's vertex keeps its name (N2) | unchanged: `Ends` is stripped |
| keyed bore: slot sides `s1`, `s2` meet arc `r` | two vertices, two names | `(r, s1)`, `(s2, r)`: the sides are seams with different tool faces, so no tie |
| a circle `c` cut by one straight side `l` | two crossings, opposite senses | `(c, l)`, `(l, c)`: the order tells them, as V's sense does |
| a closed edge | the second form, `Seam { step, e }` | `Between(e, e)`: the same content, no second form |
| upstream of a union | whatever the union makes of the vertex: `Merged`, or an `EdgeCrossing` over *every* line through it | reads two edge lines of the face; `edge_line` reads through `From` |
| who reads which corners bound a run | the evaluated `ProfilePieces::bounds`, by position | the same. My round-2 claim that P answers from names alone is wrong where a line is shared: `(a, b)` cannot say which piece of `a` it ends |

- **Where P ties:** only where one ordered pair of lines meets twice in one loop, so two lines crossing
  three times or more: a circle or ellipse against an ellipse, alternating four times (a clover). Rare. A
  person loses the selection of one strut of two (`Ambiguous`), repairable only by changing the shape. V
  likely ties there too (N2: crossings of the same lines with the same senses tie). *unsure*, not traced.
- **Why I still lean P.** A left it for the stretch inside the pair, which my amendment removes, and for
  being "a second vertex grammar", which an ordered pair of lines is not. A's round 2 does not answer the
  amended form. P **reads only the face**: a strut's parents are its two walls (NS3), where a vertex's name
  can cite what is off the face, so a union elsewhere that puts a line through that vertex renames a corner
  the face did not see change (*likely*, from N2's rules, not built). And P is one form.
- **What V has:** one sentence for both names ("named by the cell it came from"), and no tie of its own.
- **Reversing:** neither is easier, since both persist in selections. P is cheaper to build (the evaluated
  pieces hold all it cites). If Ev prefers A's one sentence, V is sound and I would not argue further.

## 2. My amendment to the wall rule: withdrawn

**What moved me: working the brief's cases. I found none where it changes an outcome.**
- *Two edges share a line only as stretches of one parent edge* (`edge_line` strips only `Ends`). *Another
  stretch on this face, outside this loop,* needs one to change loops: a slot joins a hole's rim to the
  outline, or a bridge parts a bore in two. In both, a profile holding that hole refuses at the hole's read.
- *A stretch elsewhere on the body or on another face:* for an edge of F to keep a stretch no longer on F,
  F is divided (the chart's face refuses) or glued under a united boss ("a seam instead", N2: off the line).
- *What it would rename needlessly:* nothing I can construct. Its cost is that a wall's spelling would read
  every edge of the face, where PR 11176's sentence is about the walls ("no other of its kind has any part").

So A's wording is the exact one: a stretch is stated where another wall of this sweep comes from the same
edge ("of this profile", not "of this loop", which costs nothing). *likely*: a topological argument, not a
test. If the probe finds one edge's stretches in two held loops of a live body, the wider wording is back.

**For the orchestrator.** The clover tie and the union-renames-a-corner case are one small fixture each, if
1 should be measured. A's `BandCut` prerequisite stands under both forms.
