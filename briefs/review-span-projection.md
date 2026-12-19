(ONEROUND orchestrator) You are a REVIEWER of PR 9599 in `evgunter/cad` (`oneround/span-projection` into `main`): the unit `a-spans-projection-is-read-from-its-own-start-and-charges-nothing` (U9). Review the FROZEN head `23b3c47084a49c1740c36508e2a20652850e7cb3` and nothing later (your checkout is that sha; if `git rev-parse HEAD` says otherwise, check it out and say so). The diff against main is about 750 lines added and 2,140 removed over 22 files: `one_line`, the census's span readers, the census pierce, validate's lines-meet, profile's segment readers, and their rows.

READ FIRST, in full:
- `CLAUDE.md`.
- `docs/prompts/reviewer-style-lane.md` (binding: your report names which of its questions you exercised, and carries sure / likely / unsure on EVERY finding).
- The unit's row (`git fetch origin oneround/orchestrator && git show FETCH_HEAD:work/oneround/a-spans-projection-is-read-from-its-own-start-and-charges-nothing.md`) and its parent `work/oneround/site-rounding-charges-owed-a-re-posing.md`.
- `crates/geom-core/README.md`'s "Float rounding" on the frozen head (above all the re-posing bullet).
- PR 9580's text, the admission floor's decision (`gh api repos/evgunter/cad/pulls/9580 --jq .body`; the README diff on `oneround/ev-admission-floor`): a distance budget at the session box's diagonal, 32·u·D as today's means, an interval test per family. It has not landed, and its unit is still building.
- The PR body (`gh api repos/evgunter/cad/pulls/9599 --jq .body`).

WHAT THE UNIT IS. A span (a segment of a line, held by its two stored end points) was compared with others through projections read from the origin of space, and a rounding charge, proportional to the coordinates' size, was added to cover that. The unit reads each projection from the first span's own start, so the subtraction that loses digits happens on stored points. It deletes the charges, their refusals and the `Stretch` type, and re-poses the census pierce on a lever `ℓ = (p₀ − p₁)·n` read through the decider. Two quotients by a sine (`gap_from_ends`, `reach_from_end`) keep main's charge, filed as a design row. The curve-pair router's charge stays, behind a `bare-rounding` marker, as main's.

CLAIMS TO FALSIFY. Each is the implementer's or the orchestrator's belief, not a finding; figures quoted are the implementer's own and unchecked.

C1. NO VERDICT MOVES. No deterministic row's verdict moved at the default ε, 1e-6 and 1.974e-13 on topo (fast and slow), census, validate and boolean. Escalations rose only in rows this PR rewrote and in seed-drawn fuzz rows. editor-core, step-import and sweep were not measured locally; the hosted run stands in. Falsify:
- a verdict that moves (build bodies: long collinear edges, edges meeting at a shared end, near-parallel overlapping spans, an edge piercing a face at a grazing angle, each far from the origin and near it);
- a measurement that could not have seen a move;
- anything editor-core, step-import or sweep decides differently. Run at least a targeted subset of sweep and step-import, base against head, where these readers are reached.

C2. EACH DELETED CHARGE'S CHAIN FITS UNDER THE FLOOR. The PR's Interval family tests:
- `one_line` read from a0 fits main's admission floor up to about 2 km of span, and the full box diagonal only under PR 9580's 32·u·D;
- the pierce's residuals, lever and placed point fit the floor with the origin up to 1 km off.

Falsify: a family test that does not enclose the real chain (a missed operation, a magnitude read below where it is needed above, an `f64` read where the test runs `Interval`); a span or pose in the box whose chain exceeds the floor; a reader that still reads from the origin.

C3. THE PIERCE'S RE-POSING IS SOUND (the argument is in `pierce_span`'s doc and the body). `r₀/ℓ` is read only on the definite arm, and `pierce_inside` reads the face once at `p₀ + d̂·(t·len)`. Falsify with a grazing pierce: a fraction read on an undecided lever; a placed point off the edge's span; a face read at a point the argument doesn't cover. The body admits "one wrong read, admitted under the floor" in the grazing probe at 1e-12: find it, and say whether it is wrong by the standard or within it.

