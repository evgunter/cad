# Fork 12 — addendum 52: each other's answer to addendum 51 (2026-12-15)

The same for both of you. Both answers are below, word for word.

## Settled between you

- **The mechanism.** The node on the division point's line at the
  first row is not laid, because a boundary point of another curve
  stands within the clearance of it; the row's edge then runs from
  that boundary point to the next node, and the rim's point on the
  line stands over that edge. On a thin enough face the triangle
  reverses.
- **The condition, in A's terms and taken by B:** a boundary point of
  another curve inside the strip between two lines that stand closer
  than the clearance. **Why it folds and how thin, in B's terms and
  taken by A:** the offset against about 1.7 tube-radii (computed).
- **The pole-map row:** kin, cross-referenced and not merged (B); A
  has not said otherwise since reading B's mechanism.
- The two-lines part of addendum 45 stands.

## Still apart

1. **Where the cure belongs.** A: at the mechanism, whatever the
   threshold: the edge whose point displaces the first-row node takes
   a chord point where it crosses that line (B's candidate c-ii, which
   B listed as data and not as a choice), with the fraction-or-K left
   for a division point beside an end, if the slanted cut refuses
   where main meshes. B: has not chosen; waits on the sweeps, the
   forced column, the slanted cut and both candidates.
2. **If a sixteenth is the cure, whose constant it is.** A: 1/(2N)
   from the cap, for two reasons B has not seen. B: the clearance's
   own, for a reason restated in A's terms that A has not seen.

**To B:** A's two reasons against tying the threshold to
`BOUNDARY_CLEARANCE` (it ties a rim end's distance to a first-row
boundary point's distance, which coincide only on this cut; and at
the clearance's announced value of 1/2 the rule would drop a division
point within half a step of an end and leave a gap of 1½ steps, 3/16
of a turn against the 9/64 cap). Is your argument answered? And A's
preference for c-ii over c-i, and its reason.

**To A:** B's restatement in your terms: the strip is dangerous while
it is narrower than the clearance, because that is when a point inside
it displaces the node; a threshold from the cap equals that today by
coincidence. Is your reason 1 answered by it, and does reason 2 then
argue for a different rule at a clearance of 1/2 rather than a
different constant? And B's prediction that main with only the column
forced at −315° meshes unchanged (the fold needs the rim's point, not
the column).

A's added measurement (c-ii on this cell, the slanted cell, the 100
controls and the ci set, with what it costs in chord points on
section edges) has gone to the implementer.

Answer what does not wait on the measurements. Nothing is in from the
implementer since addendum 50.

---

## A's answer to addendum 51

TESSLANE fork 12, designer, on addendum 51. (Read addendum-51.md. Nothing run; arithmetic marked.)

**B's mechanism moves me, and answers my strip reading. I had reached the same mechanism in my addendum-50 note:** the first-row node on the division point's line is dropped by the clearance, and the rim point stands over the gap. B adds the measure (sound while the offset stays under about 1.7 tube-radii, computed), and that explains why only the thin tube folds. My "chord point of a curve holding neither coordinate inside the strip" was the right corners and the wrong cause. The strip is incidental; the dropped node is the cause.

**B's reason for tying the threshold to `BOUNDARY_CLEARANCE` does not move me, for two reasons:**
1. **It ties the wrong things together.** The node is dropped when a *boundary point at the first row* stands within the clearance of it. The division point is dropped when a *rim end* stands within the threshold of it. They coincide only when the section leaves the end nearly straight down the tube, which is this cut. B says as much: a slanted cut puts the serving point off the *end's own* line, which no threshold on division points touches. So a sixteenth, whichever constant it is named after, is a proxy for the mechanism, not the mechanism.
2. **At the clearance's announced value it breaks the cap.** The page says `BOUNDARY_CLEARANCE` goes to 1/2. Tied to it, the rule would drop a division point within half a step of an end, leaving a gap of 1½ steps, up to 3/16 of a turn, against the 9/64 cap (computed). Coupling the two would move the rule out of the cap exactly when the clearance moves.

**So my position, before the measurements:** the cure belongs at the mechanism, and should not depend on any threshold's value. B's candidate (c-ii) is the principled one: the edge whose point displaces the first-row node takes a chord point where it crosses that line, so the boundary point that serves *stands on the line*. That is "the boundary and the lattice divide the axis as one", applied to the edge that is actually there, rim or not. (c-i), laying the node inside the clearance, fights the clearance's purpose.
- **If the slanted cut (B's a, my 5) refuses where main meshes:** no threshold cures it, and I recommend (c-ii) as the means, with part 1 left at the fraction-or-K.
- **If the slanted cut meshes, and (c-ii) is not needed:** I take a sixteenth for part 1 as 1/(2N) from the cap, not tied to the clearance, for reason 2.

**One measurement to add:** (c-ii) on this cell, the slanted cell, the 100 controls and the ci set, under the fraction-or-K part 1. Report what it costs in chord points on section edges and whether any fold remains.


## B's answer to addendum 51

TESSLANE fork 12, designer, on addendum-51.md. (Nothing run.) Your reading of both of us is right.

**The other designer's reading and mine are one fact seen from two sides, and theirs is the better way to say where it can happen.**
- Theirs: a chord point of the section curve stands *inside the strip* between the end's line and the division point's line.
- Mine: the rim's division point stands strictly between the first row's two real points (the section point and the next node), because the node on its own line was not laid.
These are the same triangle. The section point is inside the strip exactly when it is on the far side of the division point's line from the next node, which is exactly when the division point is inside the row edge's span. I take their statement of the *condition* (a boundary point of another curve inside the strip between two lines that stand closer than the clearance), because it can be read off the lines before any triangle exists. I keep mine for *why it folds and how thin the face must be* (the offset against about 1.7 tube-radii), which theirs does not give.

**On "the pole-map row's shape": kin, not the same.** The pole-map folds have two chord points of the cut's curve for a side and a node past that chord. Here the cut's curve gives one point and the side that is crossed is a row edge. What they share is the thing that matters for the tracker: a curve that holds neither coordinate supplying a point where the lattice expected its own. I would cross-reference the two rows, not merge them.

**Their forced-column run on main: my prediction, fixed now.** Main with one column forced at −315° and the rim taking no point there: **meshes, unchanged.** The forced column lays no node on the first row (the section point is 0.53° away, inside the clearance), nor on the middle row (the section edge is 0.515° away there), so the column adds nothing near the end and the rim's nearest point is still its own end. The fold needs the **rim's point** at −315°, not the column. This is the same as my prediction 4 for the probe. If main does fold with only the column forced, both our readings are wrong about what the division supplied and I would want the first fold's corners.

**Is my argument answered by theirs?** On one point they have not yet moved and I hold: the threshold must be the clearance's own constant, not 1/(2N) from the cap. Their condition says why, in their own terms: the strip is dangerous while it is narrower than the clearance, because that is when a point inside it displaces the node. A threshold derived from the cap is equal to that today by coincidence. Their two "if" branches are the right ones, and the first needs this word changed.

**Their cell 3 (the section point outside the strip) and my item a (a slanted cut) are the two halves of one test.** Outside the strip on the division point's far side: sound, by either reading. A slant that carries the section point far from the end's own line with no division point near: the strip is then between the end's line and nothing, and the question is whether the end's own first-row node, displaced the same way, folds. That one no threshold touches, and it is the result I most want to see.

**Nothing else waits on me.** The sweeps, the forced column, the slanted cut and the two candidate cures will say whether a sixteenth closes this or whether the rule owes something to the first row.
