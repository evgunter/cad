# Fix pass: a torus's parallel leg across a square surface (PR 10152)

Read `briefs/_common-1222.md` first (branch `embed/w3-briefs`), then the PR's body and comments, then the review: `analysis/reviewer-compare/embed/PR-10152-R1.md` on the branch `analysis/reviewer-compare/embed-1222`. Read no other file there. Its probes: `embed/leg-by-the-crest-review-2ba703`.

**Your branch is the PR's, `embed/leg-by-the-crest`**, from its tip `eb19f8d2cb` (one commit past the reviewed head: the choice between sphere and cone goes through the choice door). You are its only writer. Merge main first.

**No wrong side was found, and nothing here changes a reading.** This is small, and it is wanted soon: PRs 9992 and 10170 wait for it to land. **PR 10170 is stacked on this branch and has rebuilt `square` for the cone and the sphere**, so touch no structure: no third `Read`, no move of `tube` (those go to its fix pass). Keep each edit where its finding is.

**Take:**
1. **`crates/geom-brep/README.md`**, "Two curves on one surface are a different question", still says that one curve is met with the *plane* of the other. Re-word it, principle first and in the present tense: one curve is met with a surface that holds the other and crosses the carrier all along it; that surface is the other's plane where the plane does so, and else one square to the carrier along it. Keep what the paragraph says of the table, of the band, and of a pair with no such choice. The orchestrator has decided that this lands with the change, so no `[ev]` PR.
2. **Two tracker rows' worth in one, filed under `embed`**: near an equator the parallel leg is refused inside a window that main reads, 28 stations of about 23,300, none in general position. Give the two shapes, the figures of mutant 18, and the cost by the review's table. The mend to look at first: what the plane leaves held in the meeting's reach with a later hand-over, as PR 10170 does for a cone. P2, or argue another band. `square`'s sentence that a plane taking over sooner would leave a share the band can read is true only of a much later one: correct it.
3. **Mutant 10** is not reproduced: `by_equator` by `value_channel` leaves all seven rows green. Say what your mutant was, or add the row that holds the proved choice, or strike the claim.
4. **`NoSquare` at its reader** (`region.rs`, `landings`): the refusal comes also from a loose enclosure of the tube angle. Say so.
5. **A row in the fast set** that goes red when `square` gives the plane back, in `geom-brep`, small: today a change to `on_surface.rs` alone is caught only at night.
6. **The words that still say plane**: `co_surface`'s parameter and doc, `section_of`'s doc, `COMPONENT`'s doc, `landings`. Sweep both files. `AgainstTheTable`'s name, if a better one is a one-line change.
7. The two readers in `landings` that ask the plane's own section are unreachable today: say at the place why, or have them ask the square surface's.

**Checks on your final head**: the `ci` profile of `geom-brep`, `topo` and `sweep`; the unit's seven rows and your new one at the three eps; clippy, fmt, every gate with `GATE_BASE` set to the main that you merged, rustdoc on both crates, `work.py lint`. The author may still send me the slow torus rows; do not run them.

**The PR body is mine.** Tell me what is untrue in it.

**Report** as `LEG BY THE CREST FIXED <head>`: each item, the checks with counts, the body's errors.
