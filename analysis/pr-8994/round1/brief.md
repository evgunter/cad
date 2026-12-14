You are a reviewer lane for PR 8994 in evgunter/cad (a Rust B-rep CAD kernel), branch `band/line-contact-site`. Review the FROZEN HEAD `d9d5a7e59fce5128f143e95d8cf7cddd6fe6b991`; check it out by SHA. This is a FULL review: claims to falsify, plus the style questions. Read `docs/prompts/reviewer-style-lane.md` IN FULL first; it binds your report format, including the sure/likely/unsure vocabulary and naming the questions you exercised.

**Read:**
- the PR body: `gh api repos/evgunter/cad/pulls/8994 --jq .body`;
- the diff against its merge base with origin/main;
- the unit `work/band/a-blend-names-a-line-contact-as-its-site.md` and its parent `work/band/a-fillet-leaves-the-kiss-of-two-touching-solids-as-it-is-with-no-refusal.md` ("The rule" is Ev's approved rule);
- `crates/geom-brep/README.md` C8;
- geom-core/src/real.rs's `Bounds` scope rule ("brackets never decide").

**Isolation.** Until your report is delivered, do not read other review lanes' branches, PR comments, `work/band/log.md`, any `docs/*-LOG.md`, or anything under `analysis/`. Disclose any accidental glimpse in your report. Your report and any commits name no model; commit with no Co-Authored-By trailer.

**Context.** The orchestrator ruled one deviation from the rule's letter: a contact lowers to one `Link` per void crescent, with an internal crescent index (the PR body's "Deviation" section). Judge whether the implementation is sound under that ruling. You may also say whether the ruling itself looks wrong.

**Claims to falsify.** Construct counterexamples where you can; a probe you run beats an argument.
1. **Lowering.** A line contact lowers to one `Link` per void crescent, with correct supports, direction and ends (from the contact's end records). No caller can request one side, and every void crescent at the contact fills: the tangent kiss's two crescents, and the rod-on-plate.
2. **Topology.** The carve's topology is valid. The result's solid count comes from the piece sort at finish, not decided by the blend. The contact record is consumed through the lineage, and the result passes the at-rest/finish gates. ΔV matches 2 × `valley_fill(r).area` per unit height for the kissing tubes. The seam-on-line and seam-off-line forms give the same result.
3. **Refusals.** Every contact the unit does not build refuses typed (`ContactUnbuilt`, `NoRoom` past the room, a chamfer at a contact), never silently. Look for a contact geometry that builds a wrong result or slips through as the identity.
4. **Decisions.** No bracket read decides a branch in the new code. The new `BlendDecision::ContactCapRing` is a sound Decide: it is levered and classified correctly, and it escalates rather than guesses in band. The exact reach (`straight_reach` made generic over the site) is sound for contacts and unchanged for edges.
5. **Types.** The typed views (`Link<T, B, S>` with `EdgeSite` / `ContactSite`) make it impossible for a contact link to reach an edge-only stage. No `unreachable!` or equivalent panic path remains that input can reach.
6. **Edges unchanged.** Edge requests behave exactly as before. The public doors are generic over `Into<Meet>`, and existing `&[EdgeKey]` callers, demos included, compile and behave unchanged. Check for any edge-path pin that moved without explanation.

**Mechanics.**
- Work in your own worktree. Use `CARGO_TARGET_DIR=/home/user/$(basename "$PWD")-target` and private scratch at `~/.local/share/cad-work/$(basename "$PWD")/`, never the session scratchpad.
- Wrap cargo in `local-scripts/with-build-slot.sh` (another lane shares this box). Never pipe a slot-wrapped command through head or tail. Never kill processes by pattern.
- Never arm background waiters. A job outliving a 600 s call runs `setsid`-detached with its PID recorded, and is polled in the foreground.
- Do not push to the PR branch. If you write a counterexample test, push it to a branch named `band/line-contact-review-<6 random hex chars>` off the frozen head, and name it in your report.

**Report (≤150 lines):**
- your verdict (APPROVE · APPROVE-WITH-FIXES · NOT-MERGEABLE-AS-IS · REJECT);
- findings ranked MAJOR / MINOR / NOTE, each with its confidence, file:line, a concrete failure scenario, and whether it is DEMONSTRATED (red probe or mutant) or BY-INSPECTION;
- the style questions you exercised;
- the probes and tests you ran;
- what you could not check.