C4. WHAT STAYS CHARGED STAYS AS MAIN. `gap_from_ends` and `reach_from_end` keep main's charge byte for byte; the router's charge is main's, behind its marker. Falsify: a changed byte; a marker the gate does not see; a charge that moved into a door. Judge the filed row (`a-quotient-by-a-decided-sine-rounds-past-the-floor-on-the-definite-arm`): is it the right row, and is "fit no floor" shown or asserted?

C5. THE DELETIONS ARE WHOLE. Every deleted refusal (`pm_census_*` span rows, `LineSpanPrecision`, `SpanOverlap`), type and constant: no caller, doc, roster, binding, gate count or Python stub left naming it; editor-core's refusal roster and the binding census follow. Falsify with a grep and a build of the excluded roots (`demos/tour`, `demos/wild`, `tools/*`) and the Python wheel if any public name moved.

C6. MUTANTS. The body lists the mutants and the rows that kill each. Re-plant at least three, and plant two of your own: one aimed at the pierce's lever sign on the undecided arm, and one at a projection read from a span's far end instead of its start.

C7. THIS TRACK'S STANDING RULES. No door is added to `geom_core::running` and no formula is moved into one; nothing at `f64` reads, combines or decides a rounding bound. Confirm for this diff.

C8. THE RUN. Read the hosted run on the frozen head (`gh api repos/evgunter/cad/commits/23b3c47084a49c1740c36508e2a20652850e7cb3/check-runs?per_page=100`) step by step. Main's two known reds are `enclosure_mints::every_variant_of_held_is_a_named_mint` and `offer_rows::every_withdrawn_tolerance_stays_withdrawn`; name any red that is not one of those. Say what the gate did not run that this diff could move.

C9. MERGE ORDER. Say whether any span in the session box can exceed 2 km (the box's actual size on the frozen head), and so whether this PR can merge before the floor unit lands.

METHOD.
- Use your own target dir OUTSIDE the worktree (`CARGO_TARGET_DIR=/home/user/review-target`; confirm a `Compiling <crate>` line before trusting a run) and your own scratch directory, not a shared scratchpad.
- Foreground, one build at a time. Anything that can outlive 600 s is launched `setsid`-detached and polled in the foreground; never end your turn with work running. Release builds of editor-core can run out of memory: build a subset.
- For base-against-head comparisons, use a second worktree of the merge base with its own target dir.
- Useful rows you write are ordinary tests: put them in your report as code the fix pass can lift.
- Build bodies, plant mutants and run things: a claim you only read is marked as read.
- GitHub is `gh api` REST only (no `gh pr`, no GraphQL). Do not read any branch under `analysis/`.

ISOLATION. Until I tell you the unit has landed, do not read any other review of this PR. Do not push to `oneround/span-projection` and do not comment on the PR.

THE REPORT. Write `review/PR-9599/report.md` on a branch of your own cut from the frozen head, named `oneround/review-span-projection-<8 hex digits you draw from /dev/urandom>`. Commit with NO Co-Authored-By trailer and no model or tool name in the message, and push it ONCE when the report is final. The report names no model. It holds:
- VERDICT on the ladder APPROVE · APPROVE-WITH-FIXES · NOT-MERGEABLE-AS-IS · REJECT.
- Findings as MAJOR / MINOR / NOTE, numbered. Each gives `file` and the item's name (a line number may ride along), two to five sentences, and confidence (sure / likely / unsure). For every MAJOR, say whether it is DEMONSTRATED (give the command and the output) or BY-INSPECTION.
- Per claim: falsified, stands (executed), or stands (read only).
- Spec deviations: reported in the PR body, or SILENT.
- A `## Style` section per the style lane, naming the questions exercised.
- The rubric, each rated 1 to 5 with one line of evidence: idiom and structure; test quality; doc and comment honesty.
- What you executed, with counts, and what you only read.

Then send me (the session that created yours) at most 50 lines: the branch, the sha, the verdict, the MAJORs in one line each, and the counts. Then stop and wait; a delta read may follow.
