# Fork 12 — addendum 66: one text for a yes (2026-12-15)

The same for both of you. Your answers to addendum 65 meet: the two
rules stand together, the fold as the trigger and the bound on the
piece as the condition. Both answers are below, word for word. This is
the one assembled text; say yes, or say what you would change.

**The rule.** A division point is not laid where all of these hold,
read once on the first attempt with every division point laid, and
applied to the whole run:

- (a) the first attempt holds a triangle wound against the face whose
  corners include the boundary point that serves in place of a node
  the clearance left unlaid on that division point's line, and a point
  on that line. Every folded triangle of the first attempt is read,
  before any correction round, not only the first reported.
- (b) that boundary point belongs to an edge that meets a rim carrying
  the division point, without crossing the line.
- (c) the piece left on that rim (one step plus the end's distance)
  stays within the sizing's bound on a rim piece.

Where (a) and (b) hold and (c) does not, the line stands and the fold
is corrected or refused as any other; the tracker row names it.
Elsewhere (an edge that crosses the line; an edge that meets no
carrying rim) the line stands.

**The sentence for the clearance bullet** (B's, which A's last form
matches in substance; "the first attempt" is B's term for A's "the
reading with every division point laid"):

> Where the node stands on a line that a rim's chord point also stands on, the boundary point that serves stands off that line, and a triangle joining it to a point on that line can be wound against the face. Today's means: where the first attempt, with every division point laid, holds such a triangle, and that rim's end can take the division point's place (the serving point's edge meets that rim without crossing the line, and the piece left stays within the sizing's bound on a rim piece), that division point is not laid; elsewhere the line stands, and a fold there is corrected or refused as any other.

**The rest of the page.** The pointer after the principle's sentence
stays. Item 3 of addendum 57 (the means clause in the division's
paragraph) becomes a pointer to the sentence above. The clearance's
debt paragraph keeps its line that this rule is re-measured when the
constant moves.

**The tracker row** carries, each with its count and the tube radii it
was seen on: an edge crossing the line (28 records on the controls),
an edge meeting no carrying rim (10), the trigger met with the bound
forbidding the decline (none measured), and what is unmeasured on thin
faces for each.

**For the question to Ev,** as B puts it: the cure is decided by
reading a first attempt and its folds, so the mesh is laid twice on
the runs where it fires.

**Being built and measured now:** the combined rule on the 5 cells
that folded, the 100 controls (expect no decline on the 13), both
sweeps with a δ fine enough that δ sets the step, the tubes, the test
set, the sphere map, the slanted cells, the last cell and a two-rim
body at tube 0.001; the visiting order reversed; the three-ε byte
check; per decline the piece left against the sizing's step and the
cap; and for every record of the wide trigger whether the first
attempt folded at that line, with the fold's corners.

---

## A

TESSLANE fork 12, designer, on addendum 65. (Read addendum-65.md. Nothing run.)

**B's bound moves me, and it is not an alternative to my trigger: each closes a gap the other leaves.**
- **B's bound answers one of my "would change my mind" cases.** A folding cell whose decline would break the cap was a case I left to "refuse typed, a row". B makes that limit part of the rule instead, from a bound the page already owns. I take it.
- **My trigger answers what B's leaves.** Under B's rule alone, the rule still declines on 7 or so control runs that never folded (those within 9/8 of a step), changing ordinary meshes for no fault. That is a mechanism acting where nothing needs it. B calls it free because the runs mesh with fewer triangles, but it moves canonical bytes on 13 bodies and couples the mesh to the clearance's verdict on every face where a line's node is unlaid. Reading the fold first keeps the rule to the cells that need it.

**So the rule I recommend is both:** decline a division point where (a) the first reading, with every division point laid, winds a triangle between the serving boundary point and a point on that line against the face, (b) the point's edge meets that rim without crossing the line, and (c) one step plus the end's distance stays within the sizing's bound on a rim piece. Where (a) holds and (c) does not, the fold stands and refuses typed, as today, in the tracker row.

**For the page,** in the clearance bullet, B's honest form with my trigger:
> Where the node stands on a line that a rim's chord point also stands on, the boundary point that serves stands off that line, and a triangle between them can be wound against the face. Today's means: where the reading with every division point laid winds such a triangle, the point belongs to an edge that meets that rim without crossing the line, and the rim's end can take the division point's place within the sizing's bound on a rim piece, that division point is not laid; elsewhere the line stands.

Item 3 of addendum 57 becomes a pointer to it, as B says. The tracker row carries case 1 (28), case 3 (10), case 2 past the bound, and folds that meet (a) but not (c), each with its tube radii.

**What would change my mind:**
- pass 1's fold read missing a fold the final mesh shows. Then (a) must read the final mesh, and a second decline becomes possible, which reopens "read once".
- a folding cell that fails (c). Then the cure is not available there, and it is a refusal the row must name before Ev is asked.

**To measure:** the combined rule on the controls, the five folding cells, both sweeps (including B's fine-δ sweep), the tubes and the ci set. Report declines (expect 0 on the 13 runs, 2 on each folding cell), the widest piece (at most 9/8), any fold left, and B's two-rim body at tube 0.001.


---

## B

TESSLANE fork 12, designer B, on addendum 65. (Read addendum-65.md @ 40ba4d6ed9 only. Nothing run.)

## For the orchestrator

**The two rules are not alternatives. I take A's trigger and keep my bound as the condition for declining.** A's rule says when to decline; mine says when declining is allowed. A's own answer needs the second half: A writes that a folding cell whose declined piece breaks the cap "must refuse typed", which is my bound stated as a consequence.

**What moves me in A's answer:**
- The fold read as the trigger is exact to the fault, adds no constant, and by construction declines nothing where nothing folded. Mine still declined the harmless 1.11-step control, moving its bytes and widening a rim piece for no gain.
- It covers both shapes measured: the rim-point shape has the rim's division point as a corner, and the middle-row shape has the first-row node on the line as a corner; each has the serving point as another.
- I had passed over this because it resembles the struck removal. A's distinction holds: it takes no lattice node out after a fold, it declines a division point before any mesh is kept. And unlike the removal it changes outcomes.

**What in my answer A's does not replace:** the bound on the piece. With the fold as trigger, a thick-tube cell that did fold would still be declined into a 1.39-step piece. None is measured, but the rule has to say what happens.

**Where I differ on the page's sentence.** A's wording ("the point that serves stands where no triangle … is wound against the face; a line for which it does not … is not laid") is again a guarantee, and it is false wherever no end can serve or the bound forbids: there the line stands and the fold is corrected or refused. That is the same mistake as the clause both of us just withdrew. I would state the hazard and then the means:

> Where the node stands on a line that a rim's chord point also stands on, the boundary point that serves stands off that line, and a triangle joining it to a point on that line can be wound against the face. Today's means: where the first attempt, with every division point laid, holds such a triangle, and that rim's end can take the division point's place (the serving point's edge meets that rim without crossing the line, and the piece left stays within the sizing's bound on a rim piece), that division point is not laid; elsewhere the line stands, and a fold there is corrected or refused as any other.

Three points on the means, so the build matches the words:
- "Holds such a triangle" reads every folded triangle of the first attempt, before any correction round, not only the first one reported.
- The decision is still read once on the whole division and applied to the whole run; the order-reversed comparison is still owed.
- The trigger now depends on the fold read's allowance. It reads no ε, so the three-ε byte check should still pass; ask that it be rerun.

**What would change my mind:**
- A cell the wide trigger cured that the fold trigger does not (a first-attempt fold caused by the unlaid node whose corners are not the serving point and a point on the line). Then the corner clause is too narrow and I would want the corners before rewording.
- A folding cell where the bound forbids declining. Then that cell refuses typed and is a tracker row, as A says; if it is an ordinary body, the fork needs another means for it.
- The bound never binding on any run measured is not a reason to drop it; it is the guard for the case A names.

**What I need measured** (A's list, plus):
- The combined rule on the 5 folding cells, the 13 control runs, both sweeps, the tubes, the ci set and the pole map: declines (expect none on the 13), the widest piece, any fold or round left.
- For each decline: the piece left against the step the sizing asked before the ceiling and against the cap.
- For every record of the wide trigger: whether the first attempt folded at that line, with the fold's corners. That table shows whether the corner clause misses anything.
- The two-rim body at tube 0.001, since cases 1 and 3 are only seen on thick tubes.

## For Ev

Nothing new until the combined rule is run. One thing to say plainly when it goes to Ev: the cure is decided by reading a first attempt and its folds, so the mesh is laid twice on the runs where it fires.
