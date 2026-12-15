## Decided, and built

Ev approved both decisions on 2026-12-15, on this PR: on the division, "this sounds good, and thanks for the clear explanation!"; on striking the removal, "yes, of course". The unit that builds the division (PR 9351) is reviewed and merged into this branch, so this PR now carries the approved text and its code to main together.

**Ev's question on the constants.** Ev asked how the two merge constants were determined, whether they are proved, and whether they depend on ε. The answer is in the thread: each is a power of two picked inside a bracket, neither is proved, and neither reads ε or should. The constants bullet of the README says so, and one measurement this body first mis-stated is corrected below (the winding test fails at 1.5 allowances, not "up to about 2.5").

**What the README text gained since Ev read it.** Each is today's means of the approved rule, not a second decision:

1. *The division and the re-read.* Main gained a rule while this was built (ONEROUND, PR 9026): a face the tolerance check reads over δ is read again once, with one chord more on each curved edge. On a rim of a run that would put the rim's points between the run's lines, which is the fold this PR removes. So that sentence gains a parenthesis: "(on a rim of a run, the run's turn divided into one step more, for all its faces and rims together)".
2. *A decline in such a run.* The clearance clause ends with one sentence more: in a run that holds a face read again over δ, the bound a declined point must leave its rim piece within is the rim's own count of pieces a turn, one chord finer. Without it a decline could hand back the piece the re-read exists to shorten. The alternative keeps the ordinary bound and lets the face refuse on its second reading: loud, but it refuses a body this reading meshes.
3. *The constants bullet* names the rounding allowance by its present path (`validate::rounding_allowance`; main moved it), and says that no test re-takes the measured window: it was measured with the merge off, and the mesher holds no switch to turn its merge off.

**What the build measured against this document's figures.** The figures below were a probe's. The unit's own, on the tree with main merged: over the test set no outcome changed in 1,074 meshings and triangles grew 0.55% (289,632 to 291,222); the 100 control runs go from 28 meshing to 100; the five cells and the worked case mesh at 108 triangles with two division points declined. Two independent reviews built both trees and found no refusal, panic or invalid mesh on the new one.

**What review changed in the means.** Lines that chain, each within the merge distance of the next, are one line (the code had split them); every rim piece a decline leaves is read with all declines applied; a declined point carries the count it was read at. None changes the approved sentences. PR 9351's description has the detail.

Below is the decision document as Ev read it, so "you" is Ev.

Two decisions on `[mesh.sizing]`, the mesher's rule for how finely a face is divided. Both designers recommend yes to both.

**1. A face's rim and its grid divide the turn about the face's axis once, together, instead of each on its own.** Placed separately, the two can disagree on a thin face by enough to wind a triangle against it, which no added point cures; divided together, that triangle cannot be built.

**2. Strike the lattice-node removal you approved on PR 8761 on 2026-12-14.** With decision 1 in, no measured face needs it.

### The setting

