# Check 6 passes no curved face whose side it does not read

Common brief: `briefs/implementer-common.md`. Row: `work/scalar/check-6-passes-an-analytic-curved-face-whose-side-it-does-not-read.md` (P1). Read with it: PR 10817 (a spline face's side is read at a point), PR 10970 (an unread one refuses) and its review, `briefs/reports/review-pr-10970.md`. Size M. Full review.

## The defect

A torus less a half space, its two torus faces' loops wound against their senses, finishes with no finding and measures 10.3009 m³ where the piece is 4.5035. Check 6 leaves a torus face with spiric edges unread, an unread analytic face passes, and the volume is positive, so check 7 has nothing against it.

## First: can a user reach it?

Half an hour. Export the sound piece to STEP, turn the two torus faces' `same_sense` (and, apart, their bounds' orientation) in the text, import it. Does the importer hand out the wrong body with no finding? The same with a cylinder face cut by an ellipse, which check 6 does read, as the control. If yes, the row is P0: tell me at once, and set it.

## Then: read it

The rule is already the design's for the other kinds: a side that is not read refuses, unless the loops encode none (DESIGN `[topology.operators]`, "Which way a loop turns"; `[topology.tiers]`). What is missing is the reading, so that no sound body refuses.

1. **Survey, before anything is built.** Over the fast sets of `topo`, `sweep`, `editor-core` and `step-import`: every analytic curved face that check 6 leaves unread, by kind, by cause (`Unencoded`, the closed form's refusal, the lane's refusal, an escalation, an image that does not flatten) and by count. `ValidationError::CurvedSenseInverted`'s doc lists the cases by reading; say where the count and the list differ. Send me the table.
2. **Read the ones that encode a side.** The torus first. PR 10817's reader asks for the sign of the loops' winding round a chart point that stands clear of every edge; nothing in that is about splines but the way the sheet is evaluated and cut. Is the way to let it take an analytic chart, or does the rotational lane take the torus as it takes a cylinder and a sphere? Say which and why before you build it. One reader for two kinds beats two readers, and a closed form that decides today keeps its answer.
3. **What stays unread refuses, by its cause**, where the loops encode a side; where they encode none (a lune, a rim-only cap, a torus band between two whole loops), it passes and says so in the code, by a match that names each case. A face that another check already refuses keeps that check's finding alone. New recourse wording waits for Ev: use what `SplineSideUnread` says if it is true here.
4. **Check 7's rule for a negative volume** (`plus_v_errors`) is pinned by no row. Once nothing passes check 6 unread, is it still reachable? If not, say so on the row and leave it; do not delete it in this PR.

## Rows

The torus piece with its loops against its senses, at both cuts, refused by name; the sound piece finishes. A body of each kind that the survey finds unread and that now reads. A mutant for each arm of the match.

Before the merge: the fast sets of `topo`, `sweep`, `editor-core` and `step-import` at the final head; and the count of faces that refuse as unread on sound bodies, which has to be none.
