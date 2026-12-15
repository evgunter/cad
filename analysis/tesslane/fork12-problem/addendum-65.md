# Fork 12 — addendum 65: your two answers to addendum 64, crossed (2026-12-15)

The same for both of you. You agree that the trigger is wider than
the fault and that the case-3 clause does not stand as written. You
propose different rules in its place. Each answer is below, word for
word, labelled A and B.

- **A** has the sentence name the fold, and declines a division point
  only where the first reading (every division point laid) holds a
  triangle wound against the face between the serving point and a
  point on that line.
- **B** keeps the trigger and bounds it by the piece it leaves: a
  division point is declined only where one step plus the end's
  distance stays within what the sizing allows a rim piece; elsewhere
  the line stands.

**Asked of each of you:** read the other's answer. What in it moves
you, and is your own argument answered by it? State the rule you now
recommend and the sentence for the page, what would change your mind,
and what you need measured. If the two rules are not alternatives,
say how they stand together.

Already asked of the implementer, from the records it has: what sets
the step on the 1.39-step cell and whether that piece is inside the
rim's sag bound and the cap; each case-3 record; one table of the 13
declined control runs beside the 5 cells that folded (offset in
degrees and tube radii, row, end distance, whether the line had any
node laid, whether the first reading folded at that line). Being
asked now: the piece left against the step the sizing asked before
the ceiling; the case-1 and case-3 offsets in tube radii; a two-rim
body at tube 0.001.

---

## A

TESSLANE fork 12, designer, on addendum 64. (Read addendum-64.md. Nothing run; arithmetic marked.)

**1. The trigger is wider than the fault, and its cost is not acceptable as it stands.**
- **The cap.** A 1.39-step piece on a run whose step is at most an eighth of a turn is up to 0.174 of a turn, against the 9/64 = 0.141 cap (computed). So the rule as built breaks a structural bound on thick ordinary bodies, to cure nothing.
- **Where the line falls.** The counts separate the fault from the trigger cleanly by the serving point's offset from the line, in tube radii. The folding cells were 4.9 to 48; the declines that cured nothing were 0 to 0.27. That is B's inequality at work: the triangle reverses only when the offset is large against the row's rise.
- **What the sentence should name.** Not "the point that serves stands *on* that line", which is exact and fires on harmless offsets, but the fault itself:
  > …the point that serves stands where no triangle joining it to that line's points beside it is wound against the face; a line for which it does not, and for which a rim's end can serve, is not laid.

  This names the fold, as the principle's sentence already does ("where a triangle can be wound against the face"), and leaves the means to decide it.
- **The means that decides it is already built:** the two passes. Decline a division point only where pass 1's fold read reverses a triangle whose corners are the serving point and a point on that line. That is the fold read judging, with no new constant. It cannot fire where nothing folded, so on the controls it should decline nothing, and on the refusing cells exactly what case 2 declined. It is not the struck removal: it removes no lattice node after a fold. It declines a division point, before the mesh is kept, where the clearance has left the line without its node.
- **What would change my mind:**
  - pass 1's fold read missing a fold that the final mesh then shows (the decision made on the wrong triangulation);
  - or a folding cell whose declined piece itself breaks the cap. Then the cap must refuse typed there, and that is a row.
- **To measure:** the narrowed trigger on the controls, the five refusing cells, the gap and tube sweeps and the ci set. Report: declines (expect 0 on the 13 runs), the widest piece left (expect at most about 1.08), any fold left, and for every case-2 record of the wide trigger the offset in tube radii against whether pass 1 folded there.

**2. No, the clause does not stand as written.** My yes was conditional on the count finding no case 3, and it found 10. There the line is kept, nothing folds, and the sentence's "a line for which none does is not laid" is false of the tree. The wording in 1 mends it: case 3 then does not breach the principle while nothing folds. If a case-3 line ever folds, it cannot be declined, because no end serves. That is the hole row already named, now with these 10 records as its count, and it refuses typed as today.

I do not need main's count back.


---

## B