- A face of revolution (a tube, a cone, a sphere) is meshed from two sets of points. On its boundary, each *rim* (a boundary edge that runs round the face's axis, such as the circle at the end of a tube) is drawn as straight *chords* between *chord points*. Inside, the mesher lays a grid of points, the *lattice*, whose lines across the turn are its *columns*.
- Today the chord points and the columns are each placed along the same angle by their own rule, and nothing makes them agree.
- A *fold* is a triangle wound against its face. On a thin tube the two placements disagree by enough to make one, in three ways (the sketch): a column falls inside a chord's span, so its node is past the chord; a rim ends strictly between two columns; a rim ends inside another rim's chord. No added point cures any of the three, and a thin torus less a box refuses to mesh.
- On PR 8761 you approved two rules for this row ("this plan sounds good"). The *removal* takes out a lattice node that a fold joins to two boundary points and meshes the face again. The *chord cut* adds a chord point where a boundary point stands between a chord and its arc. Decision 1 keeps the chord cut and builds on it. Decision 2 reverses the removal.

![The three folds, and one division of the turn](https://raw.githubusercontent.com/evgunter/cad/4fdc14515bf81708c3a495ee615a1b8a94d17226/analysis/tesslane/one-division-diagram/division.png)

*A sketch, not a trace. Panels 1 to 3 are the three ways a triangle folds today; panel 4 is the same face with its rims and lattice on one division.*

### Decision 1: one division

**The sentence added:**

> The rims of a face that lays a lattice, and that lattice, divide the turn about its axis as one: no line of the lattice falls inside a rim chord's span, and no chord point of a rim stands strictly between two neighbouring lines or inside another rim's chord span, where a triangle can be wound against the face.

The rest of the new paragraph is today's means of keeping it: the faces joined through shared rims (a *run*) are divided once, at the finest step any of them asks; each rim takes the division's points on its arc and its own ends; a rim's end is a column on every face of its run; and lines of the division too close to keep apart are one line (the two constants under *What it costs*).

**One sentence more, in the rule beside it.** `[mesh.sizing]` already leaves out a lattice node that would stand within a sixteenth of a grid step of a boundary point, and the boundary point serves in its place (the *boundary clearance*). Dividing the turn once can put a line of the division just beside a rim's end. An edge that leaves the rim at that end then has its chord points beside that line, the clearance leaves the line's nodes out for them, and the rim's own point on the line is left with nothing under it. On a thin tube that is a fold, on a face that meets every clause of the sentence above. The sentence added to the clearance states that hazard and today's means against it:

> Where the node not laid stands on a line that a rim's chord point also stands on, the boundary point that serves stands off that line, and a triangle joining it to a point on that line can be wound against the face. Today's means: where the first attempt, with every division point laid, holds such a triangle, and that rim's end can take the division point's place (the serving point's edge meets that rim without crossing the line, and the piece left stays within the sizing's bound on a rim piece), that division point is not laid; elsewhere the line stands, and a fold there is corrected or refused as any other.

Said plainly: this part is decided by reading a first attempt and its folds, so where it fires the faces of that run are meshed twice. The three folds of decision 1 are prevented by construction; this fourth is found and then removed before any mesh is kept.

*The worked case.* A torus cut by a plane through its axis, the tube a thousandth of the ring's radius, with the cut face's rim ending 0.57° inside a division point (a division step is 45°). Today it meshes, 108 triangles. Under the division alone it refuses: the triangle joining the cut edge's chord point, a lattice node on the next line and the rim's point on the division line is wound against the face. With the sentence above that division point is not laid on either rim of the run, the rim's end serves (a rim piece of 1.013 steps, inside the 9/8 of a step the sizing allows), and it meshes at 108 triangles with no correction. The same holds across a sweep of the end's distance from the division point (54 cells at each of two tube radii) and across four tube radii from 0.0003 to 0.01: every cell meshes with no correction, and the widest rim piece left is 1.076 steps. At a δ fine enough that δ and not the angular cap sets the step, no first attempt folds and the sentence never fires. On the 100 control runs, the test set and the sphere map it fires nowhere, and their bytes are unchanged by it.

**The principle it follows from.** `[one-way]`: one way to do each thing, because "two ways of deciding one fact can decide it differently". Where the turn about an axis is divided is one fact, and the rim's chords and the lattice's columns decide it separately today. Each of the three folds is those two answers disagreeing. `[simple.uniform]` is why it binds every rim and not only thin faces: one rule where telling the cases apart would be a set of special cases.

**Why it is right.** The three folds become impossible to build, where today they are detected afterwards and cannot be cured. The cut torus of the worked case, with its rim ending half a step from a division point in place of 0.57°, refuses today on the first of the three; under the division it meshes. The division depends on nothing but the body and the mesh tolerance δ: not on the order faces are visited (identical bytes with the order reversed), and not on the kernel's tolerance ε. That was checked on four bodies at three ε. Three give identical bytes wherever the boolean builds the body (it refuses the worked case's body at ε 1e-6). On the fourth, a control that refuses today at all three ε, the mesh's bytes differ across ε because the body does: the boolean's six fitted section curves differ at each ε (the body's vertices, surfaces and circular rims are bit-identical), so those edges' chord points move by a few ulps. The division's own points on that body are bit-identical at all three; only the lines a rim's end brings in move, with the body's edge.

**The alternatives.**
- *Leave it.* A cut thin torus refuses to mesh.
- *Keep or widen the removal.* Measured as signed and widened to every lattice node of a fold: it cures none of the three (the third has no lattice node to take out).
- *Divide the rims together, without making a rim's end a column.* 65 of the 100 control runs mesh. With the ends as columns all 100 do.
- *In place of the sentence on the clearance, leave out any division point within a set fraction of a step of a rim's end.* Measured at a sixteenth of a step: the refusals move to a band just past the sixteenth and stay.
- *Leave out the division point wherever the clearance has left a node out on its line, without reading for a fold.* Built and measured: it cures the same cells, but it also fires on 13 of the 100 control runs where nothing folded, and on one of them leaves a rim piece past the sizing's angular cap (1.18 steps where 1.125 is allowed).
- *Apply it only to thin faces.* The fold needs a thin face with the normal leaning along the axis, but deciding that per face is more code than one division, and `[mesh.sizing]` already allows refining "slightly past" a bound.

**What it costs.**
- *More triangles:* 0.56% over the test set (298,272 to 299,956). Small cut bodies that already mesh grow most, because each rim's end is a column on every face of its run: a torus cut twice, one of the controls, goes from 134 to 202 at a coarse δ. In the test set the largest growth on one face is 4,604 to 5,424, and two faces of 2 triangles become 4.
- *Some very short chords and thin triangles* where a rim ends just beside a division point. `[mesh.winding]` already says "a triangle may be thin".
- *Two new constants,* for lines of the division too close to keep apart. Two lines are one line when one is within about a millionth of a division step (2⁻²⁰) of the other, or closer to it than the winding test can resolve (within 2¹⁰ times its rounding allowance, a length; the test was measured to fail at 1.5 allowances apart and to pass at 2). Where one of the two is a rim's end, the line stands at that end, and a rim keeps its own end. Neither constant reads ε. Each value is a power of two picked inside a bracket (a measured lower end, a hand-computed upper end), not derived; the row `the-merge-constants-are-picked-inside-brackets-not-derived` holds what a proof would take.
  - *Why they exist.* A probe found a cell that meshes today and refused under an earlier form of this rule: a rim ending 1.5 rounding allowances from a division point made a triangle too small to read, not reversed. Under the two constants it meshes (120 triangles, 108 today), and so do all 14 cells of the probe that found it.
  - *Why two.* Each covers where the other fails. Where an edge meets a rim's end at a shallow angle, two lines any fixed number of allowances apart can still make a triangle the test cannot read, and the fraction of a step merges them. On a small rim far from the origin the fraction of a step is itself inside the test's rounding, and the allowances merge them.
  - *What is left.* A case needing both at once: an edge meeting a rim's end at under about 1e-8 radians, on a rim small and far enough that a millionth of its step is inside 2¹⁰ allowances. That is the edge of resolution `[mesh.winding]` already names. And where two lines are merged, a rim that keeps its own end has the line inside its end chord by less than the merge, so the sentence above holds to within the merge.

**What it does not claim.**
- A thin torus tube cut on a slant, so that the cut edge moves along the turn between the rim and the first row of the lattice, refuses on all three cells measured today and on two of them under the division. It has its own tracker row.
- The means on the clearance acts only where the rim's end can serve. Three cases keep their line, and a fold there would be corrected or refused as any other: an edge that crosses the division line (28 records on the controls), an edge that meets no rim carrying the point (10), and a rim piece that would pass the sizing's bound (none). None of them folded on anything measured, and the bound has never yet had to forbid. All the records are on thick tubes: the thin body that would test the first two is one the boolean refuses to build. A tracker row holds each with its count.
- Only the turn about the axis is divided together. Along the chart's other axis nothing changes; whether a fold of this kind exists there (the end of a pipe elbow near its axis) was not measured, and is a tracker row. 9 sphere cells near a pole refuse today and still do: their fold is against a chord of a curve that holds neither coordinate fixed, which this sentence does not reach. They already have a tracker row of their own and a test that pins them.

### Decision 2: strike the removal

**The principle.** `[simple]`: a mechanism that no case needs is not kept.

**Why.** Built as signed, the removal meshes 2 of the 8 refusing cells it was written for. Under decision 1 every one of those cells meshes with it off. Where it still fires (30 sphere faces near a pole) the outcome is the same without it, and each of the 30 pays one more correction round for it.

**The alternative** is to keep it beside the division: the same outcome on every cell measured, and that extra round.

After the strike every fold keeps the cure it had before PR 8761: a point added at its centre, and a typed refusal when the rounds run out.

### The chord cut

It stays as you approved it. One thing follows for it from decision 1: a point the cut adds to a rim becomes a column, as the rim's ends are. The two rules are on separate branches and have not been run together; the unit that builds decision 1 pins that with two bodies, and a tracker row holds the build.

### Confidence

The cause, all three shapes: sure (two predicted from one inequality and then measured; the third measured). Decision 1 cures the row: sure on the 100 runs. The sentence on the clearance: sure on the cells swept, and that it fires nowhere else in the lists run; that no other body needs it is not shown. Its cost elsewhere: measured on a probe, and the unit re-measures. Decision 2: sure. Both can be reversed.

### What was done on the answers

Ev answered yes to both. The removal's code was never merged (PR 9308 was closed), the chord cut landed on its own through PR 8761, and the division was built on `tesslane/one-division` (PR 9351) and merged into this branch.

### The diff

`crates/mesh/README.md`, `[mesh.sizing]`:
- the new paragraph (decision 1) and, in the clearance bullet, the sentences on a line that has lost a node;
- the removal's paragraph struck (decision 2; done on main when PR 8761 landed, so it no longer shows in this diff);
- four sentences edited to agree with the new paragraph: the angular cap counts a divided rim and its lattices' columns once, on the run's division; the rim-chord schedule says a divided rim is chorded by the division, at a step no coarser than the schedule's; the clearance's box is read from the division's step on a divided axis; the constants list gains the two merge constants and says the cap applies once to a run's division;
- one line in the clearance's debt paragraph: when that constant moves, the rule for a line that has lost a node is re-measured with it.

Four tracker rows are filed with it: the slanted cut; the three cases where the clearance's means keeps its line; the chart's other axis; and one for the boolean, whose fitted section curves differ across ε on the one body named above. `docs/DESIGN-FORK-LOG.md` gains this fork's row, recommendation half.

With PR 9351 merged in, the diff also holds the code: `crates/mesh/src/division.rs` (new), the chord pass and the tessellator reading it, the tests, the re-pinned goldens, and the second-reviewer experiment's row for the unit.

### Evidence

Every figure here is the implementer's, from a probe branch that never merges (`tesslane/lattice-node-out-probe`); the unit that builds this re-measures, and anything that moves is reported on its PR. The measurements, the corrections made on the way and the unit's row list are in one entry of `work/tesslane/log.md` on this branch, headed "Fork 12". The two designers each wrote a recommendation without seeing the other's and then reconciled over many rounds; this text is the one both signed, and their reports and rounds, labelled A and B, are on the branch `analysis/tesslane/fork12-problem`.

The unit's own measurements, its rulings with the alternative each time, and the review record are in the entry "The one division of the turn is built and reviewed" of the same log.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01BJC3B1cF4p5C8uaoTcK91p
