# EMBEDCORNER: review of strip-middle (PR 9056), single FULL

**What you review:** PR 9056, `embedcorner/strip-middle`, at the **frozen head named in your dispatch message**. Its base is `main`.
- The unit rebuilds a planar presentation of a strip's middle, in `present_plane`'s `[e1, e2]` arm (two line edges with no common end) in `crates/topo/src/injective.rs`. It retires `a_strip_middle_is_not_read`.
- **History.** An earlier strip arm (PR 7334, on `embed/strip`) was built, measured at zero, and removed. Its review found a `Vacuous` hole: a cell may not answer `Vacuous` before the face's convexity is decided (`a_face_laid_over_a_slots_far_side_is_not_certified`). Read the closed row `work/embed/a-plane-cell-holding-both-sides-of-a-thin-face-is-read-only-below-its-width.md`.
- **The row** is `work/embedcorner/a-strip-middle-is-read-by-no-presentation-so-two-thin-faces-along-one-edge-spend-the-pair-budget.md`.
- **The implementer brief** is `briefs/strip-middle.md` on `origin/embedcorner/briefs`. Treat it as a hypothesis about the tree.
- **The PR body** gives the soundness argument, the before/after table, the mutants and the sweep. The claims below come from it.
- **One verdict moved outside the brief's witness families**, and the orchestrator ruled it right. It was then re-pinned: sweep `self_intersection_proves_injectivity::the_bracket_a_hair_short_of_its_bands_crossing_is_embedded_as_built_and_placed`, mirrored pose, which went from `Refused Budget(Pairs)` to Embedded. Claim 4 asks you to check that ruling.

**Discipline:**
- `docs/prompts/reviewer-style-lane.md`, BY PATH. Read it in full; it is the standing second half of this review.
- **Foreground rule, both halves:** never arm waiters or background chains for your own builds or tests. Launch any job over 600 s `setsid`-detached, record its PID, then poll it in the foreground.
- Use a private `CARGO_TARGET_DIR` outside the worktree, and a private scratch directory. The session scratchpad is shared.
- Commit under the session's default identity, with no Co-Authored-By trailer and no session URL. No email or personal identifier goes anywhere. Do not name your model.
- Write the report to `review/strip-middle.md` on a branch `embedcorner/review-strip-middle`. Push it and send the orchestrator the commit via send_message, with your verdict (APPROVE · APPROVE-WITH-FIXES · NOT-MERGEABLE-AS-IS · REJECT) and your MAJOR/MINOR/NOTE counts. End your turn there; do not poll on.

**Tier: single FULL review.** It rebuilds an arm whose first version had a soundness hole. A wrong strip presentation certifies a crossing body.

## Claims to falsify

Each claim needs a verdict of HOLDS or FALSIFIED, the evidence, and a confidence. Execute where you can: probes, mutants, rows. Reading alone is weaker evidence than a red row.

1. **The strip presentation is sound.** The cell clipped between the two lines holds the face's whole part there.
   - Its argument: the cell holds no vertex, so each chord crosses the ball whole; the base stands on the cap's face side; the cap stands above the base. So the face's part lies in `[x] × [0, min(h, y)]`.
   - Check each step against the code: "no vertex" (how is it decided?), the frame on the shared edge or on `e1`, and the cap's height in that frame.
   - Find a face whose part in such a cell is not between the two lines. Candidates: a hole or a third edge in the cell (an inner loop, a slot, a notch); lines that cross outside the cell; a cap that turns over in the reach; a chart that is turned or mirrored; a face whose orientation flips which side is "the face side".
   - Off-face points of the rectangle are claimed to be signed by every separator over the whole rectangle. Check that this holds where the partner face is another strip.
2. **No reading answers `Vacuous` before deciding convexity.** The lean and the rise are decided at `SELF_INTERSECTION_CORNER` before any `Vacuous`.
   - Read every `Vacuous` return in `present_plane` and its helpers on the head, not only those in the PR's sweep table.
   - Re-run the earlier hole's probes and the two "Vacuous before the cap" mutant rows.
   - The sweep's blind spot is `present_chart`'s `vacuous` and the curved readings. Look at whether they share the shape.
3. **The lean and the rise are certified at the band.**
   - Is each decided with directed rounding or an interval, over the whole reach, not at a sample?
   - What does an in-band lean or rise answer? It should refuse, not pass.
   - `capped` now returns the cap's height and each caller decides what it bounds. Check that the strip's end (`corner`) still bounds what it bounded on main.
4. **No verdict moves outside the witnesses' families, except the bracket.**
   - Check the before/after table against a run of your own where you can: at least the 9-face corner ask and one `print_rk_probe` row.
   - The bracket's mirrored pose: is Embedded right? Check its geometry (are the strips really about 0.002 wide and embedded?), and that the re-pin matches the other poses rather than weakening the row.
   - The two tilted-plane `print_rk_probe` asks moved from `1v1/5v1` to `1v1/2v1` and are untraced. Is that move one the arm explains?
5. **Both edges shared is `Local`, and that is complete.** Is there a strip with both long sides shared, with one partner or two, that the new arm should read and does not? Or one it reads wrongly? The filed row `a-strip-sharing-both-long-sides-with-one-partner-is-read-by-no-presentation` names one remainder.
6. **The tests can fail.**
   - The middle fuzz `a_presented_strip_middle_holds_the_faces_part_at_random`: does its sampling reach the failure modes in claim 1? Does it log its seed and take an override (`docs/prompts/implementer-discipline.md` §8)?
   - The body pin `no_body_of_the_corner_spends_the_pair_budget_just_under_its_offer`: red with the arm off. Would it go red if the arm presented wrongly but finished?
   - Re-run at least the arm-off and lean-dropped mutants, singly.
7. **The endpoint census.** `injective.rs` is pinned at 368/143. Main is at 366/141 against 364/141, from PR 8898's `corner_cut` `within` closure. Check that the PR's two new reads are dispositioned at their sites, and that 8898's two belong to the `corner_cut` class as claimed. Run geom-core's `certified_endpoint_census` on the head merged with main.
