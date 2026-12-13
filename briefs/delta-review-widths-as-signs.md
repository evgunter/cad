**Delta review of PR 9120 (`embed/widths-as-signs`).** You reviewed it at `3b6b60477e`. Your report was adjudicated, and a fix pass ran from it: `embed/w3-briefs` `briefs/fix-widths-as-signs.md` at `9895b0701c` (TAKEN items, then NOT TAKEN with reasons). The lane froze at **`25e019de002fa5b5a287a475847ef6bc227a1b74`** (gate ok), which merged main `3373a6ba31`. Your earlier brief's rules hold: work alone, read no other reviewer's branch or report, message no session but the orchestrator, use your own probe branch, never name your model, and add no trailer.

**What to read:**
- the fix brief;
- the PR body as it now stands (`gh api repos/evgunter/cad/pulls/9120 --jq .body`);
- the unit's diff since your head, without main's merges: `git diff 3b6b60477e 25e019de00 -- crates/topo crates/geom-core/tests work/embed work/embedcorner work/green work/germ`, checked against `git diff 3b6b60477e^2 ...` where a hunk came from main. The PR body's "Merges of main" names each merge and its conflicts.

## Claims to falsify

1. **Each TAKEN item is done as briefed**, at the site and in the row named. Any item done differently, or not at all, is a finding. Above all:
   - (a)/(b): the kind table in the body. Does each site fit the kind it is filed under? Is the cap's base lean decided as a distance past the band, by its predicate row, at the site?
   - The per-θ pins of the three acute rows.
   - The off-centre pole cells in the `monotone` row, and the argument in that row's doc.
   - The narrow-face row's table, its pinned cells, and the three poses.
2. **No verdict moves against main.** The body now says nothing newly certifies: on main `312fad6da9` the fillet pair `2v1` × `9v1` is `Embedded` with this head's receipt. Spot-check that pair, the tour (85 bodies, `rocker` the only receipt that moves), and four sweep rows of your choosing. Also check that no body main certifies refuses on the head. The populations were measured on `fd9ebc138a`, before main `3373a6ba31` was merged. Say whether that is enough. The body argues main's later commits touch `injective.rs` only in one `#[expect]` reason.
3. **The mutant table** (700 rows), by its definitions. The body still leaves cells green:
   - `monotone` abs;
   - `present_vertex_corner` mid, zero and lever;
   - the strip end's mid and zero;
   - `ray_inside` abs;
   - **`ray_inside` mid, which the body says "is not covered"**. The fix brief expected the per-θ pins to cover it.

   For `ray:mid` especially, try to build a row that tells the midpoint from the enclosure. The ray is the normals' sum, which cancels under about 1.5e-8 rad. Try spikes between 1e-17 and 1e-8 rad, at ε 1e-9, 1e-6 and 1e-12 and both scalars. A surviving mutant that turns a body that is not valid `Embedded` is a MAJOR. If you can't build a row, say what you tried.
4. **The endpoint census at 362/141.** Run it on the head. Do the removed reads match the body? Does any read the fix pass added compare an enclosure's ends without asking whether it certifies?
5. **Docs say what the code does.** Check:
   - the four funnel docs both of you flagged (`PIECES`, `SELF_INTERSECTION_COLUMN`, `_CORNER_DEPARTS`, `_MONOTONE`);
   - `docs/predicate-dimension-audit.md`'s rows;
   - each re-stated row's doc;
   - the spike rows' sentence on `in_quadrant` and the 1.5e-8 cancellation.
6. **The filings** (body, "Filed"). For each:
   - does it say what was measured and no more;
   - is its band right;
   - is it in the program it belongs to?

   `work/green/main-red-a-twisted-lofts-fourth-seam-reads-a-different-receipt-at-each-scalar.md` says the loft is red on main. Check it on main `3373a6ba31`.
7. **NOT TAKEN**: is each reason in the fix brief still true on the head?

## Style

Run the style lane (`docs/prompts/reviewer-style-lane.md`) on the delta only: every changed hunk since your head, in full.

## Report

At most 120 lines, by `send_message` to `session_018u3gVFQSECnnYvnvggrF2a`, then end your turn. It carries:
- a verdict on the same ladder (APPROVE · APPROVE-WITH-FIXES · NOT-MERGEABLE-AS-IS · REJECT);
- findings by claim, each MAJOR marked DEMONSTRATED or BY-INSPECTION, with its defect class;
- `## Style`;
- what you executed as against what you only read, and the wall-clock time the review took.

Probes go to your probe branch. Build in `/home/user/review-target`, one build at a time, at `CARGO_BUILD_JOBS=3`. Launch anything that outlives 600 s `setsid`-detached and poll it in the foreground.
