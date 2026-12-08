# Round 7 (fork 11: the rim-chord fold): a measurement against the signed text

You both signed the two additions, and the question is before Ev. The lane's last measurements are below, verbatim. 7d and 7f hold as you computed. **7e does not agree with the first addition as worded.** On the traced thin torus (tube 0.1, box at 0.85, N = 8), taking out only a point that a folded triangle joins to a boundary chord (variant A) leaves four folds, each joining a middle-row node to a rim point and a section-curve point that share no chord; the centre cure's points for those then fold on rim chords and are taken out, and the two alternate until the rounds end: no mesh. Taking out the lane's node of any folded triangle with exactly two boundary corners (variant B) meshes the cell closed and outward in two rounds, and the N = 5 face under both variants in one.

You are each sent this same file and have not seen the other's reading of it. Answer briefly, lead with your answer, and say what you computed and what you read.

1. **What are the four remaining folds?** A middle-row node, a rim point, and a point of the box's section curve, the two boundary points sharing no constraint. Why is that triangle wound against the face: is it the lens of a chord again (which chord?), a different cause, or an artefact of the 12 removals? Say what you can from the geometry (R 1, tube 0.1, box face at x = 0.85, rows at v 135°, 180°, 225°, rim chords of 49.4°).
2. **What is the rule?** Does the first addition stand as signed, with these four folds another defect to cure elsewhere; or is the rule wider than "joins to a boundary chord it stands past" (variant B's "the lane's point of a folded triangle with two boundary corners", or something else), and if wider, what makes it true of the mesh and not only of this cell? What does it then do to a fold beside a sphere's pole whose triangle has two boundary corners, which today takes the centre cure and converges?
3. **The text.** If the sentence changes, write the second bullet's addition as you would now sign it. If it does not, say what is owed instead and where.
4. **Does anything in the second addition (the chord pass) or the refusal change?**

End with the lines of your `## For Ev` that change, if any.

---

# The lane's measurements (7d, 7e, 7f; N = 8 on main 72fd64ee6 unless stated; local debug runs)

7d PREDICTION HOLDS.
- Setup: validate::folded called directly on less_box's torus faces, tubes 0.25, 0.1 and 0.01. Corners: A, B the ends of a top-rim chord (v π/2, u 156° and 204°), C on the bottom rim (v −π/2). Read in both windings, A,B,C and B,A,C.
- C inside the span (u 180°): corner dots (unnormalized normal · outward unit normal) are −0.0703, −0.0703, +0.0703, and the negatives in the other winding. Bound 1.5e-15. FOLDED in both windings.
- C at the chord's end (u 204°): dots 0, 1.65e-16, 1.65e-16 against bound 1.7e-15. A tie, read as FOLDED in both windings.
- The dots are identical at every tube thickness: the normal's y component comes from the horizontal sides only.
- Both faces (sense true) read the same, since the rims are shared.

7f PREDICTION HOLDS.
- Frustum P1 with its large rim split by Body::split_edge at 135°, 180°, 225°.
- At δ 0.0728 and 0.075 it meshes. check_mesh passes, and so do geometry_but_the_volume and geometry_enclosing (against the unsplit body).
- The large rim re-chords per arc into 12 chords: 4×33.75° (0–135°), 4×22.5° (135–225°), 4×33.75° (225–360°).
- The outer cylinder holds the same 13 points on that rim and meshes.
- Small-rim points at 135°, 180°, 225° now stand at chord ends. The others are 5.6° off 33.75° chords: computed 0.9455 < 0.958, not past.

7e: the drop hack meshes both cells, but only if it also drops non-chord folds (local hack in emit/attempt; any other fold keeps the centre cure).
- Variant A (drop only where the two boundary corners are one constrained chord), N = 8, tube 0.1, box 0.85:
  - Round 1 drops all 12 nodes of the rows beside the rims (v 135°, 225°).
  - Four folds remain. Each joins a middle-row node (v 180°) to a rim point and a section-curve point that share no constraint.
  - The centre cure's points for those then fold on rim chords and are dropped. The two alternate until the rounds run out: 20 drop rounds, 88 drops, NO MESH.
- Variant B (drop the node of any folded triangle with exactly two boundary corners), the same cell: meshes closed and outward-wound (check_mesh + differential::assert_outward), δ 1e9 and 1. 14 nodes dropped in 2 rounds (12 beside rim chords, then 2 middle-row nodes), with no centre cure.
- N = 5, tube 0.25, box 0.5, both variants: meshes closed and outward. One round drops 2 nodes (u 180° at v 150° and 210°, behind 4 chord folds).
- No boundary-points-only fold appeared in any cell.
- Not read: the certificate's margin after the drops beyond passing the face's δ verdict at δ 1e9 and 1; other bodies; suite cost.
- The hack took about 25 minutes.

Caveats: local debug runs only; worktree removed.
