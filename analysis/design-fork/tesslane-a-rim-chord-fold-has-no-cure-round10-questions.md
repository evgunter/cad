# Round 10 (fork 11: the rim-chord fold): the lane's run over the faces that fold today, and the foot

Both round 9 replies are in; the other designer's is below, whole, after the lane's 7h. Settled by round 9, on my reading: the second bullet's text is P (both, on the merits); the refusal owed now goes where the fill is decided (`region.rs`, the home both lanes classify in), cannot refuse a right mesh, and does not wait on Ev, so I am dispatching it; the first bullet's sentence must not fix how many cuts a round makes (both object to it as signed). Say so if any of that is wrong.

The lane's 7h, below, bears on two things you both signed. Judge on the merits; mark MOVED, HOLD or MEET.

1. **Whose point is taken out.** 7h: taking out only the face's own lattice nodes changes no outcome anywhere it was run; taking out any lane-placed point, the centre cure's and the δ correction's included, changes 21 of 48 pole cells and reds a ci row, because those points come back and the two cycle. Text P says "a point the lane placed" and "for good". What does the sentence say now? If only lattice nodes are taken out, what happens to a fold whose lane corner is a correction's or a cure's point (rounds 1 to 5 discussed a correction's midpoint in a lens)?
2. **A fold of boundary points alone.** You both signed that it "refuses typed, under its own variant", at once, and that the centre cure is kept only for folds with at most one boundary corner. 7h: on the 12 face meshings that take fold rounds today, 70 of 102 folds are of boundary points alone, 6 of the 12 faces have them, and the centre cure mends them; the 1e-7 pole cells have 2 to 3 each. Refusing them at once refuses faces that mesh today. What is the rule now: which boundary-only folds refuse and which keep the centre cure, and what tells them apart in a way the code can decide and the README can state with its reason? (The thin tube whose rims face each other was the case the refusal was written for; no such fold appeared in any thin-torus cell measured.)
3. **The pole** (parked in round 9): under the lattice-nodes spelling nothing regresses. Is anything left of that question?
4. **The foot.** One reply found that the signed sentence does not say what the foot is, and that read as the perpendicular foot on the straight chord the test fires across the face (the rim point opposite a chord on a plain cylinder at an odd count; rim points beyond a hole against the hole's far chords). Its repair: the foot is the point of the chord's own curve nearest the boundary point, strictly inside the chord's span. Check it. Then sign or amend this first addition: "On a plane, cylinder or cone face no boundary point stands past a chord of the same face. Where one does (the triangle of the chord and the point is wound against the face, by the one fold read, and the point of the chord's curve nearest it, its foot, is strictly inside the chord's span), the chord takes a point at such a foot, until none stands past. Such a face unrolls flat, so a point past a chord there lies outside what the face's chords bound, though the face holds it: the chorded boundary crosses itself, or its loops no longer nest as the face's do, and no triangulation of that boundary is the face's. Every face is read against the same chords and the cuts of a round are applied together, so no order of edges is read."
5. **The refusal owed now**, for the unit's brief: one form is "each ring's points lie inside its outer loop's chorded polygon and the loops do not cross"; the other is "after the fill, every boundary side crossed an odd number of times has a kept triangle on its face's side and none on the other", which also catches a hole inside another hole's chords and needs the loop's direction where the fill runs. I will hand the unit the problem and both forms as notes, the choice being its to make and show. Object if one of them is wrong.

End with your `## For Ev` rewritten whole as it now stands (the last whole one predates rounds 7 to 9; Ev may read only this), then a short `## For the orchestrator`.

---

# The lane's measurement 7h (N = 8, main 1b411d1d3, debug, a scratch hack)

CHANGED OUTCOMES FIRST. Two spellings were run.
- B′ (drop only the face's own LATTICE nodes; never a point the centre cure or the δ correction added; any other fold keeps the centre cure): NO CHANGED OUTCOME.
  - Pole-circle map: all 48 meshed cells the same as main (39 meshes, 9 FoldedTriangle at 1e-7, δ 5e-2/2e-2/5e-3). The drop ran in 21 of the cells that mesh in both.
  - mesh ci set: 495/495 pass, as on main.
- B (drop the node of ANY folded triangle with two boundary corners, including cure and correction points): 21 of 48 map cells change, plus one ci row.
  - 1e-3, δ 0.2 and 0.1, all 3 ops: meshes → CertificateExceeded (bound 0.288, 0.188), after 7 drop rounds and 14 nodes.
  - 1e-7, δ 0.2, 0.1, 2e-4: meshes → FoldedTriangle (64 drop rounds, then the fold budget).
  - 1e-7, δ 5e-2 and 2e-2: FoldedTriangle → CertificateExceeded.
  - ci: reach_probes::a_quarter_turn_needle_funnel_keeps_its_ungraded_lattice goes red ("meshes, got FoldedTriangle{6v3}"; 32 drops, 32 fold rounds).
  - Cause in each: B drops the cure's or the correction's own points, which come back, a drop-and-cure cycle. So the rule has to name lattice nodes.
- My 7e hack was B. On the two thin-torus cells, the dropped nodes were lattice nodes (round 1 is before any cure), so 7e's result holds under B′. That is read from the order of rounds, not re-run.

THE 12 FOLD-ROUND FACE MESHINGS ON MAIN (ci set)
- Which: the sphere faces of a_first_guess_four_times_coarse..., a_pole_triangle_through_the_axis..., an_over_delta_first_guess..., route_rows::a_body_that_meshes..., and the funnel's cone.
- Their folds, all attempts, by lattice-or-added corners: 70 boundary-points-alone, 8 with one, 20 with two, 4 with three.
- The 8 with exactly two boundary corners are all on cure-added points. B′ drops none, and every face meshes as on main.
- 6 of the 12 have boundary-only folds, which the centre cure clears (main and B′ alike).

ON THE MAP UNDER B′
- The faces folding at 1e-3 fold on one-lattice-corner triangles. They drop nodes and mesh, passing the cell's geometry check.
- The 1e-7 faces also have boundary-only folds (2–3 per face), keep the centre cure, and end as on main.

NOT RUN: the slow set, sweep's other modules, a release build. Worktree removed.

---

# The other designer's round 9 reply

