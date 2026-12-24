(ONEROUND orchestrator) You are the REVIEWER of the unit that builds the rule of PR 9588 in `evgunter/cad`: in the certificate that a body does not run through itself or touch itself where it should not (`topo::injective`), a reader claims only what is true of every value that an enclosure holds. A FULL review. Review the FROZEN head `53a61dc5ac02a52b310fa76b027fc628cfa9a417` (on `oneround/corner-readings-cand`) and nothing later. If `git rev-parse HEAD` says otherwise, check that sha out and say so. **Diff against `cc226939dcdde452a34d1f21db58f22cd953071c`**, the main that it holds.

**What a mistake here costs:** the certificate is what lets a body be handed to a user as a solid. A wrong "holds" is a wrong body. So the claims that end in "certified" are the ones to spend your time on, and one false certificate outweighs everything else you could find.

READ FIRST, in full:
- `CLAUDE.md`, and `docs/prompts/reviewer-style-lane.md`. The second is binding.
- `crates/geom-core/README.md`: "Float rounding" and "What an enclosure lets a reader claim". Ev has approved the second section's rule. Its *text* is not under review, but whether the code does what it says is.
- `crates/topo/src/injective.rs`: the module docs, and everything the diff touches with its callers. `crates/topo/src/clearance.rs`: the walk, its cuts (`cut_at`, `cut`, `at_floor`), `seam_start` and `image_ends`.
- `analysis/oneround/corner-readings/BODY.md`, the draft of the PR's body. What it says is claimed, not shown.
- The rows of the diff under `work/`, and `work/oneround/the-touch-reach-and-cover-read-a-corners-two-readings-within-few-ulps.md`.

CLAIMS TO FALSIFY. Each is the implementer's belief, not a finding.

C1. **NO FALSE CERTIFICATE.** Every reading that ends in "the cell holds none of the face", "the face meets its neighbour here only at the edge or vertex they share", or "certified" is true wherever in each enclosure the value lies. For each reader that the diff adds or changes, take the worst member of each enclosure in turn, and all the pairs of them, and say what the reader then claims. Then attack it with bodies: build ones that do run through themselves or touch themselves, with the contact placed at a chart line, at a seam, at a reflex corner, or within a few ulps of a cell's side, and see that none is certified. Turned, mirrored and moved poses, at `f64` and at `Interval`.

C2. **THE CELL INSIDE A LINE'S ENCLOSURE** (`on_cell_side`, `line_on_side`, `line_cut`, `rect_corners`). A cell whose whole span lies inside a line's enclosure has the line as its side away from the face, and nothing is claimed of where in the cell the face is. Find a cell read so where the face fills it, or lies on the other side, and a reader of that side for which this is not enough. `rect_corners` picks the side by the face's orientation when both sides hold: is it always the right one?

C3. **A SHARED EDGE IS NAMED AS FAR AS IT MAY RUN** (`line_ranges`, `line_cores`, `in_an_ends_enclosure`, the `at_an_end` clips in `present_chart`). Naming it past its certain part claims only the joint at its end. Find a pair of faces that meets in such a cell somewhere other than at that edge or that joint, and is certified. Look at each of the three conditions: drop it, and find the body it is there for. If you find none, say so.

C4. **A CELL INSIDE ONE VERTEX'S JOINT** (`joint_box`, `joint_concedes`, `joints_at`, `reaches`). The verdict signs nothing, and rests on the 4ε that a joint already concedes. A vertex's places on a plane are listed and not hulled, so a cell between two places is not reached: is that right for the one reader that asks? Is each condition needed, and are they together enough? Try a second sheet of the partner beside the vertex, a second vertex within 4ε, a sliver face whose far side is inside the ball, a cone's apex, a sphere's pole, and an edge used twice.

C5. **WHAT THE REACH DROPS IS THE JOINT'S** (`meets_core`, `a_wide_end_reaches`). An edge that runs into a cell only inside its end's enclosure neither clips it nor puts the face in it, unless the enclosure is wider than a joint concedes. Is the size of what is dropped measured in metres where it should be, near a pole, an apex and a thin torus too? Is anything dropped twice, at both ends of a short edge?

C6. **THE COPIES A TURN ON** (`sheets`, `end_enclosure`, `seam_start`, `overlaps`). Each extent's end is read as the enclosure of the readings it came from, and a window starts at its seam's near bound. Between them no strip of the face goes unread, and none is read as two. Try a face whose extent is a full turn less an ulp, one that is more than half a turn, a seam that several edges make, a face with two seams, and one with none.

