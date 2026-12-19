# EMBEDCORNER: review of thin-face-cap (PR 9513), first review of a sequential DUAL unit (letter M)

**What you review:** PR 9513, `embedcorner/thin-face-cap`, head `ce13e117f9` (base main; the unit froze at `086cd13d24`, and the two commits since are merges of main only).
Row: `work/embedcorner/a-strip-middle-is-read-by-no-presentation-so-two-thin-faces-along-one-edge-spend-the-pair-budget.md`.
Implementer brief: `briefs/thin-face-cap.md`. Common terms: `briefs/review-duet-common.md`.
History: read `briefs/review-strip-middle.md` (the earlier strip arm's review) and
the closed row `work/embed/a-plane-cell-holding-both-sides-of-a-thin-face-is-read-only-below-its-width.md`
— a `Vacuous` answered before convexity was decided was a soundness hole once.

The unit adds a `whole` reading to `present_plane` (4+-edge arm, and the 3-edge
fallback): a one-loop face of ≥3 line edges all in the cell, thin within 2× band
across some edge, convex by sign (`leans_in`), read in a corner frame as the
rectangle `[0, min(far, cell hi)]`, `Vacuous` where the cell's hi ≤ 0.

## Claims to falsify

1. **The rectangle holds the face's whole part of the cell.** Convexity by sign
   ⇒ the face is the hull of its vertices ⇒ it lies in x ≥ 0, y ≥ 0 of the frame
   and under `far`. Check: is "every vertex on every edge's face side" decided
   with certified rounding over the true vertices (not samples), and does a
   Zero/in-band lean refuse rather than pass? Does "one loop" really exclude
   inner loops (a ring that lies inside the hull)? Does the frame corner choice
   keep every shared edge as e1/e2 in turned, mirrored and non-dyadic poses?
   Find a face whose part is not in the rectangle.
2. **No `Vacuous` before convexity is decided.** Read every new `Vacuous`
   return. A cell with hi ≤ 0 on x or y: is that "outside the face" only given
   convexity and the frame? Re-run the old hole's row
   (`a_face_laid_over_a_slots_far_side_is_not_certified`) on the head.
3. **The zero is right.** Side/Corner/Point zeros on what the pair shares, and
   `on_edges = false` where a side runs past its edge's end. Could a separator
   sign a point of the rectangle that is not on the face as if it were (the
   off-face part of the rectangle signed by every separator)?
4. **Thinness at 2× band is liveness only, and the 2 is honest.** The PR says the
   factor is measured, not derived, and a first version over-read and moved two
   pinned rows. Is any soundness argument secretly relying on thinness? Is a
   measured constant guarded (a row that reds when it stops being true) or
   scheduled per style Q6? Is mutant 8 (thin at the band itself) hosted-only red
   reproducible?
5. **No verdict moves outside the witness family.** The PR reports the a_pierce
   witness of the whole-face row refuses again — check what that means and
   whether anything moved from a pinned refusal or Crosses to Embedded. Check
   the body rows at the three eps; the on-edge verdicts move with eps — is that
   pinned as "one of three outcomes" a test that can still go red?
6. **Siblings.** The arm adds a `present_plane` arm; PR 9515 (sectors) and
   9520 (lens) also change plane presentations. Any interaction on one cell?
