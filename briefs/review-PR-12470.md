# Review: two flat faces are read over the second one (PR 12470)

You are the only reviewer. Review the frozen head that your dispatch names.
Push only to the branch it gives you, your report and your probes. Comment
nowhere on GitHub.

**Read in full:** `CLAUDE.md`, `docs/prompts/reviewer-style-lane.md`,
`docs/prompts/ci-and-merging.md`, `memories/review-and-dependency-policy.md`;
then the PR's body and comments, `docs/ERROR-DESIGN.md` E3,
`analysis/lengths/plan.md` and the work item it names, on its branch.

**Claims to falsify.** They are the author's and the orchestrator's beliefs.

1. The verdict and the number of `gap` and `distance` don't depend on where
   either face was drawn, or how it was made (turned or extruded, mirrored,
   patterned, moved by a pose).
2. Two faces that lean by a real amount over the second one never read as
   parallel, and two that rest on each other never refuse, from microns to
   kilometres. Main priced this at the faces' reach: find what main refuses
   or answers rightly and this gets wrong, in either direction.
3. The spread is taken over enough points. Look at faces bounded by arcs,
   ellipses and splines that bulge past their corners, by one closed edge,
   and with holes.
4. The number is the height at the area centroid. Check `planar_moment`
   against exact figures: holes, a centroid outside the face, a sliver, a
   nearly full arc, a small arc on a large radius, a face 1 km from its
   sketch's origin. Is the sum for the rest of the curves good enough for
   what E3 allows?
5. "An area that does not read apart from 0" is decided as the other bands
   are, and the fallback (a number known only to lie among the face's
   heights) never claims more than that.
6. At `Interval` every enclosure holds its members, over boxes that tilt one
   face, move it, and resize it. At `Dual` and `Sym` the derivatives are
   those of the mean height, checked by differences.
7. The order is right everywhere: each caller, `gap` and `distance` both,
   asks about the second face's points, and so does the facing of two faces
   at rest. Does any document or demo that held on main stop holding?
8. The new rows can fail, and each restated row in `m10_7_lever.rs` still
   tests what it did. Plant faults.
9. The body, the *Not yet* note and the item claim no more than was measured.

**Use it**: write two or three real models through `pncad`, as the demos do,
with faces that should rest on each other and some that should not, at ε
1e-9, 1e-6 and the least ε. Say what you learned.

**Run** what only a reviewer would: probes, comparisons with the merge base,
planted faults. Not the suites that the gate ran, but look its run up.

**Report**, at most 150 lines: a verdict (APPROVE, APPROVE-WITH-FIXES or
REQUEST-CHANGES), findings as MAJOR, MINOR and NOTE, each with a `file:line`
and a confidence, then `## Style` as the style brief says. Commit it as
`reviews/PR-12470.md` on your branch, and send the orchestrator the verdict,
the MAJORs and MINORs, and the commit.