C7. **THE WALK ENDS** (`at_floor` counts cuts, `splittable`, `line_cut`). A cut costs one whatever it leaves. Every chain ends, no cut leaves an empty part or a copy of its cell, and no pair costs so much more that a body which was decided is now refused, or takes many times as long. Compare the walk's counts and its time on several real bodies against the base.

C8. **WHAT MOVES.** The lane finds no body that main certifies and this head refuses, and these gains: one half of a rod cut across an equal rod (`Interval`), 23 of 75 turned poses of solids with a corner on a cell's side (`Interval`, 1e-12). (The poses of a cone's top across a box's edge hold on the base too.) Look for a valid body that main certifies and this refuses, natural geometry first: filleted, chamfered, revolved, drilled, turned and mirrored, at 1e-6, 1e-9 and 1e-12. And for two or three of the gains, say from the code and not from the tests why the new certificate is true.

C9. **WHAT IS LEFT IS LISTED.** The section says that five readings do not follow the rule yet, each with a tracker row. Search `injective.rs`, `clearance.rs` and what they call for any other slack, tolerance or outward `f64` bound that a reader claims by, `few_ulps` and `chart_slack` and anything else that does their work under another name. One that is not on the list is a finding, and a MAJOR where a false certificate follows from it.

C10. **THE TESTS.** For each row that the diff adds or changes: can it go red, and is it red for the defect that it names? The lane planted 20 mutants, two of which no fast unit row catches. Plant at least six of your own, in readers whose failure would certify a wrong body, and say which row caught each. A mutant of that kind that no fast row catches is a finding.

C11. **THE SENTENCES NOBODY CHANGED.** Sweep for prose, here and in other crates and on the tracker, that still describes the readings as they were: the depth floor as an area, a line within a few ulps as the cell's side, a held value read as the same.

METHOD.
- Use your own target dir outside the worktree, and confirm a `Compiling <crate>` line before trusting a run. For base against head use a second worktree of `cc226939dcdde452a34d1f21db58f22cd953071c` with its OWN target dir.
- One build at a time. Launch anything that can outlive 600 s detached (`setsid`) and poll it in the foreground. Never end your turn with work running.
- Run topo's fast set at the default ε, and the unit's rows at 1e-6 and at 1e-12. Whether you run more is yours to judge. Two long tests (the poked crowns and the random rods, about 25 and 40 minutes at 1e-12) check that no wrong body is certified; they passed on an earlier head, and nobody is running them on this one now. Never build with `--all-features` for a slow run.
- Build bodies, plant mutants and run things. Mark a claim you only read as read. Rows worth keeping go in your report as code the fix pass can lift.
- GitHub is `gh api` REST only (no `gh pr`, no GraphQL). Do not read any branch under `analysis/`, any branch whose name holds `review-corner-readings` other than your own, or the comments on PR 9588. Do not push to the unit's branches, and dispatch nothing.

THE REPORT. Write `review/corner-readings/report.md` on a branch of your own, cut from the frozen head and named `oneround/review-corner-readings-<8 hex digits you draw from /dev/urandom>`. Commit with NO Co-Authored-By trailer and no model or tool name in the message. Push it ONCE, when it is final. The report names no model. It holds:
- A VERDICT on the ladder APPROVE · APPROVE-WITH-FIXES · NOT-MERGEABLE-AS-IS · REJECT.
- Findings as MAJOR / MINOR / NOTE, numbered: the file and the item's name, two to five sentences, and a confidence. For every MAJOR say whether it is DEMONSTRATED (a red probe, a mutant, a compile-fail pin, a red CI row, a measured wrong value: give the command and the output) or BY-INSPECTION. No fixes need proposing.
- Per claim: falsified, stands (executed), or stands (read only), in one or two lines.
- Spec deviations: reported in the rows or the claims above, or SILENT.
- A `## Style` section per the style lane's page. A long tail is expected.
- The rubric, each rated 1 to 5 with one line of evidence: idiom and structure; test quality; doc and comment honesty.
- What you executed, with counts, and what you only read.

Then send me (the session that created yours) at most 50 lines: the branch, the sha, the verdict, the MAJORs in one line each, and the counts. Then stop and wait; a read of the fix pass may follow.
