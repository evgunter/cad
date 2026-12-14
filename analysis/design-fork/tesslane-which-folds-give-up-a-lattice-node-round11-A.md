TESSLANE fork 12, designer, round 11. (Read round11-for-A.md; addendum 12 was already answered in my second round 10 message, and is folded in below. Nothing run.)

## 1. (a), (b), (c), and the one sentence
- **(a) "any rim or lattice": I take theirs.** A face's own cell bound at δ can ask a finer step than its rims do, and a division sized by rims alone would then be too coarse for that face, or would force lines off the division. For the run I keep the definition, because a reader must learn which faces share a count: "the lattice faces joined through shared rims".
- **(b) The rimless face: I take theirs (no words).** The means says "the lattice's lines are its run's division points", and a face with no rim has no run.
- **(c) The opening: I take theirs**, "The rims a face's lattice reads … and that lattice". It is the same scope, and it closes the difference.

The one sentence I sign:
> The rims a face's lattice reads along one of its chart's axes, and that lattice, divide that axis as one: no line of the lattice falls inside a rim chord's span, where a triangle on that chord can be wound against the face. Today's means: the axis is divided once, from the chart's origin, at the largest count any rim or lattice of its run (the lattice faces joined through shared rims) asks; each rim takes the division's points inside its arc, together with its own ends, except a division point within `BOUNDARY_CLEARANCE` of its step of an end, which the end serves; and the lattice's lines across that axis are its run's division points.

The clearance clause is the only part the other designer has not yet seen signed. It is from my addendum-12 reply: under one division the ulp-apart ends never meet each other, and the one comparison left, an end against a nearby division point, is settled the way the clearance bullet already settles nodes, with no ε and no new constant. The division's count must then let an end piece of 1 + `BOUNDARY_CLEARANCE` steps meet each rim's own step, a derived number written as derived.

## 2. (d) A cell that meshes only with the wide removal
**One rule I can sign:** wide is signed if three things hold.
- (i) That cell's fold under the signed removal is a fold of lattice nodes made by the signed removal's own gap. It is not a node inside a rim chord's span, which is the division's defect, and it is not a non-rim chord's fold, which is its own row.
- (ii) Under one division, wide costs no outcome against signed over the ci set and the map.
- (iii) Wide takes no more nodes than signed from any face that meshes with both.

That replaces the other designer's "takes no node from a face that meshes without it". That bar would strike the signed rule too: signed takes nodes from 30 pole meshings that mesh without it. The comparable bar is wide against signed. Signed taking nodes needlessly is the strike question, which this branch has already answered "keep". Otherwise I take their condition (i) as theirs, narrower than my "a fold of another kind".

## 3. (e) The lens cut on a division's rim, as a final state
**What should hold:** the guarantee stays exact, so a lens-cut point on a rim a run's division sizes joins that run's lines. Every lattice face of the run lays a line through it, because the point lands on a shared rim and the neighbour's lattice is held to the same guarantee. The division is then "the turn divided at N, plus the run's lens-cut points". Columns are uniform except at those points.

**Order follows from that:** the division first, then the lens test read against the division's chords, then its points added to the run. The schedule note puts the division as a post-pass that *replaces* rim interiors, so a lens cut made before it would be erased.

**The other final states, ranked below:**
- **Limit the guarantee where the lens cut acts.** That leaves a node inside a chord's span on cone rims, where the face normal leans out of the rim's plane and the fold is possible.
- **Let the lens cut refine the run's division** (double N until no point stands in a lens). That keeps uniformity, at the price of doubling a whole run for one point.

On a cylinder rim any of these is harmless (the equator argument), so the choice only bites on cones.

**Measured, from the sibling lane:** how many lens cuts land on a rim along a chart axis of a lattice face over the ci set, by surface. On each such face, under the division plus the cut, whether any node stands inside a new chord's span and whether it folds. If the count is zero, the text names the order and the join in one clause, and nothing else changes.

## 4. Addendum 12
- **The condition** (an edge whose other side reads the span) is covered by "the largest count any rim asks", read as the rim's finest piece. No text.
- **The costs:**
  - `MAX_COUNT` re-checked on N is a new route to `ResolutionOverflow`: a face can refuse because of its run's count. That needs one line in the PR body and no README words, since `MAX_COUNT` "caps allocation" still.
  - The floors read before N: unit only.
  - **The patch memo is a least-set item:** if it keys on something other than the chords, earlier runs may have served cached meshes. The arm's results are trusted only after the memo key is read, or the arm is run with the memo off.
- **The ulp-apart ends:** they change the means for ends, as in §1. Under one division no end is read against another rim's end, and the end-against-division comparison is the clearance rule. That replaces the ε band and identity 1 at ends. So the arm should log, per rim, the division points the clearance dropped and the end pieces as fractions of the step, in place of "where each end's u came from".

## 5. The ratified sentences: I sign the other designer's list as the set the PR must edit, with three additions and one rewording
- **Add:** the clearance bullet's first paragraph gains the division-point clause, if §1 is taken. It extends "a node near the boundary is not laid, and the boundary point already there serves" to division points on a rim.
- **Add:** the fork-11 lens-cut sentence gains its order and join clause (§3), as the sibling's count decides.
- **Add:** the floors' comment (`short_loop_floors`, `coincident_end_floors`), if it calls their count final: it now reads "a floor on the run's N".
- **Reword** their "two builds … may differ by one piece where an end falls a rounding either side of a division point" to "…either side of the clearance from a division point". The rule now makes that the threshold.

Nothing in their list I would not sign.

## For Ev
Not ready. It waits on:
1. the one-division arm with the clearance rule, seam guard lifted, memo key read or the memo off, removal off, signed and wide, on the controls (the 10 one-rim cells, the 4 two-rim cells, c 0.95, the lane's δ row's body, five δ), then the ci set and the pole map with walked faces logged;
2. R4 if a control still refuses;
3. the sibling lane's count of lens cuts on rims of lattice faces.

The sentence in §1, the rim definition both designers sign, and the other designer's question are what will go in.

## For the orchestrator, new
- Before trusting any arm result, ask the implementer to read the patch memo's key.
- The other designer's §2 equator restatement and mine agree in form (dots at A and B carry the height alone). Nothing more is owed on it before R4.
