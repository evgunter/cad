# EMBEDCORNER: review of coincident-tie-to-gate (PR 8844), DUAL tier

**What you review:** PR 8844, `embedcorner/coincident-tie-to-gate`, at the **frozen head `313c60c87b`**. Its code head is `01e392a7a`; only tracker rows follow it. Its base is `main`.
- The unit enacts Ev's ruling on PR 8208, DESIGN `[topology.tiers]` item 3: two edges leaving a vertex along one carrier are a coincidence, not a tie.
  - Tier 3 hands such a pair on and keeps no fact of it.
  - The at-rest gate refuses one that no edge–edge record backs (`UnrecordedContact { EdgeEdgeOverlap }`), and reads the wedges of one that a record backs.
- **The rows:**
  - the unit, `work/embedcorner/tier-3-hands-a-coincident-tie-to-the-gate.md`;
  - the rim row it carries, `work/embedcorner/a-rim-shared-along-an-arc-ties-its-ends-at-higher-order-and-the-union-refuses.md`.
  Read both in full, including the unit's 2026-12-04 section (the bar).
- **The implementer brief** is `briefs/coincident-tie-to-gate.md` on `origin/embedcorner/briefs`. Treat it as a hypothesis about the tree: one premise was stale, the shared-bounds exemption of PR 5967, which PR 8721 retired.
- **Two orchestrator rulings during the unit, inside Ev's ruling:**
  - **(a) Straight pairs.** A straight pair is a coincidence only where its sense is decided the same way (`same_way`) *and* pass 5 reads one line overlapping (`census::line_overlap`). Every other straight pair keeps main's silent pass (`Settled::SubBand`). Whether that pass is legal is a separate open row, `work/embedcorner/a-short-arm-straight-pair-passes-tier-3-silently-though-its-sense-is-undecided.md`.
  - **p10.** `review_4831_probes::p10_the_sliver_family`'s A ∖ B is a valid shape that now refuses, until its producer records the contact. Its pin admits that refusal alone.
- **The PR body** carries the verdict table, the mutants, the sweep and the runs. The claims below come from it.

**Discipline:**
- `docs/prompts/reviewer-style-lane.md`, BY PATH. Read it in full; it is the standing second half of this review.
- **Foreground rule, both halves:** never arm waiters or background chains for your own builds or tests. Launch any job over 600 s `setsid`-detached, record its PID, then poll it in the foreground.
- Use a private `CARGO_TARGET_DIR` outside the worktree, and a private scratch directory. The session scratchpad is shared.
- Work only from the PR, the tree and the documents named here. Do not read other review branches for this PR, or any `analysis/` branch.
- Commit under the session's default identity, with no Co-Authored-By trailer and no session URL. No email or personal identifier goes anywhere. Do not name your model.
- **Your slot** is named in your dispatch message. Write the report to `review/coincident-tie-to-gate-<slot>.md` on a branch `embedcorner/review-coincident-tie-to-gate-<slot>`, and name any probe branches with the same slot.
- Push the report and send the orchestrator the commit via send_message. Include your verdict (APPROVE · APPROVE-WITH-FIXES · NOT-MERGEABLE-AS-IS · REJECT) and your MAJOR/MINOR/NOTE counts. End your turn there; do not poll on.
- **Report shape:** MAJOR / MINOR / NOTE findings. Mark each MAJOR DEMONSTRATED (a red probe, a mutant gone red, a red row, a measured wrong value) or BY-INSPECTION. List spec deviations you found, reported or silent.
- **Rubric:** rate each of idiom/structure, test quality (do the tests pin the real contract?) and doc/comment honesty from 1 to 5, with one line of evidence.
- Then the `## Style` section.

## Claims to falsify

Each claim needs a verdict of HOLDS or FALSIFIED, the evidence, and a confidence. Execute where you can: probes, mutants, rows. Reading alone is weaker evidence than a red row.

1. **The verdict table is complete, and every row is right.**
   - No verdict moves that the ruling and the two orchestrator rulings do not move.
   - Re-run the keel rows, the floor keel, the closed rim in a holed face, the rim row, p10 at two of its h, and the two K-probe rows, at default ε and at least one other ε row.
   - For each built → refused row, check that the body really holds an unrecorded coincidence. For each refused → built row, check the finished body: its volume, its records, and the closed form where the PR claims one.
   - Look for a mover outside the table: a test that reaches a tied coincidence and that the PR's probe did not list.
2. **Tier 3 hands on exactly the coincidences.**
   - Find a pair it hands on that is not one carrier: two curves agreeing to second order, a line and a tangent arc, or two arcs of different circles inside the band.
   - Find a one-carrier pair it still refuses `CurveAlike`, or one it passes silently.
   - Check `census::curved_overlap` and `census::line_overlap` as the deciders: what does each read at the band, and on an arm shorter than the band?
3. **The straight-pair rule (a) is as stated.**
   - Lines are handed on only with `same_way` decided *and* the line overlap read.
   - The K-probe extrusion reads two ε-scale corner edges as overlapping by about 1.1ε, and only `same_way` keeps them off the coincidence path. Is that reading sound, or a sign that `line_overlap` over-reads at the band?
   - `Settled::SubBand` is main's pass and nothing more. Check that no pair main refused now reaches it.
4. **The gate's reading is sound.**
   - `census::unbacked` refuses each handed-on pair that no edge–edge record backs.
   - A record naming one edge of the pair does not back it (M7).
   - Shared bounds no longer back a pair (M5, PR 8721).
   - For a backed pair, the confirmation reads the two wedges (PR 8222), the curved ones included (M6).
   - A `⊔`'s gate drops the list because its census reads every overlap. Check that claim against `validate_assembled`.
5. **The bar.** `Bar::of_gate` naming `Tier3Prime` is now true for tied coincidences: a wrong-side tied pair left unrecorded beside a confirmed record refuses. The PR says an *untied*, unrecorded coincidence still finishes unread, and leaves it to `work/heldrecords/the-gate-raises-no-unbacked-meeting-until-the-census-reads-what-doors-build.md`. Check both: build a tied wrong-side pair the new row does not cover, and check that the untied case really is that row's.
6. **The test gaps were gaps.** Ten tests re-finished a split or Boolean side with its records dropped, and now measure the finished body through editor-core `corpus::finished_of`. Check that each change keeps what the test asserted, and does not weaken it to pass.
7. **The mutant table.** Re-run M1, M4, M7, M8 and M9 at least, singly, and confirm each reds the rows named. M10 reds nothing; the lane filed `work/embedcorner/the-tied-straight-pairs-census-line-reading-is-pinned-by-no-row.md`. Can you build the in-band-angle pair that would pin it?
8. **The endpoint census.** geom-core `certified_endpoint_census::every_production_endpoint_read_is_counted_and_dispositioned` passes on the head merged with main. Run it, and check that any read site the PR moves or adds is dispositioned.
