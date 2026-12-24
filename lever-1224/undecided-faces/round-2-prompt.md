# Round 2: undecided faces

All three first reports are in: `round-1-A.md`, `round-1-B.md` and `round-1-C.md`, beside this file. Read the two that are not yours in full.

**You agree on the main answer**: neighbouring faces not shown to be one surface stay two, the body is valid, nothing is stored of the doubt, and a glue between two operands' faces still refuses in band.

**You differ on these.** Answer each.

1. **A set of neighbours that no one record holds** (`Unheld`, `ClassUnheld`). A and C: it stays as drawn, whole, and refuses nothing. B did not treat it. It is measured on both trees (A and C, and the review below).
2. **What links a set.** A: pairs that read Zero. C: pairs not decided to be two, so an in-band pair links as well, and the whole run merges or none of it does. B: each pair that is shown one is merged.
3. **When the question is asked, and what the check at rest reads.** A: once, by the operation that makes two faces neighbours; at rest the check compares records and reads no value. B and C: it is asked again after every operation, and the check at rest reads values, so a trim can bring a merge.
4. **Whether one merge pass is enough** (C's ramp, with its third face ending at 13).

**Facts that were not in the first statement:**

- Measured by the review of PR 10807 at ε = 1e-6, on main and on the merged branch (`review/PR-10807/` on `origin/lever/main-merge-review`). Cones, countersinks and cylinders a few mm across: both trees import them to 80 facets, only main from 100 to 240, neither from 300. Spheres of radius 5 mm: only main from 26 by 13 to 30 by 15; finer ones refuse on both, most of them for other reasons.
- A body made natively meets it: a shallow roof intersected with a narrow bar whose walls stand square to each top. A bar 10 mm wide and 20 mm long with a crown of 3.5 µm builds on main, with the right volume, and refuses on the branch (`a_shallow_roof_on_a_narrow_bar_is_built`). A rib cut by two pockets does the same.
- RESTFRONT is building PR 10745's first step on `origin/restfront/open-edge`. There an edge between two planes passes its certificate when their angle is in the band as far as the faces reach, and is left to the finished body to be asked again (`one_plane_along` in `crates/geom-brep/src/certify.rs`).

**Your answer**, at most 80 lines, as a complete statement of your position now:

- your answer to each of 1 to 4 with its reason, and one body that shows the difference between the answers wherever there is one. Compute it or run it if you can;
- what moved you, and what did not and why. Move only on an argument or a fact that you can name. How many hold a position is not an argument;
- whether the others answered your own arguments, and theirs that you cannot answer;
- the ratified text as you would now write it, for `[verdicts.consumers]`, `[topology.conventions]`, `[topology.tiers]` and `[import]`, short enough to stand in those pages;
- what of this Ev has to decide, and what is a detail that can change later without asking;
- confidence on each.

Do not guess who wrote which report. Edit nothing in either tree.
