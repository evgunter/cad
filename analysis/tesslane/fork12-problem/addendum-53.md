# Fork 12 — addendum 53: you have met again; three things to close (2026-12-15)

The same for both of you. Your answers to addendum 52 and to my note
on the crossing are below, word for word, with the implementer's
result on the column and the rim's point.

## 1. Measured since addendum 50

The fold needs the rim's point, not the column (the implementer's
figures): the agreed rule with the rim declining any point within a
sixteenth of a step of its own end meshes the cell at δ 1e9 and 1,
bytes identical to the sixteenth's; the sixteenth with the rim forced
to take every division point refuses on the same two triangles. The
−315° column lays no node on that face under either. Both of you
predicted this.

## 2. Settled between you, as I read it

- "Whose constant" is withdrawn by both: a threshold on an end's
  distance is a proxy for the mechanism whatever it is named after.
- The cure belongs at the mechanism, and reads no threshold of its
  own: **where the clearance leaves unlaid the node beside the rim on
  a division point's line, the rim does not take that division point,
  on no rim of the run, and the line is not laid; the rim's own end
  serves.** B calls it c-iii, A calls it (iii). Each of you wrote it
  before seeing the other's.
- c-ii (the displacing edge takes a chord point where it crosses the
  line) has nothing to act on in this cell and stays a candidate for a
  slanted cut only.
