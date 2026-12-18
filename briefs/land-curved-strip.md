# Brief: land the curved strip (a routed piece presented toward its shared edge)

The user ruled on 2026-12-18 that EMBEDCHART takes EMBED's row work/embed/a-curved-pair-parting-within-two-bands-of-a-shared-edge-is-not-read-on-the-strip.md. You may close or edit that row in your PR; cite the ruling in the PR body. Also read our row work/embedchart/exits-behind-the-lens-once-its-pencil-reads-it.md ("Cause A traced 2026-12-18") and PR 9564.

Two Opus designers agree (reconciled by the orchestrator):
- **Grow to the part of the shared edge beside the cell**, meaning the curve over the cell's own columns, on the copy nearest the cell on the chart's cover. There is no new constant, and nothing needs Ev.
- **`present_curved` already grows that rectangle.** Its step 1 is R = the cell's columns × hull(cell, the nearest run over those columns), and it recomputes Local over R (`graph`/`clear`). What's missing is the dispatch: a routed cell's walls come from its Local, which is clear of the arc.
- **Soundness** is by inclusion (certify_pair_in's claim is monotone in point sets; R ⊇ cell), plus present_curved's step 2 vetting every edge and vertex R reaches. Only a Certified grown read is kept.

Designer 1's prototype (MEASUREMENT ONLY, embedchart/design-curved-strip-1 86de55ab5a, on probe 9b395af559) got 10 of the 12 lens refusals to certify: seam 48E/8R → 54E/2R, oblique 52E/4R → 56E/0. It produced no Crosses and ran 14% faster. The 2 left are a different class: mid-lens cells whose peak gap is inside the band.

Branch: embedchart/curved-strip, from origin/main. Measurement goes on embedchart/curved-strip-measure (never merges). Open a PR titled "embedchart: <what it makes true>".

## Steps
1. **Mechanism (designer 1's spelling).** Add `toward: Option<usize>` to `Piece` (the shared edge a presentation is asked to read, though the cell doesn't reach it). Add one `Piece::walls()` returning local.edges ∪ toward, and read it in `chart_walls`, the plane's walls and `present_chart`'s line loop. `Local` keeps its one meaning. In `strip`, for each shared edge that isn't a line, present both routed pieces toward it with Near = {(i, j)}, call certify_pair_in, and keep only Certified. All other Piece literals get `toward: None`. Update the docs of strip, chart_walls and present_curved step 1, and state the soundness argument in strip's doc.
2. **The curved half only.** Leave the plane/line `strip_rect` path as it is. Retiring it in favour of the same toward rule is a follow-up, and only if the wedge-clears rows show no regression; file it as a P3 if you don't do it.
3. **Rows.**
   - A pair-level row in injective: the seam witness 6v3×7v3 is Certified through strip, and red on main.
   - A topo-level row on the node_lens fixture, if it can be built.
   - Crossing negative (3): two cylinder walls (x²+y²=1, x²+z²=1) sharing only the arc y=z, with Y's face carried across y=−z near the node. A pair whose grown R spans y=−z gives strip None, and the walk answers Crosses or refuses.
   - Negative (4): R reaches a wall of its own face that crosses the toward curve inside R, and it must not certify.
   - Run each at both scalars.
4. **Mutants**, each expected red: skip the toward read; run chosen on the cell's sheet, not the cover; R's Local not recomputed when R grew; separator 1 signed over the cell, not R. Also keeping a grown Split/Refuse: report whether it's red.
5. **Measure.**
   - The census door ask-by-ask over the topo lib, and the row's tests (rod, oblique, seam, arc, slanted, seams_off, germarms2), before and after. No Crosses or pinned refusal may move to Embedded.
   - The fat bar and the tour walk through the door, before and after.
6. **Rows to file and close.**
   - File a P2 for the 2 mid-lens asks, "a lens cell whose cross-section is within the band reads no first-order separator on any rectangle", with the cells and values (7v3×8v3 at 22v1, 4v1×10v9 at 25v1).
   - Close or re-scope EMBED's curved-strip row, citing the user's ruling.
   - Update our lens row's cause A, and add a log line.

## Constraints
- injective.rs is shared ground. clearance.rs is EMBEDWALK's: the routed arm's signature should not change, so keep any edit there to comments. PR 9557 (vertex-alone) may merge first; merge origin/main before you push.
- Build one test binary at a time if memory is tight.
- Run: topo lib nextest --profile ci, clippy -D warnings (topo, geom-core, sweep), fmt, work.py lint, certified_endpoint_census, conic_centre_census --check.
- Report to @parent: the choice, measurements, mutants, and gate ok on your head. Don't merge.