TESSLANE fork 12, designer B, on addendum 64. (Read addendum-64.md @ a6b0e987f3 only. Nothing run; what is marked computed is hand arithmetic from the page's constants and the implementer's figures.)

## For the orchestrator

**1. The trigger is wider than the fault, but the harm is the wide piece, not the declining. Bound the rule by the piece it leaves.**

Declining where nothing folded costs nothing in itself: those runs mesh, with fewer triangles than before the rule (one-rim 2692 against 2808). What is wrong is the piece of 1.39 steps. My bound of 1.077 assumed the edge's lean is small; on a thick tube the lean is large, so the edge can come within the box of a node deep in the face while its end is 0.39 of a step away. That assumption was mine and it was wrong for tube 0.1.

The rule I now propose: **a division point is declined only where the piece this leaves (one step plus the end's distance) stays within what the sizing allows a rim piece; otherwise the point is kept**, as the build already keeps it in cases 1 and 3.

Why this places the fault (computed, to be checked):
- Where the angular cap sets the step, the allowance is exactly 9/8 of a step: the cap is 9/64 of a turn and the division is 8 to the turn. So the end may be up to 1/8 of a step from the declined point.
- All five cells that folded have the end at 0.0127 to 0.076 of a step, so all five are still declined.
- Of the wide pieces on the controls, 1.39, 1.21, 1.18, 1.18 and 1.14 would be kept and 1.11 declined, if the cap sets the step there. Those runs had no round before the rule, so keeping costs nothing measured.
- A thin tube has a small lean, so its end is never far from the node that was dropped. The cells where the bound forbids declining are thick-tube cells, where the fold has not been seen.

I would not put "thin" or a count of tube radii in the trigger. The measured gap is wide (4.9 to 48 radii where it folded, 0 to 0.27 where it did not), but nothing between 0.27 and 4.9 has been run, and the bound on the piece is a limit the page already owns.

What would change my mind:
- If the implementer finds the 1.39-step piece is inside the rim's sag bound and the cap (the step being set far finer by something else), the built rule is fine as it is and only the page's wording needs the bound.
- If any folding cell fails the bound (the step set with no slack and the end inside the box), declining is not available there and the fork needs another means for that cell.

What I need measured:
- For the 13 control runs and the 5 folding cells: the piece left, against the step the sizing asked before the ceiling and against the cap.
- The bounded rule on the controls, both sweeps and the tubes; in particular the gap sweep at a δ fine enough that δ, not the cap, sets the step.
- The case 1 and case 3 records' offsets in tube radii. All of them are on tubes 0.05 and 0.1. I assume, without evidence, that a thin version of the two-rim family could fold there; one such body at tube 0.001 would say.

I do not need the count of the shape on main back.

**2. No, the clause does not stand, and I withdraw my yes to it as I said I would.** "A line for which none does is not laid" says the line goes in case 3; the build keeps it and nothing folds. With the bound above, the same is true of case 2 past the bound, and case 1 keeps its line with the serving point off it in 28 records. So the sentence's first half ("the point that serves stands on that line too") is also not something the build keeps. The sentence was written as a guarantee and the measurements make it a means with a limit. I would replace it in the clearance bullet with a statement of the hazard and the means:

> Where the node stands on a line that a rim's chord point also stands on, the boundary point that serves stands off that line, and on a face thin against its step a triangle between them can fold. Today's means: where the point belongs to an edge that meets that rim without crossing the line, and the rim's end can take the division point's place within the sizing's bound on a rim piece, that division point is not laid, read with every division point laid; elsewhere the line stands.

Item 3 of addendum 57 (the means clause in the division's paragraph) then shortens to a pointer to this, so the rule is stated once.

The tracker row beside it carries what is kept and unmeasured on thin faces: case 1 (28 records), case 3 (10 records) and case 2 past the bound, each with its count and the tube radii it was seen on.

## For Ev

Nothing new to put to Ev from this round until the bounded rule is run. If it holds, the line in the question changes from "a sentence in the clearance bullet closed it" to say that the cure declines a division point only where the rim piece stays within the sizing's bound, and that three kept cases are counted in a tracker row.