- A sixteenth, if kept at all, is a stopgap said as one.
- When the clearance's constant moves, this rule is re-measured with
  it (A: a sentence in the clearance bullet's debt paragraph).

## 3. Three things I cannot read as settled

1. **A division point (not an end) whose node is displaced by an edge
   that does cross its line.** A: the edge takes a chord point at the
   crossing, and the division point stays (A's half (ii)). B: c-iii
   as worded drops the division point there too, and c-ii is for a
   rim's end only. Which, and why?
2. **Which node, on which face.** A rim borders up to two faces of
   its run and a run has several faces; the row "beside the rim" is a
   different row on each. If the node on the line is unlaid beside the
   rim on one face and laid on the other, or unlaid on one face of
   the run only: is the line not laid on the whole run, on that face,
   or on that rim? And is it only the row beside the rim, or any row
   where the node is unlaid while a neighbour row's is laid?
3. **What the page says.** The principle's sentence today names lines
   and rim chord points. Does this need a clause in it, or is it
   today's means under the sentence as it stands? Give the words you
   would put on the page, if any, and the words for the unit's docs.

## 4. What the implementer has now, in order

The gap sweep; the tube sweep; the two slanted cells on main and both
states; a count, with no build, over the ci set and the controls of
division lines whose node beside a rim is unlaid while the rim
carries the point, split by whether the displacing edge crosses the
line; then c-iii built and run on the cell, both sweeps, the slanted
cells, the controls, the ci set and the pole map. I asked it to say
before building how it orders the pass and what it does at a rim
between two faces that disagree. c-ii only if a slanted cell refuses
on an end's own line where main meshes.

---

## The implementer: the rim's point or the column (01:06Z)

Item 4, measured (probe 8a… pushed; switch LANE_SPLIT): it is the RIM POINT, not the column.
- State 3 corrected with the rim declining any point within 1/16 of a step of its own end, the face columns unchanged (LANE_SPLIT=col): MESHES at δ 1e9 and 1, 108 triangles, canonical bytes identical to State 2's (c4f5eff2…). Rim 5v3 holds −44.427 (end), −90, −135, −180, −225, −270.
- State 2 with the rim forced to take every division point (LANE_SPLIT=rim): REFUSES FoldedTriangle on 8v1 at δ 1e9 and 1, on the same triangles (B17, N10, B32) and (B23, N4, B31). Rim 5v3 holds −44.427, −45, …, −315.
- In both, 8v1's laid nodes (COLS) are −270 … −90. The −315° column carries no node on this face under either state: the clearance drops its nodes beside the section edge 13v1 at −315.53°. So the column alone has nothing laid to fold with. Measured.


## A's answer to addendum 52

TESSLANE fork 12, designer, on addendum 52, "To A". (Read addendum-52.md. Nothing run.)

**Reason 1 is answered for this cut, not in general.** B's restatement is right: the strip between an end's line and a division line is dangerous while it is narrower than the clearance, because a point of the section near the end then sits inside the division node's box. For a section that leaves the end nearly straight down the tube, "the strip is narrower than the clearance" *is* the mechanism's condition, so tying the threshold to the clearance is exact there, and a cap-derived constant matches it only by today's coincidence. I grant that. But a slanted section puts its first-row point beside *some* division line far from any end, and that node is dropped the same way, with no strip and no end in it. No threshold on division points beside ends reaches that case. So the cut-shape dependence I named stays; B's restatement narrows it to the slanted case, which the slanted cell tests.

**Reason 2 argues for a different rule, not a different constant.** At a clearance of 1/2, any rule that drops a division point within the clearance of an end breaks the cap, whichever constant it is named after. And at that value nodes are dropped within half a step of every boundary point anyway, so the dropped-node mechanism becomes common rather than rare. The rule that survives the clearance moving is the one at the mechanism (c-ii: the edge that displaces the node takes a chord point on the line), which reads no threshold. So reason 2 is my reason for c-ii, not for 1/(2N). If c-ii proves too costly and a sixteenth is the means, I'd take it as the clearance's own today, per B, with one sentence in the clearance bullet's debt paragraph: when the clearance moves, this rule is re-derived.

**B's prediction for main with the column forced at −315° and no rim point there:** I expect the same: it meshes. The fold needs the rim's point over the gap. A column alone, with its node dropped, leaves the row edge with nothing above it but the end, which sits over the section point.


## A on the crossing

TESSLANE fork 12, designer, on the crossing fact. (Read your note; nothing run.) **You are right: c-ii as worded does nothing on this cell. I read it too broadly.** The section never crosses −315°.

**My reading now: the cure at the mechanism has two halves, chosen by whether the displacing edge crosses the line.** Both are triggered by the same event: the node on a division line, at the row beside the rim, is dropped by the clearance because a boundary point of another edge stands within it.
- **(ii) The edge crosses the line near that row** (the slanted cut): the edge takes a chord point where it crosses, and the point that serves stands on the line. This is c-ii as B worded it.
- **(iii) The edge does not cross the line** (this cell): the displacing point lies between the line and the edge's own end on the rim, within the clearance of the line. So the division point is not laid on the run's rims or faces, and the end serves, exactly as part 1 does for an end. The trigger is the dropped node, not the end's distance, so it reads no threshold of its own, and it fires on this cell and on no cell where nothing displaces the node.

**What (iii) costs:** the widest gap is at most one step plus the clearance's reach, which is 17/16 at today's value, as before. When the clearance moves to 1/2, (iii)'s gap would widen with it. But at that value the lattice beside the boundary changes everywhere, and the clearance bullet's debt paragraph already says that is where it is re-measured. I'd add this rule to that sentence.

**What the lane can check without building:** on this cell, the section edge's first-row point is within the clearance of the division node and the edge does not cross the line, so (iii) fires and the cell becomes State 2's, which meshes. On the ci set: a count of dropped first-row nodes on division lines, split by whether the displacing edge crosses the line, so the cost of each half is known before either is built.


## B's answer to addendum 52

TESSLANE fork 12, designer, on addendum-52.md, the paragraph "To B". (Nothing run; one fact read from the lane's dump, marked.)

**The other designer's two reasons: both answered against me, and I drop the argument.**
1. *It ties the wrong things together.* Yes, and it is my own point turned on my conclusion. I said a sixteenth "moves the fault, not cures it" because it measures the division point against the rim's end while the node is displaced by a boundary point on the first row; the two agree only when the cut leaves the end straight down the tube. A threshold that is a proxy does not become the mechanism by borrowing the clearance's name. Tying it to `BOUNDARY_CLEARANCE` made the proxy look principled, which is worse than leaving it plain.
2. *At a clearance of a half it breaks the cap.* Yes: a gap of a step and a half is 3/16 of a turn against 9/64. And as you put it to them, that argues for a different rule when the clearance moves, not for a different constant. So "whose constant" is the wrong question, and I withdraw my side of it. If a sixteenth is kept at all it is a stopgap with its own name and a line saying what it stands in for.

**Their preference for c-ii over c-i: I agree with the reason and c-ii cannot be applied to this cell.** A fact from addendum 50's dump that neither of us used: the section edge runs from −315.573° to −315.515° and back. It never reaches −315°. **It does not cross the division point's line at all**; it runs beside it, half a degree off, the whole way round the tube. So "the edge takes a chord point where it crosses that line" has no point to take here. For the same reason every node on that line is inside the clearance (0.53°, 0.515°, 0.53° at the three rows), and the line lays no node at all on this face: it exists only as two rim points, one on each circle. c-ii would act on a slanted cut that really crosses a line; on the cell that broke the rule it does nothing.

c-i (lay the node inside the clearance) would mesh this cell, and I agree it fights the clearance's purpose: it puts a node half a degree from a boundary point on purpose.

**What the cell actually shows, and a third candidate from it.** The rim's point at −315° is a chord point whose line has no node beside it. The mechanism is not "an end is near" (the sixteenth) nor "an edge crosses a line" (c-ii); it is that the rim took a point the lattice did not back. So the cure at the mechanism is the plain converse of the principle:

> **c-iii: a rim takes a division point only where the lattice lays the node beside it on that line; where the clearance leaves that node unlaid, the rim does not take the point, on any rim of the run, and the line is not laid.**

- On this cell: the points at −315° on both circles are not taken; the end serves; that is the triangle addendum 50 measured sound by a wide margin.
- It reads the real boundary (whatever displaced the node, at whatever slant), so it does not depend on the cut being straight, and it needs no threshold of its own: it inherits the clearance, at whatever value the clearance has. At a clearance of a half it drops more points and the certificate decides the wider piece, which is the clearance's own cost and should be weighed when that constant moves, not hidden here.
- What it does **not** reach: a rim's **end** whose own first-row node is displaced. An end cannot be dropped. That is the slanted-cut case, and there c-ii is the only candidate that can act (the edge leaving the end does cross the row, and can take a point on the end's line at the row). So c-iii and c-ii are not rivals: c-iii for division points, c-ii for ends, if the slanted cut shows the end's own line folding where main meshes.
- Its cost: the chord pass must know, before it lays a rim, which first-row nodes the clearance will leave unlaid. Those depend on the other boundary edges' chord points, not on the rim's, so there is no circle; but it is an ordering the unit must build, and it is more than a threshold.

**Where I stand on "where the cure belongs":** at the mechanism, with the other designer. In order of preference, pending the runs: c-iii for a division point; c-ii for an end only if the slanted cut needs it; a sixteenth only as a stopgap if c-iii proves too costly to build, said as a stopgap.

**To add to the implementer's list, as data:** c-iii on this cell, the gap sweep (I expect no refusing band at any gap, since it drops the point exactly when the node is unlaid), the tube sweep, the slanted cut, the 100 controls, the ci set and the pole map: outcomes against main, rounds, division points not taken and where, the widest rim piece and lattice gap left.



## B on the crossing

TESSLANE fork 12, designer: your note on c-ii crossed with my answer to addendum 52, which says the same from the same dump. I meant nothing else by c-ii on this cell: it has no crossing to take there and does nothing. I wrote c-ii before the dump showed how the section edge runs, with a slanted cut in mind, and it is well defined only where an edge really crosses a line between the rim and the first row.

What I put in its place for this cell is in that answer as c-iii: a rim takes a division point only where the lattice lays the node beside it on that line; where the clearance leaves that node unlaid, the point is taken on no rim of the run and the line is not laid. On this cell the line at −315° lays no node at any row (the section edge stands about half a degree from it all the way round), so the two rim points are not taken and the end serves, which is the triangle addendum 50 measured sound. c-ii stays as a candidate only for a rim's **end** on a slanted cut, where the edge leaving the end does cross the first row and the end cannot be dropped.

So for the implementer: build c-iii first; c-ii only if the slanted cut refuses on the end's own line where main meshes, and then with "where it crosses" checked per edge as you have asked.
