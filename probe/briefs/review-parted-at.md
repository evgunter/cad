# Review: parted-at (PR 9198)

This is a single FULL review: claims to falsify, plus the style lane. **First read `docs/prompts/reviewer-style-lane.md` in full.**

**The unit.** It closes `work/boxfinish/a-parted-leaf-says-what-parted.md`; the row is the spec. Read it, then ERROR-DESIGN's E6 line (`docs/ERROR-DESIGN.md`), then the PR body (`gh api repos/evgunter/cad/pulls/9198 --jq .body`).
- **The change.**
  - `RefusalReason::Parted { node, step }` becomes `Parted { node, at: PartedAt }`.
  - `PartedAt` is `Choices(Parting) | Checks(Parting)`: the comparison's own parting (`Comparison::parted()` in vdiff), tagged with the walk it parted on, and counted along that walk.
  - `step` and `Comparison.length` are gone.
  - The construction site in `drive::difference` stops loud (`unreachable!`) where a parted node has no records or no parting. The old `turn_at` fallbacks are gone, and `turns_at` replaces `Reading`.
  - Rendering, the viewer's floor sentence and pncad re-exports move with it, and goldens are respelled.
- **A disclosed deviation.** `compare` now parts the CHECKS where both walks agree and the records differ (a check answered with one sign, before a choice in one run and after it in the other). It lands at the count of checks the two runs share before the records differ, by A1's rule.

**Head:** `8b07b4645fd` on `boxfinish/parted-at`. Review it against its merge base with `origin/main`. Turn-engine (PR 9101) landed `compare`'s current guard on main shortly before; this diff edits the same function.

## Claims to falsify

1. **`at` is the comparison's own parting and nothing computed a second way.**
   - No site re-derives which walk parted, or the step, from the records.
   - The step a `Choices` parting carries equals the branch step the resolver reads, on every drive, not only the B1 row's. Try a drive where the two runs share a prefix of marks with different checks interleaved.
2. **The loud stop is unreachable from any public entry.**
   - Find a document, a drive or a protocol path that reaches `drive::difference` with a parted node holding no records or no parting.
   - The lane's list of routes is the failure arm, a poisoned node's failed ancestor, and `does_not_build`. Check each, and look for one it does not list: a cancelled or budget-stopped drive, a node the store served, or a resumed drive.
   - `unreachable!` in non-test code is a loud stop the row asked for. Say whether a type could carry it instead (e.g. `difference` takes something that has a parting by construction).
3. **The deviation is right, and nothing else in `compare` moved.**
   - The new checks-parting case: is the count the right one? Does it change what the resolver reads, which node the drive names as turned, or the bisection order, on any drive?
   - Compare `compare`'s behaviour on base and head over the drive rows and the tilted-cut drive. Any record pair whose verdict (same / parted / where) changed, other than the disclosed case, is a finding.
4. **The rendered text and the viewer sentence say what parted, truly.** `parted <node> <choices|checks> <mark:<query>|step|ended> step=<n>`. Check that each arm can be produced, that `ended` means one walk ran out, and that the viewer's words ("takes another path here" / "checks other things here") match the arm.
5. **Goldens moved for the stated reason only.** For each respelled expectation (`a_parted_record_is_parted_at_its_node_and_step_and_never_a_flip`, `a_parted_step_counts_along_its_walk`, range.rs's undecided row, the viewer's Reason row), say whether the new value is right, not just consistent.
6. **New rows can fail.** `a_parted_step_counts_along_its_walk` (the lane says it reds with the step counted along the whole record), `a_check_that_moved_against_the_choices_parts_the_checks`, `a_parting_with_no_walk_to_name_stops_loud`. Mutate (count along the whole record; swap the Choices/Checks tag; drop the new compare case) and say which rows red.
7. **Python and the public API.** pncad-py's tag stays `parted` and its getters match `Parted { .. }`. Check that the census or the stubs expose `at`, or that its absence is a scheduled gap, and that pncad's re-exports are complete.
8. **Hosted run** 49156633737 at the step level. No slow-set or demos job was selected: say whether the diff justifies that.

## Rules

- **Verdict** on the ladder: APPROVE · APPROVE-WITH-FIXES · NOT-MERGEABLE-AS-IS · REJECT.
- **Findings** are MAJOR / MINOR / NOTE, each DEMONSTRATED or BY-INSPECTION, plus a `## Style` section with sure / likely / unsure.
- **Rubric:** rate 1–5, with one line each, for idiom/structure, test quality and doc/comment honesty.
- **Length:** ≤150 lines.
- **Rows:** a row worth keeping is pushed to `boxfinish/review-parted-at`, with a doc line saying what it pins and which mutant reds it.
- **Working space:** a private `CARGO_TARGET_DIR` outside the checkout, and a private scratch directory; never the session scratchpad.
- **Long jobs:** launch any job that outlives a 600 s foreground call `setsid`-detached, then poll it in the foreground. Never end a turn with a build, a test or a wait still running.
- **Reporting:** send one line with your time estimate within ten minutes, then ONE report. Both go through the `send_message` tool of the claude-code-remote MCP server, to session_id `session_013QoYWYDafoXFXBkoDoWM5w`. Load the tool with ToolSearch if it is not listed.
- **GitHub** is `gh api` REST only, for reading.
- **Commits:** no Co-Authored-By trailer, no model names, no email addresses or personal identifiers anywhere.
